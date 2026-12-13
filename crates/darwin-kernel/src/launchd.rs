//! launchd service registry, in-process only.
//!
//! Real launchd owns the service directory for the whole system
//! and starts services on demand. There is no launchd here, so
//! this is a registry of service records: register a service,
//! look it up by name, remove it. The record is what a guest
//! would hand to launchd, and the lookup is what a guest would
//! ask launchd for.
//!
//! On-demand services are advertised, not absent: an absent
//! Mach service makes real clients reconnect-spin, so
//! `register_advertised` publishes the record (visible in
//! `lookup`/`service_names`, `on_demand` set) with eager
//! startup off, and the starter runs on the first
//! `ensure_started` — the connect-side trigger, mirrored by
//! XPC connect in `xpc.rs`. Lookup and listing never start
//! anything. The two registries are independent; a service
//! that wants both a launchd record and an XPC handler
//! advertises in both.

use crate::DarwinError;
use std::collections::HashMap;

/// One launchd service record, as it would appear in a launchd
/// plist: the label, the program arguments, and the two flags
/// guests most often set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchdService {
    pub name: String,
    pub label: String,
    pub program_arguments: Vec<String>,
    pub on_demand: bool,
    pub keep_alive: bool,
}

impl LaunchdService {
    pub fn new(name: impl Into<String>, program: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            label: name.clone(),
            name,
            program_arguments: vec![program.into()],
            on_demand: false,
            keep_alive: false,
        }
    }
}

/// One job-state report delivered to a job monitor, through
/// the send-once right the monitor armed for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobReport {
    pub job: String,
    /// Opaque job-state code (1 = running, as launchd's own
    /// job replies carry).
    pub state: u32,
    /// The send-once right the report was delivered through;
    /// spent by the delivery.
    pub via_send_once: u32,
}

/// A job monitor subscription: one-shot. Each report spends
/// the armed send-once right; the monitor must re-arm with a
/// fresh right (launchd routine 1002) before the next report
/// can reach it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct JobMonitor {
    monitor_port: u32,
    armed_send_once: Option<u32>,
}

/// Starter for an advertised on-demand service: called on the
/// first `ensure_started` (and again on the first after a
/// stop). Retained across starts, so it must be callable more
/// than once.
pub type LaunchdStarter = Box<dyn FnMut() -> Result<(), DarwinError> + Send>;

/// Advertisement state for one on-demand service.
struct Advertised {
    starter: LaunchdStarter,
    running: bool,
}

#[derive(Default)]
pub struct LaunchdRegistry {
    services: HashMap<String, LaunchdService>,
    /// On-demand advertisement state by service name; eager
    /// records have no entry here.
    advertised: HashMap<String, Advertised>,
    /// Successful lookups, in order; a guest asks launchd for a
    /// service by name and gets its record back.
    pub lookup_log: Vec<String>,
    /// Job monitors by job (service) name.
    monitors: HashMap<String, JobMonitor>,
    /// Job-state reports delivered, in order.
    pub job_reports: Vec<JobReport>,
}

impl std::fmt::Debug for LaunchdRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Starters are closures; show which advertised services
        // are running instead.
        let running: Vec<&str> = self
            .advertised
            .iter()
            .filter(|(_, a)| a.running)
            .map(|(name, _)| name.as_str())
            .collect();
        f.debug_struct("LaunchdRegistry")
            .field("services", &self.services)
            .field("advertised_running", &running)
            .field("lookup_log", &self.lookup_log)
            .field("monitors", &self.monitors)
            .field("job_reports", &self.job_reports)
            .finish()
    }
}

impl LaunchdRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register an eager service record. Conflicts with any
    /// existing record, eager or advertised.
    pub fn register(&mut self, service: LaunchdService) -> Result<(), DarwinError> {
        if self.services.contains_key(&service.name) {
            return Err(DarwinError::ServiceAlreadyRegistered(service.name));
        }
        self.services.insert(service.name.clone(), service);
        Ok(())
    }

    /// Advertise an on-demand service: publish the record with
    /// eager startup off (`on_demand` is set on the stored
    /// record). Visible in `lookup`/`service_names` before
    /// anything runs; `starter` runs on the first
    /// `ensure_started`. Conflicts with any existing record,
    /// eager or advertised.
    pub fn register_advertised(
        &mut self,
        mut service: LaunchdService,
        starter: LaunchdStarter,
    ) -> Result<(), DarwinError> {
        if self.services.contains_key(&service.name) {
            return Err(DarwinError::ServiceAlreadyRegistered(service.name));
        }
        service.on_demand = true;
        self.advertised.insert(
            service.name.clone(),
            Advertised {
                starter,
                running: false,
            },
        );
        self.services.insert(service.name.clone(), service);
        Ok(())
    }

    /// Whether the service was advertised on-demand, running
    /// or not.
    pub fn is_advertised(&self, name: &str) -> bool {
        self.advertised.contains_key(name)
    }

    /// Whether the service is up: eager records always are;
    /// advertised ones only between a successful start and a
    /// stop. Unknown names are not running.
    pub fn is_running(&self, name: &str) -> bool {
        match self.advertised.get(name) {
            Some(a) => a.running,
            None => self.services.contains_key(name),
        }
    }

    /// Start an advertised service if it is not running; a
    /// no-op for eager and already-running services. Exactly
    /// one starter attempt per call, no internal retry: on
    /// failure the service stays advertised and unstarted, the
    /// error is `ServiceStartFailed`, and the next call may
    /// retry. Unknown names are `UnknownService`.
    pub fn ensure_started(&mut self, name: &str) -> Result<(), DarwinError> {
        if !self.services.contains_key(name) {
            return Err(DarwinError::UnknownService(name.to_string()));
        }
        let Some(advertised) = self.advertised.get_mut(name) else {
            return Ok(());
        };
        if advertised.running {
            return Ok(());
        }
        match (advertised.starter)() {
            Ok(()) => {
                advertised.running = true;
                Ok(())
            }
            Err(e) => Err(DarwinError::ServiceStartFailed {
                service: name.to_string(),
                reason: e.to_string(),
            }),
        }
    }

    /// Stop an advertised service and re-arm its starter, so
    /// the next `ensure_started` starts it again, once.
    /// Stopping an already-stopped advertised service is a
    /// no-op; the record stays advertised. Eager records have
    /// no starter to re-arm and cannot be stopped this way
    /// (use `remove`); unknown names are `UnknownService`.
    pub fn stop(&mut self, name: &str) -> Result<(), DarwinError> {
        if !self.services.contains_key(name) {
            return Err(DarwinError::UnknownService(name.to_string()));
        }
        let Some(advertised) = self.advertised.get_mut(name) else {
            return Err(DarwinError::InvalidArgument {
                call: "launchd stop eager service",
                value: 0,
            });
        };
        advertised.running = false;
        Ok(())
    }

    /// Look a service up by name. Advertised-unstarted
    /// services resolve here: advertisement is visibility, and
    /// lookup never starts anything.
    pub fn lookup(&mut self, name: &str) -> Result<&LaunchdService, DarwinError> {
        let service = self
            .services
            .get(name)
            .ok_or_else(|| DarwinError::UnknownService(name.to_string()))?;
        self.lookup_log.push(name.to_string());
        Ok(service)
    }

    /// Remove a service record and, for advertised services,
    /// its starter: the name becomes unknown again.
    pub fn remove(&mut self, name: &str) -> Result<LaunchdService, DarwinError> {
        let service = self
            .services
            .remove(name)
            .ok_or_else(|| DarwinError::UnknownService(name.to_string()))?;
        self.advertised.remove(name);
        Ok(service)
    }

    pub fn service_names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.services.keys().map(|s| s.as_str()).collect();
        names.sort_unstable();
        names
    }

    pub fn service_count(&self) -> usize {
        self.services.len()
    }

    /// Subscribe a monitor to a job (launchd routine 1001
    /// shape): the monitor hands over its port and a send-once
    /// right for the first job-state report. The job must be a
    /// registered service; one monitor per job.
    pub fn subscribe_job_monitor(
        &mut self,
        job: &str,
        monitor_port: u32,
        send_once: u32,
    ) -> Result<(), DarwinError> {
        if !self.services.contains_key(job) {
            return Err(DarwinError::UnknownService(job.to_string()));
        }
        if self.monitors.contains_key(job) {
            return Err(DarwinError::InvalidArgument {
                call: "launchd job monitor already subscribed",
                value: monitor_port as u64,
            });
        }
        self.monitors.insert(
            job.to_string(),
            JobMonitor {
                monitor_port,
                armed_send_once: Some(send_once),
            },
        );
        Ok(())
    }

    /// Re-arm a job monitor (launchd routine 1002): after each
    /// report, the monitor asks to be told once more, handing
    /// over a fresh send-once right. launchd answers by
    /// nothing except keeping the right for the next report —
    /// an unanswered re-arm breaks the monitor's connection
    /// from the first job that ends. Re-arming a job with no
    /// subscription is refused.
    pub fn rearm_job_monitor(
        &mut self,
        job: &str,
        monitor_port: u32,
        send_once: u32,
    ) -> Result<(), DarwinError> {
        let monitor = self
            .monitors
            .get_mut(job)
            .ok_or(DarwinError::InvalidArgument {
                call: "launchd job monitor rearm without subscription",
                value: monitor_port as u64,
            })?;
        monitor.monitor_port = monitor_port;
        monitor.armed_send_once = Some(send_once);
        Ok(())
    }

    /// Report a job-state change to its monitor. Delivers only
    /// when a send-once right is armed, and spends it: a second
    /// state change before re-arm reaches nobody. Returns
    /// whether a report was delivered. Jobs with no monitor
    /// are a quiet no-op, as launchd has nobody to tell.
    pub fn report_job_state(&mut self, job: &str, state: u32) -> bool {
        let Some(monitor) = self.monitors.get_mut(job) else {
            return false;
        };
        let Some(via) = monitor.armed_send_once.take() else {
            return false;
        };
        self.job_reports.push(JobReport {
            job: job.to_string(),
            state,
            via_send_once: via,
        });
        true
    }

    /// Whether a job's monitor currently holds an armed
    /// send-once right.
    pub fn job_monitor_armed(&self, job: &str) -> bool {
        self.monitors
            .get(job)
            .is_some_and(|m| m.armed_send_once.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launchd_register_lookup_remove_round_trip() {
        let mut registry = LaunchdRegistry::new();
        let mut service = LaunchdService::new("com.spyboy.helper", "/usr/libexec/helper");
        service.on_demand = true;
        service.keep_alive = true;
        registry.register(service).unwrap();
        assert_eq!(registry.service_count(), 1);
        let found = registry.lookup("com.spyboy.helper").unwrap();
        assert_eq!(found.label, "com.spyboy.helper");
        assert_eq!(found.program_arguments, vec!["/usr/libexec/helper"]);
        assert!(found.on_demand);
        assert!(found.keep_alive);
        assert_eq!(registry.lookup_log, vec!["com.spyboy.helper"]);
        let removed = registry.remove("com.spyboy.helper").unwrap();
        assert_eq!(removed.name, "com.spyboy.helper");
        assert_eq!(registry.service_count(), 0);
    }

    #[test]
    fn launchd_unknown_service_and_double_register() {
        let mut registry = LaunchdRegistry::new();
        assert!(matches!(
            registry.lookup("com.spyboy.missing"),
            Err(DarwinError::UnknownService(_))
        ));
        assert!(matches!(
            registry.remove("com.spyboy.missing"),
            Err(DarwinError::UnknownService(_))
        ));
        registry
            .register(LaunchdService::new("com.spyboy.once", "/bin/once"))
            .unwrap();
        assert!(matches!(
            registry.register(LaunchdService::new("com.spyboy.once", "/bin/once")),
            Err(DarwinError::ServiceAlreadyRegistered(_))
        ));
    }

    #[test]
    fn probe_job_monitor_rearm_cycle() {
        // Probe gate (verify/mach-portset-rotation): monitor
        // subscriptions are one-shot. A report spends the
        // armed send-once right; the next state change reaches
        // nobody until the monitor re-arms (routine 1002), and
        // the re-armed right carries the next report.
        let mut registry = LaunchdRegistry::new();
        registry
            .register(LaunchdService::new("com.spyboy.job", "/bin/job"))
            .unwrap();
        // Unknown job and unsubscribed re-arm are refused.
        assert!(matches!(
            registry.subscribe_job_monitor("com.spyboy.missing", 10, 11),
            Err(DarwinError::UnknownService(_))
        ));
        assert!(matches!(
            registry.rearm_job_monitor("com.spyboy.job", 10, 11),
            Err(DarwinError::InvalidArgument { .. })
        ));
        registry
            .subscribe_job_monitor("com.spyboy.job", 10, 11)
            .unwrap();
        assert!(registry.job_monitor_armed("com.spyboy.job"));
        // Double subscribe is refused.
        assert!(registry
            .subscribe_job_monitor("com.spyboy.job", 10, 12)
            .is_err());
        // First report delivered through right 11, spent.
        assert!(registry.report_job_state("com.spyboy.job", 1));
        assert_eq!(registry.job_reports.len(), 1);
        assert_eq!(registry.job_reports[0].via_send_once, 11);
        assert!(!registry.job_monitor_armed("com.spyboy.job"));
        // Second state change without re-arm reaches nobody.
        assert!(!registry.report_job_state("com.spyboy.job", 0));
        assert_eq!(registry.job_reports.len(), 1);
        // Re-arm with a fresh right; next report uses it.
        registry
            .rearm_job_monitor("com.spyboy.job", 10, 13)
            .unwrap();
        assert!(registry.job_monitor_armed("com.spyboy.job"));
        assert!(registry.report_job_state("com.spyboy.job", 0));
        assert_eq!(registry.job_reports.len(), 2);
        assert_eq!(registry.job_reports[1].via_send_once, 13);
        assert_eq!(registry.job_reports[1].state, 0);
        // A job with no monitor reports quietly.
        assert!(!registry.report_job_state("com.spyboy.other", 1));
    }

    #[test]
    fn probe_advertised_visible_unstarted_then_starts_once() {
        // Probe gate (verify/on-demand-xpc): advertised record
        // resolves in lookup/names without starting; first
        // ensure_started runs the starter once, repeats reuse,
        // stop re-arms, remove makes the name unknown again.
        use std::sync::atomic::AtomicU32;
        use std::sync::Arc;
        let starts = Arc::new(AtomicU32::new(0));
        let counter = starts.clone();
        let mut registry = LaunchdRegistry::new();
        registry
            .register_advertised(
                LaunchdService::new("com.spyboy.lazy", "/usr/libexec/lazy"),
                Box::new(move || {
                    counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    Ok(())
                }),
            )
            .unwrap();
        assert!(registry.is_advertised("com.spyboy.lazy"));
        assert!(!registry.is_running("com.spyboy.lazy"));
        assert_eq!(registry.service_names(), vec!["com.spyboy.lazy"]);
        let found = registry.lookup("com.spyboy.lazy").unwrap();
        assert!(found.on_demand, "advertised records are on-demand");
        assert_eq!(
            starts.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "lookup/names must not start"
        );

        registry.ensure_started("com.spyboy.lazy").unwrap();
        assert_eq!(starts.load(std::sync::atomic::Ordering::SeqCst), 1);
        assert!(registry.is_running("com.spyboy.lazy"));
        registry.ensure_started("com.spyboy.lazy").unwrap();
        assert_eq!(
            starts.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "running service must not restart"
        );

        registry.stop("com.spyboy.lazy").unwrap();
        assert!(!registry.is_running("com.spyboy.lazy"));
        assert!(registry.lookup("com.spyboy.lazy").is_ok());
        registry.ensure_started("com.spyboy.lazy").unwrap();
        assert_eq!(
            starts.load(std::sync::atomic::Ordering::SeqCst),
            2,
            "ensure after stop restarts once"
        );

        registry.remove("com.spyboy.lazy").unwrap();
        assert!(!registry.is_advertised("com.spyboy.lazy"));
        assert!(matches!(
            registry.ensure_started("com.spyboy.lazy"),
            Err(DarwinError::UnknownService(_))
        ));
    }

    #[test]
    fn probe_advertised_starter_failure_and_conflicts() {
        use std::sync::atomic::AtomicU32;
        use std::sync::Arc;
        let attempts = Arc::new(AtomicU32::new(0));
        let counter = attempts.clone();
        let mut registry = LaunchdRegistry::new();
        registry
            .register_advertised(
                LaunchdService::new("com.spyboy.flaky", "/bin/flaky"),
                Box::new(move || {
                    counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    if counter.load(std::sync::atomic::Ordering::SeqCst) == 1 {
                        Err(DarwinError::Persistence("not ready".to_string()))
                    } else {
                        Ok(())
                    }
                }),
            )
            .unwrap();
        assert!(matches!(
            registry.ensure_started("com.spyboy.flaky"),
            Err(DarwinError::ServiceStartFailed { ref service, .. })
                if service == "com.spyboy.flaky"
        ));
        assert_eq!(
            attempts.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "one attempt per ensure"
        );
        assert!(!registry.is_running("com.spyboy.flaky"));
        registry.ensure_started("com.spyboy.flaky").unwrap();
        assert!(registry.is_running("com.spyboy.flaky"));

        // Conflicts both ways; eager stop refused; unknown
        // ensure/stop stay UnknownService.
        assert!(matches!(
            registry.register(LaunchdService::new("com.spyboy.flaky", "/bin/flaky")),
            Err(DarwinError::ServiceAlreadyRegistered(_))
        ));
        assert!(matches!(
            registry.register_advertised(
                LaunchdService::new("com.spyboy.flaky", "/bin/flaky"),
                Box::new(|| Ok(())),
            ),
            Err(DarwinError::ServiceAlreadyRegistered(_))
        ));
        registry
            .register(LaunchdService::new("com.spyboy.eager", "/bin/eager"))
            .unwrap();
        assert!(registry.is_running("com.spyboy.eager"));
        assert!(matches!(
            registry.stop("com.spyboy.eager"),
            Err(DarwinError::InvalidArgument { .. })
        ));
        registry.ensure_started("com.spyboy.eager").unwrap();
        assert!(matches!(
            registry.ensure_started("com.spyboy.missing"),
            Err(DarwinError::UnknownService(_))
        ));
        assert!(matches!(
            registry.stop("com.spyboy.missing"),
            Err(DarwinError::UnknownService(_))
        ));
    }

    #[test]
    fn launchd_service_names_are_sorted() {
        let mut registry = LaunchdRegistry::new();
        registry
            .register(LaunchdService::new("com.spyboy.zed", "/bin/zed"))
            .unwrap();
        registry
            .register(LaunchdService::new("com.spyboy.alpha", "/bin/alpha"))
            .unwrap();
        assert_eq!(
            registry.service_names(),
            vec!["com.spyboy.alpha", "com.spyboy.zed"]
        );
    }
}
