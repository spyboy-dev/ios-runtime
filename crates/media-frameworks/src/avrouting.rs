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
}
