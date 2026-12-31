//! AVSystemRouting: `AVSystemRoute` and
//! `AVSystemRouteController`.
//!
//! Handles are held real as set. No system route is
//! selected, no route controller is started and no
//! observer is notified.

/// `AVSystemRoute`: routeDisplayName handle and routeSymbolName handle held real as set. No system route is selected and no session is started.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVSystemRoute {
    route_display_name: u64,
    route_symbol_name: u64,
}

impl AVSystemRoute {
    pub fn new() -> Self { Self::default() }
    pub fn set_route_display_name(&mut self, value: u64) { self.route_display_name = value; }
    pub fn route_display_name(&self) -> u64 { self.route_display_name }
    pub fn set_route_symbol_name(&mut self, value: u64) { self.route_symbol_name = value; }
    pub fn route_symbol_name(&self) -> u64 { self.route_symbol_name }
    pub fn description(&self) -> String {
        format!("<AVSystemRoute: routeDisplayName={} routeSymbolName={}>", self.route_display_name, self.route_symbol_name)
    }
}

/// `AVSystemRouteController`: observer handle and supportedExtensionAvailable handle held real as set. No system route controller is started and no observer is notified.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVSystemRouteController {
    observer: u64,
    supported_extension_available: u64,
}

impl AVSystemRouteController {
    pub fn new() -> Self { Self::default() }
    pub fn set_observer(&mut self, value: u64) { self.observer = value; }
    pub fn observer(&self) -> u64 { self.observer }
    pub fn set_supported_extension_available(&mut self, value: u64) { self.supported_extension_available = value; }
    pub fn supported_extension_available(&self) -> u64 { self.supported_extension_available }
    pub fn description(&self) -> String {
        format!("<AVSystemRouteController: observer={} supportedExtensionAvailable={}>", self.observer, self.supported_extension_available)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_route_and_system_route_controller_hold_real_values() {
        let mut subject = AVSystemRoute::new();
        assert_eq!(subject.route_display_name(), 0);
        assert_eq!(subject.route_symbol_name(), 0);
        subject.set_route_display_name(11);
        subject.set_route_symbol_name(22);
        assert_eq!(subject.route_display_name(), 11);
        assert_eq!(subject.route_symbol_name(), 22);
        subject.set_route_display_name(0);
        subject.set_route_symbol_name(0);
        assert_eq!(subject.route_display_name(), 0);
        assert_eq!(subject.route_symbol_name(), 0);
        assert!(subject.description().contains("AVSystemRoute"));
        let mut other = AVSystemRouteController::new();
        assert_eq!(other.observer(), 0);
        assert_eq!(other.supported_extension_available(), 0);
        other.set_observer(33);
        other.set_supported_extension_available(44);
        assert_eq!(other.observer(), 33);
        assert_eq!(other.supported_extension_available(), 44);
        other.set_observer(0);
        other.set_supported_extension_available(0);
        assert_eq!(other.observer(), 0);
        assert_eq!(other.supported_extension_available(), 0);
        assert!(other.description().contains("AVSystemRouteController"));
    }
}
