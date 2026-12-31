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

/// `AVSystemRouteDataChannel`: delegate handle and route handle held real as set. No data channel is opened and no data is received.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVSystemRouteDataChannel {
    delegate: u64,
    route: u64,
}

impl AVSystemRouteDataChannel {
    pub fn new() -> Self { Self::default() }
    pub fn set_delegate(&mut self, value: u64) { self.delegate = value; }
    pub fn delegate(&self) -> u64 { self.delegate }
    pub fn set_route(&mut self, value: u64) { self.route = value; }
    pub fn route(&self) -> u64 { self.route }
    pub fn description(&self) -> String {
        format!("<AVSystemRouteDataChannel: delegate={} route={}>", self.delegate, self.route)
    }
}

/// `AVSystemRouteEvent`: reason handle and route handle held real as set. No system route event is activated and no event is delivered.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVSystemRouteEvent {
    reason: u64,
    route: u64,
}

impl AVSystemRouteEvent {
    pub fn new() -> Self { Self::default() }
    pub fn set_reason(&mut self, value: u64) { self.reason = value; }
    pub fn reason(&self) -> u64 { self.reason }
    pub fn set_route(&mut self, value: u64) { self.route = value; }
    pub fn route(&self) -> u64 { self.route }
    pub fn description(&self) -> String {
        format!("<AVSystemRouteEvent: reason={} route={}>", self.reason, self.route)
    }
}

/// `AVSystemRouteMediaSession`: dataChannel handle and playbackControl handle held real as set. No media session is activated and no playback is controlled.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVSystemRouteMediaSession {
    data_channel: u64,
    playback_control: u64,
}

impl AVSystemRouteMediaSession {
    pub fn new() -> Self { Self::default() }
    pub fn set_data_channel(&mut self, value: u64) { self.data_channel = value; }
    pub fn data_channel(&self) -> u64 { self.data_channel }
    pub fn set_playback_control(&mut self, value: u64) { self.playback_control = value; }
    pub fn playback_control(&self) -> u64 { self.playback_control }
    pub fn description(&self) -> String {
        format!("<AVSystemRouteMediaSession: dataChannel={} playbackControl={}>", self.data_channel, self.playback_control)
    }
}

/// `AVSystemRouteSession`: url handle and mode handle held real as set. No system route session is started and no session is stopped.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVSystemRouteSession {
    url: u64,
    mode: u64,
}

impl AVSystemRouteSession {
    pub fn new() -> Self { Self::default() }
    pub fn set_url(&mut self, value: u64) { self.url = value; }
    pub fn url(&self) -> u64 { self.url }
    pub fn set_mode(&mut self, value: u64) { self.mode = value; }
    pub fn mode(&self) -> u64 { self.mode }
    pub fn description(&self) -> String {
        format!("<AVSystemRouteSession: url={} mode={}>", self.url, self.mode)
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
    #[test]
    fn system_route_data_channel_and_system_route_event_hold_real_values() {
        let mut subject = AVSystemRouteDataChannel::new();
        assert_eq!(subject.delegate(), 0);
        assert_eq!(subject.route(), 0);
        subject.set_delegate(11);
        subject.set_route(22);
        assert_eq!(subject.delegate(), 11);
        assert_eq!(subject.route(), 22);
        subject.set_delegate(0);
        subject.set_route(0);
        assert_eq!(subject.delegate(), 0);
        assert_eq!(subject.route(), 0);
        assert!(subject.description().contains("AVSystemRouteDataChannel"));
        let mut other = AVSystemRouteEvent::new();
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
        assert!(other.description().contains("AVSystemRouteEvent"));
    }

    #[test]
    fn system_route_media_session_and_system_route_session_hold_real_values() {
        let mut subject = AVSystemRouteMediaSession::new();
        assert_eq!(subject.data_channel(), 0);
        assert_eq!(subject.playback_control(), 0);
        subject.set_data_channel(11);
        subject.set_playback_control(22);
        assert_eq!(subject.data_channel(), 11);
        assert_eq!(subject.playback_control(), 22);
        subject.set_data_channel(0);
        subject.set_playback_control(0);
        assert_eq!(subject.data_channel(), 0);
        assert_eq!(subject.playback_control(), 0);
        assert!(subject.description().contains("AVSystemRouteMediaSession"));
        let mut other = AVSystemRouteSession::new();
        assert_eq!(other.url(), 0);
        assert_eq!(other.mode(), 0);
        other.set_url(33);
        other.set_mode(44);
        assert_eq!(other.url(), 33);
        assert_eq!(other.mode(), 44);
        other.set_url(0);
        other.set_mode(0);
        assert_eq!(other.url(), 0);
        assert_eq!(other.mode(), 0);
        assert!(other.description().contains("AVSystemRouteSession"));
    }

}
