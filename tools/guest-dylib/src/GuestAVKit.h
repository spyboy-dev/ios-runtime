#ifndef GUESTAVKIT_H
#define GUESTAVKIT_H
#import "GuestFoundation.h"

@interface AVCaptureDeviceDescriptor : NSObject {
@public
    id _deviceType;
    id _localizedName;
    id _uniqueID;
}
- (id)init;
- (id)deviceType;
- (void)setDeviceType:(id)value;
- (id)localizedName;
- (void)setLocalizedName:(id)value;
- (id)uniqueID;
- (void)setUniqueID:(id)value;
- (NSString *)description;
@end

@interface AVCaptureDeviceDirectionCoordinator : NSObject {
@public
    id _view;
    id _deviceTypes;
    id _deviceDirections;
}
- (id)init;
- (id)view;
- (void)setView:(id)value;
- (id)deviceTypes;
- (void)setDeviceTypes:(id)value;
- (id)deviceDirections;
- (void)setDeviceDirections:(id)value;
- (NSString *)description;
@end

@interface AVCaptureDeviceDirectionMap : NSObject {
@public
    id _backwardFacingDeviceDescriptors;
    id _forwardFacingDeviceDescriptors;
}
- (id)init;
- (id)backwardFacingDeviceDescriptors;
- (void)setBackwardFacingDeviceDescriptors:(id)value;
- (id)forwardFacingDeviceDescriptors;
- (void)setForwardFacingDeviceDescriptors:(id)value;
- (NSString *)description;
@end

@interface AVCaptureEvent : NSObject {
@public
    id _phase;
    id _shouldPlaySound;
}
- (id)init;
- (id)phase;
- (void)setPhase:(id)value;
- (id)shouldPlaySound;
- (void)setShouldPlaySound:(id)value;
- (NSString *)description;
@end

@interface AVCaptureEventInteraction : NSObject {
@public
    id _defaultCaptureSoundDisabled;
    id _isEnabled;
}
- (id)init;
- (id)defaultCaptureSoundDisabled;
- (void)setDefaultCaptureSoundDisabled:(id)value;
- (id)isEnabled;
- (void)setIsEnabled:(id)value;
- (NSString *)description;
@end

@interface AVCaptureEventSound : NSObject {
@public
    id _cameraShutter;
    id _beginVideoRecording;
}
- (id)init;
- (id)cameraShutter;
- (void)setCameraShutter:(id)value;
- (id)beginVideoRecording;
- (void)setBeginVideoRecording:(id)value;
- (NSString *)description;
@end

@interface AVContentProposal : NSObject {
@public
    id _title;
    id _url;
}
- (id)init;
- (id)title;
- (void)setTitle:(id)value;
- (id)url;
- (void)setUrl:(id)value;
- (NSString *)description;
@end

@interface AVDisplayManager : NSObject {
@public
    id _preferredDisplayCriteria;
    id _isDisplayCriteriaMatchingEnabled;
}
- (id)init;
- (id)preferredDisplayCriteria;
- (void)setPreferredDisplayCriteria:(id)value;
- (id)isDisplayCriteriaMatchingEnabled;
- (void)setIsDisplayCriteriaMatchingEnabled:(id)value;
- (NSString *)description;
@end

@interface AVGroupExperienceCoordinator : NSObject {
@public
    id _session;
    id _groupExperience;
}
- (id)init;
- (id)session;
- (void)setSession:(id)value;
- (id)groupExperience;
- (void)setGroupExperience:(id)value;
- (NSString *)description;
@end

@interface AVInputPickerInteraction : NSObject {
@public
    id _audioSession;
    id _delegate;
}
- (id)init;
- (id)audioSession;
- (void)setAudioSession:(id)value;
- (id)delegate;
- (void)setDelegate:(id)value;
- (NSString *)description;
@end

@interface AVInterfaceAlbumArtwork : NSObject {
@public
    id _url;
    id _contentType;
}
- (id)init;
- (id)url;
- (void)setUrl:(id)value;
- (id)contentType;
- (void)setContentType:(id)value;
- (NSString *)description;
@end

@interface AVInterfaceMediaSelectionOptionSource : NSObject {
@public
    id _displayName;
    id _identifier;
}
- (id)init;
- (id)displayName;
- (void)setDisplayName:(id)value;
- (id)identifier;
- (void)setIdentifier:(id)value;
- (NSString *)description;
@end

@interface AVInterfaceMetadata : NSObject {
@public
    id _title;
    id _subtitle;
}
- (id)init;
- (id)title;
- (void)setTitle:(id)value;
- (id)subtitle;
- (void)setSubtitle:(id)value;
- (NSString *)description;
@end

@interface AVInterfaceMetadataTemplate : NSObject {
@public
    id _title;
    id _subtitle;
}
- (id)init;
- (id)title;
- (void)setTitle:(id)value;
- (id)subtitle;
- (void)setSubtitle:(id)value;
- (NSString *)description;
@end

@interface AVInterfaceTimelineSegment : NSObject {
@public
    id _identifier;
    id _auxiliaryContent;
}
- (id)init;
- (id)identifier;
- (void)setIdentifier:(id)value;
- (id)auxiliaryContent;
- (void)setAuxiliaryContent:(id)value;
- (NSString *)description;
@end

@interface AVInterstitialTimeRange : NSObject {
@public
    id _timeRange;
    id _identifier;
}
- (id)init;
- (id)timeRange;
- (void)setTimeRange:(id)value;
- (id)identifier;
- (void)setIdentifier:(id)value;
- (NSString *)description;
@end

@interface AVLegibleMediaOptionsMenuController : NSObject {
@public
    id _player;
    id _delegate;
}
- (id)init;
- (id)player;
- (void)setPlayer:(id)value;
- (id)delegate;
- (void)setDelegate:(id)value;
- (NSString *)description;
@end

@interface AVNavigationMarkersGroup : NSObject {
@public
    id _title;
    id _timedNavigationMarkers;
}
- (id)init;
- (id)title;
- (void)setTitle:(id)value;
- (id)timedNavigationMarkers;
- (void)setTimedNavigationMarkers:(id)value;
- (NSString *)description;
@end

@interface AVPictureInPictureControllerContentSource : NSObject {
@public
    id _activeVideoCallSourceView;
    id _activeVideoCallContentViewController;
}
- (id)init;
- (id)activeVideoCallSourceView;
- (void)setActiveVideoCallSourceView:(id)value;
- (id)activeVideoCallContentViewController;
- (void)setActiveVideoCallContentViewController:(id)value;
- (NSString *)description;
@end

@interface AVPlaybackSpeed : NSObject {
@public
    id _localizedName;
    id _localizedNumericName;
}
- (id)init;
- (id)localizedName;
- (void)setLocalizedName:(id)value;
- (id)localizedNumericName;
- (void)setLocalizedNumericName:(id)value;
- (NSString *)description;
@end

@interface AVPlaybackUserInterfaceContentArtwork : NSObject {
@public
    id _artworkUrl;
    id _contentType;
}
- (id)init;
- (id)artworkUrl;
- (void)setArtworkUrl:(id)value;
- (id)contentType;
- (void)setContentType:(id)value;
- (NSString *)description;
@end

@interface AVPlaybackUserInterfaceContentMetadata : NSObject {
@public
    id _title;
    id _subtitle;
}
- (id)init;
- (id)title;
- (void)setTitle:(id)value;
- (id)subtitle;
- (void)setSubtitle:(id)value;
- (NSString *)description;
@end

@interface AVPlaybackUserInterfaceContentMetadataTemplate : NSObject {
@public
    id _artworkRepresentations;
    id _videoProperties;
}
- (id)init;
- (id)artworkRepresentations;
- (void)setArtworkRepresentations:(id)value;
- (id)videoProperties;
- (void)setVideoProperties:(id)value;
- (NSString *)description;
@end

@interface AVPlaybackUserInterfaceContentVideoProperties : NSObject {
@public
    id _presentationWidth;
    id _presentationHeight;
}
- (id)init;
- (id)presentationWidth;
- (void)setPresentationWidth:(id)value;
- (id)presentationHeight;
- (void)setPresentationHeight:(id)value;
- (NSString *)description;
@end

@interface AVPlaybackUserInterfaceMediaSelectionOption : NSObject {
@public
    id _displayName;
    id _identifier;
}
- (id)init;
- (id)displayName;
- (void)setDisplayName:(id)value;
- (id)identifier;
- (void)setIdentifier:(id)value;
- (NSString *)description;
@end

@interface AVPlaybackUserInterfacePlaybackPosition : NSObject {
@public
    id _position;
    id _hostTime;
}
- (id)init;
- (id)position;
- (void)setPosition:(id)value;
- (id)hostTime;
- (void)setHostTime:(id)value;
- (NSString *)description;
@end

@interface AVPlaybackUserInterfaceTimelineSegment : NSObject {
@public
    id _timeRange;
    id _identifier;
}
- (id)init;
- (id)timeRange;
- (void)setTimeRange:(id)value;
- (id)identifier;
- (void)setIdentifier:(id)value;
- (NSString *)description;
@end

@interface AVPortalViewport : NSObject {
@public
    id _aspectRatio;
}
- (id)init;
- (id)aspectRatio;
- (void)setAspectRatio:(id)value;
- (NSString *)description;
@end

@interface AVViewport : NSObject {
@public
    id _portal;
}
- (id)init;
- (id)portal;
- (void)setPortal:(id)value;
- (NSString *)description;
@end

#endif
