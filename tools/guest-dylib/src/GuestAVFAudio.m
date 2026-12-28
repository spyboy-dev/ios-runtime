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
