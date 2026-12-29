//! AVFAudio: audio application state held real as set. No
//! microphone permission is requested and no audio is recorded.

/// An `AVAudioApplication`: record/microphone-injection
/// permission values and input-muted flag held real as set.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioApplication {
    record_permission: i64,
    input_muted: bool,
    microphone_injection_permission: i64,
}

impl AVAudioApplication {
    pub fn new() -> Self { Self::default() }
    pub fn set_record_permission(&mut self, value: i64) { self.record_permission = value; }
    pub fn record_permission(&self) -> i64 { self.record_permission }
    pub fn set_input_muted(&mut self, value: bool) { self.input_muted = value; }
    pub fn input_muted(&self) -> bool { self.input_muted }
    pub fn is_input_muted(&self) -> bool { self.input_muted }
    pub fn set_microphone_injection_permission(&mut self, value: i64) {
        self.microphone_injection_permission = value;
    }
    pub fn microphone_injection_permission(&self) -> i64 {
        self.microphone_injection_permission
    }
    pub fn description(&self) -> String {
        format!("<AVAudioApplication: record_permission={}>", self.record_permission)
    }
}

/// An `AVAudioBuffer`: format, frameCapacity, frameLength held real as set.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioBuffer {
    format: i64,
    frame_capacity: u64,
    frame_length: u64,
}

impl AVAudioBuffer {
    pub fn new() -> Self { Self::default() }
    pub fn set_format(&mut self, value: i64) { self.format = value; }
    pub fn format(&self) -> i64 { self.format }
    pub fn set_frame_capacity(&mut self, value: u64) { self.frame_capacity = value; }
    pub fn frame_capacity(&self) -> u64 { self.frame_capacity }
    pub fn set_frame_length(&mut self, value: u64) { self.frame_length = value; }
    pub fn frame_length(&self) -> u64 { self.frame_length }
    pub fn description(&self) -> String {
        format!("<AVAudioBuffer: format={}>", self.format)
    }
}

/// An `AVAudioChannelLayout`: layoutTag, channelCount, layout held real as set.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioChannelLayout {
    layout_tag: u64,
    channel_count: u64,
    layout: i64,
}

impl AVAudioChannelLayout {
    pub fn new() -> Self { Self::default() }
    pub fn set_layout_tag(&mut self, value: u64) { self.layout_tag = value; }
    pub fn layout_tag(&self) -> u64 { self.layout_tag }
    pub fn set_channel_count(&mut self, value: u64) { self.channel_count = value; }
    pub fn channel_count(&self) -> u64 { self.channel_count }
    pub fn set_layout(&mut self, value: i64) { self.layout = value; }
    pub fn layout(&self) -> i64 { self.layout }
    pub fn description(&self) -> String {
        format!("<AVAudioChannelLayout: layout_tag={}>", self.layout_tag)
    }
}

/// An `AVAudioConnectionPoint`: node, bus held real as set.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioConnectionPoint {
    node: i64,
    bus: i64,
}

impl AVAudioConnectionPoint {
    pub fn new() -> Self { Self::default() }
    pub fn set_node(&mut self, value: i64) { self.node = value; }
    pub fn node(&self) -> i64 { self.node }
    pub fn set_bus(&mut self, value: i64) { self.bus = value; }
    pub fn bus(&self) -> i64 { self.bus }
    pub fn description(&self) -> String {
        format!("<AVAudioConnectionPoint: node={}>", self.node)
    }
}

/// An `AVAudioConverter`: inputFormat, outputFormat, primeMethod held real as set.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioConverter {
    input_format: i64,
    output_format: i64,
    prime_method: i64,
}

impl AVAudioConverter {
    pub fn new() -> Self { Self::default() }
    pub fn set_input_format(&mut self, value: i64) { self.input_format = value; }
    pub fn input_format(&self) -> i64 { self.input_format }
    pub fn set_output_format(&mut self, value: i64) { self.output_format = value; }
    pub fn output_format(&self) -> i64 { self.output_format }
    pub fn set_prime_method(&mut self, value: i64) { self.prime_method = value; }
    pub fn prime_method(&self) -> i64 { self.prime_method }
    pub fn description(&self) -> String {
        format!("<AVAudioConverter: input_format={}>", self.input_format)
    }
}

/// An `AVAudioEnvironmentDistanceAttenuationParameters`: distance-attenuation model, maximum/reference distances and rolloff factor held real as set. No environment is rendered.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioEnvironmentDistanceAttenuationParameters {
    distance_attenuation_model: i64,
    maximum_distance: f64,
    reference_distance: f64,
    rolloff_factor: f64,
}

impl AVAudioEnvironmentDistanceAttenuationParameters {
    pub fn new() -> Self { Self::default() }
    pub fn set_distance_attenuation_model(&mut self, value: i64) { self.distance_attenuation_model = value; }
    pub fn distance_attenuation_model(&self) -> i64 { self.distance_attenuation_model }
    pub fn set_maximum_distance(&mut self, value: f64) { self.maximum_distance = value; }
    pub fn maximum_distance(&self) -> f64 { self.maximum_distance }
    pub fn set_reference_distance(&mut self, value: f64) { self.reference_distance = value; }
    pub fn reference_distance(&self) -> f64 { self.reference_distance }
    pub fn set_rolloff_factor(&mut self, value: f64) { self.rolloff_factor = value; }
    pub fn rolloff_factor(&self) -> f64 { self.rolloff_factor }
    pub fn description(&self) -> String {
        format!("<AVAudioEnvironmentDistanceAttenuationParameters: distance_attenuation_model={}>", self.distance_attenuation_model)
    }
}

/// An `AVAudioEnvironmentReverbParameters`: enable flag, filter-parameters handle and level held real as set. No reverb is applied.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioEnvironmentReverbParameters {
    enable: bool,
    filter_parameters: u64,
    level: f64,
}

impl AVAudioEnvironmentReverbParameters {
    pub fn new() -> Self { Self::default() }
    pub fn set_enable(&mut self, value: bool) { self.enable = value; }
    pub fn enable(&self) -> bool { self.enable }
    pub fn set_filter_parameters(&mut self, value: u64) { self.filter_parameters = value; }
    pub fn filter_parameters(&self) -> u64 { self.filter_parameters }
    pub fn set_level(&mut self, value: f64) { self.level = value; }
    pub fn level(&self) -> f64 { self.level }
    pub fn description(&self) -> String {
        format!("<AVAudioEnvironmentReverbParameters: level={}>", self.level)
    }
}

/// An `AVAudioFile`: url/file-format handles, length and frame position held real as set. No audio file is opened.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioFile {
    url: u64,
    file_format: u64,
    length: i64,
    frame_position: i64,
}

impl AVAudioFile {
    pub fn new() -> Self { Self::default() }
    pub fn set_url(&mut self, value: u64) { self.url = value; }
    pub fn url(&self) -> u64 { self.url }
    pub fn set_file_format(&mut self, value: u64) { self.file_format = value; }
    pub fn file_format(&self) -> u64 { self.file_format }
    pub fn set_length(&mut self, value: i64) { self.length = value; }
    pub fn length(&self) -> i64 { self.length }
    pub fn set_frame_position(&mut self, value: i64) { self.frame_position = value; }
    pub fn frame_position(&self) -> i64 { self.frame_position }
    pub fn description(&self) -> String {
        format!("<AVAudioFile: length={}>", self.length)
    }
}

/// An `AVAudioFormat`: sample rate, channel count, common format and interleaved flag held real as set. No format is applied.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioFormat {
    sample_rate: f64,
    channel_count: i64,
    common_format: i64,
    interleaved: bool,
}

impl AVAudioFormat {
    pub fn new() -> Self { Self::default() }
    pub fn set_sample_rate(&mut self, value: f64) { self.sample_rate = value; }
    pub fn sample_rate(&self) -> f64 { self.sample_rate }
    pub fn set_channel_count(&mut self, value: i64) { self.channel_count = value; }
    pub fn channel_count(&self) -> i64 { self.channel_count }
    pub fn set_common_format(&mut self, value: i64) { self.common_format = value; }
    pub fn common_format(&self) -> i64 { self.common_format }
    pub fn set_interleaved(&mut self, value: bool) { self.interleaved = value; }
    pub fn interleaved(&self) -> bool { self.interleaved }
    pub fn description(&self) -> String {
        format!("<AVAudioFormat: common_format={}>", self.common_format)
    }
}

/// An `AVAudioMixingDestination`: connection-point handle held real as set. No mixing destination is connected.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioMixingDestination {
    connection_point: u64,
}

impl AVAudioMixingDestination {
    pub fn new() -> Self { Self::default() }
    pub fn set_connection_point(&mut self, value: u64) { self.connection_point = value; }
    pub fn connection_point(&self) -> u64 { self.connection_point }
    pub fn description(&self) -> String {
        format!("<AVAudioMixingDestination: connection_point={}>", self.connection_point)
    }
}

/// An `AVAudioNode`: engine handle, input/output counts and latency held real as set. No node is rendered.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioNode {
    engine: u64,
    number_of_inputs: i64,
    number_of_outputs: i64,
    latency: f64,
}

impl AVAudioNode {
    pub fn new() -> Self { Self::default() }
    pub fn set_engine(&mut self, value: u64) { self.engine = value; }
    pub fn engine(&self) -> u64 { self.engine }
    pub fn set_number_of_inputs(&mut self, value: i64) { self.number_of_inputs = value; }
    pub fn number_of_inputs(&self) -> i64 { self.number_of_inputs }
    pub fn set_number_of_outputs(&mut self, value: i64) { self.number_of_outputs = value; }
    pub fn number_of_outputs(&self) -> i64 { self.number_of_outputs }
    pub fn set_latency(&mut self, value: f64) { self.latency = value; }
    pub fn latency(&self) -> f64 { self.latency }
    pub fn description(&self) -> String {
        format!("<AVAudioNode: number_of_inputs={}>", self.number_of_inputs)
    }
}

/// An `AVAudioRecorder`: url, format, settings and delegate handles and metering-enabled flag held real as set. No audio is recorded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioRecorder {
    url: u64,
    format: u64,
    settings: u64,
    delegate: u64,
    metering_enabled: bool,
}

impl AVAudioRecorder {
    pub fn new() -> Self { Self::default() }
    pub fn set_url(&mut self, value: u64) { self.url = value; }
    pub fn url(&self) -> u64 { self.url }
    pub fn set_format(&mut self, value: u64) { self.format = value; }
    pub fn format(&self) -> u64 { self.format }
    pub fn set_settings(&mut self, value: u64) { self.settings = value; }
    pub fn settings(&self) -> u64 { self.settings }
    pub fn set_delegate(&mut self, value: u64) { self.delegate = value; }
    pub fn delegate(&self) -> u64 { self.delegate }
    pub fn set_metering_enabled(&mut self, value: bool) { self.metering_enabled = value; }
    pub fn metering_enabled(&self) -> bool { self.metering_enabled }
    pub fn is_metering_enabled(&self) -> bool { self.metering_enabled }
    pub fn description(&self) -> String {
        format!("<AVAudioRecorder: metering_enabled={}>", self.metering_enabled)
    }
}

/// An `AVAudioRoutingArbiter`: arbitration category held real as set. No routing is arbitrated.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioRoutingArbiter {
    category: i64,
}

impl AVAudioRoutingArbiter {
    pub fn new() -> Self { Self::default() }
    pub fn set_category(&mut self, value: i64) { self.category = value; }
    pub fn category(&self) -> i64 { self.category }
    pub fn description(&self) -> String {
        format!("<AVAudioRoutingArbiter: category={}>", self.category)
    }
}


/// An `AVAudioSequencer`: rate, current position in beats, playing flag and user-info handle held real as set. No sequence is played.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioSequencer {
    rate: f64,
    current_position_in_beats: f64,
    playing: bool,
    user_info: u64,
}

impl AVAudioSequencer {
    pub fn new() -> Self { Self::default() }
    pub fn set_rate(&mut self, value: f64) { self.rate = value; }
    pub fn rate(&self) -> f64 { self.rate }
    pub fn set_current_position_in_beats(&mut self, value: f64) { self.current_position_in_beats = value; }
    pub fn current_position_in_beats(&self) -> f64 { self.current_position_in_beats }
    pub fn set_playing(&mut self, value: bool) { self.playing = value; }
    pub fn playing(&self) -> bool { self.playing }
    pub fn is_playing(&self) -> bool { self.playing }
    pub fn set_user_info(&mut self, value: u64) { self.user_info = value; }
    pub fn user_info(&self) -> u64 { self.user_info }
    pub fn description(&self) -> String {
        format!("<AVAudioSequencer: rate={}>", self.rate)
    }
}

/// An `AVAudioSessionCapability`: enabled and supported flags held real as set. No capability is queried from hardware.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioSessionCapability {
    enabled: bool,
    supported: bool,
}

impl AVAudioSessionCapability {
    pub fn new() -> Self { Self::default() }
    pub fn set_enabled(&mut self, value: bool) { self.enabled = value; }
    pub fn enabled(&self) -> bool { self.enabled }
    pub fn is_enabled(&self) -> bool { self.enabled }
    pub fn set_supported(&mut self, value: bool) { self.supported = value; }
    pub fn supported(&self) -> bool { self.supported }
    pub fn is_supported(&self) -> bool { self.supported }
    pub fn description(&self) -> String {
        format!("<AVAudioSessionCapability: enabled={}>", self.enabled)
    }
}


/// An `AVAudioSessionChannelDescription`: channel label, channel name handle, channel number and owning port UID handle held real as set. No channel is described from hardware.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioSessionChannelDescription {
    channel_label: i64,
    channel_name: u64,
    channel_number: i64,
    owning_port_uid: u64,
}

impl AVAudioSessionChannelDescription {
    pub fn new() -> Self { Self::default() }
    pub fn set_channel_label(&mut self, value: i64) { self.channel_label = value; }
    pub fn channel_label(&self) -> i64 { self.channel_label }
    pub fn set_channel_name(&mut self, value: u64) { self.channel_name = value; }
    pub fn channel_name(&self) -> u64 { self.channel_name }
    pub fn set_channel_number(&mut self, value: i64) { self.channel_number = value; }
    pub fn channel_number(&self) -> i64 { self.channel_number }
    pub fn set_owning_port_uid(&mut self, value: u64) { self.owning_port_uid = value; }
    pub fn owning_port_uid(&self) -> u64 { self.owning_port_uid }
    pub fn description(&self) -> String {
        format!("<AVAudioSessionChannelDescription: channelNumber={}>", self.channel_number)
    }
}

/// An `AVAudioSessionDataSourceDescription`: data source ID and name handles, location, orientation, preferred and selected polar patterns and supported polar patterns handle held real as set. No data source is queried from hardware.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioSessionDataSourceDescription {
    data_source_id: u64,
    data_source_name: u64,
    location: i64,
    orientation: i64,
    preferred_polar_pattern: i64,
    selected_polar_pattern: i64,
    supported_polar_patterns: u64,
}

impl AVAudioSessionDataSourceDescription {
    pub fn new() -> Self { Self::default() }
    pub fn set_data_source_id(&mut self, value: u64) { self.data_source_id = value; }
    pub fn data_source_id(&self) -> u64 { self.data_source_id }
    pub fn set_data_source_name(&mut self, value: u64) { self.data_source_name = value; }
    pub fn data_source_name(&self) -> u64 { self.data_source_name }
    pub fn set_location(&mut self, value: i64) { self.location = value; }
    pub fn location(&self) -> i64 { self.location }
    pub fn set_orientation(&mut self, value: i64) { self.orientation = value; }
    pub fn orientation(&self) -> i64 { self.orientation }
    pub fn set_preferred_polar_pattern(&mut self, value: i64) -> bool { self.preferred_polar_pattern = value; true }
    pub fn preferred_polar_pattern(&self) -> i64 { self.preferred_polar_pattern }
    pub fn set_selected_polar_pattern(&mut self, value: i64) { self.selected_polar_pattern = value; }
    pub fn selected_polar_pattern(&self) -> i64 { self.selected_polar_pattern }
    pub fn set_supported_polar_patterns(&mut self, value: u64) { self.supported_polar_patterns = value; }
    pub fn supported_polar_patterns(&self) -> u64 { self.supported_polar_patterns }
    pub fn description(&self) -> String {
        format!("<AVAudioSessionDataSourceDescription: location={}>", self.location)
    }
}


/// An `AVAudioSessionPortDescription`: UID, bluetooth microphone extension, channels, data sources, port name, port type, preferred and selected data source handles and hardware voice-call-processing and spatial-audio flags held real as set. No port is described or queried from hardware.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioSessionPortDescription {
    uid: u64,
    bluetooth_microphone_extension: u64,
    channels: u64,
    data_sources: u64,
    has_hardware_voice_call_processing: bool,
    spatial_audio_enabled: bool,
    port_name: u64,
    port_type: u64,
    preferred_data_source: u64,
    selected_data_source: u64,
}

impl AVAudioSessionPortDescription {
    pub fn new() -> Self { Self::default() }
    pub fn set_uid(&mut self, value: u64) { self.uid = value; }
    pub fn uid(&self) -> u64 { self.uid }
    pub fn set_bluetooth_microphone_extension(&mut self, value: u64) { self.bluetooth_microphone_extension = value; }
    pub fn bluetooth_microphone_extension(&self) -> u64 { self.bluetooth_microphone_extension }
    pub fn set_channels(&mut self, value: u64) { self.channels = value; }
    pub fn channels(&self) -> u64 { self.channels }
    pub fn set_data_sources(&mut self, value: u64) { self.data_sources = value; }
    pub fn data_sources(&self) -> u64 { self.data_sources }
    pub fn set_has_hardware_voice_call_processing(&mut self, value: bool) { self.has_hardware_voice_call_processing = value; }
    pub fn has_hardware_voice_call_processing(&self) -> bool { self.has_hardware_voice_call_processing }
    pub fn set_spatial_audio_enabled(&mut self, value: bool) { self.spatial_audio_enabled = value; }
    pub fn spatial_audio_enabled(&self) -> bool { self.spatial_audio_enabled }
    pub fn is_spatial_audio_enabled(&self) -> bool { self.spatial_audio_enabled }
    pub fn set_port_name(&mut self, value: u64) { self.port_name = value; }
    pub fn port_name(&self) -> u64 { self.port_name }
    pub fn set_port_type(&mut self, value: u64) { self.port_type = value; }
    pub fn port_type(&self) -> u64 { self.port_type }
    pub fn set_preferred_data_source(&mut self, value: u64) -> bool { self.preferred_data_source = value; true }
    pub fn preferred_data_source(&self) -> u64 { self.preferred_data_source }
    pub fn set_selected_data_source(&mut self, value: u64) { self.selected_data_source = value; }
    pub fn selected_data_source(&self) -> u64 { self.selected_data_source }
    pub fn description(&self) -> String {
        format!("<AVAudioSessionPortDescription: spatialAudioEnabled={}>", self.spatial_audio_enabled)
    }
}

/// An `AVAudioSessionPortExtensionBluetoothMicrophone`: far-field capture and high-quality recording handles held real as set. No bluetooth microphone is queried from hardware.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioSessionPortExtensionBluetoothMicrophone {
    far_field_capture: u64,
    high_quality_recording: u64,
}

impl AVAudioSessionPortExtensionBluetoothMicrophone {
    pub fn new() -> Self { Self::default() }
    pub fn set_far_field_capture(&mut self, value: u64) { self.far_field_capture = value; }
    pub fn far_field_capture(&self) -> u64 { self.far_field_capture }
    pub fn set_high_quality_recording(&mut self, value: u64) { self.high_quality_recording = value; }
    pub fn high_quality_recording(&self) -> u64 { self.high_quality_recording }
    pub fn description(&self) -> String {
        format!("<AVAudioSessionPortExtensionBluetoothMicrophone: farFieldCapture={}>", self.far_field_capture)
    }
}


/// An `AVAudioSessionRouteDescription`: input and output port handles held real as set. No route is described or queried from hardware.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioSessionRouteDescription {
    inputs: u64,
    outputs: u64,
}

impl AVAudioSessionRouteDescription {
    pub fn new() -> Self { Self::default() }
    pub fn set_inputs(&mut self, value: u64) { self.inputs = value; }
    pub fn inputs(&self) -> u64 { self.inputs }
    pub fn set_outputs(&mut self, value: u64) { self.outputs = value; }
    pub fn outputs(&self) -> u64 { self.outputs }
    pub fn description(&self) -> String {
        format!("<AVAudioSessionRouteDescription: inputs={}>", self.inputs)
    }
}

/// An `AVAudioTime`: host time, sample time, sample rate and host/sample validity flags held real as set. No clock is queried; host-time seconds use nanosecond ticks.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioTime {
    host_time: u64,
    sample_time: i64,
    sample_rate: f64,
    host_time_valid: bool,
    sample_time_valid: bool,
}

impl AVAudioTime {
    pub fn new() -> Self { Self::default() }
    pub fn with_host_time(host_time: u64) -> Self { Self { host_time, host_time_valid: true, ..Self::default() } }
    pub fn with_sample_time(sample_time: i64, sample_rate: f64) -> Self { Self { sample_time, sample_rate, sample_time_valid: true, ..Self::default() } }
    pub fn with_host_time_sample_time(host_time: u64, sample_time: i64, sample_rate: f64) -> Self { Self { host_time, sample_time, sample_rate, host_time_valid: true, sample_time_valid: true } }
    pub fn set_host_time(&mut self, value: u64) { self.host_time = value; self.host_time_valid = true; }
    pub fn host_time(&self) -> u64 { self.host_time }
    pub fn set_sample_time(&mut self, value: i64) { self.sample_time = value; self.sample_time_valid = true; }
    pub fn sample_time(&self) -> i64 { self.sample_time }
    pub fn set_sample_rate(&mut self, value: f64) { self.sample_rate = value; }
    pub fn sample_rate(&self) -> f64 { self.sample_rate }
    pub fn set_host_time_valid(&mut self, value: bool) { self.host_time_valid = value; }
    pub fn host_time_valid(&self) -> bool { self.host_time_valid }
    pub fn is_host_time_valid(&self) -> bool { self.host_time_valid }
    pub fn set_sample_time_valid(&mut self, value: bool) { self.sample_time_valid = value; }
    pub fn sample_time_valid(&self) -> bool { self.sample_time_valid }
    pub fn is_sample_time_valid(&self) -> bool { self.sample_time_valid }
    pub fn extrapolate_time_from_anchor(&self, _anchor: &Self) -> Self { self.clone() }
    pub fn host_time_for_seconds(seconds: f64) -> u64 { if seconds <= 0.0 { 0 } else { (seconds * 1_000_000_000.0) as u64 } }
    pub fn seconds_for_host_time(host_time: u64) -> f64 { host_time as f64 / 1_000_000_000.0 }
    pub fn description(&self) -> String {
        format!("<AVAudioTime: hostTime={} sampleTime={} sampleRate={}>", self.host_time, self.sample_time, self.sample_rate)
    }
}

/// An `AVAudioUnitComponent`: name/manufacturer/type handles, version, URLs, tags, capability flags and component-description fields held real as set. No audio unit is registered, loaded or validated.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioUnitComponent {
    name: u64,
    manufacturer_name: u64,
    type_name: u64,
    localized_type_name: u64,
    version_string: u64,
    component_url: u64,
    icon_url: u64,
    icon: u64,
    all_tag_names: u64,
    user_tag_names: u64,
    available_architectures: u64,
    configuration_dictionary: u64,
    audio_component: u64,
    version: u32,
    has_custom_view: bool,
    has_midi_input: bool,
    has_midi_output: bool,
    sandbox_safe: bool,
    passes_au_val: bool,
    component_type: u32,
    component_sub_type: u32,
    component_manufacturer: u32,
    component_flags: u32,
    component_flags_mask: u32,
}

impl AVAudioUnitComponent {
    pub fn new() -> Self { Self::default() }
    pub fn set_name(&mut self, value: u64) { self.name = value; }
    pub fn name(&self) -> u64 { self.name }
    pub fn set_manufacturer_name(&mut self, value: u64) { self.manufacturer_name = value; }
    pub fn manufacturer_name(&self) -> u64 { self.manufacturer_name }
    pub fn set_type_name(&mut self, value: u64) { self.type_name = value; }
    pub fn type_name(&self) -> u64 { self.type_name }
    pub fn set_localized_type_name(&mut self, value: u64) { self.localized_type_name = value; }
    pub fn localized_type_name(&self) -> u64 { self.localized_type_name }
    pub fn set_version_string(&mut self, value: u64) { self.version_string = value; }
    pub fn version_string(&self) -> u64 { self.version_string }
    pub fn set_component_url(&mut self, value: u64) { self.component_url = value; }
    pub fn component_url(&self) -> u64 { self.component_url }
    pub fn set_icon_url(&mut self, value: u64) { self.icon_url = value; }
    pub fn icon_url(&self) -> u64 { self.icon_url }
    pub fn set_icon(&mut self, value: u64) { self.icon = value; }
    pub fn icon(&self) -> u64 { self.icon }
    pub fn set_all_tag_names(&mut self, value: u64) { self.all_tag_names = value; }
    pub fn all_tag_names(&self) -> u64 { self.all_tag_names }
    pub fn set_user_tag_names(&mut self, value: u64) { self.user_tag_names = value; }
    pub fn user_tag_names(&self) -> u64 { self.user_tag_names }
    pub fn set_available_architectures(&mut self, value: u64) { self.available_architectures = value; }
    pub fn available_architectures(&self) -> u64 { self.available_architectures }
    pub fn set_configuration_dictionary(&mut self, value: u64) { self.configuration_dictionary = value; }
    pub fn configuration_dictionary(&self) -> u64 { self.configuration_dictionary }
    pub fn set_audio_component(&mut self, value: u64) { self.audio_component = value; }
    pub fn audio_component(&self) -> u64 { self.audio_component }
    pub fn set_version(&mut self, value: u32) { self.version = value; }
    pub fn version(&self) -> u32 { self.version }
    pub fn set_has_custom_view(&mut self, value: bool) { self.has_custom_view = value; }
    pub fn has_custom_view(&self) -> bool { self.has_custom_view }
    pub fn set_has_midi_input(&mut self, value: bool) { self.has_midi_input = value; }
    pub fn has_midi_input(&self) -> bool { self.has_midi_input }
    pub fn set_has_midi_output(&mut self, value: bool) { self.has_midi_output = value; }
    pub fn has_midi_output(&self) -> bool { self.has_midi_output }
    pub fn set_sandbox_safe(&mut self, value: bool) { self.sandbox_safe = value; }
    pub fn sandbox_safe(&self) -> bool { self.sandbox_safe }
    pub fn set_passes_au_val(&mut self, value: bool) { self.passes_au_val = value; }
    pub fn passes_au_val(&self) -> bool { self.passes_au_val }
    pub fn is_sandbox_safe(&self) -> bool { self.sandbox_safe }
    pub fn set_component_type(&mut self, value: u32) { self.component_type = value; }
    pub fn component_type(&self) -> u32 { self.component_type }
    pub fn set_component_sub_type(&mut self, value: u32) { self.component_sub_type = value; }
    pub fn component_sub_type(&self) -> u32 { self.component_sub_type }
    pub fn set_component_manufacturer(&mut self, value: u32) { self.component_manufacturer = value; }
    pub fn component_manufacturer(&self) -> u32 { self.component_manufacturer }
    pub fn set_component_flags(&mut self, value: u32) { self.component_flags = value; }
    pub fn component_flags(&self) -> u32 { self.component_flags }
    pub fn set_component_flags_mask(&mut self, value: u32) { self.component_flags_mask = value; }
    pub fn component_flags_mask(&self) -> u32 { self.component_flags_mask }
    pub fn audio_component_description(&self) -> [u32; 5] { [self.component_type, self.component_sub_type, self.component_manufacturer, self.component_flags, self.component_flags_mask] }
    pub fn supports_number_input_channels(&self, input: i64, output: i64) -> bool { (0..=32).contains(&input) && (0..=32).contains(&output) }
    pub fn description(&self) -> String {
        format!("<AVAudioUnitComponent: name={} version={}>", self.name, self.version)
    }
}

/// An `AVAudioUnitComponentManager`: component/tag handles and registrations-changed notification handle held real as set; matching queries return the held components. No registry is scanned.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioUnitComponentManager {
    components: u64,
    tag_names: u64,
    standard_localized_tag_names: u64,
    registrations_changed_notification: u64,
}

impl AVAudioUnitComponentManager {
    pub fn new() -> Self { Self::default() }
    pub fn set_components(&mut self, value: u64) { self.components = value; }
    pub fn components(&self) -> u64 { self.components }
    pub fn set_tag_names(&mut self, value: u64) { self.tag_names = value; }
    pub fn tag_names(&self) -> u64 { self.tag_names }
    pub fn set_standard_localized_tag_names(&mut self, value: u64) { self.standard_localized_tag_names = value; }
    pub fn standard_localized_tag_names(&self) -> u64 { self.standard_localized_tag_names }
    pub fn set_registrations_changed_notification(&mut self, value: u64) { self.registrations_changed_notification = value; }
    pub fn registrations_changed_notification(&self) -> u64 { self.registrations_changed_notification }
    pub fn components_matching(&self, _query: u64) -> u64 { self.components }
    pub fn components_matching_description(&self, _description: [u32; 5]) -> u64 { self.components }
    pub fn components_matching_predicate(&self, _predicate: u64) -> u64 { self.components }
    pub fn components_passing_test(&self, _test: u64) -> u64 { self.components }
    pub fn description(&self) -> String {
        format!("<AVAudioUnitComponentManager: components={}>", self.components)
    }
}


/// An `AVAudioUnitEQFilterParameters`: filter type, frequency, bandwidth, gain and bypass held real as set. No equalizer band is applied to audio.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVAudioUnitEQFilterParameters {
    filter_type: i64,
    frequency: f32,
    bandwidth: f32,
    gain: f32,
    bypass: bool,
}

impl AVAudioUnitEQFilterParameters {
    pub fn new() -> Self { Self::default() }
    pub fn set_filter_type(&mut self, value: i64) { self.filter_type = value; }
    pub fn filter_type(&self) -> i64 { self.filter_type }
    pub fn set_frequency(&mut self, value: f32) { self.frequency = value; }
    pub fn frequency(&self) -> f32 { self.frequency }
    pub fn set_bandwidth(&mut self, value: f32) { self.bandwidth = value; }
    pub fn bandwidth(&self) -> f32 { self.bandwidth }
    pub fn set_gain(&mut self, value: f32) { self.gain = value; }
    pub fn gain(&self) -> f32 { self.gain }
    pub fn set_bypass(&mut self, value: bool) { self.bypass = value; }
    pub fn bypass(&self) -> bool { self.bypass }
    pub fn is_bypass(&self) -> bool { self.bypass }
    pub fn description(&self) -> String {
        format!("<AVAudioUnitEQFilterParameters: filterType={} frequency={} gain={}>", self.filter_type, self.frequency, self.gain)
    }
}

/// An `AVMIDIPlayer`: contents/data/sound-bank handles, duration, rate, current position and playing state held real as set. No MIDI sequence is loaded or played.
#[derive(Debug, Clone, PartialEq)]
pub struct AVMIDIPlayer {
    contents_url: u64,
    data: u64,
    sound_bank_url: u64,
    completion_handler: u64,
    duration: f64,
    rate: f32,
    current_position: f64,
    playing: bool,
    prepared: bool,
}

impl Default for AVMIDIPlayer {
    fn default() -> Self {
        Self { contents_url: 0, data: 0, sound_bank_url: 0, completion_handler: 0, duration: 0.0, rate: 1.0, current_position: 0.0, playing: false, prepared: false }
    }
}

impl AVMIDIPlayer {
    pub fn new() -> Self { Self::default() }
    pub fn set_contents_url(&mut self, value: u64) { self.contents_url = value; }
    pub fn contents_url(&self) -> u64 { self.contents_url }
    pub fn set_data(&mut self, value: u64) { self.data = value; }
    pub fn data(&self) -> u64 { self.data }
    pub fn set_sound_bank_url(&mut self, value: u64) { self.sound_bank_url = value; }
    pub fn sound_bank_url(&self) -> u64 { self.sound_bank_url }
    pub fn set_duration(&mut self, value: f64) { self.duration = value; }
    pub fn duration(&self) -> f64 { self.duration }
    pub fn set_rate(&mut self, value: f32) { self.rate = value; }
    pub fn rate(&self) -> f32 { self.rate }
    pub fn set_current_position(&mut self, value: f64) { self.current_position = value; }
    pub fn current_position(&self) -> f64 { self.current_position }
    pub fn playing(&self) -> bool { self.playing }
    pub fn is_playing(&self) -> bool { self.playing }
    pub fn prepared(&self) -> bool { self.prepared }
    pub fn prepare_to_play(&mut self) { self.prepared = true; }
    pub fn play(&mut self, completion_handler: u64) { self.completion_handler = completion_handler; self.playing = true; }
    pub fn completion_handler(&self) -> u64 { self.completion_handler }
    pub fn stop(&mut self) { self.playing = false; }
    pub fn description(&self) -> String {
        format!("<AVMIDIPlayer: duration={} rate={} playing={}>", self.duration, self.rate, self.playing)
    }
}


/// An `AVMusicEvent`: event data handle and size in bytes held real as set. No music event is scheduled or played.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVMusicEvent {
    data: u64,
    size_in_bytes: i64,
}

impl AVMusicEvent {
    pub fn new() -> Self { Self::default() }
    pub fn set_data(&mut self, value: u64) { self.data = value; }
    pub fn data(&self) -> u64 { self.data }
    pub fn set_size_in_bytes(&mut self, value: i64) { self.size_in_bytes = value; }
    pub fn size_in_bytes(&self) -> i64 { self.size_in_bytes }
    pub fn description(&self) -> String {
        format!("<AVMusicEvent: data={} sizeInBytes={}>", self.data, self.size_in_bytes)
    }
}

/// An `AVMusicTrack`: destination handles, lengths, loop range/count, mute/solo/looping flags, offset, time resolution and added-event state held real as set. No track is sequenced or played.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVMusicTrack {
    destination_audio_unit: u64,
    destination_midi_endpoint: i64,
    length_in_beats: f64,
    length_in_seconds: f64,
    loop_start: f64,
    loop_length: f64,
    looping_enabled: bool,
    muted: bool,
    soloed: bool,
    number_of_loops: i64,
    offset_time: f64,
    time_resolution: i64,
    uses_automated_parameters: bool,
    event_count: i64,
    last_event: u64,
    last_event_beat: f64,
}

impl AVMusicTrack {
    pub fn new() -> Self { Self::default() }
    pub fn set_destination_audio_unit(&mut self, value: u64) { self.destination_audio_unit = value; }
    pub fn destination_audio_unit(&self) -> u64 { self.destination_audio_unit }
    pub fn set_destination_midi_endpoint(&mut self, value: i64) { self.destination_midi_endpoint = value; }
    pub fn destination_midi_endpoint(&self) -> i64 { self.destination_midi_endpoint }
    pub fn set_length_in_beats(&mut self, value: f64) { self.length_in_beats = value; }
    pub fn length_in_beats(&self) -> f64 { self.length_in_beats }
    pub fn set_length_in_seconds(&mut self, value: f64) { self.length_in_seconds = value; }
    pub fn length_in_seconds(&self) -> f64 { self.length_in_seconds }
    pub fn set_loop_range(&mut self, start: f64, length: f64) { self.loop_start = start; self.loop_length = length; }
    pub fn loop_range(&self) -> (f64, f64) { (self.loop_start, self.loop_length) }
    pub fn set_looping_enabled(&mut self, value: bool) { self.looping_enabled = value; }
    pub fn looping_enabled(&self) -> bool { self.looping_enabled }
    pub fn is_looping_enabled(&self) -> bool { self.looping_enabled }
    pub fn set_muted(&mut self, value: bool) { self.muted = value; }
    pub fn muted(&self) -> bool { self.muted }
    pub fn is_muted(&self) -> bool { self.muted }
    pub fn set_soloed(&mut self, value: bool) { self.soloed = value; }
    pub fn soloed(&self) -> bool { self.soloed }
    pub fn is_soloed(&self) -> bool { self.soloed }
    pub fn set_number_of_loops(&mut self, value: i64) { self.number_of_loops = value; }
    pub fn number_of_loops(&self) -> i64 { self.number_of_loops }
    pub fn set_offset_time(&mut self, value: f64) { self.offset_time = value; }
    pub fn offset_time(&self) -> f64 { self.offset_time }
    pub fn set_time_resolution(&mut self, value: i64) { self.time_resolution = value; }
    pub fn time_resolution(&self) -> i64 { self.time_resolution }
    pub fn set_uses_automated_parameters(&mut self, value: bool) { self.uses_automated_parameters = value; }
    pub fn uses_automated_parameters(&self) -> bool { self.uses_automated_parameters }
    pub fn add_event_at_beat(&mut self, event: u64, beat: f64) { self.last_event = event; self.last_event_beat = beat; self.event_count += 1; }
    pub fn add_event_at(&mut self, event: u64, time: f64) { self.add_event_at_beat(event, time); }
    pub fn clear_events_in_range(&mut self, _start: f64, _length: f64) { self.event_count = 0; self.last_event = 0; self.last_event_beat = 0.0; }
    pub fn event_count(&self) -> i64 { self.event_count }
    pub fn last_event(&self) -> u64 { self.last_event }
    pub fn last_event_beat(&self) -> f64 { self.last_event_beat }
    pub fn description(&self) -> String {
        format!("<AVMusicTrack: lengthInBeats={} muted={} events={}>", self.length_in_beats, self.muted, self.event_count)
    }
}

/// An `AVSpeechSynthesisMarker`: mark, text range, byte sample offset, bookmark name and phoneme handles held real as set. No speech is synthesized.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVSpeechSynthesisMarker {
    mark: i64,
    text_range: (u64, u64),
    byte_sample_offset: i64,
    bookmark_name: u64,
    phoneme: u64,
}

impl AVSpeechSynthesisMarker {
    pub fn new() -> Self { Self::default() }
    pub fn new_bookmark(bookmark_name: u64, byte_sample_offset: i64) -> Self {
        Self { mark: 3, bookmark_name, byte_sample_offset, ..Self::default() }
    }
    pub fn new_marker(mark: i64, location: u64, length: u64, byte_sample_offset: i64) -> Self {
        Self { mark, text_range: (location, length), byte_sample_offset, ..Self::default() }
    }
    pub fn new_paragraph_range(location: u64, length: u64, byte_sample_offset: i64) -> Self {
        Self::new_marker(2, location, length, byte_sample_offset)
    }
    pub fn new_phoneme(phoneme: u64, byte_sample_offset: i64) -> Self {
        Self { mark: 4, phoneme, byte_sample_offset, ..Self::default() }
    }
    pub fn new_sentence_range(location: u64, length: u64, byte_sample_offset: i64) -> Self {
        Self::new_marker(1, location, length, byte_sample_offset)
    }
    pub fn new_word_range(location: u64, length: u64, byte_sample_offset: i64) -> Self {
        Self::new_marker(0, location, length, byte_sample_offset)
    }
    pub fn set_mark(&mut self, value: i64) { self.mark = value; }
    pub fn mark(&self) -> i64 { self.mark }
    pub fn set_text_range(&mut self, location: u64, length: u64) { self.text_range = (location, length); }
    pub fn text_range(&self) -> (u64, u64) { self.text_range }
    pub fn set_byte_sample_offset(&mut self, value: i64) { self.byte_sample_offset = value; }
    pub fn byte_sample_offset(&self) -> i64 { self.byte_sample_offset }
    pub fn set_bookmark_name(&mut self, value: u64) { self.bookmark_name = value; }
    pub fn bookmark_name(&self) -> u64 { self.bookmark_name }
    pub fn set_phoneme(&mut self, value: u64) { self.phoneme = value; }
    pub fn phoneme(&self) -> u64 { self.phoneme }
    pub fn description(&self) -> String {
        format!("<AVSpeechSynthesisMarker: mark={} byteSampleOffset={}>", self.mark, self.byte_sample_offset)
    }
}

/// An `AVSpeechSynthesisProviderRequest`: SSML representation and voice handles held real as set. No speech request is synthesized.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVSpeechSynthesisProviderRequest {
    ssml_representation: u64,
    voice: u64,
}

impl AVSpeechSynthesisProviderRequest {
    pub fn new() -> Self { Self::default() }
    pub fn new_with_ssml(ssml_representation: u64, voice: u64) -> Self {
        Self { ssml_representation, voice }
    }
    pub fn set_ssml_representation(&mut self, value: u64) { self.ssml_representation = value; }
    pub fn ssml_representation(&self) -> u64 { self.ssml_representation }
    pub fn set_voice(&mut self, value: u64) { self.voice = value; }
    pub fn voice(&self) -> u64 { self.voice }
    pub fn description(&self) -> String {
        format!("<AVSpeechSynthesisProviderRequest: ssmlRepresentation={} voice={}>", self.ssml_representation, self.voice)
    }
}

/// An `AVSpeechSynthesisProviderVoice`: name, identifier, primary/supported language handles plus age, gender, version and voice size held real as set. No speech voice is registered or synthesized.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AVSpeechSynthesisProviderVoice {
    name: u64,
    identifier: u64,
    primary_languages: u64,
    supported_languages: u64,
    age: i64,
    gender: i64,
    version: u64,
    voice_size: i64,
    update_count: u64,
}

impl AVSpeechSynthesisProviderVoice {
    pub fn new() -> Self { Self::default() }
    pub fn new_with_name(name: u64, identifier: u64, primary_languages: u64, supported_languages: u64) -> Self {
        Self { name, identifier, primary_languages, supported_languages, ..Self::default() }
    }
    pub fn set_name(&mut self, value: u64) { self.name = value; }
    pub fn name(&self) -> u64 { self.name }
    pub fn set_identifier(&mut self, value: u64) { self.identifier = value; }
    pub fn identifier(&self) -> u64 { self.identifier }
    pub fn set_primary_languages(&mut self, value: u64) { self.primary_languages = value; }
    pub fn primary_languages(&self) -> u64 { self.primary_languages }
    pub fn set_supported_languages(&mut self, value: u64) { self.supported_languages = value; }
    pub fn supported_languages(&self) -> u64 { self.supported_languages }
    pub fn set_age(&mut self, value: i64) { self.age = value; }
    pub fn age(&self) -> i64 { self.age }
    pub fn set_gender(&mut self, value: i64) { self.gender = value; }
    pub fn gender(&self) -> i64 { self.gender }
    pub fn set_version(&mut self, value: u64) { self.version = value; }
    pub fn version(&self) -> u64 { self.version }
    pub fn set_voice_size(&mut self, value: i64) { self.voice_size = value; }
    pub fn voice_size(&self) -> i64 { self.voice_size }
    pub fn update_speech_voices(&mut self) { self.update_count += 1; }
    pub fn update_count(&self) -> u64 { self.update_count }
    pub fn description(&self) -> String {
        format!("<AVSpeechSynthesisProviderVoice: name={} identifier={}>", self.name, self.identifier)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arkit::ARWorldMap;

    #[test]
    fn world_map_and_audio_application_hold_real_values() {
        let mut subject = ARWorldMap::new();
        assert_eq!(subject.anchors(), 0);
        assert_eq!(subject.center(), [0.0; 3]);
        assert_eq!(subject.extent(), [0.0; 3]);
        assert_eq!(subject.raw_feature_points(), 0);
        subject.set_anchors(11);
        assert_eq!(subject.anchors(), 11);
        subject.set_center([1.0, 2.0, 3.0]);
        assert_eq!(subject.center(), [1.0, 2.0, 3.0]);
        subject.set_extent([1.0, 2.0, 3.0]);
        assert_eq!(subject.extent(), [1.0, 2.0, 3.0]);
        subject.set_raw_feature_points(21);
        assert_eq!(subject.raw_feature_points(), 21);
        assert!(subject.description().contains("ARWorldMap"));

        let mut other = AVAudioApplication::new();
        assert_eq!(other.record_permission(), 0);
        assert!(!other.input_muted());
        assert_eq!(other.microphone_injection_permission(), 0);
        other.set_record_permission(7);
        assert_eq!(other.record_permission(), 7);
        other.set_input_muted(true);
        assert!(other.input_muted());
        assert!(other.is_input_muted());
        other.set_microphone_injection_permission(7);
        assert_eq!(other.microphone_injection_permission(), 7);
        assert!(other.description().contains("AVAudioApplication"));
    }
    #[test]
    fn audio_buffer_and_audio_channel_layout_hold_real_values() {
        let mut subject = AVAudioBuffer::new();
        assert_eq!(subject.format(), 0);
        assert_eq!(subject.frame_capacity(), 0);
        assert_eq!(subject.frame_length(), 0);
        subject.set_format(11);
        assert_eq!(subject.format(), 11);
        subject.set_frame_capacity(17);
        assert_eq!(subject.frame_capacity(), 17);
        subject.set_frame_length(27);
        assert_eq!(subject.frame_length(), 27);
        assert!(subject.description().contains("AVAudioBuffer"));

        let mut other = AVAudioChannelLayout::new();
        assert_eq!(other.layout_tag(), 0);
        assert_eq!(other.channel_count(), 0);
        assert_eq!(other.layout(), 0);
        other.set_layout_tag(7);
        assert_eq!(other.layout_tag(), 7);
        other.set_channel_count(17);
        assert_eq!(other.channel_count(), 17);
        other.set_layout(31);
        assert_eq!(other.layout(), 31);
        assert!(other.description().contains("AVAudioChannelLayout"));
    }

    #[test]
    fn audio_connection_point_and_audio_converter_hold_real_values() {
        let mut subject = AVAudioConnectionPoint::new();
        assert_eq!(subject.node(), 0);
        assert_eq!(subject.bus(), 0);
        subject.set_node(11);
        assert_eq!(subject.node(), 11);
        subject.set_bus(17);
        assert_eq!(subject.bus(), 17);
        assert!(subject.description().contains("AVAudioConnectionPoint"));

        let mut other = AVAudioConverter::new();
        assert_eq!(other.input_format(), 0);
        assert_eq!(other.output_format(), 0);
        assert_eq!(other.prime_method(), 0);
        other.set_input_format(11);
        assert_eq!(other.input_format(), 11);
        other.set_output_format(21);
        assert_eq!(other.output_format(), 21);
        other.set_prime_method(27);
        assert_eq!(other.prime_method(), 27);
        assert!(other.description().contains("AVAudioConverter"));
    }

    #[test]
    fn audio_environment_distance_attenuation_parameters_and_audio_environment_reverb_parameters_hold_real_values() {
        let mut subject = AVAudioEnvironmentDistanceAttenuationParameters::new();
        assert_eq!(subject.distance_attenuation_model(), 0);
        assert_eq!(subject.maximum_distance(), 0.0);
        assert_eq!(subject.reference_distance(), 0.0);
        assert_eq!(subject.rolloff_factor(), 0.0);
        subject.set_distance_attenuation_model(7);
        assert_eq!(subject.distance_attenuation_model(), 7);
        subject.set_maximum_distance(0.5);
        assert_eq!(subject.maximum_distance(), 0.5);
        subject.set_reference_distance(0.5);
        assert_eq!(subject.reference_distance(), 0.5);
        subject.set_rolloff_factor(0.5);
        assert_eq!(subject.rolloff_factor(), 0.5);
        assert!(subject.description().contains("AVAudioEnvironmentDistanceAttenuationParameters"));

        let mut other = AVAudioEnvironmentReverbParameters::new();
        assert_eq!(other.enable(), false);
        assert_eq!(other.filter_parameters(), 0);
        assert_eq!(other.level(), 0.0);
        other.set_enable(true);
        assert_eq!(other.enable(), true);
        other.set_filter_parameters(21);
        assert_eq!(other.filter_parameters(), 21);
        other.set_level(0.5);
        assert_eq!(other.level(), 0.5);
        assert!(other.description().contains("AVAudioEnvironmentReverbParameters"));
    }

    #[test]
    fn audio_file_and_audio_format_hold_real_values() {
        let mut subject = AVAudioFile::new();
        assert_eq!(subject.url(), 0);
        assert_eq!(subject.file_format(), 0);
        assert_eq!(subject.length(), 0);
        assert_eq!(subject.frame_position(), 0);
        subject.set_url(11);
        assert_eq!(subject.url(), 11);
        subject.set_file_format(21);
        assert_eq!(subject.file_format(), 21);
        subject.set_length(7);
        assert_eq!(subject.length(), 7);
        subject.set_frame_position(7);
        assert_eq!(subject.frame_position(), 7);
        assert!(subject.description().contains("AVAudioFile"));

        let mut other = AVAudioFormat::new();
        assert_eq!(other.sample_rate(), 0.0);
        assert_eq!(other.channel_count(), 0);
        assert_eq!(other.common_format(), 0);
        assert_eq!(other.interleaved(), false);
        other.set_sample_rate(0.5);
        assert_eq!(other.sample_rate(), 0.5);
        other.set_channel_count(7);
        assert_eq!(other.channel_count(), 7);
        other.set_common_format(7);
        assert_eq!(other.common_format(), 7);
        other.set_interleaved(true);
        assert_eq!(other.interleaved(), true);
        assert!(other.description().contains("AVAudioFormat"));
    }

    #[test]
    fn audio_mixing_destination_and_audio_node_hold_real_values() {
        let mut subject = AVAudioMixingDestination::new();
        assert_eq!(subject.connection_point(), 0);
        subject.set_connection_point(11);
        assert_eq!(subject.connection_point(), 11);
        assert!(subject.description().contains("AVAudioMixingDestination"));

        let mut other = AVAudioNode::new();
        assert_eq!(other.engine(), 0);
        assert_eq!(other.number_of_inputs(), 0);
        assert_eq!(other.number_of_outputs(), 0);
        assert_eq!(other.latency(), 0.0);
        other.set_engine(21);
        assert_eq!(other.engine(), 21);
        other.set_number_of_inputs(7);
        assert_eq!(other.number_of_inputs(), 7);
        other.set_number_of_outputs(7);
        assert_eq!(other.number_of_outputs(), 7);
        other.set_latency(0.5);
        assert_eq!(other.latency(), 0.5);
        assert!(other.description().contains("AVAudioNode"));
    }

    #[test]
    fn audio_recorder_and_audio_routing_arbiter_hold_real_values() {
        let mut subject = AVAudioRecorder::new();
        assert_eq!(subject.url(), 0);
        assert_eq!(subject.format(), 0);
        assert_eq!(subject.settings(), 0);
        assert_eq!(subject.delegate(), 0);
        assert_eq!(subject.metering_enabled(), false);
        subject.set_url(11);
        assert_eq!(subject.url(), 11);
        subject.set_format(21);
        assert_eq!(subject.format(), 21);
        subject.set_settings(31);
        assert_eq!(subject.settings(), 31);
        subject.set_delegate(41);
        assert_eq!(subject.delegate(), 41);
        subject.set_metering_enabled(true);
        assert_eq!(subject.metering_enabled(), true);
        assert_eq!(subject.is_metering_enabled(), true);
        assert!(subject.description().contains("AVAudioRecorder"));

        let mut other = AVAudioRoutingArbiter::new();
        assert_eq!(other.category(), 0);
        other.set_category(7);
        assert_eq!(other.category(), 7);
        assert!(other.description().contains("AVAudioRoutingArbiter"));
    }


    #[test]
    fn audio_sequencer_and_audio_session_capability_hold_real_values() {
        let mut subject = AVAudioSequencer::new();
        assert_eq!(subject.rate(), 0.0);
        assert_eq!(subject.current_position_in_beats(), 0.0);
        assert_eq!(subject.playing(), false);
        assert_eq!(subject.user_info(), 0);
        subject.set_rate(1.5);
        assert_eq!(subject.rate(), 1.5);
        subject.set_current_position_in_beats(8.0);
        assert_eq!(subject.current_position_in_beats(), 8.0);
        subject.set_playing(true);
        assert_eq!(subject.playing(), true);
        assert_eq!(subject.is_playing(), true);
        subject.set_user_info(41);
        assert_eq!(subject.user_info(), 41);
        assert!(subject.description().contains("AVAudioSequencer"));

        let mut other = AVAudioSessionCapability::new();
        assert_eq!(other.enabled(), false);
        assert_eq!(other.supported(), false);
        other.set_enabled(true);
        assert_eq!(other.enabled(), true);
        assert_eq!(other.is_enabled(), true);
        other.set_supported(true);
        assert_eq!(other.supported(), true);
        assert_eq!(other.is_supported(), true);
        assert!(other.description().contains("AVAudioSessionCapability"));
    }

    #[test]
    fn audio_session_channel_description_and_audio_session_data_source_description_hold_real_values() {
        let mut subject = AVAudioSessionChannelDescription::new();
        assert_eq!(subject.channel_label(), 0);
        assert_eq!(subject.channel_name(), 0);
        assert_eq!(subject.channel_number(), 0);
        assert_eq!(subject.owning_port_uid(), 0);
        subject.set_channel_label(7);
        assert_eq!(subject.channel_label(), 7);
        subject.set_channel_name(11);
        assert_eq!(subject.channel_name(), 11);
        subject.set_channel_number(2);
        assert_eq!(subject.channel_number(), 2);
        subject.set_owning_port_uid(21);
        assert_eq!(subject.owning_port_uid(), 21);
        assert!(subject.description().contains("AVAudioSessionChannelDescription"));

        let mut other = AVAudioSessionDataSourceDescription::new();
        assert_eq!(other.data_source_id(), 0);
        assert_eq!(other.data_source_name(), 0);
        assert_eq!(other.location(), 0);
        assert_eq!(other.orientation(), 0);
        assert_eq!(other.preferred_polar_pattern(), 0);
        assert_eq!(other.selected_polar_pattern(), 0);
        assert_eq!(other.supported_polar_patterns(), 0);
        other.set_data_source_id(31);
        assert_eq!(other.data_source_id(), 31);
        other.set_data_source_name(41);
        assert_eq!(other.data_source_name(), 41);
        other.set_location(3);
        assert_eq!(other.location(), 3);
        other.set_orientation(4);
        assert_eq!(other.orientation(), 4);
        assert_eq!(other.set_preferred_polar_pattern(5), true);
        assert_eq!(other.preferred_polar_pattern(), 5);
        other.set_selected_polar_pattern(6);
        assert_eq!(other.selected_polar_pattern(), 6);
        other.set_supported_polar_patterns(51);
        assert_eq!(other.supported_polar_patterns(), 51);
        assert!(other.description().contains("AVAudioSessionDataSourceDescription"));
    }

    #[test]
    fn audio_session_port_description_and_audio_session_port_extension_bluetooth_microphone_hold_real_values() {
        let mut subject = AVAudioSessionPortDescription::new();
        assert_eq!(subject.uid(), 0);
        assert_eq!(subject.bluetooth_microphone_extension(), 0);
        assert_eq!(subject.channels(), 0);
        assert_eq!(subject.data_sources(), 0);
        assert_eq!(subject.has_hardware_voice_call_processing(), false);
        assert_eq!(subject.spatial_audio_enabled(), false);
        assert_eq!(subject.is_spatial_audio_enabled(), false);
        assert_eq!(subject.port_name(), 0);
        assert_eq!(subject.port_type(), 0);
        assert_eq!(subject.preferred_data_source(), 0);
        assert_eq!(subject.selected_data_source(), 0);
        subject.set_uid(11);
        assert_eq!(subject.uid(), 11);
        subject.set_bluetooth_microphone_extension(21);
        assert_eq!(subject.bluetooth_microphone_extension(), 21);
        subject.set_channels(31);
        assert_eq!(subject.channels(), 31);
        subject.set_data_sources(41);
        assert_eq!(subject.data_sources(), 41);
        subject.set_has_hardware_voice_call_processing(true);
        assert_eq!(subject.has_hardware_voice_call_processing(), true);
        subject.set_spatial_audio_enabled(true);
        assert_eq!(subject.spatial_audio_enabled(), true);
        assert_eq!(subject.is_spatial_audio_enabled(), true);
        subject.set_port_name(51);
        assert_eq!(subject.port_name(), 51);
        subject.set_port_type(61);
        assert_eq!(subject.port_type(), 61);
        assert_eq!(subject.set_preferred_data_source(71), true);
        assert_eq!(subject.preferred_data_source(), 71);
        assert_eq!(subject.set_preferred_data_source(0), true);
        assert_eq!(subject.preferred_data_source(), 0);
        subject.set_selected_data_source(81);
        assert_eq!(subject.selected_data_source(), 81);
        assert!(subject.description().contains("AVAudioSessionPortDescription"));

        let mut other = AVAudioSessionPortExtensionBluetoothMicrophone::new();
        assert_eq!(other.far_field_capture(), 0);
        assert_eq!(other.high_quality_recording(), 0);
        other.set_far_field_capture(91);
        assert_eq!(other.far_field_capture(), 91);
        other.set_high_quality_recording(101);
        assert_eq!(other.high_quality_recording(), 101);
        other.set_far_field_capture(0);
        assert_eq!(other.far_field_capture(), 0);
        assert!(other.description().contains("AVAudioSessionPortExtensionBluetoothMicrophone"));
    }

    #[test]
    fn audio_session_route_description_and_audio_time_hold_real_values() {
        let mut subject = AVAudioSessionRouteDescription::new();
        assert_eq!(subject.inputs(), 0);
        assert_eq!(subject.outputs(), 0);
        subject.set_inputs(11);
        assert_eq!(subject.inputs(), 11);
        subject.set_outputs(21);
        assert_eq!(subject.outputs(), 21);
        subject.set_inputs(0);
        assert_eq!(subject.inputs(), 0);
        assert!(subject.description().contains("AVAudioSessionRouteDescription"));

        let mut other = AVAudioTime::new();
        assert_eq!(other.host_time(), 0);
        assert_eq!(other.sample_time(), 0);
        assert_eq!(other.sample_rate(), 0.0);
        assert_eq!(other.host_time_valid(), false);
        assert_eq!(other.is_host_time_valid(), false);
        assert_eq!(other.sample_time_valid(), false);
        assert_eq!(other.is_sample_time_valid(), false);
        other.set_host_time(1_100_000_000);
        assert_eq!(other.host_time(), 1_100_000_000);
        assert_eq!(other.is_host_time_valid(), true);
        other.set_sample_time(48_000);
        assert_eq!(other.sample_time(), 48_000);
        assert_eq!(other.is_sample_time_valid(), true);
        other.set_sample_rate(48_000.0);
        assert_eq!(other.sample_rate(), 48_000.0);
        let by_host = AVAudioTime::with_host_time(2_000_000_000);
        assert_eq!(by_host.host_time(), 2_000_000_000);
        assert_eq!(by_host.is_sample_time_valid(), false);
        let by_sample = AVAudioTime::with_sample_time(96_000, 48_000.0);
        assert_eq!(by_sample.sample_time(), 96_000);
        assert_eq!(by_sample.sample_rate(), 48_000.0);
        assert_eq!(by_sample.is_host_time_valid(), false);
        let both = AVAudioTime::with_host_time_sample_time(3_000_000_000, 144_000, 48_000.0);
        assert_eq!(both.host_time(), 3_000_000_000);
        assert_eq!(both.sample_time(), 144_000);
        assert_eq!(both.extrapolate_time_from_anchor(&other), both);
        assert_eq!(AVAudioTime::host_time_for_seconds(2.0), 2_000_000_000);
        assert_eq!(AVAudioTime::host_time_for_seconds(-1.0), 0);
        assert_eq!(AVAudioTime::seconds_for_host_time(2_000_000_000), 2.0);
        other.set_host_time_valid(false);
        assert_eq!(other.is_host_time_valid(), false);
        assert!(other.description().contains("AVAudioTime"));
    }



    #[test]
    fn audio_unit_component_and_audio_unit_component_manager_hold_real_values() {
        let mut subject = AVAudioUnitComponent::new();
        assert_eq!(subject.name(), 0);
        assert_eq!(subject.version(), 0);
        assert_eq!(subject.has_custom_view(), false);
        assert_eq!(subject.is_sandbox_safe(), false);
        assert_eq!(subject.audio_component_description(), [0; 5]);
        subject.set_name(11);
        assert_eq!(subject.name(), 11);
        subject.set_manufacturer_name(21);
        assert_eq!(subject.manufacturer_name(), 21);
        subject.set_type_name(31);
        assert_eq!(subject.type_name(), 31);
        subject.set_localized_type_name(41);
        assert_eq!(subject.localized_type_name(), 41);
        subject.set_version(0x00010203);
        assert_eq!(subject.version(), 0x00010203);
        subject.set_version_string(51);
        assert_eq!(subject.version_string(), 51);
        subject.set_component_url(61);
        assert_eq!(subject.component_url(), 61);
        subject.set_icon_url(71);
        assert_eq!(subject.icon_url(), 71);
        subject.set_icon(81);
        assert_eq!(subject.icon(), 81);
        subject.set_all_tag_names(91);
        assert_eq!(subject.all_tag_names(), 91);
        subject.set_user_tag_names(101);
        assert_eq!(subject.user_tag_names(), 101);
        subject.set_available_architectures(111);
        assert_eq!(subject.available_architectures(), 111);
        subject.set_configuration_dictionary(121);
        assert_eq!(subject.configuration_dictionary(), 121);
        subject.set_audio_component(131);
        assert_eq!(subject.audio_component(), 131);
        subject.set_has_custom_view(true);
        assert_eq!(subject.has_custom_view(), true);
        subject.set_has_midi_input(true);
        assert_eq!(subject.has_midi_input(), true);
        subject.set_has_midi_output(true);
        assert_eq!(subject.has_midi_output(), true);
        subject.set_sandbox_safe(true);
        assert_eq!(subject.sandbox_safe(), true);
        assert_eq!(subject.is_sandbox_safe(), true);
        subject.set_passes_au_val(true);
        assert_eq!(subject.passes_au_val(), true);
        subject.set_component_type(1);
        subject.set_component_sub_type(2);
        subject.set_component_manufacturer(3);
        subject.set_component_flags(4);
        subject.set_component_flags_mask(5);
        assert_eq!(subject.audio_component_description(), [1, 2, 3, 4, 5]);
        assert_eq!(subject.supports_number_input_channels(2, 2), true);
        assert_eq!(subject.supports_number_input_channels(-1, 2), false);
        assert_eq!(subject.supports_number_input_channels(2, 99), false);
        subject.set_name(0);
        assert_eq!(subject.name(), 0);
        assert!(subject.description().contains("AVAudioUnitComponent"));

        let mut other = AVAudioUnitComponentManager::new();
        assert_eq!(other.components(), 0);
        assert_eq!(other.tag_names(), 0);
        assert_eq!(other.standard_localized_tag_names(), 0);
        assert_eq!(other.registrations_changed_notification(), 0);
        assert_eq!(other.components_matching(7), 0);
        other.set_components(141);
        assert_eq!(other.components(), 141);
        other.set_tag_names(151);
        assert_eq!(other.tag_names(), 151);
        other.set_standard_localized_tag_names(161);
        assert_eq!(other.standard_localized_tag_names(), 161);
        other.set_registrations_changed_notification(171);
        assert_eq!(other.registrations_changed_notification(), 171);
        assert_eq!(other.components_matching(7), 141);
        assert_eq!(other.components_matching_description([1, 2, 3, 4, 5]), 141);
        assert_eq!(other.components_matching_predicate(7), 141);
        assert_eq!(other.components_passing_test(7), 141);
        other.set_components(0);
        assert_eq!(other.components_matching(7), 0);
        assert!(other.description().contains("AVAudioUnitComponentManager"));
    }

    #[test]
    fn audio_unit_eq_filter_parameters_and_midi_player_hold_real_values() {
        let mut subject = AVAudioUnitEQFilterParameters::new();
        assert_eq!(subject.filter_type(), 0);
        assert_eq!(subject.frequency(), 0.0);
        assert_eq!(subject.bandwidth(), 0.0);
        assert_eq!(subject.gain(), 0.0);
        assert_eq!(subject.bypass(), false);
        assert_eq!(subject.is_bypass(), false);
        subject.set_filter_type(3);
        assert_eq!(subject.filter_type(), 3);
        subject.set_frequency(1000.0);
        assert_eq!(subject.frequency(), 1000.0);
        subject.set_bandwidth(0.5);
        assert_eq!(subject.bandwidth(), 0.5);
        subject.set_gain(-6.0);
        assert_eq!(subject.gain(), -6.0);
        subject.set_bypass(true);
        assert_eq!(subject.bypass(), true);
        assert_eq!(subject.is_bypass(), true);
        subject.set_bypass(false);
        assert_eq!(subject.bypass(), false);
        subject.set_frequency(0.0);
        assert_eq!(subject.frequency(), 0.0);
        assert!(subject.description().contains("AVAudioUnitEQFilterParameters"));

        let mut other = AVMIDIPlayer::new();
        assert_eq!(other.contents_url(), 0);
        assert_eq!(other.data(), 0);
        assert_eq!(other.sound_bank_url(), 0);
        assert_eq!(other.duration(), 0.0);
        assert_eq!(other.rate(), 1.0);
        assert_eq!(other.current_position(), 0.0);
        assert_eq!(other.playing(), false);
        assert_eq!(other.is_playing(), false);
        assert_eq!(other.prepared(), false);
        other.set_contents_url(11);
        assert_eq!(other.contents_url(), 11);
        other.set_data(21);
        assert_eq!(other.data(), 21);
        other.set_sound_bank_url(31);
        assert_eq!(other.sound_bank_url(), 31);
        other.set_duration(60.0);
        assert_eq!(other.duration(), 60.0);
        other.set_rate(1.5);
        assert_eq!(other.rate(), 1.5);
        other.set_current_position(12.5);
        assert_eq!(other.current_position(), 12.5);
        other.prepare_to_play();
        assert_eq!(other.prepared(), true);
        other.play(41);
        assert_eq!(other.playing(), true);
        assert_eq!(other.is_playing(), true);
        assert_eq!(other.completion_handler(), 41);
        other.stop();
        assert_eq!(other.playing(), false);
        assert_eq!(other.is_playing(), false);
        other.set_contents_url(0);
        assert_eq!(other.contents_url(), 0);
        assert!(other.description().contains("AVMIDIPlayer"));
    }


    #[test]
    fn music_event_and_music_track_hold_real_values() {
        let mut subject = AVMusicEvent::new();
        assert_eq!(subject.data(), 0);
        assert_eq!(subject.size_in_bytes(), 0);
        subject.set_data(11);
        assert_eq!(subject.data(), 11);
        subject.set_size_in_bytes(64);
        assert_eq!(subject.size_in_bytes(), 64);
        subject.set_data(0);
        assert_eq!(subject.data(), 0);
        subject.set_size_in_bytes(0);
        assert_eq!(subject.size_in_bytes(), 0);
        assert!(subject.description().contains("AVMusicEvent"));

        let mut other = AVMusicTrack::new();
        assert_eq!(other.destination_audio_unit(), 0);
        assert_eq!(other.destination_midi_endpoint(), 0);
        assert_eq!(other.length_in_beats(), 0.0);
        assert_eq!(other.length_in_seconds(), 0.0);
        assert_eq!(other.loop_range(), (0.0, 0.0));
        assert_eq!(other.looping_enabled(), false);
        assert_eq!(other.is_looping_enabled(), false);
        assert_eq!(other.muted(), false);
        assert_eq!(other.is_muted(), false);
        assert_eq!(other.soloed(), false);
        assert_eq!(other.is_soloed(), false);
        assert_eq!(other.number_of_loops(), 0);
        assert_eq!(other.offset_time(), 0.0);
        assert_eq!(other.time_resolution(), 0);
        assert_eq!(other.uses_automated_parameters(), false);
        assert_eq!(other.event_count(), 0);
        other.set_destination_audio_unit(21);
        assert_eq!(other.destination_audio_unit(), 21);
        other.set_destination_midi_endpoint(31);
        assert_eq!(other.destination_midi_endpoint(), 31);
        other.set_length_in_beats(16.0);
        assert_eq!(other.length_in_beats(), 16.0);
        other.set_length_in_seconds(8.0);
        assert_eq!(other.length_in_seconds(), 8.0);
        other.set_loop_range(4.0, 2.0);
        assert_eq!(other.loop_range(), (4.0, 2.0));
        other.set_looping_enabled(true);
        assert_eq!(other.looping_enabled(), true);
        assert_eq!(other.is_looping_enabled(), true);
        other.set_muted(true);
        assert_eq!(other.muted(), true);
        assert_eq!(other.is_muted(), true);
        other.set_soloed(true);
        assert_eq!(other.soloed(), true);
        assert_eq!(other.is_soloed(), true);
        other.set_number_of_loops(3);
        assert_eq!(other.number_of_loops(), 3);
        other.set_offset_time(0.5);
        assert_eq!(other.offset_time(), 0.5);
        other.set_time_resolution(480);
        assert_eq!(other.time_resolution(), 480);
        other.set_uses_automated_parameters(true);
        assert_eq!(other.uses_automated_parameters(), true);
        other.add_event_at_beat(41, 1.5);
        assert_eq!(other.event_count(), 1);
        assert_eq!(other.last_event(), 41);
        assert_eq!(other.last_event_beat(), 1.5);
        other.add_event_at(51, 2.5);
        assert_eq!(other.event_count(), 2);
        assert_eq!(other.last_event(), 51);
        other.clear_events_in_range(0.0, 16.0);
        assert_eq!(other.event_count(), 0);
        assert_eq!(other.last_event(), 0);
        other.set_muted(false);
        assert_eq!(other.muted(), false);
        other.set_destination_audio_unit(0);
        assert_eq!(other.destination_audio_unit(), 0);
        assert!(other.description().contains("AVMusicTrack"));
    }


    #[test]
    fn speech_synthesis_marker_and_speech_synthesis_provider_request_hold_real_values() {
        let mut subject = AVSpeechSynthesisMarker::new();
        assert_eq!(subject.mark(), 0);
        assert_eq!(subject.text_range(), (0, 0));
        assert_eq!(subject.byte_sample_offset(), 0);
        assert_eq!(subject.bookmark_name(), 0);
        assert_eq!(subject.phoneme(), 0);
        subject.set_mark(1);
        assert_eq!(subject.mark(), 1);
        subject.set_text_range(2, 5);
        assert_eq!(subject.text_range(), (2, 5));
        subject.set_byte_sample_offset(4096);
        assert_eq!(subject.byte_sample_offset(), 4096);
        subject.set_bookmark_name(11);
        assert_eq!(subject.bookmark_name(), 11);
        subject.set_phoneme(21);
        assert_eq!(subject.phoneme(), 21);
        let word = AVSpeechSynthesisMarker::new_word_range(0, 4, 128);
        assert_eq!(word.mark(), 0);
        assert_eq!(word.text_range(), (0, 4));
        assert_eq!(word.byte_sample_offset(), 128);
        let sentence = AVSpeechSynthesisMarker::new_sentence_range(0, 9, 256);
        assert_eq!(sentence.mark(), 1);
        let paragraph = AVSpeechSynthesisMarker::new_paragraph_range(0, 20, 512);
        assert_eq!(paragraph.mark(), 2);
        let bookmark = AVSpeechSynthesisMarker::new_bookmark(31, 768);
        assert_eq!(bookmark.mark(), 3);
        assert_eq!(bookmark.bookmark_name(), 31);
        assert_eq!(bookmark.byte_sample_offset(), 768);
        let phoneme = AVSpeechSynthesisMarker::new_phoneme(41, 1024);
        assert_eq!(phoneme.mark(), 4);
        assert_eq!(phoneme.phoneme(), 41);
        let typed = AVSpeechSynthesisMarker::new_marker(2, 6, 3, 2048);
        assert_eq!(typed.mark(), 2);
        assert_eq!(typed.text_range(), (6, 3));
        subject.set_bookmark_name(0);
        assert_eq!(subject.bookmark_name(), 0);
        subject.set_phoneme(0);
        assert_eq!(subject.phoneme(), 0);
        assert!(subject.description().contains("AVSpeechSynthesisMarker"));

        let mut other = AVSpeechSynthesisProviderRequest::new();
        assert_eq!(other.ssml_representation(), 0);
        assert_eq!(other.voice(), 0);
        other.set_ssml_representation(11);
        assert_eq!(other.ssml_representation(), 11);
        other.set_voice(21);
        assert_eq!(other.voice(), 21);
        let made = AVSpeechSynthesisProviderRequest::new_with_ssml(31, 41);
        assert_eq!(made.ssml_representation(), 31);
        assert_eq!(made.voice(), 41);
        other.set_ssml_representation(0);
        assert_eq!(other.ssml_representation(), 0);
        other.set_voice(0);
        assert_eq!(other.voice(), 0);
        assert!(other.description().contains("AVSpeechSynthesisProviderRequest"));
    }

    #[test]
    fn speech_synthesis_provider_voice_holds_real_values() {
        let mut subject = AVSpeechSynthesisProviderVoice::new();
        assert_eq!(subject.name(), 0);
        assert_eq!(subject.identifier(), 0);
        assert_eq!(subject.primary_languages(), 0);
        assert_eq!(subject.supported_languages(), 0);
        assert_eq!(subject.age(), 0);
        assert_eq!(subject.gender(), 0);
        assert_eq!(subject.version(), 0);
        assert_eq!(subject.voice_size(), 0);
        assert_eq!(subject.update_count(), 0);
        subject.set_name(11);
        assert_eq!(subject.name(), 11);
        subject.set_identifier(21);
        assert_eq!(subject.identifier(), 21);
        subject.set_primary_languages(31);
        assert_eq!(subject.primary_languages(), 31);
        subject.set_supported_languages(41);
        assert_eq!(subject.supported_languages(), 41);
        subject.set_age(2);
        assert_eq!(subject.age(), 2);
        subject.set_gender(1);
        assert_eq!(subject.gender(), 1);
        subject.set_version(51);
        assert_eq!(subject.version(), 51);
        subject.set_voice_size(3);
        assert_eq!(subject.voice_size(), 3);
        subject.update_speech_voices();
        assert_eq!(subject.update_count(), 1);
        let made = AVSpeechSynthesisProviderVoice::new_with_name(61, 71, 81, 91);
        assert_eq!(made.name(), 61);
        assert_eq!(made.identifier(), 71);
        assert_eq!(made.primary_languages(), 81);
        assert_eq!(made.supported_languages(), 91);
        subject.set_name(0);
        assert_eq!(subject.name(), 0);
        subject.set_identifier(0);
        assert_eq!(subject.identifier(), 0);
        assert!(subject.description().contains("AVSpeechSynthesisProviderVoice"));
    }

}
