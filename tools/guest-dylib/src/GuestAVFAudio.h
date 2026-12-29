#ifndef GUESTAVFAUDIO_H
#define GUESTAVFAUDIO_H
#import "GuestFoundation.h"

@interface AVAudioApplication : NSObject {
@public
    long _recordPermission;
    BOOL _inputMuted;
    long _microphoneInjectionPermission;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (long)recordPermission;
- (void)setRecordPermission:(long)value;
- (BOOL)inputMuted;
- (void)setInputMuted:(BOOL)value;
- (BOOL)isInputMuted;
- (long)microphoneInjectionPermission;
- (void)setMicrophoneInjectionPermission:(long)value;
- (NSString *)description;
@end

@interface AVAudioBuffer : NSObject {
@public
    id _format;
    unsigned long _frameCapacity;
    unsigned long _frameLength;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)format;
- (void)setFormat:(id)value;
- (unsigned long)frameCapacity;
- (void)setFrameCapacity:(unsigned long)value;
- (unsigned long)frameLength;
- (void)setFrameLength:(unsigned long)value;
- (NSString *)description;
@end

@interface AVAudioChannelLayout : NSObject {
@public
    unsigned long _layoutTag;
    unsigned long _channelCount;
    id _layout;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (unsigned long)layoutTag;
- (void)setLayoutTag:(unsigned long)value;
- (unsigned long)channelCount;
- (void)setChannelCount:(unsigned long)value;
- (id)layout;
- (void)setLayout:(id)value;
- (NSString *)description;
@end

@interface AVAudioConnectionPoint : NSObject {
@public
    id _node;
    long _bus;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)node;
- (void)setNode:(id)value;
- (long)bus;
- (void)setBus:(long)value;
- (NSString *)description;
@end

@interface AVAudioConverter : NSObject {
@public
    id _inputFormat;
    id _outputFormat;
    long _primeMethod;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)inputFormat;
- (void)setInputFormat:(id)value;
- (id)outputFormat;
- (void)setOutputFormat:(id)value;
- (long)primeMethod;
- (void)setPrimeMethod:(long)value;
- (NSString *)description;
@end

@interface AVAudioEnvironmentDistanceAttenuationParameters : NSObject {
@public
    long _distanceAttenuationModel;
    double _maximumDistance;
    double _referenceDistance;
    double _rolloffFactor;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (long)distanceAttenuationModel;
- (void)setDistanceAttenuationModel:(long)value;
- (double)maximumDistance;
- (void)setMaximumDistance:(double)value;
- (double)referenceDistance;
- (void)setReferenceDistance:(double)value;
- (double)rolloffFactor;
- (void)setRolloffFactor:(double)value;
- (NSString *)description;
@end

@interface AVAudioEnvironmentReverbParameters : NSObject {
@public
    BOOL _enable;
    id _filterParameters;
    double _level;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)enable;
- (void)setEnable:(BOOL)value;
- (id)filterParameters;
- (void)setFilterParameters:(id)value;
- (double)level;
- (void)setLevel:(double)value;
- (NSString *)description;
@end

@interface AVAudioFile : NSObject {
@public
    id _url;
    id _fileFormat;
    long _length;
    long _framePosition;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)url;
- (void)setUrl:(id)value;
- (id)fileFormat;
- (void)setFileFormat:(id)value;
- (long)length;
- (void)setLength:(long)value;
- (long)framePosition;
- (void)setFramePosition:(long)value;
- (NSString *)description;
@end

@interface AVAudioFormat : NSObject {
@public
    double _sampleRate;
    long _channelCount;
    long _commonFormat;
    BOOL _interleaved;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (double)sampleRate;
- (void)setSampleRate:(double)value;
- (long)channelCount;
- (void)setChannelCount:(long)value;
- (long)commonFormat;
- (void)setCommonFormat:(long)value;
- (BOOL)interleaved;
- (void)setInterleaved:(BOOL)value;
- (NSString *)description;
@end

@interface AVAudioMixingDestination : NSObject {
@public
    id _connectionPoint;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)connectionPoint;
- (void)setConnectionPoint:(id)value;
- (NSString *)description;
@end

@interface AVAudioNode : NSObject {
@public
    id _engine;
    long _numberOfInputs;
    long _numberOfOutputs;
    double _latency;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)engine;
- (void)setEngine:(id)value;
- (long)numberOfInputs;
- (void)setNumberOfInputs:(long)value;
- (long)numberOfOutputs;
- (void)setNumberOfOutputs:(long)value;
- (double)latency;
- (void)setLatency:(double)value;
- (NSString *)description;
@end

@interface AVAudioRecorder : NSObject {
@public
    id _url;
    id _format;
    id _settings;
    id _delegate;
    BOOL _meteringEnabled;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)url;
- (void)setUrl:(id)value;
- (id)format;
- (void)setFormat:(id)value;
- (id)settings;
- (void)setSettings:(id)value;
- (id)delegate;
- (void)setDelegate:(id)value;
- (BOOL)isMeteringEnabled;
- (void)setMeteringEnabled:(BOOL)value;
- (NSString *)description;
@end

@interface AVAudioRoutingArbiter : NSObject {
@public
    long _category;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (long)category;
- (void)setCategory:(long)value;
- (NSString *)description;
@end

@interface AVAudioSequencer : NSObject {
@public
    double _rate;
    double _currentPositionInBeats;
    BOOL _playing;
    id _userInfo;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (double)rate;
- (void)setRate:(double)value;
- (double)currentPositionInBeats;
- (void)setCurrentPositionInBeats:(double)value;
- (BOOL)isPlaying;
- (void)setPlaying:(BOOL)value;
- (id)userInfo;
- (void)setUserInfo:(id)value;
- (NSString *)description;
@end

@interface AVAudioSessionCapability : NSObject {
@public
    BOOL _enabled;
    BOOL _supported;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)isEnabled;
- (void)setEnabled:(BOOL)value;
- (BOOL)isSupported;
- (void)setSupported:(BOOL)value;
- (NSString *)description;
@end

@interface AVAudioSessionChannelDescription : NSObject {
@public
    NSInteger _channelLabel;
    id _channelName;
    NSInteger _channelNumber;
    id _owningPortUID;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)channelLabel;
- (void)setChannelLabel:(NSInteger)value;
- (id)channelName;
- (void)setChannelName:(id)value;
- (NSInteger)channelNumber;
- (void)setChannelNumber:(NSInteger)value;
- (id)owningPortUID;
- (void)setOwningPortUID:(id)value;
- (NSString *)description;
@end

@interface AVAudioSessionDataSourceDescription : NSObject {
@public
    id _dataSourceID;
    id _dataSourceName;
    NSInteger _location;
    NSInteger _orientation;
    NSInteger _preferredPolarPattern;
    NSInteger _selectedPolarPattern;
    id _supportedPolarPatterns;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)dataSourceID;
- (void)setDataSourceID:(id)value;
- (id)dataSourceName;
- (void)setDataSourceName:(id)value;
- (NSInteger)location;
- (void)setLocation:(NSInteger)value;
- (NSInteger)orientation;
- (void)setOrientation:(NSInteger)value;
- (NSInteger)preferredPolarPattern;
- (void)setPreferredPolarPattern:(NSInteger)value;
- (BOOL)setPreferredPolarPattern:(NSInteger)value error:(id *)error;
- (NSInteger)selectedPolarPattern;
- (void)setSelectedPolarPattern:(NSInteger)value;
- (id)supportedPolarPatterns;
- (void)setSupportedPolarPatterns:(id)value;
- (NSString *)description;
@end

@interface AVAudioSessionPortDescription : NSObject {
@public
    id _uid;
    id _bluetoothMicrophoneExtension;
    id _channels;
    id _dataSources;
    BOOL _hasHardwareVoiceCallProcessing;
    BOOL _spatialAudioEnabled;
    id _portName;
    id _portType;
    id _preferredDataSource;
    id _selectedDataSource;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)UID;
- (id)uid;
- (void)setUID:(id)value;
- (id)bluetoothMicrophoneExtension;
- (void)setBluetoothMicrophoneExtension:(id)value;
- (id)channels;
- (void)setChannels:(id)value;
- (id)dataSources;
- (void)setDataSources:(id)value;
- (BOOL)hasHardwareVoiceCallProcessing;
- (void)setHasHardwareVoiceCallProcessing:(BOOL)value;
- (BOOL)isSpatialAudioEnabled;
- (BOOL)spatialAudioEnabled;
- (void)setSpatialAudioEnabled:(BOOL)value;
- (id)portName;
- (void)setPortName:(id)value;
- (id)portType;
- (void)setPortType:(id)value;
- (id)preferredDataSource;
- (void)setPreferredDataSource:(id)value;
- (BOOL)setPreferredDataSource:(id)value error:(id *)error;
- (id)selectedDataSource;
- (void)setSelectedDataSource:(id)value;
- (NSString *)description;
@end

@interface AVAudioSessionPortExtensionBluetoothMicrophone : NSObject {
@public
    id _farFieldCapture;
    id _highQualityRecording;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)farFieldCapture;
- (void)setFarFieldCapture:(id)value;
- (id)highQualityRecording;
- (void)setHighQualityRecording:(id)value;
- (NSString *)description;
@end


@interface AVAudioSessionRouteDescription : NSObject {
@public
    id _inputs;
    id _outputs;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)inputs;
- (void)setInputs:(id)value;
- (id)outputs;
- (void)setOutputs:(id)value;
- (NSString *)description;
@end

@interface AVAudioTime : NSObject {
@public
    unsigned long long _hostTime;
    long long _sampleTime;
    double _sampleRate;
    BOOL _hostTimeValid;
    BOOL _sampleTimeValid;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithHostTime:(unsigned long long)hostTime;
- (id)initWithSampleTime:(long long)sampleTime atRate:(double)sampleRate;
- (id)initWithHostTime:(unsigned long long)hostTime sampleTime:(long long)sampleTime atRate:(double)sampleRate;
- (id)initWithAudioTimeStamp:(id)timeStamp sampleRate:(double)sampleRate;
+ (id)timeWithHostTime:(unsigned long long)hostTime;
+ (id)timeWithSampleTime:(long long)sampleTime atRate:(double)sampleRate;
+ (id)timeWithHostTime:(unsigned long long)hostTime sampleTime:(long long)sampleTime atRate:(double)sampleRate;
+ (id)timeWithAudioTimeStamp:(id)timeStamp sampleRate:(double)sampleRate;
- (unsigned long long)hostTime;
- (void)setHostTime:(unsigned long long)value;
- (long long)sampleTime;
- (void)setSampleTime:(long long)value;
- (double)sampleRate;
- (void)setSampleRate:(double)value;
- (BOOL)isHostTimeValid;
- (BOOL)hostTimeValid;
- (void)setHostTimeValid:(BOOL)value;
- (BOOL)isSampleTimeValid;
- (BOOL)sampleTimeValid;
- (void)setSampleTimeValid:(BOOL)value;
- (id)audioTimeStamp;
- (id)extrapolateTimeFromAnchor:(id)anchor;
+ (unsigned long long)hostTimeForSeconds:(double)seconds;
- (unsigned long long)hostTimeForSeconds:(double)seconds;
+ (double)secondsForHostTime:(unsigned long long)hostTime;
- (double)secondsForHostTime:(unsigned long long)hostTime;
- (NSString *)description;
@end

typedef struct GuestAudioComponentDescription { unsigned int componentType; unsigned int componentSubType; unsigned int componentManufacturer; unsigned int componentFlags; unsigned int componentFlagsMask; } GuestAudioComponentDescription;

@interface AVAudioUnitComponent : NSObject {
@public
    id _name;
    id _manufacturerName;
    id _typeName;
    id _localizedTypeName;
    id _versionString;
    id _componentURL;
    id _iconURL;
    id _icon;
    id _allTagNames;
    id _userTagNames;
    id _availableArchitectures;
    id _configurationDictionary;
    id _audioComponent;
    unsigned int _version;
    BOOL _hasCustomView;
    BOOL _hasMIDIInput;
    BOOL _hasMIDIOutput;
    BOOL _sandboxSafe;
    BOOL _passesAUVal;
    GuestAudioComponentDescription _audioComponentDescription;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)name;
- (void)setName:(id)value;
- (id)manufacturerName;
- (void)setManufacturerName:(id)value;
- (id)typeName;
- (void)setTypeName:(id)value;
- (id)localizedTypeName;
- (void)setLocalizedTypeName:(id)value;
- (id)versionString;
- (void)setVersionString:(id)value;
- (id)componentURL;
- (void)setComponentURL:(id)value;
- (id)iconURL;
- (void)setIconURL:(id)value;
- (id)icon;
- (void)setIcon:(id)value;
- (id)allTagNames;
- (void)setAllTagNames:(id)value;
- (id)userTagNames;
- (void)setUserTagNames:(id)value;
- (id)availableArchitectures;
- (void)setAvailableArchitectures:(id)value;
- (id)configurationDictionary;
- (void)setConfigurationDictionary:(id)value;
- (id)audioComponent;
- (void)setAudioComponent:(id)value;
- (unsigned int)version;
- (void)setVersion:(unsigned int)value;
- (BOOL)hasCustomView;
- (void)setHasCustomView:(BOOL)value;
- (BOOL)hasMIDIInput;
- (void)setHasMIDIInput:(BOOL)value;
- (BOOL)hasMIDIOutput;
- (void)setHasMIDIOutput:(BOOL)value;
- (BOOL)sandboxSafe;
- (void)setSandboxSafe:(BOOL)value;
- (BOOL)passesAUVal;
- (void)setPassesAUVal:(BOOL)value;
- (BOOL)isSandboxSafe;
- (GuestAudioComponentDescription)audioComponentDescription;
- (void)setAudioComponentDescription:(GuestAudioComponentDescription)value;
- (BOOL)supportsNumberInputChannels:(long)input outputChannels:(long)output;
- (NSString *)description;
@end

@interface AVAudioUnitComponentManager : NSObject {
@public
    id _components;
    id _tagNames;
    id _standardLocalizedTagNames;
    id _registrationsChangedNotification;
}
- (id)init;
- (id)initWithCoder:(id)coder;
+ (id)shared;
+ (id)sharedAudioUnitComponentManager;
- (id)components;
- (void)setComponents:(id)value;
- (id)tagNames;
- (void)setTagNames:(id)value;
- (id)standardLocalizedTagNames;
- (void)setStandardLocalizedTagNames:(id)value;
- (id)registrationsChangedNotification;
- (void)setRegistrationsChangedNotification:(id)value;
- (id)componentsMatching:(id)query;
- (id)componentsMatchingDescription:(GuestAudioComponentDescription)description;
- (id)componentsMatchingPredicate:(id)predicate;
- (id)componentsPassingTest:(id)test;
- (NSString *)description;
@end


@interface AVAudioUnitEQFilterParameters : NSObject {
@public
    long _filterType;
    float _frequency;
    float _bandwidth;
    float _gain;
    BOOL _bypass;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (long)filterType;
- (void)setFilterType:(long)value;
- (float)frequency;
- (void)setFrequency:(float)value;
- (float)bandwidth;
- (void)setBandwidth:(float)value;
- (float)gain;
- (void)setGain:(float)value;
- (BOOL)bypass;
- (void)setBypass:(BOOL)value;
- (BOOL)isBypass;
- (NSString *)description;
@end

@interface AVMIDIPlayer : NSObject {
@public
    id _contentsURL;
    id _data;
    id _soundBankURL;
    id _completionHandler;
    double _duration;
    float _rate;
    double _currentPosition;
    BOOL _playing;
    BOOL _prepared;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithContentsOfURL:(id)url soundBankURL:(id)soundBankURL error:(id *)error;
- (id)initWithData:(id)data soundBankURL:(id)soundBankURL error:(id *)error;
- (id)contentsURL;
- (void)setContentsURL:(id)value;
- (id)data;
- (void)setData:(id)value;
- (id)soundBankURL;
- (void)setSoundBankURL:(id)value;
- (double)duration;
- (void)setDuration:(double)value;
- (float)rate;
- (void)setRate:(float)value;
- (double)currentPosition;
- (void)setCurrentPosition:(double)value;
- (BOOL)playing;
- (BOOL)isPlaying;
- (BOOL)prepared;
- (void)prepareToPlay;
- (void)play:(id)completionHandler;
- (id)completionHandler;
- (void)stop;
- (NSString *)description;
@end


typedef struct GuestBeatRange { double start; double length; } GuestBeatRange;

@interface AVMusicEvent : NSObject {
@public
    id _data;
    long _sizeInBytes;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithData:(id)data;
- (id)data;
- (void)setData:(id)value;
- (long)sizeInBytes;
- (void)setSizeInBytes:(long)value;
- (NSString *)description;
@end

@interface AVMusicTrack : NSObject {
@public
    id _destinationAudioUnit;
    long _destinationMIDIEndpoint;
    double _lengthInBeats;
    double _lengthInSeconds;
    GuestBeatRange _loopRange;
    BOOL _loopingEnabled;
    BOOL _muted;
    BOOL _soloed;
    long _numberOfLoops;
    double _offsetTime;
    long _timeResolution;
    BOOL _usesAutomatedParameters;
    long _eventCount;
    id _lastEvent;
    double _lastEventBeat;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)destinationAudioUnit;
- (void)setDestinationAudioUnit:(id)value;
- (long)destinationMIDIEndpoint;
- (void)setDestinationMIDIEndpoint:(long)value;
- (double)lengthInBeats;
- (void)setLengthInBeats:(double)value;
- (double)lengthInSeconds;
- (void)setLengthInSeconds:(double)value;
- (GuestBeatRange)loopRange;
- (void)setLoopRange:(GuestBeatRange)value;
- (BOOL)loopingEnabled;
- (void)setLoopingEnabled:(BOOL)value;
- (BOOL)isLoopingEnabled;
- (BOOL)muted;
- (void)setMuted:(BOOL)value;
- (BOOL)isMuted;
- (BOOL)soloed;
- (void)setSoloed:(BOOL)value;
- (BOOL)isSoloed;
- (long)numberOfLoops;
- (void)setNumberOfLoops:(long)value;
- (double)offsetTime;
- (void)setOffsetTime:(double)value;
- (long)timeResolution;
- (void)setTimeResolution:(long)value;
- (BOOL)usesAutomatedParameters;
- (void)setUsesAutomatedParameters:(BOOL)value;
- (void)addEvent:(id)event atBeat:(double)beat;
- (void)addEvent:(id)event at:(double)time;
- (void)clearEventsInRange:(GuestBeatRange)range;
- (long)eventCount;
- (id)lastEvent;
- (double)lastEventBeat;
- (NSString *)description;
@end

@interface AVSpeechSynthesisMarker : NSObject {
@public
    long _mark;
    NSRange _textRange;
    long _byteSampleOffset;
    id _bookmarkName;
    id _phoneme;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithBookmarkName:(id)name atByteSampleOffset:(long)offset;
- (id)initWithMarkerType:(long)mark forTextRange:(NSRange)range atByteSampleOffset:(long)offset;
- (id)initWithParagraphRange:(NSRange)range atByteSampleOffset:(long)offset;
- (id)initWithPhonemeString:(id)phoneme atByteSampleOffset:(long)offset;
- (id)initWithSentenceRange:(NSRange)range atByteSampleOffset:(long)offset;
- (id)initWithWordRange:(NSRange)range atByteSampleOffset:(long)offset;
- (long)mark;
- (void)setMark:(long)value;
- (NSRange)textRange;
- (void)setTextRange:(NSRange)value;
- (long)byteSampleOffset;
- (void)setByteSampleOffset:(long)value;
- (id)bookmarkName;
- (void)setBookmarkName:(id)value;
- (id)phoneme;
- (void)setPhoneme:(id)value;
- (NSString *)description;
@end

@interface AVSpeechSynthesisProviderRequest : NSObject {
@public
    id _ssmlRepresentation;
    id _voice;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithSSMLRepresentation:(id)ssml voice:(id)voice;
- (id)initWithSsmlRepresentation:(id)ssml voice:(id)voice;
- (id)ssmlRepresentation;
- (void)setSsmlRepresentation:(id)value;
- (id)voice;
- (void)setVoice:(id)value;
- (NSString *)description;
@end

@interface AVSpeechSynthesisProviderVoice : NSObject {
@public
    id _name;
    id _identifier;
    id _primaryLanguages;
    id _supportedLanguages;
    long _age;
    long _gender;
    id _version;
    long _voiceSize;
    long _updateCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithName:(id)name identifier:(id)identifier primaryLanguages:(id)primary supportedLanguages:(id)supported;
- (id)name;
- (void)setName:(id)value;
- (id)identifier;
- (void)setIdentifier:(id)value;
- (id)primaryLanguages;
- (void)setPrimaryLanguages:(id)value;
- (id)supportedLanguages;
- (void)setSupportedLanguages:(id)value;
- (long)age;
- (void)setAge:(long)value;
- (long)gender;
- (void)setGender:(long)value;
- (id)version;
- (void)setVersion:(id)value;
- (long)voiceSize;
- (void)setVoiceSize:(long)value;
- (void)updateSpeechVoices;
+ (void)updateSpeechVoices;
- (long)updateCount;
- (NSString *)description;
@end

#endif
