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
