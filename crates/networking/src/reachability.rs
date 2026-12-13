//! `SCNetworkReachability` flags core (SystemConfiguration).
//!
//! The guest bridge answers `SCNetworkReachabilityGetFlags`
//! from this core. The point is the offline fast-path: when
//! networking is off, flags report unreachable immediately
//! (no `REACHABLE` bit), so HTTP clients fail at once
//! instead of queueing requests behind retries against a
//! dead network. When networking is on, a general target
//! reports reachable with no connection required. A local
//! (loopback) target is reachable in both states, matching
//! iOS: loopback never needs the network.
//!
//! Flag values are the public `SCNetworkReachabilityFlags`
//! constants from SystemConfiguration.

/// A connection to the target is transient (e.g. PPP).
pub const FLAGS_TRANSIENT_CONNECTION: u32 = 1 << 0;
/// The target is reachable with the current network setup.
pub const FLAGS_REACHABLE: u32 = 1 << 1;
/// A connection must be established before traffic flows.
pub const FLAGS_CONNECTION_REQUIRED: u32 = 1 << 2;
/// A connection will be started on traffic to the target.
pub const FLAGS_CONNECTION_ON_TRAFFIC: u32 = 1 << 3;
/// User intervention is required to establish a connection.
pub const FLAGS_INTERVENTION_REQUIRED: u32 = 1 << 4;
/// A connection will be started on demand (automatic).
pub const FLAGS_CONNECTION_ON_DEMAND: u32 = 1 << 5;
/// The target is a local (loopback/link-local) address.
pub const FLAGS_IS_LOCAL_ADDRESS: u32 = 1 << 16;
/// Traffic to the target does not go through a gateway.
pub const FLAGS_IS_DIRECT: u32 = 1 << 17;
/// The connection is over a cellular (WWAN) interface.
pub const FLAGS_IS_WWAN: u32 = 1 << 18;

/// What a reachability reference was created for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReachabilityTarget {
    /// A general host/address, or the default route
    /// (0.0.0.0 / ::): reachability follows networking.
    Internet,
    /// A loopback target (localhost, 127.0.0.0/8, ::1):
    /// reachable regardless of networking state.
    Local,
}

/// Flags for `target` given whether networking is on.
/// Offline is answered instantly with no `REACHABLE` bit;
/// nothing here blocks, resolves, or probes.
pub fn reachability_flags(online: bool, target: ReachabilityTarget) -> u32 {
    match target {
        ReachabilityTarget::Local => FLAGS_REACHABLE | FLAGS_IS_LOCAL_ADDRESS | FLAGS_IS_DIRECT,
        ReachabilityTarget::Internet => {
            if online {
                FLAGS_REACHABLE
            } else {
                0
            }
        }
    }
}

/// The test every reachability consumer runs first:
/// reachable and no connection still to establish.
pub fn is_reachable(flags: u32) -> bool {
    flags & FLAGS_REACHABLE != 0 && flags & FLAGS_CONNECTION_REQUIRED == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_internet_target_is_unreachable_instantly() {
        let flags = reachability_flags(false, ReachabilityTarget::Internet);
        assert_eq!(flags & FLAGS_REACHABLE, 0);
        assert!(!is_reachable(flags));
    }

    #[test]
    fn online_internet_target_is_reachable() {
        let flags = reachability_flags(true, ReachabilityTarget::Internet);
        assert!(is_reachable(flags));
        assert_eq!(flags & FLAGS_CONNECTION_REQUIRED, 0);
        assert_eq!(flags & FLAGS_IS_WWAN, 0);
    }

    #[test]
    fn local_target_is_reachable_even_offline() {
        for online in [false, true] {
            let flags = reachability_flags(online, ReachabilityTarget::Local);
            assert!(is_reachable(flags));
            assert_ne!(flags & FLAGS_IS_LOCAL_ADDRESS, 0);
            assert_ne!(flags & FLAGS_IS_DIRECT, 0);
        }
    }
}
