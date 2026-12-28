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

#endif
