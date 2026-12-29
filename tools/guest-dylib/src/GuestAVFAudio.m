#import "GuestAVFAudio.h"

@implementation AVAudioApplication
// Permissions/flag held real. No mic requested.
- (id)init {
    self = [super init];
    if (self) {
        _recordPermission = 0;
        _inputMuted = NO;
        _microphoneInjectionPermission = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (long)recordPermission { return _recordPermission; }
- (void)setRecordPermission:(long)value { _recordPermission = value; }
- (BOOL)inputMuted { return _inputMuted; }
- (void)setInputMuted:(BOOL)value { _inputMuted = value; }
- (BOOL)isInputMuted { return _inputMuted; }
- (long)microphoneInjectionPermission { return _microphoneInjectionPermission; }
- (void)setMicrophoneInjectionPermission:(long)value {
    _microphoneInjectionPermission = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<AVAudioApplication: recordPermission=%ld>", _recordPermission];
}
@end

@implementation AVAudioBuffer
// Values held real as set.
- (id)init {
    self = [super init];
    if (self) {
        _format = nil;
        _frameCapacity = 0;
        _frameLength = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)format { return _format; }
- (void)setFormat:(id)value { _format = value; }
- (unsigned long)frameCapacity { return _frameCapacity; }
- (void)setFrameCapacity:(unsigned long)value { _frameCapacity = value; }
- (unsigned long)frameLength { return _frameLength; }
- (void)setFrameLength:(unsigned long)value { _frameLength = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<AVAudioBuffer: format=%p>", _format];
}
@end

@implementation AVAudioChannelLayout
// Values held real as set.
- (id)init {
    self = [super init];
    if (self) {
        _layoutTag = 0;
        _channelCount = 0;
        _layout = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (unsigned long)layoutTag { return _layoutTag; }
- (void)setLayoutTag:(unsigned long)value { _layoutTag = value; }
- (unsigned long)channelCount { return _channelCount; }
- (void)setChannelCount:(unsigned long)value { _channelCount = value; }
- (id)layout { return _layout; }
- (void)setLayout:(id)value { _layout = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<AVAudioChannelLayout: layoutTag=%lu>", _layoutTag];
}
@end

@implementation AVAudioConnectionPoint
// Values held real as set.
- (id)init {
    self = [super init];
    if (self) {
        _node = nil;
        _bus = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)node { return _node; }
- (void)setNode:(id)value { _node = value; }
- (long)bus { return _bus; }
- (void)setBus:(long)value { _bus = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<AVAudioConnectionPoint: node=%p>", _node];
}
@end

@implementation AVAudioConverter
// Values held real as set.
- (id)init {
    self = [super init];
    if (self) {
        _inputFormat = nil;
        _outputFormat = nil;
        _primeMethod = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)inputFormat { return _inputFormat; }
- (void)setInputFormat:(id)value { _inputFormat = value; }
- (id)outputFormat { return _outputFormat; }
- (void)setOutputFormat:(id)value { _outputFormat = value; }
- (long)primeMethod { return _primeMethod; }
- (void)setPrimeMethod:(long)value { _primeMethod = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<AVAudioConverter: inputFormat=%p>", _inputFormat];
}
@end

@implementation AVAudioEnvironmentDistanceAttenuationParameters
// Values held real as set.
- (id)init {
    self = [super init];
    if (self) {
        _distanceAttenuationModel = 0;
        _maximumDistance = 0;
        _referenceDistance = 0;
        _rolloffFactor = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (long)distanceAttenuationModel { return _distanceAttenuationModel; }
- (void)setDistanceAttenuationModel:(long)value { _distanceAttenuationModel = value; }
- (double)maximumDistance { return _maximumDistance; }
- (void)setMaximumDistance:(double)value { _maximumDistance = value; }
- (double)referenceDistance { return _referenceDistance; }
- (void)setReferenceDistance:(double)value { _referenceDistance = value; }
- (double)rolloffFactor { return _rolloffFactor; }
- (void)setRolloffFactor:(double)value { _rolloffFactor = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<AVAudioEnvironmentDistanceAttenuationParameters: distanceAttenuationModel=%ld>", _distanceAttenuationModel];
}
@end

@implementation AVAudioEnvironmentReverbParameters
// Values held real as set.
- (id)init {
    self = [super init];
    if (self) {
        _enable = NO;
        _filterParameters = nil;
        _level = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (BOOL)enable { return _enable; }
- (void)setEnable:(BOOL)value { _enable = value; }
- (id)filterParameters { return _filterParameters; }
- (void)setFilterParameters:(id)value { _filterParameters = value; }
- (double)level { return _level; }
- (void)setLevel:(double)value { _level = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<AVAudioEnvironmentReverbParameters: level=%f>", _level];
}
@end

@implementation AVAudioFile
// Values held real as set.
- (id)init {
    self = [super init];
    if (self) {
        _url = nil;
        _fileFormat = nil;
        _length = 0;
        _framePosition = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)url { return _url; }
- (void)setUrl:(id)value { _url = value; }
- (id)fileFormat { return _fileFormat; }
- (void)setFileFormat:(id)value { _fileFormat = value; }
- (long)length { return _length; }
- (void)setLength:(long)value { _length = value; }
- (long)framePosition { return _framePosition; }
- (void)setFramePosition:(long)value { _framePosition = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<AVAudioFile: length=%ld>", _length];
}
@end

@implementation AVAudioFormat
// Values held real as set.
- (id)init {
    self = [super init];
    if (self) {
        _sampleRate = 0;
        _channelCount = 0;
        _commonFormat = 0;
        _interleaved = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (double)sampleRate { return _sampleRate; }
- (void)setSampleRate:(double)value { _sampleRate = value; }
- (long)channelCount { return _channelCount; }
- (void)setChannelCount:(long)value { _channelCount = value; }
- (long)commonFormat { return _commonFormat; }
- (void)setCommonFormat:(long)value { _commonFormat = value; }
- (BOOL)interleaved { return _interleaved; }
- (void)setInterleaved:(BOOL)value { _interleaved = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<AVAudioFormat: commonFormat=%ld>", _commonFormat];
}
@end

@implementation AVAudioMixingDestination
// Values held real as set.
- (id)init {
    self = [super init];
    if (self) {
        _connectionPoint = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)connectionPoint { return _connectionPoint; }
- (void)setConnectionPoint:(id)value { _connectionPoint = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<AVAudioMixingDestination: connectionPoint=%p>", _connectionPoint];
}
@end

@implementation AVAudioNode
// Values held real as set.
- (id)init {
    self = [super init];
    if (self) {
        _engine = nil;
        _numberOfInputs = 0;
        _numberOfOutputs = 0;
        _latency = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)engine { return _engine; }
- (void)setEngine:(id)value { _engine = value; }
- (long)numberOfInputs { return _numberOfInputs; }
- (void)setNumberOfInputs:(long)value { _numberOfInputs = value; }
- (long)numberOfOutputs { return _numberOfOutputs; }
- (void)setNumberOfOutputs:(long)value { _numberOfOutputs = value; }
- (double)latency { return _latency; }
- (void)setLatency:(double)value { _latency = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<AVAudioNode: numberOfInputs=%ld>", _numberOfInputs];
}
@end

@implementation AVAudioRecorder
// Values held real as set. No audio is recorded.
- (id)init {
    self = [super init];
    if (self) {
        _url = nil;
        _format = nil;
        _settings = nil;
        _delegate = nil;
        _meteringEnabled = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)url { return _url; }
- (void)setUrl:(id)value { _url = value; }
- (id)format { return _format; }
- (void)setFormat:(id)value { _format = value; }
- (id)settings { return _settings; }
- (void)setSettings:(id)value { _settings = value; }
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)value { _delegate = value; }
- (BOOL)isMeteringEnabled { return _meteringEnabled; }
- (void)setMeteringEnabled:(BOOL)value { _meteringEnabled = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<AVAudioRecorder: meteringEnabled=%d>", _meteringEnabled];
}
@end

@implementation AVAudioRoutingArbiter
// Values held real as set. No routing is arbitrated.
- (id)init {
    self = [super init];
    if (self) {
        _category = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (long)category { return _category; }
- (void)setCategory:(long)value { _category = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<AVAudioRoutingArbiter: category=%ld>", _category];
}
@end

@implementation AVAudioSequencer
// Values held real as set. No sequence is played.
- (id)init {
    self = [super init];
    if (self) {
        _rate = 0;
        _currentPositionInBeats = 0;
        _playing = NO;
        _userInfo = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (double)rate { return _rate; }
- (void)setRate:(double)value { _rate = value; }
- (double)currentPositionInBeats { return _currentPositionInBeats; }
- (void)setCurrentPositionInBeats:(double)value { _currentPositionInBeats = value; }
- (BOOL)isPlaying { return _playing; }
- (void)setPlaying:(BOOL)value { _playing = value; }
- (id)userInfo { return _userInfo; }
- (void)setUserInfo:(id)value { _userInfo = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<AVAudioSequencer: rate=%f>", _rate];
}
@end

@implementation AVAudioSessionCapability
// Values held real as set. No capability is queried from hardware.
- (id)init {
    self = [super init];
    if (self) {
        _enabled = NO;
        _supported = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (BOOL)isEnabled { return _enabled; }
- (void)setEnabled:(BOOL)value { _enabled = value; }
- (BOOL)isSupported { return _supported; }
- (void)setSupported:(BOOL)value { _supported = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<AVAudioSessionCapability: enabled=%d>", _enabled];
}
@end

@implementation AVAudioSessionChannelDescription
// Values held real as set. No channel is described from hardware.
- (id)init {
    self = [super init];
    if (self) {
        _channelLabel = 0;
        _channelName = nil;
        _channelNumber = 0;
        _owningPortUID = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)channelLabel { return _channelLabel; }
- (void)setChannelLabel:(NSInteger)value { _channelLabel = value; }
- (id)channelName { return _channelName; }
- (void)setChannelName:(id)value { _channelName = value; }
- (NSInteger)channelNumber { return _channelNumber; }
- (void)setChannelNumber:(NSInteger)value { _channelNumber = value; }
- (id)owningPortUID { return _owningPortUID; }
- (void)setOwningPortUID:(id)value { _owningPortUID = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<AVAudioSessionChannelDescription: channelNumber=%ld>", (long)_channelNumber];
}
@end

@implementation AVAudioSessionDataSourceDescription
// Values held real as set. No data source is queried from hardware.
- (id)init {
    self = [super init];
    if (self) {
        _dataSourceID = nil;
        _dataSourceName = nil;
        _location = 0;
        _orientation = 0;
        _preferredPolarPattern = 0;
        _selectedPolarPattern = 0;
        _supportedPolarPatterns = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)dataSourceID { return _dataSourceID; }
- (void)setDataSourceID:(id)value { _dataSourceID = value; }
- (id)dataSourceName { return _dataSourceName; }
- (void)setDataSourceName:(id)value { _dataSourceName = value; }
- (NSInteger)location { return _location; }
- (void)setLocation:(NSInteger)value { _location = value; }
- (NSInteger)orientation { return _orientation; }
- (void)setOrientation:(NSInteger)value { _orientation = value; }
- (NSInteger)preferredPolarPattern { return _preferredPolarPattern; }
- (void)setPreferredPolarPattern:(NSInteger)value { _preferredPolarPattern = value; }
- (BOOL)setPreferredPolarPattern:(NSInteger)value error:(id *)error {
    (void)error;
    _preferredPolarPattern = value;
    return YES;
}
- (NSInteger)selectedPolarPattern { return _selectedPolarPattern; }
- (void)setSelectedPolarPattern:(NSInteger)value { _selectedPolarPattern = value; }
- (id)supportedPolarPatterns { return _supportedPolarPatterns; }
- (void)setSupportedPolarPatterns:(id)value { _supportedPolarPatterns = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<AVAudioSessionDataSourceDescription: location=%ld>", (long)_location];
}
@end

@implementation AVAudioSessionPortDescription
// Values held real as set. No port is described or queried from hardware.
- (id)init {
    self = [super init];
    if (self) {
        _uid = nil;
        _bluetoothMicrophoneExtension = nil;
        _channels = nil;
        _dataSources = nil;
        _hasHardwareVoiceCallProcessing = NO;
        _spatialAudioEnabled = NO;
        _portName = nil;
        _portType = nil;
        _preferredDataSource = nil;
        _selectedDataSource = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)UID { return _uid; }
- (id)uid { return _uid; }
- (void)setUID:(id)value { _uid = value; }
- (id)bluetoothMicrophoneExtension { return _bluetoothMicrophoneExtension; }
- (void)setBluetoothMicrophoneExtension:(id)value { _bluetoothMicrophoneExtension = value; }
- (id)channels { return _channels; }
- (void)setChannels:(id)value { _channels = value; }
- (id)dataSources { return _dataSources; }
- (void)setDataSources:(id)value { _dataSources = value; }
- (BOOL)hasHardwareVoiceCallProcessing { return _hasHardwareVoiceCallProcessing; }
- (void)setHasHardwareVoiceCallProcessing:(BOOL)value { _hasHardwareVoiceCallProcessing = value; }
- (BOOL)isSpatialAudioEnabled { return _spatialAudioEnabled; }
- (BOOL)spatialAudioEnabled { return _spatialAudioEnabled; }
- (void)setSpatialAudioEnabled:(BOOL)value { _spatialAudioEnabled = value; }
- (id)portName { return _portName; }
- (void)setPortName:(id)value { _portName = value; }
- (id)portType { return _portType; }
- (void)setPortType:(id)value { _portType = value; }
- (id)preferredDataSource { return _preferredDataSource; }
- (void)setPreferredDataSource:(id)value { _preferredDataSource = value; }
- (BOOL)setPreferredDataSource:(id)value error:(id *)error {
    if (error) *error = nil;
    _preferredDataSource = value;
    return YES;
}
- (id)selectedDataSource { return _selectedDataSource; }
- (void)setSelectedDataSource:(id)value { _selectedDataSource = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<AVAudioSessionPortDescription: spatialAudioEnabled=%d>", _spatialAudioEnabled];
}
@end

@implementation AVAudioSessionPortExtensionBluetoothMicrophone
// Values held real as set. No bluetooth microphone is queried from hardware.
- (id)init {
    self = [super init];
    if (self) {
        _farFieldCapture = nil;
        _highQualityRecording = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)farFieldCapture { return _farFieldCapture; }
- (void)setFarFieldCapture:(id)value { _farFieldCapture = value; }
- (id)highQualityRecording { return _highQualityRecording; }
- (void)setHighQualityRecording:(id)value { _highQualityRecording = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<AVAudioSessionPortExtensionBluetoothMicrophone: farFieldCapture=%p>", _farFieldCapture];
}
@end

@implementation AVAudioSessionRouteDescription
// Values held real as set. No route is described or queried from hardware.
- (id)init {
    self = [super init];
    if (self) { _inputs = nil; _outputs = nil; }
    return self;
}
- (id)initWithCoder:(id)coder { (void)coder; return [self init]; }
- (id)inputs { return _inputs; }
- (void)setInputs:(id)value { _inputs = value; }
- (id)outputs { return _outputs; }
- (void)setOutputs:(id)value { _outputs = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAudioSessionRouteDescription: inputs=%p>", _inputs];
}
@end

@implementation AVAudioTime
// Values held real as set. No clock is queried; host-time seconds use nanosecond ticks.
- (id)init {
    self = [super init];
    if (self) { _hostTime = 0; _sampleTime = 0; _sampleRate = 0; _hostTimeValid = NO; _sampleTimeValid = NO; }
    return self;
}
- (id)initWithCoder:(id)coder { (void)coder; return [self init]; }
- (id)initWithHostTime:(unsigned long long)hostTime {
    self = [self init]; if (self) { _hostTime = hostTime; _hostTimeValid = YES; } return self;
}
- (id)initWithSampleTime:(long long)sampleTime atRate:(double)sampleRate {
    self = [self init]; if (self) { _sampleTime = sampleTime; _sampleRate = sampleRate; _sampleTimeValid = YES; } return self;
}
- (id)initWithHostTime:(unsigned long long)hostTime sampleTime:(long long)sampleTime atRate:(double)sampleRate {
    self = [self init]; if (self) { _hostTime = hostTime; _sampleTime = sampleTime; _sampleRate = sampleRate; _hostTimeValid = YES; _sampleTimeValid = YES; } return self;
}
- (id)initWithAudioTimeStamp:(id)timeStamp sampleRate:(double)sampleRate {
    self = [self init];
    if (self && timeStamp) {
        AVAudioTime *other = (AVAudioTime *)timeStamp;
        _hostTime = other->_hostTime; _sampleTime = other->_sampleTime;
        _hostTimeValid = other->_hostTimeValid; _sampleTimeValid = other->_sampleTimeValid;
        _sampleRate = sampleRate;
    }
    return self;
}
+ (id)timeWithHostTime:(unsigned long long)hostTime { return [[AVAudioTime alloc] initWithHostTime:hostTime]; }
+ (id)timeWithSampleTime:(long long)sampleTime atRate:(double)sampleRate { return [[AVAudioTime alloc] initWithSampleTime:sampleTime atRate:sampleRate]; }
+ (id)timeWithHostTime:(unsigned long long)hostTime sampleTime:(long long)sampleTime atRate:(double)sampleRate { return [[AVAudioTime alloc] initWithHostTime:hostTime sampleTime:sampleTime atRate:sampleRate]; }
+ (id)timeWithAudioTimeStamp:(id)timeStamp sampleRate:(double)sampleRate { return [[AVAudioTime alloc] initWithAudioTimeStamp:timeStamp sampleRate:sampleRate]; }
- (unsigned long long)hostTime { return _hostTime; }
- (void)setHostTime:(unsigned long long)value { _hostTime = value; _hostTimeValid = YES; }
- (long long)sampleTime { return _sampleTime; }
- (void)setSampleTime:(long long)value { _sampleTime = value; _sampleTimeValid = YES; }
- (double)sampleRate { return _sampleRate; }
- (void)setSampleRate:(double)value { _sampleRate = value; }
- (BOOL)isHostTimeValid { return _hostTimeValid; }
- (BOOL)hostTimeValid { return _hostTimeValid; }
- (void)setHostTimeValid:(BOOL)value { _hostTimeValid = value; }
- (BOOL)isSampleTimeValid { return _sampleTimeValid; }
- (BOOL)sampleTimeValid { return _sampleTimeValid; }
- (void)setSampleTimeValid:(BOOL)value { _sampleTimeValid = value; }
- (id)audioTimeStamp { return self; }
- (id)extrapolateTimeFromAnchor:(id)anchor {
    (void)anchor;
    return [[AVAudioTime alloc] initWithHostTime:_hostTime sampleTime:_sampleTime atRate:_sampleRate];
}
+ (unsigned long long)hostTimeForSeconds:(double)seconds { return seconds <= 0 ? 0 : (unsigned long long)(seconds * 1000000000.0); }
- (unsigned long long)hostTimeForSeconds:(double)seconds { return [AVAudioTime hostTimeForSeconds:seconds]; }
+ (double)secondsForHostTime:(unsigned long long)hostTime { return (double)hostTime / 1000000000.0; }
- (double)secondsForHostTime:(unsigned long long)hostTime { return [AVAudioTime secondsForHostTime:hostTime]; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAudioTime: hostTime=%llu sampleTime=%lld sampleRate=%f>", _hostTime, _sampleTime, _sampleRate];
}
@end

@implementation AVAudioUnitComponent
// Values held real as set. No audio unit is registered, loaded or validated.
- (id)init {
    self = [super init];
    if (self) { _name = nil; _manufacturerName = nil; _typeName = nil; _localizedTypeName = nil; _versionString = nil; _componentURL = nil; _iconURL = nil; _icon = nil; _allTagNames = nil; _userTagNames = nil; _availableArchitectures = nil; _configurationDictionary = nil; _audioComponent = nil; _version = 0; _hasCustomView = NO; _hasMIDIInput = NO; _hasMIDIOutput = NO; _sandboxSafe = NO; _passesAUVal = NO; _audioComponentDescription = (GuestAudioComponentDescription){0,0,0,0,0}; }
    return self;
}
- (id)initWithCoder:(id)coder { (void)coder; return [self init]; }
- (id)name { return _name; }
- (void)setName:(id)value { _name = value; }
- (id)manufacturerName { return _manufacturerName; }
- (void)setManufacturerName:(id)value { _manufacturerName = value; }
- (id)typeName { return _typeName; }
- (void)setTypeName:(id)value { _typeName = value; }
- (id)localizedTypeName { return _localizedTypeName; }
- (void)setLocalizedTypeName:(id)value { _localizedTypeName = value; }
- (id)versionString { return _versionString; }
- (void)setVersionString:(id)value { _versionString = value; }
- (id)componentURL { return _componentURL; }
- (void)setComponentURL:(id)value { _componentURL = value; }
- (id)iconURL { return _iconURL; }
- (void)setIconURL:(id)value { _iconURL = value; }
- (id)icon { return _icon; }
- (void)setIcon:(id)value { _icon = value; }
- (id)allTagNames { return _allTagNames; }
- (void)setAllTagNames:(id)value { _allTagNames = value; }
- (id)userTagNames { return _userTagNames; }
- (void)setUserTagNames:(id)value { _userTagNames = value; }
- (id)availableArchitectures { return _availableArchitectures; }
- (void)setAvailableArchitectures:(id)value { _availableArchitectures = value; }
- (id)configurationDictionary { return _configurationDictionary; }
- (void)setConfigurationDictionary:(id)value { _configurationDictionary = value; }
- (id)audioComponent { return _audioComponent; }
- (void)setAudioComponent:(id)value { _audioComponent = value; }
- (unsigned int)version { return _version; }
- (void)setVersion:(unsigned int)value { _version = value; }
- (BOOL)hasCustomView { return _hasCustomView; }
- (void)setHasCustomView:(BOOL)value { _hasCustomView = value; }
- (BOOL)hasMIDIInput { return _hasMIDIInput; }
- (void)setHasMIDIInput:(BOOL)value { _hasMIDIInput = value; }
- (BOOL)hasMIDIOutput { return _hasMIDIOutput; }
- (void)setHasMIDIOutput:(BOOL)value { _hasMIDIOutput = value; }
- (BOOL)sandboxSafe { return _sandboxSafe; }
- (void)setSandboxSafe:(BOOL)value { _sandboxSafe = value; }
- (BOOL)passesAUVal { return _passesAUVal; }
- (void)setPassesAUVal:(BOOL)value { _passesAUVal = value; }
- (BOOL)isSandboxSafe { return _sandboxSafe; }
- (GuestAudioComponentDescription)audioComponentDescription { return _audioComponentDescription; }
- (void)setAudioComponentDescription:(GuestAudioComponentDescription)value { _audioComponentDescription = value; }
- (BOOL)supportsNumberInputChannels:(long)input outputChannels:(long)output { return input >= 0 && input <= 32 && output >= 0 && output <= 32; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAudioUnitComponent: name=%p version=%u>", _name, _version];
}
@end

@implementation AVAudioUnitComponentManager
// Values held real as set; matching queries return the held components. No registry is scanned.
- (id)init {
    self = [super init];
    if (self) { _components = nil; _tagNames = nil; _standardLocalizedTagNames = nil; _registrationsChangedNotification = nil; }
    return self;
}
- (id)initWithCoder:(id)coder { (void)coder; return [self init]; }
+ (id)shared { static AVAudioUnitComponentManager *sharedManager = nil; if (!sharedManager) sharedManager = [[AVAudioUnitComponentManager alloc] init]; return sharedManager; }
+ (id)sharedAudioUnitComponentManager { return [AVAudioUnitComponentManager shared]; }
- (id)components { return _components; }
- (void)setComponents:(id)value { _components = value; }
- (id)tagNames { return _tagNames; }
- (void)setTagNames:(id)value { _tagNames = value; }
- (id)standardLocalizedTagNames { return _standardLocalizedTagNames; }
- (void)setStandardLocalizedTagNames:(id)value { _standardLocalizedTagNames = value; }
- (id)registrationsChangedNotification { return _registrationsChangedNotification; }
- (void)setRegistrationsChangedNotification:(id)value { _registrationsChangedNotification = value; }
- (id)componentsMatching:(id)query { (void)query; return _components; }
- (id)componentsMatchingDescription:(GuestAudioComponentDescription)description { (void)description; return _components; }
- (id)componentsMatchingPredicate:(id)predicate { (void)predicate; return _components; }
- (id)componentsPassingTest:(id)test { (void)test; return _components; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAudioUnitComponentManager: components=%p>", _components];
}
@end

@implementation AVAudioUnitEQFilterParameters
// Values held real as set. No equalizer band is applied to audio.
- (id)init {
    self = [super init];
    if (self) { _filterType = 0; _frequency = 0; _bandwidth = 0; _gain = 0; _bypass = NO; }
    return self;
}
- (id)initWithCoder:(id)coder { (void)coder; return [self init]; }
- (long)filterType { return _filterType; }
- (void)setFilterType:(long)value { _filterType = value; }
- (float)frequency { return _frequency; }
- (void)setFrequency:(float)value { _frequency = value; }
- (float)bandwidth { return _bandwidth; }
- (void)setBandwidth:(float)value { _bandwidth = value; }
- (float)gain { return _gain; }
- (void)setGain:(float)value { _gain = value; }
- (BOOL)bypass { return _bypass; }
- (void)setBypass:(BOOL)value { _bypass = value; }
- (BOOL)isBypass { return _bypass; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAudioUnitEQFilterParameters: filterType=%ld frequency=%f gain=%f>", _filterType, _frequency, _gain];
}
@end

@implementation AVMIDIPlayer
// Values held real as set. No MIDI sequence is loaded or played.
- (id)init {
    self = [super init];
    if (self) { _contentsURL = nil; _data = nil; _soundBankURL = nil; _completionHandler = nil; _duration = 0; _rate = 1.0; _currentPosition = 0; _playing = NO; _prepared = NO; }
    return self;
}
- (id)initWithCoder:(id)coder { (void)coder; return [self init]; }
- (id)initWithContentsOfURL:(id)url soundBankURL:(id)soundBankURL error:(id *)error {
    (void)error;
    self = [self init];
    if (self) { _contentsURL = url; _soundBankURL = soundBankURL; }
    return self;
}
- (id)initWithData:(id)data soundBankURL:(id)soundBankURL error:(id *)error {
    (void)error;
    self = [self init];
    if (self) { _data = data; _soundBankURL = soundBankURL; }
    return self;
}
- (id)contentsURL { return _contentsURL; }
- (void)setContentsURL:(id)value { _contentsURL = value; }
- (id)data { return _data; }
- (void)setData:(id)value { _data = value; }
- (id)soundBankURL { return _soundBankURL; }
- (void)setSoundBankURL:(id)value { _soundBankURL = value; }
- (double)duration { return _duration; }
- (void)setDuration:(double)value { _duration = value; }
- (float)rate { return _rate; }
- (void)setRate:(float)value { _rate = value; }
- (double)currentPosition { return _currentPosition; }
- (void)setCurrentPosition:(double)value { _currentPosition = value; }
- (BOOL)playing { return _playing; }
- (BOOL)isPlaying { return _playing; }
- (BOOL)prepared { return _prepared; }
- (void)prepareToPlay { _prepared = YES; }
- (void)play:(id)completionHandler { _completionHandler = completionHandler; _playing = YES; }
- (id)completionHandler { return _completionHandler; }
- (void)stop { _playing = NO; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVMIDIPlayer: duration=%f rate=%f playing=%d>", _duration, _rate, _playing];
}
@end

@implementation AVMusicEvent
// Values held real as set. No music event is scheduled or played.
- (id)init {
    self = [super init];
    if (self) { _data = nil; _sizeInBytes = 0; }
    return self;
}
- (id)initWithCoder:(id)coder { (void)coder; return [self init]; }
- (id)initWithData:(id)data {
    self = [self init];
    if (self) { _data = data; }
    return self;
}
- (id)data { return _data; }
- (void)setData:(id)value { _data = value; }
- (long)sizeInBytes { return _sizeInBytes; }
- (void)setSizeInBytes:(long)value { _sizeInBytes = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVMusicEvent: data=%p sizeInBytes=%ld>", _data, _sizeInBytes];
}
@end

@implementation AVMusicTrack
// Values held real as set. No track is sequenced or played.
- (id)init {
    self = [super init];
    if (self) { _destinationAudioUnit = nil; _destinationMIDIEndpoint = 0; _lengthInBeats = 0; _lengthInSeconds = 0; _loopRange.start = 0; _loopRange.length = 0; _loopingEnabled = NO; _muted = NO; _soloed = NO; _numberOfLoops = 0; _offsetTime = 0; _timeResolution = 0; _usesAutomatedParameters = NO; _eventCount = 0; _lastEvent = nil; _lastEventBeat = 0; }
    return self;
}
- (id)initWithCoder:(id)coder { (void)coder; return [self init]; }
- (id)destinationAudioUnit { return _destinationAudioUnit; }
- (void)setDestinationAudioUnit:(id)value { _destinationAudioUnit = value; }
- (long)destinationMIDIEndpoint { return _destinationMIDIEndpoint; }
- (void)setDestinationMIDIEndpoint:(long)value { _destinationMIDIEndpoint = value; }
- (double)lengthInBeats { return _lengthInBeats; }
- (void)setLengthInBeats:(double)value { _lengthInBeats = value; }
- (double)lengthInSeconds { return _lengthInSeconds; }
- (void)setLengthInSeconds:(double)value { _lengthInSeconds = value; }
- (GuestBeatRange)loopRange { return _loopRange; }
- (void)setLoopRange:(GuestBeatRange)value { _loopRange = value; }
- (BOOL)loopingEnabled { return _loopingEnabled; }
- (void)setLoopingEnabled:(BOOL)value { _loopingEnabled = value; }
- (BOOL)isLoopingEnabled { return _loopingEnabled; }
- (BOOL)muted { return _muted; }
- (void)setMuted:(BOOL)value { _muted = value; }
- (BOOL)isMuted { return _muted; }
- (BOOL)soloed { return _soloed; }
- (void)setSoloed:(BOOL)value { _soloed = value; }
- (BOOL)isSoloed { return _soloed; }
- (long)numberOfLoops { return _numberOfLoops; }
- (void)setNumberOfLoops:(long)value { _numberOfLoops = value; }
- (double)offsetTime { return _offsetTime; }
- (void)setOffsetTime:(double)value { _offsetTime = value; }
- (long)timeResolution { return _timeResolution; }
- (void)setTimeResolution:(long)value { _timeResolution = value; }
- (BOOL)usesAutomatedParameters { return _usesAutomatedParameters; }
- (void)setUsesAutomatedParameters:(BOOL)value { _usesAutomatedParameters = value; }
- (void)addEvent:(id)event atBeat:(double)beat { _lastEvent = event; _lastEventBeat = beat; _eventCount++; }
- (void)addEvent:(id)event at:(double)time { [self addEvent:event atBeat:time]; }
- (void)clearEventsInRange:(GuestBeatRange)range { (void)range; _eventCount = 0; _lastEvent = nil; _lastEventBeat = 0; }
- (long)eventCount { return _eventCount; }
- (id)lastEvent { return _lastEvent; }
- (double)lastEventBeat { return _lastEventBeat; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVMusicTrack: lengthInBeats=%f muted=%d events=%ld>", _lengthInBeats, _muted, _eventCount];
}
@end

@implementation AVSpeechSynthesisMarker
// Values held real as set. No speech is synthesized.
- (id)init {
    self = [super init];
    if (self) { _mark = 0; _textRange.location = 0; _textRange.length = 0; _byteSampleOffset = 0; _bookmarkName = nil; _phoneme = nil; }
    return self;
}
- (id)initWithCoder:(id)coder { (void)coder; return [self init]; }
- (id)initWithBookmarkName:(id)name atByteSampleOffset:(long)offset {
    self = [self init];
    if (self) { _mark = 3; _bookmarkName = name; _byteSampleOffset = offset; }
    return self;
}
- (id)initWithMarkerType:(long)mark forTextRange:(NSRange)range atByteSampleOffset:(long)offset {
    self = [self init];
    if (self) { _mark = mark; _textRange = range; _byteSampleOffset = offset; }
    return self;
}
- (id)initWithParagraphRange:(NSRange)range atByteSampleOffset:(long)offset {
    return [self initWithMarkerType:2 forTextRange:range atByteSampleOffset:offset];
}
- (id)initWithPhonemeString:(id)phoneme atByteSampleOffset:(long)offset {
    self = [self init];
    if (self) { _mark = 4; _phoneme = phoneme; _byteSampleOffset = offset; }
    return self;
}
- (id)initWithSentenceRange:(NSRange)range atByteSampleOffset:(long)offset {
    return [self initWithMarkerType:1 forTextRange:range atByteSampleOffset:offset];
}
- (id)initWithWordRange:(NSRange)range atByteSampleOffset:(long)offset {
    return [self initWithMarkerType:0 forTextRange:range atByteSampleOffset:offset];
}
- (long)mark { return _mark; }
- (void)setMark:(long)value { _mark = value; }
- (NSRange)textRange { return _textRange; }
- (void)setTextRange:(NSRange)value { _textRange = value; }
- (long)byteSampleOffset { return _byteSampleOffset; }
- (void)setByteSampleOffset:(long)value { _byteSampleOffset = value; }
- (id)bookmarkName { return _bookmarkName; }
- (void)setBookmarkName:(id)value { _bookmarkName = value; }
- (id)phoneme { return _phoneme; }
- (void)setPhoneme:(id)value { _phoneme = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVSpeechSynthesisMarker: mark=%ld byteSampleOffset=%ld>", _mark, _byteSampleOffset];
}
@end

@implementation AVSpeechSynthesisProviderRequest
// Values held real as set. No speech request is synthesized.
- (id)init {
    self = [super init];
    if (self) { _ssmlRepresentation = nil; _voice = nil; }
    return self;
}
- (id)initWithCoder:(id)coder { (void)coder; return [self init]; }
- (id)initWithSSMLRepresentation:(id)ssml voice:(id)voice {
    self = [self init];
    if (self) { _ssmlRepresentation = ssml; _voice = voice; }
    return self;
}
- (id)initWithSsmlRepresentation:(id)ssml voice:(id)voice {
    return [self initWithSSMLRepresentation:ssml voice:voice];
}
- (id)ssmlRepresentation { return _ssmlRepresentation; }
- (void)setSsmlRepresentation:(id)value { _ssmlRepresentation = value; }
- (id)voice { return _voice; }
- (void)setVoice:(id)value { _voice = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVSpeechSynthesisProviderRequest: ssmlRepresentation=%p voice=%p>", _ssmlRepresentation, _voice];
}
@end

@implementation AVSpeechSynthesisProviderVoice
// Values held real as set. No speech voice is registered or synthesized.
- (id)init {
    self = [super init];
    if (self) { _name = nil; _identifier = nil; _primaryLanguages = nil; _supportedLanguages = nil; _age = 0; _gender = 0; _version = nil; _voiceSize = 0; _updateCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder { (void)coder; return [self init]; }
- (id)initWithName:(id)name identifier:(id)identifier primaryLanguages:(id)primary supportedLanguages:(id)supported {
    self = [self init];
    if (self) { _name = name; _identifier = identifier; _primaryLanguages = primary; _supportedLanguages = supported; }
    return self;
}
- (id)name { return _name; }
- (void)setName:(id)value { _name = value; }
- (id)identifier { return _identifier; }
- (void)setIdentifier:(id)value { _identifier = value; }
- (id)primaryLanguages { return _primaryLanguages; }
- (void)setPrimaryLanguages:(id)value { _primaryLanguages = value; }
- (id)supportedLanguages { return _supportedLanguages; }
- (void)setSupportedLanguages:(id)value { _supportedLanguages = value; }
- (long)age { return _age; }
- (void)setAge:(long)value { _age = value; }
- (long)gender { return _gender; }
- (void)setGender:(long)value { _gender = value; }
- (id)version { return _version; }
- (void)setVersion:(id)value { _version = value; }
- (long)voiceSize { return _voiceSize; }
- (void)setVoiceSize:(long)value { _voiceSize = value; }
- (void)updateSpeechVoices { _updateCount += 1; }
+ (void)updateSpeechVoices { }
- (long)updateCount { return _updateCount; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVSpeechSynthesisProviderVoice: name=%p identifier=%p>", _name, _identifier];
}
@end
