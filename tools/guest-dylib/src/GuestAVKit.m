#import "GuestAVKit.h"

@implementation AVCaptureDeviceDescriptor
// device type handle, localized name handle, unique ID handle held real as set. No device is described and no capture device is present.
- (id)init {
    self = [super init];
    if (self) { _deviceType = nil; _localizedName = nil; _uniqueID = nil; }
    return self;
}
- (id)deviceType { return _deviceType; }
- (void)setDeviceType:(id)value { _deviceType = value; }
- (id)localizedName { return _localizedName; }
- (void)setLocalizedName:(id)value { _localizedName = value; }
- (id)uniqueID { return _uniqueID; }
- (void)setUniqueID:(id)value { _uniqueID = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureDeviceDescriptor: deviceType=%p localizedName=%p uniqueID=%p>", _deviceType, _localizedName, _uniqueID];
}
@end

@implementation AVCaptureDeviceDirectionCoordinator
// view handle, device types handle, device directions handle held real as set. No direction is coordinated and no capture device is present.
- (id)init {
    self = [super init];
    if (self) { _view = nil; _deviceTypes = nil; _deviceDirections = nil; }
    return self;
}
- (id)view { return _view; }
- (void)setView:(id)value { _view = value; }
- (id)deviceTypes { return _deviceTypes; }
- (void)setDeviceTypes:(id)value { _deviceTypes = value; }
- (id)deviceDirections { return _deviceDirections; }
- (void)setDeviceDirections:(id)value { _deviceDirections = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureDeviceDirectionCoordinator: view=%p deviceTypes=%p deviceDirections=%p>", _view, _deviceTypes, _deviceDirections];
}
@end

@implementation AVCaptureDeviceDirectionMap
// backward facing device descriptors handle, forward facing device descriptors handle held real as set. No direction is mapped and no capture device is present.
- (id)init {
    self = [super init];
    if (self) { _backwardFacingDeviceDescriptors = nil; _forwardFacingDeviceDescriptors = nil; }
    return self;
}
- (id)backwardFacingDeviceDescriptors { return _backwardFacingDeviceDescriptors; }
- (void)setBackwardFacingDeviceDescriptors:(id)value { _backwardFacingDeviceDescriptors = value; }
- (id)forwardFacingDeviceDescriptors { return _forwardFacingDeviceDescriptors; }
- (void)setForwardFacingDeviceDescriptors:(id)value { _forwardFacingDeviceDescriptors = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureDeviceDirectionMap: backwardFacingDeviceDescriptors=%p forwardFacingDeviceDescriptors=%p>", _backwardFacingDeviceDescriptors, _forwardFacingDeviceDescriptors];
}
@end

@implementation AVCaptureEvent
// phase handle, should play sound handle held real as set. No event is delivered and no sound is played.
- (id)init {
    self = [super init];
    if (self) { _phase = nil; _shouldPlaySound = nil; }
    return self;
}
- (id)phase { return _phase; }
- (void)setPhase:(id)value { _phase = value; }
- (id)shouldPlaySound { return _shouldPlaySound; }
- (void)setShouldPlaySound:(id)value { _shouldPlaySound = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureEvent: phase=%p shouldPlaySound=%p>", _phase, _shouldPlaySound];
}
@end

@implementation AVCaptureEventInteraction
// default capture sound disabled handle, enabled handle held real as set. No interaction is installed and no event is handled.
- (id)init {
    self = [super init];
    if (self) { _defaultCaptureSoundDisabled = nil; _isEnabled = nil; }
    return self;
}
- (id)defaultCaptureSoundDisabled { return _defaultCaptureSoundDisabled; }
- (void)setDefaultCaptureSoundDisabled:(id)value { _defaultCaptureSoundDisabled = value; }
- (id)isEnabled { return _isEnabled; }
- (void)setIsEnabled:(id)value { _isEnabled = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureEventInteraction: defaultCaptureSoundDisabled=%p isEnabled=%p>", _defaultCaptureSoundDisabled, _isEnabled];
}
@end

@implementation AVCaptureEventSound
// camera shutter handle, begin video recording handle held real as set. No sound is played and no recording is started.
- (id)init {
    self = [super init];
    if (self) { _cameraShutter = nil; _beginVideoRecording = nil; }
    return self;
}
- (id)cameraShutter { return _cameraShutter; }
- (void)setCameraShutter:(id)value { _cameraShutter = value; }
- (id)beginVideoRecording { return _beginVideoRecording; }
- (void)setBeginVideoRecording:(id)value { _beginVideoRecording = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureEventSound: cameraShutter=%p beginVideoRecording=%p>", _cameraShutter, _beginVideoRecording];
}
@end

@implementation AVContentProposal
// title handle, url handle held real as set. No proposal is presented and no content is loaded.
- (id)init {
    self = [super init];
    if (self) { _title = nil; _url = nil; }
    return self;
}
- (id)title { return _title; }
- (void)setTitle:(id)value { _title = value; }
- (id)url { return _url; }
- (void)setUrl:(id)value { _url = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVContentProposal: title=%p url=%p>", _title, _url];
}
@end

@implementation AVDisplayManager
// preferred display criteria handle, display criteria matching enabled handle held real as set. No display mode is switched and no criteria are applied.
- (id)init {
    self = [super init];
    if (self) { _preferredDisplayCriteria = nil; _isDisplayCriteriaMatchingEnabled = nil; }
    return self;
}
- (id)preferredDisplayCriteria { return _preferredDisplayCriteria; }
- (void)setPreferredDisplayCriteria:(id)value { _preferredDisplayCriteria = value; }
- (id)isDisplayCriteriaMatchingEnabled { return _isDisplayCriteriaMatchingEnabled; }
- (void)setIsDisplayCriteriaMatchingEnabled:(id)value { _isDisplayCriteriaMatchingEnabled = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVDisplayManager: preferredDisplayCriteria=%p isDisplayCriteriaMatchingEnabled=%p>", _preferredDisplayCriteria, _isDisplayCriteriaMatchingEnabled];
}
@end

@implementation AVGroupExperienceCoordinator
// session handle, group experience handle held real as set. No session is coordinated and no group experience is started.
- (id)init {
    self = [super init];
    if (self) { _session = nil; _groupExperience = nil; }
    return self;
}
- (id)session { return _session; }
- (void)setSession:(id)value { _session = value; }
- (id)groupExperience { return _groupExperience; }
- (void)setGroupExperience:(id)value { _groupExperience = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVGroupExperienceCoordinator: session=%p groupExperience=%p>", _session, _groupExperience];
}
@end

@implementation AVInputPickerInteraction
// audio session handle, delegate handle held real as set. No picker is presented and no input is picked.
- (id)init {
    self = [super init];
    if (self) { _audioSession = nil; _delegate = nil; }
    return self;
}
- (id)audioSession { return _audioSession; }
- (void)setAudioSession:(id)value { _audioSession = value; }
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)value { _delegate = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVInputPickerInteraction: audioSession=%p delegate=%p>", _audioSession, _delegate];
}
@end

@implementation AVInterfaceAlbumArtwork
// url handle, content type handle held real as set. No artwork is loaded and no image is shown.
- (id)init {
    self = [super init];
    if (self) { _url = nil; _contentType = nil; }
    return self;
}
- (id)url { return _url; }
- (void)setUrl:(id)value { _url = value; }
- (id)contentType { return _contentType; }
- (void)setContentType:(id)value { _contentType = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVInterfaceAlbumArtwork: url=%p contentType=%p>", _url, _contentType];
}
@end

@implementation AVInterfaceMediaSelectionOptionSource
// display name handle, identifier handle held real as set. No option is selected and no media is played.
- (id)init {
    self = [super init];
    if (self) { _displayName = nil; _identifier = nil; }
    return self;
}
- (id)displayName { return _displayName; }
- (void)setDisplayName:(id)value { _displayName = value; }
- (id)identifier { return _identifier; }
- (void)setIdentifier:(id)value { _identifier = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVInterfaceMediaSelectionOptionSource: displayName=%p identifier=%p>", _displayName, _identifier];
}
@end

@implementation AVInterfaceMetadata
// title handle, subtitle handle held real as set. No metadata is presented and no artwork is loaded.
- (id)init {
    self = [super init];
    if (self) { _title = nil; _subtitle = nil; }
    return self;
}
- (id)title { return _title; }
- (void)setTitle:(id)value { _title = value; }
- (id)subtitle { return _subtitle; }
- (void)setSubtitle:(id)value { _subtitle = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVInterfaceMetadata: title=%p subtitle=%p>", _title, _subtitle];
}
@end

@implementation AVInterfaceMetadataTemplate
// title handle, subtitle handle held real as set. No template is presented and no artwork is loaded.
- (id)init {
    self = [super init];
    if (self) { _title = nil; _subtitle = nil; }
    return self;
}
- (id)title { return _title; }
- (void)setTitle:(id)value { _title = value; }
- (id)subtitle { return _subtitle; }
- (void)setSubtitle:(id)value { _subtitle = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVInterfaceMetadataTemplate: title=%p subtitle=%p>", _title, _subtitle];
}
@end

@implementation AVInterfaceTimelineSegment
// identifier handle, auxiliary content handle held real as set. No segment is marked and no playback is controlled.
- (id)init {
    self = [super init];
    if (self) { _identifier = nil; _auxiliaryContent = nil; }
    return self;
}
- (id)identifier { return _identifier; }
- (void)setIdentifier:(id)value { _identifier = value; }
- (id)auxiliaryContent { return _auxiliaryContent; }
- (void)setAuxiliaryContent:(id)value { _auxiliaryContent = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVInterfaceTimelineSegment: identifier=%p auxiliaryContent=%p>", _identifier, _auxiliaryContent];
}
@end

@implementation AVInterstitialTimeRange
// time range handle, identifier handle held real as set. No interstitial is scheduled and no playback is controlled.
- (id)init {
    self = [super init];
    if (self) { _timeRange = nil; _identifier = nil; }
    return self;
}
- (id)timeRange { return _timeRange; }
- (void)setTimeRange:(id)value { _timeRange = value; }
- (id)identifier { return _identifier; }
- (void)setIdentifier:(id)value { _identifier = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVInterstitialTimeRange: timeRange=%p identifier=%p>", _timeRange, _identifier];
}
@end

@implementation AVLegibleMediaOptionsMenuController
// player handle, delegate handle held real as set. No menu is presented and no option is selected.
- (id)init {
    self = [super init];
    if (self) { _player = nil; _delegate = nil; }
    return self;
}
- (id)player { return _player; }
- (void)setPlayer:(id)value { _player = value; }
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)value { _delegate = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVLegibleMediaOptionsMenuController: player=%p delegate=%p>", _player, _delegate];
}
@end

@implementation AVNavigationMarkersGroup
// title handle, timed navigation markers handle held real as set. No navigation markers are shown and no playback is controlled.
- (id)init {
    self = [super init];
    if (self) { _title = nil; _timedNavigationMarkers = nil; }
    return self;
}
- (id)title { return _title; }
- (void)setTitle:(id)value { _title = value; }
- (id)timedNavigationMarkers { return _timedNavigationMarkers; }
- (void)setTimedNavigationMarkers:(id)value { _timedNavigationMarkers = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVNavigationMarkersGroup: title=%p timedNavigationMarkers=%p>", _title, _timedNavigationMarkers];
}
@end


@implementation AVPictureInPictureControllerContentSource
// active video call source view handle, active video call content view controller handle held real as set. No picture in picture is started and no video call is presented.
- (id)init {
    self = [super init];
    if (self) { _activeVideoCallSourceView = nil; _activeVideoCallContentViewController = nil; }
    return self;
}
- (id)activeVideoCallSourceView { return _activeVideoCallSourceView; }
- (void)setActiveVideoCallSourceView:(id)value { _activeVideoCallSourceView = value; }
- (id)activeVideoCallContentViewController { return _activeVideoCallContentViewController; }
- (void)setActiveVideoCallContentViewController:(id)value { _activeVideoCallContentViewController = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPictureInPictureControllerContentSource: activeVideoCallSourceView=%p activeVideoCallContentViewController=%p>", _activeVideoCallSourceView, _activeVideoCallContentViewController];
}
@end

@implementation AVPlaybackSpeed
// localized name handle, localized numeric name handle held real as set. No playback speed is applied and no playback is controlled.
- (id)init {
    self = [super init];
    if (self) { _localizedName = nil; _localizedNumericName = nil; }
    return self;
}
- (id)localizedName { return _localizedName; }
- (void)setLocalizedName:(id)value { _localizedName = value; }
- (id)localizedNumericName { return _localizedNumericName; }
- (void)setLocalizedNumericName:(id)value { _localizedNumericName = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlaybackSpeed: localizedName=%p localizedNumericName=%p>", _localizedName, _localizedNumericName];
}
@end


@implementation AVPlaybackUserInterfaceContentArtwork
// artwork url handle, content type handle held real as set. No artwork is loaded and no image is shown.
- (id)init {
    self = [super init];
    if (self) { _artworkUrl = nil; _contentType = nil; }
    return self;
}
- (id)artworkUrl { return _artworkUrl; }
- (void)setArtworkUrl:(id)value { _artworkUrl = value; }
- (id)contentType { return _contentType; }
- (void)setContentType:(id)value { _contentType = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlaybackUserInterfaceContentArtwork: artworkUrl=%p contentType=%p>", _artworkUrl, _contentType];
}
@end

@implementation AVPlaybackUserInterfaceContentMetadata
// title handle, subtitle handle held real as set. No metadata is shown and no playback interface is presented.
- (id)init {
    self = [super init];
    if (self) { _title = nil; _subtitle = nil; }
    return self;
}
- (id)title { return _title; }
- (void)setTitle:(id)value { _title = value; }
- (id)subtitle { return _subtitle; }
- (void)setSubtitle:(id)value { _subtitle = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlaybackUserInterfaceContentMetadata: title=%p subtitle=%p>", _title, _subtitle];
}
@end

@implementation AVPlaybackUserInterfaceContentMetadataTemplate
// artworkRepresentations handle, videoProperties handle held real as set. No template is applied and no metadata is shown.
- (id)init {
    self = [super init];
    if (self) { _artworkRepresentations = nil; _videoProperties = nil; }
    return self;
}
- (id)artworkRepresentations { return _artworkRepresentations; }
- (void)setArtworkRepresentations:(id)value { _artworkRepresentations = value; }
- (id)videoProperties { return _videoProperties; }
- (void)setVideoProperties:(id)value { _videoProperties = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlaybackUserInterfaceContentMetadataTemplate: artworkRepresentations=%p videoProperties=%p>", _artworkRepresentations, _videoProperties];
}
@end

@implementation AVPlaybackUserInterfaceContentVideoProperties
// presentationWidth handle, presentationHeight handle held real as set. No video is shown and no playback interface is presented.
- (id)init {
    self = [super init];
    if (self) { _presentationWidth = nil; _presentationHeight = nil; }
    return self;
}
- (id)presentationWidth { return _presentationWidth; }
- (void)setPresentationWidth:(id)value { _presentationWidth = value; }
- (id)presentationHeight { return _presentationHeight; }
- (void)setPresentationHeight:(id)value { _presentationHeight = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlaybackUserInterfaceContentVideoProperties: presentationWidth=%p presentationHeight=%p>", _presentationWidth, _presentationHeight];
}
@end

@implementation AVPlaybackUserInterfaceMediaSelectionOption
// displayName handle, identifier handle held real as set. No media selection is shown and no option is chosen.
- (id)init {
    self = [super init];
    if (self) { _displayName = nil; _identifier = nil; }
    return self;
}
- (id)displayName { return _displayName; }
- (void)setDisplayName:(id)value { _displayName = value; }
- (id)identifier { return _identifier; }
- (void)setIdentifier:(id)value { _identifier = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlaybackUserInterfaceMediaSelectionOption: displayName=%p identifier=%p>", _displayName, _identifier];
}
@end

@implementation AVPlaybackUserInterfacePlaybackPosition
// position handle, hostTime handle held real as set. No playback position is shown and no playback is moved.
- (id)init {
    self = [super init];
    if (self) { _position = nil; _hostTime = nil; }
    return self;
}
- (id)position { return _position; }
- (void)setPosition:(id)value { _position = value; }
- (id)hostTime { return _hostTime; }
- (void)setHostTime:(id)value { _hostTime = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlaybackUserInterfacePlaybackPosition: position=%p hostTime=%p>", _position, _hostTime];
}
@end

@implementation AVPlaybackUserInterfaceTimelineSegment
// timeRange handle, identifier handle held real as set. No timeline segment is shown and no segment is marked.
- (id)init {
    self = [super init];
    if (self) { _timeRange = nil; _identifier = nil; }
    return self;
}
- (id)timeRange { return _timeRange; }
- (void)setTimeRange:(id)value { _timeRange = value; }
- (id)identifier { return _identifier; }
- (void)setIdentifier:(id)value { _identifier = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlaybackUserInterfaceTimelineSegment: timeRange=%p identifier=%p>", _timeRange, _identifier];
}
@end

@implementation AVPortalViewport
// aspectRatio handle held real as set. No portal viewport is shown and no portal is opened.
- (id)init {
    self = [super init];
    if (self) { _aspectRatio = nil; }
    return self;
}
- (id)aspectRatio { return _aspectRatio; }
- (void)setAspectRatio:(id)value { _aspectRatio = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPortalViewport: aspectRatio=%p>", _aspectRatio];
}
@end

@implementation AVViewport
// portal handle held real as set. No viewport is shown and no portal is opened.
- (id)init {
    self = [super init];
    if (self) { _portal = nil; }
    return self;
}
- (id)portal { return _portal; }
- (void)setPortal:(id)value { _portal = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVViewport: portal=%p>", _portal];
}
@end
