//! AVKit: `AVPlayerViewController` and
//! `AVPictureInPictureController`.
//!
//! Both wrap an `AVPlayer` from AVFoundation. No video is
//! produced on this VM: the player tracks playback state over an
//! in-memory item, and time advances through `advance()`. The
//! picture-in-picture controller is a state machine with the
//! delegate events a real app observes: will/did start, will/did
//! stop, and failed to start with an error.

use crate::MediaFrameworksError;
use avfoundation::{AVError, AVPlayer};

/// How the video fills its view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VideoGravity {
    #[default]
    ResizeAspect,
    ResizeAspectFill,
    Resize,
}

/// A view controller that presents an `AVPlayer` with playback
/// controls. `ready_for_display` is true once the player has a
/// ready item; playing without a player is a typed error.
#[derive(Debug)]
pub struct AVPlayerViewController {
    player: Option<AVPlayer>,
    pub shows_playback_controls: bool,
    pub enters_full_screen_when_playback_begins: bool,
    pub allows_picture_in_picture_playback: bool,
    pub video_gravity: VideoGravity,
}

impl Default for AVPlayerViewController {
    fn default() -> Self {
        Self::new()
    }
}

impl AVPlayerViewController {
    pub fn new() -> Self {
        Self {
            player: None,
            shows_playback_controls: true,
            enters_full_screen_when_playback_begins: false,
            allows_picture_in_picture_playback: false,
            video_gravity: VideoGravity::ResizeAspect,
        }
    }

    pub fn set_player(&mut self, player: AVPlayer) {
        self.player = Some(player);
    }

    pub fn player(&self) -> Option<&AVPlayer> {
        self.player.as_ref()
    }

    /// True once the player has a ready item. A controller with
    /// no player is never ready to display.
    pub fn ready_for_display(&self) -> bool {
        match &self.player {
            Some(player) => player.item.status == avfoundation::PlayerStatus::ReadyToPlay,
            None => false,
        }
    }

    pub fn play(&mut self) -> Result<(), MediaFrameworksError> {
        let Some(player) = self.player.as_mut() else {
            return Err(MediaFrameworksError::NoPlayer);
        };
        player.play().map_err(|e| match e {
            AVError::NotReady => MediaFrameworksError::PlayerNotReady,
            other => MediaFrameworksError::InvalidImage(other.to_string()),
        })
    }

    pub fn pause(&mut self) {
        if let Some(player) = self.player.as_mut() {
            player.pause();
        }
    }

    pub fn is_playing(&self) -> bool {
        self.player.as_ref().is_some_and(|p| p.is_playing())
    }

    pub fn current_time(&self) -> f64 {
        self.player.as_ref().map(|p| p.current_time()).unwrap_or(0.0)
    }

    pub fn seek(&mut self, time: f64) {
        if let Some(player) = self.player.as_mut() {
            player.seek(time);
        }
    }

    /// Advance playback time, at the player's rate, through the
    /// caller-driven clock.
    pub fn advance(&mut self, seconds: f64) {
        if let Some(player) = self.player.as_mut() {
            player.advance(seconds);
        }
    }
}

/// Picture-in-picture state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PiPState {
    #[default]
    Inactive,
    Active,
}

/// A picture-in-picture controller for an `AVPlayer`. Starting
/// requires a ready player and an inactive controller; stopping
/// requires an active one. Every transition records the delegate
/// event a real app would receive, in order. `set_fail_next_start`
/// makes the next start fail with the given error, so the
/// failure path is testable.
#[derive(Debug)]
pub struct AVPictureInPictureController {
    player: Option<AVPlayer>,
    state: PiPState,
    fail_next: Option<String>,
    events: Vec<String>,
}

impl Default for AVPictureInPictureController {
    fn default() -> Self {
        Self::new()
    }
}

impl AVPictureInPictureController {
    pub fn new() -> Self {
        Self {
            player: None,
            state: PiPState::Inactive,
            fail_next: None,
            events: Vec::new(),
        }
    }

    /// PiP is supported on iPhone and iPad in the model.
    pub fn is_picture_in_picture_supported() -> bool {
        true
    }

    pub fn set_player(&mut self, player: AVPlayer) {
        self.player = Some(player);
    }

    pub fn is_picture_in_picture_active(&self) -> bool {
        self.state == PiPState::Active
    }

    /// A start is possible when a ready player is attached and
    /// PiP is not already active.
    pub fn is_picture_in_picture_possible(&self) -> bool {
        match &self.player {
            Some(player) => {
                player.item.status == avfoundation::PlayerStatus::ReadyToPlay
                    && self.state == PiPState::Inactive
            }
            None => false,
        }
    }

    /// Make the next `start_picture_in_picture` fail with
    /// `error`, recording the delegate failure event.
    pub fn set_fail_next_start(&mut self, error: &str) {
        self.fail_next = Some(error.to_string());
    }

    pub fn start_picture_in_picture(&mut self) -> Result<(), MediaFrameworksError> {
        if self.state == PiPState::Active {
            return Err(MediaFrameworksError::AlreadyActive);
        }
        if let Some(error) = self.fail_next.take() {
            self.events.push(format!(
                "pictureInPictureController:failedToStartPictureInPictureWithError:{error}"
            ));
            return Err(MediaFrameworksError::InvalidImage(error));
        }
        if !self.is_picture_in_picture_possible() {
            let reason = if self.player.is_none() {
                "no player"
            } else {
                "player not ready"
            };
            self.events.push(format!(
                "pictureInPictureController:failedToStartPictureInPictureWithError:{reason}"
            ));
            return Err(if self.player.is_none() {
                MediaFrameworksError::NoPlayer
            } else {
                MediaFrameworksError::PlayerNotReady
            });
        }
        self.events
            .push("pictureInPictureControllerWillStartPictureInPicture:".to_string());
        self.state = PiPState::Active;
        self.events
            .push("pictureInPictureControllerDidStartPictureInPicture:".to_string());
        Ok(())
    }

    pub fn stop_picture_in_picture(&mut self) -> Result<(), MediaFrameworksError> {
        if self.state != PiPState::Active {
            return Err(MediaFrameworksError::NotActive);
        }
        self.events
            .push("pictureInPictureControllerWillStopPictureInPicture:".to_string());
        self.state = PiPState::Inactive;
        self.events
            .push("pictureInPictureControllerDidStopPictureInPicture:".to_string());
        Ok(())
    }

    /// Delegate events recorded so far, in order.
    pub fn events(&self) -> &[String] {
        &self.events
    }

    pub fn take_events(&mut self) -> Vec<String> {
        std::mem::take(&mut self.events)
    }
}


/// `AVCaptureDeviceDescriptor`: device type handle, localized name handle, unique ID handle held real as set. No device is described and no capture device is present.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureDeviceDescriptor {
    device_type: u64,
    localized_name: u64,
    unique_id: u64,
}

impl AVCaptureDeviceDescriptor {
    pub fn new() -> Self { Self::default() }
    pub fn set_device_type(&mut self, value: u64) { self.device_type = value; }
    pub fn device_type(&self) -> u64 { self.device_type }
    pub fn set_localized_name(&mut self, value: u64) { self.localized_name = value; }
    pub fn localized_name(&self) -> u64 { self.localized_name }
    pub fn set_unique_id(&mut self, value: u64) { self.unique_id = value; }
    pub fn unique_id(&self) -> u64 { self.unique_id }
    pub fn description(&self) -> String {
        format!("<AVCaptureDeviceDescriptor: deviceType={} localizedName={} uniqueID={}>", self.device_type, self.localized_name, self.unique_id)
    }
}

/// `AVCaptureDeviceDirectionCoordinator`: view handle, device types handle, device directions handle held real as set. No direction is coordinated and no capture device is present.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureDeviceDirectionCoordinator {
    view: u64,
    device_types: u64,
    device_directions: u64,
}

impl AVCaptureDeviceDirectionCoordinator {
    pub fn new() -> Self { Self::default() }
    pub fn set_view(&mut self, value: u64) { self.view = value; }
    pub fn view(&self) -> u64 { self.view }
    pub fn set_device_types(&mut self, value: u64) { self.device_types = value; }
    pub fn device_types(&self) -> u64 { self.device_types }
    pub fn set_device_directions(&mut self, value: u64) { self.device_directions = value; }
    pub fn device_directions(&self) -> u64 { self.device_directions }
    pub fn description(&self) -> String {
        format!("<AVCaptureDeviceDirectionCoordinator: view={} deviceTypes={} deviceDirections={}>", self.view, self.device_types, self.device_directions)
    }
}

/// `AVCaptureDeviceDirectionMap`: backward facing device descriptors handle, forward facing device descriptors handle held real as set. No direction is mapped and no capture device is present.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureDeviceDirectionMap {
    backward_facing_device_descriptors: u64,
    forward_facing_device_descriptors: u64,
}

impl AVCaptureDeviceDirectionMap {
    pub fn new() -> Self { Self::default() }
    pub fn set_backward_facing_device_descriptors(&mut self, value: u64) { self.backward_facing_device_descriptors = value; }
    pub fn backward_facing_device_descriptors(&self) -> u64 { self.backward_facing_device_descriptors }
    pub fn set_forward_facing_device_descriptors(&mut self, value: u64) { self.forward_facing_device_descriptors = value; }
    pub fn forward_facing_device_descriptors(&self) -> u64 { self.forward_facing_device_descriptors }
    pub fn description(&self) -> String {
        format!("<AVCaptureDeviceDirectionMap: backwardFacingDeviceDescriptors={} forwardFacingDeviceDescriptors={}>", self.backward_facing_device_descriptors, self.forward_facing_device_descriptors)
    }
}

/// `AVCaptureEvent`: phase handle, should play sound handle held real as set. No event is delivered and no sound is played.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureEvent {
    phase: u64,
    should_play_sound: u64,
}

impl AVCaptureEvent {
    pub fn new() -> Self { Self::default() }
    pub fn set_phase(&mut self, value: u64) { self.phase = value; }
    pub fn phase(&self) -> u64 { self.phase }
    pub fn set_should_play_sound(&mut self, value: u64) { self.should_play_sound = value; }
    pub fn should_play_sound(&self) -> u64 { self.should_play_sound }
    pub fn description(&self) -> String {
        format!("<AVCaptureEvent: phase={} shouldPlaySound={}>", self.phase, self.should_play_sound)
    }
}

/// `AVCaptureEventInteraction`: default capture sound disabled handle, enabled handle held real as set. No interaction is installed and no event is handled.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureEventInteraction {
    default_capture_sound_disabled: u64,
    is_enabled: u64,
}

impl AVCaptureEventInteraction {
    pub fn new() -> Self { Self::default() }
    pub fn set_default_capture_sound_disabled(&mut self, value: u64) { self.default_capture_sound_disabled = value; }
    pub fn default_capture_sound_disabled(&self) -> u64 { self.default_capture_sound_disabled }
    pub fn set_is_enabled(&mut self, value: u64) { self.is_enabled = value; }
    pub fn is_enabled(&self) -> u64 { self.is_enabled }
    pub fn description(&self) -> String {
        format!("<AVCaptureEventInteraction: defaultCaptureSoundDisabled={} isEnabled={}>", self.default_capture_sound_disabled, self.is_enabled)
    }
}

/// `AVCaptureEventSound`: camera shutter handle, begin video recording handle held real as set. No sound is played and no recording is started.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureEventSound {
    camera_shutter: u64,
    begin_video_recording: u64,
}

impl AVCaptureEventSound {
    pub fn new() -> Self { Self::default() }
    pub fn set_camera_shutter(&mut self, value: u64) { self.camera_shutter = value; }
    pub fn camera_shutter(&self) -> u64 { self.camera_shutter }
    pub fn set_begin_video_recording(&mut self, value: u64) { self.begin_video_recording = value; }
    pub fn begin_video_recording(&self) -> u64 { self.begin_video_recording }
    pub fn description(&self) -> String {
        format!("<AVCaptureEventSound: cameraShutter={} beginVideoRecording={}>", self.camera_shutter, self.begin_video_recording)
    }
}

/// `AVContentProposal`: title handle, url handle held real as set. No proposal is presented and no content is loaded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVContentProposal {
    title: u64,
    url: u64,
}

impl AVContentProposal {
    pub fn new() -> Self { Self::default() }
    pub fn set_title(&mut self, value: u64) { self.title = value; }
    pub fn title(&self) -> u64 { self.title }
    pub fn set_url(&mut self, value: u64) { self.url = value; }
    pub fn url(&self) -> u64 { self.url }
    pub fn description(&self) -> String {
        format!("<AVContentProposal: title={} url={}>", self.title, self.url)
    }
}

/// `AVDisplayManager`: preferred display criteria handle, display criteria matching enabled handle held real as set. No display mode is switched and no criteria are applied.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVDisplayManager {
    preferred_display_criteria: u64,
    is_display_criteria_matching_enabled: u64,
}

impl AVDisplayManager {
    pub fn new() -> Self { Self::default() }
    pub fn set_preferred_display_criteria(&mut self, value: u64) { self.preferred_display_criteria = value; }
    pub fn preferred_display_criteria(&self) -> u64 { self.preferred_display_criteria }
    pub fn set_is_display_criteria_matching_enabled(&mut self, value: u64) { self.is_display_criteria_matching_enabled = value; }
    pub fn is_display_criteria_matching_enabled(&self) -> u64 { self.is_display_criteria_matching_enabled }
    pub fn description(&self) -> String {
        format!("<AVDisplayManager: preferredDisplayCriteria={} isDisplayCriteriaMatchingEnabled={}>", self.preferred_display_criteria, self.is_display_criteria_matching_enabled)
    }
}

/// `AVGroupExperienceCoordinator`: session handle, group experience handle held real as set. No session is coordinated and no group experience is started.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVGroupExperienceCoordinator {
    session: u64,
    group_experience: u64,
}

impl AVGroupExperienceCoordinator {
    pub fn new() -> Self { Self::default() }
    pub fn set_session(&mut self, value: u64) { self.session = value; }
    pub fn session(&self) -> u64 { self.session }
    pub fn set_group_experience(&mut self, value: u64) { self.group_experience = value; }
    pub fn group_experience(&self) -> u64 { self.group_experience }
    pub fn description(&self) -> String {
        format!("<AVGroupExperienceCoordinator: session={} groupExperience={}>", self.session, self.group_experience)
    }
}

/// `AVInputPickerInteraction`: audio session handle, delegate handle held real as set. No picker is presented and no input is picked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVInputPickerInteraction {
    audio_session: u64,
    delegate: u64,
}

impl AVInputPickerInteraction {
    pub fn new() -> Self { Self::default() }
    pub fn set_audio_session(&mut self, value: u64) { self.audio_session = value; }
    pub fn audio_session(&self) -> u64 { self.audio_session }
    pub fn set_delegate(&mut self, value: u64) { self.delegate = value; }
    pub fn delegate(&self) -> u64 { self.delegate }
    pub fn description(&self) -> String {
        format!("<AVInputPickerInteraction: audioSession={} delegate={}>", self.audio_session, self.delegate)
    }
}

/// `AVInterfaceAlbumArtwork`: url handle, content type handle held real as set. No artwork is loaded and no image is shown.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVInterfaceAlbumArtwork {
    url: u64,
    content_type: u64,
}

impl AVInterfaceAlbumArtwork {
    pub fn new() -> Self { Self::default() }
    pub fn set_url(&mut self, value: u64) { self.url = value; }
    pub fn url(&self) -> u64 { self.url }
    pub fn set_content_type(&mut self, value: u64) { self.content_type = value; }
    pub fn content_type(&self) -> u64 { self.content_type }
    pub fn description(&self) -> String {
        format!("<AVInterfaceAlbumArtwork: url={} contentType={}>", self.url, self.content_type)
    }
}

/// `AVInterfaceMediaSelectionOptionSource`: display name handle, identifier handle held real as set. No option is selected and no media is played.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVInterfaceMediaSelectionOptionSource {
    display_name: u64,
    identifier: u64,
}

impl AVInterfaceMediaSelectionOptionSource {
    pub fn new() -> Self { Self::default() }
    pub fn set_display_name(&mut self, value: u64) { self.display_name = value; }
    pub fn display_name(&self) -> u64 { self.display_name }
    pub fn set_identifier(&mut self, value: u64) { self.identifier = value; }
    pub fn identifier(&self) -> u64 { self.identifier }
    pub fn description(&self) -> String {
        format!("<AVInterfaceMediaSelectionOptionSource: displayName={} identifier={}>", self.display_name, self.identifier)
    }
}

/// `AVInterfaceMetadata`: title handle, subtitle handle held real as set. No metadata is presented and no artwork is loaded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVInterfaceMetadata {
    title: u64,
    subtitle: u64,
}

impl AVInterfaceMetadata {
    pub fn new() -> Self { Self::default() }
    pub fn set_title(&mut self, value: u64) { self.title = value; }
    pub fn title(&self) -> u64 { self.title }
    pub fn set_subtitle(&mut self, value: u64) { self.subtitle = value; }
    pub fn subtitle(&self) -> u64 { self.subtitle }
    pub fn description(&self) -> String {
        format!("<AVInterfaceMetadata: title={} subtitle={}>", self.title, self.subtitle)
    }
}

/// `AVInterfaceMetadataTemplate`: title handle, subtitle handle held real as set. No template is presented and no artwork is loaded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVInterfaceMetadataTemplate {
    title: u64,
    subtitle: u64,
}

impl AVInterfaceMetadataTemplate {
    pub fn new() -> Self { Self::default() }
    pub fn set_title(&mut self, value: u64) { self.title = value; }
    pub fn title(&self) -> u64 { self.title }
    pub fn set_subtitle(&mut self, value: u64) { self.subtitle = value; }
    pub fn subtitle(&self) -> u64 { self.subtitle }
    pub fn description(&self) -> String {
        format!("<AVInterfaceMetadataTemplate: title={} subtitle={}>", self.title, self.subtitle)
    }
}

/// `AVInterfaceTimelineSegment`: identifier handle, auxiliary content handle held real as set. No segment is marked and no playback is controlled.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVInterfaceTimelineSegment {
    identifier: u64,
    auxiliary_content: u64,
}

impl AVInterfaceTimelineSegment {
    pub fn new() -> Self { Self::default() }
    pub fn set_identifier(&mut self, value: u64) { self.identifier = value; }
    pub fn identifier(&self) -> u64 { self.identifier }
    pub fn set_auxiliary_content(&mut self, value: u64) { self.auxiliary_content = value; }
    pub fn auxiliary_content(&self) -> u64 { self.auxiliary_content }
    pub fn description(&self) -> String {
        format!("<AVInterfaceTimelineSegment: identifier={} auxiliaryContent={}>", self.identifier, self.auxiliary_content)
    }
}

/// `AVInterstitialTimeRange`: time range handle, identifier handle held real as set. No interstitial is scheduled and no playback is controlled.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVInterstitialTimeRange {
    time_range: u64,
    identifier: u64,
}

impl AVInterstitialTimeRange {
    pub fn new() -> Self { Self::default() }
    pub fn set_time_range(&mut self, value: u64) { self.time_range = value; }
    pub fn time_range(&self) -> u64 { self.time_range }
    pub fn set_identifier(&mut self, value: u64) { self.identifier = value; }
    pub fn identifier(&self) -> u64 { self.identifier }
    pub fn description(&self) -> String {
        format!("<AVInterstitialTimeRange: timeRange={} identifier={}>", self.time_range, self.identifier)
    }
}

/// `AVLegibleMediaOptionsMenuController`: player handle, delegate handle held real as set. No menu is presented and no option is selected.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVLegibleMediaOptionsMenuController {
    player: u64,
    delegate: u64,
}

impl AVLegibleMediaOptionsMenuController {
    pub fn new() -> Self { Self::default() }
    pub fn set_player(&mut self, value: u64) { self.player = value; }
    pub fn player(&self) -> u64 { self.player }
    pub fn set_delegate(&mut self, value: u64) { self.delegate = value; }
    pub fn delegate(&self) -> u64 { self.delegate }
    pub fn description(&self) -> String {
        format!("<AVLegibleMediaOptionsMenuController: player={} delegate={}>", self.player, self.delegate)
    }
}

/// `AVNavigationMarkersGroup`: title handle, timed navigation markers handle held real as set. No navigation markers are shown and no playback is controlled.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVNavigationMarkersGroup {
    title: u64,
    timed_navigation_markers: u64,
}

impl AVNavigationMarkersGroup {
    pub fn new() -> Self { Self::default() }
    pub fn set_title(&mut self, value: u64) { self.title = value; }
    pub fn title(&self) -> u64 { self.title }
    pub fn set_timed_navigation_markers(&mut self, value: u64) { self.timed_navigation_markers = value; }
    pub fn timed_navigation_markers(&self) -> u64 { self.timed_navigation_markers }
    pub fn description(&self) -> String {
        format!("<AVNavigationMarkersGroup: title={} timedNavigationMarkers={}>", self.title, self.timed_navigation_markers)
    }
}

/// `AVPictureInPictureControllerContentSource`: active video call source view handle, active video call content view controller handle held real as set. No picture in picture is started and no video call is presented.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPictureInPictureControllerContentSource {
    active_video_call_source_view: u64,
    active_video_call_content_view_controller: u64,
}

impl AVPictureInPictureControllerContentSource {
    pub fn new() -> Self { Self::default() }
    pub fn set_active_video_call_source_view(&mut self, value: u64) { self.active_video_call_source_view = value; }
    pub fn active_video_call_source_view(&self) -> u64 { self.active_video_call_source_view }
    pub fn set_active_video_call_content_view_controller(&mut self, value: u64) { self.active_video_call_content_view_controller = value; }
    pub fn active_video_call_content_view_controller(&self) -> u64 { self.active_video_call_content_view_controller }
    pub fn description(&self) -> String {
        format!("<AVPictureInPictureControllerContentSource: activeVideoCallSourceView={} activeVideoCallContentViewController={}>", self.active_video_call_source_view, self.active_video_call_content_view_controller)
    }
}

/// `AVPlaybackSpeed`: localized name handle, localized numeric name handle held real as set. No playback speed is applied and no playback is controlled.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlaybackSpeed {
    localized_name: u64,
    localized_numeric_name: u64,
}

impl AVPlaybackSpeed {
    pub fn new() -> Self { Self::default() }
    pub fn set_localized_name(&mut self, value: u64) { self.localized_name = value; }
    pub fn localized_name(&self) -> u64 { self.localized_name }
    pub fn set_localized_numeric_name(&mut self, value: u64) { self.localized_numeric_name = value; }
    pub fn localized_numeric_name(&self) -> u64 { self.localized_numeric_name }
    pub fn description(&self) -> String {
        format!("<AVPlaybackSpeed: localizedName={} localizedNumericName={}>", self.localized_name, self.localized_numeric_name)
    }
}

/// `AVPlaybackUserInterfaceContentArtwork`: artwork url handle, content type handle held real as set. No artwork is loaded and no image is shown.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlaybackUserInterfaceContentArtwork {
    artwork_url: u64,
    content_type: u64,
}

impl AVPlaybackUserInterfaceContentArtwork {
    pub fn new() -> Self { Self::default() }
    pub fn set_artwork_url(&mut self, value: u64) { self.artwork_url = value; }
    pub fn artwork_url(&self) -> u64 { self.artwork_url }
    pub fn set_content_type(&mut self, value: u64) { self.content_type = value; }
    pub fn content_type(&self) -> u64 { self.content_type }
    pub fn description(&self) -> String {
        format!("<AVPlaybackUserInterfaceContentArtwork: artworkUrl={} contentType={}>", self.artwork_url, self.content_type)
    }
}

/// `AVPlaybackUserInterfaceContentMetadata`: title handle, subtitle handle held real as set. No metadata is shown and no playback interface is presented.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlaybackUserInterfaceContentMetadata {
    title: u64,
    subtitle: u64,
}

impl AVPlaybackUserInterfaceContentMetadata {
    pub fn new() -> Self { Self::default() }
    pub fn set_title(&mut self, value: u64) { self.title = value; }
    pub fn title(&self) -> u64 { self.title }
    pub fn set_subtitle(&mut self, value: u64) { self.subtitle = value; }
    pub fn subtitle(&self) -> u64 { self.subtitle }
    pub fn description(&self) -> String {
        format!("<AVPlaybackUserInterfaceContentMetadata: title={} subtitle={}>", self.title, self.subtitle)
    }
}

/// `AVPlaybackUserInterfaceContentMetadataTemplate`: artworkRepresentations handle, videoProperties handle held real as set. No template is applied and no metadata is shown.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlaybackUserInterfaceContentMetadataTemplate {
    artwork_representations: u64,
    video_properties: u64,
}

impl AVPlaybackUserInterfaceContentMetadataTemplate {
    pub fn new() -> Self { Self::default() }
    pub fn set_artwork_representations(&mut self, value: u64) { self.artwork_representations = value; }
    pub fn artwork_representations(&self) -> u64 { self.artwork_representations }
    pub fn set_video_properties(&mut self, value: u64) { self.video_properties = value; }
    pub fn video_properties(&self) -> u64 { self.video_properties }
    pub fn description(&self) -> String {
        format!("<AVPlaybackUserInterfaceContentMetadataTemplate: artworkRepresentations={} videoProperties={}>", self.artwork_representations, self.video_properties)
    }
}

/// `AVPlaybackUserInterfaceContentVideoProperties`: presentationWidth handle, presentationHeight handle held real as set. No video is shown and no playback interface is presented.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlaybackUserInterfaceContentVideoProperties {
    presentation_width: u64,
    presentation_height: u64,
}

impl AVPlaybackUserInterfaceContentVideoProperties {
    pub fn new() -> Self { Self::default() }
    pub fn set_presentation_width(&mut self, value: u64) { self.presentation_width = value; }
    pub fn presentation_width(&self) -> u64 { self.presentation_width }
    pub fn set_presentation_height(&mut self, value: u64) { self.presentation_height = value; }
    pub fn presentation_height(&self) -> u64 { self.presentation_height }
    pub fn description(&self) -> String {
        format!("<AVPlaybackUserInterfaceContentVideoProperties: presentationWidth={} presentationHeight={}>", self.presentation_width, self.presentation_height)
    }
}

/// `AVPlaybackUserInterfaceMediaSelectionOption`: displayName handle, identifier handle held real as set. No media selection is shown and no option is chosen.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlaybackUserInterfaceMediaSelectionOption {
    display_name: u64,
    identifier: u64,
}

impl AVPlaybackUserInterfaceMediaSelectionOption {
    pub fn new() -> Self { Self::default() }
    pub fn set_display_name(&mut self, value: u64) { self.display_name = value; }
    pub fn display_name(&self) -> u64 { self.display_name }
    pub fn set_identifier(&mut self, value: u64) { self.identifier = value; }
    pub fn identifier(&self) -> u64 { self.identifier }
    pub fn description(&self) -> String {
        format!("<AVPlaybackUserInterfaceMediaSelectionOption: displayName={} identifier={}>", self.display_name, self.identifier)
    }
}

/// `AVPlaybackUserInterfacePlaybackPosition`: position handle, hostTime handle held real as set. No playback position is shown and no playback is moved.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlaybackUserInterfacePlaybackPosition {
    position: u64,
    host_time: u64,
}

impl AVPlaybackUserInterfacePlaybackPosition {
    pub fn new() -> Self { Self::default() }
    pub fn set_position(&mut self, value: u64) { self.position = value; }
    pub fn position(&self) -> u64 { self.position }
    pub fn set_host_time(&mut self, value: u64) { self.host_time = value; }
    pub fn host_time(&self) -> u64 { self.host_time }
    pub fn description(&self) -> String {
        format!("<AVPlaybackUserInterfacePlaybackPosition: position={} hostTime={}>", self.position, self.host_time)
    }
}

/// `AVPlaybackUserInterfaceTimelineSegment`: timeRange handle, identifier handle held real as set. No timeline segment is shown and no segment is marked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlaybackUserInterfaceTimelineSegment {
    time_range: u64,
    identifier: u64,
}

impl AVPlaybackUserInterfaceTimelineSegment {
    pub fn new() -> Self { Self::default() }
    pub fn set_time_range(&mut self, value: u64) { self.time_range = value; }
    pub fn time_range(&self) -> u64 { self.time_range }
    pub fn set_identifier(&mut self, value: u64) { self.identifier = value; }
    pub fn identifier(&self) -> u64 { self.identifier }
    pub fn description(&self) -> String {
        format!("<AVPlaybackUserInterfaceTimelineSegment: timeRange={} identifier={}>", self.time_range, self.identifier)
    }
}

/// `AVPortalViewport`: aspectRatio handle held real as set. No portal viewport is shown and no portal is opened.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPortalViewport {
    aspect_ratio: u64,
}

impl AVPortalViewport {
    pub fn new() -> Self { Self::default() }
    pub fn set_aspect_ratio(&mut self, value: u64) { self.aspect_ratio = value; }
    pub fn aspect_ratio(&self) -> u64 { self.aspect_ratio }
    pub fn description(&self) -> String {
        format!("<AVPortalViewport: aspectRatio={}>", self.aspect_ratio)
    }
}

/// `AVViewport`: portal handle held real as set. No viewport is shown and no portal is opened.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVViewport {
    portal: u64,
}

impl AVViewport {
    pub fn new() -> Self { Self::default() }
    pub fn set_portal(&mut self, value: u64) { self.portal = value; }
    pub fn portal(&self) -> u64 { self.portal }
    pub fn description(&self) -> String {
        format!("<AVViewport: portal={}>", self.portal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use avfoundation::{AVAsset, AVPlayerItem, AVVideoPerformanceMetrics};

    fn ready_player(duration: f64) -> AVPlayer {
        let asset = AVAsset::new(duration, vec![]);
        AVPlayer::new(AVPlayerItem::new(asset))
    }

    #[test]
    fn player_view_controller_plays_and_seeks() {
        let mut vc = AVPlayerViewController::new();
        assert!(!vc.ready_for_display());
        assert!(matches!(vc.play(), Err(MediaFrameworksError::NoPlayer)));
        vc.set_player(ready_player(10.0));
        assert!(vc.ready_for_display());
        vc.play().unwrap();
        assert!(vc.is_playing());
        vc.advance(4.0);
        assert_eq!(vc.current_time(), 4.0);
        vc.seek(2.0);
        assert_eq!(vc.current_time(), 2.0);
        vc.pause();
        assert!(!vc.is_playing());
    }

    #[test]
    fn player_view_controller_rejects_unready_item() {
        let mut vc = AVPlayerViewController::new();
        let asset = AVAsset::new(0.0, vec![]);
        vc.set_player(AVPlayer::new(AVPlayerItem::new(asset)));
        assert!(!vc.ready_for_display());
        assert!(matches!(
            vc.play(),
            Err(MediaFrameworksError::PlayerNotReady)
        ));
    }

    #[test]
    fn pip_start_stop_records_delegate_events_in_order() {
        let mut pip = AVPictureInPictureController::new();
        assert!(AVPictureInPictureController::is_picture_in_picture_supported());
        assert!(!pip.is_picture_in_picture_possible());
        assert!(matches!(
            pip.start_picture_in_picture(),
            Err(MediaFrameworksError::NoPlayer)
        ));
        pip.set_player(ready_player(10.0));
        assert!(pip.is_picture_in_picture_possible());
        pip.start_picture_in_picture().unwrap();
        assert!(pip.is_picture_in_picture_active());
        assert!(!pip.is_picture_in_picture_possible());
        assert!(matches!(
            pip.start_picture_in_picture(),
            Err(MediaFrameworksError::AlreadyActive)
        ));
        pip.stop_picture_in_picture().unwrap();
        assert!(!pip.is_picture_in_picture_active());
        assert!(matches!(
            pip.stop_picture_in_picture(),
            Err(MediaFrameworksError::NotActive)
        ));
        assert_eq!(
            pip.events(),
            [
                "pictureInPictureController:failedToStartPictureInPictureWithError:no player",
                "pictureInPictureControllerWillStartPictureInPicture:",
                "pictureInPictureControllerDidStartPictureInPicture:",
                "pictureInPictureControllerWillStopPictureInPicture:",
                "pictureInPictureControllerDidStopPictureInPicture:",
            ]
        );
    }

    #[test]
    fn pip_fail_next_start_reports_the_error() {
        let mut pip = AVPictureInPictureController::new();
        pip.set_player(ready_player(10.0));
        pip.set_fail_next_start("audio session interrupted");
        let err = pip.start_picture_in_picture().unwrap_err();
        assert!(matches!(err, MediaFrameworksError::InvalidImage(_)));
        assert!(!pip.is_picture_in_picture_active());
        assert_eq!(
            pip.events(),
            ["pictureInPictureController:failedToStartPictureInPictureWithError:audio session interrupted"]
        );
        // The failure is one-shot: the next start works.
        pip.start_picture_in_picture().unwrap();
        assert!(pip.is_picture_in_picture_active());
    }

    #[test]
    fn video_performance_metrics_and_capture_device_descriptor_hold_real_values() {
        let mut subject = AVVideoPerformanceMetrics::new();
        assert_eq!(subject.total_number_of_frames(), 0);
        assert_eq!(subject.number_of_dropped_frames(), 0);
        assert_eq!(subject.total_frame_delay(), 0);
        subject.set_total_number_of_frames(11);
        assert_eq!(subject.total_number_of_frames(), 11);
        subject.set_number_of_dropped_frames(22);
        assert_eq!(subject.number_of_dropped_frames(), 22);
        subject.set_total_frame_delay(33);
        assert_eq!(subject.total_frame_delay(), 33);
        subject.set_total_number_of_frames(0);
        assert_eq!(subject.total_number_of_frames(), 0);
        subject.set_number_of_dropped_frames(0);
        assert_eq!(subject.number_of_dropped_frames(), 0);
        subject.set_total_frame_delay(0);
        assert_eq!(subject.total_frame_delay(), 0);
        assert!(subject.description().contains("AVVideoPerformanceMetrics"));
        let mut other = AVCaptureDeviceDescriptor::new();
        assert_eq!(other.device_type(), 0);
        assert_eq!(other.localized_name(), 0);
        assert_eq!(other.unique_id(), 0);
        other.set_device_type(11);
        assert_eq!(other.device_type(), 11);
        other.set_localized_name(22);
        assert_eq!(other.localized_name(), 22);
        other.set_unique_id(33);
        assert_eq!(other.unique_id(), 33);
        other.set_device_type(0);
        assert_eq!(other.device_type(), 0);
        other.set_localized_name(0);
        assert_eq!(other.localized_name(), 0);
        other.set_unique_id(0);
        assert_eq!(other.unique_id(), 0);
        assert!(other.description().contains("AVCaptureDeviceDescriptor"));
    }

    #[test]
    fn capture_device_direction_coordinator_and_capture_device_direction_map_hold_real_values() {
        let mut subject = AVCaptureDeviceDirectionCoordinator::new();
        assert_eq!(subject.view(), 0);
        assert_eq!(subject.device_types(), 0);
        assert_eq!(subject.device_directions(), 0);
        subject.set_view(11);
        assert_eq!(subject.view(), 11);
        subject.set_device_types(22);
        assert_eq!(subject.device_types(), 22);
        subject.set_device_directions(33);
        assert_eq!(subject.device_directions(), 33);
        subject.set_view(0);
        assert_eq!(subject.view(), 0);
        subject.set_device_types(0);
        assert_eq!(subject.device_types(), 0);
        subject.set_device_directions(0);
        assert_eq!(subject.device_directions(), 0);
        assert!(subject.description().contains("AVCaptureDeviceDirectionCoordinator"));
        let mut other = AVCaptureDeviceDirectionMap::new();
        assert_eq!(other.backward_facing_device_descriptors(), 0);
        assert_eq!(other.forward_facing_device_descriptors(), 0);
        other.set_backward_facing_device_descriptors(11);
        assert_eq!(other.backward_facing_device_descriptors(), 11);
        other.set_forward_facing_device_descriptors(22);
        assert_eq!(other.forward_facing_device_descriptors(), 22);
        other.set_backward_facing_device_descriptors(0);
        assert_eq!(other.backward_facing_device_descriptors(), 0);
        other.set_forward_facing_device_descriptors(0);
        assert_eq!(other.forward_facing_device_descriptors(), 0);
        assert!(other.description().contains("AVCaptureDeviceDirectionMap"));
    }

    #[test]
    fn capture_event_and_capture_event_interaction_hold_real_values() {
        let mut subject = AVCaptureEvent::new();
        assert_eq!(subject.phase(), 0);
        assert_eq!(subject.should_play_sound(), 0);
        subject.set_phase(11);
        assert_eq!(subject.phase(), 11);
        subject.set_should_play_sound(22);
        assert_eq!(subject.should_play_sound(), 22);
        subject.set_phase(0);
        assert_eq!(subject.phase(), 0);
        subject.set_should_play_sound(0);
        assert_eq!(subject.should_play_sound(), 0);
        assert!(subject.description().contains("AVCaptureEvent"));
        let mut other = AVCaptureEventInteraction::new();
        assert_eq!(other.default_capture_sound_disabled(), 0);
        assert_eq!(other.is_enabled(), 0);
        other.set_default_capture_sound_disabled(11);
        assert_eq!(other.default_capture_sound_disabled(), 11);
        other.set_is_enabled(22);
        assert_eq!(other.is_enabled(), 22);
        other.set_default_capture_sound_disabled(0);
        assert_eq!(other.default_capture_sound_disabled(), 0);
        other.set_is_enabled(0);
        assert_eq!(other.is_enabled(), 0);
        assert!(other.description().contains("AVCaptureEventInteraction"));
    }

    #[test]
    fn capture_event_sound_and_content_proposal_hold_real_values() {
        let mut subject = AVCaptureEventSound::new();
        assert_eq!(subject.camera_shutter(), 0);
        assert_eq!(subject.begin_video_recording(), 0);
        subject.set_camera_shutter(11);
        assert_eq!(subject.camera_shutter(), 11);
        subject.set_begin_video_recording(22);
        assert_eq!(subject.begin_video_recording(), 22);
        subject.set_camera_shutter(0);
        assert_eq!(subject.camera_shutter(), 0);
        subject.set_begin_video_recording(0);
        assert_eq!(subject.begin_video_recording(), 0);
        assert!(subject.description().contains("AVCaptureEventSound"));
        let mut other = AVContentProposal::new();
        assert_eq!(other.title(), 0);
        assert_eq!(other.url(), 0);
        other.set_title(11);
        assert_eq!(other.title(), 11);
        other.set_url(22);
        assert_eq!(other.url(), 22);
        other.set_title(0);
        assert_eq!(other.title(), 0);
        other.set_url(0);
        assert_eq!(other.url(), 0);
        assert!(other.description().contains("AVContentProposal"));
    }

    #[test]
    fn display_manager_and_group_experience_coordinator_hold_real_values() {
        let mut subject = AVDisplayManager::new();
        assert_eq!(subject.preferred_display_criteria(), 0);
        assert_eq!(subject.is_display_criteria_matching_enabled(), 0);
        subject.set_preferred_display_criteria(11);
        assert_eq!(subject.preferred_display_criteria(), 11);
        subject.set_is_display_criteria_matching_enabled(22);
        assert_eq!(subject.is_display_criteria_matching_enabled(), 22);
        subject.set_preferred_display_criteria(0);
        assert_eq!(subject.preferred_display_criteria(), 0);
        subject.set_is_display_criteria_matching_enabled(0);
        assert_eq!(subject.is_display_criteria_matching_enabled(), 0);
        assert!(subject.description().contains("AVDisplayManager"));
        let mut other = AVGroupExperienceCoordinator::new();
        assert_eq!(other.session(), 0);
        assert_eq!(other.group_experience(), 0);
        other.set_session(11);
        assert_eq!(other.session(), 11);
        other.set_group_experience(22);
        assert_eq!(other.group_experience(), 22);
        other.set_session(0);
        assert_eq!(other.session(), 0);
        other.set_group_experience(0);
        assert_eq!(other.group_experience(), 0);
        assert!(other.description().contains("AVGroupExperienceCoordinator"));
    }

    #[test]
    fn input_picker_interaction_and_interface_album_artwork_hold_real_values() {
        let mut subject = AVInputPickerInteraction::new();
        assert_eq!(subject.audio_session(), 0);
        assert_eq!(subject.delegate(), 0);
        subject.set_audio_session(11);
        assert_eq!(subject.audio_session(), 11);
        subject.set_delegate(22);
        assert_eq!(subject.delegate(), 22);
        subject.set_audio_session(0);
        assert_eq!(subject.audio_session(), 0);
        subject.set_delegate(0);
        assert_eq!(subject.delegate(), 0);
        assert!(subject.description().contains("AVInputPickerInteraction"));
        let mut other = AVInterfaceAlbumArtwork::new();
        assert_eq!(other.url(), 0);
        assert_eq!(other.content_type(), 0);
        other.set_url(11);
        assert_eq!(other.url(), 11);
        other.set_content_type(22);
        assert_eq!(other.content_type(), 22);
        other.set_url(0);
        assert_eq!(other.url(), 0);
        other.set_content_type(0);
        assert_eq!(other.content_type(), 0);
        assert!(other.description().contains("AVInterfaceAlbumArtwork"));
    }

    #[test]
    fn interface_media_selection_option_source_and_interface_metadata_hold_real_values() {
        let mut subject = AVInterfaceMediaSelectionOptionSource::new();
        assert_eq!(subject.display_name(), 0);
        assert_eq!(subject.identifier(), 0);
        subject.set_display_name(11);
        assert_eq!(subject.display_name(), 11);
        subject.set_identifier(22);
        assert_eq!(subject.identifier(), 22);
        subject.set_display_name(0);
        assert_eq!(subject.display_name(), 0);
        subject.set_identifier(0);
        assert_eq!(subject.identifier(), 0);
        assert!(subject.description().contains("AVInterfaceMediaSelectionOptionSource"));
        let mut other = AVInterfaceMetadata::new();
        assert_eq!(other.title(), 0);
        assert_eq!(other.subtitle(), 0);
        other.set_title(11);
        assert_eq!(other.title(), 11);
        other.set_subtitle(22);
        assert_eq!(other.subtitle(), 22);
        other.set_title(0);
        assert_eq!(other.title(), 0);
        other.set_subtitle(0);
        assert_eq!(other.subtitle(), 0);
        assert!(other.description().contains("AVInterfaceMetadata"));
    }


    #[test]
    fn interface_metadata_template_and_interface_timeline_segment_hold_real_values() {
        let mut subject = AVInterfaceMetadataTemplate::new();
        assert_eq!(subject.title(), 0);
        assert_eq!(subject.subtitle(), 0);
        subject.set_title(11);
        assert_eq!(subject.title(), 11);
        subject.set_subtitle(22);
        assert_eq!(subject.subtitle(), 22);
        subject.set_title(0);
        assert_eq!(subject.title(), 0);
        subject.set_subtitle(0);
        assert_eq!(subject.subtitle(), 0);
        assert!(subject.description().contains("AVInterfaceMetadataTemplate"));
        let mut other = AVInterfaceTimelineSegment::new();
        assert_eq!(other.identifier(), 0);
        assert_eq!(other.auxiliary_content(), 0);
        other.set_identifier(11);
        assert_eq!(other.identifier(), 11);
        other.set_auxiliary_content(22);
        assert_eq!(other.auxiliary_content(), 22);
        other.set_identifier(0);
        assert_eq!(other.identifier(), 0);
        other.set_auxiliary_content(0);
        assert_eq!(other.auxiliary_content(), 0);
        assert!(other.description().contains("AVInterfaceTimelineSegment"));
    }


    #[test]
    fn interstitial_time_range_and_legible_media_options_menu_controller_hold_real_values() {
        let mut subject = AVInterstitialTimeRange::new();
        assert_eq!(subject.time_range(), 0);
        assert_eq!(subject.identifier(), 0);
        subject.set_time_range(11);
        assert_eq!(subject.time_range(), 11);
        subject.set_identifier(22);
        assert_eq!(subject.identifier(), 22);
        subject.set_time_range(0);
        assert_eq!(subject.time_range(), 0);
        subject.set_identifier(0);
        assert_eq!(subject.identifier(), 0);
        assert!(subject.description().contains("AVInterstitialTimeRange"));
        let mut other = AVLegibleMediaOptionsMenuController::new();
        assert_eq!(other.player(), 0);
        assert_eq!(other.delegate(), 0);
        other.set_player(11);
        assert_eq!(other.player(), 11);
        other.set_delegate(22);
        assert_eq!(other.delegate(), 22);
        other.set_player(0);
        assert_eq!(other.player(), 0);
        other.set_delegate(0);
        assert_eq!(other.delegate(), 0);
        assert!(other.description().contains("AVLegibleMediaOptionsMenuController"));
    }

    #[test]
    fn navigation_markers_group_and_picture_in_picture_controller_content_source_hold_real_values() {
        let mut subject = AVNavigationMarkersGroup::new();
        assert_eq!(subject.title(), 0);
        assert_eq!(subject.timed_navigation_markers(), 0);
        subject.set_title(11);
        assert_eq!(subject.title(), 11);
        subject.set_timed_navigation_markers(22);
        assert_eq!(subject.timed_navigation_markers(), 22);
        subject.set_title(0);
        assert_eq!(subject.title(), 0);
        subject.set_timed_navigation_markers(0);
        assert_eq!(subject.timed_navigation_markers(), 0);
        assert!(subject.description().contains("AVNavigationMarkersGroup"));
        let mut other = AVPictureInPictureControllerContentSource::new();
        assert_eq!(other.active_video_call_source_view(), 0);
        assert_eq!(other.active_video_call_content_view_controller(), 0);
        other.set_active_video_call_source_view(11);
        assert_eq!(other.active_video_call_source_view(), 11);
        other.set_active_video_call_content_view_controller(22);
        assert_eq!(other.active_video_call_content_view_controller(), 22);
        other.set_active_video_call_source_view(0);
        assert_eq!(other.active_video_call_source_view(), 0);
        other.set_active_video_call_content_view_controller(0);
        assert_eq!(other.active_video_call_content_view_controller(), 0);
        assert!(other.description().contains("AVPictureInPictureControllerContentSource"));
    }

    #[test]
    fn playback_speed_and_playback_user_interface_content_artwork_hold_real_values() {
        let mut subject = AVPlaybackSpeed::new();
        assert_eq!(subject.localized_name(), 0);
        assert_eq!(subject.localized_numeric_name(), 0);
        subject.set_localized_name(11);
        assert_eq!(subject.localized_name(), 11);
        subject.set_localized_numeric_name(22);
        assert_eq!(subject.localized_numeric_name(), 22);
        subject.set_localized_name(0);
        assert_eq!(subject.localized_name(), 0);
        subject.set_localized_numeric_name(0);
        assert_eq!(subject.localized_numeric_name(), 0);
        assert!(subject.description().contains("AVPlaybackSpeed"));
        let mut other = AVPlaybackUserInterfaceContentArtwork::new();
        assert_eq!(other.artwork_url(), 0);
        assert_eq!(other.content_type(), 0);
        other.set_artwork_url(11);
        assert_eq!(other.artwork_url(), 11);
        other.set_content_type(22);
        assert_eq!(other.content_type(), 22);
        other.set_artwork_url(0);
        assert_eq!(other.artwork_url(), 0);
        other.set_content_type(0);
        assert_eq!(other.content_type(), 0);
        assert!(other.description().contains("AVPlaybackUserInterfaceContentArtwork"));
    }


    #[test]
    fn playback_user_interface_content_metadata_and_playback_user_interface_content_metadata_template_hold_real_values() {
        let mut subject = AVPlaybackUserInterfaceContentMetadata::new();
        assert_eq!(subject.title(), 0);
        assert_eq!(subject.subtitle(), 0);
        subject.set_title(11);
        assert_eq!(subject.title(), 11);
        subject.set_subtitle(22);
        assert_eq!(subject.subtitle(), 22);
        subject.set_title(0);
        assert_eq!(subject.title(), 0);
        subject.set_subtitle(0);
        assert_eq!(subject.subtitle(), 0);
        assert!(subject.description().contains("AVPlaybackUserInterfaceContentMetadata"));
        let mut other = AVPlaybackUserInterfaceContentMetadataTemplate::new();
        assert_eq!(other.artwork_representations(), 0);
        assert_eq!(other.video_properties(), 0);
        other.set_artwork_representations(11);
        assert_eq!(other.artwork_representations(), 11);
        other.set_video_properties(22);
        assert_eq!(other.video_properties(), 22);
        other.set_artwork_representations(0);
        assert_eq!(other.artwork_representations(), 0);
        other.set_video_properties(0);
        assert_eq!(other.video_properties(), 0);
        assert!(other.description().contains("AVPlaybackUserInterfaceContentMetadataTemplate"));
    }


    #[test]
    fn playback_user_interface_content_video_properties_and_playback_user_interface_media_selection_option_hold_real_values() {
        let mut subject = AVPlaybackUserInterfaceContentVideoProperties::new();
        assert_eq!(subject.presentation_width(), 0);
        assert_eq!(subject.presentation_height(), 0);
        subject.set_presentation_width(11);
        assert_eq!(subject.presentation_width(), 11);
        subject.set_presentation_height(22);
        assert_eq!(subject.presentation_height(), 22);
        subject.set_presentation_width(0);
        assert_eq!(subject.presentation_width(), 0);
        subject.set_presentation_height(0);
        assert_eq!(subject.presentation_height(), 0);
        assert!(subject.description().contains("AVPlaybackUserInterfaceContentVideoProperties"));
        let mut other = AVPlaybackUserInterfaceMediaSelectionOption::new();
        assert_eq!(other.display_name(), 0);
        assert_eq!(other.identifier(), 0);
        other.set_display_name(11);
        assert_eq!(other.display_name(), 11);
        other.set_identifier(22);
        assert_eq!(other.identifier(), 22);
        other.set_display_name(0);
        assert_eq!(other.display_name(), 0);
        other.set_identifier(0);
        assert_eq!(other.identifier(), 0);
        assert!(other.description().contains("AVPlaybackUserInterfaceMediaSelectionOption"));
    }

    #[test]
    fn playback_user_interface_playback_position_and_playback_user_interface_timeline_segment_hold_real_values() {
        let mut subject = AVPlaybackUserInterfacePlaybackPosition::new();
        assert_eq!(subject.position(), 0);
        assert_eq!(subject.host_time(), 0);
        subject.set_position(11);
        assert_eq!(subject.position(), 11);
        subject.set_host_time(22);
        assert_eq!(subject.host_time(), 22);
        subject.set_position(0);
        assert_eq!(subject.position(), 0);
        subject.set_host_time(0);
        assert_eq!(subject.host_time(), 0);
        assert!(subject.description().contains("AVPlaybackUserInterfacePlaybackPosition"));
        let mut other = AVPlaybackUserInterfaceTimelineSegment::new();
        assert_eq!(other.time_range(), 0);
        assert_eq!(other.identifier(), 0);
        other.set_time_range(11);
        assert_eq!(other.time_range(), 11);
        other.set_identifier(22);
        assert_eq!(other.identifier(), 22);
        other.set_time_range(0);
        assert_eq!(other.time_range(), 0);
        other.set_identifier(0);
        assert_eq!(other.identifier(), 0);
        assert!(other.description().contains("AVPlaybackUserInterfaceTimelineSegment"));
    }

    #[test]
    fn portal_viewport_and_viewport_hold_real_values() {
        let mut subject = AVPortalViewport::new();
        assert_eq!(subject.aspect_ratio(), 0);
        subject.set_aspect_ratio(11);
        assert_eq!(subject.aspect_ratio(), 11);
        subject.set_aspect_ratio(0);
        assert_eq!(subject.aspect_ratio(), 0);
        assert!(subject.description().contains("AVPortalViewport"));
        let mut other = AVViewport::new();
        assert_eq!(other.portal(), 0);
        other.set_portal(22);
        assert_eq!(other.portal(), 22);
        other.set_portal(0);
        assert_eq!(other.portal(), 0);
        assert!(other.description().contains("AVViewport"));
    }

}
