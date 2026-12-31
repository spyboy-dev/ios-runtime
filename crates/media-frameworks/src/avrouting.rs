//! AVRouting: `AVCustomDeviceRoute` and
//! `AVCustomRoutingActionItem`.
//!
//! Handles are held real as set. No route is selected, no
//! device is routed to and no routing action is performed.

/// `AVCustomDeviceRoute`: bluetoothIdentifier handle and
/// networkEndpoint handle held real as set. No device route
/// is selected and no device is connected.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCustomDeviceRoute {
    bluetooth_identifier: u64,
    network_endpoint: u64,
}

impl AVCustomDeviceRoute {
    pub fn new() -> Self { Self::default() }
    pub fn set_bluetooth_identifier(&mut self, value: u64) { self.bluetooth_identifier = value; }
    pub fn bluetooth_identifier(&self) -> u64 { self.bluetooth_identifier }
    pub fn set_network_endpoint(&mut self, value: u64) { self.network_endpoint = value; }
    pub fn network_endpoint(&self) -> u64 { self.network_endpoint }
    pub fn description(&self) -> String {
        format!("<AVCustomDeviceRoute: bluetoothIdentifier={} networkEndpoint={}>", self.bluetooth_identifier, self.network_endpoint)
    }
}

/// `AVCustomRoutingActionItem`: overrideTitle handle and
/// type handle held real as set. No routing action item is
/// shown and no action is performed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCustomRoutingActionItem {
    override_title: u64,
    item_type: u64,
}

impl AVCustomRoutingActionItem {
    pub fn new() -> Self { Self::default() }
    pub fn set_override_title(&mut self, value: u64) { self.override_title = value; }
    pub fn override_title(&self) -> u64 { self.override_title }
    pub fn set_type(&mut self, value: u64) { self.item_type = value; }
    pub fn item_type(&self) -> u64 { self.item_type }
    pub fn description(&self) -> String {
        format!("<AVCustomRoutingActionItem: overrideTitle={} type={}>", self.override_title, self.item_type)
    }
}

/// `AVCustomRoutingController`: customActionItems handle and knownRouteIPs handle held real as set. No custom routing controller is started and no route is authorized.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCustomRoutingController {
    custom_action_items: u64,
    known_route_ips: u64,
}

impl AVCustomRoutingController {
    pub fn new() -> Self { Self::default() }
    pub fn set_custom_action_items(&mut self, value: u64) { self.custom_action_items = value; }
    pub fn custom_action_items(&self) -> u64 { self.custom_action_items }
    pub fn set_known_route_ips(&mut self, value: u64) { self.known_route_ips = value; }
    pub fn known_route_ips(&self) -> u64 { self.known_route_ips }
    pub fn description(&self) -> String {
        format!("<AVCustomRoutingController: customActionItems={} knownRouteIPs={}>", self.custom_action_items, self.known_route_ips)
    }
}

/// `AVCustomRoutingEvent`: reason handle and route handle held real as set. No custom routing event is delivered and no route is selected.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCustomRoutingEvent {
    reason: u64,
    route: u64,
}

impl AVCustomRoutingEvent {
    pub fn new() -> Self { Self::default() }
    pub fn set_reason(&mut self, value: u64) { self.reason = value; }
    pub fn reason(&self) -> u64 { self.reason }
    pub fn set_route(&mut self, value: u64) { self.route = value; }
    pub fn route(&self) -> u64 { self.route }
    pub fn description(&self) -> String {
        format!("<AVCustomRoutingEvent: reason={} route={}>", self.reason, self.route)
    }
}

/// `AVCustomRoutingPartialIP`: address handle and mask handle held real as set. No partial IP route is matched and no route is selected.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCustomRoutingPartialIP {
    address: u64,
    mask: u64,
}

impl AVCustomRoutingPartialIP {
    pub fn new() -> Self { Self::default() }
    pub fn set_address(&mut self, value: u64) { self.address = value; }
    pub fn address(&self) -> u64 { self.address }
    pub fn set_mask(&mut self, value: u64) { self.mask = value; }
    pub fn mask(&self) -> u64 { self.mask }
    pub fn description(&self) -> String {
        format!("<AVCustomRoutingPartialIP: address={} mask={}>", self.address, self.mask)
    }
}

/// `AVRoutingPlaybackArbiter`: participant handle and route handle held real as set. No playback is arbitrated and no route is selected.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVRoutingPlaybackArbiter {
    participant: u64,
    route: u64,
}

impl AVRoutingPlaybackArbiter {
    pub fn new() -> Self { Self::default() }
    pub fn set_participant(&mut self, value: u64) { self.participant = value; }
    pub fn participant(&self) -> u64 { self.participant }
    pub fn set_route(&mut self, value: u64) { self.route = value; }
    pub fn route(&self) -> u64 { self.route }
    pub fn description(&self) -> String {
        format!("<AVRoutingPlaybackArbiter: participant={} route={}>", self.participant, self.route)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_device_route_and_custom_routing_action_item_hold_real_values() {
        let mut subject = AVCustomDeviceRoute::new();
        assert_eq!(subject.bluetooth_identifier(), 0);
        assert_eq!(subject.network_endpoint(), 0);
        subject.set_bluetooth_identifier(11);
        subject.set_network_endpoint(22);
        assert_eq!(subject.bluetooth_identifier(), 11);
        assert_eq!(subject.network_endpoint(), 22);
        subject.set_bluetooth_identifier(0);
        subject.set_network_endpoint(0);
        assert_eq!(subject.bluetooth_identifier(), 0);
        assert_eq!(subject.network_endpoint(), 0);
        assert!(subject.description().contains("AVCustomDeviceRoute"));
        let mut other = AVCustomRoutingActionItem::new();
        assert_eq!(other.override_title(), 0);
        assert_eq!(other.item_type(), 0);
        other.set_override_title(33);
        other.set_type(44);
        assert_eq!(other.override_title(), 33);
        assert_eq!(other.item_type(), 44);
        other.set_override_title(0);
        other.set_type(0);
        assert_eq!(other.override_title(), 0);
        assert_eq!(other.item_type(), 0);
        assert!(other.description().contains("AVCustomRoutingActionItem"));
    }
    #[test]
    fn custom_routing_controller_and_custom_routing_event_hold_real_values() {
        let mut subject = AVCustomRoutingController::new();
        assert_eq!(subject.custom_action_items(), 0);
        assert_eq!(subject.known_route_ips(), 0);
        subject.set_custom_action_items(11);
        subject.set_known_route_ips(22);
        assert_eq!(subject.custom_action_items(), 11);
        assert_eq!(subject.known_route_ips(), 22);
        subject.set_custom_action_items(0);
        subject.set_known_route_ips(0);
        assert_eq!(subject.custom_action_items(), 0);
        assert_eq!(subject.known_route_ips(), 0);
        assert!(subject.description().contains("AVCustomRoutingController"));
        let mut other = AVCustomRoutingEvent::new();
        assert_eq!(other.reason(), 0);
        assert_eq!(other.route(), 0);
        other.set_reason(33);
        other.set_route(44);
        assert_eq!(other.reason(), 33);
        assert_eq!(other.route(), 44);
        other.set_reason(0);
        other.set_route(0);
        assert_eq!(other.reason(), 0);
        assert_eq!(other.route(), 0);
        assert!(other.description().contains("AVCustomRoutingEvent"));
    }

    #[test]
    fn custom_routing_partial_ip_and_routing_playback_arbiter_hold_real_values() {
        let mut subject = AVCustomRoutingPartialIP::new();
        assert_eq!(subject.address(), 0);
        assert_eq!(subject.mask(), 0);
        subject.set_address(11);
        subject.set_mask(22);
        assert_eq!(subject.address(), 11);
        assert_eq!(subject.mask(), 22);
        subject.set_address(0);
        subject.set_mask(0);
        assert_eq!(subject.address(), 0);
        assert_eq!(subject.mask(), 0);
        assert!(subject.description().contains("AVCustomRoutingPartialIP"));
        let mut other = AVRoutingPlaybackArbiter::new();
        assert_eq!(other.participant(), 0);
        assert_eq!(other.route(), 0);
        other.set_participant(33);
        other.set_route(44);
        assert_eq!(other.participant(), 33);
        assert_eq!(other.route(), 44);
        other.set_participant(0);
        other.set_route(0);
        assert_eq!(other.participant(), 0);
        assert_eq!(other.route(), 0);
        assert!(other.description().contains("AVRoutingPlaybackArbiter"));
    }
}
