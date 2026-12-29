//! AVFoundation-compatible audio session, players, assets, and capture.
//!
//! Milestone 7. All state is real Rust state: sample counts give
//! durations, play/pause/stop move a position clock, loops wrap.
//! No audio is produced on this VM: there is no audio device here,
//! so playback time advances only through `advance()`, which tests
//! and the host drive. Nothing here claims to make sound.
//!
//! The `audio_output` module adds the output path: a bridge with
//! the AAudio create/start/stop state machine, a sine generator,
//! and a WAV file sink for verification.

pub mod audio_codecs;
pub mod audio_file;
pub mod audio_output;
pub mod audio_played;
pub mod audio_queue;
pub mod decode;
pub mod mp4;
pub mod pcm_format;
pub mod engine;
pub mod export;
pub mod queue;
pub mod recorder;
pub mod round2;
pub mod round3;
pub mod round4;
pub mod round5;
pub mod round6;
pub mod round7;
pub mod round8;
pub mod round9;
pub mod round10;
pub mod round11;
pub mod round12;
pub mod round13;
pub mod round14;
pub mod round15;
pub mod round16;
pub mod route_picker;
pub mod speech;
pub mod system_sounds;
pub mod video;

pub use audio_output::{
    AudioTimeStamp, DeviceClock, FnHostClock, HostClock, MonotonicHostClock,
    DEFAULT_PERIOD_FRAMES,
};
pub use audio_played::{
    buffer_audible, combined_summary, AudioPath, AudioPlayedLog, AudioPlayedSummary, PathCounts,
};
pub use audio_queue::{
    AudioQueueError, AudioQueueTable, AudioStreamFormat, DecodedPcmSource, FrameSource,
    OfflineRenderOutcome,
};
pub use engine::{AVAudioEngine, AVAudioMixerNode, AVAudioPlayerNode, AVAudioUnit};
pub use pcm_format::{convert_pcm, PcmConverter, PcmError, PcmFormat, SampleFormat};
pub use export::{
    AVAssetExportSession, AVAssetExportSessionStatus, AVAssetReader, AVAssetReaderStatus,
    AVAssetWriter, AVAssetWriterStatus,
};
pub use queue::{AVPlayerLayer, AVQueuePlayer, VideoGravity};
pub use recorder::{AVAudioRecorder, RecorderSettings};
pub use round2::{
    AudioSessionManager, CaptureController, CompositionExporter, EngineGraph, QueueController,
    RecorderSession, RoutePickerController, SpeechQueue, VideoTrackReader,
};
pub use route_picker::AVRoutePickerView;
pub use speech::{AVSpeechSynthesizer, AVSpeechUtterance, SpeechEvent};
pub use audio_codecs::AudioCodec;
pub use audio_file::{AudioFile, AudioFileError, AudioFileFormat, ExtAudioFile};
pub use system_sounds::{
    audio_session_property, decode_sound_bytes, decode_sound_bytes_detailed, fourcc,
    AudioSessionProperty, CompletionEvent, DecodedAudio, DecodedSound, PlayReceipt,
    RouteDescription, RoutePort, SoundInfo, SystemSoundError, SystemSoundTable,
    PROPERTY_AUDIO_ROUTE, PROPERTY_CURRENT_HARDWARE_ROUTE,
};
pub use video::{
    AVMediaComposition, AVVideoTrack, CapturedPhoto, ExportedComposition, TimeObserver,
    VideoFrame,
};

use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Debug, PartialEq)]
pub enum AVError {
    InvalidSampleRate(u32),
    InvalidChannels(u16),
    EmptyBuffer,
    UnknownTrack(u32),
    DuplicateInput(String),
    DuplicateOutput(String),
    EmptyName,
    NotReady,
    UnknownFrame(u32),
    UnknownObserver(u32),
    InvalidInterval(f64),
    UnknownRoute(String),
    NotRunning,
    MissingOutput(String),
    UnknownNode(u32),
    NotStarted,
    ExportFailed(String),
}

impl fmt::Display for AVError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSampleRate(r) => write!(f, "invalid sample rate {r}"),
            Self::InvalidChannels(c) => write!(f, "invalid channel count {c}"),
            Self::EmptyBuffer => write!(f, "audio buffer is empty"),
            Self::UnknownTrack(id) => write!(f, "unknown track {id}"),
            Self::DuplicateInput(n) => write!(f, "input {n} is already added"),
            Self::DuplicateOutput(n) => write!(f, "output {n} is already added"),
            Self::EmptyName => write!(f, "input or output name is empty"),
            Self::NotReady => write!(f, "player item is not ready to play"),
            Self::UnknownFrame(i) => write!(f, "unknown video frame {i}"),
            Self::UnknownObserver(id) => write!(f, "unknown time observer {id}"),
            Self::InvalidInterval(i) => write!(f, "invalid observer interval {i}"),
            Self::UnknownRoute(r) => write!(f, "unknown audio route {r}"),
            Self::NotRunning => write!(f, "capture session is not running"),
            Self::MissingOutput(o) => write!(f, "capture session has no {o} output"),
            Self::UnknownNode(id) => write!(f, "unknown audio node {id}"),
            Self::NotStarted => write!(f, "operation requires a started session"),
            Self::ExportFailed(m) => write!(f, "export failed: {m}"),
        }
    }
}

impl std::error::Error for AVError {}

/// AVAudioSession categories. Default is SoloAmbient, as on iOS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioSessionCategory {
    Ambient,
    SoloAmbient,
    Playback,
    Record,
    PlayAndRecord,
    MultiRoute,
}

/// An audio output route. AirPlay is a mock route: the session
/// records the selection, but no device is reached from this VM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AudioSessionRoute {
    BuiltInSpeaker,
    AirPlay(String),
    Bluetooth(String),
}

impl AudioSessionRoute {
    pub fn name(&self) -> String {
        match self {
            Self::BuiltInSpeaker => "Built-in Speaker".to_string(),
            Self::AirPlay(name) => format!("AirPlay: {name}"),
            Self::Bluetooth(name) => format!("Bluetooth: {name}"),
        }
    }
}

/// AVAudioSession: category, mode, activation. No audio routing
/// happens here; this is the session state guest code reads and sets.
#[derive(Debug, Clone)]
pub struct AVAudioSession {
    pub category: AudioSessionCategory,
    pub mode: String,
    pub active: bool,
    pub other_audio_playing: bool,
    pub route: AudioSessionRoute,
}

impl AVAudioSession {
    pub fn new() -> Self {
        Self {
            category: AudioSessionCategory::SoloAmbient,
            mode: "default".to_string(),
            active: false,
            other_audio_playing: false,
            route: AudioSessionRoute::BuiltInSpeaker,
        }
    }

    pub fn set_category(&mut self, category: AudioSessionCategory) {
        self.category = category;
    }

    pub fn set_mode(&mut self, mode: &str) {
        self.mode = mode.to_string();
    }

    pub fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    /// The routes a guest can select. AirPlay and Bluetooth
    /// entries are fixed mock devices; selecting one records
    /// the route, it does not open a connection.
    pub fn available_routes() -> Vec<AudioSessionRoute> {
        vec![
            AudioSessionRoute::BuiltInSpeaker,
            AudioSessionRoute::AirPlay("Living Room TV".to_string()),
            AudioSessionRoute::Bluetooth("Headphones".to_string()),
        ]
    }

    pub fn current_route(&self) -> &AudioSessionRoute {
        &self.route
    }

    pub fn set_route(&mut self, route: AudioSessionRoute) -> Result<(), AVError> {
        if !Self::available_routes().contains(&route) {
            return Err(AVError::UnknownRoute(route.name()));
        }
        self.route = route;
        Ok(())
    }
}

impl Default for AVAudioSession {
    fn default() -> Self {
        Self::new()
    }
}

/// One `audioPlayerDidFinishPlaying` delivery. The player identity
/// and playback generation are captured when the event is enqueued,
/// not when it is delivered: enqueueing is the retain. Releasing
/// (dropping) the player after enqueue therefore still delivers the
/// event exactly once, which is the lifetime rule real AVFoundation
/// follows when it hands the finished event to the main thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioPlayerFinishedEvent {
    pub player_id: u64,
    pub generation: u64,
    pub successfully: bool,
}

/// The dispatch queue finished events wait on. A player owns one and
/// hands out clones of the handle (`AVAudioPlayer::finished_queue`);
/// the handle keeps queued events alive after the player is dropped,
/// modelling the retain taken at enqueue time. Delivery is explicit:
/// `drain` is the main-thread turn that runs the delegate callback.
#[derive(Debug, Clone, Default)]
pub struct AudioFinishedQueue {
    events: Arc<Mutex<VecDeque<AudioPlayerFinishedEvent>>>,
}

impl AudioFinishedQueue {
    pub fn new() -> Self {
        Self::default()
    }

    fn enqueue(&self, event: AudioPlayerFinishedEvent) {
        self.events.lock().unwrap().push_back(event);
    }

    pub fn pending(&self) -> usize {
        self.events.lock().unwrap().len()
    }

    /// Deliver every queued event, oldest first. Each event is
    /// delivered once; a second drain returns nothing new.
    pub fn drain(&self) -> Vec<AudioPlayerFinishedEvent> {
        self.events.lock().unwrap().drain(..).collect()
    }
}

static NEXT_PLAYER_ID: AtomicU64 = AtomicU64::new(1);

/// AVAudioPlayer over an in-memory PCM buffer. Duration comes from
/// the sample count, sample rate, and channel count. `advance`
/// moves the position clock while playing; a real audio clock does
/// not exist on this VM.
///
/// Natural end of playback enqueues exactly one finished event on
/// the player's `AudioFinishedQueue`; `stop` and `pause` enqueue
/// none, and loops enqueue none until the final pass ends. Once
/// `begin_dealloc` has run, a finished event is dropped instead of
/// enqueued: an event must never be created for a player already
/// being torn down, but one enqueued before teardown still
/// delivers.
#[derive(Debug, Clone)]
pub struct AVAudioPlayer {
    id: u64,
    samples: Vec<i16>,
    sample_rate: u32,
    channels: u16,
    playing: bool,
    current_time: f64,
    volume: f32,
    pan: f32,
    number_of_loops: i32,
    loops_played: u32,
    generation: u64,
    pass_active: bool,
    finished_enqueued: bool,
    dealloc_begun: bool,
    finished_queue: AudioFinishedQueue,
}

impl AVAudioPlayer {
    pub fn new_pcm(
        samples: Vec<i16>,
        sample_rate: u32,
        channels: u16,
    ) -> Result<Self, AVError> {
        if sample_rate == 0 {
            return Err(AVError::InvalidSampleRate(sample_rate));
        }
        if channels == 0 {
            return Err(AVError::InvalidChannels(channels));
        }
        if samples.is_empty() {
            return Err(AVError::EmptyBuffer);
        }
        Ok(Self {
            id: NEXT_PLAYER_ID.fetch_add(1, Ordering::Relaxed),
            samples,
            sample_rate,
            channels,
            playing: false,
            current_time: 0.0,
            volume: 1.0,
            pan: 0.0,
            number_of_loops: 0,
            loops_played: 0,
            generation: 0,
            pass_active: false,
            finished_enqueued: false,
            dealloc_begun: false,
            finished_queue: AudioFinishedQueue::new(),
        })
    }

    fn frame_count(&self) -> usize {
        self.samples.len() / self.channels as usize
    }

    pub fn duration(&self) -> f64 {
        self.frame_count() as f64 / self.sample_rate as f64
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn channels(&self) -> u16 {
        self.channels
    }

    pub fn is_playing(&self) -> bool {
        self.playing
    }

    pub fn current_time(&self) -> f64 {
        self.current_time
    }

    pub fn volume(&self) -> f32 {
        self.volume
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
    }

    pub fn pan(&self) -> f32 {
        self.pan
    }

    pub fn set_pan(&mut self, pan: f32) {
        self.pan = pan.clamp(-1.0, 1.0);
    }

    pub fn number_of_loops(&self) -> i32 {
        self.number_of_loops
    }

    pub fn set_number_of_loops(&mut self, loops: i32) {
        self.number_of_loops = loops;
    }

    pub fn loops_played(&self) -> u32 {
        self.loops_played
    }

    pub fn prepare_to_play(&self) -> bool {
        self.duration() > 0.0
    }

    /// This player's identity, captured into finished events.
    pub fn player_id(&self) -> u64 {
        self.id
    }

    /// Playback generation: bumps each time playback starts from a
    /// stopped or finished state, so a finished event names the
    /// exact playback pass that ended.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Handle to the queue finished events are delivered from.
    /// Holding it keeps enqueued events deliverable after this
    /// player is dropped.
    pub fn finished_queue(&self) -> AudioFinishedQueue {
        self.finished_queue.clone()
    }

    /// Mark teardown as begun (the dealloc entry point). A natural
    /// finish after this point enqueues nothing; an event enqueued
    /// before it still delivers.
    pub fn begin_dealloc(&mut self) {
        self.dealloc_begun = true;
        self.playing = false;
    }

    pub fn dealloc_begun(&self) -> bool {
        self.dealloc_begun
    }

    /// Enqueue the finished event for the current generation,
    /// capturing identity and generation now (the retain). Returns
    /// false when the event is dropped: dealloc already began, or
    /// this generation already enqueued its one event.
    fn enqueue_finished(&mut self) -> bool {
        if self.dealloc_begun || self.finished_enqueued {
            return false;
        }
        self.finished_enqueued = true;
        self.finished_queue.enqueue(AudioPlayerFinishedEvent {
            player_id: self.id,
            generation: self.generation,
            successfully: true,
        });
        true
    }

    /// Starts playback. Returns false when there is nothing to play.
    pub fn play(&mut self) -> bool {
        if self.duration() <= 0.0 || self.dealloc_begun {
            return false;
        }
        if self.current_time >= self.duration() {
            self.current_time = 0.0;
            self.loops_played = 0;
        }
        if !self.pass_active {
            self.pass_active = true;
            self.generation += 1;
            self.finished_enqueued = false;
        }
        self.playing = true;
        true
    }

    pub fn pause(&mut self) {
        self.playing = false;
    }

    pub fn stop(&mut self) {
        self.playing = false;
        self.pass_active = false;
        self.current_time = 0.0;
        self.loops_played = 0;
    }

    pub fn set_current_time(&mut self, time: f64) {
        self.current_time = time.clamp(0.0, self.duration());
    }

    /// Moves the position clock by `seconds` while playing. At the
    /// end of the buffer it loops while loops remain (or forever
    /// when number_of_loops is -1), otherwise playback ends
    /// naturally: it stops at the end and enqueues the one finished
    /// event for this pass (dropped if dealloc already began).
    pub fn advance(&mut self, seconds: f64) {
        if !self.playing || seconds <= 0.0 {
            return;
        }
        let duration = self.duration();
        if duration <= 0.0 {
            self.playing = false;
            return;
        }
        let mut t = self.current_time + seconds;
        let mut finished = false;
        while t >= duration {
            if self.number_of_loops == -1 || self.loops_played < self.number_of_loops as u32 {
                t -= duration;
                self.loops_played += 1;
            } else {
                t = duration;
                self.playing = false;
                finished = true;
                break;
            }
        }
        self.current_time = t;
        if finished {
            self.finish_playback();
        }
    }

    /// The natural-end entry point `advance` reaches at the end of
    /// the final pass, exposed so the host (and tests replaying the
    /// finish/dealloc race) can drive the exact enqueue moment.
    /// Ends playback and enqueues the finished event, capturing
    /// identity and generation at enqueue time. Returns false when
    /// the event is dropped because dealloc already began or this
    /// pass already enqueued its event.
    pub fn finish_playback(&mut self) -> bool {
        self.playing = false;
        self.pass_active = false;
        self.current_time = self.duration();
        self.enqueue_finished()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackKind {
    Audio,
    Video,
    Text,
}

#[derive(Debug, Clone)]
pub struct AVAssetTrack {
    pub id: u32,
    pub kind: TrackKind,
    pub duration: f64,
}

/// AVAsset: duration and tracks. No media is decoded here.
/// `load` marks the asset loaded; a fresh asset is not loaded
/// until the caller loads it.
#[derive(Debug, Clone)]
pub struct AVAsset {
    pub duration: f64,
    pub tracks: Vec<AVAssetTrack>,
    pub loaded: bool,
}

impl AVAsset {
    pub fn new(duration: f64, tracks: Vec<AVAssetTrack>) -> Self {
        Self {
            duration,
            tracks,
            loaded: false,
        }
    }

    /// Mark the asset loaded. Loading here is a state change,
    /// not a decode: the tracks are already in memory.
    pub fn load(&mut self) {
        self.loaded = true;
    }

    pub fn is_loaded(&self) -> bool {
        self.loaded
    }

    pub fn track_with_id(&self, id: u32) -> Result<&AVAssetTrack, AVError> {
        self.tracks
            .iter()
            .find(|t| t.id == id)
            .ok_or(AVError::UnknownTrack(id))
    }

    pub fn tracks_of_kind(&self, kind: TrackKind) -> Vec<&AVAssetTrack> {
        self.tracks.iter().filter(|t| t.kind == kind).collect()
    }
}


/// `AVAssetCache`: offline-playable flag plus media presentation language/settings and media selection option handles held real as set; queries record their argument handle and return the held handle. No media is downloaded or cached.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetCache {
    playable_offline: bool,
    presentation_languages: u64,
    presentation_settings: u64,
    selection_options: u64,
    last_query: u64,
}

impl AVAssetCache {
    pub fn new() -> Self { Self::default() }
    pub fn set_playable_offline(&mut self, value: bool) { self.playable_offline = value; }
    pub fn is_playable_offline(&self) -> bool { self.playable_offline }
    pub fn playable_offline(&self) -> bool { self.playable_offline }
    pub fn set_presentation_languages(&mut self, value: u64) { self.presentation_languages = value; }
    pub fn media_presentation_languages_for(&mut self, query: u64) -> u64 {
        self.last_query = query;
        self.presentation_languages
    }
    pub fn set_presentation_settings(&mut self, value: u64) { self.presentation_settings = value; }
    pub fn media_presentation_settings_for(&mut self, query: u64) -> u64 {
        self.last_query = query;
        self.presentation_settings
    }
    pub fn set_selection_options(&mut self, value: u64) { self.selection_options = value; }
    pub fn media_selection_options_in(&mut self, query: u64) -> u64 {
        self.last_query = query;
        self.selection_options
    }
    pub fn media_selection_options_in_media_selection_group(&mut self, query: u64) -> u64 {
        self.last_query = query;
        self.selection_options
    }
    pub fn last_query(&self) -> u64 { self.last_query }
    pub fn description(&self) -> String {
        format!("<AVAssetCache: playableOffline={}>", self.playable_offline)
    }
}


/// `AVAssetDownloadConfiguration`: asset/title/artwork/auxiliary/primary content handles, optimize and interstitial flags, and interstitial criteria/characteristic handles held real as set. No media is downloaded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetDownloadConfiguration {
    asset: u64,
    title: u64,
    artwork_data: u64,
    auxiliary_content_configurations: u64,
    primary_content_configuration: u64,
    optimizes_auxiliary: bool,
    downloads_interstitial: bool,
    interstitial_criteria: u64,
    interstitial_characteristic: u64,
}

impl AVAssetDownloadConfiguration {
    pub fn new() -> Self { Self::default() }
    pub fn new_with_asset(asset: u64, title: u64) -> Self {
        Self { asset, title, ..Self::default() }
    }
    pub fn download_configuration_with_asset(asset: u64, title: u64) -> Self {
        Self::new_with_asset(asset, title)
    }
    pub fn set_asset(&mut self, value: u64) { self.asset = value; }
    pub fn asset(&self) -> u64 { self.asset }
    pub fn set_title(&mut self, value: u64) { self.title = value; }
    pub fn title(&self) -> u64 { self.title }
    pub fn set_artwork_data(&mut self, value: u64) { self.artwork_data = value; }
    pub fn artwork_data(&self) -> u64 { self.artwork_data }
    pub fn set_auxiliary_content_configurations(&mut self, value: u64) { self.auxiliary_content_configurations = value; }
    pub fn auxiliary_content_configurations(&self) -> u64 { self.auxiliary_content_configurations }
    pub fn set_primary_content_configuration(&mut self, value: u64) { self.primary_content_configuration = value; }
    pub fn primary_content_configuration(&self) -> u64 { self.primary_content_configuration }
    pub fn set_optimizes_auxiliary_content_configurations(&mut self, value: bool) { self.optimizes_auxiliary = value; }
    pub fn optimizes_auxiliary_content_configurations(&self) -> bool { self.optimizes_auxiliary }
    pub fn set_downloads_interstitial_assets(&mut self, value: bool) { self.downloads_interstitial = value; }
    pub fn downloads_interstitial_assets(&self) -> bool { self.downloads_interstitial }
    pub fn set_interstitial_media_selection_criteria(&mut self, criteria: u64, characteristic: u64) {
        self.interstitial_criteria = criteria;
        self.interstitial_characteristic = characteristic;
    }
    pub fn interstitial_criteria(&self) -> u64 { self.interstitial_criteria }
    pub fn interstitial_characteristic(&self) -> u64 { self.interstitial_characteristic }
    pub fn description(&self) -> String {
        format!("<AVAssetDownloadConfiguration: asset={} title={}>", self.asset, self.title)
    }
}

/// `AVAssetDownloadContentConfiguration`: media selection and variant qualifier handles held real as set. No media is downloaded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetDownloadContentConfiguration {
    media_selections: u64,
    variant_qualifiers: u64,
}

impl AVAssetDownloadContentConfiguration {
    pub fn new() -> Self { Self::default() }
    pub fn set_media_selections(&mut self, value: u64) { self.media_selections = value; }
    pub fn media_selections(&self) -> u64 { self.media_selections }
    pub fn set_variant_qualifiers(&mut self, value: u64) { self.variant_qualifiers = value; }
    pub fn variant_qualifiers(&self) -> u64 { self.variant_qualifiers }
    pub fn description(&self) -> String {
        format!("<AVAssetDownloadContentConfiguration: mediaSelections={}>", self.media_selections)
    }
}

/// `AVAssetDownloadStorageManagementPolicy`: expiration date handle and priority held real as set. No media is downloaded or evicted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetDownloadStorageManagementPolicy {
    expiration_date: u64,
    priority: i64,
}

impl AVAssetDownloadStorageManagementPolicy {
    pub fn new() -> Self { Self::default() }
    pub fn new_with_expiration_date(expiration_date: u64, priority: i64) -> Self {
        Self { expiration_date, priority }
    }
    pub fn set_expiration_date(&mut self, value: u64) { self.expiration_date = value; }
    pub fn expiration_date(&self) -> u64 { self.expiration_date }
    pub fn set_priority(&mut self, value: i64) { self.priority = value; }
    pub fn priority(&self) -> i64 { self.priority }
    pub fn description(&self) -> String {
        format!("<AVAssetDownloadStorageManagementPolicy: expirationDate={} priority={}>", self.expiration_date, self.priority)
    }
}

/// `AVAssetDownloadStorageManager`: storage management policies held real per URL handle and per asset handle; setting a zero policy removes it. No media is downloaded or evicted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetDownloadStorageManager {
    url_policies: Vec<(u64, u64)>,
    asset_policies: Vec<(u64, u64)>,
}

impl AVAssetDownloadStorageManager {
    pub fn new() -> Self { Self::default() }
    pub fn shared_download_storage_manager() -> Self { Self::default() }
    pub fn shared() -> Self { Self::shared_download_storage_manager() }
    fn set_policy(map: &mut Vec<(u64, u64)>, policy: u64, key: u64) {
        map.retain(|(k, _)| *k != key);
        if policy != 0 { map.push((key, policy)); }
    }
    fn policy(map: &[(u64, u64)], key: u64) -> u64 {
        map.iter().find(|(k, _)| *k == key).map(|(_, v)| *v).unwrap_or(0)
    }
    pub fn set_storage_management_policy_for_url(&mut self, policy: u64, url: u64) {
        Self::set_policy(&mut self.url_policies, policy, url);
    }
    pub fn storage_management_policy_for_url(&self, url: u64) -> u64 {
        Self::policy(&self.url_policies, url)
    }
    pub fn set_storage_management_policy_for(&mut self, policy: u64, asset: u64) {
        Self::set_policy(&mut self.asset_policies, policy, asset);
    }
    pub fn storage_management_policy_for(&self, asset: u64) -> u64 {
        Self::policy(&self.asset_policies, asset)
    }
    pub fn url_policy_count(&self) -> usize { self.url_policies.len() }
    pub fn asset_policy_count(&self) -> usize { self.asset_policies.len() }
    pub fn description(&self) -> String {
        format!("<AVAssetDownloadStorageManager: urlPolicies={} assetPolicies={}>", self.url_policies.len(), self.asset_policies.len())
    }
}


/// `AVAssetExportSessionResumptionState`: configuration failure reason handle and resuming/configured flags held real as set. No export is resumed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetExportSessionResumptionState {
    configuration_failure_reason: u64,
    resuming_from_previous_state: bool,
    resumption_configured: bool,
}

impl AVAssetExportSessionResumptionState {
    pub fn new() -> Self { Self::default() }
    pub fn set_configuration_failure_reason(&mut self, value: u64) { self.configuration_failure_reason = value; }
    pub fn configuration_failure_reason(&self) -> u64 { self.configuration_failure_reason }
    pub fn set_resuming_from_previous_state(&mut self, value: bool) { self.resuming_from_previous_state = value; }
    pub fn resuming_from_previous_state(&self) -> bool { self.resuming_from_previous_state }
    pub fn set_resumption_configured(&mut self, value: bool) { self.resumption_configured = value; }
    pub fn resumption_configured(&self) -> bool { self.resumption_configured }
    pub fn description(&self) -> String {
        format!("<AVAssetExportSessionResumptionState: configurationFailureReason={} resumingFromPreviousState={} resumptionConfigured={}>", self.configuration_failure_reason, self.resuming_from_previous_state, self.resumption_configured)
    }
}

/// `AVAssetImageGenerator`: asset, aperture mode, video composition and custom compositor handles, preferred-transform flag, maximum size and time tolerances held real as set; generation requests are counted and return no image. No frame is decoded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetImageGenerator {
    asset: u64,
    aperture_mode: u64,
    applies_preferred_track_transform: bool,
    maximum_width: f64,
    maximum_height: f64,
    requested_time_tolerance_before: i64,
    requested_time_tolerance_after: i64,
    video_composition: u64,
    custom_video_compositor: u64,
    dynamic_range_policy: i64,
    generation_requests: u64,
    cancel_count: u64,
}

impl AVAssetImageGenerator {
    pub fn new() -> Self { Self::default() }
    pub fn new_with_asset(asset: u64) -> Self { Self { asset, ..Self::default() } }
    pub fn asset_image_generator_with_asset(asset: u64) -> Self { Self::new_with_asset(asset) }
    pub fn asset(&self) -> u64 { self.asset }
    pub fn set_aperture_mode(&mut self, value: u64) { self.aperture_mode = value; }
    pub fn aperture_mode(&self) -> u64 { self.aperture_mode }
    pub fn set_applies_preferred_track_transform(&mut self, value: bool) { self.applies_preferred_track_transform = value; }
    pub fn applies_preferred_track_transform(&self) -> bool { self.applies_preferred_track_transform }
    pub fn set_maximum_size(&mut self, width: f64, height: f64) { self.maximum_width = width; self.maximum_height = height; }
    pub fn maximum_size(&self) -> (f64, f64) { (self.maximum_width, self.maximum_height) }
    pub fn set_requested_time_tolerance_before(&mut self, value: i64) { self.requested_time_tolerance_before = value; }
    pub fn requested_time_tolerance_before(&self) -> i64 { self.requested_time_tolerance_before }
    pub fn set_requested_time_tolerance_after(&mut self, value: i64) { self.requested_time_tolerance_after = value; }
    pub fn requested_time_tolerance_after(&self) -> i64 { self.requested_time_tolerance_after }
    pub fn set_video_composition(&mut self, value: u64) { self.video_composition = value; }
    pub fn video_composition(&self) -> u64 { self.video_composition }
    pub fn set_custom_video_compositor(&mut self, value: u64) { self.custom_video_compositor = value; }
    pub fn custom_video_compositor(&self) -> u64 { self.custom_video_compositor }
    pub fn set_dynamic_range_policy(&mut self, value: i64) { self.dynamic_range_policy = value; }
    pub fn dynamic_range_policy(&self) -> i64 { self.dynamic_range_policy }
    pub fn copy_cg_image_at_time(&mut self, _time: i64) -> u64 { self.generation_requests += 1; 0 }
    pub fn generate_cg_images(&mut self, count: u64) { self.generation_requests += count; }
    pub fn generation_requests(&self) -> u64 { self.generation_requests }
    pub fn cancel_all_cg_image_generation(&mut self) { self.cancel_count += 1; }
    pub fn cancel_count(&self) -> u64 { self.cancel_count }
    pub fn description(&self) -> String {
        format!("<AVAssetImageGenerator: asset={} maximumSize={}x{} generationRequests={}>", self.asset, self.maximum_width, self.maximum_height, self.generation_requests)
    }
}

/// `AVAssetPlaybackAssistant`: asset and playback configuration options handles and load request count held real as set. No playback is configured.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetPlaybackAssistant {
    asset: u64,
    configuration_options: u64,
    load_request_count: i64,
}

impl AVAssetPlaybackAssistant {
    pub fn new() -> Self { Self::default() }
    pub fn new_with_asset(asset: u64) -> Self { Self { asset, ..Self::default() } }
    pub fn asset_playback_assistant_with_asset(asset: u64) -> Self { Self::new_with_asset(asset) }
    pub fn asset(&self) -> u64 { self.asset }
    pub fn set_configuration_options(&mut self, value: u64) { self.configuration_options = value; }
    pub fn configuration_options(&self) -> u64 { self.configuration_options }
    pub fn set_load_request_count(&mut self, value: i64) { self.load_request_count = value; }
    pub fn load_request_count(&self) -> i64 { self.load_request_count }
    pub fn description(&self) -> String {
        format!("<AVAssetPlaybackAssistant: asset={} configurationOptions={} loadRequestCount={}>", self.asset, self.configuration_options, self.load_request_count)
    }
}

/// `AVAssetReaderOutput`: media type handle, always-copies-sample-data, supports-random-access and configuration-final flags and sample buffer count held real as set. No sample is read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetReaderOutput {
    media_type: u64,
    always_copies_sample_data: bool,
    supports_random_access: bool,
    configuration_final: bool,
    sample_buffer_count: i64,
}

impl AVAssetReaderOutput {
    pub fn new() -> Self { Self::default() }
    pub fn set_media_type(&mut self, value: u64) { self.media_type = value; }
    pub fn media_type(&self) -> u64 { self.media_type }
    pub fn set_always_copies_sample_data(&mut self, value: bool) { self.always_copies_sample_data = value; }
    pub fn always_copies_sample_data(&self) -> bool { self.always_copies_sample_data }
    pub fn set_supports_random_access(&mut self, value: bool) { self.supports_random_access = value; }
    pub fn supports_random_access(&self) -> bool { self.supports_random_access }
    pub fn set_configuration_final(&mut self, value: bool) { self.configuration_final = value; }
    pub fn configuration_final(&self) -> bool { self.configuration_final }
    pub fn set_sample_buffer_count(&mut self, value: i64) { self.sample_buffer_count = value; }
    pub fn sample_buffer_count(&self) -> i64 { self.sample_buffer_count }
    pub fn description(&self) -> String {
        format!("<AVAssetReaderOutput: mediaType={} alwaysCopiesSampleData={} supportsRandomAccess={} configurationFinal={} sampleBufferCount={}>", self.media_type, self.always_copies_sample_data, self.supports_random_access, self.configuration_final, self.sample_buffer_count)
    }
}

/// `AVAssetReaderOutputCaptionAdaptor`: asset reader track output and validation delegate handles and caption group count held real as set. No caption group is read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetReaderOutputCaptionAdaptor {
    asset_reader_track_output: u64,
    validation_delegate: u64,
    caption_group_count: i64,
}

impl AVAssetReaderOutputCaptionAdaptor {
    pub fn new() -> Self { Self::default() }
    pub fn new_with_asset_reader_track_output(asset_reader_track_output: u64) -> Self { Self { asset_reader_track_output, ..Self::default() } }
    pub fn asset_reader_output_caption_adaptor_with_asset_reader_track_output(asset_reader_track_output: u64) -> Self { Self::new_with_asset_reader_track_output(asset_reader_track_output) }
    pub fn asset_reader_track_output(&self) -> u64 { self.asset_reader_track_output }
    pub fn set_validation_delegate(&mut self, value: u64) { self.validation_delegate = value; }
    pub fn validation_delegate(&self) -> u64 { self.validation_delegate }
    pub fn set_caption_group_count(&mut self, value: i64) { self.caption_group_count = value; }
    pub fn caption_group_count(&self) -> i64 { self.caption_group_count }
    pub fn description(&self) -> String {
        format!("<AVAssetReaderOutputCaptionAdaptor: assetReaderTrackOutput={} validationDelegate={} captionGroupCount={}>", self.asset_reader_track_output, self.validation_delegate, self.caption_group_count)
    }
}

/// `AVAssetReaderOutputMetadataAdaptor`: asset reader track output handle and timed metadata group count held real as set. No metadata group is read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetReaderOutputMetadataAdaptor {
    asset_reader_track_output: u64,
    timed_metadata_group_count: i64,
}

impl AVAssetReaderOutputMetadataAdaptor {
    pub fn new() -> Self { Self::default() }
    pub fn new_with_asset_reader_track_output(asset_reader_track_output: u64) -> Self { Self { asset_reader_track_output, ..Self::default() } }
    pub fn asset_reader_output_metadata_adaptor_with_asset_reader_track_output(asset_reader_track_output: u64) -> Self { Self::new_with_asset_reader_track_output(asset_reader_track_output) }
    pub fn asset_reader_track_output(&self) -> u64 { self.asset_reader_track_output }
    pub fn set_timed_metadata_group_count(&mut self, value: i64) { self.timed_metadata_group_count = value; }
    pub fn timed_metadata_group_count(&self) -> i64 { self.timed_metadata_group_count }
    pub fn description(&self) -> String {
        format!("<AVAssetReaderOutputMetadataAdaptor: assetReaderTrackOutput={} timedMetadataGroupCount={}>", self.asset_reader_track_output, self.timed_metadata_group_count)
    }
}

/// `AVAssetResourceLoader`: delegate and delegate queue handles and preloads-eligible-content-keys and sends-client-data flags held real as set. No resource is loaded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetResourceLoader {
    delegate: u64,
    delegate_queue: u64,
    preloads_eligible_content_keys: bool,
    sends_common_media_client_data_as_http_headers: bool,
}

impl AVAssetResourceLoader {
    pub fn new() -> Self { Self::default() }
    pub fn set_delegate(&mut self, value: u64) { self.delegate = value; }
    pub fn delegate(&self) -> u64 { self.delegate }
    pub fn set_delegate_queue(&mut self, value: u64) { self.delegate_queue = value; }
    pub fn delegate_queue(&self) -> u64 { self.delegate_queue }
    pub fn set_preloads_eligible_content_keys(&mut self, value: bool) { self.preloads_eligible_content_keys = value; }
    pub fn preloads_eligible_content_keys(&self) -> bool { self.preloads_eligible_content_keys }
    pub fn set_sends_common_media_client_data_as_http_headers(&mut self, value: bool) { self.sends_common_media_client_data_as_http_headers = value; }
    pub fn sends_common_media_client_data_as_http_headers(&self) -> bool { self.sends_common_media_client_data_as_http_headers }
    pub fn description(&self) -> String {
        format!("<AVAssetResourceLoader: delegate={} delegateQueue={} preloadsEligibleContentKeys={} sendsCommonMediaClientDataAsHTTPHeaders={}>", self.delegate, self.delegate_queue, self.preloads_eligible_content_keys, self.sends_common_media_client_data_as_http_headers)
    }
}

/// `AVAssetResourceLoadingContentInformationRequest`: content type, allowed content types and renewal date handles, content length and byte-range and entire-length flags held real as set. No resource is loaded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetResourceLoadingContentInformationRequest {
    content_type: u64,
    allowed_content_types: u64,
    renewal_date: u64,
    content_length: i64,
    byte_range_access_supported: bool,
    entire_length_available_on_demand: bool,
}

impl AVAssetResourceLoadingContentInformationRequest {
    pub fn new() -> Self { Self::default() }
    pub fn set_content_type(&mut self, value: u64) { self.content_type = value; }
    pub fn content_type(&self) -> u64 { self.content_type }
    pub fn set_allowed_content_types(&mut self, value: u64) { self.allowed_content_types = value; }
    pub fn allowed_content_types(&self) -> u64 { self.allowed_content_types }
    pub fn set_renewal_date(&mut self, value: u64) { self.renewal_date = value; }
    pub fn renewal_date(&self) -> u64 { self.renewal_date }
    pub fn set_content_length(&mut self, value: i64) { self.content_length = value; }
    pub fn content_length(&self) -> i64 { self.content_length }
    pub fn set_byte_range_access_supported(&mut self, value: bool) { self.byte_range_access_supported = value; }
    pub fn byte_range_access_supported(&self) -> bool { self.byte_range_access_supported }
    pub fn set_entire_length_available_on_demand(&mut self, value: bool) { self.entire_length_available_on_demand = value; }
    pub fn entire_length_available_on_demand(&self) -> bool { self.entire_length_available_on_demand }
    pub fn description(&self) -> String {
        format!("<AVAssetResourceLoadingContentInformationRequest: contentType={} allowedContentTypes={} renewalDate={} contentLength={} byteRangeAccessSupported={} entireLengthAvailableOnDemand={}>", self.content_type, self.allowed_content_types, self.renewal_date, self.content_length, self.byte_range_access_supported, self.entire_length_available_on_demand)
    }
}

/// `AVAssetResourceLoadingDataRequest`: requested offset, requested length and current offset, requests-all-data flag and responded data handle held real as set. No resource is loaded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetResourceLoadingDataRequest {
    requested_offset: i64,
    requested_length: i64,
    current_offset: i64,
    requests_all_data_to_end_of_resource: bool,
    responded_data: u64,
}

impl AVAssetResourceLoadingDataRequest {
    pub fn new() -> Self { Self::default() }
    pub fn set_requested_offset(&mut self, value: i64) { self.requested_offset = value; }
    pub fn requested_offset(&self) -> i64 { self.requested_offset }
    pub fn set_requested_length(&mut self, value: i64) { self.requested_length = value; }
    pub fn requested_length(&self) -> i64 { self.requested_length }
    pub fn set_current_offset(&mut self, value: i64) { self.current_offset = value; }
    pub fn current_offset(&self) -> i64 { self.current_offset }
    pub fn set_requests_all_data_to_end_of_resource(&mut self, value: bool) { self.requests_all_data_to_end_of_resource = value; }
    pub fn requests_all_data_to_end_of_resource(&self) -> bool { self.requests_all_data_to_end_of_resource }
    pub fn set_responded_data(&mut self, value: u64) { self.responded_data = value; }
    pub fn responded_data(&self) -> u64 { self.responded_data }
    pub fn description(&self) -> String {
        format!("<AVAssetResourceLoadingDataRequest: requestedOffset={} requestedLength={} currentOffset={} requestsAllDataToEndOfResource={} respondedData={}>", self.requested_offset, self.requested_length, self.current_offset, self.requests_all_data_to_end_of_resource, self.responded_data)
    }
}

/// `AVAssetResourceLoadingRequest`: request, content information request, data request, redirect, response and requestor handles and cancelled and finished flags held real as set. No resource is loaded and no content key is requested.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetResourceLoadingRequest {
    request: u64,
    content_information_request: u64,
    data_request: u64,
    redirect: u64,
    response: u64,
    requestor: u64,
    cancelled: bool,
    finished: bool,
}

impl AVAssetResourceLoadingRequest {
    pub fn new() -> Self { Self::default() }
    pub fn set_request(&mut self, value: u64) { self.request = value; }
    pub fn request(&self) -> u64 { self.request }
    pub fn set_content_information_request(&mut self, value: u64) { self.content_information_request = value; }
    pub fn content_information_request(&self) -> u64 { self.content_information_request }
    pub fn set_data_request(&mut self, value: u64) { self.data_request = value; }
    pub fn data_request(&self) -> u64 { self.data_request }
    pub fn set_redirect(&mut self, value: u64) { self.redirect = value; }
    pub fn redirect(&self) -> u64 { self.redirect }
    pub fn set_response(&mut self, value: u64) { self.response = value; }
    pub fn response(&self) -> u64 { self.response }
    pub fn set_requestor(&mut self, value: u64) { self.requestor = value; }
    pub fn requestor(&self) -> u64 { self.requestor }
    pub fn set_cancelled(&mut self, value: bool) { self.cancelled = value; }
    pub fn cancelled(&self) -> bool { self.cancelled }
    pub fn set_finished(&mut self, value: bool) { self.finished = value; }
    pub fn finished(&self) -> bool { self.finished }
    pub fn description(&self) -> String {
        format!("<AVAssetResourceLoadingRequest: request={} contentInformationRequest={} dataRequest={} redirect={} response={} requestor={} cancelled={} finished={}>", self.request, self.content_information_request, self.data_request, self.redirect, self.response, self.requestor, self.cancelled, self.finished)
    }
}

/// `AVAssetResourceLoadingRequestor`: provides-expired-session-reports flag held real as set. No session report is provided.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetResourceLoadingRequestor {
    provides_expired_session_reports: bool,
}

impl AVAssetResourceLoadingRequestor {
    pub fn new() -> Self { Self::default() }
    pub fn set_provides_expired_session_reports(&mut self, value: bool) { self.provides_expired_session_reports = value; }
    pub fn provides_expired_session_reports(&self) -> bool { self.provides_expired_session_reports }
    pub fn description(&self) -> String {
        format!("<AVAssetResourceLoadingRequestor: providesExpiredSessionReports={}>", self.provides_expired_session_reports)
    }
}

/// `AVAssetSegmentReport`: segment type and track reports handles held real as set. No segment is read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetSegmentReport {
    segment_type: u64,
    track_reports: u64,
}

impl AVAssetSegmentReport {
    pub fn new() -> Self { Self::default() }
    pub fn set_segment_type(&mut self, value: u64) { self.segment_type = value; }
    pub fn segment_type(&self) -> u64 { self.segment_type }
    pub fn set_track_reports(&mut self, value: u64) { self.track_reports = value; }
    pub fn track_reports(&self) -> u64 { self.track_reports }
    pub fn description(&self) -> String {
        format!("<AVAssetSegmentReport: segmentType={} trackReports={}>", self.segment_type, self.track_reports)
    }
}

/// `AVAssetSegmentReportSampleInformation`: sync-sample flag, length, offset and presentation timestamp held real as set. No sample is read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetSegmentReportSampleInformation {
    sync_sample: bool,
    length: i64,
    offset: i64,
    presentation_time_stamp: i64,
}

impl AVAssetSegmentReportSampleInformation {
    pub fn new() -> Self { Self::default() }
    pub fn set_sync_sample(&mut self, value: bool) { self.sync_sample = value; }
    pub fn sync_sample(&self) -> bool { self.sync_sample }
    pub fn set_length(&mut self, value: i64) { self.length = value; }
    pub fn length(&self) -> i64 { self.length }
    pub fn set_offset(&mut self, value: i64) { self.offset = value; }
    pub fn offset(&self) -> i64 { self.offset }
    pub fn set_presentation_time_stamp(&mut self, value: i64) { self.presentation_time_stamp = value; }
    pub fn presentation_time_stamp(&self) -> i64 { self.presentation_time_stamp }
    pub fn description(&self) -> String {
        format!("<AVAssetSegmentReportSampleInformation: syncSample={} length={} offset={} presentationTimeStamp={}>", self.sync_sample, self.length, self.offset, self.presentation_time_stamp)
    }
}

/// `AVAssetSegmentTrackReport`: media type and first video sample information handles, track ID, duration and earliest presentation timestamp held real as set. No segment is read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetSegmentTrackReport {
    media_type: u64,
    first_video_sample_information: u64,
    track_id: i64,
    duration: i64,
    earliest_presentation_time_stamp: i64,
}

impl AVAssetSegmentTrackReport {
    pub fn new() -> Self { Self::default() }
    pub fn set_media_type(&mut self, value: u64) { self.media_type = value; }
    pub fn media_type(&self) -> u64 { self.media_type }
    pub fn set_first_video_sample_information(&mut self, value: u64) { self.first_video_sample_information = value; }
    pub fn first_video_sample_information(&self) -> u64 { self.first_video_sample_information }
    pub fn set_track_id(&mut self, value: i64) { self.track_id = value; }
    pub fn track_id(&self) -> i64 { self.track_id }
    pub fn set_duration(&mut self, value: i64) { self.duration = value; }
    pub fn duration(&self) -> i64 { self.duration }
    pub fn set_earliest_presentation_time_stamp(&mut self, value: i64) { self.earliest_presentation_time_stamp = value; }
    pub fn earliest_presentation_time_stamp(&self) -> i64 { self.earliest_presentation_time_stamp }
    pub fn description(&self) -> String {
        format!("<AVAssetSegmentTrackReport: mediaType={} firstVideoSampleInformation={} trackID={} duration={} earliestPresentationTimeStamp={}>", self.media_type, self.first_video_sample_information, self.track_id, self.duration, self.earliest_presentation_time_stamp)
    }
}

/// `AVAssetTrackGroup`: track IDs handle held real as set. No track is assembled.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetTrackGroup {
    track_i_ds: u64,
}

impl AVAssetTrackGroup {
    pub fn new() -> Self { Self::default() }
    pub fn set_track_i_ds(&mut self, value: u64) { self.track_i_ds = value; }
    pub fn track_i_ds(&self) -> u64 { self.track_i_ds }
    pub fn description(&self) -> String {
        format!("<AVAssetTrackGroup: trackIDs={}>", self.track_i_ds)
    }
}

/// `AVAssetTrackPlan`: media type and segment configurations handles and assembly track ID held real as set. No track is assembled.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetTrackPlan {
    media_type: u64,
    segment_configurations: u64,
    assembly_track_id: i64,
}

impl AVAssetTrackPlan {
    pub fn new() -> Self { Self::default() }
    pub fn set_media_type(&mut self, value: u64) { self.media_type = value; }
    pub fn media_type(&self) -> u64 { self.media_type }
    pub fn set_segment_configurations(&mut self, value: u64) { self.segment_configurations = value; }
    pub fn segment_configurations(&self) -> u64 { self.segment_configurations }
    pub fn set_assembly_track_id(&mut self, value: i64) { self.assembly_track_id = value; }
    pub fn assembly_track_id(&self) -> i64 { self.assembly_track_id }
    pub fn description(&self) -> String {
        format!("<AVAssetTrackPlan: mediaType={} segmentConfigurations={} assemblyTrackID={}>", self.media_type, self.segment_configurations, self.assembly_track_id)
    }
}

/// `AVAssetTrackSegment`: empty flag and time mapping handle held real as set. No segment is read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetTrackSegment {
    empty: bool,
    time_mapping: u64,
}

impl AVAssetTrackSegment {
    pub fn new() -> Self { Self::default() }
    pub fn set_empty(&mut self, value: bool) { self.empty = value; }
    pub fn empty(&self) -> bool { self.empty }
    pub fn set_time_mapping(&mut self, value: u64) { self.time_mapping = value; }
    pub fn time_mapping(&self) -> u64 { self.time_mapping }
    pub fn description(&self) -> String {
        format!("<AVAssetTrackSegment: empty={} timeMapping={}>", self.empty, self.time_mapping)
    }
}

/// `AVAssetVariant`: URL, audio attributes and video attributes handles and average and peak bit rates held real as set. No variant is read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetVariant {
    url: u64,
    audio_attributes: u64,
    video_attributes: u64,
    average_bit_rate: i64,
    peak_bit_rate: i64,
}

impl AVAssetVariant {
    pub fn new() -> Self { Self::default() }
    pub fn set_url(&mut self, value: u64) { self.url = value; }
    pub fn url(&self) -> u64 { self.url }
    pub fn set_audio_attributes(&mut self, value: u64) { self.audio_attributes = value; }
    pub fn audio_attributes(&self) -> u64 { self.audio_attributes }
    pub fn set_video_attributes(&mut self, value: u64) { self.video_attributes = value; }
    pub fn video_attributes(&self) -> u64 { self.video_attributes }
    pub fn set_average_bit_rate(&mut self, value: i64) { self.average_bit_rate = value; }
    pub fn average_bit_rate(&self) -> i64 { self.average_bit_rate }
    pub fn set_peak_bit_rate(&mut self, value: i64) { self.peak_bit_rate = value; }
    pub fn peak_bit_rate(&self) -> i64 { self.peak_bit_rate }
    pub fn description(&self) -> String {
        format!("<AVAssetVariant: url={} audioAttributes={} videoAttributes={} averageBitRate={} peakBitRate={}>", self.url, self.audio_attributes, self.video_attributes, self.average_bit_rate, self.peak_bit_rate)
    }
}

/// `AVAssetVariantAudioAttributes`: format IDs and rendition-specific attributes handles held real as set. No variant is read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetVariantAudioAttributes {
    format_i_ds: u64,
    rendition_specific_attributes: u64,
}

impl AVAssetVariantAudioAttributes {
    pub fn new() -> Self { Self::default() }
    pub fn set_format_i_ds(&mut self, value: u64) { self.format_i_ds = value; }
    pub fn format_i_ds(&self) -> u64 { self.format_i_ds }
    pub fn set_rendition_specific_attributes(&mut self, value: u64) { self.rendition_specific_attributes = value; }
    pub fn rendition_specific_attributes(&self) -> u64 { self.rendition_specific_attributes }
    pub fn description(&self) -> String {
        format!("<AVAssetVariantAudioAttributes: formatIDs={} renditionSpecificAttributes={}>", self.format_i_ds, self.rendition_specific_attributes)
    }
}

/// `AVAssetVariantAudioRenditionSpecificAttributes`: channel count held real as set. No variant is read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetVariantAudioRenditionSpecificAttributes {
    channel_count: i64,
}

impl AVAssetVariantAudioRenditionSpecificAttributes {
    pub fn new() -> Self { Self::default() }
    pub fn set_channel_count(&mut self, value: i64) { self.channel_count = value; }
    pub fn channel_count(&self) -> i64 { self.channel_count }
    pub fn description(&self) -> String {
        format!("<AVAssetVariantAudioRenditionSpecificAttributes: channelCount={}>", self.channel_count)
    }
}

/// `AVAssetVariantQualifier`: predicate, variant and key path handles held real as set. No variant is qualified.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetVariantQualifier {
    predicate: u64,
    variant: u64,
    key_path: u64,
}

impl AVAssetVariantQualifier {
    pub fn new() -> Self { Self::default() }
    pub fn new_with_predicate(predicate: u64) -> Self { Self { predicate, ..Self::default() } }
    pub fn asset_variant_qualifier_with_predicate(predicate: u64) -> Self { Self::new_with_predicate(predicate) }
    pub fn predicate(&self) -> u64 { self.predicate }
    pub fn set_variant(&mut self, value: u64) { self.variant = value; }
    pub fn variant(&self) -> u64 { self.variant }
    pub fn set_key_path(&mut self, value: u64) { self.key_path = value; }
    pub fn key_path(&self) -> u64 { self.key_path }
    pub fn description(&self) -> String {
        format!("<AVAssetVariantQualifier: predicate={} variant={} keyPath={}>", self.predicate, self.variant, self.key_path)
    }
}

/// `AVAssetVariantVideoAttributes`: codec types, presentation size and video range handles and nominal frame rate held real as set. No variant is read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetVariantVideoAttributes {
    codec_types: u64,
    presentation_size: u64,
    video_range: u64,
    nominal_frame_rate: f64,
}

impl AVAssetVariantVideoAttributes {
    pub fn new() -> Self { Self::default() }
    pub fn set_codec_types(&mut self, value: u64) { self.codec_types = value; }
    pub fn codec_types(&self) -> u64 { self.codec_types }
    pub fn set_presentation_size(&mut self, value: u64) { self.presentation_size = value; }
    pub fn presentation_size(&self) -> u64 { self.presentation_size }
    pub fn set_video_range(&mut self, value: u64) { self.video_range = value; }
    pub fn video_range(&self) -> u64 { self.video_range }
    pub fn set_nominal_frame_rate(&mut self, value: f64) { self.nominal_frame_rate = value; }
    pub fn nominal_frame_rate(&self) -> f64 { self.nominal_frame_rate }
    pub fn description(&self) -> String {
        format!("<AVAssetVariantVideoAttributes: codecTypes={} presentationSize={} videoRange={} nominalFrameRate={}>", self.codec_types, self.presentation_size, self.video_range, self.nominal_frame_rate)
    }
}

/// `AVAssetWriterInput`: media type, output settings, source format hint, language code, metadata and transform handles, expects-real-time, marks-track-enabled, ready and finished flags, media time scale and preferred volume held real as set. No media is written.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetWriterInput {
    media_type: u64,
    output_settings: u64,
    source_format_hint: u64,
    language_code: u64,
    metadata: u64,
    transform: u64,
    expects_media_data_in_real_time: bool,
    marks_output_track_as_enabled: bool,
    ready_for_more_media_data: bool,
    finished: bool,
    media_time_scale: i64,
    preferred_volume: f64,
}

impl AVAssetWriterInput {
    pub fn new() -> Self { Self::default() }
    pub fn new_with_media_type(media_type: u64) -> Self { Self { media_type, ..Self::default() } }
    pub fn media_type(&self) -> u64 { self.media_type }
    pub fn set_output_settings(&mut self, value: u64) { self.output_settings = value; }
    pub fn output_settings(&self) -> u64 { self.output_settings }
    pub fn set_source_format_hint(&mut self, value: u64) { self.source_format_hint = value; }
    pub fn source_format_hint(&self) -> u64 { self.source_format_hint }
    pub fn set_language_code(&mut self, value: u64) { self.language_code = value; }
    pub fn language_code(&self) -> u64 { self.language_code }
    pub fn set_metadata(&mut self, value: u64) { self.metadata = value; }
    pub fn metadata(&self) -> u64 { self.metadata }
    pub fn set_transform(&mut self, value: u64) { self.transform = value; }
    pub fn transform(&self) -> u64 { self.transform }
    pub fn set_expects_media_data_in_real_time(&mut self, value: bool) { self.expects_media_data_in_real_time = value; }
    pub fn expects_media_data_in_real_time(&self) -> bool { self.expects_media_data_in_real_time }
    pub fn set_marks_output_track_as_enabled(&mut self, value: bool) { self.marks_output_track_as_enabled = value; }
    pub fn marks_output_track_as_enabled(&self) -> bool { self.marks_output_track_as_enabled }
    pub fn set_ready_for_more_media_data(&mut self, value: bool) { self.ready_for_more_media_data = value; }
    pub fn ready_for_more_media_data(&self) -> bool { self.ready_for_more_media_data }
    pub fn set_finished(&mut self, value: bool) { self.finished = value; }
    pub fn finished(&self) -> bool { self.finished }
    pub fn set_media_time_scale(&mut self, value: i64) { self.media_time_scale = value; }
    pub fn media_time_scale(&self) -> i64 { self.media_time_scale }
    pub fn set_preferred_volume(&mut self, value: f64) { self.preferred_volume = value; }
    pub fn preferred_volume(&self) -> f64 { self.preferred_volume }
    pub fn description(&self) -> String {
        format!("<AVAssetWriterInput: mediaType={} outputSettings={} sourceFormatHint={} languageCode={} metadata={} transform={} expectsMediaDataInRealTime={} marksOutputTrackAsEnabled={} readyForMoreMediaData={} finished={} mediaTimeScale={} preferredVolume={}>", self.media_type, self.output_settings, self.source_format_hint, self.language_code, self.metadata, self.transform, self.expects_media_data_in_real_time, self.marks_output_track_as_enabled, self.ready_for_more_media_data, self.finished, self.media_time_scale, self.preferred_volume)
    }
}

/// `AVAssetWriterInputCaptionAdaptor`: asset writer input handle and appended caption count held real as set. No caption is written.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetWriterInputCaptionAdaptor {
    asset_writer_input: u64,
    appended_caption_count: i64,
}

impl AVAssetWriterInputCaptionAdaptor {
    pub fn new() -> Self { Self::default() }
    pub fn new_with_asset_writer_input(asset_writer_input: u64) -> Self { Self { asset_writer_input, ..Self::default() } }
    pub fn asset_writer_input_caption_adaptor_with_asset_writer_input(asset_writer_input: u64) -> Self { Self::new_with_asset_writer_input(asset_writer_input) }
    pub fn asset_writer_input(&self) -> u64 { self.asset_writer_input }
    pub fn set_appended_caption_count(&mut self, value: i64) { self.appended_caption_count = value; }
    pub fn appended_caption_count(&self) -> i64 { self.appended_caption_count }
    pub fn description(&self) -> String {
        format!("<AVAssetWriterInputCaptionAdaptor: assetWriterInput={} appendedCaptionCount={}>", self.asset_writer_input, self.appended_caption_count)
    }
}

/// `AVAssetWriterInputMetadataAdaptor`: asset writer input handle and appended timed metadata group count held real as set. No metadata is written.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetWriterInputMetadataAdaptor {
    asset_writer_input: u64,
    appended_metadata_group_count: i64,
}

impl AVAssetWriterInputMetadataAdaptor {
    pub fn new() -> Self { Self::default() }
    pub fn new_with_asset_writer_input(asset_writer_input: u64) -> Self { Self { asset_writer_input, ..Self::default() } }
    pub fn asset_writer_input_metadata_adaptor_with_asset_writer_input(asset_writer_input: u64) -> Self { Self::new_with_asset_writer_input(asset_writer_input) }
    pub fn asset_writer_input(&self) -> u64 { self.asset_writer_input }
    pub fn set_appended_metadata_group_count(&mut self, value: i64) { self.appended_metadata_group_count = value; }
    pub fn appended_metadata_group_count(&self) -> i64 { self.appended_metadata_group_count }
    pub fn description(&self) -> String {
        format!("<AVAssetWriterInputMetadataAdaptor: assetWriterInput={} appendedMetadataGroupCount={}>", self.asset_writer_input, self.appended_metadata_group_count)
    }
}

/// `AVAssetWriterInputPassDescription`: source time ranges handle held real as set. No pass is run.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetWriterInputPassDescription {
    source_time_ranges: u64,
}

impl AVAssetWriterInputPassDescription {
    pub fn new() -> Self { Self::default() }
    pub fn set_source_time_ranges(&mut self, value: u64) { self.source_time_ranges = value; }
    pub fn source_time_ranges(&self) -> u64 { self.source_time_ranges }
    pub fn description(&self) -> String {
        format!("<AVAssetWriterInputPassDescription: sourceTimeRanges={}>", self.source_time_ranges)
    }
}

/// `AVAssetWriterInputPixelBufferAdaptor`: asset writer input, source pixel buffer attributes and pixel buffer pool handles and appended pixel buffer count held real as set. No pixel buffer is written.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetWriterInputPixelBufferAdaptor {
    asset_writer_input: u64,
    source_pixel_buffer_attributes: u64,
    pixel_buffer_pool: u64,
    appended_pixel_buffer_count: i64,
}

impl AVAssetWriterInputPixelBufferAdaptor {
    pub fn new() -> Self { Self::default() }
    pub fn new_with_asset_writer_input(asset_writer_input: u64) -> Self { Self { asset_writer_input, ..Self::default() } }
    pub fn asset_writer_input(&self) -> u64 { self.asset_writer_input }
    pub fn set_source_pixel_buffer_attributes(&mut self, value: u64) { self.source_pixel_buffer_attributes = value; }
    pub fn source_pixel_buffer_attributes(&self) -> u64 { self.source_pixel_buffer_attributes }
    pub fn set_pixel_buffer_pool(&mut self, value: u64) { self.pixel_buffer_pool = value; }
    pub fn pixel_buffer_pool(&self) -> u64 { self.pixel_buffer_pool }
    pub fn set_appended_pixel_buffer_count(&mut self, value: i64) { self.appended_pixel_buffer_count = value; }
    pub fn appended_pixel_buffer_count(&self) -> i64 { self.appended_pixel_buffer_count }
    pub fn description(&self) -> String {
        format!("<AVAssetWriterInputPixelBufferAdaptor: assetWriterInput={} sourcePixelBufferAttributes={} pixelBufferPool={} appendedPixelBufferCount={}>", self.asset_writer_input, self.source_pixel_buffer_attributes, self.pixel_buffer_pool, self.appended_pixel_buffer_count)
    }
}

/// `AVAssetWriterInputTaggedPixelBufferGroupAdaptor`: asset writer input and source pixel buffer attributes handles and appended tagged buffer group count held real as set. No pixel buffer is written.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetWriterInputTaggedPixelBufferGroupAdaptor {
    asset_writer_input: u64,
    source_pixel_buffer_attributes: u64,
    appended_tagged_buffer_group_count: i64,
}

impl AVAssetWriterInputTaggedPixelBufferGroupAdaptor {
    pub fn new() -> Self { Self::default() }
    pub fn new_with_asset_writer_input(asset_writer_input: u64) -> Self { Self { asset_writer_input, ..Self::default() } }
    pub fn asset_writer_input(&self) -> u64 { self.asset_writer_input }
    pub fn set_source_pixel_buffer_attributes(&mut self, value: u64) { self.source_pixel_buffer_attributes = value; }
    pub fn source_pixel_buffer_attributes(&self) -> u64 { self.source_pixel_buffer_attributes }
    pub fn set_appended_tagged_buffer_group_count(&mut self, value: i64) { self.appended_tagged_buffer_group_count = value; }
    pub fn appended_tagged_buffer_group_count(&self) -> i64 { self.appended_tagged_buffer_group_count }
    pub fn description(&self) -> String {
        format!("<AVAssetWriterInputTaggedPixelBufferGroupAdaptor: assetWriterInput={} sourcePixelBufferAttributes={} appendedTaggedBufferGroupCount={}>", self.asset_writer_input, self.source_pixel_buffer_attributes, self.appended_tagged_buffer_group_count)
    }
}

/// `AVAssetWritingPlanner`: temporary files directory and progress handles and executed plan count held real as set. No plan is executed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetWritingPlanner {
    directory_for_temporary_files: u64,
    progress: u64,
    executed_plan_count: i64,
}

impl AVAssetWritingPlanner {
    pub fn new() -> Self { Self::default() }
    pub fn new_with_directory_for_temporary_files(directory_for_temporary_files: u64) -> Self { Self { directory_for_temporary_files, ..Self::default() } }
    pub fn directory_for_temporary_files(&self) -> u64 { self.directory_for_temporary_files }
    pub fn set_progress(&mut self, value: u64) { self.progress = value; }
    pub fn progress(&self) -> u64 { self.progress }
    pub fn set_executed_plan_count(&mut self, value: i64) { self.executed_plan_count = value; }
    pub fn executed_plan_count(&self) -> i64 { self.executed_plan_count }
    pub fn description(&self) -> String {
        format!("<AVAssetWritingPlanner: directoryForTemporaryFiles={} progress={} executedPlanCount={}>", self.directory_for_temporary_files, self.progress, self.executed_plan_count)
    }
}

/// `AVAssetWritingPlannerProgress`: overall progress and per-track progress held real as set. No plan is executed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAssetWritingPlannerProgress {
    overall_progress: f64,
    track_progress: f64,
}

impl AVAssetWritingPlannerProgress {
    pub fn new() -> Self { Self::default() }
    pub fn set_overall_progress(&mut self, value: f64) { self.overall_progress = value; }
    pub fn overall_progress(&self) -> f64 { self.overall_progress }
    pub fn set_track_progress(&mut self, value: f64) { self.track_progress = value; }
    pub fn track_progress(&self) -> f64 { self.track_progress }
    pub fn description(&self) -> String {
        format!("<AVAssetWritingPlannerProgress: overallProgress={} trackProgress={}>", self.overall_progress, self.track_progress)
    }
}

/// `AVAsynchronousCIImageFilteringRequest`: composition time, render width and height, source image, finished image and error handles held real as set. No image is filtered.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAsynchronousCIImageFilteringRequest {
    composition_time: i64,
    render_width: f64,
    render_height: f64,
    source_image: u64,
    finished_image: u64,
    error: u64,
}

impl AVAsynchronousCIImageFilteringRequest {
    pub fn new() -> Self { Self::default() }
    pub fn set_composition_time(&mut self, value: i64) { self.composition_time = value; }
    pub fn composition_time(&self) -> i64 { self.composition_time }
    pub fn set_render_width(&mut self, value: f64) { self.render_width = value; }
    pub fn render_width(&self) -> f64 { self.render_width }
    pub fn set_render_height(&mut self, value: f64) { self.render_height = value; }
    pub fn render_height(&self) -> f64 { self.render_height }
    pub fn set_source_image(&mut self, value: u64) { self.source_image = value; }
    pub fn source_image(&self) -> u64 { self.source_image }
    pub fn set_finished_image(&mut self, value: u64) { self.finished_image = value; }
    pub fn finished_image(&self) -> u64 { self.finished_image }
    pub fn set_error(&mut self, value: u64) { self.error = value; }
    pub fn error(&self) -> u64 { self.error }
    pub fn description(&self) -> String {
        format!("<AVAsynchronousCIImageFilteringRequest: compositionTime={} renderWidth={} renderHeight={} sourceImage={} finishedImage={} error={}>", self.composition_time, self.render_width, self.render_height, self.source_image, self.finished_image, self.error)
    }
}

/// `AVAsynchronousVideoCompositionRequest`: composition time, render context, video composition instruction, source track IDs, finished pixel buffer and error handles and cancelled flag held real as set. No frame is composed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAsynchronousVideoCompositionRequest {
    composition_time: i64,
    render_context: u64,
    video_composition_instruction: u64,
    source_track_i_ds: u64,
    finished_pixel_buffer: u64,
    error: u64,
    cancelled: bool,
}

impl AVAsynchronousVideoCompositionRequest {
    pub fn new() -> Self { Self::default() }
    pub fn set_composition_time(&mut self, value: i64) { self.composition_time = value; }
    pub fn composition_time(&self) -> i64 { self.composition_time }
    pub fn set_render_context(&mut self, value: u64) { self.render_context = value; }
    pub fn render_context(&self) -> u64 { self.render_context }
    pub fn set_video_composition_instruction(&mut self, value: u64) { self.video_composition_instruction = value; }
    pub fn video_composition_instruction(&self) -> u64 { self.video_composition_instruction }
    pub fn set_source_track_i_ds(&mut self, value: u64) { self.source_track_i_ds = value; }
    pub fn source_track_i_ds(&self) -> u64 { self.source_track_i_ds }
    pub fn set_finished_pixel_buffer(&mut self, value: u64) { self.finished_pixel_buffer = value; }
    pub fn finished_pixel_buffer(&self) -> u64 { self.finished_pixel_buffer }
    pub fn set_error(&mut self, value: u64) { self.error = value; }
    pub fn error(&self) -> u64 { self.error }
    pub fn set_cancelled(&mut self, value: bool) { self.cancelled = value; }
    pub fn cancelled(&self) -> bool { self.cancelled }
    pub fn description(&self) -> String {
        format!("<AVAsynchronousVideoCompositionRequest: compositionTime={} renderContext={} videoCompositionInstruction={} sourceTrackIDs={} finishedPixelBuffer={} error={} cancelled={}>", self.composition_time, self.render_context, self.video_composition_instruction, self.source_track_i_ds, self.finished_pixel_buffer, self.error, self.cancelled)
    }
}

/// `AVAudioMix`: input parameters handle held real as set. No audio is mixed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioMix {
    input_parameters: u64,
}

impl AVAudioMix {
    pub fn new() -> Self { Self::default() }
    pub fn set_input_parameters(&mut self, value: u64) { self.input_parameters = value; }
    pub fn input_parameters(&self) -> u64 { self.input_parameters }
    pub fn description(&self) -> String {
        format!("<AVAudioMix: inputParameters={}>", self.input_parameters)
    }
}

/// `AVAudioMixInputParameters`: audio tap processor and audio time pitch algorithm handles, track ID and volume ramp start and end values held real as set. No audio is mixed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioMixInputParameters {
    audio_tap_processor: u64,
    audio_time_pitch_algorithm: u64,
    track_id: i64,
    volume_ramp_start: f64,
    volume_ramp_end: f64,
}

impl AVAudioMixInputParameters {
    pub fn new() -> Self { Self::default() }
    pub fn set_audio_tap_processor(&mut self, value: u64) { self.audio_tap_processor = value; }
    pub fn audio_tap_processor(&self) -> u64 { self.audio_tap_processor }
    pub fn set_audio_time_pitch_algorithm(&mut self, value: u64) { self.audio_time_pitch_algorithm = value; }
    pub fn audio_time_pitch_algorithm(&self) -> u64 { self.audio_time_pitch_algorithm }
    pub fn set_track_id(&mut self, value: i64) { self.track_id = value; }
    pub fn track_id(&self) -> i64 { self.track_id }
    pub fn set_volume_ramp_start(&mut self, value: f64) { self.volume_ramp_start = value; }
    pub fn volume_ramp_start(&self) -> f64 { self.volume_ramp_start }
    pub fn set_volume_ramp_end(&mut self, value: f64) { self.volume_ramp_end = value; }
    pub fn volume_ramp_end(&self) -> f64 { self.volume_ramp_end }
    pub fn description(&self) -> String {
        format!("<AVAudioMixInputParameters: audioTapProcessor={} audioTimePitchAlgorithm={} trackID={} volumeRampStart={} volumeRampEnd={}>", self.audio_tap_processor, self.audio_time_pitch_algorithm, self.track_id, self.volume_ramp_start, self.volume_ramp_end)
    }
}

/// `AVCameraCalibrationData`: intrinsic matrix, extrinsic matrix, lens distortion lookup table, inverse lookup table, lens distortion center and reference dimensions handles and pixel size held real as set. No calibration is applied.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCameraCalibrationData {
    intrinsic_matrix: u64,
    extrinsic_matrix: u64,
    lens_distortion_lookup_table: u64,
    inverse_lens_distortion_lookup_table: u64,
    lens_distortion_center: u64,
    intrinsic_matrix_reference_dimensions: u64,
    pixel_size: f64,
}

impl AVCameraCalibrationData {
    pub fn new() -> Self { Self::default() }
    pub fn set_intrinsic_matrix(&mut self, value: u64) { self.intrinsic_matrix = value; }
    pub fn intrinsic_matrix(&self) -> u64 { self.intrinsic_matrix }
    pub fn set_extrinsic_matrix(&mut self, value: u64) { self.extrinsic_matrix = value; }
    pub fn extrinsic_matrix(&self) -> u64 { self.extrinsic_matrix }
    pub fn set_lens_distortion_lookup_table(&mut self, value: u64) { self.lens_distortion_lookup_table = value; }
    pub fn lens_distortion_lookup_table(&self) -> u64 { self.lens_distortion_lookup_table }
    pub fn set_inverse_lens_distortion_lookup_table(&mut self, value: u64) { self.inverse_lens_distortion_lookup_table = value; }
    pub fn inverse_lens_distortion_lookup_table(&self) -> u64 { self.inverse_lens_distortion_lookup_table }
    pub fn set_lens_distortion_center(&mut self, value: u64) { self.lens_distortion_center = value; }
    pub fn lens_distortion_center(&self) -> u64 { self.lens_distortion_center }
    pub fn set_intrinsic_matrix_reference_dimensions(&mut self, value: u64) { self.intrinsic_matrix_reference_dimensions = value; }
    pub fn intrinsic_matrix_reference_dimensions(&self) -> u64 { self.intrinsic_matrix_reference_dimensions }
    pub fn set_pixel_size(&mut self, value: f64) { self.pixel_size = value; }
    pub fn pixel_size(&self) -> f64 { self.pixel_size }
    pub fn description(&self) -> String {
        format!("<AVCameraCalibrationData: intrinsicMatrix={} extrinsicMatrix={} lensDistortionLookupTable={} inverseLensDistortionLookupTable={} lensDistortionCenter={} intrinsicMatrixReferenceDimensions={} pixelSize={}>", self.intrinsic_matrix, self.extrinsic_matrix, self.lens_distortion_lookup_table, self.inverse_lens_distortion_lookup_table, self.lens_distortion_center, self.intrinsic_matrix_reference_dimensions, self.pixel_size)
    }
}

/// `AVCaption`: text, time range, region and animation handles and text alignment held real as set. No caption is rendered.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaption {
    text: u64,
    time_range: u64,
    region: u64,
    animation: u64,
    text_alignment: i64,
}

impl AVCaption {
    pub fn new() -> Self { Self::default() }
    pub fn new_with_text(text: u64) -> Self { Self { text, ..Self::default() } }
    pub fn text(&self) -> u64 { self.text }
    pub fn set_time_range(&mut self, value: u64) { self.time_range = value; }
    pub fn time_range(&self) -> u64 { self.time_range }
    pub fn set_region(&mut self, value: u64) { self.region = value; }
    pub fn region(&self) -> u64 { self.region }
    pub fn set_animation(&mut self, value: u64) { self.animation = value; }
    pub fn animation(&self) -> u64 { self.animation }
    pub fn set_text_alignment(&mut self, value: i64) { self.text_alignment = value; }
    pub fn text_alignment(&self) -> i64 { self.text_alignment }
    pub fn description(&self) -> String {
        format!("<AVCaption: text={} timeRange={} region={} animation={} textAlignment={}>", self.text, self.time_range, self.region, self.animation, self.text_alignment)
    }
}

/// `AVCaptionConversionAdjustment`: adjustment type held real as set. No caption is converted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptionConversionAdjustment {
    adjustment_type: i64,
}

impl AVCaptionConversionAdjustment {
    pub fn new() -> Self { Self::default() }
    pub fn set_adjustment_type(&mut self, value: i64) { self.adjustment_type = value; }
    pub fn adjustment_type(&self) -> i64 { self.adjustment_type }
    pub fn description(&self) -> String {
        format!("<AVCaptionConversionAdjustment: adjustmentType={}>", self.adjustment_type)
    }
}

/// `AVCaptionConversionValidator`: captions, time range, conversion settings and warnings handles, status and validating flag held real as set. No caption is validated.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptionConversionValidator {
    captions: u64,
    time_range: u64,
    conversion_settings: u64,
    warnings: u64,
    status: i64,
    validating: bool,
}

impl AVCaptionConversionValidator {
    pub fn new() -> Self { Self::default() }
    pub fn new_with_captions(captions: u64) -> Self { Self { captions, ..Self::default() } }
    pub fn captions(&self) -> u64 { self.captions }
    pub fn set_time_range(&mut self, value: u64) { self.time_range = value; }
    pub fn time_range(&self) -> u64 { self.time_range }
    pub fn set_conversion_settings(&mut self, value: u64) { self.conversion_settings = value; }
    pub fn conversion_settings(&self) -> u64 { self.conversion_settings }
    pub fn set_warnings(&mut self, value: u64) { self.warnings = value; }
    pub fn warnings(&self) -> u64 { self.warnings }
    pub fn set_status(&mut self, value: i64) { self.status = value; }
    pub fn status(&self) -> i64 { self.status }
    pub fn set_validating(&mut self, value: bool) { self.validating = value; }
    pub fn validating(&self) -> bool { self.validating }
    pub fn description(&self) -> String {
        format!("<AVCaptionConversionValidator: captions={} timeRange={} conversionSettings={} warnings={} status={} validating={}>", self.captions, self.time_range, self.conversion_settings, self.warnings, self.status, self.validating)
    }
}

/// `AVCaptionConversionWarning`: adjustment and range of captions handles and warning type held real as set. No caption is converted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptionConversionWarning {
    adjustment: u64,
    range_of_captions: u64,
    warning_type: i64,
}

impl AVCaptionConversionWarning {
    pub fn new() -> Self { Self::default() }
    pub fn set_adjustment(&mut self, value: u64) { self.adjustment = value; }
    pub fn adjustment(&self) -> u64 { self.adjustment }
    pub fn set_range_of_captions(&mut self, value: u64) { self.range_of_captions = value; }
    pub fn range_of_captions(&self) -> u64 { self.range_of_captions }
    pub fn set_warning_type(&mut self, value: i64) { self.warning_type = value; }
    pub fn warning_type(&self) -> i64 { self.warning_type }
    pub fn description(&self) -> String {
        format!("<AVCaptionConversionWarning: adjustment={} rangeOfCaptions={} warningType={}>", self.adjustment, self.range_of_captions, self.warning_type)
    }
}

/// `AVCaptionFormatConformer`: conversion settings and conformed caption handles and conforms-captions-to-time-range flag held real as set. No caption is converted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptionFormatConformer {
    conversion_settings: u64,
    conformed_caption: u64,
    conforms_captions_to_time_range: bool,
}

impl AVCaptionFormatConformer {
    pub fn new() -> Self { Self::default() }
    pub fn new_with_conversion_settings(conversion_settings: u64) -> Self { Self { conversion_settings, ..Self::default() } }
    pub fn conversion_settings(&self) -> u64 { self.conversion_settings }
    pub fn set_conformed_caption(&mut self, value: u64) { self.conformed_caption = value; }
    pub fn conformed_caption(&self) -> u64 { self.conformed_caption }
    pub fn set_conforms_captions_to_time_range(&mut self, value: bool) { self.conforms_captions_to_time_range = value; }
    pub fn conforms_captions_to_time_range(&self) -> bool { self.conforms_captions_to_time_range }
    pub fn description(&self) -> String {
        format!("<AVCaptionFormatConformer: conversionSettings={} conformedCaption={} conformsCaptionsToTimeRange={}>", self.conversion_settings, self.conformed_caption, self.conforms_captions_to_time_range)
    }
}

/// `AVCaptionGroup`: captions and time range handles held real as set. No caption is grouped.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptionGroup {
    captions: u64,
    time_range: u64,
}

impl AVCaptionGroup {
    pub fn new() -> Self { Self::default() }
    pub fn new_with_captions(captions: u64) -> Self { Self { captions, ..Self::default() } }
    pub fn captions(&self) -> u64 { self.captions }
    pub fn set_time_range(&mut self, value: u64) { self.time_range = value; }
    pub fn time_range(&self) -> u64 { self.time_range }
    pub fn description(&self) -> String {
        format!("<AVCaptionGroup: captions={} timeRange={}>", self.captions, self.time_range)
    }
}

/// `AVCaptionGrouper`: added caption count and flushed flag held real as set. No caption is grouped.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptionGrouper {
    added_caption_count: i64,
    flushed: bool,
}

impl AVCaptionGrouper {
    pub fn new() -> Self { Self::default() }
    pub fn set_added_caption_count(&mut self, value: i64) { self.added_caption_count = value; }
    pub fn added_caption_count(&self) -> i64 { self.added_caption_count }
    pub fn set_flushed(&mut self, value: bool) { self.flushed = value; }
    pub fn flushed(&self) -> bool { self.flushed }
    pub fn description(&self) -> String {
        format!("<AVCaptionGrouper: addedCaptionCount={} flushed={}>", self.added_caption_count, self.flushed)
    }
}

/// `AVCaptionRegion`: identifier, origin and size handles, display alignment, scroll and writing mode held real as set. No caption is rendered.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptionRegion {
    identifier: u64,
    origin: u64,
    size: u64,
    display_alignment: i64,
    scroll: i64,
    writing_mode: i64,
}

impl AVCaptionRegion {
    pub fn new() -> Self { Self::default() }
    pub fn set_identifier(&mut self, value: u64) { self.identifier = value; }
    pub fn identifier(&self) -> u64 { self.identifier }
    pub fn set_origin(&mut self, value: u64) { self.origin = value; }
    pub fn origin(&self) -> u64 { self.origin }
    pub fn set_size(&mut self, value: u64) { self.size = value; }
    pub fn size(&self) -> u64 { self.size }
    pub fn set_display_alignment(&mut self, value: i64) { self.display_alignment = value; }
    pub fn display_alignment(&self) -> i64 { self.display_alignment }
    pub fn set_scroll(&mut self, value: i64) { self.scroll = value; }
    pub fn scroll(&self) -> i64 { self.scroll }
    pub fn set_writing_mode(&mut self, value: i64) { self.writing_mode = value; }
    pub fn writing_mode(&self) -> i64 { self.writing_mode }
    pub fn description(&self) -> String {
        format!("<AVCaptionRegion: identifier={} origin={} size={} displayAlignment={} scroll={} writingMode={}>", self.identifier, self.origin, self.size, self.display_alignment, self.scroll, self.writing_mode)
    }
}

/// `AVCaptionRenderer`: captions and bounds handles and rendered scene count held real as set. No caption is rendered.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptionRenderer {
    captions: u64,
    bounds: u64,
    rendered_scene_count: i64,
}

impl AVCaptionRenderer {
    pub fn new() -> Self { Self::default() }
    pub fn set_captions(&mut self, value: u64) { self.captions = value; }
    pub fn captions(&self) -> u64 { self.captions }
    pub fn set_bounds(&mut self, value: u64) { self.bounds = value; }
    pub fn bounds(&self) -> u64 { self.bounds }
    pub fn set_rendered_scene_count(&mut self, value: i64) { self.rendered_scene_count = value; }
    pub fn rendered_scene_count(&self) -> i64 { self.rendered_scene_count }
    pub fn description(&self) -> String {
        format!("<AVCaptionRenderer: captions={} bounds={} renderedSceneCount={}>", self.captions, self.bounds, self.rendered_scene_count)
    }
}

/// `AVCaptureAncillaryDataEncoder`: current user defined ancillary data handle, enabled flag and ancillary data size remaining held real as set. No ancillary data is encoded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureAncillaryDataEncoder {
    current_user_defined_ancillary_data: u64,
    enabled: bool,
    user_defined_ancillary_data_size_remaining: i64,
}

impl AVCaptureAncillaryDataEncoder {
    pub fn new() -> Self { Self::default() }
    pub fn set_current_user_defined_ancillary_data(&mut self, value: u64) { self.current_user_defined_ancillary_data = value; }
    pub fn current_user_defined_ancillary_data(&self) -> u64 { self.current_user_defined_ancillary_data }
    pub fn set_enabled(&mut self, value: bool) { self.enabled = value; }
    pub fn enabled(&self) -> bool { self.enabled }
    pub fn set_user_defined_ancillary_data_size_remaining(&mut self, value: i64) { self.user_defined_ancillary_data_size_remaining = value; }
    pub fn user_defined_ancillary_data_size_remaining(&self) -> i64 { self.user_defined_ancillary_data_size_remaining }
    pub fn description(&self) -> String {
        format!("<AVCaptureAncillaryDataEncoder: currentUserDefinedAncillaryData={} enabled={} userDefinedAncillaryDataSizeRemaining={}>", self.current_user_defined_ancillary_data, self.enabled, self.user_defined_ancillary_data_size_remaining)
    }
}

/// `AVCaptureAudioChannel`: enabled flag, volume, average power level and peak hold level held real as set. No audio is captured.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureAudioChannel {
    enabled: bool,
    volume: f64,
    average_power_level: f64,
    peak_hold_level: f64,
}

impl AVCaptureAudioChannel {
    pub fn new() -> Self { Self::default() }
    pub fn set_enabled(&mut self, value: bool) { self.enabled = value; }
    pub fn enabled(&self) -> bool { self.enabled }
    pub fn set_volume(&mut self, value: f64) { self.volume = value; }
    pub fn volume(&self) -> f64 { self.volume }
    pub fn set_average_power_level(&mut self, value: f64) { self.average_power_level = value; }
    pub fn average_power_level(&self) -> f64 { self.average_power_level }
    pub fn set_peak_hold_level(&mut self, value: f64) { self.peak_hold_level = value; }
    pub fn peak_hold_level(&self) -> f64 { self.peak_hold_level }
    pub fn description(&self) -> String {
        format!("<AVCaptureAudioChannel: enabled={} volume={} averagePowerLevel={} peakHoldLevel={}>", self.enabled, self.volume, self.average_power_level, self.peak_hold_level)
    }
}

/// `AVCaptureBracketedStillImageSettings`: bracketed still image count, enabled flag and lens position held real as set. No still image is captured.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureBracketedStillImageSettings {
    bracketed_image_count: i64,
    enabled: bool,
    lens_position: f64,
}

impl AVCaptureBracketedStillImageSettings {
    pub fn new() -> Self { Self::default() }
    pub fn set_bracketed_image_count(&mut self, value: i64) { self.bracketed_image_count = value; }
    pub fn bracketed_image_count(&self) -> i64 { self.bracketed_image_count }
    pub fn set_enabled(&mut self, value: bool) { self.enabled = value; }
    pub fn enabled(&self) -> bool { self.enabled }
    pub fn set_lens_position(&mut self, value: f64) { self.lens_position = value; }
    pub fn lens_position(&self) -> f64 { self.lens_position }
    pub fn description(&self) -> String {
        format!("<AVCaptureBracketedStillImageSettings: bracketedImageCount={} enabled={} lensPosition={}>", self.bracketed_image_count, self.enabled, self.lens_position)
    }
}

/// `AVCaptureConnection`: enabled and active flags, video orientation and automatically adjusts video mirroring flag held real as set. No capture connection is made.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureConnection {
    enabled: bool,
    active: bool,
    video_orientation: i64,
    automatically_adjusts_video_mirroring: bool,
}

impl AVCaptureConnection {
    pub fn new() -> Self { Self::default() }
    pub fn set_enabled(&mut self, value: bool) { self.enabled = value; }
    pub fn enabled(&self) -> bool { self.enabled }
    pub fn set_active(&mut self, value: bool) { self.active = value; }
    pub fn active(&self) -> bool { self.active }
    pub fn set_video_orientation(&mut self, value: i64) { self.video_orientation = value; }
    pub fn video_orientation(&self) -> i64 { self.video_orientation }
    pub fn set_automatically_adjusts_video_mirroring(&mut self, value: bool) { self.automatically_adjusts_video_mirroring = value; }
    pub fn automatically_adjusts_video_mirroring(&self) -> bool { self.automatically_adjusts_video_mirroring }
    pub fn description(&self) -> String {
        format!("<AVCaptureConnection: enabled={} active={} videoOrientation={} automaticallyAdjustsVideoMirroring={}>", self.enabled, self.active, self.video_orientation, self.automatically_adjusts_video_mirroring)
    }
}

/// `AVCaptureControl`: enabled flag, control value and step count held real as set. No capture control is shown.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureControl {
    enabled: bool,
    control_value: f64,
    step_count: i64,
}

impl AVCaptureControl {
    pub fn new() -> Self { Self::default() }
    pub fn set_enabled(&mut self, value: bool) { self.enabled = value; }
    pub fn enabled(&self) -> bool { self.enabled }
    pub fn set_control_value(&mut self, value: f64) { self.control_value = value; }
    pub fn control_value(&self) -> f64 { self.control_value }
    pub fn set_step_count(&mut self, value: i64) { self.step_count = value; }
    pub fn step_count(&self) -> i64 { self.step_count }
    pub fn description(&self) -> String {
        format!("<AVCaptureControl: enabled={} controlValue={} stepCount={}>", self.enabled, self.control_value, self.step_count)
    }
}

/// `AVCaptureDataOutputSynchronizer`: data outputs, delegate and delegate callback queue handles held real as set. No data output is synchronized.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureDataOutputSynchronizer {
    data_outputs: u64,
    delegate: u64,
    delegate_callback_queue: u64,
}

impl AVCaptureDataOutputSynchronizer {
    pub fn new() -> Self { Self::default() }
    pub fn set_data_outputs(&mut self, value: u64) { self.data_outputs = value; }
    pub fn data_outputs(&self) -> u64 { self.data_outputs }
    pub fn set_delegate(&mut self, value: u64) { self.delegate = value; }
    pub fn delegate(&self) -> u64 { self.delegate }
    pub fn set_delegate_callback_queue(&mut self, value: u64) { self.delegate_callback_queue = value; }
    pub fn delegate_callback_queue(&self) -> u64 { self.delegate_callback_queue }
    pub fn description(&self) -> String {
        format!("<AVCaptureDataOutputSynchronizer: dataOutputs={} delegate={} delegateCallbackQueue={}>", self.data_outputs, self.delegate, self.delegate_callback_queue)
    }
}

/// `AVCaptureDeskViewApplication`: presented flag, launch configuration handle and present count held real as set. No desk view is presented.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureDeskViewApplication {
    presented: bool,
    launch_configuration: u64,
    present_count: i64,
}

impl AVCaptureDeskViewApplication {
    pub fn new() -> Self { Self::default() }
    pub fn set_presented(&mut self, value: bool) { self.presented = value; }
    pub fn presented(&self) -> bool { self.presented }
    pub fn set_launch_configuration(&mut self, value: u64) { self.launch_configuration = value; }
    pub fn launch_configuration(&self) -> u64 { self.launch_configuration }
    pub fn set_present_count(&mut self, value: i64) { self.present_count = value; }
    pub fn present_count(&self) -> i64 { self.present_count }
    pub fn description(&self) -> String {
        format!("<AVCaptureDeskViewApplication: presented={} launchConfiguration={} presentCount={}>", self.presented, self.launch_configuration, self.present_count)
    }
}

/// `AVCaptureDeskViewApplicationLaunchConfiguration`: main window frame handle, requires set up mode completion flag and launch count held real as set. No desk view launch is configured.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureDeskViewApplicationLaunchConfiguration {
    main_window_frame: u64,
    requires_set_up_mode_completion: bool,
    launch_count: i64,
}

impl AVCaptureDeskViewApplicationLaunchConfiguration {
    pub fn new() -> Self { Self::default() }
    pub fn set_main_window_frame(&mut self, value: u64) { self.main_window_frame = value; }
    pub fn main_window_frame(&self) -> u64 { self.main_window_frame }
    pub fn set_requires_set_up_mode_completion(&mut self, value: bool) { self.requires_set_up_mode_completion = value; }
    pub fn requires_set_up_mode_completion(&self) -> bool { self.requires_set_up_mode_completion }
    pub fn set_launch_count(&mut self, value: i64) { self.launch_count = value; }
    pub fn launch_count(&self) -> i64 { self.launch_count }
    pub fn description(&self) -> String {
        format!("<AVCaptureDeskViewApplicationLaunchConfiguration: mainWindowFrame={} requiresSetUpModeCompletion={} launchCount={}>", self.main_window_frame, self.requires_set_up_mode_completion, self.launch_count)
    }
}

/// `AVCaptureDevice`: connected flag, position and localized name handle held real as set. No capture device is opened.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureDevice {
    connected: bool,
    position: i64,
    localized_name: u64,
}

impl AVCaptureDevice {
    pub fn new() -> Self { Self::default() }
    pub fn set_connected(&mut self, value: bool) { self.connected = value; }
    pub fn connected(&self) -> bool { self.connected }
    pub fn set_position(&mut self, value: i64) { self.position = value; }
    pub fn position(&self) -> i64 { self.position }
    pub fn set_localized_name(&mut self, value: u64) { self.localized_name = value; }
    pub fn localized_name(&self) -> u64 { self.localized_name }
    pub fn description(&self) -> String {
        format!("<AVCaptureDevice: connected={} position={} localizedName={}>", self.connected, self.position, self.localized_name)
    }
}

/// `AVCaptureDeviceDiscoverySession`: devices and supported multi cam device sets handles and discovery count held real as set. No device discovery is run.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureDeviceDiscoverySession {
    devices: u64,
    supported_multi_cam_device_sets: u64,
    discovery_count: i64,
}

impl AVCaptureDeviceDiscoverySession {
    pub fn new() -> Self { Self::default() }
    pub fn set_devices(&mut self, value: u64) { self.devices = value; }
    pub fn devices(&self) -> u64 { self.devices }
    pub fn set_supported_multi_cam_device_sets(&mut self, value: u64) { self.supported_multi_cam_device_sets = value; }
    pub fn supported_multi_cam_device_sets(&self) -> u64 { self.supported_multi_cam_device_sets }
    pub fn set_discovery_count(&mut self, value: i64) { self.discovery_count = value; }
    pub fn discovery_count(&self) -> i64 { self.discovery_count }
    pub fn description(&self) -> String {
        format!("<AVCaptureDeviceDiscoverySession: devices={} supportedMultiCamDeviceSets={} discoveryCount={}>", self.devices, self.supported_multi_cam_device_sets, self.discovery_count)
    }
}

/// `AVCaptureDeviceFormat`: multi cam supported flag, auto focus system and media type handle held real as set. No capture device format is queried.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureDeviceFormat {
    multi_cam_supported: bool,
    auto_focus_system: i64,
    media_type: u64,
}

impl AVCaptureDeviceFormat {
    pub fn new() -> Self { Self::default() }
    pub fn set_multi_cam_supported(&mut self, value: bool) { self.multi_cam_supported = value; }
    pub fn multi_cam_supported(&self) -> bool { self.multi_cam_supported }
    pub fn set_auto_focus_system(&mut self, value: i64) { self.auto_focus_system = value; }
    pub fn auto_focus_system(&self) -> i64 { self.auto_focus_system }
    pub fn set_media_type(&mut self, value: u64) { self.media_type = value; }
    pub fn media_type(&self) -> u64 { self.media_type }
    pub fn description(&self) -> String {
        format!("<AVCaptureDeviceFormat: multiCamSupported={} autoFocusSystem={} mediaType={}>", self.multi_cam_supported, self.auto_focus_system, self.media_type)
    }
}

/// `AVCaptureDeviceInputSource`: enabled flag, input source ID and localized name handles held real as set. No capture device input source is selected.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureDeviceInputSource {
    enabled: bool,
    input_source_id: u64,
    localized_name: u64,
}

impl AVCaptureDeviceInputSource {
    pub fn new() -> Self { Self::default() }
    pub fn set_enabled(&mut self, value: bool) { self.enabled = value; }
    pub fn enabled(&self) -> bool { self.enabled }
    pub fn set_input_source_id(&mut self, value: u64) { self.input_source_id = value; }
    pub fn input_source_id(&self) -> u64 { self.input_source_id }
    pub fn set_localized_name(&mut self, value: u64) { self.localized_name = value; }
    pub fn localized_name(&self) -> u64 { self.localized_name }
    pub fn description(&self) -> String {
        format!("<AVCaptureDeviceInputSource: enabled={} inputSourceID={} localizedName={}>", self.enabled, self.input_source_id, self.localized_name)
    }
}

/// `AVCaptureExternalDisplayConfiguration`: bypass color space conversion and should match frame rate flags and preferred resolution handle held real as set. No external display is configured.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureExternalDisplayConfiguration {
    bypass_color_space_conversion: bool,
    should_match_frame_rate: bool,
    preferred_resolution: u64,
}

impl AVCaptureExternalDisplayConfiguration {
    pub fn new() -> Self { Self::default() }
    pub fn set_bypass_color_space_conversion(&mut self, value: bool) { self.bypass_color_space_conversion = value; }
    pub fn bypass_color_space_conversion(&self) -> bool { self.bypass_color_space_conversion }
    pub fn set_should_match_frame_rate(&mut self, value: bool) { self.should_match_frame_rate = value; }
    pub fn should_match_frame_rate(&self) -> bool { self.should_match_frame_rate }
    pub fn set_preferred_resolution(&mut self, value: u64) { self.preferred_resolution = value; }
    pub fn preferred_resolution(&self) -> u64 { self.preferred_resolution }
    pub fn description(&self) -> String {
        format!("<AVCaptureExternalDisplayConfiguration: bypassColorSpaceConversion={} shouldMatchFrameRate={} preferredResolution={}>", self.bypass_color_space_conversion, self.should_match_frame_rate, self.preferred_resolution)
    }
}

/// `AVCaptureExternalDisplayConfigurator`: active flag, device and preview layer handles held real as set. No external display configurator is run.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureExternalDisplayConfigurator {
    active: bool,
    device: u64,
    preview_layer: u64,
}

impl AVCaptureExternalDisplayConfigurator {
    pub fn new() -> Self { Self::default() }
    pub fn set_active(&mut self, value: bool) { self.active = value; }
    pub fn active(&self) -> bool { self.active }
    pub fn set_device(&mut self, value: u64) { self.device = value; }
    pub fn device(&self) -> u64 { self.device }
    pub fn set_preview_layer(&mut self, value: u64) { self.preview_layer = value; }
    pub fn preview_layer(&self) -> u64 { self.preview_layer }
    pub fn description(&self) -> String {
        format!("<AVCaptureExternalDisplayConfigurator: active={} device={} previewLayer={}>", self.active, self.device, self.preview_layer)
    }
}

/// `AVCaptureFraming`: enabled flag, aspect ratio handle and zoom factor held real as set. No capture framing is applied.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureFraming {
    enabled: bool,
    aspect_ratio: u64,
    zoom_factor: i64,
}

impl AVCaptureFraming {
    pub fn new() -> Self { Self::default() }
    pub fn set_enabled(&mut self, value: bool) { self.enabled = value; }
    pub fn enabled(&self) -> bool { self.enabled }
    pub fn set_aspect_ratio(&mut self, value: u64) { self.aspect_ratio = value; }
    pub fn aspect_ratio(&self) -> u64 { self.aspect_ratio }
    pub fn set_zoom_factor(&mut self, value: i64) { self.zoom_factor = value; }
    pub fn zoom_factor(&self) -> i64 { self.zoom_factor }
    pub fn description(&self) -> String {
        format!("<AVCaptureFraming: enabled={} aspectRatio={} zoomFactor={}>", self.enabled, self.aspect_ratio, self.zoom_factor)
    }
}

/// `AVCaptureInput`: enabled flag, ports handle and port count held real as set. No capture input is opened.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureInput {
    enabled: bool,
    ports: u64,
    port_count: i64,
}

impl AVCaptureInput {
    pub fn new() -> Self { Self::default() }
    pub fn set_enabled(&mut self, value: bool) { self.enabled = value; }
    pub fn enabled(&self) -> bool { self.enabled }
    pub fn set_ports(&mut self, value: u64) { self.ports = value; }
    pub fn ports(&self) -> u64 { self.ports }
    pub fn set_port_count(&mut self, value: i64) { self.port_count = value; }
    pub fn port_count(&self) -> i64 { self.port_count }
    pub fn description(&self) -> String {
        format!("<AVCaptureInput: enabled={} ports={} portCount={}>", self.enabled, self.ports, self.port_count)
    }
}

/// `AVCaptureInputPort`: enabled flag, media type and format description handles held real as set. No capture input port is opened.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureInputPort {
    enabled: bool,
    media_type: u64,
    format_description: u64,
}

impl AVCaptureInputPort {
    pub fn new() -> Self { Self::default() }
    pub fn set_enabled(&mut self, value: bool) { self.enabled = value; }
    pub fn enabled(&self) -> bool { self.enabled }
    pub fn set_media_type(&mut self, value: u64) { self.media_type = value; }
    pub fn media_type(&self) -> u64 { self.media_type }
    pub fn set_format_description(&mut self, value: u64) { self.format_description = value; }
    pub fn format_description(&self) -> u64 { self.format_description }
    pub fn description(&self) -> String {
        format!("<AVCaptureInputPort: enabled={} mediaType={} formatDescription={}>", self.enabled, self.media_type, self.format_description)
    }
}

/// `AVCaptureOutput`: deferred start enabled flag, connections handle and connection count held real as set. No capture output is started.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureOutput {
    deferred_start_enabled: bool,
    connections: u64,
    connection_count: i64,
}

impl AVCaptureOutput {
    pub fn new() -> Self { Self::default() }
    pub fn set_deferred_start_enabled(&mut self, value: bool) { self.deferred_start_enabled = value; }
    pub fn is_deferred_start_enabled(&self) -> bool { self.deferred_start_enabled }
    pub fn set_connections(&mut self, value: u64) { self.connections = value; }
    pub fn connections(&self) -> u64 { self.connections }
    pub fn set_connection_count(&mut self, value: i64) { self.connection_count = value; }
    pub fn connection_count(&self) -> i64 { self.connection_count }
    pub fn description(&self) -> String {
        format!("<AVCaptureOutput: isDeferredStartEnabled={} connections={} connectionCount={}>", self.deferred_start_enabled, self.connections, self.connection_count)
    }
}

/// `AVCapturePhoto`: constant color fallback photo flag, depth data and camera calibration data handles held real as set. No capture photo is taken.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCapturePhoto {
    constant_color_fallback_photo: bool,
    depth_data: u64,
    camera_calibration_data: u64,
}

impl AVCapturePhoto {
    pub fn new() -> Self { Self::default() }
    pub fn set_constant_color_fallback_photo(&mut self, value: bool) { self.constant_color_fallback_photo = value; }
    pub fn is_constant_color_fallback_photo(&self) -> bool { self.constant_color_fallback_photo }
    pub fn set_depth_data(&mut self, value: u64) { self.depth_data = value; }
    pub fn depth_data(&self) -> u64 { self.depth_data }
    pub fn set_camera_calibration_data(&mut self, value: u64) { self.camera_calibration_data = value; }
    pub fn camera_calibration_data(&self) -> u64 { self.camera_calibration_data }
    pub fn description(&self) -> String {
        format!("<AVCapturePhoto: isConstantColorFallbackPhoto={} depthData={} cameraCalibrationData={}>", self.constant_color_fallback_photo, self.depth_data, self.camera_calibration_data)
    }
}

/// `AVCapturePhotoOutputReadinessCoordinator`: tracking flag, delegate handle and capture readiness held real as set. No photo output readiness is tracked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCapturePhotoOutputReadinessCoordinator {
    tracking: bool,
    delegate: u64,
    capture_readiness: i64,
}

impl AVCapturePhotoOutputReadinessCoordinator {
    pub fn new() -> Self { Self::default() }
    pub fn set_tracking(&mut self, value: bool) { self.tracking = value; }
    pub fn tracking(&self) -> bool { self.tracking }
    pub fn set_delegate(&mut self, value: u64) { self.delegate = value; }
    pub fn delegate(&self) -> u64 { self.delegate }
    pub fn set_capture_readiness(&mut self, value: i64) { self.capture_readiness = value; }
    pub fn capture_readiness(&self) -> i64 { self.capture_readiness }
    pub fn description(&self) -> String {
        format!("<AVCapturePhotoOutputReadinessCoordinator: tracking={} delegate={} captureReadiness={}>", self.tracking, self.delegate, self.capture_readiness)
    }
}

/// `AVCapturePhotoSettings`: depth data delivery and camera calibration data delivery flags and embedded thumbnail photo format handle held real as set. No photo settings are applied.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCapturePhotoSettings {
    depth_data_delivery_enabled: bool,
    camera_calibration_data_delivery_enabled: bool,
    embedded_thumbnail_photo_format: u64,
}

impl AVCapturePhotoSettings {
    pub fn new() -> Self { Self::default() }
    pub fn set_depth_data_delivery_enabled(&mut self, value: bool) { self.depth_data_delivery_enabled = value; }
    pub fn depth_data_delivery_enabled(&self) -> bool { self.depth_data_delivery_enabled }
    pub fn set_camera_calibration_data_delivery_enabled(&mut self, value: bool) { self.camera_calibration_data_delivery_enabled = value; }
    pub fn camera_calibration_data_delivery_enabled(&self) -> bool { self.camera_calibration_data_delivery_enabled }
    pub fn set_embedded_thumbnail_photo_format(&mut self, value: u64) { self.embedded_thumbnail_photo_format = value; }
    pub fn embedded_thumbnail_photo_format(&self) -> u64 { self.embedded_thumbnail_photo_format }
    pub fn description(&self) -> String {
        format!("<AVCapturePhotoSettings: depthDataDeliveryEnabled={} cameraCalibrationDataDeliveryEnabled={} embeddedThumbnailPhotoFormat={}>", self.depth_data_delivery_enabled, self.camera_calibration_data_delivery_enabled, self.embedded_thumbnail_photo_format)
    }
}

/// `AVCaptureReactionEffectState`: reaction type handle, start time and end time held real as set. No reaction effect is shown.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureReactionEffectState {
    reaction_type: u64,
    start_time: i64,
    end_time: i64,
}

impl AVCaptureReactionEffectState {
    pub fn new() -> Self { Self::default() }
    pub fn set_reaction_type(&mut self, value: u64) { self.reaction_type = value; }
    pub fn reaction_type(&self) -> u64 { self.reaction_type }
    pub fn set_start_time(&mut self, value: i64) { self.start_time = value; }
    pub fn start_time(&self) -> i64 { self.start_time }
    pub fn set_end_time(&mut self, value: i64) { self.end_time = value; }
    pub fn end_time(&self) -> i64 { self.end_time }
    pub fn description(&self) -> String {
        format!("<AVCaptureReactionEffectState: reactionType={} startTime={} endTime={}>", self.reaction_type, self.start_time, self.end_time)
    }
}

/// `AVCaptureResolvedPhotoSettings`: flash enabled flag, expected photo count and unique ID held real as set. No resolved photo settings are applied.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureResolvedPhotoSettings {
    flash_enabled: bool,
    expected_photo_count: i64,
    unique_id: i64,
}

impl AVCaptureResolvedPhotoSettings {
    pub fn new() -> Self { Self::default() }
    pub fn set_flash_enabled(&mut self, value: bool) { self.flash_enabled = value; }
    pub fn flash_enabled(&self) -> bool { self.flash_enabled }
    pub fn set_expected_photo_count(&mut self, value: i64) { self.expected_photo_count = value; }
    pub fn expected_photo_count(&self) -> i64 { self.expected_photo_count }
    pub fn set_unique_id(&mut self, value: i64) { self.unique_id = value; }
    pub fn unique_id(&self) -> i64 { self.unique_id }
    pub fn description(&self) -> String {
        format!("<AVCaptureResolvedPhotoSettings: flashEnabled={} expectedPhotoCount={} uniqueID={}>", self.flash_enabled, self.expected_photo_count, self.unique_id)
    }
}


/// `AVCaptureSmartFramingMonitor`: monitoring flag, enabled framings handle and recommended framing handle held real as set. No smart framing is monitored.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureSmartFramingMonitor {
    monitoring: bool,
    enabled_framings: u64,
    recommended_framing: u64,
}

impl AVCaptureSmartFramingMonitor {
    pub fn new() -> Self { Self::default() }
    pub fn set_monitoring(&mut self, value: bool) { self.monitoring = value; }
    pub fn monitoring(&self) -> bool { self.monitoring }
    pub fn set_enabled_framings(&mut self, value: u64) { self.enabled_framings = value; }
    pub fn enabled_framings(&self) -> u64 { self.enabled_framings }
    pub fn set_recommended_framing(&mut self, value: u64) { self.recommended_framing = value; }
    pub fn recommended_framing(&self) -> u64 { self.recommended_framing }
    pub fn description(&self) -> String {
        format!("<AVCaptureSmartFramingMonitor: monitoring={} enabledFramings={} recommendedFraming={}>", self.monitoring, self.enabled_framings, self.recommended_framing)
    }
}


/// `AVCaptureSpatialAudioMetadataSampleGenerator`: timed metadata sample buffer format description handle, sample count and reset count held real as set. No spatial audio metadata is generated.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureSpatialAudioMetadataSampleGenerator {
    timed_metadata_sample_buffer_format_description: u64,
    sample_count: i64,
    reset_count: i64,
}

impl AVCaptureSpatialAudioMetadataSampleGenerator {
    pub fn new() -> Self { Self::default() }
    pub fn set_timed_metadata_sample_buffer_format_description(&mut self, value: u64) { self.timed_metadata_sample_buffer_format_description = value; }
    pub fn timed_metadata_sample_buffer_format_description(&self) -> u64 { self.timed_metadata_sample_buffer_format_description }
    pub fn set_sample_count(&mut self, value: i64) { self.sample_count = value; }
    pub fn sample_count(&self) -> i64 { self.sample_count }
    pub fn set_reset_count(&mut self, value: i64) { self.reset_count = value; }
    pub fn reset_count(&self) -> i64 { self.reset_count }
    pub fn description(&self) -> String {
        format!("<AVCaptureSpatialAudioMetadataSampleGenerator: timedMetadataSampleBufferFormatDescription={} sampleCount={} resetCount={}>", self.timed_metadata_sample_buffer_format_description, self.sample_count, self.reset_count)
    }
}


/// `AVCaptureSynchronizedData`: timestamp, capture output handle and dropped flag held real as set. No synchronized data is delivered.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureSynchronizedData {
    timestamp: i64,
    capture_output: u64,
    dropped: bool,
}

impl AVCaptureSynchronizedData {
    pub fn new() -> Self { Self::default() }
    pub fn set_timestamp(&mut self, value: i64) { self.timestamp = value; }
    pub fn timestamp(&self) -> i64 { self.timestamp }
    pub fn set_capture_output(&mut self, value: u64) { self.capture_output = value; }
    pub fn capture_output(&self) -> u64 { self.capture_output }
    pub fn set_dropped(&mut self, value: bool) { self.dropped = value; }
    pub fn dropped(&self) -> bool { self.dropped }
    pub fn description(&self) -> String {
        format!("<AVCaptureSynchronizedData: timestamp={} captureOutput={} dropped={}>", self.timestamp, self.capture_output, self.dropped)
    }
}


/// `AVCaptureSynchronizedDataCollection`: count, items handle and synchronized data handle held real as set. No synchronized data collection is built.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureSynchronizedDataCollection {
    count: i64,
    items: u64,
    synchronized_data: u64,
}

impl AVCaptureSynchronizedDataCollection {
    pub fn new() -> Self { Self::default() }
    pub fn set_count(&mut self, value: i64) { self.count = value; }
    pub fn count(&self) -> i64 { self.count }
    pub fn set_items(&mut self, value: u64) { self.items = value; }
    pub fn items(&self) -> u64 { self.items }
    pub fn set_synchronized_data(&mut self, value: u64) { self.synchronized_data = value; }
    pub fn synchronized_data(&self) -> u64 { self.synchronized_data }
    pub fn description(&self) -> String {
        format!("<AVCaptureSynchronizedDataCollection: count={} items={} synchronizedData={}>", self.count, self.items, self.synchronized_data)
    }
}


/// `AVCaptureSystemPressureState`: level, factors handle and throttled flag held real as set. No system pressure state is reported.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureSystemPressureState {
    level: i64,
    factors: u64,
    throttled: bool,
}

impl AVCaptureSystemPressureState {
    pub fn new() -> Self { Self::default() }
    pub fn set_level(&mut self, value: i64) { self.level = value; }
    pub fn level(&self) -> i64 { self.level }
    pub fn set_factors(&mut self, value: u64) { self.factors = value; }
    pub fn factors(&self) -> u64 { self.factors }
    pub fn set_throttled(&mut self, value: bool) { self.throttled = value; }
    pub fn throttled(&self) -> bool { self.throttled }
    pub fn description(&self) -> String {
        format!("<AVCaptureSystemPressureState: level={} factors={} throttled={}>", self.level, self.factors, self.throttled)
    }
}


/// `AVCaptureTimecodeGenerator`: timecode handle, delegate handle and generating flag held real as set. No timecode is generated.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCaptureTimecodeGenerator {
    timecode: u64,
    delegate: u64,
    generating: bool,
}

impl AVCaptureTimecodeGenerator {
    pub fn new() -> Self { Self::default() }
    pub fn set_timecode(&mut self, value: u64) { self.timecode = value; }
    pub fn timecode(&self) -> u64 { self.timecode }
    pub fn set_delegate(&mut self, value: u64) { self.delegate = value; }
    pub fn delegate(&self) -> u64 { self.delegate }
    pub fn set_generating(&mut self, value: bool) { self.generating = value; }
    pub fn generating(&self) -> bool { self.generating }
    pub fn description(&self) -> String {
        format!("<AVCaptureTimecodeGenerator: timecode={} delegate={} generating={}>", self.timecode, self.delegate, self.generating)
    }
}


/// `AVCompositionTrackFormatDescriptionReplacement`: source track ID, format description handle and enabled flag held real as set. No format description replacement is applied.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCompositionTrackFormatDescriptionReplacement {
    source_track_id: i64,
    format_description: u64,
    enabled: bool,
}

impl AVCompositionTrackFormatDescriptionReplacement {
    pub fn new() -> Self { Self::default() }
    pub fn set_source_track_id(&mut self, value: i64) { self.source_track_id = value; }
    pub fn source_track_id(&self) -> i64 { self.source_track_id }
    pub fn set_format_description(&mut self, value: u64) { self.format_description = value; }
    pub fn format_description(&self) -> u64 { self.format_description }
    pub fn set_enabled(&mut self, value: bool) { self.enabled = value; }
    pub fn enabled(&self) -> bool { self.enabled }
    pub fn description(&self) -> String {
        format!("<AVCompositionTrackFormatDescriptionReplacement: sourceTrackID={} formatDescription={} enabled={}>", self.source_track_id, self.format_description, self.enabled)
    }
}


/// `AVContentKey`: identifier handle, key data handle and persistent flag held real as set. No content key is issued.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVContentKey {
    identifier: u64,
    key_data: u64,
    persistent: bool,
}

impl AVContentKey {
    pub fn new() -> Self { Self::default() }
    pub fn set_identifier(&mut self, value: u64) { self.identifier = value; }
    pub fn identifier(&self) -> u64 { self.identifier }
    pub fn set_key_data(&mut self, value: u64) { self.key_data = value; }
    pub fn key_data(&self) -> u64 { self.key_data }
    pub fn set_persistent(&mut self, value: bool) { self.persistent = value; }
    pub fn persistent(&self) -> bool { self.persistent }
    pub fn description(&self) -> String {
        format!("<AVContentKey: identifier={} keyData={} persistent={}>", self.identifier, self.key_data, self.persistent)
    }
}


/// `AVContentKeyRequest`: identifier handle, request data handle and renewing flag held real as set. No content key request is sent.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVContentKeyRequest {
    identifier: u64,
    request_data: u64,
    renewing: bool,
}

impl AVContentKeyRequest {
    pub fn new() -> Self { Self::default() }
    pub fn set_identifier(&mut self, value: u64) { self.identifier = value; }
    pub fn identifier(&self) -> u64 { self.identifier }
    pub fn set_request_data(&mut self, value: u64) { self.request_data = value; }
    pub fn request_data(&self) -> u64 { self.request_data }
    pub fn set_renewing(&mut self, value: bool) { self.renewing = value; }
    pub fn renewing(&self) -> bool { self.renewing }
    pub fn description(&self) -> String {
        format!("<AVContentKeyRequest: identifier={} requestData={} renewing={}>", self.identifier, self.request_data, self.renewing)
    }
}


/// `AVContentKeyResponse`: response data handle, renewal date handle and persistent flag held real as set. No content key response is processed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVContentKeyResponse {
    response_data: u64,
    renewal_date: u64,
    persistent: bool,
}

impl AVContentKeyResponse {
    pub fn new() -> Self { Self::default() }
    pub fn set_response_data(&mut self, value: u64) { self.response_data = value; }
    pub fn response_data(&self) -> u64 { self.response_data }
    pub fn set_renewal_date(&mut self, value: u64) { self.renewal_date = value; }
    pub fn renewal_date(&self) -> u64 { self.renewal_date }
    pub fn set_persistent(&mut self, value: bool) { self.persistent = value; }
    pub fn persistent(&self) -> bool { self.persistent }
    pub fn description(&self) -> String {
        format!("<AVContentKeyResponse: responseData={} renewalDate={} persistent={}>", self.response_data, self.renewal_date, self.persistent)
    }
}


/// `AVContentKeySession`: identifier handle, delegate handle and active flag held real as set. No content key session is opened.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVContentKeySession {
    identifier: u64,
    delegate: u64,
    active: bool,
}

impl AVContentKeySession {
    pub fn new() -> Self { Self::default() }
    pub fn set_identifier(&mut self, value: u64) { self.identifier = value; }
    pub fn identifier(&self) -> u64 { self.identifier }
    pub fn set_delegate(&mut self, value: u64) { self.delegate = value; }
    pub fn delegate(&self) -> u64 { self.delegate }
    pub fn set_active(&mut self, value: bool) { self.active = value; }
    pub fn active(&self) -> bool { self.active }
    pub fn description(&self) -> String {
        format!("<AVContentKeySession: identifier={} delegate={} active={}>", self.identifier, self.delegate, self.active)
    }
}


/// `AVContentKeySpecifier`: identifier handle, key system and persistent flag held real as set. No content key specifier is resolved.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVContentKeySpecifier {
    identifier: u64,
    key_system: i64,
    persistent: bool,
}

impl AVContentKeySpecifier {
    pub fn new() -> Self { Self::default() }
    pub fn set_identifier(&mut self, value: u64) { self.identifier = value; }
    pub fn identifier(&self) -> u64 { self.identifier }
    pub fn set_key_system(&mut self, value: i64) { self.key_system = value; }
    pub fn key_system(&self) -> i64 { self.key_system }
    pub fn set_persistent(&mut self, value: bool) { self.persistent = value; }
    pub fn persistent(&self) -> bool { self.persistent }
    pub fn description(&self) -> String {
        format!("<AVContentKeySpecifier: identifier={} keySystem={} persistent={}>", self.identifier, self.key_system, self.persistent)
    }
}


/// `AVContinuityDevice`: connection identifier handle, connected flag and video devices handle held real as set. No continuity device is connected.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVContinuityDevice {
    connection_id: u64,
    is_connected: bool,
    video_devices: u64,
}

impl AVContinuityDevice {
    pub fn new() -> Self { Self::default() }
    pub fn set_connection_id(&mut self, value: u64) { self.connection_id = value; }
    pub fn connection_id(&self) -> u64 { self.connection_id }
    pub fn set_is_connected(&mut self, value: bool) { self.is_connected = value; }
    pub fn is_connected(&self) -> bool { self.is_connected }
    pub fn set_video_devices(&mut self, value: u64) { self.video_devices = value; }
    pub fn video_devices(&self) -> u64 { self.video_devices }
    pub fn description(&self) -> String {
        format!("<AVContinuityDevice: connectionID={} isConnected={} videoDevices={}>", self.connection_id, self.is_connected, self.video_devices)
    }
}


/// `AVCoordinatedPlaybackParticipant`: identifier handle, ready to play flag and suspension reasons handle held real as set. No coordinated playback participant is joined.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCoordinatedPlaybackParticipant {
    identifier: u64,
    ready_to_play: bool,
    suspension_reasons: u64,
}

impl AVCoordinatedPlaybackParticipant {
    pub fn new() -> Self { Self::default() }
    pub fn set_identifier(&mut self, value: u64) { self.identifier = value; }
    pub fn identifier(&self) -> u64 { self.identifier }
    pub fn set_ready_to_play(&mut self, value: bool) { self.ready_to_play = value; }
    pub fn ready_to_play(&self) -> bool { self.ready_to_play }
    pub fn set_suspension_reasons(&mut self, value: u64) { self.suspension_reasons = value; }
    pub fn suspension_reasons(&self) -> u64 { self.suspension_reasons }
    pub fn description(&self) -> String {
        format!("<AVCoordinatedPlaybackParticipant: identifier={} readyToPlay={} suspensionReasons={}>", self.identifier, self.ready_to_play, self.suspension_reasons)
    }
}


/// `AVCoordinatedPlaybackSuspension`: begin date handle, ended flag and reason handle held real as set. No coordinated playback suspension is active.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCoordinatedPlaybackSuspension {
    begin_date: u64,
    ended: bool,
    reason: u64,
}

impl AVCoordinatedPlaybackSuspension {
    pub fn new() -> Self { Self::default() }
    pub fn set_begin_date(&mut self, value: u64) { self.begin_date = value; }
    pub fn begin_date(&self) -> u64 { self.begin_date }
    pub fn set_ended(&mut self, value: bool) { self.ended = value; }
    pub fn ended(&self) -> bool { self.ended }
    pub fn set_reason(&mut self, value: u64) { self.reason = value; }
    pub fn reason(&self) -> u64 { self.reason }
    pub fn description(&self) -> String {
        format!("<AVCoordinatedPlaybackSuspension: beginDate={} ended={} reason={}>", self.begin_date, self.ended, self.reason)
    }
}


/// `AVCustomMediaSelectionScheme`: available languages handle, offer language selection flag and selectors handle held real as set. No custom media selection scheme is applied.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVCustomMediaSelectionScheme {
    available_languages: u64,
    should_offer_language_selection: bool,
    selectors: u64,
}

impl AVCustomMediaSelectionScheme {
    pub fn new() -> Self { Self::default() }
    pub fn set_available_languages(&mut self, value: u64) { self.available_languages = value; }
    pub fn available_languages(&self) -> u64 { self.available_languages }
    pub fn set_should_offer_language_selection(&mut self, value: bool) { self.should_offer_language_selection = value; }
    pub fn should_offer_language_selection(&self) -> bool { self.should_offer_language_selection }
    pub fn set_selectors(&mut self, value: u64) { self.selectors = value; }
    pub fn selectors(&self) -> u64 { self.selectors }
    pub fn description(&self) -> String {
        format!("<AVCustomMediaSelectionScheme: availableLanguages={} shouldOfferLanguageSelection={} selectors={}>", self.available_languages, self.should_offer_language_selection, self.selectors)
    }
}


/// `AVDelegatingPlaybackCoordinatorPlaybackControlCommand`: expected current item identifier handle and originator handle held real as set. No delegating playback control command is issued.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVDelegatingPlaybackCoordinatorPlaybackControlCommand {
    expected_current_item_identifier: u64,
    originator: u64,
}

impl AVDelegatingPlaybackCoordinatorPlaybackControlCommand {
    pub fn new() -> Self { Self::default() }
    pub fn set_expected_current_item_identifier(&mut self, value: u64) { self.expected_current_item_identifier = value; }
    pub fn expected_current_item_identifier(&self) -> u64 { self.expected_current_item_identifier }
    pub fn set_originator(&mut self, value: u64) { self.originator = value; }
    pub fn originator(&self) -> u64 { self.originator }
    pub fn description(&self) -> String {
        format!("<AVDelegatingPlaybackCoordinatorPlaybackControlCommand: expectedCurrentItemIdentifier={} originator={}>", self.expected_current_item_identifier, self.originator)
    }
}


/// `AVDepthData`: available depth data types handle, depth data filtered flag and camera calibration data handle held real as set. No depth data is captured.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVDepthData {
    available_depth_data_types: u64,
    depth_data_filtered: bool,
    camera_calibration_data: u64,
}

impl AVDepthData {
    pub fn new() -> Self { Self::default() }
    pub fn set_available_depth_data_types(&mut self, value: u64) { self.available_depth_data_types = value; }
    pub fn available_depth_data_types(&self) -> u64 { self.available_depth_data_types }
    pub fn set_depth_data_filtered(&mut self, value: bool) { self.depth_data_filtered = value; }
    pub fn is_depth_data_filtered(&self) -> bool { self.depth_data_filtered }
    pub fn set_camera_calibration_data(&mut self, value: u64) { self.camera_calibration_data = value; }
    pub fn camera_calibration_data(&self) -> u64 { self.camera_calibration_data }
    pub fn description(&self) -> String {
        format!("<AVDepthData: availableDepthDataTypes={} depthDataFiltered={} cameraCalibrationData={}>", self.available_depth_data_types, self.depth_data_filtered, self.camera_calibration_data)
    }
}

/// `AVDisplayCriteria`: refresh rate and format description handle held real as set. No display mode is switched.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVDisplayCriteria {
    refresh_rate: f64,
    format_description: u64,
}

impl AVDisplayCriteria {
    pub fn new() -> Self { Self::default() }
    pub fn set_refresh_rate(&mut self, value: f64) { self.refresh_rate = value; }
    pub fn refresh_rate(&self) -> f64 { self.refresh_rate }
    pub fn set_format_description(&mut self, value: u64) { self.format_description = value; }
    pub fn format_description(&self) -> u64 { self.format_description }
    pub fn description(&self) -> String {
        format!("<AVDisplayCriteria: refreshRate={} formatDescription={}>", self.refresh_rate, self.format_description)
    }
}


/// `AVExternalStorageDevice`: display name handle, connected flag and uuid handle held real as set. No external storage device is accessed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVExternalStorageDevice {
    display_name: u64,
    connected: bool,
    uuid: u64,
}

impl AVExternalStorageDevice {
    pub fn new() -> Self { Self::default() }
    pub fn set_display_name(&mut self, value: u64) { self.display_name = value; }
    pub fn display_name(&self) -> u64 { self.display_name }
    pub fn set_connected(&mut self, value: bool) { self.connected = value; }
    pub fn is_connected(&self) -> bool { self.connected }
    pub fn set_uuid(&mut self, value: u64) { self.uuid = value; }
    pub fn uuid(&self) -> u64 { self.uuid }
    pub fn description(&self) -> String {
        format!("<AVExternalStorageDevice: displayName={} connected={} uuid={}>", self.display_name, self.connected, self.uuid)
    }
}


/// `AVExternalStorageDeviceDiscoverySession`: external storage devices handle, supported flag and shared handle held real as set. No external storage device discovery is run.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVExternalStorageDeviceDiscoverySession {
    external_storage_devices: u64,
    supported: bool,
    shared: u64,
}

impl AVExternalStorageDeviceDiscoverySession {
    pub fn new() -> Self { Self::default() }
    pub fn set_external_storage_devices(&mut self, value: u64) { self.external_storage_devices = value; }
    pub fn external_storage_devices(&self) -> u64 { self.external_storage_devices }
    pub fn set_supported(&mut self, value: bool) { self.supported = value; }
    pub fn is_supported(&self) -> bool { self.supported }
    pub fn set_shared(&mut self, value: u64) { self.shared = value; }
    pub fn shared(&self) -> u64 { self.shared }
    pub fn description(&self) -> String {
        format!("<AVExternalStorageDeviceDiscoverySession: externalStorageDevices={} supported={} shared={}>", self.external_storage_devices, self.supported, self.shared)
    }
}


/// `AVExternalSyncDevice`: uuid handle, vendor id and status held real as set. No external sync device is accessed and no clock is synchronized.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVExternalSyncDevice {
    uuid: u64,
    vendor_id: i64,
    status: i64,
}

impl AVExternalSyncDevice {
    pub fn new() -> Self { Self::default() }
    pub fn set_uuid(&mut self, value: u64) { self.uuid = value; }
    pub fn uuid(&self) -> u64 { self.uuid }
    pub fn set_vendor_id(&mut self, value: i64) { self.vendor_id = value; }
    pub fn vendor_id(&self) -> i64 { self.vendor_id }
    pub fn set_status(&mut self, value: i64) { self.status = value; }
    pub fn status(&self) -> i64 { self.status }
    pub fn description(&self) -> String {
        format!("<AVExternalSyncDevice: uuid={} vendorID={} status={}>", self.uuid, self.vendor_id, self.status)
    }
}


/// `AVFragmentedAssetMinder`: assets handle and minding interval held real as set. No fragmented asset is minded and no asset is loaded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVFragmentedAssetMinder {
    assets: u64,
    minding_interval: f64,
}

impl AVFragmentedAssetMinder {
    pub fn new() -> Self { Self::default() }
    pub fn set_assets(&mut self, value: u64) { self.assets = value; }
    pub fn assets(&self) -> u64 { self.assets }
    pub fn set_minding_interval(&mut self, value: f64) { self.minding_interval = value; }
    pub fn minding_interval(&self) -> f64 { self.minding_interval }
    pub fn description(&self) -> String {
        format!("<AVFragmentedAssetMinder: assets={} mindingInterval={}>", self.assets, self.minding_interval)
    }
}


/// `AVFrameRateRange`: minimum frame rate and maximum frame rate held real as set. No frame rate is applied to any capture device.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVFrameRateRange {
    min_frame_rate: f64,
    max_frame_rate: f64,
}

impl AVFrameRateRange {
    pub fn new() -> Self { Self::default() }
    pub fn set_min_frame_rate(&mut self, value: f64) { self.min_frame_rate = value; }
    pub fn min_frame_rate(&self) -> f64 { self.min_frame_rate }
    pub fn set_max_frame_rate(&mut self, value: f64) { self.max_frame_rate = value; }
    pub fn max_frame_rate(&self) -> f64 { self.max_frame_rate }
    pub fn description(&self) -> String {
        format!("<AVFrameRateRange: minFrameRate={} maxFrameRate={}>", self.min_frame_rate, self.max_frame_rate)
    }
}

/// `AVMediaDataStorage`: url handle and options handle held real as set. No media data is stored and no file is opened.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVMediaDataStorage {
    url: u64,
    options: u64,
}

impl AVMediaDataStorage {
    pub fn new() -> Self { Self::default() }
    pub fn set_url(&mut self, value: u64) { self.url = value; }
    pub fn url(&self) -> u64 { self.url }
    pub fn set_options(&mut self, value: u64) { self.options = value; }
    pub fn options(&self) -> u64 { self.options }
    pub fn description(&self) -> String {
        format!("<AVMediaDataStorage: url={} options={}>", self.url, self.options)
    }
}


/// `AVMediaExtensionProperties`: containing bundle name, containing bundle url, extension identifier, extension name and extension url handles held real as set. No media extension is loaded and no bundle is read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVMediaExtensionProperties {
    containing_bundle_name: u64,
    containing_bundle_url: u64,
    extension_identifier: u64,
    extension_name: u64,
    extension_url: u64,
}

impl AVMediaExtensionProperties {
    pub fn new() -> Self { Self::default() }
    pub fn set_containing_bundle_name(&mut self, value: u64) { self.containing_bundle_name = value; }
    pub fn containing_bundle_name(&self) -> u64 { self.containing_bundle_name }
    pub fn set_containing_bundle_url(&mut self, value: u64) { self.containing_bundle_url = value; }
    pub fn containing_bundle_url(&self) -> u64 { self.containing_bundle_url }
    pub fn set_extension_identifier(&mut self, value: u64) { self.extension_identifier = value; }
    pub fn extension_identifier(&self) -> u64 { self.extension_identifier }
    pub fn set_extension_name(&mut self, value: u64) { self.extension_name = value; }
    pub fn extension_name(&self) -> u64 { self.extension_name }
    pub fn set_extension_url(&mut self, value: u64) { self.extension_url = value; }
    pub fn extension_url(&self) -> u64 { self.extension_url }
    pub fn description(&self) -> String {
        format!("<AVMediaExtensionProperties: containingBundleName={} containingBundleURL={} extensionIdentifier={} extensionName={} extensionURL={}>", self.containing_bundle_name, self.containing_bundle_url, self.extension_identifier, self.extension_name, self.extension_url)
    }
}

/// `AVMediaPresentationSelector`: identifier handle, settings handle and display name handle held real as set. No media presentation is selected and no locale is resolved.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVMediaPresentationSelector {
    identifier: u64,
    settings: u64,
    display_name: u64,
}

impl AVMediaPresentationSelector {
    pub fn new() -> Self { Self::default() }
    pub fn set_identifier(&mut self, value: u64) { self.identifier = value; }
    pub fn identifier(&self) -> u64 { self.identifier }
    pub fn set_settings(&mut self, value: u64) { self.settings = value; }
    pub fn settings(&self) -> u64 { self.settings }
    pub fn set_display_name(&mut self, value: u64) { self.display_name = value; }
    pub fn display_name_for_locale_identifier(&self, _locale_identifier: u64) -> u64 { self.display_name }
    pub fn description(&self) -> String {
        format!("<AVMediaPresentationSelector: identifier={} settings={} displayName={}>", self.identifier, self.settings, self.display_name)
    }
}


/// `AVMediaPresentationSetting`: media characteristic handle and display name handle held real as set. No media presentation setting is applied and no locale is resolved.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVMediaPresentationSetting {
    media_characteristic: u64,
    display_name: u64,
}

impl AVMediaPresentationSetting {
    pub fn new() -> Self { Self::default() }
    pub fn set_media_characteristic(&mut self, value: u64) { self.media_characteristic = value; }
    pub fn media_characteristic(&self) -> u64 { self.media_characteristic }
    pub fn set_display_name(&mut self, value: u64) { self.display_name = value; }
    pub fn display_name_for_locale_identifier(&self, _locale_identifier: u64) -> u64 { self.display_name }
    pub fn description(&self) -> String {
        format!("<AVMediaPresentationSetting: mediaCharacteristic={} displayName={}>", self.media_characteristic, self.display_name)
    }
}

/// `AVMediaSelection`: asset handle and selected media option handle held real as set. No media selection is applied and no asset is loaded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVMediaSelection {
    asset: u64,
    selected_media_option: u64,
}

impl AVMediaSelection {
    pub fn new() -> Self { Self::default() }
    pub fn set_asset(&mut self, value: u64) { self.asset = value; }
    pub fn asset(&self) -> u64 { self.asset }
    pub fn set_selected_media_option(&mut self, value: u64) { self.selected_media_option = value; }
    pub fn selected_media_option_in(&self, _group: u64) -> u64 { self.selected_media_option }
    pub fn description(&self) -> String {
        format!("<AVMediaSelection: asset={} selectedMediaOption={}>", self.asset, self.selected_media_option)
    }
}


/// `AVMediaSelectionGroup`: options handle, default option handle and allows empty selection flag held real as set. No media selection group is resolved and no option is selected.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVMediaSelectionGroup {
    options: u64,
    default_option: u64,
    allows_empty_selection: bool,
}

impl AVMediaSelectionGroup {
    pub fn new() -> Self { Self::default() }
    pub fn set_options(&mut self, value: u64) { self.options = value; }
    pub fn options(&self) -> u64 { self.options }
    pub fn set_default_option(&mut self, value: u64) { self.default_option = value; }
    pub fn default_option(&self) -> u64 { self.default_option }
    pub fn set_allows_empty_selection(&mut self, value: bool) { self.allows_empty_selection = value; }
    pub fn allows_empty_selection(&self) -> bool { self.allows_empty_selection }
    pub fn description(&self) -> String {
        format!("<AVMediaSelectionGroup: options={} defaultOption={} allowsEmptySelection={}>", self.options, self.default_option, self.allows_empty_selection)
    }
}


/// `AVMediaSelectionOption`: display name handle, media type handle and playable flag held real as set. No media selection option is applied and no media is played.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVMediaSelectionOption {
    display_name: u64,
    media_type: u64,
    playable: bool,
}

impl AVMediaSelectionOption {
    pub fn new() -> Self { Self::default() }
    pub fn set_display_name(&mut self, value: u64) { self.display_name = value; }
    pub fn display_name(&self) -> u64 { self.display_name }
    pub fn set_media_type(&mut self, value: u64) { self.media_type = value; }
    pub fn media_type(&self) -> u64 { self.media_type }
    pub fn set_playable(&mut self, value: bool) { self.playable = value; }
    pub fn playable(&self) -> bool { self.playable }
    pub fn description(&self) -> String {
        format!("<AVMediaSelectionOption: displayName={} mediaType={} playable={}>", self.display_name, self.media_type, self.playable)
    }
}


/// `AVMetadataGroup`: classifying label handle, items handle and unique id handle held real as set. No metadata group is resolved and no metadata item is loaded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVMetadataGroup {
    classifying_label: u64,
    items: u64,
    unique_id: u64,
}

impl AVMetadataGroup {
    pub fn new() -> Self { Self::default() }
    pub fn set_classifying_label(&mut self, value: u64) { self.classifying_label = value; }
    pub fn classifying_label(&self) -> u64 { self.classifying_label }
    pub fn set_items(&mut self, value: u64) { self.items = value; }
    pub fn items(&self) -> u64 { self.items }
    pub fn set_unique_id(&mut self, value: u64) { self.unique_id = value; }
    pub fn unique_id(&self) -> u64 { self.unique_id }
    pub fn description(&self) -> String {
        format!("<AVMetadataGroup: classifyingLabel={} items={} uniqueID={}>", self.classifying_label, self.items, self.unique_id)
    }
}



/// `AVMetadataItem`: identifier handle, key space handle and value handle held real as set. No metadata item value is loaded and no metadata is resolved.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVMetadataItem {
    identifier: u64,
    key_space: u64,
    value: u64,
}

impl AVMetadataItem {
    pub fn new() -> Self { Self::default() }
    pub fn set_identifier(&mut self, value: u64) { self.identifier = value; }
    pub fn identifier(&self) -> u64 { self.identifier }
    pub fn set_key_space(&mut self, value: u64) { self.key_space = value; }
    pub fn key_space(&self) -> u64 { self.key_space }
    pub fn set_value(&mut self, value: u64) { self.value = value; }
    pub fn value(&self) -> u64 { self.value }
    pub fn description(&self) -> String {
        format!("<AVMetadataItem: identifier={} keySpace={} value={}>", self.identifier, self.key_space, self.value)
    }
}


/// `AVMetadataItemFilter`: for sharing flag held real as set. No metadata item is filtered and no sharing filter is applied.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVMetadataItemFilter {
    for_sharing: bool,
}

impl AVMetadataItemFilter {
    pub fn new() -> Self { Self::default() }
    pub fn set_for_sharing(&mut self, value: bool) { self.for_sharing = value; }
    pub fn for_sharing(&self) -> bool { self.for_sharing }
    pub fn description(&self) -> String {
        format!("<AVMetadataItemFilter: forSharing={}>", self.for_sharing)
    }
}



/// `AVMetadataItemValueRequest`: metadata item handle, value handle and error handle held real as set. No metadata value request is answered and no value is loaded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVMetadataItemValueRequest {
    metadata_item: u64,
    value: u64,
    error: u64,
}

impl AVMetadataItemValueRequest {
    pub fn new() -> Self { Self::default() }
    pub fn set_metadata_item(&mut self, value: u64) { self.metadata_item = value; }
    pub fn metadata_item(&self) -> u64 { self.metadata_item }
    pub fn set_value(&mut self, value: u64) { self.value = value; }
    pub fn value(&self) -> u64 { self.value }
    pub fn set_error(&mut self, value: u64) { self.error = value; }
    pub fn error(&self) -> u64 { self.error }
    pub fn description(&self) -> String {
        format!("<AVMetadataItemValueRequest: metadataItem={} value={} error={}>", self.metadata_item, self.value, self.error)
    }
}


/// `AVMetadataObject`: type handle, duration handle and time handle held real as set. No metadata object is detected and no bounds are computed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVMetadataObject {
    type_: u64,
    duration: u64,
    time: u64,
}

impl AVMetadataObject {
    pub fn new() -> Self { Self::default() }
    pub fn set_type_(&mut self, value: u64) { self.type_ = value; }
    pub fn type_(&self) -> u64 { self.type_ }
    pub fn set_duration(&mut self, value: u64) { self.duration = value; }
    pub fn duration(&self) -> u64 { self.duration }
    pub fn set_time(&mut self, value: u64) { self.time = value; }
    pub fn time(&self) -> u64 { self.time }
    pub fn description(&self) -> String {
        format!("<AVMetadataObject: type={} duration={} time={}>", self.type_, self.duration, self.time)
    }
}


/// `AVMetricEvent`: date handle, media time handle and session id handle held real as set. No metric event is recorded and no session is tracked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVMetricEvent {
    date: u64,
    media_time: u64,
    session_id: u64,
}

impl AVMetricEvent {
    pub fn new() -> Self { Self::default() }
    pub fn set_date(&mut self, value: u64) { self.date = value; }
    pub fn date(&self) -> u64 { self.date }
    pub fn set_media_time(&mut self, value: u64) { self.media_time = value; }
    pub fn media_time(&self) -> u64 { self.media_time }
    pub fn set_session_id(&mut self, value: u64) { self.session_id = value; }
    pub fn session_id(&self) -> u64 { self.session_id }
    pub fn description(&self) -> String {
        format!("<AVMetricEvent: date={} mediaTime={} sessionID={}>", self.date, self.media_time, self.session_id)
    }
}


/// `AVMetricEventStream`: publisher handle, subscriber handle and queue handle held real as set. No metric event is published and no subscription is delivered.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVMetricEventStream {
    publisher: u64,
    subscriber: u64,
    queue: u64,
}

impl AVMetricEventStream {
    pub fn new() -> Self { Self::default() }
    pub fn set_publisher(&mut self, value: u64) { self.publisher = value; }
    pub fn publisher(&self) -> u64 { self.publisher }
    pub fn set_subscriber(&mut self, value: u64) { self.subscriber = value; }
    pub fn subscriber(&self) -> u64 { self.subscriber }
    pub fn set_queue(&mut self, value: u64) { self.queue = value; }
    pub fn queue(&self) -> u64 { self.queue }
    pub fn description(&self) -> String {
        format!("<AVMetricEventStream: publisher={} subscriber={} queue={}>", self.publisher, self.subscriber, self.queue)
    }
}


/// `AVMetricMediaRendition`: stable id handle and url handle held real as set. No media rendition is resolved and no url is fetched.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVMetricMediaRendition {
    stable_id: u64,
    url: u64,
}

impl AVMetricMediaRendition {
    pub fn new() -> Self { Self::default() }
    pub fn set_stable_id(&mut self, value: u64) { self.stable_id = value; }
    pub fn stable_id(&self) -> u64 { self.stable_id }
    pub fn set_url(&mut self, value: u64) { self.url = value; }
    pub fn url(&self) -> u64 { self.url }
    pub fn description(&self) -> String {
        format!("<AVMetricMediaRendition: stableID={} url={}>", self.stable_id, self.url)
    }
}


/// `AVOutputSettingsAssistant`: preset handle, audio settings handle and video settings handle held real as set. No output settings are applied and no export is configured.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVOutputSettingsAssistant {
    preset: u64,
    audio_settings: u64,
    video_settings: u64,
}

impl AVOutputSettingsAssistant {
    pub fn new() -> Self { Self::default() }
    pub fn set_preset(&mut self, value: u64) { self.preset = value; }
    pub fn preset(&self) -> u64 { self.preset }
    pub fn set_audio_settings(&mut self, value: u64) { self.audio_settings = value; }
    pub fn audio_settings(&self) -> u64 { self.audio_settings }
    pub fn set_video_settings(&mut self, value: u64) { self.video_settings = value; }
    pub fn video_settings(&self) -> u64 { self.video_settings }
    pub fn description(&self) -> String {
        format!("<AVOutputSettingsAssistant: preset={} audioSettings={} videoSettings={}>", self.preset, self.audio_settings, self.video_settings)
    }
}


/// `AVPlannedSegmentConfiguration`: duration handle and output settings handle held real as set. No segment is planned and no output settings are applied.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlannedSegmentConfiguration {
    duration: u64,
    output_settings: u64,
}

impl AVPlannedSegmentConfiguration {
    pub fn new() -> Self { Self::default() }
    pub fn set_duration(&mut self, value: u64) { self.duration = value; }
    pub fn duration(&self) -> u64 { self.duration }
    pub fn set_output_settings(&mut self, value: u64) { self.output_settings = value; }
    pub fn output_settings(&self) -> u64 { self.output_settings }
    pub fn description(&self) -> String {
        format!("<AVPlannedSegmentConfiguration: duration={} outputSettings={}>", self.duration, self.output_settings)
    }
}


/// `AVPlannedSegmentWritingRequest`: output url handle, progress handle and assembly track id handle held real as set. No segment file is written and no request is finished.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlannedSegmentWritingRequest {
    output_url: u64,
    progress: u64,
    assembly_track_id: u64,
}

impl AVPlannedSegmentWritingRequest {
    pub fn new() -> Self { Self::default() }
    pub fn set_output_url(&mut self, value: u64) { self.output_url = value; }
    pub fn output_url(&self) -> u64 { self.output_url }
    pub fn set_progress(&mut self, value: u64) { self.progress = value; }
    pub fn progress(&self) -> u64 { self.progress }
    pub fn set_assembly_track_id(&mut self, value: u64) { self.assembly_track_id = value; }
    pub fn assembly_track_id(&self) -> u64 { self.assembly_track_id }
    pub fn description(&self) -> String {
        format!("<AVPlannedSegmentWritingRequest: outputURL={} progress={} assemblyTrackID={}>", self.output_url, self.progress, self.assembly_track_id)
    }
}


/// `AVPlaybackCoordinationMedium`: identifier handle and participants handle held real as set. No coordination medium is joined and no participant is contacted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlaybackCoordinationMedium {
    identifier: u64,
    participants: u64,
}

impl AVPlaybackCoordinationMedium {
    pub fn new() -> Self { Self::default() }
    pub fn set_identifier(&mut self, value: u64) { self.identifier = value; }
    pub fn identifier(&self) -> u64 { self.identifier }
    pub fn set_participants(&mut self, value: u64) { self.participants = value; }
    pub fn participants(&self) -> u64 { self.participants }
    pub fn description(&self) -> String {
        format!("<AVPlaybackCoordinationMedium: identifier={} participants={}>", self.identifier, self.participants)
    }
}


/// `AVPlaybackCoordinator`: delegate handle, participants handle and identifier handle held real as set. No playback is coordinated and no participant is contacted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlaybackCoordinator {
    delegate: u64,
    participants: u64,
    identifier: u64,
}

impl AVPlaybackCoordinator {
    pub fn new() -> Self { Self::default() }
    pub fn set_delegate(&mut self, value: u64) { self.delegate = value; }
    pub fn delegate(&self) -> u64 { self.delegate }
    pub fn set_participants(&mut self, value: u64) { self.participants = value; }
    pub fn participants(&self) -> u64 { self.participants }
    pub fn set_identifier(&mut self, value: u64) { self.identifier = value; }
    pub fn identifier(&self) -> u64 { self.identifier }
    pub fn description(&self) -> String {
        format!("<AVPlaybackCoordinator: delegate={} participants={} identifier={}>", self.delegate, self.participants, self.identifier)
    }
}


/// `AVPlayerInterstitialEvent`: primary item handle, identifier handle, and template items handle held real as set. No interstitial event is scheduled and no primary item is played.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlayerInterstitialEvent {
    primary_item: u64,
    identifier: u64,
    template_items: u64,
}

impl AVPlayerInterstitialEvent {
    pub fn new() -> Self { Self::default() }
    pub fn set_primary_item(&mut self, value: u64) { self.primary_item = value; }
    pub fn primary_item(&self) -> u64 { self.primary_item }
    pub fn set_identifier(&mut self, value: u64) { self.identifier = value; }
    pub fn identifier(&self) -> u64 { self.identifier }
    pub fn set_template_items(&mut self, value: u64) { self.template_items = value; }
    pub fn template_items(&self) -> u64 { self.template_items }
    pub fn description(&self) -> String {
        format!("<AVPlayerInterstitialEvent: primaryItem={} identifier={} templateItems={}>", self.primary_item, self.identifier, self.template_items)
    }
}


/// `AVPlayerInterstitialEventMonitor`: primary player handle, interstitial player handle, and current event handle held real as set. No interstitial event is monitored and no player is observed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlayerInterstitialEventMonitor {
    primary_player: u64,
    interstitial_player: u64,
    current_event: u64,
}

impl AVPlayerInterstitialEventMonitor {
    pub fn new() -> Self { Self::default() }
    pub fn set_primary_player(&mut self, value: u64) { self.primary_player = value; }
    pub fn primary_player(&self) -> u64 { self.primary_player }
    pub fn set_interstitial_player(&mut self, value: u64) { self.interstitial_player = value; }
    pub fn interstitial_player(&self) -> u64 { self.interstitial_player }
    pub fn set_current_event(&mut self, value: u64) { self.current_event = value; }
    pub fn current_event(&self) -> u64 { self.current_event }
    pub fn description(&self) -> String {
        format!("<AVPlayerInterstitialEventMonitor: primaryPlayer={} interstitialPlayer={} currentEvent={}>", self.primary_player, self.interstitial_player, self.current_event)
    }
}


/// `AVPlayerItemAccessLog`: events handle, extended log data handle, and extended log data string encoding handle held real as set. No access log is collected and no event is recorded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlayerItemAccessLog {
    events: u64,
    extended_log_data: u64,
    extended_log_data_string_encoding: u64,
}

impl AVPlayerItemAccessLog {
    pub fn new() -> Self { Self::default() }
    pub fn set_events(&mut self, value: u64) { self.events = value; }
    pub fn events(&self) -> u64 { self.events }
    pub fn set_extended_log_data(&mut self, value: u64) { self.extended_log_data = value; }
    pub fn extended_log_data(&self) -> u64 { self.extended_log_data }
    pub fn set_extended_log_data_string_encoding(&mut self, value: u64) { self.extended_log_data_string_encoding = value; }
    pub fn extended_log_data_string_encoding(&self) -> u64 { self.extended_log_data_string_encoding }
    pub fn description(&self) -> String {
        format!("<AVPlayerItemAccessLog: events={} extendedLogData={} extendedLogDataStringEncoding={}>", self.events, self.extended_log_data, self.extended_log_data_string_encoding)
    }
}


/// `AVPlayerItemAccessLogEvent`: uri handle, playback session id handle, and server address handle held real as set. No access log event is recorded and no server is contacted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlayerItemAccessLogEvent {
    uri: u64,
    playback_session_id: u64,
    server_address: u64,
}

impl AVPlayerItemAccessLogEvent {
    pub fn new() -> Self { Self::default() }
    pub fn set_uri(&mut self, value: u64) { self.uri = value; }
    pub fn uri(&self) -> u64 { self.uri }
    pub fn set_playback_session_id(&mut self, value: u64) { self.playback_session_id = value; }
    pub fn playback_session_id(&self) -> u64 { self.playback_session_id }
    pub fn set_server_address(&mut self, value: u64) { self.server_address = value; }
    pub fn server_address(&self) -> u64 { self.server_address }
    pub fn description(&self) -> String {
        format!("<AVPlayerItemAccessLogEvent: URI={} playbackSessionID={} serverAddress={}>", self.uri, self.playback_session_id, self.server_address)
    }
}



/// `AVPlayerItemErrorLog`: events handle, extended log data handle, and extended log data string encoding handle held real as set. No error log is collected and no event is recorded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlayerItemErrorLog {
    events: u64,
    extended_log_data: u64,
    extended_log_data_string_encoding: u64,
}

impl AVPlayerItemErrorLog {
    pub fn new() -> Self { Self::default() }
    pub fn set_events(&mut self, value: u64) { self.events = value; }
    pub fn events(&self) -> u64 { self.events }
    pub fn set_extended_log_data(&mut self, value: u64) { self.extended_log_data = value; }
    pub fn extended_log_data(&self) -> u64 { self.extended_log_data }
    pub fn set_extended_log_data_string_encoding(&mut self, value: u64) { self.extended_log_data_string_encoding = value; }
    pub fn extended_log_data_string_encoding(&self) -> u64 { self.extended_log_data_string_encoding }
    pub fn description(&self) -> String {
        format!("<AVPlayerItemErrorLog: events={} extendedLogData={} extendedLogDataStringEncoding={}>", self.events, self.extended_log_data, self.extended_log_data_string_encoding)
    }
}


/// `AVPlayerItemErrorLogEvent`: uri handle, error domain handle, and error comment handle held real as set. No error log event is recorded and no server is contacted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlayerItemErrorLogEvent {
    uri: u64,
    error_domain: u64,
    error_comment: u64,
}

impl AVPlayerItemErrorLogEvent {
    pub fn new() -> Self { Self::default() }
    pub fn set_uri(&mut self, value: u64) { self.uri = value; }
    pub fn uri(&self) -> u64 { self.uri }
    pub fn set_error_domain(&mut self, value: u64) { self.error_domain = value; }
    pub fn error_domain(&self) -> u64 { self.error_domain }
    pub fn set_error_comment(&mut self, value: u64) { self.error_comment = value; }
    pub fn error_comment(&self) -> u64 { self.error_comment }
    pub fn description(&self) -> String {
        format!("<AVPlayerItemErrorLogEvent: URI={} errorDomain={} errorComment={}>", self.uri, self.error_domain, self.error_comment)
    }
}


/// `AVPlayerItemIntegratedTimeline`: current date handle, current snapshot handle, and current time handle held real as set. No timeline is tracked and no snapshot is taken.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlayerItemIntegratedTimeline {
    current_date: u64,
    current_snapshot: u64,
    current_time: u64,
}

impl AVPlayerItemIntegratedTimeline {
    pub fn new() -> Self { Self::default() }
    pub fn set_current_date(&mut self, value: u64) { self.current_date = value; }
    pub fn current_date(&self) -> u64 { self.current_date }
    pub fn set_current_snapshot(&mut self, value: u64) { self.current_snapshot = value; }
    pub fn current_snapshot(&self) -> u64 { self.current_snapshot }
    pub fn set_current_time(&mut self, value: u64) { self.current_time = value; }
    pub fn current_time(&self) -> u64 { self.current_time }
    pub fn description(&self) -> String {
        format!("<AVPlayerItemIntegratedTimeline: currentDate={} currentSnapshot={} currentTime={}>", self.current_date, self.current_snapshot, self.current_time)
    }
}


/// `AVPlayerItemIntegratedTimelineSnapshot`: current date handle, current segment handle, and segments handle held real as set. No snapshot is taken and no segment is played.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlayerItemIntegratedTimelineSnapshot {
    current_date: u64,
    current_segment: u64,
    segments: u64,
}

impl AVPlayerItemIntegratedTimelineSnapshot {
    pub fn new() -> Self { Self::default() }
    pub fn set_current_date(&mut self, value: u64) { self.current_date = value; }
    pub fn current_date(&self) -> u64 { self.current_date }
    pub fn set_current_segment(&mut self, value: u64) { self.current_segment = value; }
    pub fn current_segment(&self) -> u64 { self.current_segment }
    pub fn set_segments(&mut self, value: u64) { self.segments = value; }
    pub fn segments(&self) -> u64 { self.segments }
    pub fn description(&self) -> String {
        format!("<AVPlayerItemIntegratedTimelineSnapshot: currentDate={} currentSegment={} segments={}>", self.current_date, self.current_segment, self.segments)
    }
}


/// `AVPlayerItemMediaDataCollector`: delegate handle, identifiers handle, queue handle held real as set. No media data is collected and no delegate is called.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlayerItemMediaDataCollector {
    delegate: u64,
    identifiers: u64,
    queue: u64,
}

impl AVPlayerItemMediaDataCollector {
    pub fn new() -> Self { Self::default() }
    pub fn set_delegate(&mut self, value: u64) { self.delegate = value; }
    pub fn delegate(&self) -> u64 { self.delegate }
    pub fn set_identifiers(&mut self, value: u64) { self.identifiers = value; }
    pub fn identifiers(&self) -> u64 { self.identifiers }
    pub fn set_queue(&mut self, value: u64) { self.queue = value; }
    pub fn queue(&self) -> u64 { self.queue }
    pub fn description(&self) -> String {
        format!("<AVPlayerItemMediaDataCollector: delegate={} identifiers={} queue={}>", self.delegate, self.identifiers, self.queue)
    }
}


/// `AVPlayerItemOutput`: delegate handle, queue handle, suppresses player rendering handle held real as set. No output is produced and no rendering is suppressed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlayerItemOutput {
    delegate: u64,
    queue: u64,
    suppresses_player_rendering: u64,
}

impl AVPlayerItemOutput {
    pub fn new() -> Self { Self::default() }
    pub fn set_delegate(&mut self, value: u64) { self.delegate = value; }
    pub fn delegate(&self) -> u64 { self.delegate }
    pub fn set_queue(&mut self, value: u64) { self.queue = value; }
    pub fn queue(&self) -> u64 { self.queue }
    pub fn set_suppresses_player_rendering(&mut self, value: u64) { self.suppresses_player_rendering = value; }
    pub fn suppresses_player_rendering(&self) -> u64 { self.suppresses_player_rendering }
    pub fn description(&self) -> String {
        format!("<AVPlayerItemOutput: delegate={} queue={} suppressesPlayerRendering={}>", self.delegate, self.queue, self.suppresses_player_rendering)
    }
}


/// `AVPlayerItemSampleBufferOutputConfiguration`: track ids handle, media type handle, queue handle held real as set. No sample buffer output is configured and no samples are delivered.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlayerItemSampleBufferOutputConfiguration {
    track_ids: u64,
    media_type: u64,
    queue: u64,
}

impl AVPlayerItemSampleBufferOutputConfiguration {
    pub fn new() -> Self { Self::default() }
    pub fn set_track_ids(&mut self, value: u64) { self.track_ids = value; }
    pub fn track_ids(&self) -> u64 { self.track_ids }
    pub fn set_media_type(&mut self, value: u64) { self.media_type = value; }
    pub fn media_type(&self) -> u64 { self.media_type }
    pub fn set_queue(&mut self, value: u64) { self.queue = value; }
    pub fn queue(&self) -> u64 { self.queue }
    pub fn description(&self) -> String {
        format!("<AVPlayerItemSampleBufferOutputConfiguration: trackIDs={} mediaType={} queue={}>", self.track_ids, self.media_type, self.queue)
    }
}


/// `AVPlayerItemSegment`: start time handle, duration handle, identifier handle held real as set. No segment is played and no time is mapped.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlayerItemSegment {
    start_time: u64,
    duration: u64,
    identifier: u64,
}

impl AVPlayerItemSegment {
    pub fn new() -> Self { Self::default() }
    pub fn set_start_time(&mut self, value: u64) { self.start_time = value; }
    pub fn start_time(&self) -> u64 { self.start_time }
    pub fn set_duration(&mut self, value: u64) { self.duration = value; }
    pub fn duration(&self) -> u64 { self.duration }
    pub fn set_identifier(&mut self, value: u64) { self.identifier = value; }
    pub fn identifier(&self) -> u64 { self.identifier }
    pub fn description(&self) -> String {
        format!("<AVPlayerItemSegment: startTime={} duration={} identifier={}>", self.start_time, self.duration, self.identifier)
    }
}


/// `AVPlayerItemTrack`: asset track handle, current video frame rate handle, video field mode handle held real as set. No track is played and no frame rate is measured.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlayerItemTrack {
    asset_track: u64,
    current_video_frame_rate: u64,
    video_field_mode: u64,
}

impl AVPlayerItemTrack {
    pub fn new() -> Self { Self::default() }
    pub fn set_asset_track(&mut self, value: u64) { self.asset_track = value; }
    pub fn asset_track(&self) -> u64 { self.asset_track }
    pub fn set_current_video_frame_rate(&mut self, value: u64) { self.current_video_frame_rate = value; }
    pub fn current_video_frame_rate(&self) -> u64 { self.current_video_frame_rate }
    pub fn set_video_field_mode(&mut self, value: u64) { self.video_field_mode = value; }
    pub fn video_field_mode(&self) -> u64 { self.video_field_mode }
    pub fn description(&self) -> String {
        format!("<AVPlayerItemTrack: assetTrack={} currentVideoFrameRate={} videoFieldMode={}>", self.asset_track, self.current_video_frame_rate, self.video_field_mode)
    }
}


/// `AVPlayerMediaSelectionCriteria`: preferred languages handle, preferred media characteristics handle, principal media characteristics handle held real as set. No media selection is made and no option is chosen.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlayerMediaSelectionCriteria {
    preferred_languages: u64,
    preferred_media_characteristics: u64,
    principal_media_characteristics: u64,
}

impl AVPlayerMediaSelectionCriteria {
    pub fn new() -> Self { Self::default() }
    pub fn set_preferred_languages(&mut self, value: u64) { self.preferred_languages = value; }
    pub fn preferred_languages(&self) -> u64 { self.preferred_languages }
    pub fn set_preferred_media_characteristics(&mut self, value: u64) { self.preferred_media_characteristics = value; }
    pub fn preferred_media_characteristics(&self) -> u64 { self.preferred_media_characteristics }
    pub fn set_principal_media_characteristics(&mut self, value: u64) { self.principal_media_characteristics = value; }
    pub fn principal_media_characteristics(&self) -> u64 { self.principal_media_characteristics }
    pub fn description(&self) -> String {
        format!("<AVPlayerMediaSelectionCriteria: preferredLanguages={} preferredMediaCharacteristics={} principalMediaCharacteristics={}>", self.preferred_languages, self.preferred_media_characteristics, self.principal_media_characteristics)
    }
}


/// `AVPlayerVideoOutput`: specification handle, sample handle, tagged buffers handle held real as set. No video output is produced and no sample is copied.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPlayerVideoOutput {
    specification: u64,
    sample: u64,
    tagged_buffers: u64,
}

impl AVPlayerVideoOutput {
    pub fn new() -> Self { Self::default() }
    pub fn set_specification(&mut self, value: u64) { self.specification = value; }
    pub fn specification(&self) -> u64 { self.specification }
    pub fn set_sample(&mut self, value: u64) { self.sample = value; }
    pub fn sample(&self) -> u64 { self.sample }
    pub fn set_tagged_buffers(&mut self, value: u64) { self.tagged_buffers = value; }
    pub fn tagged_buffers(&self) -> u64 { self.tagged_buffers }
    pub fn description(&self) -> String {
        format!("<AVPlayerVideoOutput: specification={} sample={} taggedBuffers={}>", self.specification, self.sample, self.tagged_buffers)
    }
}


/// `AVPortraitEffectsMatte`: matting image handle, pixel format type handle, exif orientation handle held real as set. No matte is generated and no image is matted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVPortraitEffectsMatte {
    matting_image: u64,
    pixel_format_type: u64,
    exif_orientation: u64,
}

impl AVPortraitEffectsMatte {
    pub fn new() -> Self { Self::default() }
    pub fn set_matting_image(&mut self, value: u64) { self.matting_image = value; }
    pub fn matting_image(&self) -> u64 { self.matting_image }
    pub fn set_pixel_format_type(&mut self, value: u64) { self.pixel_format_type = value; }
    pub fn pixel_format_type(&self) -> u64 { self.pixel_format_type }
    pub fn set_exif_orientation(&mut self, value: u64) { self.exif_orientation = value; }
    pub fn exif_orientation(&self) -> u64 { self.exif_orientation }
    pub fn description(&self) -> String {
        format!("<AVPortraitEffectsMatte: mattingImage={} pixelFormatType={} exifOrientation={}>", self.matting_image, self.pixel_format_type, self.exif_orientation)
    }
}


/// `AVProVideoStorage`: initial capacity handle, remaining capacity handle, busy reasons handle held real as set. No storage is adjusted and no capacity is replenished.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVProVideoStorage {
    initial_capacity: u64,
    remaining_capacity: u64,
    busy_reasons: u64,
}

impl AVProVideoStorage {
    pub fn new() -> Self { Self::default() }
    pub fn set_initial_capacity(&mut self, value: u64) { self.initial_capacity = value; }
    pub fn initial_capacity(&self) -> u64 { self.initial_capacity }
    pub fn set_remaining_capacity(&mut self, value: u64) { self.remaining_capacity = value; }
    pub fn remaining_capacity(&self) -> u64 { self.remaining_capacity }
    pub fn set_busy_reasons(&mut self, value: u64) { self.busy_reasons = value; }
    pub fn busy_reasons(&self) -> u64 { self.busy_reasons }
    pub fn description(&self) -> String {
        format!("<AVProVideoStorage: initialCapacity={} remainingCapacity={} busyReasons={}>", self.initial_capacity, self.remaining_capacity, self.busy_reasons)
    }
}


/// `AVRenderedCaptionImage`: pixel buffer handle, position handle, read only pixel buffer handle held real as set. No caption is rendered and no image is produced.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVRenderedCaptionImage {
    pixel_buffer: u64,
    position: u64,
    read_only_pixel_buffer: u64,
}

impl AVRenderedCaptionImage {
    pub fn new() -> Self { Self::default() }
    pub fn set_pixel_buffer(&mut self, value: u64) { self.pixel_buffer = value; }
    pub fn pixel_buffer(&self) -> u64 { self.pixel_buffer }
    pub fn set_position(&mut self, value: u64) { self.position = value; }
    pub fn position(&self) -> u64 { self.position }
    pub fn set_read_only_pixel_buffer(&mut self, value: u64) { self.read_only_pixel_buffer = value; }
    pub fn read_only_pixel_buffer(&self) -> u64 { self.read_only_pixel_buffer }
    pub fn description(&self) -> String {
        format!("<AVRenderedCaptionImage: pixelBuffer={} position={} readOnlyPixelBuffer={}>", self.pixel_buffer, self.position, self.read_only_pixel_buffer)
    }
}


/// `AVRouteDetector`: detects custom routes handle, route detection enabled handle, multiple routes detected handle held real as set. No route is detected and no detection is enabled.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVRouteDetector {
    detects_custom_routes: u64,
    route_detection_enabled: u64,
    multiple_routes_detected: u64,
}

impl AVRouteDetector {
    pub fn new() -> Self { Self::default() }
    pub fn set_detects_custom_routes(&mut self, value: u64) { self.detects_custom_routes = value; }
    pub fn detects_custom_routes(&self) -> u64 { self.detects_custom_routes }
    pub fn set_route_detection_enabled(&mut self, value: u64) { self.route_detection_enabled = value; }
    pub fn route_detection_enabled(&self) -> u64 { self.route_detection_enabled }
    pub fn set_multiple_routes_detected(&mut self, value: u64) { self.multiple_routes_detected = value; }
    pub fn multiple_routes_detected(&self) -> u64 { self.multiple_routes_detected }
    pub fn description(&self) -> String {
        format!("<AVRouteDetector: detectsCustomRoutes={} routeDetectionEnabled={} multipleRoutesDetected={}>", self.detects_custom_routes, self.route_detection_enabled, self.multiple_routes_detected)
    }
}


/// `AVSampleBufferAudioRenderer`: allowed audio spatialization formats handle, audio output device unique id handle, audio time pitch algorithm handle held real as set. No audio is rendered and no sample buffer is enqueued.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVSampleBufferAudioRenderer {
    allowed_audio_spatialization_formats: u64,
    audio_output_device_unique_id: u64,
    audio_time_pitch_algorithm: u64,
}

impl AVSampleBufferAudioRenderer {
    pub fn new() -> Self { Self::default() }
    pub fn set_allowed_audio_spatialization_formats(&mut self, value: u64) { self.allowed_audio_spatialization_formats = value; }
    pub fn allowed_audio_spatialization_formats(&self) -> u64 { self.allowed_audio_spatialization_formats }
    pub fn set_audio_output_device_unique_id(&mut self, value: u64) { self.audio_output_device_unique_id = value; }
    pub fn audio_output_device_unique_id(&self) -> u64 { self.audio_output_device_unique_id }
    pub fn set_audio_time_pitch_algorithm(&mut self, value: u64) { self.audio_time_pitch_algorithm = value; }
    pub fn audio_time_pitch_algorithm(&self) -> u64 { self.audio_time_pitch_algorithm }
    pub fn description(&self) -> String {
        format!("<AVSampleBufferAudioRenderer: allowedAudioSpatializationFormats={} audioOutputDeviceUniqueID={} audioTimePitchAlgorithm={}>", self.allowed_audio_spatialization_formats, self.audio_output_device_unique_id, self.audio_time_pitch_algorithm)
    }
}


/// `AVSampleBufferGenerator`: asset handle, timebase handle, batch handle held real as set. No sample buffer is generated and no batch is made.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVSampleBufferGenerator {
    asset: u64,
    timebase: u64,
    batch: u64,
}

impl AVSampleBufferGenerator {
    pub fn new() -> Self { Self::default() }
    pub fn set_asset(&mut self, value: u64) { self.asset = value; }
    pub fn asset(&self) -> u64 { self.asset }
    pub fn set_timebase(&mut self, value: u64) { self.timebase = value; }
    pub fn timebase(&self) -> u64 { self.timebase }
    pub fn set_batch(&mut self, value: u64) { self.batch = value; }
    pub fn batch(&self) -> u64 { self.batch }
    pub fn description(&self) -> String {
        format!("<AVSampleBufferGenerator: asset={} timebase={} batch={}>", self.asset, self.timebase, self.batch)
    }
}


/// `AVSampleBufferGeneratorBatch`: completion handler handle, data ready completion handler handle, cancelled handle held real as set. No data is made ready and nothing is cancelled.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVSampleBufferGeneratorBatch {
    completion_handler: u64,
    data_ready_completion_handler: u64,
    cancelled: u64,
}

impl AVSampleBufferGeneratorBatch {
    pub fn new() -> Self { Self::default() }
    pub fn set_completion_handler(&mut self, value: u64) { self.completion_handler = value; }
    pub fn completion_handler(&self) -> u64 { self.completion_handler }
    pub fn set_data_ready_completion_handler(&mut self, value: u64) { self.data_ready_completion_handler = value; }
    pub fn data_ready_completion_handler(&self) -> u64 { self.data_ready_completion_handler }
    pub fn set_cancelled(&mut self, value: u64) { self.cancelled = value; }
    pub fn cancelled(&self) -> u64 { self.cancelled }
    pub fn description(&self) -> String {
        format!("<AVSampleBufferGeneratorBatch: completionHandler={} dataReadyCompletionHandler={} cancelled={}>", self.completion_handler, self.data_ready_completion_handler, self.cancelled)
    }
}


/// `AVSampleBufferRenderSynchronizer`: renderers handle, rate handle, timebase handle held real as set. No renderer is synchronized and no rate is applied.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVSampleBufferRenderSynchronizer {
    renderers: u64,
    rate: u64,
    timebase: u64,
}

impl AVSampleBufferRenderSynchronizer {
    pub fn new() -> Self { Self::default() }
    pub fn set_renderers(&mut self, value: u64) { self.renderers = value; }
    pub fn renderers(&self) -> u64 { self.renderers }
    pub fn set_rate(&mut self, value: u64) { self.rate = value; }
    pub fn rate(&self) -> u64 { self.rate }
    pub fn set_timebase(&mut self, value: u64) { self.timebase = value; }
    pub fn timebase(&self) -> u64 { self.timebase }
    pub fn description(&self) -> String {
        format!("<AVSampleBufferRenderSynchronizer: renderers={} rate={} timebase={}>", self.renderers, self.rate, self.timebase)
    }
}


/// `AVSampleBufferRequest`: start cursor handle, limit cursor handle, max sample count handle held real as set. No sample buffer is requested and no cursor is advanced.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVSampleBufferRequest {
    start_cursor: u64,
    limit_cursor: u64,
    max_sample_count: u64,
}

impl AVSampleBufferRequest {
    pub fn new() -> Self { Self::default() }
    pub fn set_start_cursor(&mut self, value: u64) { self.start_cursor = value; }
    pub fn start_cursor(&self) -> u64 { self.start_cursor }
    pub fn set_limit_cursor(&mut self, value: u64) { self.limit_cursor = value; }
    pub fn limit_cursor(&self) -> u64 { self.limit_cursor }
    pub fn set_max_sample_count(&mut self, value: u64) { self.max_sample_count = value; }
    pub fn max_sample_count(&self) -> u64 { self.max_sample_count }
    pub fn description(&self) -> String {
        format!("<AVSampleBufferRequest: startCursor={} limitCursor={} maxSampleCount={}>", self.start_cursor, self.limit_cursor, self.max_sample_count)
    }
}


/// `AVSampleBufferVideoRenderer`: displayed pixel buffer handle, recommended pixel buffer attributes handle, presentation time expectation handle held real as set. No video is rendered and no pixel buffer is displayed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVSampleBufferVideoRenderer {
    displayed_pixel_buffer: u64,
    recommended_pixel_buffer_attributes: u64,
    presentation_time_expectation: u64,
}

impl AVSampleBufferVideoRenderer {
    pub fn new() -> Self { Self::default() }
    pub fn set_displayed_pixel_buffer(&mut self, value: u64) { self.displayed_pixel_buffer = value; }
    pub fn displayed_pixel_buffer(&self) -> u64 { self.displayed_pixel_buffer }
    pub fn set_recommended_pixel_buffer_attributes(&mut self, value: u64) { self.recommended_pixel_buffer_attributes = value; }
    pub fn recommended_pixel_buffer_attributes(&self) -> u64 { self.recommended_pixel_buffer_attributes }
    pub fn set_presentation_time_expectation(&mut self, value: u64) { self.presentation_time_expectation = value; }
    pub fn presentation_time_expectation(&self) -> u64 { self.presentation_time_expectation }
    pub fn description(&self) -> String {
        format!("<AVSampleBufferVideoRenderer: displayedPixelBuffer={} recommendedPixelBufferAttributes={} presentationTimeExpectation={}>", self.displayed_pixel_buffer, self.recommended_pixel_buffer_attributes, self.presentation_time_expectation)
    }
}


/// `AVSampleCursor`: current chunk info handle, current sample index in chunk handle, samples required for decoder refresh handle held real as set. No sample is stepped over and no decoder is refreshed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVSampleCursor {
    current_chunk_info: u64,
    current_sample_index_in_chunk: u64,
    samples_required_for_decoder_refresh: u64,
}

impl AVSampleCursor {
    pub fn new() -> Self { Self::default() }
    pub fn set_current_chunk_info(&mut self, value: u64) { self.current_chunk_info = value; }
    pub fn current_chunk_info(&self) -> u64 { self.current_chunk_info }
    pub fn set_current_sample_index_in_chunk(&mut self, value: u64) { self.current_sample_index_in_chunk = value; }
    pub fn current_sample_index_in_chunk(&self) -> u64 { self.current_sample_index_in_chunk }
    pub fn set_samples_required_for_decoder_refresh(&mut self, value: u64) { self.samples_required_for_decoder_refresh = value; }
    pub fn samples_required_for_decoder_refresh(&self) -> u64 { self.samples_required_for_decoder_refresh }
    pub fn description(&self) -> String {
        format!("<AVSampleCursor: currentChunkInfo={} currentSampleIndexInChunk={} samplesRequiredForDecoderRefresh={}>", self.current_chunk_info, self.current_sample_index_in_chunk, self.samples_required_for_decoder_refresh)
    }
}


/// `AVSemanticSegmentationMatte`: matte type handle, matting image handle, pixel format type handle held real as set. No matte is segmented and no image is matted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVSemanticSegmentationMatte {
    matte_type: u64,
    matting_image: u64,
    pixel_format_type: u64,
}

impl AVSemanticSegmentationMatte {
    pub fn new() -> Self { Self::default() }
    pub fn set_matte_type(&mut self, value: u64) { self.matte_type = value; }
    pub fn matte_type(&self) -> u64 { self.matte_type }
    pub fn set_matting_image(&mut self, value: u64) { self.matting_image = value; }
    pub fn matting_image(&self) -> u64 { self.matting_image }
    pub fn set_pixel_format_type(&mut self, value: u64) { self.pixel_format_type = value; }
    pub fn pixel_format_type(&self) -> u64 { self.pixel_format_type }
    pub fn description(&self) -> String {
        format!("<AVSemanticSegmentationMatte: matteType={} mattingImage={} pixelFormatType={}>", self.matte_type, self.matting_image, self.pixel_format_type)
    }
}


/// `AVSpatialVideoConfiguration`: camera calibration data lens collection handle, camera system baseline handle, disparity adjustment handle held real as set. No spatial video is configured and no disparity is adjusted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVSpatialVideoConfiguration {
    camera_calibration_data_lens_collection: u64,
    camera_system_baseline: u64,
    disparity_adjustment: u64,
}

impl AVSpatialVideoConfiguration {
    pub fn new() -> Self { Self::default() }
    pub fn set_camera_calibration_data_lens_collection(&mut self, value: u64) { self.camera_calibration_data_lens_collection = value; }
    pub fn camera_calibration_data_lens_collection(&self) -> u64 { self.camera_calibration_data_lens_collection }
    pub fn set_camera_system_baseline(&mut self, value: u64) { self.camera_system_baseline = value; }
    pub fn camera_system_baseline(&self) -> u64 { self.camera_system_baseline }
    pub fn set_disparity_adjustment(&mut self, value: u64) { self.disparity_adjustment = value; }
    pub fn disparity_adjustment(&self) -> u64 { self.disparity_adjustment }
    pub fn description(&self) -> String {
        format!("<AVSpatialVideoConfiguration: cameraCalibrationDataLensCollection={} cameraSystemBaseline={} disparityAdjustment={}>", self.camera_calibration_data_lens_collection, self.camera_system_baseline, self.disparity_adjustment)
    }
}


/// `AVTextStyleRule`: text markup attributes handle, text selector handle, property list handle held real as set. No text style is ruled and no markup is applied.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVTextStyleRule {
    text_markup_attributes: u64,
    text_selector: u64,
    property_list: u64,
}

impl AVTextStyleRule {
    pub fn new() -> Self { Self::default() }
    pub fn set_text_markup_attributes(&mut self, value: u64) { self.text_markup_attributes = value; }
    pub fn text_markup_attributes(&self) -> u64 { self.text_markup_attributes }
    pub fn set_text_selector(&mut self, value: u64) { self.text_selector = value; }
    pub fn text_selector(&self) -> u64 { self.text_selector }
    pub fn set_property_list(&mut self, value: u64) { self.property_list = value; }
    pub fn property_list(&self) -> u64 { self.property_list }
    pub fn description(&self) -> String {
        format!("<AVTextStyleRule: textMarkupAttributes={} textSelector={} propertyList={}>", self.text_markup_attributes, self.text_selector, self.property_list)
    }
}


/// `AVVideoComposition`: instructions handle, animation tool handle, color primaries handle held real as set. No video is composed and no frame is rendered.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVVideoComposition {
    instructions: u64,
    animation_tool: u64,
    color_primaries: u64,
}

impl AVVideoComposition {
    pub fn new() -> Self { Self::default() }
    pub fn set_instructions(&mut self, value: u64) { self.instructions = value; }
    pub fn instructions(&self) -> u64 { self.instructions }
    pub fn set_animation_tool(&mut self, value: u64) { self.animation_tool = value; }
    pub fn animation_tool(&self) -> u64 { self.animation_tool }
    pub fn set_color_primaries(&mut self, value: u64) { self.color_primaries = value; }
    pub fn color_primaries(&self) -> u64 { self.color_primaries }
    pub fn description(&self) -> String {
        format!("<AVVideoComposition: instructions={} animationTool={} colorPrimaries={}>", self.instructions, self.animation_tool, self.color_primaries)
    }
}


/// `AVVideoCompositionCoreAnimationTool`: animation layer handle, additional layer handle, video layer handle held real as set. No animation is tooled and no layer is composited.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVVideoCompositionCoreAnimationTool {
    animation_layer: u64,
    additional_layer: u64,
    video_layer: u64,
}

impl AVVideoCompositionCoreAnimationTool {
    pub fn new() -> Self { Self::default() }
    pub fn set_animation_layer(&mut self, value: u64) { self.animation_layer = value; }
    pub fn animation_layer(&self) -> u64 { self.animation_layer }
    pub fn set_additional_layer(&mut self, value: u64) { self.additional_layer = value; }
    pub fn additional_layer(&self) -> u64 { self.additional_layer }
    pub fn set_video_layer(&mut self, value: u64) { self.video_layer = value; }
    pub fn video_layer(&self) -> u64 { self.video_layer }
    pub fn description(&self) -> String {
        format!("<AVVideoCompositionCoreAnimationTool: animationLayer={} additionalLayer={} videoLayer={}>", self.animation_layer, self.additional_layer, self.video_layer)
    }
}


/// `AVVideoCompositionInstruction`: time range handle, layer instructions handle, background color handle held real as set. No instruction is composed and no layer is instructed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVVideoCompositionInstruction {
    time_range: u64,
    layer_instructions: u64,
    background_color: u64,
}

impl AVVideoCompositionInstruction {
    pub fn new() -> Self { Self::default() }
    pub fn set_time_range(&mut self, value: u64) { self.time_range = value; }
    pub fn time_range(&self) -> u64 { self.time_range }
    pub fn set_layer_instructions(&mut self, value: u64) { self.layer_instructions = value; }
    pub fn layer_instructions(&self) -> u64 { self.layer_instructions }
    pub fn set_background_color(&mut self, value: u64) { self.background_color = value; }
    pub fn background_color(&self) -> u64 { self.background_color }
    pub fn description(&self) -> String {
        format!("<AVVideoCompositionInstruction: timeRange={} layerInstructions={} backgroundColor={}>", self.time_range, self.layer_instructions, self.background_color)
    }
}


/// `AVVideoCompositionLayerInstruction`: track ID handle, opacity ramp handle, transform ramp handle held real as set. No layer is instructed and no ramp is applied.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVVideoCompositionLayerInstruction {
    track_id: u64,
    opacity_ramp: u64,
    transform_ramp: u64,
}

impl AVVideoCompositionLayerInstruction {
    pub fn new() -> Self { Self::default() }
    pub fn set_track_id(&mut self, value: u64) { self.track_id = value; }
    pub fn track_id(&self) -> u64 { self.track_id }
    pub fn set_opacity_ramp(&mut self, value: u64) { self.opacity_ramp = value; }
    pub fn opacity_ramp(&self) -> u64 { self.opacity_ramp }
    pub fn set_transform_ramp(&mut self, value: u64) { self.transform_ramp = value; }
    pub fn transform_ramp(&self) -> u64 { self.transform_ramp }
    pub fn description(&self) -> String {
        format!("<AVVideoCompositionLayerInstruction: trackID={} opacityRamp={} transformRamp={}>", self.track_id, self.opacity_ramp, self.transform_ramp)
    }
}


/// `AVVideoCompositionRenderContext`: size handle, render scale handle, video composition handle held real as set. No context is rendered and no pixel buffer is made.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVVideoCompositionRenderContext {
    size: u64,
    render_scale: u64,
    video_composition: u64,
}

impl AVVideoCompositionRenderContext {
    pub fn new() -> Self { Self::default() }
    pub fn set_size(&mut self, value: u64) { self.size = value; }
    pub fn size(&self) -> u64 { self.size }
    pub fn set_render_scale(&mut self, value: u64) { self.render_scale = value; }
    pub fn render_scale(&self) -> u64 { self.render_scale }
    pub fn set_video_composition(&mut self, value: u64) { self.video_composition = value; }
    pub fn video_composition(&self) -> u64 { self.video_composition }
    pub fn description(&self) -> String {
        format!("<AVVideoCompositionRenderContext: size={} renderScale={} videoComposition={}>", self.size, self.render_scale, self.video_composition)
    }
}


/// `AVVideoCompositionRenderHint`: start composition time handle, end composition time handle held real as set. No hint is rendered and no composition is timed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVVideoCompositionRenderHint {
    start_composition_time: u64,
    end_composition_time: u64,
}

impl AVVideoCompositionRenderHint {
    pub fn new() -> Self { Self::default() }
    pub fn set_start_composition_time(&mut self, value: u64) { self.start_composition_time = value; }
    pub fn start_composition_time(&self) -> u64 { self.start_composition_time }
    pub fn set_end_composition_time(&mut self, value: u64) { self.end_composition_time = value; }
    pub fn end_composition_time(&self) -> u64 { self.end_composition_time }
    pub fn description(&self) -> String {
        format!("<AVVideoCompositionRenderHint: startCompositionTime={} endCompositionTime={}>", self.start_composition_time, self.end_composition_time)
    }
}


/// `AVVideoOutputSpecification`: default output settings handle, default pixel buffer attributes handle, preferred tag collections handle held real as set. No output is specified and no settings are applied.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVVideoOutputSpecification {
    default_output_settings: u64,
    default_pixel_buffer_attributes: u64,
    preferred_tag_collections: u64,
}

impl AVVideoOutputSpecification {
    pub fn new() -> Self { Self::default() }
    pub fn set_default_output_settings(&mut self, value: u64) { self.default_output_settings = value; }
    pub fn default_output_settings(&self) -> u64 { self.default_output_settings }
    pub fn set_default_pixel_buffer_attributes(&mut self, value: u64) { self.default_pixel_buffer_attributes = value; }
    pub fn default_pixel_buffer_attributes(&self) -> u64 { self.default_pixel_buffer_attributes }
    pub fn set_preferred_tag_collections(&mut self, value: u64) { self.preferred_tag_collections = value; }
    pub fn preferred_tag_collections(&self) -> u64 { self.preferred_tag_collections }
    pub fn description(&self) -> String {
        format!("<AVVideoOutputSpecification: defaultOutputSettings={} defaultPixelBufferAttributes={} preferredTagCollections={}>", self.default_output_settings, self.default_pixel_buffer_attributes, self.preferred_tag_collections)
    }
}


/// `AVVideoPerformanceMetrics`: total number of frames handle, number of dropped frames handle, total frame delay handle held real as set. No performance is measured and no frame is counted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVVideoPerformanceMetrics {
    total_number_of_frames: u64,
    number_of_dropped_frames: u64,
    total_frame_delay: u64,
}

impl AVVideoPerformanceMetrics {
    pub fn new() -> Self { Self::default() }
    pub fn set_total_number_of_frames(&mut self, value: u64) { self.total_number_of_frames = value; }
    pub fn total_number_of_frames(&self) -> u64 { self.total_number_of_frames }
    pub fn set_number_of_dropped_frames(&mut self, value: u64) { self.number_of_dropped_frames = value; }
    pub fn number_of_dropped_frames(&self) -> u64 { self.number_of_dropped_frames }
    pub fn set_total_frame_delay(&mut self, value: u64) { self.total_frame_delay = value; }
    pub fn total_frame_delay(&self) -> u64 { self.total_frame_delay }
    pub fn description(&self) -> String {
        format!("<AVVideoPerformanceMetrics: totalNumberOfFrames={} numberOfDroppedFrames={} totalFrameDelay={}>", self.total_number_of_frames, self.number_of_dropped_frames, self.total_frame_delay)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerStatus {
    Unknown,
    ReadyToPlay,
    Failed,
}

/// AVPlayerItem: an asset plus playback position and status.
#[derive(Debug, Clone)]
pub struct AVPlayerItem {
    pub asset: AVAsset,
    pub status: PlayerStatus,
    pub current_time: f64,
}

impl AVPlayerItem {
    pub fn new(asset: AVAsset) -> Self {
        let status = if asset.duration > 0.0 {
            PlayerStatus::ReadyToPlay
        } else {
            PlayerStatus::Failed
        };
        Self {
            asset,
            status,
            current_time: 0.0,
        }
    }

    pub fn duration(&self) -> f64 {
        self.asset.duration
    }
}

/// AVPlayer: play/pause/seek over an AVPlayerItem. Position moves
/// through `advance()`, at `rate` times real time. Periodic time
/// observers fire when the position crosses their interval
/// boundaries during `advance()`; their fired times are recorded
/// on the observer for the host to read.
#[derive(Debug, Clone)]
pub struct AVPlayer {
    pub item: AVPlayerItem,
    rate: f32,
    observers: HashMap<u32, TimeObserver>,
    next_observer: u32,
    video_track: Option<AVVideoTrack>,
}

impl AVPlayer {
    pub fn new(item: AVPlayerItem) -> Self {
        Self {
            item,
            rate: 0.0,
            observers: HashMap::new(),
            next_observer: 1,
            video_track: None,
        }
    }

    pub fn rate(&self) -> f32 {
        self.rate
    }

    pub fn is_playing(&self) -> bool {
        self.rate > 0.0
    }

    pub fn current_time(&self) -> f64 {
        self.item.current_time
    }

    pub fn play(&mut self) -> Result<(), AVError> {
        if self.item.status != PlayerStatus::ReadyToPlay {
            return Err(AVError::NotReady);
        }
        if self.item.current_time >= self.item.duration() {
            self.item.current_time = 0.0;
        }
        self.rate = 1.0;
        Ok(())
    }

    pub fn pause(&mut self) {
        self.rate = 0.0;
    }

    pub fn set_rate(&mut self, rate: f32) -> Result<(), AVError> {
        if rate > 0.0 && self.item.status != PlayerStatus::ReadyToPlay {
            return Err(AVError::NotReady);
        }
        self.rate = rate.max(0.0);
        Ok(())
    }

    pub fn seek(&mut self, time: f64) {
        self.item.current_time = time.clamp(0.0, self.item.duration());
    }

    pub fn advance(&mut self, seconds: f64) {
        if self.rate <= 0.0 || seconds <= 0.0 {
            return;
        }
        let from = self.item.current_time;
        let t = from + seconds * self.rate as f64;
        let to = if t >= self.item.duration() {
            self.item.current_time = self.item.duration();
            self.rate = 0.0;
            self.item.duration()
        } else {
            self.item.current_time = t;
            t
        };
        for observer in self.observers.values_mut() {
            observer.tick(from, to);
        }
    }

    /// Add a periodic time observer. Returns its id. Fires are
    /// recorded on the observer and read with `observer_events`.
    pub fn add_periodic_time_observer(&mut self, interval: f64) -> Result<u32, AVError> {
        if !(interval > 0.0) {
            return Err(AVError::InvalidInterval(interval));
        }
        let id = self.next_observer;
        self.next_observer += 1;
        self.observers
            .insert(id, TimeObserver::new(id, interval));
        Ok(id)
    }

    pub fn observer_events(&self, id: u32) -> Result<&[f64], AVError> {
        self.observers
            .get(&id)
            .map(|o| o.fired.as_slice())
            .ok_or(AVError::UnknownObserver(id))
    }

    pub fn remove_time_observer(&mut self, id: u32) -> bool {
        self.observers.remove(&id).is_some()
    }

    /// Attach a video track; `current_video_frame` then returns
    /// the synthetic frame covering the playback position.
    pub fn set_video_track(&mut self, track: AVVideoTrack) {
        self.video_track = Some(track);
    }

    pub fn current_video_frame(&self) -> Option<VideoFrame> {
        let track = self.video_track.as_ref()?;
        track.frame_at_time(self.item.current_time).ok()
    }
}

/// AVCaptureSession presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapturePreset {
    Photo,
    High,
    Medium,
    Low,
    InputPriority,
    Hd1280x720,
    Hd1920x1080,
    Hd4k3840x2160,
    Cif352x288,
    Vga640x480,
}

/// AVCaptureSession: inputs, outputs, running state. No frames are
/// captured on this VM; there is no camera here.
#[derive(Debug, Clone)]
pub struct AVCaptureSession {
    pub preset: CapturePreset,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    pub running: bool,
    frame_index: u32,
    automatically_configures_application_audio_session: bool,
    session_preset_handle: u64,
    connections_handle: u64,
}

impl AVCaptureSession {
    pub fn new() -> Self {
        Self {
            preset: CapturePreset::High,
            inputs: Vec::new(),
            outputs: Vec::new(),
            running: false,
            frame_index: 0,
            automatically_configures_application_audio_session: false,
            session_preset_handle: 0,
            connections_handle: 0,
        }
    }

    pub fn set_preset(&mut self, preset: CapturePreset) {
        self.preset = preset;
    }

    pub fn can_add_input(&self, name: &str) -> bool {
        !name.is_empty() && !self.inputs.iter().any(|i| i == name)
    }

    pub fn add_input(&mut self, name: &str) -> Result<(), AVError> {
        if name.is_empty() {
            return Err(AVError::EmptyName);
        }
        if self.inputs.iter().any(|i| i == name) {
            return Err(AVError::DuplicateInput(name.to_string()));
        }
        self.inputs.push(name.to_string());
        Ok(())
    }

    pub fn remove_input(&mut self, name: &str) -> bool {
        let before = self.inputs.len();
        self.inputs.retain(|i| i != name);
        self.inputs.len() != before
    }

    pub fn add_output(&mut self, name: &str) -> Result<(), AVError> {
        if name.is_empty() {
            return Err(AVError::EmptyName);
        }
        if self.outputs.iter().any(|o| o == name) {
            return Err(AVError::DuplicateOutput(name.to_string()));
        }
        self.outputs.push(name.to_string());
        Ok(())
    }

    pub fn start_running(&mut self) {
        self.running = true;
    }

    pub fn stop_running(&mut self) {
        self.running = false;
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn set_automatically_configures_application_audio_session(&mut self, value: bool) { self.automatically_configures_application_audio_session = value; }
    pub fn automatically_configures_application_audio_session(&self) -> bool { self.automatically_configures_application_audio_session }
    pub fn set_session_preset_handle(&mut self, value: u64) { self.session_preset_handle = value; }
    pub fn session_preset_handle(&self) -> u64 { self.session_preset_handle }
    pub fn set_connections_handle(&mut self, value: u64) { self.connections_handle = value; }
    pub fn connections_handle(&self) -> u64 { self.connections_handle }
    pub fn description(&self) -> String {
        format!("<AVCaptureSession: automaticallyConfiguresApplicationAudioSession={} sessionPreset={} connections={}>", self.automatically_configures_application_audio_session, self.session_preset_handle, self.connections_handle)
    }
    /// The still-image size for the current preset.
    pub fn photo_dimensions(&self) -> (u32, u32) {
        match self.preset {
            CapturePreset::Photo => (4032, 3024),
            CapturePreset::Hd4k3840x2160 => (3840, 2160),
            CapturePreset::Hd1920x1080 => (1920, 1080),
            CapturePreset::Hd1280x720 => (1280, 720),
            CapturePreset::Vga640x480 => (640, 480),
            CapturePreset::Cif352x288 => (352, 288),
            _ => (1920, 1080),
        }
    }

    /// Capture a photo: a synthetic frame at the preset size.
    /// Requires the session to be running and a photo output.
    pub fn capture_photo(&self) -> Result<CapturedPhoto, AVError> {
        if !self.running {
            return Err(AVError::NotRunning);
        }
        if !self.outputs.iter().any(|o| o == "photo") {
            return Err(AVError::MissingOutput("photo".to_string()));
        }
        let (width, height) = self.photo_dimensions();
        Ok(CapturedPhoto {
            width,
            height,
            pixels: video::synthetic_rgb(0, width, height),
            preset: format!("{:?}", self.preset),
        })
    }

    /// Capture one video frame from the running session. The
    /// frame index advances with every capture; the pixels are
    /// synthetic, computed from the index.
    pub fn capture_frame(&mut self) -> Result<VideoFrame, AVError> {
        if !self.running {
            return Err(AVError::NotRunning);
        }
        if !self.outputs.iter().any(|o| o == "video") {
            return Err(AVError::MissingOutput("video".to_string()));
        }
        let (width, height) = self.photo_dimensions();
        let index = self.frame_index;
        self.frame_index += 1;
        Ok(VideoFrame {
            index,
            time: index as f64 / 30.0,
            width,
            height,
            pixels: video::synthetic_rgb(index, width, height),
        })
    }
}

impl Default for AVCaptureSession {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one_second_mono() -> AVAudioPlayer {
        AVAudioPlayer::new_pcm(vec![0i16; 44100], 44100, 1).unwrap()
    }

    #[test]
    fn audio_session_defaults_and_activation() {
        let mut session = AVAudioSession::new();
        assert_eq!(session.category, AudioSessionCategory::SoloAmbient);
        assert_eq!(session.mode, "default");
        assert!(!session.is_active());
        session.set_category(AudioSessionCategory::Playback);
        session.set_mode("moviePlayback");
        session.set_active(true);
        assert!(session.is_active());
        assert_eq!(session.category, AudioSessionCategory::Playback);
        assert_eq!(session.mode, "moviePlayback");
        session.set_active(false);
        assert!(!session.is_active());
    }

    #[test]
    fn player_duration_comes_from_sample_count() {
        assert_eq!(one_second_mono().duration(), 1.0);
        let stereo = AVAudioPlayer::new_pcm(vec![0i16; 88200], 44100, 2).unwrap();
        assert_eq!(stereo.duration(), 1.0);
        assert_eq!(stereo.channels(), 2);
        let half = AVAudioPlayer::new_pcm(vec![0i16; 22050], 44100, 1).unwrap();
        assert_eq!(half.duration(), 0.5);
    }

    #[test]
    fn player_rejects_bad_buffers() {
        assert!(matches!(
            AVAudioPlayer::new_pcm(vec![0i16; 100], 0, 1),
            Err(AVError::InvalidSampleRate(0))
        ));
        assert!(matches!(
            AVAudioPlayer::new_pcm(vec![0i16; 100], 44100, 0),
            Err(AVError::InvalidChannels(0))
        ));
        assert!(matches!(
            AVAudioPlayer::new_pcm(vec![], 44100, 1),
            Err(AVError::EmptyBuffer)
        ));
    }

    #[test]
    fn player_play_pause_stop_positions() {
        let mut player = one_second_mono();
        assert!(player.prepare_to_play());
        assert!(player.play());
        assert!(player.is_playing());
        player.advance(0.5);
        assert!((player.current_time() - 0.5).abs() < 1e-9);
        player.pause();
        assert!(!player.is_playing());
        player.advance(0.5);
        assert!((player.current_time() - 0.5).abs() < 1e-9);
        player.play();
        player.advance(0.6);
        assert_eq!(player.current_time(), 1.0);
        assert!(!player.is_playing());
        player.stop();
        assert_eq!(player.current_time(), 0.0);
        assert!(!player.is_playing());
    }

    #[test]
    fn player_loops_wrap_and_stop() {
        let mut player = one_second_mono();
        player.set_number_of_loops(1);
        player.play();
        player.advance(1.5);
        assert!(player.is_playing());
        assert_eq!(player.loops_played(), 1);
        assert!((player.current_time() - 0.5).abs() < 1e-9);
        player.advance(0.6);
        assert_eq!(player.current_time(), 1.0);
        assert!(!player.is_playing());
    }

    #[test]
    fn player_infinite_loops_keep_playing() {
        let mut player = one_second_mono();
        player.set_number_of_loops(-1);
        player.play();
        player.advance(5.0);
        assert!(player.is_playing());
        assert!((player.current_time() - 0.0).abs() < 1e-9);
        assert_eq!(player.loops_played(), 5);
    }

    #[test]
    fn finished_event_survives_release_before_delivery() {
        // The PortQuarry race: finish is enqueued for the main
        // thread, the app releases the player, then delivery runs.
        // Enqueue captured identity+generation, so it delivers once.
        let mut player = one_second_mono();
        let queue = player.finished_queue();
        let (id, generation) = (player.player_id(), {
            player.play();
            player.generation()
        });
        player.advance(1.0);
        assert_eq!(queue.pending(), 1);
        drop(player);
        let delivered = queue.drain();
        assert_eq!(
            delivered,
            vec![AudioPlayerFinishedEvent {
                player_id: id,
                generation,
                successfully: true,
            }]
        );
        assert!(queue.drain().is_empty(), "delivered exactly once");
    }

    #[test]
    fn finished_event_dropped_when_dealloc_began_before_enqueue() {
        let mut player = one_second_mono();
        let queue = player.finished_queue();
        player.play();
        player.begin_dealloc();
        assert!(!player.finish_playback(), "enqueue after dealloc drops");
        player.advance(2.0);
        assert_eq!(queue.pending(), 0);
        assert!(queue.drain().is_empty());
    }

    #[test]
    fn finished_event_enqueued_before_dealloc_still_delivers() {
        let mut player = one_second_mono();
        let queue = player.finished_queue();
        player.play();
        player.advance(1.0);
        player.begin_dealloc();
        drop(player);
        assert_eq!(queue.drain().len(), 1);
        assert!(queue.drain().is_empty());
    }

    #[test]
    fn stop_and_pause_enqueue_no_finished_event() {
        let mut player = one_second_mono();
        let queue = player.finished_queue();
        player.play();
        player.advance(0.5);
        player.pause();
        player.advance(1.0);
        assert_eq!(queue.pending(), 0);
        player.play();
        player.stop();
        player.advance(1.0);
        assert_eq!(queue.pending(), 0);
        assert!(queue.drain().is_empty());
    }

    #[test]
    fn loops_enqueue_nothing_until_final_pass_ends() {
        let mut player = one_second_mono();
        let queue = player.finished_queue();
        player.set_number_of_loops(2);
        player.play();
        player.advance(2.5);
        assert!(player.is_playing());
        assert_eq!(queue.pending(), 0, "loop wraps are not finishes");
        player.advance(0.5);
        assert!(!player.is_playing());
        let delivered = queue.drain();
        assert_eq!(delivered.len(), 1, "one event for the whole pass");
        assert_eq!(delivered[0].player_id, player.player_id());
        player.advance(1.0);
        assert_eq!(queue.pending(), 0, "no second event after the end");
    }

    #[test]
    fn replay_enqueues_a_new_event_with_a_new_generation() {
        let mut player = one_second_mono();
        let queue = player.finished_queue();
        player.play();
        player.advance(1.0);
        let first = queue.drain();
        assert_eq!(first.len(), 1);
        player.play();
        player.advance(1.0);
        let second = queue.drain();
        assert_eq!(second.len(), 1);
        assert_eq!(second[0].player_id, first[0].player_id);
        assert!(second[0].generation > first[0].generation);
    }

    #[test]
    fn player_volume_and_pan_clamp() {
        let mut player = one_second_mono();
        player.set_volume(2.0);
        assert_eq!(player.volume(), 1.0);
        player.set_volume(-1.0);
        assert_eq!(player.volume(), 0.0);
        player.set_pan(2.0);
        assert_eq!(player.pan(), 1.0);
        player.set_current_time(5.0);
        assert_eq!(player.current_time(), 1.0);
    }

    #[test]
    fn player_item_status_and_player_seek() {
        let asset = AVAsset::new(
            10.0,
            vec![
                AVAssetTrack { id: 1, kind: TrackKind::Video, duration: 10.0 },
                AVAssetTrack { id: 2, kind: TrackKind::Audio, duration: 10.0 },
            ],
        );
        assert_eq!(asset.track_with_id(1).unwrap().kind, TrackKind::Video);
        assert_eq!(asset.tracks_of_kind(TrackKind::Audio).len(), 1);
        assert!(asset.track_with_id(99).is_err());
        let item = AVPlayerItem::new(asset);
        assert_eq!(item.status, PlayerStatus::ReadyToPlay);
        let mut player = AVPlayer::new(item);
        player.play().unwrap();
        assert!(player.is_playing());
        player.advance(3.0);
        assert!((player.current_time() - 3.0).abs() < 1e-9);
        player.seek(12.0);
        assert_eq!(player.current_time(), 10.0);
        player.seek(-1.0);
        assert_eq!(player.current_time(), 0.0);
        player.seek(9.0);
        player.advance(2.0);
        assert_eq!(player.current_time(), 10.0);
        assert!(!player.is_playing());
        assert_eq!(player.rate(), 0.0);
    }

    #[test]
    fn player_with_empty_asset_is_not_ready() {
        let item = AVPlayerItem::new(AVAsset::new(0.0, vec![]));
        assert_eq!(item.status, PlayerStatus::Failed);
        let mut player = AVPlayer::new(item);
        assert!(player.play().is_err());
    }

    #[test]
    fn capture_session_inputs_outputs_and_running() {
        let mut session = AVCaptureSession::new();
        assert_eq!(session.preset, CapturePreset::High);
        assert!(!session.is_running());
        assert!(session.can_add_input("back-camera"));
        session.add_input("back-camera").unwrap();
        assert!(!session.can_add_input("back-camera"));
        assert!(matches!(
            session.add_input("back-camera"),
            Err(AVError::DuplicateInput(_))
        ));
        assert!(matches!(session.add_input(""), Err(AVError::EmptyName)));
        session.add_output("video-out").unwrap();
        assert!(matches!(
            session.add_output("video-out"),
            Err(AVError::DuplicateOutput(_))
        ));
        session.set_preset(CapturePreset::Hd1920x1080);
        session.start_running();
        assert!(session.is_running());
        session.start_running();
        assert!(session.is_running());
        session.stop_running();
        assert!(!session.is_running());
        assert!(session.remove_input("back-camera"));
        assert!(!session.remove_input("back-camera"));
    }

    #[test]
    fn audio_session_routes_are_selectable() {
        let mut session = AVAudioSession::new();
        assert_eq!(
            *session.current_route(),
            AudioSessionRoute::BuiltInSpeaker
        );
        let routes = AVAudioSession::available_routes();
        assert_eq!(routes.len(), 3);
        session
            .set_route(AudioSessionRoute::AirPlay("Living Room TV".to_string()))
            .unwrap();
        assert_eq!(
            *session.current_route(),
            AudioSessionRoute::AirPlay("Living Room TV".to_string())
        );
        assert!(matches!(
            session.set_route(AudioSessionRoute::AirPlay("No Such TV".to_string())),
            Err(AVError::UnknownRoute(_))
        ));
    }

    #[test]
    fn player_observers_fire_and_video_frame_tracks_position() {
        let asset = AVAsset::new(
            42.0,
            vec![AVAssetTrack {
                id: 1,
                kind: TrackKind::Video,
                duration: 42.0,
            }],
        );
        let mut player = AVPlayer::new(AVPlayerItem::new(asset));
        player.set_video_track(AVVideoTrack::new(1, 1.0, 4, 3, 42));
        let obs = player.add_periodic_time_observer(5.0).unwrap();
        assert!(matches!(
            player.add_periodic_time_observer(0.0),
            Err(AVError::InvalidInterval(_))
        ));
        player.play().unwrap();
        player.advance(12.0);
        assert_eq!(player.observer_events(obs).unwrap(), &[5.0, 10.0]);
        assert_eq!(player.current_video_frame().unwrap().index, 12);
        player.seek(21.0);
        assert_eq!(player.current_video_frame().unwrap().index, 21);
        assert!(player.remove_time_observer(obs));
        assert!(player.observer_events(obs).is_err());
    }

    #[test]
    fn capture_photo_and_frames_need_a_running_session_with_outputs() {
        let mut session = AVCaptureSession::new();
        assert!(matches!(
            session.capture_photo(),
            Err(AVError::NotRunning)
        ));
        session.add_output("photo").unwrap();
        session.add_output("video").unwrap();
        session.set_preset(CapturePreset::Vga640x480);
        session.start_running();
        let photo = session.capture_photo().unwrap();
        assert_eq!((photo.width, photo.height), (640, 480));
        assert_eq!(photo.pixel(0, 0), Some([0, 0, 0]));
        assert_eq!(photo.pixel(1, 2), Some([1, 2, 3]));
        let first = session.capture_frame().unwrap();
        let second = session.capture_frame().unwrap();
        assert_eq!(first.index, 0);
        assert_eq!(second.index, 1);
        assert_ne!(first.pixels, second.pixels);
        assert_eq!(first.pixel(0, 0), Some([0, 0, 0]));
        assert_eq!(second.pixel(0, 0), Some([7, 13, 29]));
        session.stop_running();
        assert!(matches!(
            session.capture_frame(),
            Err(AVError::NotRunning)
        ));
    }

    #[test]
    fn capture_without_the_right_output_is_an_error() {
        let mut session = AVCaptureSession::new();
        session.add_output("photo").unwrap();
        session.start_running();
        assert!(matches!(
            session.capture_frame(),
            Err(AVError::MissingOutput(_))
        ));
    }
}

#[cfg(test)]
mod integration {
    use super::*;
    use foundation::{NSUndoManager, UIPasteboard};
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn video_player_pasteboard_undo_returns_42() {
        // 1. A video player seeks to 21 seconds; the frame at
        // that position is frame 21.
        let asset = AVAsset::new(
            42.0,
            vec![AVAssetTrack {
                id: 1,
                kind: TrackKind::Video,
                duration: 42.0,
            }],
        );
        let mut player = AVPlayer::new(AVPlayerItem::new(asset));
        player.set_video_track(AVVideoTrack::new(1, 1.0, 4, 3, 42));
        player.seek(21.0);
        let frame = player.current_video_frame().unwrap();
        assert_eq!(frame.index, 21);

        // 2. A pasteboard round-trips "21".
        let mut board = UIPasteboard::general();
        board.set_string("21");
        let pasted: i64 = board.string().unwrap().unwrap().parse().unwrap();
        assert_eq!(pasted, 21);

        // 3. An undo manager undoes an addition back to 21.
        let value = Rc::new(RefCell::new(21i64));
        let undo_value = Rc::clone(&value);
        let redo_value = Rc::clone(&value);
        let mut manager = NSUndoManager::new();
        *value.borrow_mut() += 21;
        manager.register_undo(
            "add 21",
            Box::new(move || *undo_value.borrow_mut() -= 21),
            Box::new(move || *redo_value.borrow_mut() += 21),
        );
        assert_eq!(*value.borrow(), 42);
        manager.undo().unwrap();
        assert_eq!(*value.borrow(), 21);

        // The flow returns 42: the frame index plus the
        // pasteboard number, gated on the undo landing on 21.
        assert_eq!(frame.index as i64 + pasted, 42);
    }

    #[test]
    fn asset_cache_holds_real_values() {
        let mut subject = AVAssetCache::new();
        assert!(!subject.is_playable_offline());
        assert!(!subject.playable_offline());
        assert_eq!(subject.last_query(), 0);
        assert_eq!(subject.media_presentation_languages_for(11), 0);
        assert_eq!(subject.last_query(), 11);
        subject.set_playable_offline(true);
        assert!(subject.is_playable_offline());
        assert!(subject.playable_offline());
        subject.set_presentation_languages(21);
        assert_eq!(subject.media_presentation_languages_for(31), 21);
        assert_eq!(subject.last_query(), 31);
        subject.set_presentation_settings(41);
        assert_eq!(subject.media_presentation_settings_for(51), 41);
        subject.set_selection_options(61);
        assert_eq!(subject.media_selection_options_in(71), 61);
        assert_eq!(subject.media_selection_options_in_media_selection_group(81), 61);
        assert_eq!(subject.last_query(), 81);
        subject.set_playable_offline(false);
        assert!(!subject.is_playable_offline());
        subject.set_presentation_languages(0);
        assert_eq!(subject.media_presentation_languages_for(0), 0);
        assert!(subject.description().contains("AVAssetCache"));
    }

    #[test]
    fn asset_download_configuration_and_asset_download_content_configuration_hold_real_values() {
        let mut subject = AVAssetDownloadConfiguration::new();
        assert_eq!(subject.asset(), 0);
        assert_eq!(subject.title(), 0);
        assert_eq!(subject.artwork_data(), 0);
        assert_eq!(subject.auxiliary_content_configurations(), 0);
        assert_eq!(subject.primary_content_configuration(), 0);
        assert!(!subject.optimizes_auxiliary_content_configurations());
        assert!(!subject.downloads_interstitial_assets());
        assert_eq!(subject.interstitial_criteria(), 0);
        assert_eq!(subject.interstitial_characteristic(), 0);
        subject.set_asset(11);
        assert_eq!(subject.asset(), 11);
        subject.set_title(21);
        assert_eq!(subject.title(), 21);
        subject.set_artwork_data(31);
        assert_eq!(subject.artwork_data(), 31);
        subject.set_auxiliary_content_configurations(41);
        assert_eq!(subject.auxiliary_content_configurations(), 41);
        subject.set_primary_content_configuration(51);
        assert_eq!(subject.primary_content_configuration(), 51);
        subject.set_optimizes_auxiliary_content_configurations(true);
        assert!(subject.optimizes_auxiliary_content_configurations());
        subject.set_downloads_interstitial_assets(true);
        assert!(subject.downloads_interstitial_assets());
        subject.set_interstitial_media_selection_criteria(61, 71);
        assert_eq!(subject.interstitial_criteria(), 61);
        assert_eq!(subject.interstitial_characteristic(), 71);
        let made = AVAssetDownloadConfiguration::new_with_asset(81, 91);
        assert_eq!(made.asset(), 81);
        assert_eq!(made.title(), 91);
        let factory = AVAssetDownloadConfiguration::download_configuration_with_asset(101, 111);
        assert_eq!(factory.asset(), 101);
        assert_eq!(factory.title(), 111);
        subject.set_asset(0);
        assert_eq!(subject.asset(), 0);
        subject.set_optimizes_auxiliary_content_configurations(false);
        assert!(!subject.optimizes_auxiliary_content_configurations());
        assert!(subject.description().contains("AVAssetDownloadConfiguration"));
        let mut other = AVAssetDownloadContentConfiguration::new();
        assert_eq!(other.media_selections(), 0);
        assert_eq!(other.variant_qualifiers(), 0);
        other.set_media_selections(121);
        assert_eq!(other.media_selections(), 121);
        other.set_variant_qualifiers(131);
        assert_eq!(other.variant_qualifiers(), 131);
        other.set_media_selections(0);
        assert_eq!(other.media_selections(), 0);
        other.set_variant_qualifiers(0);
        assert_eq!(other.variant_qualifiers(), 0);
        assert!(other.description().contains("AVAssetDownloadContentConfiguration"));
    }

    #[test]
    fn asset_download_storage_management_policy_and_asset_download_storage_manager_hold_real_values() {
        let mut subject = AVAssetDownloadStorageManagementPolicy::new();
        assert_eq!(subject.expiration_date(), 0);
        assert_eq!(subject.priority(), 0);
        subject.set_expiration_date(11);
        assert_eq!(subject.expiration_date(), 11);
        subject.set_priority(2);
        assert_eq!(subject.priority(), 2);
        let made = AVAssetDownloadStorageManagementPolicy::new_with_expiration_date(21, 1);
        assert_eq!(made.expiration_date(), 21);
        assert_eq!(made.priority(), 1);
        subject.set_expiration_date(0);
        assert_eq!(subject.expiration_date(), 0);
        subject.set_priority(0);
        assert_eq!(subject.priority(), 0);
        assert!(subject.description().contains("AVAssetDownloadStorageManagementPolicy"));
        let mut manager = AVAssetDownloadStorageManager::new();
        assert_eq!(manager.storage_management_policy_for_url(31), 0);
        assert_eq!(manager.storage_management_policy_for(41), 0);
        assert_eq!(manager.url_policy_count(), 0);
        assert_eq!(manager.asset_policy_count(), 0);
        manager.set_storage_management_policy_for_url(51, 31);
        assert_eq!(manager.storage_management_policy_for_url(31), 51);
        manager.set_storage_management_policy_for_url(61, 31);
        assert_eq!(manager.storage_management_policy_for_url(31), 61);
        assert_eq!(manager.url_policy_count(), 1);
        manager.set_storage_management_policy_for(71, 41);
        assert_eq!(manager.storage_management_policy_for(41), 71);
        assert_eq!(manager.asset_policy_count(), 1);
        assert_eq!(manager.storage_management_policy_for_url(999), 0);
        manager.set_storage_management_policy_for_url(0, 31);
        assert_eq!(manager.storage_management_policy_for_url(31), 0);
        assert_eq!(manager.url_policy_count(), 0);
        manager.set_storage_management_policy_for(0, 41);
        assert_eq!(manager.storage_management_policy_for(41), 0);
        assert_eq!(manager.asset_policy_count(), 0);
        let shared = AVAssetDownloadStorageManager::shared_download_storage_manager();
        assert_eq!(shared.url_policy_count(), 0);
        assert!(manager.description().contains("AVAssetDownloadStorageManager"));
    }


    #[test]
    fn asset_export_session_resumption_state_and_asset_image_generator_hold_real_values() {
        let mut subject = AVAssetExportSessionResumptionState::new();
        assert_eq!(subject.configuration_failure_reason(), 0);
        assert!(!subject.resuming_from_previous_state());
        assert!(!subject.resumption_configured());
        subject.set_configuration_failure_reason(11);
        assert_eq!(subject.configuration_failure_reason(), 11);
        subject.set_resuming_from_previous_state(true);
        assert!(subject.resuming_from_previous_state());
        subject.set_resumption_configured(true);
        assert!(subject.resumption_configured());
        subject.set_configuration_failure_reason(0);
        subject.set_resuming_from_previous_state(false);
        subject.set_resumption_configured(false);
        assert_eq!(subject.configuration_failure_reason(), 0);
        assert!(!subject.resuming_from_previous_state());
        assert!(!subject.resumption_configured());
        assert!(subject.description().contains("AVAssetExportSessionResumptionState"));
        let mut generator = AVAssetImageGenerator::new_with_asset(21);
        assert_eq!(generator.asset(), 21);
        assert_eq!(generator.aperture_mode(), 0);
        assert!(!generator.applies_preferred_track_transform());
        assert_eq!(generator.maximum_size(), (0.0, 0.0));
        generator.set_aperture_mode(31);
        assert_eq!(generator.aperture_mode(), 31);
        generator.set_applies_preferred_track_transform(true);
        assert!(generator.applies_preferred_track_transform());
        generator.set_maximum_size(320.0, 180.0);
        assert_eq!(generator.maximum_size(), (320.0, 180.0));
        generator.set_requested_time_tolerance_before(1);
        generator.set_requested_time_tolerance_after(2);
        assert_eq!(generator.requested_time_tolerance_before(), 1);
        assert_eq!(generator.requested_time_tolerance_after(), 2);
        generator.set_video_composition(41);
        generator.set_custom_video_compositor(51);
        generator.set_dynamic_range_policy(3);
        assert_eq!(generator.video_composition(), 41);
        assert_eq!(generator.custom_video_compositor(), 51);
        assert_eq!(generator.dynamic_range_policy(), 3);
        assert_eq!(generator.copy_cg_image_at_time(0), 0);
        generator.generate_cg_images(2);
        assert_eq!(generator.generation_requests(), 3);
        generator.cancel_all_cg_image_generation();
        assert_eq!(generator.cancel_count(), 1);
        let made = AVAssetImageGenerator::asset_image_generator_with_asset(61);
        assert_eq!(made.asset(), 61);
        generator.set_aperture_mode(0);
        generator.set_maximum_size(0.0, 0.0);
        assert_eq!(generator.aperture_mode(), 0);
        assert_eq!(generator.maximum_size(), (0.0, 0.0));
        assert!(generator.description().contains("AVAssetImageGenerator"));
    }

    #[test]
    fn asset_playback_assistant_and_asset_reader_output_hold_real_values() {
        let mut subject = AVAssetPlaybackAssistant::new_with_asset(11);
        assert_eq!(subject.asset(), 11);
        assert_eq!(subject.configuration_options(), 0);
        assert_eq!(subject.load_request_count(), 0);
        subject.set_configuration_options(21);
        assert_eq!(subject.configuration_options(), 21);
        subject.set_load_request_count(4);
        assert_eq!(subject.load_request_count(), 4);
        let made0 = AVAssetPlaybackAssistant::asset_playback_assistant_with_asset(61);
        assert_eq!(made0.asset(), 61);
        subject.set_configuration_options(0);
        assert_eq!(subject.configuration_options(), 0);
        subject.set_load_request_count(0);
        assert_eq!(subject.load_request_count(), 0);
        assert!(subject.description().contains("AVAssetPlaybackAssistant"));
        let mut other = AVAssetReaderOutput::new();
        assert_eq!(other.media_type(), 0);
        assert!(!other.always_copies_sample_data());
        assert!(!other.supports_random_access());
        assert!(!other.configuration_final());
        assert_eq!(other.sample_buffer_count(), 0);
        other.set_media_type(11);
        assert_eq!(other.media_type(), 11);
        other.set_always_copies_sample_data(true);
        assert!(other.always_copies_sample_data());
        other.set_supports_random_access(true);
        assert!(other.supports_random_access());
        other.set_configuration_final(true);
        assert!(other.configuration_final());
        other.set_sample_buffer_count(6);
        assert_eq!(other.sample_buffer_count(), 6);
        other.set_media_type(0);
        assert_eq!(other.media_type(), 0);
        other.set_always_copies_sample_data(false);
        assert!(!other.always_copies_sample_data());
        other.set_supports_random_access(false);
        assert!(!other.supports_random_access());
        other.set_configuration_final(false);
        assert!(!other.configuration_final());
        other.set_sample_buffer_count(0);
        assert_eq!(other.sample_buffer_count(), 0);
        assert!(other.description().contains("AVAssetReaderOutput"));
    }

    #[test]
    fn asset_reader_output_caption_adaptor_and_asset_reader_output_metadata_adaptor_hold_real_values() {
        let mut subject = AVAssetReaderOutputCaptionAdaptor::new_with_asset_reader_track_output(11);
        assert_eq!(subject.asset_reader_track_output(), 11);
        assert_eq!(subject.validation_delegate(), 0);
        assert_eq!(subject.caption_group_count(), 0);
        subject.set_validation_delegate(21);
        assert_eq!(subject.validation_delegate(), 21);
        subject.set_caption_group_count(4);
        assert_eq!(subject.caption_group_count(), 4);
        let made0 = AVAssetReaderOutputCaptionAdaptor::asset_reader_output_caption_adaptor_with_asset_reader_track_output(61);
        assert_eq!(made0.asset_reader_track_output(), 61);
        subject.set_validation_delegate(0);
        assert_eq!(subject.validation_delegate(), 0);
        subject.set_caption_group_count(0);
        assert_eq!(subject.caption_group_count(), 0);
        assert!(subject.description().contains("AVAssetReaderOutputCaptionAdaptor"));
        let mut other = AVAssetReaderOutputMetadataAdaptor::new_with_asset_reader_track_output(11);
        assert_eq!(other.asset_reader_track_output(), 11);
        assert_eq!(other.timed_metadata_group_count(), 0);
        other.set_timed_metadata_group_count(3);
        assert_eq!(other.timed_metadata_group_count(), 3);
        let made1 = AVAssetReaderOutputMetadataAdaptor::asset_reader_output_metadata_adaptor_with_asset_reader_track_output(61);
        assert_eq!(made1.asset_reader_track_output(), 61);
        other.set_timed_metadata_group_count(0);
        assert_eq!(other.timed_metadata_group_count(), 0);
        assert!(other.description().contains("AVAssetReaderOutputMetadataAdaptor"));
    }

    #[test]
    fn asset_resource_loader_and_asset_resource_loading_content_information_request_hold_real_values() {
        let mut subject = AVAssetResourceLoader::new();
        assert_eq!(subject.delegate(), 0);
        assert_eq!(subject.delegate_queue(), 0);
        assert!(!subject.preloads_eligible_content_keys());
        assert!(!subject.sends_common_media_client_data_as_http_headers());
        subject.set_delegate(11);
        assert_eq!(subject.delegate(), 11);
        subject.set_delegate_queue(21);
        assert_eq!(subject.delegate_queue(), 21);
        subject.set_preloads_eligible_content_keys(true);
        assert!(subject.preloads_eligible_content_keys());
        subject.set_sends_common_media_client_data_as_http_headers(true);
        assert!(subject.sends_common_media_client_data_as_http_headers());
        subject.set_delegate(0);
        assert_eq!(subject.delegate(), 0);
        subject.set_delegate_queue(0);
        assert_eq!(subject.delegate_queue(), 0);
        subject.set_preloads_eligible_content_keys(false);
        assert!(!subject.preloads_eligible_content_keys());
        subject.set_sends_common_media_client_data_as_http_headers(false);
        assert!(!subject.sends_common_media_client_data_as_http_headers());
        assert!(subject.description().contains("AVAssetResourceLoader"));
        let mut other = AVAssetResourceLoadingContentInformationRequest::new();
        assert_eq!(other.content_type(), 0);
        assert_eq!(other.allowed_content_types(), 0);
        assert_eq!(other.renewal_date(), 0);
        assert_eq!(other.content_length(), 0);
        assert!(!other.byte_range_access_supported());
        assert!(!other.entire_length_available_on_demand());
        other.set_content_type(11);
        assert_eq!(other.content_type(), 11);
        other.set_allowed_content_types(21);
        assert_eq!(other.allowed_content_types(), 21);
        other.set_renewal_date(31);
        assert_eq!(other.renewal_date(), 31);
        other.set_content_length(5);
        assert_eq!(other.content_length(), 5);
        other.set_byte_range_access_supported(true);
        assert!(other.byte_range_access_supported());
        other.set_entire_length_available_on_demand(true);
        assert!(other.entire_length_available_on_demand());
        other.set_content_type(0);
        assert_eq!(other.content_type(), 0);
        other.set_allowed_content_types(0);
        assert_eq!(other.allowed_content_types(), 0);
        other.set_renewal_date(0);
        assert_eq!(other.renewal_date(), 0);
        other.set_content_length(0);
        assert_eq!(other.content_length(), 0);
        other.set_byte_range_access_supported(false);
        assert!(!other.byte_range_access_supported());
        other.set_entire_length_available_on_demand(false);
        assert!(!other.entire_length_available_on_demand());
        assert!(other.description().contains("AVAssetResourceLoadingContentInformationRequest"));
    }

    #[test]
    fn asset_resource_loading_data_request_and_asset_resource_loading_request_hold_real_values() {
        let mut subject = AVAssetResourceLoadingDataRequest::new();
        assert_eq!(subject.requested_offset(), 0);
        assert_eq!(subject.requested_length(), 0);
        assert_eq!(subject.current_offset(), 0);
        assert!(!subject.requests_all_data_to_end_of_resource());
        assert_eq!(subject.responded_data(), 0);
        subject.set_requested_offset(2);
        assert_eq!(subject.requested_offset(), 2);
        subject.set_requested_length(3);
        assert_eq!(subject.requested_length(), 3);
        subject.set_current_offset(4);
        assert_eq!(subject.current_offset(), 4);
        subject.set_requests_all_data_to_end_of_resource(true);
        assert!(subject.requests_all_data_to_end_of_resource());
        subject.set_responded_data(51);
        assert_eq!(subject.responded_data(), 51);
        subject.set_requested_offset(0);
        assert_eq!(subject.requested_offset(), 0);
        subject.set_requested_length(0);
        assert_eq!(subject.requested_length(), 0);
        subject.set_current_offset(0);
        assert_eq!(subject.current_offset(), 0);
        subject.set_requests_all_data_to_end_of_resource(false);
        assert!(!subject.requests_all_data_to_end_of_resource());
        subject.set_responded_data(0);
        assert_eq!(subject.responded_data(), 0);
        assert!(subject.description().contains("AVAssetResourceLoadingDataRequest"));
        let mut other = AVAssetResourceLoadingRequest::new();
        assert_eq!(other.request(), 0);
        assert_eq!(other.content_information_request(), 0);
        assert_eq!(other.data_request(), 0);
        assert_eq!(other.redirect(), 0);
        assert_eq!(other.response(), 0);
        assert_eq!(other.requestor(), 0);
        assert!(!other.cancelled());
        assert!(!other.finished());
        other.set_request(11);
        assert_eq!(other.request(), 11);
        other.set_content_information_request(21);
        assert_eq!(other.content_information_request(), 21);
        other.set_data_request(31);
        assert_eq!(other.data_request(), 31);
        other.set_redirect(41);
        assert_eq!(other.redirect(), 41);
        other.set_response(51);
        assert_eq!(other.response(), 51);
        other.set_requestor(61);
        assert_eq!(other.requestor(), 61);
        other.set_cancelled(true);
        assert!(other.cancelled());
        other.set_finished(true);
        assert!(other.finished());
        other.set_request(0);
        assert_eq!(other.request(), 0);
        other.set_content_information_request(0);
        assert_eq!(other.content_information_request(), 0);
        other.set_data_request(0);
        assert_eq!(other.data_request(), 0);
        other.set_redirect(0);
        assert_eq!(other.redirect(), 0);
        other.set_response(0);
        assert_eq!(other.response(), 0);
        other.set_requestor(0);
        assert_eq!(other.requestor(), 0);
        other.set_cancelled(false);
        assert!(!other.cancelled());
        other.set_finished(false);
        assert!(!other.finished());
        assert!(other.description().contains("AVAssetResourceLoadingRequest"));
    }

    #[test]
    fn asset_resource_loading_requestor_and_asset_segment_report_hold_real_values() {
        let mut subject = AVAssetResourceLoadingRequestor::new();
        assert!(!subject.provides_expired_session_reports());
        subject.set_provides_expired_session_reports(true);
        assert!(subject.provides_expired_session_reports());
        subject.set_provides_expired_session_reports(false);
        assert!(!subject.provides_expired_session_reports());
        assert!(subject.description().contains("AVAssetResourceLoadingRequestor"));
        let mut other = AVAssetSegmentReport::new();
        assert_eq!(other.segment_type(), 0);
        assert_eq!(other.track_reports(), 0);
        other.set_segment_type(11);
        assert_eq!(other.segment_type(), 11);
        other.set_track_reports(21);
        assert_eq!(other.track_reports(), 21);
        other.set_segment_type(0);
        assert_eq!(other.segment_type(), 0);
        other.set_track_reports(0);
        assert_eq!(other.track_reports(), 0);
        assert!(other.description().contains("AVAssetSegmentReport"));
    }

    #[test]
    fn asset_segment_report_sample_information_and_asset_segment_track_report_hold_real_values() {
        let mut subject = AVAssetSegmentReportSampleInformation::new();
        assert!(!subject.sync_sample());
        assert_eq!(subject.length(), 0);
        assert_eq!(subject.offset(), 0);
        assert_eq!(subject.presentation_time_stamp(), 0);
        subject.set_sync_sample(true);
        assert!(subject.sync_sample());
        subject.set_length(3);
        assert_eq!(subject.length(), 3);
        subject.set_offset(4);
        assert_eq!(subject.offset(), 4);
        subject.set_presentation_time_stamp(5);
        assert_eq!(subject.presentation_time_stamp(), 5);
        subject.set_sync_sample(false);
        assert!(!subject.sync_sample());
        subject.set_length(0);
        assert_eq!(subject.length(), 0);
        subject.set_offset(0);
        assert_eq!(subject.offset(), 0);
        subject.set_presentation_time_stamp(0);
        assert_eq!(subject.presentation_time_stamp(), 0);
        assert!(subject.description().contains("AVAssetSegmentReportSampleInformation"));
        let mut other = AVAssetSegmentTrackReport::new();
        assert_eq!(other.media_type(), 0);
        assert_eq!(other.first_video_sample_information(), 0);
        assert_eq!(other.track_id(), 0);
        assert_eq!(other.duration(), 0);
        assert_eq!(other.earliest_presentation_time_stamp(), 0);
        other.set_media_type(11);
        assert_eq!(other.media_type(), 11);
        other.set_first_video_sample_information(21);
        assert_eq!(other.first_video_sample_information(), 21);
        other.set_track_id(4);
        assert_eq!(other.track_id(), 4);
        other.set_duration(5);
        assert_eq!(other.duration(), 5);
        other.set_earliest_presentation_time_stamp(6);
        assert_eq!(other.earliest_presentation_time_stamp(), 6);
        other.set_media_type(0);
        assert_eq!(other.media_type(), 0);
        other.set_first_video_sample_information(0);
        assert_eq!(other.first_video_sample_information(), 0);
        other.set_track_id(0);
        assert_eq!(other.track_id(), 0);
        other.set_duration(0);
        assert_eq!(other.duration(), 0);
        other.set_earliest_presentation_time_stamp(0);
        assert_eq!(other.earliest_presentation_time_stamp(), 0);
        assert!(other.description().contains("AVAssetSegmentTrackReport"));
    }

    #[test]
    fn asset_track_group_and_asset_track_plan_hold_real_values() {
        let mut subject = AVAssetTrackGroup::new();
        assert_eq!(subject.track_i_ds(), 0);
        subject.set_track_i_ds(11);
        assert_eq!(subject.track_i_ds(), 11);
        subject.set_track_i_ds(0);
        assert_eq!(subject.track_i_ds(), 0);
        assert!(subject.description().contains("AVAssetTrackGroup"));
        let mut other = AVAssetTrackPlan::new();
        assert_eq!(other.media_type(), 0);
        assert_eq!(other.segment_configurations(), 0);
        assert_eq!(other.assembly_track_id(), 0);
        other.set_media_type(11);
        assert_eq!(other.media_type(), 11);
        other.set_segment_configurations(21);
        assert_eq!(other.segment_configurations(), 21);
        other.set_assembly_track_id(4);
        assert_eq!(other.assembly_track_id(), 4);
        other.set_media_type(0);
        assert_eq!(other.media_type(), 0);
        other.set_segment_configurations(0);
        assert_eq!(other.segment_configurations(), 0);
        other.set_assembly_track_id(0);
        assert_eq!(other.assembly_track_id(), 0);
        assert!(other.description().contains("AVAssetTrackPlan"));
    }

    #[test]
    fn asset_track_segment_and_asset_variant_hold_real_values() {
        let mut subject = AVAssetTrackSegment::new();
        assert!(!subject.empty());
        assert_eq!(subject.time_mapping(), 0);
        subject.set_empty(true);
        assert!(subject.empty());
        subject.set_time_mapping(21);
        assert_eq!(subject.time_mapping(), 21);
        subject.set_empty(false);
        assert!(!subject.empty());
        subject.set_time_mapping(0);
        assert_eq!(subject.time_mapping(), 0);
        assert!(subject.description().contains("AVAssetTrackSegment"));
        let mut other = AVAssetVariant::new();
        assert_eq!(other.url(), 0);
        assert_eq!(other.audio_attributes(), 0);
        assert_eq!(other.video_attributes(), 0);
        assert_eq!(other.average_bit_rate(), 0);
        assert_eq!(other.peak_bit_rate(), 0);
        other.set_url(11);
        assert_eq!(other.url(), 11);
        other.set_audio_attributes(21);
        assert_eq!(other.audio_attributes(), 21);
        other.set_video_attributes(31);
        assert_eq!(other.video_attributes(), 31);
        other.set_average_bit_rate(5);
        assert_eq!(other.average_bit_rate(), 5);
        other.set_peak_bit_rate(6);
        assert_eq!(other.peak_bit_rate(), 6);
        other.set_url(0);
        assert_eq!(other.url(), 0);
        other.set_audio_attributes(0);
        assert_eq!(other.audio_attributes(), 0);
        other.set_video_attributes(0);
        assert_eq!(other.video_attributes(), 0);
        other.set_average_bit_rate(0);
        assert_eq!(other.average_bit_rate(), 0);
        other.set_peak_bit_rate(0);
        assert_eq!(other.peak_bit_rate(), 0);
        assert!(other.description().contains("AVAssetVariant"));
    }

    #[test]
    fn asset_variant_audio_attributes_and_asset_variant_audio_rendition_specific_attributes_hold_real_values() {
        let mut subject = AVAssetVariantAudioAttributes::new();
        assert_eq!(subject.format_i_ds(), 0);
        assert_eq!(subject.rendition_specific_attributes(), 0);
        subject.set_format_i_ds(11);
        assert_eq!(subject.format_i_ds(), 11);
        subject.set_rendition_specific_attributes(21);
        assert_eq!(subject.rendition_specific_attributes(), 21);
        subject.set_format_i_ds(0);
        assert_eq!(subject.format_i_ds(), 0);
        subject.set_rendition_specific_attributes(0);
        assert_eq!(subject.rendition_specific_attributes(), 0);
        assert!(subject.description().contains("AVAssetVariantAudioAttributes"));
        let mut other = AVAssetVariantAudioRenditionSpecificAttributes::new();
        assert_eq!(other.channel_count(), 0);
        other.set_channel_count(2);
        assert_eq!(other.channel_count(), 2);
        other.set_channel_count(0);
        assert_eq!(other.channel_count(), 0);
        assert!(other.description().contains("AVAssetVariantAudioRenditionSpecificAttributes"));
    }

    #[test]
    fn asset_variant_qualifier_and_asset_variant_video_attributes_hold_real_values() {
        let mut subject = AVAssetVariantQualifier::new_with_predicate(11);
        assert_eq!(subject.predicate(), 11);
        assert_eq!(subject.variant(), 0);
        assert_eq!(subject.key_path(), 0);
        subject.set_variant(21);
        assert_eq!(subject.variant(), 21);
        subject.set_key_path(31);
        assert_eq!(subject.key_path(), 31);
        let made0 = AVAssetVariantQualifier::asset_variant_qualifier_with_predicate(61);
        assert_eq!(made0.predicate(), 61);
        subject.set_variant(0);
        assert_eq!(subject.variant(), 0);
        subject.set_key_path(0);
        assert_eq!(subject.key_path(), 0);
        assert!(subject.description().contains("AVAssetVariantQualifier"));
        let mut other = AVAssetVariantVideoAttributes::new();
        assert_eq!(other.codec_types(), 0);
        assert_eq!(other.presentation_size(), 0);
        assert_eq!(other.video_range(), 0);
        assert_eq!(other.nominal_frame_rate(), 0.0);
        other.set_codec_types(11);
        assert_eq!(other.codec_types(), 11);
        other.set_presentation_size(21);
        assert_eq!(other.presentation_size(), 21);
        other.set_video_range(31);
        assert_eq!(other.video_range(), 31);
        other.set_nominal_frame_rate(41.0);
        assert_eq!(other.nominal_frame_rate(), 41.0);
        other.set_codec_types(0);
        assert_eq!(other.codec_types(), 0);
        other.set_presentation_size(0);
        assert_eq!(other.presentation_size(), 0);
        other.set_video_range(0);
        assert_eq!(other.video_range(), 0);
        other.set_nominal_frame_rate(0.0);
        assert_eq!(other.nominal_frame_rate(), 0.0);
        assert!(other.description().contains("AVAssetVariantVideoAttributes"));
    }

    #[test]
    fn asset_writer_input_and_asset_writer_input_caption_adaptor_hold_real_values() {
        let mut subject = AVAssetWriterInput::new_with_media_type(11);
        assert_eq!(subject.media_type(), 11);
        assert_eq!(subject.output_settings(), 0);
        assert_eq!(subject.source_format_hint(), 0);
        assert_eq!(subject.language_code(), 0);
        assert_eq!(subject.metadata(), 0);
        assert_eq!(subject.transform(), 0);
        assert!(!subject.expects_media_data_in_real_time());
        assert!(!subject.marks_output_track_as_enabled());
        assert!(!subject.ready_for_more_media_data());
        assert!(!subject.finished());
        assert_eq!(subject.media_time_scale(), 0);
        assert_eq!(subject.preferred_volume(), 0.0);
        subject.set_output_settings(21);
        assert_eq!(subject.output_settings(), 21);
        subject.set_source_format_hint(31);
        assert_eq!(subject.source_format_hint(), 31);
        subject.set_language_code(41);
        assert_eq!(subject.language_code(), 41);
        subject.set_metadata(51);
        assert_eq!(subject.metadata(), 51);
        subject.set_transform(61);
        assert_eq!(subject.transform(), 61);
        subject.set_expects_media_data_in_real_time(true);
        assert!(subject.expects_media_data_in_real_time());
        subject.set_marks_output_track_as_enabled(true);
        assert!(subject.marks_output_track_as_enabled());
        subject.set_ready_for_more_media_data(true);
        assert!(subject.ready_for_more_media_data());
        subject.set_finished(true);
        assert!(subject.finished());
        subject.set_media_time_scale(12);
        assert_eq!(subject.media_time_scale(), 12);
        subject.set_preferred_volume(121.0);
        assert_eq!(subject.preferred_volume(), 121.0);
        subject.set_output_settings(0);
        assert_eq!(subject.output_settings(), 0);
        subject.set_source_format_hint(0);
        assert_eq!(subject.source_format_hint(), 0);
        subject.set_language_code(0);
        assert_eq!(subject.language_code(), 0);
        subject.set_metadata(0);
        assert_eq!(subject.metadata(), 0);
        subject.set_transform(0);
        assert_eq!(subject.transform(), 0);
        subject.set_expects_media_data_in_real_time(false);
        assert!(!subject.expects_media_data_in_real_time());
        subject.set_marks_output_track_as_enabled(false);
        assert!(!subject.marks_output_track_as_enabled());
        subject.set_ready_for_more_media_data(false);
        assert!(!subject.ready_for_more_media_data());
        subject.set_finished(false);
        assert!(!subject.finished());
        subject.set_media_time_scale(0);
        assert_eq!(subject.media_time_scale(), 0);
        subject.set_preferred_volume(0.0);
        assert_eq!(subject.preferred_volume(), 0.0);
        assert!(subject.description().contains("AVAssetWriterInput"));
        let mut other = AVAssetWriterInputCaptionAdaptor::new_with_asset_writer_input(11);
        assert_eq!(other.asset_writer_input(), 11);
        assert_eq!(other.appended_caption_count(), 0);
        other.set_appended_caption_count(3);
        assert_eq!(other.appended_caption_count(), 3);
        let made1 = AVAssetWriterInputCaptionAdaptor::asset_writer_input_caption_adaptor_with_asset_writer_input(61);
        assert_eq!(made1.asset_writer_input(), 61);
        other.set_appended_caption_count(0);
        assert_eq!(other.appended_caption_count(), 0);
        assert!(other.description().contains("AVAssetWriterInputCaptionAdaptor"));
    }

    #[test]
    fn asset_writer_input_metadata_adaptor_and_asset_writer_input_pass_description_hold_real_values() {
        let mut subject = AVAssetWriterInputMetadataAdaptor::new_with_asset_writer_input(11);
        assert_eq!(subject.asset_writer_input(), 11);
        assert_eq!(subject.appended_metadata_group_count(), 0);
        subject.set_appended_metadata_group_count(3);
        assert_eq!(subject.appended_metadata_group_count(), 3);
        let made0 = AVAssetWriterInputMetadataAdaptor::asset_writer_input_metadata_adaptor_with_asset_writer_input(61);
        assert_eq!(made0.asset_writer_input(), 61);
        subject.set_appended_metadata_group_count(0);
        assert_eq!(subject.appended_metadata_group_count(), 0);
        assert!(subject.description().contains("AVAssetWriterInputMetadataAdaptor"));
        let mut other = AVAssetWriterInputPassDescription::new();
        assert_eq!(other.source_time_ranges(), 0);
        other.set_source_time_ranges(11);
        assert_eq!(other.source_time_ranges(), 11);
        other.set_source_time_ranges(0);
        assert_eq!(other.source_time_ranges(), 0);
        assert!(other.description().contains("AVAssetWriterInputPassDescription"));
    }

    #[test]
    fn asset_writer_input_pixel_buffer_adaptor_and_asset_writer_input_tagged_pixel_buffer_group_adaptor_hold_real_values() {
        let mut subject = AVAssetWriterInputPixelBufferAdaptor::new_with_asset_writer_input(11);
        assert_eq!(subject.asset_writer_input(), 11);
        assert_eq!(subject.source_pixel_buffer_attributes(), 0);
        assert_eq!(subject.pixel_buffer_pool(), 0);
        assert_eq!(subject.appended_pixel_buffer_count(), 0);
        subject.set_source_pixel_buffer_attributes(21);
        assert_eq!(subject.source_pixel_buffer_attributes(), 21);
        subject.set_pixel_buffer_pool(31);
        assert_eq!(subject.pixel_buffer_pool(), 31);
        subject.set_appended_pixel_buffer_count(5);
        assert_eq!(subject.appended_pixel_buffer_count(), 5);
        subject.set_source_pixel_buffer_attributes(0);
        assert_eq!(subject.source_pixel_buffer_attributes(), 0);
        subject.set_pixel_buffer_pool(0);
        assert_eq!(subject.pixel_buffer_pool(), 0);
        subject.set_appended_pixel_buffer_count(0);
        assert_eq!(subject.appended_pixel_buffer_count(), 0);
        assert!(subject.description().contains("AVAssetWriterInputPixelBufferAdaptor"));
        let mut other = AVAssetWriterInputTaggedPixelBufferGroupAdaptor::new_with_asset_writer_input(11);
        assert_eq!(other.asset_writer_input(), 11);
        assert_eq!(other.source_pixel_buffer_attributes(), 0);
        assert_eq!(other.appended_tagged_buffer_group_count(), 0);
        other.set_source_pixel_buffer_attributes(21);
        assert_eq!(other.source_pixel_buffer_attributes(), 21);
        other.set_appended_tagged_buffer_group_count(4);
        assert_eq!(other.appended_tagged_buffer_group_count(), 4);
        other.set_source_pixel_buffer_attributes(0);
        assert_eq!(other.source_pixel_buffer_attributes(), 0);
        other.set_appended_tagged_buffer_group_count(0);
        assert_eq!(other.appended_tagged_buffer_group_count(), 0);
        assert!(other.description().contains("AVAssetWriterInputTaggedPixelBufferGroupAdaptor"));
    }

    #[test]
    fn asset_writing_planner_and_asset_writing_planner_progress_hold_real_values() {
        let mut subject = AVAssetWritingPlanner::new_with_directory_for_temporary_files(11);
        assert_eq!(subject.directory_for_temporary_files(), 11);
        assert_eq!(subject.progress(), 0);
        assert_eq!(subject.executed_plan_count(), 0);
        subject.set_progress(21);
        assert_eq!(subject.progress(), 21);
        subject.set_executed_plan_count(4);
        assert_eq!(subject.executed_plan_count(), 4);
        subject.set_progress(0);
        assert_eq!(subject.progress(), 0);
        subject.set_executed_plan_count(0);
        assert_eq!(subject.executed_plan_count(), 0);
        assert!(subject.description().contains("AVAssetWritingPlanner"));
        let mut other = AVAssetWritingPlannerProgress::new();
        assert_eq!(other.overall_progress(), 0.0);
        assert_eq!(other.track_progress(), 0.0);
        other.set_overall_progress(11.0);
        assert_eq!(other.overall_progress(), 11.0);
        other.set_track_progress(21.0);
        assert_eq!(other.track_progress(), 21.0);
        other.set_overall_progress(0.0);
        assert_eq!(other.overall_progress(), 0.0);
        other.set_track_progress(0.0);
        assert_eq!(other.track_progress(), 0.0);
        assert!(other.description().contains("AVAssetWritingPlannerProgress"));
    }

    #[test]
    fn asynchronous_ci_image_filtering_request_and_asynchronous_video_composition_request_hold_real_values() {
        let mut subject = AVAsynchronousCIImageFilteringRequest::new();
        assert_eq!(subject.composition_time(), 0);
        assert_eq!(subject.render_width(), 0.0);
        assert_eq!(subject.render_height(), 0.0);
        assert_eq!(subject.source_image(), 0);
        assert_eq!(subject.finished_image(), 0);
        assert_eq!(subject.error(), 0);
        subject.set_composition_time(2);
        assert_eq!(subject.composition_time(), 2);
        subject.set_render_width(21.0);
        assert_eq!(subject.render_width(), 21.0);
        subject.set_render_height(31.0);
        assert_eq!(subject.render_height(), 31.0);
        subject.set_source_image(41);
        assert_eq!(subject.source_image(), 41);
        subject.set_finished_image(51);
        assert_eq!(subject.finished_image(), 51);
        subject.set_error(61);
        assert_eq!(subject.error(), 61);
        subject.set_composition_time(0);
        assert_eq!(subject.composition_time(), 0);
        subject.set_render_width(0.0);
        assert_eq!(subject.render_width(), 0.0);
        subject.set_render_height(0.0);
        assert_eq!(subject.render_height(), 0.0);
        subject.set_source_image(0);
        assert_eq!(subject.source_image(), 0);
        subject.set_finished_image(0);
        assert_eq!(subject.finished_image(), 0);
        subject.set_error(0);
        assert_eq!(subject.error(), 0);
        assert!(subject.description().contains("AVAsynchronousCIImageFilteringRequest"));
        let mut other = AVAsynchronousVideoCompositionRequest::new();
        assert_eq!(other.composition_time(), 0);
        assert_eq!(other.render_context(), 0);
        assert_eq!(other.video_composition_instruction(), 0);
        assert_eq!(other.source_track_i_ds(), 0);
        assert_eq!(other.finished_pixel_buffer(), 0);
        assert_eq!(other.error(), 0);
        assert!(!other.cancelled());
        other.set_composition_time(2);
        assert_eq!(other.composition_time(), 2);
        other.set_render_context(21);
        assert_eq!(other.render_context(), 21);
        other.set_video_composition_instruction(31);
        assert_eq!(other.video_composition_instruction(), 31);
        other.set_source_track_i_ds(41);
        assert_eq!(other.source_track_i_ds(), 41);
        other.set_finished_pixel_buffer(51);
        assert_eq!(other.finished_pixel_buffer(), 51);
        other.set_error(61);
        assert_eq!(other.error(), 61);
        other.set_cancelled(true);
        assert!(other.cancelled());
        other.set_composition_time(0);
        assert_eq!(other.composition_time(), 0);
        other.set_render_context(0);
        assert_eq!(other.render_context(), 0);
        other.set_video_composition_instruction(0);
        assert_eq!(other.video_composition_instruction(), 0);
        other.set_source_track_i_ds(0);
        assert_eq!(other.source_track_i_ds(), 0);
        other.set_finished_pixel_buffer(0);
        assert_eq!(other.finished_pixel_buffer(), 0);
        other.set_error(0);
        assert_eq!(other.error(), 0);
        other.set_cancelled(false);
        assert!(!other.cancelled());
        assert!(other.description().contains("AVAsynchronousVideoCompositionRequest"));
    }

    #[test]
    fn audio_mix_and_audio_mix_input_parameters_hold_real_values() {
        let mut subject = AVAudioMix::new();
        assert_eq!(subject.input_parameters(), 0);
        subject.set_input_parameters(11);
        assert_eq!(subject.input_parameters(), 11);
        subject.set_input_parameters(0);
        assert_eq!(subject.input_parameters(), 0);
        assert!(subject.description().contains("AVAudioMix"));
        let mut other = AVAudioMixInputParameters::new();
        assert_eq!(other.audio_tap_processor(), 0);
        assert_eq!(other.audio_time_pitch_algorithm(), 0);
        assert_eq!(other.track_id(), 0);
        assert_eq!(other.volume_ramp_start(), 0.0);
        assert_eq!(other.volume_ramp_end(), 0.0);
        other.set_audio_tap_processor(11);
        assert_eq!(other.audio_tap_processor(), 11);
        other.set_audio_time_pitch_algorithm(21);
        assert_eq!(other.audio_time_pitch_algorithm(), 21);
        other.set_track_id(4);
        assert_eq!(other.track_id(), 4);
        other.set_volume_ramp_start(41.0);
        assert_eq!(other.volume_ramp_start(), 41.0);
        other.set_volume_ramp_end(51.0);
        assert_eq!(other.volume_ramp_end(), 51.0);
        other.set_audio_tap_processor(0);
        assert_eq!(other.audio_tap_processor(), 0);
        other.set_audio_time_pitch_algorithm(0);
        assert_eq!(other.audio_time_pitch_algorithm(), 0);
        other.set_track_id(0);
        assert_eq!(other.track_id(), 0);
        other.set_volume_ramp_start(0.0);
        assert_eq!(other.volume_ramp_start(), 0.0);
        other.set_volume_ramp_end(0.0);
        assert_eq!(other.volume_ramp_end(), 0.0);
        assert!(other.description().contains("AVAudioMixInputParameters"));
    }

    #[test]
    fn camera_calibration_data_and_caption_hold_real_values() {
        let mut subject = AVCameraCalibrationData::new();
        assert_eq!(subject.intrinsic_matrix(), 0);
        assert_eq!(subject.extrinsic_matrix(), 0);
        assert_eq!(subject.lens_distortion_lookup_table(), 0);
        assert_eq!(subject.inverse_lens_distortion_lookup_table(), 0);
        assert_eq!(subject.lens_distortion_center(), 0);
        assert_eq!(subject.intrinsic_matrix_reference_dimensions(), 0);
        assert_eq!(subject.pixel_size(), 0.0);
        subject.set_intrinsic_matrix(11);
        assert_eq!(subject.intrinsic_matrix(), 11);
        subject.set_extrinsic_matrix(21);
        assert_eq!(subject.extrinsic_matrix(), 21);
        subject.set_lens_distortion_lookup_table(31);
        assert_eq!(subject.lens_distortion_lookup_table(), 31);
        subject.set_inverse_lens_distortion_lookup_table(41);
        assert_eq!(subject.inverse_lens_distortion_lookup_table(), 41);
        subject.set_lens_distortion_center(51);
        assert_eq!(subject.lens_distortion_center(), 51);
        subject.set_intrinsic_matrix_reference_dimensions(61);
        assert_eq!(subject.intrinsic_matrix_reference_dimensions(), 61);
        subject.set_pixel_size(71.0);
        assert_eq!(subject.pixel_size(), 71.0);
        subject.set_intrinsic_matrix(0);
        assert_eq!(subject.intrinsic_matrix(), 0);
        subject.set_extrinsic_matrix(0);
        assert_eq!(subject.extrinsic_matrix(), 0);
        subject.set_lens_distortion_lookup_table(0);
        assert_eq!(subject.lens_distortion_lookup_table(), 0);
        subject.set_inverse_lens_distortion_lookup_table(0);
        assert_eq!(subject.inverse_lens_distortion_lookup_table(), 0);
        subject.set_lens_distortion_center(0);
        assert_eq!(subject.lens_distortion_center(), 0);
        subject.set_intrinsic_matrix_reference_dimensions(0);
        assert_eq!(subject.intrinsic_matrix_reference_dimensions(), 0);
        subject.set_pixel_size(0.0);
        assert_eq!(subject.pixel_size(), 0.0);
        assert!(subject.description().contains("AVCameraCalibrationData"));
        let mut other = AVCaption::new_with_text(11);
        assert_eq!(other.text(), 11);
        assert_eq!(other.time_range(), 0);
        assert_eq!(other.region(), 0);
        assert_eq!(other.animation(), 0);
        assert_eq!(other.text_alignment(), 0);
        other.set_time_range(21);
        assert_eq!(other.time_range(), 21);
        other.set_region(31);
        assert_eq!(other.region(), 31);
        other.set_animation(41);
        assert_eq!(other.animation(), 41);
        other.set_text_alignment(6);
        assert_eq!(other.text_alignment(), 6);
        other.set_time_range(0);
        assert_eq!(other.time_range(), 0);
        other.set_region(0);
        assert_eq!(other.region(), 0);
        other.set_animation(0);
        assert_eq!(other.animation(), 0);
        other.set_text_alignment(0);
        assert_eq!(other.text_alignment(), 0);
        assert!(other.description().contains("AVCaption"));
    }

    #[test]
    fn caption_conversion_adjustment_and_caption_conversion_validator_hold_real_values() {
        let mut subject = AVCaptionConversionAdjustment::new();
        assert_eq!(subject.adjustment_type(), 0);
        subject.set_adjustment_type(2);
        assert_eq!(subject.adjustment_type(), 2);
        subject.set_adjustment_type(0);
        assert_eq!(subject.adjustment_type(), 0);
        assert!(subject.description().contains("AVCaptionConversionAdjustment"));
        let mut other = AVCaptionConversionValidator::new_with_captions(11);
        assert_eq!(other.captions(), 11);
        assert_eq!(other.time_range(), 0);
        assert_eq!(other.conversion_settings(), 0);
        assert_eq!(other.warnings(), 0);
        assert_eq!(other.status(), 0);
        assert!(!other.validating());
        other.set_time_range(21);
        assert_eq!(other.time_range(), 21);
        other.set_conversion_settings(31);
        assert_eq!(other.conversion_settings(), 31);
        other.set_warnings(41);
        assert_eq!(other.warnings(), 41);
        other.set_status(6);
        assert_eq!(other.status(), 6);
        other.set_validating(true);
        assert!(other.validating());
        other.set_time_range(0);
        assert_eq!(other.time_range(), 0);
        other.set_conversion_settings(0);
        assert_eq!(other.conversion_settings(), 0);
        other.set_warnings(0);
        assert_eq!(other.warnings(), 0);
        other.set_status(0);
        assert_eq!(other.status(), 0);
        other.set_validating(false);
        assert!(!other.validating());
        assert!(other.description().contains("AVCaptionConversionValidator"));
    }

    #[test]
    fn caption_conversion_warning_and_caption_format_conformer_hold_real_values() {
        let mut subject = AVCaptionConversionWarning::new();
        assert_eq!(subject.adjustment(), 0);
        assert_eq!(subject.range_of_captions(), 0);
        assert_eq!(subject.warning_type(), 0);
        subject.set_adjustment(11);
        assert_eq!(subject.adjustment(), 11);
        subject.set_range_of_captions(21);
        assert_eq!(subject.range_of_captions(), 21);
        subject.set_warning_type(4);
        assert_eq!(subject.warning_type(), 4);
        subject.set_adjustment(0);
        assert_eq!(subject.adjustment(), 0);
        subject.set_range_of_captions(0);
        assert_eq!(subject.range_of_captions(), 0);
        subject.set_warning_type(0);
        assert_eq!(subject.warning_type(), 0);
        assert!(subject.description().contains("AVCaptionConversionWarning"));
        let mut other = AVCaptionFormatConformer::new_with_conversion_settings(11);
        assert_eq!(other.conversion_settings(), 11);
        assert_eq!(other.conformed_caption(), 0);
        assert!(!other.conforms_captions_to_time_range());
        other.set_conformed_caption(21);
        assert_eq!(other.conformed_caption(), 21);
        other.set_conforms_captions_to_time_range(true);
        assert!(other.conforms_captions_to_time_range());
        other.set_conformed_caption(0);
        assert_eq!(other.conformed_caption(), 0);
        other.set_conforms_captions_to_time_range(false);
        assert!(!other.conforms_captions_to_time_range());
        assert!(other.description().contains("AVCaptionFormatConformer"));
    }

    #[test]
    fn caption_group_and_caption_grouper_hold_real_values() {
        let mut subject = AVCaptionGroup::new_with_captions(11);
        assert_eq!(subject.captions(), 11);
        assert_eq!(subject.time_range(), 0);
        subject.set_time_range(21);
        assert_eq!(subject.time_range(), 21);
        subject.set_time_range(0);
        assert_eq!(subject.time_range(), 0);
        assert!(subject.description().contains("AVCaptionGroup"));
        let mut other = AVCaptionGrouper::new();
        assert_eq!(other.added_caption_count(), 0);
        assert!(!other.flushed());
        other.set_added_caption_count(2);
        assert_eq!(other.added_caption_count(), 2);
        other.set_flushed(true);
        assert!(other.flushed());
        other.set_added_caption_count(0);
        assert_eq!(other.added_caption_count(), 0);
        other.set_flushed(false);
        assert!(!other.flushed());
        assert!(other.description().contains("AVCaptionGrouper"));
    }

    #[test]
    fn caption_region_and_caption_renderer_hold_real_values() {
        let mut subject = AVCaptionRegion::new();
        assert_eq!(subject.identifier(), 0);
        assert_eq!(subject.origin(), 0);
        assert_eq!(subject.size(), 0);
        assert_eq!(subject.display_alignment(), 0);
        assert_eq!(subject.scroll(), 0);
        assert_eq!(subject.writing_mode(), 0);
        subject.set_identifier(11);
        assert_eq!(subject.identifier(), 11);
        subject.set_origin(21);
        assert_eq!(subject.origin(), 21);
        subject.set_size(31);
        assert_eq!(subject.size(), 31);
        subject.set_display_alignment(5);
        assert_eq!(subject.display_alignment(), 5);
        subject.set_scroll(6);
        assert_eq!(subject.scroll(), 6);
        subject.set_writing_mode(7);
        assert_eq!(subject.writing_mode(), 7);
        subject.set_identifier(0);
        assert_eq!(subject.identifier(), 0);
        subject.set_origin(0);
        assert_eq!(subject.origin(), 0);
        subject.set_size(0);
        assert_eq!(subject.size(), 0);
        subject.set_display_alignment(0);
        assert_eq!(subject.display_alignment(), 0);
        subject.set_scroll(0);
        assert_eq!(subject.scroll(), 0);
        subject.set_writing_mode(0);
        assert_eq!(subject.writing_mode(), 0);
        assert!(subject.description().contains("AVCaptionRegion"));
        let mut other = AVCaptionRenderer::new();
        assert_eq!(other.captions(), 0);
        assert_eq!(other.bounds(), 0);
        assert_eq!(other.rendered_scene_count(), 0);
        other.set_captions(11);
        assert_eq!(other.captions(), 11);
        other.set_bounds(21);
        assert_eq!(other.bounds(), 21);
        other.set_rendered_scene_count(4);
        assert_eq!(other.rendered_scene_count(), 4);
        other.set_captions(0);
        assert_eq!(other.captions(), 0);
        other.set_bounds(0);
        assert_eq!(other.bounds(), 0);
        other.set_rendered_scene_count(0);
        assert_eq!(other.rendered_scene_count(), 0);
        assert!(other.description().contains("AVCaptionRenderer"));
    }

    #[test]
    fn capture_ancillary_data_encoder_and_capture_audio_channel_hold_real_values() {
        let mut subject = AVCaptureAncillaryDataEncoder::new();
        assert_eq!(subject.current_user_defined_ancillary_data(), 0);
        assert!(!subject.enabled());
        assert_eq!(subject.user_defined_ancillary_data_size_remaining(), 0);
        subject.set_current_user_defined_ancillary_data(11);
        assert_eq!(subject.current_user_defined_ancillary_data(), 11);
        subject.set_enabled(true);
        assert!(subject.enabled());
        subject.set_user_defined_ancillary_data_size_remaining(4);
        assert_eq!(subject.user_defined_ancillary_data_size_remaining(), 4);
        subject.set_current_user_defined_ancillary_data(0);
        assert_eq!(subject.current_user_defined_ancillary_data(), 0);
        subject.set_enabled(false);
        assert!(!subject.enabled());
        subject.set_user_defined_ancillary_data_size_remaining(0);
        assert_eq!(subject.user_defined_ancillary_data_size_remaining(), 0);
        assert!(subject.description().contains("AVCaptureAncillaryDataEncoder"));
        let mut other = AVCaptureAudioChannel::new();
        assert!(!other.enabled());
        assert_eq!(other.volume(), 0.0);
        assert_eq!(other.average_power_level(), 0.0);
        assert_eq!(other.peak_hold_level(), 0.0);
        other.set_enabled(true);
        assert!(other.enabled());
        other.set_volume(21.0);
        assert_eq!(other.volume(), 21.0);
        other.set_average_power_level(31.0);
        assert_eq!(other.average_power_level(), 31.0);
        other.set_peak_hold_level(41.0);
        assert_eq!(other.peak_hold_level(), 41.0);
        other.set_enabled(false);
        assert!(!other.enabled());
        other.set_volume(0.0);
        assert_eq!(other.volume(), 0.0);
        other.set_average_power_level(0.0);
        assert_eq!(other.average_power_level(), 0.0);
        other.set_peak_hold_level(0.0);
        assert_eq!(other.peak_hold_level(), 0.0);
        assert!(other.description().contains("AVCaptureAudioChannel"));
    }

    #[test]
    fn capture_bracketed_still_image_settings_and_capture_connection_hold_real_values() {
        let mut subject = AVCaptureBracketedStillImageSettings::new();
        assert_eq!(subject.bracketed_image_count(), 0);
        assert!(!subject.enabled());
        assert_eq!(subject.lens_position(), 0.0);
        subject.set_bracketed_image_count(3);
        assert_eq!(subject.bracketed_image_count(), 3);
        subject.set_enabled(true);
        assert!(subject.enabled());
        subject.set_lens_position(21.0);
        assert_eq!(subject.lens_position(), 21.0);
        subject.set_bracketed_image_count(0);
        assert_eq!(subject.bracketed_image_count(), 0);
        subject.set_enabled(false);
        assert!(!subject.enabled());
        subject.set_lens_position(0.0);
        assert_eq!(subject.lens_position(), 0.0);
        assert!(subject.description().contains("AVCaptureBracketedStillImageSettings"));
        let mut other = AVCaptureConnection::new();
        assert!(!other.enabled());
        assert!(!other.active());
        assert_eq!(other.video_orientation(), 0);
        assert!(!other.automatically_adjusts_video_mirroring());
        other.set_enabled(true);
        assert!(other.enabled());
        other.set_active(true);
        assert!(other.active());
        other.set_video_orientation(2);
        assert_eq!(other.video_orientation(), 2);
        other.set_automatically_adjusts_video_mirroring(true);
        assert!(other.automatically_adjusts_video_mirroring());
        other.set_enabled(false);
        assert!(!other.enabled());
        other.set_active(false);
        assert!(!other.active());
        other.set_video_orientation(0);
        assert_eq!(other.video_orientation(), 0);
        other.set_automatically_adjusts_video_mirroring(false);
        assert!(!other.automatically_adjusts_video_mirroring());
        assert!(other.description().contains("AVCaptureConnection"));
    }

    #[test]
    fn capture_control_and_capture_data_output_synchronizer_hold_real_values() {
        let mut subject = AVCaptureControl::new();
        assert!(!subject.enabled());
        assert_eq!(subject.control_value(), 0.0);
        assert_eq!(subject.step_count(), 0);
        subject.set_enabled(true);
        assert!(subject.enabled());
        subject.set_control_value(21.0);
        assert_eq!(subject.control_value(), 21.0);
        subject.set_step_count(4);
        assert_eq!(subject.step_count(), 4);
        subject.set_enabled(false);
        assert!(!subject.enabled());
        subject.set_control_value(0.0);
        assert_eq!(subject.control_value(), 0.0);
        subject.set_step_count(0);
        assert_eq!(subject.step_count(), 0);
        assert!(subject.description().contains("AVCaptureControl"));
        let mut other = AVCaptureDataOutputSynchronizer::new();
        assert_eq!(other.data_outputs(), 0);
        assert_eq!(other.delegate(), 0);
        assert_eq!(other.delegate_callback_queue(), 0);
        other.set_data_outputs(11);
        assert_eq!(other.data_outputs(), 11);
        other.set_delegate(21);
        assert_eq!(other.delegate(), 21);
        other.set_delegate_callback_queue(31);
        assert_eq!(other.delegate_callback_queue(), 31);
        other.set_data_outputs(0);
        assert_eq!(other.data_outputs(), 0);
        other.set_delegate(0);
        assert_eq!(other.delegate(), 0);
        other.set_delegate_callback_queue(0);
        assert_eq!(other.delegate_callback_queue(), 0);
        assert!(other.description().contains("AVCaptureDataOutputSynchronizer"));
    }

    #[test]
    fn capture_desk_view_application_and_capture_desk_view_application_launch_configuration_hold_real_values() {
        let mut subject = AVCaptureDeskViewApplication::new();
        assert!(!subject.presented());
        assert_eq!(subject.launch_configuration(), 0);
        assert_eq!(subject.present_count(), 0);
        subject.set_presented(true);
        assert!(subject.presented());
        subject.set_launch_configuration(11);
        assert_eq!(subject.launch_configuration(), 11);
        subject.set_present_count(4);
        assert_eq!(subject.present_count(), 4);
        subject.set_presented(false);
        assert!(!subject.presented());
        subject.set_launch_configuration(0);
        assert_eq!(subject.launch_configuration(), 0);
        subject.set_present_count(0);
        assert_eq!(subject.present_count(), 0);
        assert!(subject.description().contains("AVCaptureDeskViewApplication"));
        let mut other = AVCaptureDeskViewApplicationLaunchConfiguration::new();
        assert_eq!(other.main_window_frame(), 0);
        assert!(!other.requires_set_up_mode_completion());
        assert_eq!(other.launch_count(), 0);
        other.set_main_window_frame(21);
        assert_eq!(other.main_window_frame(), 21);
        other.set_requires_set_up_mode_completion(true);
        assert!(other.requires_set_up_mode_completion());
        other.set_launch_count(3);
        assert_eq!(other.launch_count(), 3);
        other.set_main_window_frame(0);
        assert_eq!(other.main_window_frame(), 0);
        other.set_requires_set_up_mode_completion(false);
        assert!(!other.requires_set_up_mode_completion());
        other.set_launch_count(0);
        assert_eq!(other.launch_count(), 0);
        assert!(other.description().contains("AVCaptureDeskViewApplicationLaunchConfiguration"));
    }

    #[test]
    fn capture_device_and_capture_device_discovery_session_hold_real_values() {
        let mut subject = AVCaptureDevice::new();
        assert!(!subject.connected());
        assert_eq!(subject.position(), 0);
        assert_eq!(subject.localized_name(), 0);
        subject.set_connected(true);
        assert!(subject.connected());
        subject.set_position(2);
        assert_eq!(subject.position(), 2);
        subject.set_localized_name(11);
        assert_eq!(subject.localized_name(), 11);
        subject.set_connected(false);
        assert!(!subject.connected());
        subject.set_position(0);
        assert_eq!(subject.position(), 0);
        subject.set_localized_name(0);
        assert_eq!(subject.localized_name(), 0);
        assert!(subject.description().contains("AVCaptureDevice"));
        let mut other = AVCaptureDeviceDiscoverySession::new();
        assert_eq!(other.devices(), 0);
        assert_eq!(other.supported_multi_cam_device_sets(), 0);
        assert_eq!(other.discovery_count(), 0);
        other.set_devices(21);
        assert_eq!(other.devices(), 21);
        other.set_supported_multi_cam_device_sets(31);
        assert_eq!(other.supported_multi_cam_device_sets(), 31);
        other.set_discovery_count(5);
        assert_eq!(other.discovery_count(), 5);
        other.set_devices(0);
        assert_eq!(other.devices(), 0);
        other.set_supported_multi_cam_device_sets(0);
        assert_eq!(other.supported_multi_cam_device_sets(), 0);
        other.set_discovery_count(0);
        assert_eq!(other.discovery_count(), 0);
        assert!(other.description().contains("AVCaptureDeviceDiscoverySession"));
    }

    #[test]
    fn capture_device_format_and_capture_device_input_source_hold_real_values() {
        let mut subject = AVCaptureDeviceFormat::new();
        assert!(!subject.multi_cam_supported());
        assert_eq!(subject.auto_focus_system(), 0);
        assert_eq!(subject.media_type(), 0);
        subject.set_multi_cam_supported(true);
        assert!(subject.multi_cam_supported());
        subject.set_auto_focus_system(2);
        assert_eq!(subject.auto_focus_system(), 2);
        subject.set_media_type(11);
        assert_eq!(subject.media_type(), 11);
        subject.set_multi_cam_supported(false);
        assert!(!subject.multi_cam_supported());
        subject.set_auto_focus_system(0);
        assert_eq!(subject.auto_focus_system(), 0);
        subject.set_media_type(0);
        assert_eq!(subject.media_type(), 0);
        assert!(subject.description().contains("AVCaptureDeviceFormat"));
        let mut other = AVCaptureDeviceInputSource::new();
        assert!(!other.enabled());
        assert_eq!(other.input_source_id(), 0);
        assert_eq!(other.localized_name(), 0);
        other.set_enabled(true);
        assert!(other.enabled());
        other.set_input_source_id(21);
        assert_eq!(other.input_source_id(), 21);
        other.set_localized_name(31);
        assert_eq!(other.localized_name(), 31);
        other.set_enabled(false);
        assert!(!other.enabled());
        other.set_input_source_id(0);
        assert_eq!(other.input_source_id(), 0);
        other.set_localized_name(0);
        assert_eq!(other.localized_name(), 0);
        assert!(other.description().contains("AVCaptureDeviceInputSource"));
    }

    #[test]
    fn capture_external_display_configuration_and_capture_external_display_configurator_hold_real_values() {
        let mut subject = AVCaptureExternalDisplayConfiguration::new();
        assert!(!subject.bypass_color_space_conversion());
        assert!(!subject.should_match_frame_rate());
        assert_eq!(subject.preferred_resolution(), 0);
        subject.set_bypass_color_space_conversion(true);
        assert!(subject.bypass_color_space_conversion());
        subject.set_should_match_frame_rate(true);
        assert!(subject.should_match_frame_rate());
        subject.set_preferred_resolution(11);
        assert_eq!(subject.preferred_resolution(), 11);
        subject.set_bypass_color_space_conversion(false);
        assert!(!subject.bypass_color_space_conversion());
        subject.set_should_match_frame_rate(false);
        assert!(!subject.should_match_frame_rate());
        subject.set_preferred_resolution(0);
        assert_eq!(subject.preferred_resolution(), 0);
        assert!(subject.description().contains("AVCaptureExternalDisplayConfiguration"));
        let mut other = AVCaptureExternalDisplayConfigurator::new();
        assert!(!other.active());
        assert_eq!(other.device(), 0);
        assert_eq!(other.preview_layer(), 0);
        other.set_active(true);
        assert!(other.active());
        other.set_device(21);
        assert_eq!(other.device(), 21);
        other.set_preview_layer(31);
        assert_eq!(other.preview_layer(), 31);
        other.set_active(false);
        assert!(!other.active());
        other.set_device(0);
        assert_eq!(other.device(), 0);
        other.set_preview_layer(0);
        assert_eq!(other.preview_layer(), 0);
        assert!(other.description().contains("AVCaptureExternalDisplayConfigurator"));
    }

    #[test]
    fn capture_framing_and_capture_input_hold_real_values() {
        let mut subject = AVCaptureFraming::new();
        assert!(!subject.enabled());
        assert_eq!(subject.aspect_ratio(), 0);
        assert_eq!(subject.zoom_factor(), 0);
        subject.set_enabled(true);
        assert!(subject.enabled());
        subject.set_aspect_ratio(11);
        assert_eq!(subject.aspect_ratio(), 11);
        subject.set_zoom_factor(21);
        assert_eq!(subject.zoom_factor(), 21);
        subject.set_enabled(false);
        assert!(!subject.enabled());
        subject.set_aspect_ratio(0);
        assert_eq!(subject.aspect_ratio(), 0);
        subject.set_zoom_factor(0);
        assert_eq!(subject.zoom_factor(), 0);
        assert!(subject.description().contains("AVCaptureFraming"));
        let mut other = AVCaptureInput::new();
        assert!(!other.enabled());
        assert_eq!(other.ports(), 0);
        assert_eq!(other.port_count(), 0);
        other.set_enabled(true);
        assert!(other.enabled());
        other.set_ports(31);
        assert_eq!(other.ports(), 31);
        other.set_port_count(41);
        assert_eq!(other.port_count(), 41);
        other.set_enabled(false);
        assert!(!other.enabled());
        other.set_ports(0);
        assert_eq!(other.ports(), 0);
        other.set_port_count(0);
        assert_eq!(other.port_count(), 0);
        assert!(other.description().contains("AVCaptureInput"));
    }

    #[test]
    fn capture_input_port_and_capture_output_hold_real_values() {
        let mut subject = AVCaptureInputPort::new();
        assert!(!subject.enabled());
        assert_eq!(subject.media_type(), 0);
        assert_eq!(subject.format_description(), 0);
        subject.set_enabled(true);
        assert!(subject.enabled());
        subject.set_media_type(11);
        assert_eq!(subject.media_type(), 11);
        subject.set_format_description(21);
        assert_eq!(subject.format_description(), 21);
        subject.set_enabled(false);
        assert!(!subject.enabled());
        subject.set_media_type(0);
        assert_eq!(subject.media_type(), 0);
        subject.set_format_description(0);
        assert_eq!(subject.format_description(), 0);
        assert!(subject.description().contains("AVCaptureInputPort"));
        let mut other = AVCaptureOutput::new();
        assert!(!other.is_deferred_start_enabled());
        assert_eq!(other.connections(), 0);
        assert_eq!(other.connection_count(), 0);
        other.set_deferred_start_enabled(true);
        assert!(other.is_deferred_start_enabled());
        other.set_connections(31);
        assert_eq!(other.connections(), 31);
        other.set_connection_count(41);
        assert_eq!(other.connection_count(), 41);
        other.set_deferred_start_enabled(false);
        assert!(!other.is_deferred_start_enabled());
        other.set_connections(0);
        assert_eq!(other.connections(), 0);
        other.set_connection_count(0);
        assert_eq!(other.connection_count(), 0);
        assert!(other.description().contains("AVCaptureOutput"));
    }

    #[test]
    fn capture_photo_and_capture_photo_output_readiness_coordinator_hold_real_values() {
        let mut subject = AVCapturePhoto::new();
        assert!(!subject.is_constant_color_fallback_photo());
        assert_eq!(subject.depth_data(), 0);
        assert_eq!(subject.camera_calibration_data(), 0);
        subject.set_constant_color_fallback_photo(true);
        assert!(subject.is_constant_color_fallback_photo());
        subject.set_depth_data(11);
        assert_eq!(subject.depth_data(), 11);
        subject.set_camera_calibration_data(21);
        assert_eq!(subject.camera_calibration_data(), 21);
        subject.set_constant_color_fallback_photo(false);
        assert!(!subject.is_constant_color_fallback_photo());
        subject.set_depth_data(0);
        assert_eq!(subject.depth_data(), 0);
        subject.set_camera_calibration_data(0);
        assert_eq!(subject.camera_calibration_data(), 0);
        assert!(subject.description().contains("AVCapturePhoto"));
        let mut other = AVCapturePhotoOutputReadinessCoordinator::new();
        assert!(!other.tracking());
        assert_eq!(other.delegate(), 0);
        assert_eq!(other.capture_readiness(), 0);
        other.set_tracking(true);
        assert!(other.tracking());
        other.set_delegate(31);
        assert_eq!(other.delegate(), 31);
        other.set_capture_readiness(41);
        assert_eq!(other.capture_readiness(), 41);
        other.set_tracking(false);
        assert!(!other.tracking());
        other.set_delegate(0);
        assert_eq!(other.delegate(), 0);
        other.set_capture_readiness(0);
        assert_eq!(other.capture_readiness(), 0);
        assert!(other.description().contains("AVCapturePhotoOutputReadinessCoordinator"));
    }

    #[test]
    fn capture_photo_settings_and_capture_reaction_effect_state_hold_real_values() {
        let mut subject = AVCapturePhotoSettings::new();
        assert!(!subject.depth_data_delivery_enabled());
        assert!(!subject.camera_calibration_data_delivery_enabled());
        assert_eq!(subject.embedded_thumbnail_photo_format(), 0);
        subject.set_depth_data_delivery_enabled(true);
        assert!(subject.depth_data_delivery_enabled());
        subject.set_camera_calibration_data_delivery_enabled(true);
        assert!(subject.camera_calibration_data_delivery_enabled());
        subject.set_embedded_thumbnail_photo_format(11);
        assert_eq!(subject.embedded_thumbnail_photo_format(), 11);
        subject.set_depth_data_delivery_enabled(false);
        assert!(!subject.depth_data_delivery_enabled());
        subject.set_camera_calibration_data_delivery_enabled(false);
        assert!(!subject.camera_calibration_data_delivery_enabled());
        subject.set_embedded_thumbnail_photo_format(0);
        assert_eq!(subject.embedded_thumbnail_photo_format(), 0);
        assert!(subject.description().contains("AVCapturePhotoSettings"));
        let mut other = AVCaptureReactionEffectState::new();
        assert_eq!(other.reaction_type(), 0);
        assert_eq!(other.start_time(), 0);
        assert_eq!(other.end_time(), 0);
        other.set_reaction_type(21);
        assert_eq!(other.reaction_type(), 21);
        other.set_start_time(31);
        assert_eq!(other.start_time(), 31);
        other.set_end_time(41);
        assert_eq!(other.end_time(), 41);
        other.set_reaction_type(0);
        assert_eq!(other.reaction_type(), 0);
        other.set_start_time(0);
        assert_eq!(other.start_time(), 0);
        other.set_end_time(0);
        assert_eq!(other.end_time(), 0);
        assert!(other.description().contains("AVCaptureReactionEffectState"));
    }
    #[test]
    fn capture_resolved_photo_settings_and_capture_session_hold_real_values() {
        let mut subject = AVCaptureResolvedPhotoSettings::new();
        assert!(!subject.flash_enabled());
        assert_eq!(subject.expected_photo_count(), 0);
        assert_eq!(subject.unique_id(), 0);
        subject.set_flash_enabled(true);
        assert!(subject.flash_enabled());
        subject.set_expected_photo_count(11);
        assert_eq!(subject.expected_photo_count(), 11);
        subject.set_unique_id(21);
        assert_eq!(subject.unique_id(), 21);
        subject.set_flash_enabled(false);
        assert!(!subject.flash_enabled());
        subject.set_expected_photo_count(0);
        assert_eq!(subject.expected_photo_count(), 0);
        subject.set_unique_id(0);
        assert_eq!(subject.unique_id(), 0);
        assert!(subject.description().contains("AVCaptureResolvedPhotoSettings"));
        let mut other = AVCaptureSession::new();
        assert!(!other.automatically_configures_application_audio_session());
        assert_eq!(other.session_preset_handle(), 0);
        assert_eq!(other.connections_handle(), 0);
        other.set_automatically_configures_application_audio_session(true);
        assert!(other.automatically_configures_application_audio_session());
        other.set_session_preset_handle(31);
        assert_eq!(other.session_preset_handle(), 31);
        other.set_connections_handle(41);
        assert_eq!(other.connections_handle(), 41);
        other.set_automatically_configures_application_audio_session(false);
        assert!(!other.automatically_configures_application_audio_session());
        other.set_session_preset_handle(0);
        assert_eq!(other.session_preset_handle(), 0);
        other.set_connections_handle(0);
        assert_eq!(other.connections_handle(), 0);
        assert!(other.description().contains("AVCaptureSession"));
    }
    #[test]
    fn capture_smart_framing_monitor_and_capture_spatial_audio_metadata_sample_generator_hold_real_values() {
        let mut subject = AVCaptureSmartFramingMonitor::new();
        assert!(!subject.monitoring());
        assert_eq!(subject.enabled_framings(), 0);
        assert_eq!(subject.recommended_framing(), 0);
        subject.set_monitoring(true);
        assert!(subject.monitoring());
        subject.set_enabled_framings(11);
        assert_eq!(subject.enabled_framings(), 11);
        subject.set_recommended_framing(21);
        assert_eq!(subject.recommended_framing(), 21);
        subject.set_monitoring(false);
        assert!(!subject.monitoring());
        subject.set_enabled_framings(0);
        assert_eq!(subject.enabled_framings(), 0);
        subject.set_recommended_framing(0);
        assert_eq!(subject.recommended_framing(), 0);
        assert!(subject.description().contains("AVCaptureSmartFramingMonitor"));
        let mut other = AVCaptureSpatialAudioMetadataSampleGenerator::new();
        assert_eq!(other.timed_metadata_sample_buffer_format_description(), 0);
        assert_eq!(other.sample_count(), 0);
        assert_eq!(other.reset_count(), 0);
        other.set_timed_metadata_sample_buffer_format_description(31);
        assert_eq!(other.timed_metadata_sample_buffer_format_description(), 31);
        other.set_sample_count(41);
        assert_eq!(other.sample_count(), 41);
        other.set_reset_count(51);
        assert_eq!(other.reset_count(), 51);
        other.set_timed_metadata_sample_buffer_format_description(0);
        assert_eq!(other.timed_metadata_sample_buffer_format_description(), 0);
        other.set_sample_count(0);
        assert_eq!(other.sample_count(), 0);
        other.set_reset_count(0);
        assert_eq!(other.reset_count(), 0);
        assert!(other.description().contains("AVCaptureSpatialAudioMetadataSampleGenerator"));
    }
    #[test]
    fn capture_synchronized_data_and_capture_synchronized_data_collection_hold_real_values() {
        let mut subject = AVCaptureSynchronizedData::new();
        assert_eq!(subject.timestamp(), 0);
        assert_eq!(subject.capture_output(), 0);
        assert!(!subject.dropped());
        subject.set_timestamp(11);
        assert_eq!(subject.timestamp(), 11);
        subject.set_capture_output(21);
        assert_eq!(subject.capture_output(), 21);
        subject.set_dropped(true);
        assert!(subject.dropped());
        subject.set_timestamp(0);
        assert_eq!(subject.timestamp(), 0);
        subject.set_capture_output(0);
        assert_eq!(subject.capture_output(), 0);
        subject.set_dropped(false);
        assert!(!subject.dropped());
        assert!(subject.description().contains("AVCaptureSynchronizedData"));
        let mut other = AVCaptureSynchronizedDataCollection::new();
        assert_eq!(other.count(), 0);
        assert_eq!(other.items(), 0);
        assert_eq!(other.synchronized_data(), 0);
        other.set_count(31);
        assert_eq!(other.count(), 31);
        other.set_items(41);
        assert_eq!(other.items(), 41);
        other.set_synchronized_data(51);
        assert_eq!(other.synchronized_data(), 51);
        other.set_count(0);
        assert_eq!(other.count(), 0);
        other.set_items(0);
        assert_eq!(other.items(), 0);
        other.set_synchronized_data(0);
        assert_eq!(other.synchronized_data(), 0);
        assert!(other.description().contains("AVCaptureSynchronizedDataCollection"));
    }
    #[test]
    fn capture_system_pressure_state_and_capture_timecode_generator_hold_real_values() {
        let mut subject = AVCaptureSystemPressureState::new();
        assert_eq!(subject.level(), 0);
        assert_eq!(subject.factors(), 0);
        assert!(!subject.throttled());
        subject.set_level(11);
        assert_eq!(subject.level(), 11);
        subject.set_factors(21);
        assert_eq!(subject.factors(), 21);
        subject.set_throttled(true);
        assert!(subject.throttled());
        subject.set_level(0);
        assert_eq!(subject.level(), 0);
        subject.set_factors(0);
        assert_eq!(subject.factors(), 0);
        subject.set_throttled(false);
        assert!(!subject.throttled());
        assert!(subject.description().contains("AVCaptureSystemPressureState"));
        let mut other = AVCaptureTimecodeGenerator::new();
        assert_eq!(other.timecode(), 0);
        assert_eq!(other.delegate(), 0);
        assert!(!other.generating());
        other.set_timecode(31);
        assert_eq!(other.timecode(), 31);
        other.set_delegate(41);
        assert_eq!(other.delegate(), 41);
        other.set_generating(true);
        assert!(other.generating());
        other.set_timecode(0);
        assert_eq!(other.timecode(), 0);
        other.set_delegate(0);
        assert_eq!(other.delegate(), 0);
        other.set_generating(false);
        assert!(!other.generating());
        assert!(other.description().contains("AVCaptureTimecodeGenerator"));
    }
    #[test]
    fn composition_track_format_description_replacement_and_content_key_hold_real_values() {
        let mut subject = AVCompositionTrackFormatDescriptionReplacement::new();
        assert_eq!(subject.source_track_id(), 0);
        assert_eq!(subject.format_description(), 0);
        assert!(!subject.enabled());
        subject.set_source_track_id(11);
        assert_eq!(subject.source_track_id(), 11);
        subject.set_format_description(21);
        assert_eq!(subject.format_description(), 21);
        subject.set_enabled(true);
        assert!(subject.enabled());
        subject.set_source_track_id(0);
        assert_eq!(subject.source_track_id(), 0);
        subject.set_format_description(0);
        assert_eq!(subject.format_description(), 0);
        subject.set_enabled(false);
        assert!(!subject.enabled());
        assert!(subject.description().contains("AVCompositionTrackFormatDescriptionReplacement"));
        let mut other = AVContentKey::new();
        assert_eq!(other.identifier(), 0);
        assert_eq!(other.key_data(), 0);
        assert!(!other.persistent());
        other.set_identifier(31);
        assert_eq!(other.identifier(), 31);
        other.set_key_data(41);
        assert_eq!(other.key_data(), 41);
        other.set_persistent(true);
        assert!(other.persistent());
        other.set_identifier(0);
        assert_eq!(other.identifier(), 0);
        other.set_key_data(0);
        assert_eq!(other.key_data(), 0);
        other.set_persistent(false);
        assert!(!other.persistent());
        assert!(other.description().contains("AVContentKey"));
    }
    #[test]
    fn content_key_request_and_content_key_response_hold_real_values() {
        let mut subject = AVContentKeyRequest::new();
        assert_eq!(subject.identifier(), 0);
        assert_eq!(subject.request_data(), 0);
        assert!(!subject.renewing());
        subject.set_identifier(11);
        assert_eq!(subject.identifier(), 11);
        subject.set_request_data(21);
        assert_eq!(subject.request_data(), 21);
        subject.set_renewing(true);
        assert!(subject.renewing());
        subject.set_identifier(0);
        assert_eq!(subject.identifier(), 0);
        subject.set_request_data(0);
        assert_eq!(subject.request_data(), 0);
        subject.set_renewing(false);
        assert!(!subject.renewing());
        assert!(subject.description().contains("AVContentKeyRequest"));
        let mut other = AVContentKeyResponse::new();
        assert_eq!(other.response_data(), 0);
        assert_eq!(other.renewal_date(), 0);
        assert!(!other.persistent());
        other.set_response_data(31);
        assert_eq!(other.response_data(), 31);
        other.set_renewal_date(41);
        assert_eq!(other.renewal_date(), 41);
        other.set_persistent(true);
        assert!(other.persistent());
        other.set_response_data(0);
        assert_eq!(other.response_data(), 0);
        other.set_renewal_date(0);
        assert_eq!(other.renewal_date(), 0);
        other.set_persistent(false);
        assert!(!other.persistent());
        assert!(other.description().contains("AVContentKeyResponse"));
    }
    #[test]
    fn content_key_session_and_content_key_specifier_hold_real_values() {
        let mut subject = AVContentKeySession::new();
        assert_eq!(subject.identifier(), 0);
        assert_eq!(subject.delegate(), 0);
        assert!(!subject.active());
        subject.set_identifier(11);
        assert_eq!(subject.identifier(), 11);
        subject.set_delegate(21);
        assert_eq!(subject.delegate(), 21);
        subject.set_active(true);
        assert!(subject.active());
        subject.set_identifier(0);
        assert_eq!(subject.identifier(), 0);
        subject.set_delegate(0);
        assert_eq!(subject.delegate(), 0);
        subject.set_active(false);
        assert!(!subject.active());
        assert!(subject.description().contains("AVContentKeySession"));
        let mut other = AVContentKeySpecifier::new();
        assert_eq!(other.identifier(), 0);
        assert_eq!(other.key_system(), 0);
        assert!(!other.persistent());
        other.set_identifier(31);
        assert_eq!(other.identifier(), 31);
        other.set_key_system(41);
        assert_eq!(other.key_system(), 41);
        other.set_persistent(true);
        assert!(other.persistent());
        other.set_identifier(0);
        assert_eq!(other.identifier(), 0);
        other.set_key_system(0);
        assert_eq!(other.key_system(), 0);
        other.set_persistent(false);
        assert!(!other.persistent());
        assert!(other.description().contains("AVContentKeySpecifier"));
    }
    #[test]
    fn continuity_device_and_coordinated_playback_participant_hold_real_values() {
        let mut subject = AVContinuityDevice::new();
        assert_eq!(subject.connection_id(), 0);
        assert!(!subject.is_connected());
        assert_eq!(subject.video_devices(), 0);
        subject.set_connection_id(11);
        assert_eq!(subject.connection_id(), 11);
        subject.set_is_connected(true);
        assert!(subject.is_connected());
        subject.set_video_devices(21);
        assert_eq!(subject.video_devices(), 21);
        subject.set_connection_id(0);
        assert_eq!(subject.connection_id(), 0);
        subject.set_is_connected(false);
        assert!(!subject.is_connected());
        subject.set_video_devices(0);
        assert_eq!(subject.video_devices(), 0);
        assert!(subject.description().contains("AVContinuityDevice"));
        let mut other = AVCoordinatedPlaybackParticipant::new();
        assert_eq!(other.identifier(), 0);
        assert!(!other.ready_to_play());
        assert_eq!(other.suspension_reasons(), 0);
        other.set_identifier(31);
        assert_eq!(other.identifier(), 31);
        other.set_ready_to_play(true);
        assert!(other.ready_to_play());
        other.set_suspension_reasons(41);
        assert_eq!(other.suspension_reasons(), 41);
        other.set_identifier(0);
        assert_eq!(other.identifier(), 0);
        other.set_ready_to_play(false);
        assert!(!other.ready_to_play());
        other.set_suspension_reasons(0);
        assert_eq!(other.suspension_reasons(), 0);
        assert!(other.description().contains("AVCoordinatedPlaybackParticipant"));
    }
    #[test]
    fn coordinated_playback_suspension_and_custom_media_selection_scheme_hold_real_values() {
        let mut subject = AVCoordinatedPlaybackSuspension::new();
        assert_eq!(subject.begin_date(), 0);
        assert!(!subject.ended());
        assert_eq!(subject.reason(), 0);
        subject.set_begin_date(11);
        assert_eq!(subject.begin_date(), 11);
        subject.set_ended(true);
        assert!(subject.ended());
        subject.set_reason(21);
        assert_eq!(subject.reason(), 21);
        subject.set_begin_date(0);
        assert_eq!(subject.begin_date(), 0);
        subject.set_ended(false);
        assert!(!subject.ended());
        subject.set_reason(0);
        assert_eq!(subject.reason(), 0);
        assert!(subject.description().contains("AVCoordinatedPlaybackSuspension"));
        let mut other = AVCustomMediaSelectionScheme::new();
        assert_eq!(other.available_languages(), 0);
        assert!(!other.should_offer_language_selection());
        assert_eq!(other.selectors(), 0);
        other.set_available_languages(31);
        assert_eq!(other.available_languages(), 31);
        other.set_should_offer_language_selection(true);
        assert!(other.should_offer_language_selection());
        other.set_selectors(41);
        assert_eq!(other.selectors(), 41);
        other.set_available_languages(0);
        assert_eq!(other.available_languages(), 0);
        other.set_should_offer_language_selection(false);
        assert!(!other.should_offer_language_selection());
        other.set_selectors(0);
        assert_eq!(other.selectors(), 0);
        assert!(other.description().contains("AVCustomMediaSelectionScheme"));
    }
    #[test]
    fn delegating_playback_coordinator_playback_control_command_and_depth_data_hold_real_values() {
        let mut subject = AVDelegatingPlaybackCoordinatorPlaybackControlCommand::new();
        assert_eq!(subject.expected_current_item_identifier(), 0);
        assert_eq!(subject.originator(), 0);
        subject.set_expected_current_item_identifier(11);
        assert_eq!(subject.expected_current_item_identifier(), 11);
        subject.set_originator(21);
        assert_eq!(subject.originator(), 21);
        subject.set_expected_current_item_identifier(0);
        assert_eq!(subject.expected_current_item_identifier(), 0);
        subject.set_originator(0);
        assert_eq!(subject.originator(), 0);
        assert!(subject.description().contains("AVDelegatingPlaybackCoordinatorPlaybackControlCommand"));
        let mut other = AVDepthData::new();
        assert_eq!(other.available_depth_data_types(), 0);
        assert!(!other.is_depth_data_filtered());
        assert_eq!(other.camera_calibration_data(), 0);
        other.set_available_depth_data_types(31);
        assert_eq!(other.available_depth_data_types(), 31);
        other.set_depth_data_filtered(true);
        assert!(other.is_depth_data_filtered());
        other.set_camera_calibration_data(41);
        assert_eq!(other.camera_calibration_data(), 41);
        other.set_available_depth_data_types(0);
        assert_eq!(other.available_depth_data_types(), 0);
        other.set_depth_data_filtered(false);
        assert!(!other.is_depth_data_filtered());
        other.set_camera_calibration_data(0);
        assert_eq!(other.camera_calibration_data(), 0);
        assert!(other.description().contains("AVDepthData"));
    }
    #[test]
    fn display_criteria_and_external_storage_device_hold_real_values() {
        let mut subject = AVDisplayCriteria::new();
        assert_eq!(subject.refresh_rate(), 0.0);
        assert_eq!(subject.format_description(), 0);
        subject.set_refresh_rate(59.94);
        assert_eq!(subject.refresh_rate(), 59.94);
        subject.set_format_description(21);
        assert_eq!(subject.format_description(), 21);
        subject.set_refresh_rate(0.0);
        assert_eq!(subject.refresh_rate(), 0.0);
        subject.set_format_description(0);
        assert_eq!(subject.format_description(), 0);
        assert!(subject.description().contains("AVDisplayCriteria"));
        let mut other = AVExternalStorageDevice::new();
        assert_eq!(other.display_name(), 0);
        assert!(!other.is_connected());
        assert_eq!(other.uuid(), 0);
        other.set_display_name(31);
        assert_eq!(other.display_name(), 31);
        other.set_connected(true);
        assert!(other.is_connected());
        other.set_uuid(41);
        assert_eq!(other.uuid(), 41);
        other.set_display_name(0);
        assert_eq!(other.display_name(), 0);
        other.set_connected(false);
        assert!(!other.is_connected());
        other.set_uuid(0);
        assert_eq!(other.uuid(), 0);
        assert!(other.description().contains("AVExternalStorageDevice"));
    }
    #[test]
    fn external_storage_device_discovery_session_and_external_sync_device_hold_real_values() {
        let mut subject = AVExternalStorageDeviceDiscoverySession::new();
        assert_eq!(subject.external_storage_devices(), 0);
        assert!(!subject.is_supported());
        assert_eq!(subject.shared(), 0);
        subject.set_external_storage_devices(11);
        assert_eq!(subject.external_storage_devices(), 11);
        subject.set_supported(true);
        assert!(subject.is_supported());
        subject.set_shared(21);
        assert_eq!(subject.shared(), 21);
        subject.set_external_storage_devices(0);
        assert_eq!(subject.external_storage_devices(), 0);
        subject.set_supported(false);
        assert!(!subject.is_supported());
        subject.set_shared(0);
        assert_eq!(subject.shared(), 0);
        assert!(subject.description().contains("AVExternalStorageDeviceDiscoverySession"));
        let mut other = AVExternalSyncDevice::new();
        assert_eq!(other.uuid(), 0);
        assert_eq!(other.vendor_id(), 0);
        assert_eq!(other.status(), 0);
        other.set_uuid(31);
        assert_eq!(other.uuid(), 31);
        other.set_vendor_id(41);
        assert_eq!(other.vendor_id(), 41);
        other.set_status(2);
        assert_eq!(other.status(), 2);
        other.set_uuid(0);
        assert_eq!(other.uuid(), 0);
        other.set_vendor_id(0);
        assert_eq!(other.vendor_id(), 0);
        other.set_status(0);
        assert_eq!(other.status(), 0);
        assert!(other.description().contains("AVExternalSyncDevice"));
    }
    #[test]
    fn fragmented_asset_minder_and_frame_rate_range_hold_real_values() {
        let mut subject = AVFragmentedAssetMinder::new();
        assert_eq!(subject.assets(), 0);
        assert_eq!(subject.minding_interval(), 0.0);
        subject.set_assets(11);
        assert_eq!(subject.assets(), 11);
        subject.set_minding_interval(2.5);
        assert_eq!(subject.minding_interval(), 2.5);
        subject.set_assets(0);
        assert_eq!(subject.assets(), 0);
        subject.set_minding_interval(0.0);
        assert_eq!(subject.minding_interval(), 0.0);
        assert!(subject.description().contains("AVFragmentedAssetMinder"));
        let mut other = AVFrameRateRange::new();
        assert_eq!(other.min_frame_rate(), 0.0);
        assert_eq!(other.max_frame_rate(), 0.0);
        other.set_min_frame_rate(24.0);
        assert_eq!(other.min_frame_rate(), 24.0);
        other.set_max_frame_rate(60.0);
        assert_eq!(other.max_frame_rate(), 60.0);
        other.set_min_frame_rate(0.0);
        assert_eq!(other.min_frame_rate(), 0.0);
        other.set_max_frame_rate(0.0);
        assert_eq!(other.max_frame_rate(), 0.0);
        assert!(other.description().contains("AVFrameRateRange"));
    }
    #[test]
    fn media_data_storage_and_media_extension_properties_hold_real_values() {
        let mut subject = AVMediaDataStorage::new();
        assert_eq!(subject.url(), 0);
        assert_eq!(subject.options(), 0);
        subject.set_url(11);
        assert_eq!(subject.url(), 11);
        subject.set_options(22);
        assert_eq!(subject.options(), 22);
        subject.set_url(0);
        assert_eq!(subject.url(), 0);
        subject.set_options(0);
        assert_eq!(subject.options(), 0);
        assert!(subject.description().contains("AVMediaDataStorage"));
        let mut other = AVMediaExtensionProperties::new();
        assert_eq!(other.containing_bundle_name(), 0);
        assert_eq!(other.containing_bundle_url(), 0);
        assert_eq!(other.extension_identifier(), 0);
        assert_eq!(other.extension_name(), 0);
        assert_eq!(other.extension_url(), 0);
        other.set_containing_bundle_name(11);
        assert_eq!(other.containing_bundle_name(), 11);
        other.set_containing_bundle_url(22);
        assert_eq!(other.containing_bundle_url(), 22);
        other.set_extension_identifier(33);
        assert_eq!(other.extension_identifier(), 33);
        other.set_extension_name(44);
        assert_eq!(other.extension_name(), 44);
        other.set_extension_url(55);
        assert_eq!(other.extension_url(), 55);
        other.set_containing_bundle_name(0);
        assert_eq!(other.containing_bundle_name(), 0);
        other.set_containing_bundle_url(0);
        assert_eq!(other.containing_bundle_url(), 0);
        other.set_extension_identifier(0);
        assert_eq!(other.extension_identifier(), 0);
        other.set_extension_name(0);
        assert_eq!(other.extension_name(), 0);
        other.set_extension_url(0);
        assert_eq!(other.extension_url(), 0);
        assert!(other.description().contains("AVMediaExtensionProperties"));
    }
    #[test]
    fn media_presentation_selector_and_media_presentation_setting_hold_real_values() {
        let mut subject = AVMediaPresentationSelector::new();
        assert_eq!(subject.identifier(), 0);
        assert_eq!(subject.settings(), 0);
        assert_eq!(subject.display_name_for_locale_identifier(99), 0);
        subject.set_identifier(11);
        assert_eq!(subject.identifier(), 11);
        subject.set_settings(22);
        assert_eq!(subject.settings(), 22);
        subject.set_display_name(33);
        assert_eq!(subject.display_name_for_locale_identifier(99), 33);
        subject.set_identifier(0);
        assert_eq!(subject.identifier(), 0);
        subject.set_settings(0);
        assert_eq!(subject.settings(), 0);
        subject.set_display_name(0);
        assert_eq!(subject.display_name_for_locale_identifier(99), 0);
        assert!(subject.description().contains("AVMediaPresentationSelector"));
        let mut other = AVMediaPresentationSetting::new();
        assert_eq!(other.media_characteristic(), 0);
        assert_eq!(other.display_name_for_locale_identifier(99), 0);
        other.set_media_characteristic(11);
        assert_eq!(other.media_characteristic(), 11);
        other.set_display_name(22);
        assert_eq!(other.display_name_for_locale_identifier(99), 22);
        other.set_media_characteristic(0);
        assert_eq!(other.media_characteristic(), 0);
        other.set_display_name(0);
        assert_eq!(other.display_name_for_locale_identifier(99), 0);
        assert!(other.description().contains("AVMediaPresentationSetting"));
    }
    #[test]
    fn media_selection_and_media_selection_group_hold_real_values() {
        let mut subject = AVMediaSelection::new();
        assert_eq!(subject.asset(), 0);
        assert_eq!(subject.selected_media_option_in(99), 0);
        subject.set_asset(11);
        assert_eq!(subject.asset(), 11);
        subject.set_selected_media_option(22);
        assert_eq!(subject.selected_media_option_in(99), 22);
        subject.set_asset(0);
        assert_eq!(subject.asset(), 0);
        subject.set_selected_media_option(0);
        assert_eq!(subject.selected_media_option_in(99), 0);
        assert!(subject.description().contains("AVMediaSelection"));
        let mut other = AVMediaSelectionGroup::new();
        assert_eq!(other.options(), 0);
        assert_eq!(other.default_option(), 0);
        assert!(!other.allows_empty_selection());
        other.set_options(11);
        assert_eq!(other.options(), 11);
        other.set_default_option(22);
        assert_eq!(other.default_option(), 22);
        other.set_allows_empty_selection(true);
        assert!(other.allows_empty_selection());
        other.set_options(0);
        assert_eq!(other.options(), 0);
        other.set_default_option(0);
        assert_eq!(other.default_option(), 0);
        other.set_allows_empty_selection(false);
        assert!(!other.allows_empty_selection());
        assert!(other.description().contains("AVMediaSelectionGroup"));
    }
    #[test]
    fn media_selection_option_and_metadata_group_hold_real_values() {
        let mut subject = AVMediaSelectionOption::new();
        assert_eq!(subject.display_name(), 0);
        assert_eq!(subject.media_type(), 0);
        assert!(!subject.playable());
        subject.set_display_name(11);
        assert_eq!(subject.display_name(), 11);
        subject.set_media_type(22);
        assert_eq!(subject.media_type(), 22);
        subject.set_playable(true);
        assert!(subject.playable());
        subject.set_display_name(0);
        assert_eq!(subject.display_name(), 0);
        subject.set_media_type(0);
        assert_eq!(subject.media_type(), 0);
        subject.set_playable(false);
        assert!(!subject.playable());
        assert!(subject.description().contains("AVMediaSelectionOption"));
        let mut other = AVMetadataGroup::new();
        assert_eq!(other.classifying_label(), 0);
        assert_eq!(other.items(), 0);
        assert_eq!(other.unique_id(), 0);
        other.set_classifying_label(11);
        assert_eq!(other.classifying_label(), 11);
        other.set_items(22);
        assert_eq!(other.items(), 22);
        other.set_unique_id(33);
        assert_eq!(other.unique_id(), 33);
        other.set_classifying_label(0);
        assert_eq!(other.classifying_label(), 0);
        other.set_items(0);
        assert_eq!(other.items(), 0);
        other.set_unique_id(0);
        assert_eq!(other.unique_id(), 0);
        assert!(other.description().contains("AVMetadataGroup"));
    }
    #[test]
    fn metadata_item_and_metadata_item_filter_hold_real_values() {
        let mut subject = AVMetadataItem::new();
        assert_eq!(subject.identifier(), 0);
        assert_eq!(subject.key_space(), 0);
        assert_eq!(subject.value(), 0);
        subject.set_identifier(11);
        assert_eq!(subject.identifier(), 11);
        subject.set_key_space(22);
        assert_eq!(subject.key_space(), 22);
        subject.set_value(33);
        assert_eq!(subject.value(), 33);
        subject.set_identifier(0);
        assert_eq!(subject.identifier(), 0);
        subject.set_key_space(0);
        assert_eq!(subject.key_space(), 0);
        subject.set_value(0);
        assert_eq!(subject.value(), 0);
        assert!(subject.description().contains("AVMetadataItem"));
        let mut other = AVMetadataItemFilter::new();
        assert!(!other.for_sharing());
        other.set_for_sharing(true);
        assert!(other.for_sharing());
        other.set_for_sharing(false);
        assert!(!other.for_sharing());
        assert!(other.description().contains("AVMetadataItemFilter"));
    }
    #[test]
    fn metadata_item_value_request_and_metadata_object_hold_real_values() {
        let mut subject = AVMetadataItemValueRequest::new();
        assert_eq!(subject.metadata_item(), 0);
        assert_eq!(subject.value(), 0);
        assert_eq!(subject.error(), 0);
        subject.set_metadata_item(11);
        assert_eq!(subject.metadata_item(), 11);
        subject.set_value(22);
        assert_eq!(subject.value(), 22);
        subject.set_error(33);
        assert_eq!(subject.error(), 33);
        subject.set_metadata_item(0);
        assert_eq!(subject.metadata_item(), 0);
        subject.set_value(0);
        assert_eq!(subject.value(), 0);
        subject.set_error(0);
        assert_eq!(subject.error(), 0);
        assert!(subject.description().contains("AVMetadataItemValueRequest"));
        let mut other = AVMetadataObject::new();
        assert_eq!(other.type_(), 0);
        assert_eq!(other.duration(), 0);
        assert_eq!(other.time(), 0);
        other.set_type_(11);
        assert_eq!(other.type_(), 11);
        other.set_duration(22);
        assert_eq!(other.duration(), 22);
        other.set_time(33);
        assert_eq!(other.time(), 33);
        other.set_type_(0);
        assert_eq!(other.type_(), 0);
        other.set_duration(0);
        assert_eq!(other.duration(), 0);
        other.set_time(0);
        assert_eq!(other.time(), 0);
        assert!(other.description().contains("AVMetadataObject"));
    }
    #[test]
    fn metric_event_and_metric_event_stream_hold_real_values() {
        let mut subject = AVMetricEvent::new();
        assert_eq!(subject.date(), 0);
        assert_eq!(subject.media_time(), 0);
        assert_eq!(subject.session_id(), 0);
        subject.set_date(11);
        assert_eq!(subject.date(), 11);
        subject.set_media_time(22);
        assert_eq!(subject.media_time(), 22);
        subject.set_session_id(33);
        assert_eq!(subject.session_id(), 33);
        subject.set_date(0);
        assert_eq!(subject.date(), 0);
        subject.set_media_time(0);
        assert_eq!(subject.media_time(), 0);
        subject.set_session_id(0);
        assert_eq!(subject.session_id(), 0);
        assert!(subject.description().contains("AVMetricEvent"));
        let mut other = AVMetricEventStream::new();
        assert_eq!(other.publisher(), 0);
        assert_eq!(other.subscriber(), 0);
        assert_eq!(other.queue(), 0);
        other.set_publisher(11);
        assert_eq!(other.publisher(), 11);
        other.set_subscriber(22);
        assert_eq!(other.subscriber(), 22);
        other.set_queue(33);
        assert_eq!(other.queue(), 33);
        other.set_publisher(0);
        assert_eq!(other.publisher(), 0);
        other.set_subscriber(0);
        assert_eq!(other.subscriber(), 0);
        other.set_queue(0);
        assert_eq!(other.queue(), 0);
        assert!(other.description().contains("AVMetricEventStream"));
    }
    #[test]
    fn metric_media_rendition_and_output_settings_assistant_hold_real_values() {
        let mut subject = AVMetricMediaRendition::new();
        assert_eq!(subject.stable_id(), 0);
        assert_eq!(subject.url(), 0);
        subject.set_stable_id(11);
        assert_eq!(subject.stable_id(), 11);
        subject.set_url(22);
        assert_eq!(subject.url(), 22);
        subject.set_stable_id(0);
        assert_eq!(subject.stable_id(), 0);
        subject.set_url(0);
        assert_eq!(subject.url(), 0);
        assert!(subject.description().contains("AVMetricMediaRendition"));
        let mut other = AVOutputSettingsAssistant::new();
        assert_eq!(other.preset(), 0);
        assert_eq!(other.audio_settings(), 0);
        assert_eq!(other.video_settings(), 0);
        other.set_preset(11);
        assert_eq!(other.preset(), 11);
        other.set_audio_settings(22);
        assert_eq!(other.audio_settings(), 22);
        other.set_video_settings(33);
        assert_eq!(other.video_settings(), 33);
        other.set_preset(0);
        assert_eq!(other.preset(), 0);
        other.set_audio_settings(0);
        assert_eq!(other.audio_settings(), 0);
        other.set_video_settings(0);
        assert_eq!(other.video_settings(), 0);
        assert!(other.description().contains("AVOutputSettingsAssistant"));
    }
    #[test]
    fn planned_segment_configuration_and_planned_segment_writing_request_hold_real_values() {
        let mut subject = AVPlannedSegmentConfiguration::new();
        assert_eq!(subject.duration(), 0);
        assert_eq!(subject.output_settings(), 0);
        subject.set_duration(11);
        assert_eq!(subject.duration(), 11);
        subject.set_output_settings(22);
        assert_eq!(subject.output_settings(), 22);
        subject.set_duration(0);
        assert_eq!(subject.duration(), 0);
        subject.set_output_settings(0);
        assert_eq!(subject.output_settings(), 0);
        assert!(subject.description().contains("AVPlannedSegmentConfiguration"));
        let mut other = AVPlannedSegmentWritingRequest::new();
        assert_eq!(other.output_url(), 0);
        assert_eq!(other.progress(), 0);
        assert_eq!(other.assembly_track_id(), 0);
        other.set_output_url(11);
        assert_eq!(other.output_url(), 11);
        other.set_progress(22);
        assert_eq!(other.progress(), 22);
        other.set_assembly_track_id(33);
        assert_eq!(other.assembly_track_id(), 33);
        other.set_output_url(0);
        assert_eq!(other.output_url(), 0);
        other.set_progress(0);
        assert_eq!(other.progress(), 0);
        other.set_assembly_track_id(0);
        assert_eq!(other.assembly_track_id(), 0);
        assert!(other.description().contains("AVPlannedSegmentWritingRequest"));
    }
    #[test]
    fn playback_coordination_medium_and_playback_coordinator_hold_real_values() {
        let mut subject = AVPlaybackCoordinationMedium::new();
        assert_eq!(subject.identifier(), 0);
        assert_eq!(subject.participants(), 0);
        subject.set_identifier(11);
        assert_eq!(subject.identifier(), 11);
        subject.set_participants(22);
        assert_eq!(subject.participants(), 22);
        subject.set_identifier(0);
        assert_eq!(subject.identifier(), 0);
        subject.set_participants(0);
        assert_eq!(subject.participants(), 0);
        assert!(subject.description().contains("AVPlaybackCoordinationMedium"));
        let mut other = AVPlaybackCoordinator::new();
        assert_eq!(other.delegate(), 0);
        assert_eq!(other.participants(), 0);
        assert_eq!(other.identifier(), 0);
        other.set_delegate(11);
        assert_eq!(other.delegate(), 11);
        other.set_participants(22);
        assert_eq!(other.participants(), 22);
        other.set_identifier(33);
        assert_eq!(other.identifier(), 33);
        other.set_delegate(0);
        assert_eq!(other.delegate(), 0);
        other.set_participants(0);
        assert_eq!(other.participants(), 0);
        other.set_identifier(0);
        assert_eq!(other.identifier(), 0);
        assert!(other.description().contains("AVPlaybackCoordinator"));
    }
    #[test]
    fn player_interstitial_event_and_player_interstitial_event_monitor_hold_real_values() {
        let mut subject = AVPlayerInterstitialEvent::new();
        assert_eq!(subject.primary_item(), 0);
        assert_eq!(subject.identifier(), 0);
        assert_eq!(subject.template_items(), 0);
        subject.set_primary_item(11);
        assert_eq!(subject.primary_item(), 11);
        subject.set_identifier(22);
        assert_eq!(subject.identifier(), 22);
        subject.set_template_items(33);
        assert_eq!(subject.template_items(), 33);
        subject.set_primary_item(0);
        assert_eq!(subject.primary_item(), 0);
        subject.set_identifier(0);
        assert_eq!(subject.identifier(), 0);
        subject.set_template_items(0);
        assert_eq!(subject.template_items(), 0);
        assert!(subject.description().contains("AVPlayerInterstitialEvent"));
        let mut other = AVPlayerInterstitialEventMonitor::new();
        assert_eq!(other.primary_player(), 0);
        assert_eq!(other.interstitial_player(), 0);
        assert_eq!(other.current_event(), 0);
        other.set_primary_player(11);
        assert_eq!(other.primary_player(), 11);
        other.set_interstitial_player(22);
        assert_eq!(other.interstitial_player(), 22);
        other.set_current_event(33);
        assert_eq!(other.current_event(), 33);
        other.set_primary_player(0);
        assert_eq!(other.primary_player(), 0);
        other.set_interstitial_player(0);
        assert_eq!(other.interstitial_player(), 0);
        other.set_current_event(0);
        assert_eq!(other.current_event(), 0);
        assert!(other.description().contains("AVPlayerInterstitialEventMonitor"));
    }
    #[test]
    fn player_item_access_log_and_player_item_access_log_event_hold_real_values() {
        let mut subject = AVPlayerItemAccessLog::new();
        assert_eq!(subject.events(), 0);
        assert_eq!(subject.extended_log_data(), 0);
        assert_eq!(subject.extended_log_data_string_encoding(), 0);
        subject.set_events(11);
        assert_eq!(subject.events(), 11);
        subject.set_extended_log_data(22);
        assert_eq!(subject.extended_log_data(), 22);
        subject.set_extended_log_data_string_encoding(33);
        assert_eq!(subject.extended_log_data_string_encoding(), 33);
        subject.set_events(0);
        assert_eq!(subject.events(), 0);
        subject.set_extended_log_data(0);
        assert_eq!(subject.extended_log_data(), 0);
        subject.set_extended_log_data_string_encoding(0);
        assert_eq!(subject.extended_log_data_string_encoding(), 0);
        assert!(subject.description().contains("AVPlayerItemAccessLog"));
        let mut other = AVPlayerItemAccessLogEvent::new();
        assert_eq!(other.uri(), 0);
        assert_eq!(other.playback_session_id(), 0);
        assert_eq!(other.server_address(), 0);
        other.set_uri(11);
        assert_eq!(other.uri(), 11);
        other.set_playback_session_id(22);
        assert_eq!(other.playback_session_id(), 22);
        other.set_server_address(33);
        assert_eq!(other.server_address(), 33);
        other.set_uri(0);
        assert_eq!(other.uri(), 0);
        other.set_playback_session_id(0);
        assert_eq!(other.playback_session_id(), 0);
        other.set_server_address(0);
        assert_eq!(other.server_address(), 0);
        assert!(other.description().contains("AVPlayerItemAccessLogEvent"));
    }
    #[test]
    fn player_item_error_log_and_player_item_error_log_event_hold_real_values() {
        let mut subject = AVPlayerItemErrorLog::new();
        assert_eq!(subject.events(), 0);
        assert_eq!(subject.extended_log_data(), 0);
        assert_eq!(subject.extended_log_data_string_encoding(), 0);
        subject.set_events(11);
        assert_eq!(subject.events(), 11);
        subject.set_extended_log_data(22);
        assert_eq!(subject.extended_log_data(), 22);
        subject.set_extended_log_data_string_encoding(33);
        assert_eq!(subject.extended_log_data_string_encoding(), 33);
        subject.set_events(0);
        assert_eq!(subject.events(), 0);
        subject.set_extended_log_data(0);
        assert_eq!(subject.extended_log_data(), 0);
        subject.set_extended_log_data_string_encoding(0);
        assert_eq!(subject.extended_log_data_string_encoding(), 0);
        assert!(subject.description().contains("AVPlayerItemErrorLog"));
        let mut other = AVPlayerItemErrorLogEvent::new();
        assert_eq!(other.uri(), 0);
        assert_eq!(other.error_domain(), 0);
        assert_eq!(other.error_comment(), 0);
        other.set_uri(11);
        assert_eq!(other.uri(), 11);
        other.set_error_domain(22);
        assert_eq!(other.error_domain(), 22);
        other.set_error_comment(33);
        assert_eq!(other.error_comment(), 33);
        other.set_uri(0);
        assert_eq!(other.uri(), 0);
        other.set_error_domain(0);
        assert_eq!(other.error_domain(), 0);
        other.set_error_comment(0);
        assert_eq!(other.error_comment(), 0);
        assert!(other.description().contains("AVPlayerItemErrorLogEvent"));
    }
    #[test]
    fn player_item_integrated_timeline_and_player_item_integrated_timeline_snapshot_hold_real_values() {
        let mut subject = AVPlayerItemIntegratedTimeline::new();
        assert_eq!(subject.current_date(), 0);
        assert_eq!(subject.current_snapshot(), 0);
        assert_eq!(subject.current_time(), 0);
        subject.set_current_date(11);
        assert_eq!(subject.current_date(), 11);
        subject.set_current_snapshot(22);
        assert_eq!(subject.current_snapshot(), 22);
        subject.set_current_time(33);
        assert_eq!(subject.current_time(), 33);
        subject.set_current_date(0);
        assert_eq!(subject.current_date(), 0);
        subject.set_current_snapshot(0);
        assert_eq!(subject.current_snapshot(), 0);
        subject.set_current_time(0);
        assert_eq!(subject.current_time(), 0);
        assert!(subject.description().contains("AVPlayerItemIntegratedTimeline"));
        let mut other = AVPlayerItemIntegratedTimelineSnapshot::new();
        assert_eq!(other.current_date(), 0);
        assert_eq!(other.current_segment(), 0);
        assert_eq!(other.segments(), 0);
        other.set_current_date(11);
        assert_eq!(other.current_date(), 11);
        other.set_current_segment(22);
        assert_eq!(other.current_segment(), 22);
        other.set_segments(33);
        assert_eq!(other.segments(), 33);
        other.set_current_date(0);
        assert_eq!(other.current_date(), 0);
        other.set_current_segment(0);
        assert_eq!(other.current_segment(), 0);
        other.set_segments(0);
        assert_eq!(other.segments(), 0);
        assert!(other.description().contains("AVPlayerItemIntegratedTimelineSnapshot"));
    }
    #[test]
    fn player_item_media_data_collector_and_player_item_output_hold_real_values() {
        let mut subject = AVPlayerItemMediaDataCollector::new();
        assert_eq!(subject.delegate(), 0);
        assert_eq!(subject.identifiers(), 0);
        assert_eq!(subject.queue(), 0);
        subject.set_delegate(11);
        assert_eq!(subject.delegate(), 11);
        subject.set_identifiers(22);
        assert_eq!(subject.identifiers(), 22);
        subject.set_queue(33);
        assert_eq!(subject.queue(), 33);
        subject.set_delegate(0);
        assert_eq!(subject.delegate(), 0);
        subject.set_identifiers(0);
        assert_eq!(subject.identifiers(), 0);
        subject.set_queue(0);
        assert_eq!(subject.queue(), 0);
        assert!(subject.description().contains("AVPlayerItemMediaDataCollector"));
        let mut other = AVPlayerItemOutput::new();
        assert_eq!(other.delegate(), 0);
        assert_eq!(other.queue(), 0);
        assert_eq!(other.suppresses_player_rendering(), 0);
        other.set_delegate(11);
        assert_eq!(other.delegate(), 11);
        other.set_queue(22);
        assert_eq!(other.queue(), 22);
        other.set_suppresses_player_rendering(33);
        assert_eq!(other.suppresses_player_rendering(), 33);
        other.set_delegate(0);
        assert_eq!(other.delegate(), 0);
        other.set_queue(0);
        assert_eq!(other.queue(), 0);
        other.set_suppresses_player_rendering(0);
        assert_eq!(other.suppresses_player_rendering(), 0);
        assert!(other.description().contains("AVPlayerItemOutput"));
    }
    #[test]
    fn player_item_sample_buffer_output_configuration_and_player_item_segment_hold_real_values() {
        let mut subject = AVPlayerItemSampleBufferOutputConfiguration::new();
        assert_eq!(subject.track_ids(), 0);
        assert_eq!(subject.media_type(), 0);
        assert_eq!(subject.queue(), 0);
        subject.set_track_ids(11);
        assert_eq!(subject.track_ids(), 11);
        subject.set_media_type(22);
        assert_eq!(subject.media_type(), 22);
        subject.set_queue(33);
        assert_eq!(subject.queue(), 33);
        subject.set_track_ids(0);
        assert_eq!(subject.track_ids(), 0);
        subject.set_media_type(0);
        assert_eq!(subject.media_type(), 0);
        subject.set_queue(0);
        assert_eq!(subject.queue(), 0);
        assert!(subject.description().contains("AVPlayerItemSampleBufferOutputConfiguration"));
        let mut other = AVPlayerItemSegment::new();
        assert_eq!(other.start_time(), 0);
        assert_eq!(other.duration(), 0);
        assert_eq!(other.identifier(), 0);
        other.set_start_time(11);
        assert_eq!(other.start_time(), 11);
        other.set_duration(22);
        assert_eq!(other.duration(), 22);
        other.set_identifier(33);
        assert_eq!(other.identifier(), 33);
        other.set_start_time(0);
        assert_eq!(other.start_time(), 0);
        other.set_duration(0);
        assert_eq!(other.duration(), 0);
        other.set_identifier(0);
        assert_eq!(other.identifier(), 0);
        assert!(other.description().contains("AVPlayerItemSegment"));
    }
    #[test]
    fn player_item_track_and_player_media_selection_criteria_hold_real_values() {
        let mut subject = AVPlayerItemTrack::new();
        assert_eq!(subject.asset_track(), 0);
        assert_eq!(subject.current_video_frame_rate(), 0);
        assert_eq!(subject.video_field_mode(), 0);
        subject.set_asset_track(11);
        assert_eq!(subject.asset_track(), 11);
        subject.set_current_video_frame_rate(22);
        assert_eq!(subject.current_video_frame_rate(), 22);
        subject.set_video_field_mode(33);
        assert_eq!(subject.video_field_mode(), 33);
        subject.set_asset_track(0);
        assert_eq!(subject.asset_track(), 0);
        subject.set_current_video_frame_rate(0);
        assert_eq!(subject.current_video_frame_rate(), 0);
        subject.set_video_field_mode(0);
        assert_eq!(subject.video_field_mode(), 0);
        assert!(subject.description().contains("AVPlayerItemTrack"));
        let mut other = AVPlayerMediaSelectionCriteria::new();
        assert_eq!(other.preferred_languages(), 0);
        assert_eq!(other.preferred_media_characteristics(), 0);
        assert_eq!(other.principal_media_characteristics(), 0);
        other.set_preferred_languages(11);
        assert_eq!(other.preferred_languages(), 11);
        other.set_preferred_media_characteristics(22);
        assert_eq!(other.preferred_media_characteristics(), 22);
        other.set_principal_media_characteristics(33);
        assert_eq!(other.principal_media_characteristics(), 33);
        other.set_preferred_languages(0);
        assert_eq!(other.preferred_languages(), 0);
        other.set_preferred_media_characteristics(0);
        assert_eq!(other.preferred_media_characteristics(), 0);
        other.set_principal_media_characteristics(0);
        assert_eq!(other.principal_media_characteristics(), 0);
        assert!(other.description().contains("AVPlayerMediaSelectionCriteria"));
    }
    #[test]
    fn player_video_output_and_portrait_effects_matte_hold_real_values() {
        let mut subject = AVPlayerVideoOutput::new();
        assert_eq!(subject.specification(), 0);
        assert_eq!(subject.sample(), 0);
        assert_eq!(subject.tagged_buffers(), 0);
        subject.set_specification(11);
        assert_eq!(subject.specification(), 11);
        subject.set_sample(22);
        assert_eq!(subject.sample(), 22);
        subject.set_tagged_buffers(33);
        assert_eq!(subject.tagged_buffers(), 33);
        subject.set_specification(0);
        assert_eq!(subject.specification(), 0);
        subject.set_sample(0);
        assert_eq!(subject.sample(), 0);
        subject.set_tagged_buffers(0);
        assert_eq!(subject.tagged_buffers(), 0);
        assert!(subject.description().contains("AVPlayerVideoOutput"));
        let mut other = AVPortraitEffectsMatte::new();
        assert_eq!(other.matting_image(), 0);
        assert_eq!(other.pixel_format_type(), 0);
        assert_eq!(other.exif_orientation(), 0);
        other.set_matting_image(11);
        assert_eq!(other.matting_image(), 11);
        other.set_pixel_format_type(22);
        assert_eq!(other.pixel_format_type(), 22);
        other.set_exif_orientation(33);
        assert_eq!(other.exif_orientation(), 33);
        other.set_matting_image(0);
        assert_eq!(other.matting_image(), 0);
        other.set_pixel_format_type(0);
        assert_eq!(other.pixel_format_type(), 0);
        other.set_exif_orientation(0);
        assert_eq!(other.exif_orientation(), 0);
        assert!(other.description().contains("AVPortraitEffectsMatte"));
    }
    #[test]
    fn pro_video_storage_and_rendered_caption_image_hold_real_values() {
        let mut subject = AVProVideoStorage::new();
        assert_eq!(subject.initial_capacity(), 0);
        assert_eq!(subject.remaining_capacity(), 0);
        assert_eq!(subject.busy_reasons(), 0);
        subject.set_initial_capacity(11);
        assert_eq!(subject.initial_capacity(), 11);
        subject.set_remaining_capacity(22);
        assert_eq!(subject.remaining_capacity(), 22);
        subject.set_busy_reasons(33);
        assert_eq!(subject.busy_reasons(), 33);
        subject.set_initial_capacity(0);
        assert_eq!(subject.initial_capacity(), 0);
        subject.set_remaining_capacity(0);
        assert_eq!(subject.remaining_capacity(), 0);
        subject.set_busy_reasons(0);
        assert_eq!(subject.busy_reasons(), 0);
        assert!(subject.description().contains("AVProVideoStorage"));
        let mut other = AVRenderedCaptionImage::new();
        assert_eq!(other.pixel_buffer(), 0);
        assert_eq!(other.position(), 0);
        assert_eq!(other.read_only_pixel_buffer(), 0);
        other.set_pixel_buffer(11);
        assert_eq!(other.pixel_buffer(), 11);
        other.set_position(22);
        assert_eq!(other.position(), 22);
        other.set_read_only_pixel_buffer(33);
        assert_eq!(other.read_only_pixel_buffer(), 33);
        other.set_pixel_buffer(0);
        assert_eq!(other.pixel_buffer(), 0);
        other.set_position(0);
        assert_eq!(other.position(), 0);
        other.set_read_only_pixel_buffer(0);
        assert_eq!(other.read_only_pixel_buffer(), 0);
        assert!(other.description().contains("AVRenderedCaptionImage"));
    }
    #[test]
    fn route_detector_and_sample_buffer_audio_renderer_hold_real_values() {
        let mut subject = AVRouteDetector::new();
        assert_eq!(subject.detects_custom_routes(), 0);
        assert_eq!(subject.route_detection_enabled(), 0);
        assert_eq!(subject.multiple_routes_detected(), 0);
        subject.set_detects_custom_routes(11);
        assert_eq!(subject.detects_custom_routes(), 11);
        subject.set_route_detection_enabled(22);
        assert_eq!(subject.route_detection_enabled(), 22);
        subject.set_multiple_routes_detected(33);
        assert_eq!(subject.multiple_routes_detected(), 33);
        subject.set_detects_custom_routes(0);
        assert_eq!(subject.detects_custom_routes(), 0);
        subject.set_route_detection_enabled(0);
        assert_eq!(subject.route_detection_enabled(), 0);
        subject.set_multiple_routes_detected(0);
        assert_eq!(subject.multiple_routes_detected(), 0);
        assert!(subject.description().contains("AVRouteDetector"));
        let mut other = AVSampleBufferAudioRenderer::new();
        assert_eq!(other.allowed_audio_spatialization_formats(), 0);
        assert_eq!(other.audio_output_device_unique_id(), 0);
        assert_eq!(other.audio_time_pitch_algorithm(), 0);
        other.set_allowed_audio_spatialization_formats(11);
        assert_eq!(other.allowed_audio_spatialization_formats(), 11);
        other.set_audio_output_device_unique_id(22);
        assert_eq!(other.audio_output_device_unique_id(), 22);
        other.set_audio_time_pitch_algorithm(33);
        assert_eq!(other.audio_time_pitch_algorithm(), 33);
        other.set_allowed_audio_spatialization_formats(0);
        assert_eq!(other.allowed_audio_spatialization_formats(), 0);
        other.set_audio_output_device_unique_id(0);
        assert_eq!(other.audio_output_device_unique_id(), 0);
        other.set_audio_time_pitch_algorithm(0);
        assert_eq!(other.audio_time_pitch_algorithm(), 0);
        assert!(other.description().contains("AVSampleBufferAudioRenderer"));
    }
    #[test]
    fn sample_buffer_generator_and_sample_buffer_generator_batch_hold_real_values() {
        let mut subject = AVSampleBufferGenerator::new();
        assert_eq!(subject.asset(), 0);
        assert_eq!(subject.timebase(), 0);
        assert_eq!(subject.batch(), 0);
        subject.set_asset(11);
        assert_eq!(subject.asset(), 11);
        subject.set_timebase(22);
        assert_eq!(subject.timebase(), 22);
        subject.set_batch(33);
        assert_eq!(subject.batch(), 33);
        subject.set_asset(0);
        assert_eq!(subject.asset(), 0);
        subject.set_timebase(0);
        assert_eq!(subject.timebase(), 0);
        subject.set_batch(0);
        assert_eq!(subject.batch(), 0);
        assert!(subject.description().contains("AVSampleBufferGenerator"));
        let mut other = AVSampleBufferGeneratorBatch::new();
        assert_eq!(other.completion_handler(), 0);
        assert_eq!(other.data_ready_completion_handler(), 0);
        assert_eq!(other.cancelled(), 0);
        other.set_completion_handler(11);
        assert_eq!(other.completion_handler(), 11);
        other.set_data_ready_completion_handler(22);
        assert_eq!(other.data_ready_completion_handler(), 22);
        other.set_cancelled(33);
        assert_eq!(other.cancelled(), 33);
        other.set_completion_handler(0);
        assert_eq!(other.completion_handler(), 0);
        other.set_data_ready_completion_handler(0);
        assert_eq!(other.data_ready_completion_handler(), 0);
        other.set_cancelled(0);
        assert_eq!(other.cancelled(), 0);
        assert!(other.description().contains("AVSampleBufferGeneratorBatch"));
    }
    #[test]
    fn sample_buffer_render_synchronizer_and_sample_buffer_request_hold_real_values() {
        let mut subject = AVSampleBufferRenderSynchronizer::new();
        assert_eq!(subject.renderers(), 0);
        assert_eq!(subject.rate(), 0);
        assert_eq!(subject.timebase(), 0);
        subject.set_renderers(11);
        assert_eq!(subject.renderers(), 11);
        subject.set_rate(22);
        assert_eq!(subject.rate(), 22);
        subject.set_timebase(33);
        assert_eq!(subject.timebase(), 33);
        subject.set_renderers(0);
        assert_eq!(subject.renderers(), 0);
        subject.set_rate(0);
        assert_eq!(subject.rate(), 0);
        subject.set_timebase(0);
        assert_eq!(subject.timebase(), 0);
        assert!(subject.description().contains("AVSampleBufferRenderSynchronizer"));
        let mut other = AVSampleBufferRequest::new();
        assert_eq!(other.start_cursor(), 0);
        assert_eq!(other.limit_cursor(), 0);
        assert_eq!(other.max_sample_count(), 0);
        other.set_start_cursor(11);
        assert_eq!(other.start_cursor(), 11);
        other.set_limit_cursor(22);
        assert_eq!(other.limit_cursor(), 22);
        other.set_max_sample_count(33);
        assert_eq!(other.max_sample_count(), 33);
        other.set_start_cursor(0);
        assert_eq!(other.start_cursor(), 0);
        other.set_limit_cursor(0);
        assert_eq!(other.limit_cursor(), 0);
        other.set_max_sample_count(0);
        assert_eq!(other.max_sample_count(), 0);
        assert!(other.description().contains("AVSampleBufferRequest"));
    }
    #[test]
    fn sample_buffer_video_renderer_and_sample_cursor_hold_real_values() {
        let mut subject = AVSampleBufferVideoRenderer::new();
        assert_eq!(subject.displayed_pixel_buffer(), 0);
        assert_eq!(subject.recommended_pixel_buffer_attributes(), 0);
        assert_eq!(subject.presentation_time_expectation(), 0);
        subject.set_displayed_pixel_buffer(11);
        assert_eq!(subject.displayed_pixel_buffer(), 11);
        subject.set_recommended_pixel_buffer_attributes(22);
        assert_eq!(subject.recommended_pixel_buffer_attributes(), 22);
        subject.set_presentation_time_expectation(33);
        assert_eq!(subject.presentation_time_expectation(), 33);
        subject.set_displayed_pixel_buffer(0);
        assert_eq!(subject.displayed_pixel_buffer(), 0);
        subject.set_recommended_pixel_buffer_attributes(0);
        assert_eq!(subject.recommended_pixel_buffer_attributes(), 0);
        subject.set_presentation_time_expectation(0);
        assert_eq!(subject.presentation_time_expectation(), 0);
        assert!(subject.description().contains("AVSampleBufferVideoRenderer"));
        let mut other = AVSampleCursor::new();
        assert_eq!(other.current_chunk_info(), 0);
        assert_eq!(other.current_sample_index_in_chunk(), 0);
        assert_eq!(other.samples_required_for_decoder_refresh(), 0);
        other.set_current_chunk_info(11);
        assert_eq!(other.current_chunk_info(), 11);
        other.set_current_sample_index_in_chunk(22);
        assert_eq!(other.current_sample_index_in_chunk(), 22);
        other.set_samples_required_for_decoder_refresh(33);
        assert_eq!(other.samples_required_for_decoder_refresh(), 33);
        other.set_current_chunk_info(0);
        assert_eq!(other.current_chunk_info(), 0);
        other.set_current_sample_index_in_chunk(0);
        assert_eq!(other.current_sample_index_in_chunk(), 0);
        other.set_samples_required_for_decoder_refresh(0);
        assert_eq!(other.samples_required_for_decoder_refresh(), 0);
        assert!(other.description().contains("AVSampleCursor"));
    }
    #[test]
    fn semantic_segmentation_matte_and_spatial_video_configuration_hold_real_values() {
        let mut subject = AVSemanticSegmentationMatte::new();
        assert_eq!(subject.matte_type(), 0);
        assert_eq!(subject.matting_image(), 0);
        assert_eq!(subject.pixel_format_type(), 0);
        subject.set_matte_type(11);
        assert_eq!(subject.matte_type(), 11);
        subject.set_matting_image(22);
        assert_eq!(subject.matting_image(), 22);
        subject.set_pixel_format_type(33);
        assert_eq!(subject.pixel_format_type(), 33);
        subject.set_matte_type(0);
        assert_eq!(subject.matte_type(), 0);
        subject.set_matting_image(0);
        assert_eq!(subject.matting_image(), 0);
        subject.set_pixel_format_type(0);
        assert_eq!(subject.pixel_format_type(), 0);
        assert!(subject.description().contains("AVSemanticSegmentationMatte"));
        let mut other = AVSpatialVideoConfiguration::new();
        assert_eq!(other.camera_calibration_data_lens_collection(), 0);
        assert_eq!(other.camera_system_baseline(), 0);
        assert_eq!(other.disparity_adjustment(), 0);
        other.set_camera_calibration_data_lens_collection(11);
        assert_eq!(other.camera_calibration_data_lens_collection(), 11);
        other.set_camera_system_baseline(22);
        assert_eq!(other.camera_system_baseline(), 22);
        other.set_disparity_adjustment(33);
        assert_eq!(other.disparity_adjustment(), 33);
        other.set_camera_calibration_data_lens_collection(0);
        assert_eq!(other.camera_calibration_data_lens_collection(), 0);
        other.set_camera_system_baseline(0);
        assert_eq!(other.camera_system_baseline(), 0);
        other.set_disparity_adjustment(0);
        assert_eq!(other.disparity_adjustment(), 0);
        assert!(other.description().contains("AVSpatialVideoConfiguration"));
    }
    #[test]
    fn text_style_rule_and_video_composition_hold_real_values() {
        let mut subject = AVTextStyleRule::new();
        assert_eq!(subject.text_markup_attributes(), 0);
        assert_eq!(subject.text_selector(), 0);
        assert_eq!(subject.property_list(), 0);
        subject.set_text_markup_attributes(11);
        assert_eq!(subject.text_markup_attributes(), 11);
        subject.set_text_selector(22);
        assert_eq!(subject.text_selector(), 22);
        subject.set_property_list(33);
        assert_eq!(subject.property_list(), 33);
        subject.set_text_markup_attributes(0);
        assert_eq!(subject.text_markup_attributes(), 0);
        subject.set_text_selector(0);
        assert_eq!(subject.text_selector(), 0);
        subject.set_property_list(0);
        assert_eq!(subject.property_list(), 0);
        assert!(subject.description().contains("AVTextStyleRule"));
        let mut other = AVVideoComposition::new();
        assert_eq!(other.instructions(), 0);
        assert_eq!(other.animation_tool(), 0);
        assert_eq!(other.color_primaries(), 0);
        other.set_instructions(11);
        assert_eq!(other.instructions(), 11);
        other.set_animation_tool(22);
        assert_eq!(other.animation_tool(), 22);
        other.set_color_primaries(33);
        assert_eq!(other.color_primaries(), 33);
        other.set_instructions(0);
        assert_eq!(other.instructions(), 0);
        other.set_animation_tool(0);
        assert_eq!(other.animation_tool(), 0);
        other.set_color_primaries(0);
        assert_eq!(other.color_primaries(), 0);
        assert!(other.description().contains("AVVideoComposition"));
    }
    #[test]
    fn video_composition_core_animation_tool_and_video_composition_instruction_hold_real_values() {
        let mut subject = AVVideoCompositionCoreAnimationTool::new();
        assert_eq!(subject.animation_layer(), 0);
        assert_eq!(subject.additional_layer(), 0);
        assert_eq!(subject.video_layer(), 0);
        subject.set_animation_layer(11);
        assert_eq!(subject.animation_layer(), 11);
        subject.set_additional_layer(22);
        assert_eq!(subject.additional_layer(), 22);
        subject.set_video_layer(33);
        assert_eq!(subject.video_layer(), 33);
        subject.set_animation_layer(0);
        assert_eq!(subject.animation_layer(), 0);
        subject.set_additional_layer(0);
        assert_eq!(subject.additional_layer(), 0);
        subject.set_video_layer(0);
        assert_eq!(subject.video_layer(), 0);
        assert!(subject.description().contains("AVVideoCompositionCoreAnimationTool"));
        let mut other = AVVideoCompositionInstruction::new();
        assert_eq!(other.time_range(), 0);
        assert_eq!(other.layer_instructions(), 0);
        assert_eq!(other.background_color(), 0);
        other.set_time_range(11);
        assert_eq!(other.time_range(), 11);
        other.set_layer_instructions(22);
        assert_eq!(other.layer_instructions(), 22);
        other.set_background_color(33);
        assert_eq!(other.background_color(), 33);
        other.set_time_range(0);
        assert_eq!(other.time_range(), 0);
        other.set_layer_instructions(0);
        assert_eq!(other.layer_instructions(), 0);
        other.set_background_color(0);
        assert_eq!(other.background_color(), 0);
        assert!(other.description().contains("AVVideoCompositionInstruction"));
    }
    #[test]
    fn video_composition_layer_instruction_and_video_composition_render_context_hold_real_values() {
        let mut subject = AVVideoCompositionLayerInstruction::new();
        assert_eq!(subject.track_id(), 0);
        assert_eq!(subject.opacity_ramp(), 0);
        assert_eq!(subject.transform_ramp(), 0);
        subject.set_track_id(11);
        assert_eq!(subject.track_id(), 11);
        subject.set_opacity_ramp(22);
        assert_eq!(subject.opacity_ramp(), 22);
        subject.set_transform_ramp(33);
        assert_eq!(subject.transform_ramp(), 33);
        subject.set_track_id(0);
        assert_eq!(subject.track_id(), 0);
        subject.set_opacity_ramp(0);
        assert_eq!(subject.opacity_ramp(), 0);
        subject.set_transform_ramp(0);
        assert_eq!(subject.transform_ramp(), 0);
        assert!(subject.description().contains("AVVideoCompositionLayerInstruction"));
        let mut other = AVVideoCompositionRenderContext::new();
        assert_eq!(other.size(), 0);
        assert_eq!(other.render_scale(), 0);
        assert_eq!(other.video_composition(), 0);
        other.set_size(11);
        assert_eq!(other.size(), 11);
        other.set_render_scale(22);
        assert_eq!(other.render_scale(), 22);
        other.set_video_composition(33);
        assert_eq!(other.video_composition(), 33);
        other.set_size(0);
        assert_eq!(other.size(), 0);
        other.set_render_scale(0);
        assert_eq!(other.render_scale(), 0);
        other.set_video_composition(0);
        assert_eq!(other.video_composition(), 0);
        assert!(other.description().contains("AVVideoCompositionRenderContext"));
    }
    #[test]
    fn video_composition_render_hint_and_video_output_specification_hold_real_values() {
        let mut subject = AVVideoCompositionRenderHint::new();
        assert_eq!(subject.start_composition_time(), 0);
        assert_eq!(subject.end_composition_time(), 0);
        subject.set_start_composition_time(11);
        assert_eq!(subject.start_composition_time(), 11);
        subject.set_end_composition_time(22);
        assert_eq!(subject.end_composition_time(), 22);
        subject.set_start_composition_time(0);
        assert_eq!(subject.start_composition_time(), 0);
        subject.set_end_composition_time(0);
        assert_eq!(subject.end_composition_time(), 0);
        assert!(subject.description().contains("AVVideoCompositionRenderHint"));
        let mut other = AVVideoOutputSpecification::new();
        assert_eq!(other.default_output_settings(), 0);
        assert_eq!(other.default_pixel_buffer_attributes(), 0);
        assert_eq!(other.preferred_tag_collections(), 0);
        other.set_default_output_settings(11);
        assert_eq!(other.default_output_settings(), 11);
        other.set_default_pixel_buffer_attributes(22);
        assert_eq!(other.default_pixel_buffer_attributes(), 22);
        other.set_preferred_tag_collections(33);
        assert_eq!(other.preferred_tag_collections(), 33);
        other.set_default_output_settings(0);
        assert_eq!(other.default_output_settings(), 0);
        other.set_default_pixel_buffer_attributes(0);
        assert_eq!(other.default_pixel_buffer_attributes(), 0);
        other.set_preferred_tag_collections(0);
        assert_eq!(other.preferred_tag_collections(), 0);
        assert!(other.description().contains("AVVideoOutputSpecification"));
    }
}
