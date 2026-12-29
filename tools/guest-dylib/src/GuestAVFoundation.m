// GuestAVFoundation implementation: the guest AVFoundation
// dylib. API state lives in guest objects; the media clock,
// decoded frames, and audio sink stay host-side behind the
// IOSGuestMediaBridge bridge function (index 1020, player
// ops 50-68 in crates/android-bridge/src/guest_media.rs).
#import "GuestAVFoundation.h"

// --- Host media bridge -----------------------------------------
//
// One symbol, two views: integer-result ops read x0,
// double-result ops read v0. The asm label binds the
// double view to the same host function.

long IOSGuestMediaBridge(long op, void *player, long a, long b, double d);
double IOSGuestMediaBridgeDouble(long op, void *player, long a, long b, double d)
    __asm__("_IOSGuestMediaBridge");

unsigned long strlen(const char *s);

static long ga_op(long op, id player, long a, long b, double d) {
    return IOSGuestMediaBridge(op, (void *)player, a, b, d);
}

static double ga_opd(long op, id player, long a, long b, double d) {
    return IOSGuestMediaBridgeDouble(op, (void *)player, a, b, d);
}

enum {
    GAOpCreated = 50,
    GAOpLoadAssetPath = 51,
    GAOpPlay = 52,
    GAOpPause = 53,
    GAOpSeek = 54,
    GAOpCurrentTime = 55,
    GAOpDuration = 56,
    GAOpRate = 57,
    GAOpSetRate = 58,
    GAOpSetLayer = 59,
    GAOpAddTimeObserver = 60,
    GAOpRemoveTimeObserver = 61,
    GAOpTick = 62,
    GAOpAudioPlayed = 63,
    GAOpSetVolume = 64,
    GAOpSetMuted = 65,
    GAOpFrameSize = 66,
    GAOpAssetDuration = 67,
    GAOpAssetFrameSize = 68,
    GAOpSetSessionVolume = 69,
    GAOpSessionVolume = 70,
};

// --- CMTime ----------------------------------------------------

const CMTime kCMTimeZero = {0, 1, kCMTimeFlags_Valid, 0};
const CMTime kCMTimeInvalid = {0, 0, 0, 0};
const CMTime kCMTimePositiveInfinity = {
    0, 0, kCMTimeFlags_Valid | kCMTimeFlags_PositiveInfinity, 0};
const CMTime kCMTimeNegativeInfinity = {
    0, 0, kCMTimeFlags_Valid | kCMTimeFlags_NegativeInfinity, 0};
const CMTime kCMTimeIndefinite = {
    0, 0, kCMTimeFlags_Valid | kCMTimeFlags_Indefinite, 0};

CMTime CMTimeMake(CMTimeValue value, CMTimeScale timescale) {
    CMTime time;
    time.value = value;
    time.timescale = timescale;
    time.flags = kCMTimeFlags_Valid;
    time.epoch = 0;
    return time;
}

CMTime CMTimeMakeWithSeconds(double seconds, CMTimeScale preferredTimescale) {
    CMTimeScale timescale = preferredTimescale > 0 ? preferredTimescale : 600;
    double scaled = seconds * (double)timescale;
    CMTimeValue value = (CMTimeValue)(scaled >= 0 ? scaled + 0.5 : scaled - 0.5);
    return CMTimeMake(value, timescale);
}

double CMTimeGetSeconds(CMTime time) {
    if (!(time.flags & kCMTimeFlags_Valid) || time.timescale == 0) {
        return 0;
    }
    return (double)time.value / (double)time.timescale;
}

int CMTimeCompare(CMTime time1, CMTime time2) {
    double a = CMTimeGetSeconds(time1);
    double b = CMTimeGetSeconds(time2);
    if (a < b) {
        return -1;
    }
    if (a > b) {
        return 1;
    }
    return 0;
}

CMTime CMTimeAdd(CMTime time1, CMTime time2) {
    return CMTimeMakeWithSeconds(CMTimeGetSeconds(time1) + CMTimeGetSeconds(time2),
                                 600);
}

CMTime CMTimeSubtract(CMTime time1, CMTime time2) {
    return CMTimeMakeWithSeconds(CMTimeGetSeconds(time1) - CMTimeGetSeconds(time2),
                                 600);
}

// --- Constants ---------------------------------------------------

AVMediaType const AVMediaTypeVideo = @"vide";
AVMediaType const AVMediaTypeAudio = @"soun";

AVLayerVideoGravity const AVLayerVideoGravityResize = @"resize";
AVLayerVideoGravity const AVLayerVideoGravityResizeAspect = @"resizeAspect";
AVLayerVideoGravity const AVLayerVideoGravityResizeAspectFill = @"resizeAspectFill";

AVAudioSessionCategory const AVAudioSessionCategoryPlayback = @"AVAudioSessionCategoryPlayback";
AVAudioSessionCategory const AVAudioSessionCategorySoloAmbient = @"AVAudioSessionCategorySoloAmbient";
AVAudioSessionCategory const AVAudioSessionCategoryAmbient = @"AVAudioSessionCategoryAmbient";

// --- Internal cross-class helpers --------------------------------

@interface AVAsset (GuestAVInternal)
- (NSString *)ga_path;
- (double)ga_durationSeconds;
- (void)ga_setPath:(NSString *)path;
@end

@interface AVPlayerItem (GuestAVInternal)
- (void)ga_setPlayer:(AVPlayer *)player;
- (AVPlayer *)ga_player;
@end

@interface AVAssetTrack (GuestAVInternal)
+ (AVAssetTrack *)ga_trackWithMediaType:(AVMediaType)mediaType;
@end

// --- AVAssetTrack ------------------------------------------------

@implementation AVAssetTrack

+ (AVAssetTrack *)ga_trackWithMediaType:(AVMediaType)mediaType {
    AVAssetTrack *track = [[AVAssetTrack alloc] init];
    track->_mediaType = mediaType;
    return track;
}

- (AVMediaType)mediaType {
    return _mediaType;
}

@end

// --- AVAsset -----------------------------------------------------

@implementation AVAsset

- (id)init {
    self = [super init];
    if (self) {
        _path = nil;
        _durationCache = 0;
        _durationLoaded = NO;
    }
    return self;
}

- (NSString *)ga_path {
    return _path;
}

- (void)ga_setPath:(NSString *)path {
    _path = path;
    _durationLoaded = NO;
}

- (double)ga_durationSeconds {
    if (!_durationLoaded) {
        _durationLoaded = YES;
        _durationCache = 0;
        if (_path) {
            const char *utf8 = [_path UTF8String];
            if (utf8) {
                _durationCache = ga_opd(GAOpAssetDuration, nil, (long)utf8,
                                        (long)strlen(utf8), 0);
            }
        }
    }
    return _durationCache;
}

- (CMTime)duration {
    return CMTimeMakeWithSeconds([self ga_durationSeconds], 600);
}

- (NSArray *)tracks {
    NSMutableArray *tracks = [[NSMutableArray alloc] init];
    BOOL hasVideo = NO;
    if (_path) {
        const char *utf8 = [_path UTF8String];
        if (utf8) {
            hasVideo =
                ga_op(GAOpAssetFrameSize, nil, (long)utf8, (long)strlen(utf8), 0) != 0;
        }
    }
    if (hasVideo) {
        [tracks addObject:[AVAssetTrack ga_trackWithMediaType:AVMediaTypeVideo]];
    }
    [tracks addObject:[AVAssetTrack ga_trackWithMediaType:AVMediaTypeAudio]];
    return tracks;
}

- (NSArray *)tracksWithMediaType:(AVMediaType)mediaType {
    NSMutableArray *matches = [[NSMutableArray alloc] init];
    NSArray *all = [self tracks];
    NSUInteger count = [all count];
    for (NSUInteger i = 0; i < count; i++) {
        AVAssetTrack *track = [all objectAtIndex:i];
        if ([[track mediaType] isEqualToString:mediaType]) {
            [matches addObject:track];
        }
    }
    return matches;
}

- (BOOL)isPlayable {
    return [self ga_durationSeconds] > 0;
}

@end

// --- AVURLAsset --------------------------------------------------

@implementation AVURLAsset

+ (AVURLAsset *)URLAssetWithURL:(NSURL *)url options:(NSDictionary *)options {
    return [[AVURLAsset alloc] initWithURL:url options:options];
}

- (id)initWithURL:(NSURL *)url options:(NSDictionary *)options {
    self = [super init];
    if (!self) {
        return nil;
    }
    _url = url;
    NSString *path = url ? [url path] : nil;
    if (!path || [path length] == 0) {
        NSString *absolute = url ? [url absoluteString] : nil;
        if (absolute && [absolute hasPrefix:@"file://"]) {
            path = [absolute substringFromIndex:7];
            if ([path hasPrefix:@"localhost/"]) {
                path = [path substringFromIndex:9];
            }
        } else {
            path = absolute;
        }
    }
    [self ga_setPath:path];
    return self;
}

- (NSURL *)URL {
    return _url;
}

@end

// --- AVPlayerItem ------------------------------------------------

@implementation AVPlayerItem

+ (AVPlayerItem *)playerItemWithAsset:(AVAsset *)asset {
    return [[AVPlayerItem alloc] initWithAsset:asset];
}

- (id)initWithAsset:(AVAsset *)asset {
    self = [super init];
    if (self) {
        _asset = asset;
        _player = nil;
    }
    return self;
}

- (AVAsset *)asset {
    return _asset;
}

- (void)ga_setPlayer:(AVPlayer *)player {
    _player = player;
}

- (AVPlayer *)ga_player {
    return _player;
}

- (AVPlayerItemStatus)status {
    if (_player) {
        return ga_opd(GAOpDuration, _player, 0, 0, 0) > 0
                   ? AVPlayerItemStatusReadyToPlay
                   : AVPlayerItemStatusUnknown;
    }
    return [_asset ga_durationSeconds] > 0 ? AVPlayerItemStatusReadyToPlay
                                           : AVPlayerItemStatusUnknown;
}

- (CMTime)duration {
    if (_player) {
        return CMTimeMakeWithSeconds(ga_opd(GAOpDuration, _player, 0, 0, 0), 600);
    }
    return [_asset duration];
}

- (CMTime)currentTime {
    if (_player) {
        return CMTimeMakeWithSeconds(ga_opd(GAOpCurrentTime, _player, 0, 0, 0), 600);
    }
    return kCMTimeZero;
}

- (NSArray *)tracks {
    return [_asset tracks];
}

@end

// --- AVPlayer ----------------------------------------------------

@implementation AVPlayer

+ (AVPlayer *)playerWithPlayerItem:(AVPlayerItem *)item {
    return [[AVPlayer alloc] initWithPlayerItem:item];
}

- (id)init {
    self = [super init];
    if (self) {
        _currentItem = nil;
        _volume = 1;
        _muted = NO;
        ga_op(GAOpCreated, self, 0, 0, 0);
    }
    return self;
}

- (id)initWithPlayerItem:(AVPlayerItem *)item {
    self = [self init];
    if (self) {
        [self replaceCurrentItemWithPlayerItem:item];
    }
    return self;
}

- (AVPlayerItem *)currentItem {
    return _currentItem;
}

- (void)replaceCurrentItemWithPlayerItem:(AVPlayerItem *)item {
    if (_currentItem && _currentItem != item) {
        [_currentItem ga_setPlayer:nil];
    }
    _currentItem = item;
    if (item) {
        [item ga_setPlayer:self];
        NSString *path = [[item asset] ga_path];
        if (path) {
            const char *utf8 = [path UTF8String];
            if (utf8) {
                ga_op(GAOpLoadAssetPath, self, (long)utf8, (long)strlen(utf8), 0);
            }
        }
    }
}

- (void)play {
    ga_op(GAOpPlay, self, 0, 0, 0);
}

- (void)pause {
    ga_op(GAOpPause, self, 0, 0, 0);
}

- (void)seekToTime:(CMTime)time {
    ga_op(GAOpSeek, self, 0, 0, CMTimeGetSeconds(time));
}

- (CMTime)currentTime {
    return CMTimeMakeWithSeconds(ga_opd(GAOpCurrentTime, self, 0, 0, 0), 600);
}

- (float)rate {
    return (float)ga_opd(GAOpRate, self, 0, 0, 0);
}

- (void)setRate:(float)rate {
    ga_op(GAOpSetRate, self, 0, 0, (double)rate);
}

- (id)addPeriodicTimeObserverForInterval:(CMTime)interval
                                   queue:(id)queue
                              usingBlock:(void (^)(CMTime time))block {
    long observerId =
        ga_op(GAOpAddTimeObserver, self, (long)block, 0, CMTimeGetSeconds(interval));
    return [NSNumber numberWithUnsignedLong:(unsigned long)observerId];
}

- (void)removeTimeObserver:(id)observer {
    long observerId = 0;
    if (observer && [observer respondsToSelector:@selector(unsignedLongValue)]) {
        observerId = (long)[observer unsignedLongValue];
    }
    ga_op(GAOpRemoveTimeObserver, self, observerId, 0, 0);
}

- (float)volume {
    return _volume;
}

- (void)setVolume:(float)volume {
    _volume = volume < 0 ? 0 : (volume > 1 ? 1 : volume);
    ga_op(GAOpSetVolume, self, 0, 0, (double)_volume);
}

- (BOOL)isMuted {
    return _muted;
}

- (BOOL)muted {
    return _muted;
}

- (void)setMuted:(BOOL)muted {
    _muted = muted;
    ga_op(GAOpSetMuted, self, muted ? 1 : 0, 0, 0);
}

@end

// --- AVPlayerLayer -----------------------------------------------

@implementation AVPlayerLayer

+ (AVPlayerLayer *)playerLayerWithPlayer:(AVPlayer *)player {
    return [[AVPlayerLayer alloc] initWithPlayer:player];
}

- (id)init {
    self = [super init];
    if (self) {
        _player = nil;
        _videoGravity = AVLayerVideoGravityResizeAspect;
    }
    return self;
}

- (id)initWithPlayer:(AVPlayer *)player {
    self = [self init];
    if (self) {
        [self setPlayer:player];
    }
    return self;
}

- (AVPlayer *)player {
    return _player;
}

- (void)setPlayer:(AVPlayer *)player {
    if (_player && _player != player) {
        ga_op(GAOpSetLayer, _player, 0, 0, 0);
    }
    _player = player;
    if (player) {
        ga_op(GAOpSetLayer, player, (long)self, 0, 0);
    }
}

- (AVLayerVideoGravity)videoGravity {
    return _videoGravity;
}

- (void)setVideoGravity:(AVLayerVideoGravity)gravity {
    _videoGravity = gravity;
    if ([gravity isEqualToString:AVLayerVideoGravityResize]) {
        [self setContentsGravity:kCAGravityResize];
    } else if ([gravity isEqualToString:AVLayerVideoGravityResizeAspectFill]) {
        [self setContentsGravity:kCAGravityResizeAspectFill];
    } else {
        [self setContentsGravity:kCAGravityResizeAspect];
    }
}

// The host owns this layer's contents (the current video
// frame). Guest CALayer content pushes carry a nil guest
// image and would clear the host frame, so gravity/scale
// changes re-push the frame after bridging, and manual
// contents are ignored.
- (void)ga_refreshContents {
    if (_player) {
        ga_op(GAOpSetLayer, _player, (long)self, 0, 0);
    }
}

- (void)setContentsGravity:(CALayerContentsGravity)gravity {
    [super setContentsGravity:gravity];
    [self ga_refreshContents];
}

- (void)setContentsScale:(CGFloat)scale {
    [super setContentsScale:scale];
    [self ga_refreshContents];
}

- (void)setContents:(id)contents {
    (void)contents;
}

- (BOOL)isReadyForDisplay {
    return _player != nil;
}

@end

// --- AVAudioSession ----------------------------------------------
//
// Category and activation are guest-side state. The output
// volume lives host-side in the audio channel: the launcher
// applies it as AudioTrack volume. There is no guest setter
// for outputVolume (it is read-only on iOS); the fixture
// drives it through the bridge op directly.

@implementation AVAudioSession

+ (AVAudioSession *)sharedInstance {
    static AVAudioSession *instance = nil;
    if (!instance) {
        instance = [[AVAudioSession alloc] init];
        instance->_category = AVAudioSessionCategorySoloAmbient;
    }
    return instance;
}

- (BOOL)setCategory:(AVAudioSessionCategory)category error:(NSError **)error {
    // Success clears the out-param: engines that do not
    // pre-nil it read stack garbage as failure and disable
    // audio.
    if (error) {
        *error = nil;
    }
    _category = category;
    return YES;
}

- (BOOL)setCategory:(AVAudioSessionCategory)category
        withOptions:(AVAudioSessionCategoryOptions)options
              error:(NSError **)error {
    (void)options;
    return [self setCategory:category error:error];
}

- (AVAudioSessionCategory)category {
    return _category;
}

- (BOOL)setActive:(BOOL)active error:(NSError **)error {
    if (error) {
        *error = nil;
    }
    _active = active;
    return YES;
}

- (float)outputVolume {
    return (float)ga_opd(GAOpSessionVolume, self, 0, 0, 0);
}

@end

@implementation AVAssetCache
// Values held real as set; queries record their argument and return the held handle. No media is downloaded or cached.
- (id)init {
    self = [super init];
    if (self) { _playableOffline = NO; _presentationLanguages = nil; _presentationSettings = nil; _selectionOptions = nil; _lastQuery = nil; }
    return self;
}
- (BOOL)isPlayableOffline { return _playableOffline; }
- (BOOL)playableOffline { return _playableOffline; }
- (void)setPlayableOffline:(BOOL)value { _playableOffline = value; }
- (void)setPresentationLanguages:(id)value { _presentationLanguages = value; }
- (id)mediaPresentationLanguagesFor:(id)query { _lastQuery = query; return _presentationLanguages; }
- (void)setPresentationSettings:(id)value { _presentationSettings = value; }
- (id)mediaPresentationSettingsFor:(id)query { _lastQuery = query; return _presentationSettings; }
- (void)setSelectionOptions:(id)value { _selectionOptions = value; }
- (id)mediaSelectionOptionsIn:(id)query { _lastQuery = query; return _selectionOptions; }
- (id)mediaSelectionOptionsInMediaSelectionGroup:(id)query { _lastQuery = query; return _selectionOptions; }
- (id)lastQuery { return _lastQuery; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetCache: playableOffline=%d>", _playableOffline];
}
@end

@implementation AVAssetDownloadConfiguration
// Values held real as set. No media is downloaded.
- (id)init {
    self = [super init];
    if (self) { _asset = nil; _title = nil; _artworkData = nil; _auxiliaryContentConfigurations = nil; _primaryContentConfiguration = nil; _optimizesAuxiliary = NO; _downloadsInterstitial = NO; _interstitialCriteria = nil; _interstitialCharacteristic = nil; }
    return self;
}
- (id)initWithAsset:(id)asset title:(id)title {
    self = [self init];
    if (self) { _asset = asset; _title = title; }
    return self;
}
+ (id)downloadConfigurationWithAsset:(id)asset title:(id)title {
    return [[self alloc] initWithAsset:asset title:title];
}
- (id)asset { return _asset; }
- (void)setAsset:(id)value { _asset = value; }
- (id)title { return _title; }
- (void)setTitle:(id)value { _title = value; }
- (id)artworkData { return _artworkData; }
- (void)setArtworkData:(id)value { _artworkData = value; }
- (id)auxiliaryContentConfigurations { return _auxiliaryContentConfigurations; }
- (void)setAuxiliaryContentConfigurations:(id)value { _auxiliaryContentConfigurations = value; }
- (id)primaryContentConfiguration { return _primaryContentConfiguration; }
- (void)setPrimaryContentConfiguration:(id)value { _primaryContentConfiguration = value; }
- (BOOL)optimizesAuxiliaryContentConfigurations { return _optimizesAuxiliary; }
- (void)setOptimizesAuxiliaryContentConfigurations:(BOOL)value { _optimizesAuxiliary = value; }
- (BOOL)downloadsInterstitialAssets { return _downloadsInterstitial; }
- (void)setDownloadsInterstitialAssets:(BOOL)value { _downloadsInterstitial = value; }
- (void)setInterstitialMediaSelectionCriteria:(id)criteria forMediaCharacteristic:(id)characteristic { _interstitialCriteria = criteria; _interstitialCharacteristic = characteristic; }
- (id)interstitialCriteria { return _interstitialCriteria; }
- (id)interstitialCharacteristic { return _interstitialCharacteristic; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetDownloadConfiguration: asset=%p title=%p>", _asset, _title];
}
@end

@implementation AVAssetDownloadContentConfiguration
// Values held real as set. No media is downloaded.
- (id)init {
    self = [super init];
    if (self) { _mediaSelections = nil; _variantQualifiers = nil; }
    return self;
}
- (id)mediaSelections { return _mediaSelections; }
- (void)setMediaSelections:(id)value { _mediaSelections = value; }
- (id)variantQualifiers { return _variantQualifiers; }
- (void)setVariantQualifiers:(id)value { _variantQualifiers = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetDownloadContentConfiguration: mediaSelections=%p>", _mediaSelections];
}
@end

@implementation AVAssetDownloadStorageManagementPolicy
// Values held real as set. No media is downloaded or evicted.
- (id)init {
    self = [super init];
    if (self) { _expirationDate = nil; _priority = 0; }
    return self;
}
- (id)initWithExpirationDate:(id)expirationDate priority:(NSInteger)priority {
    self = [self init];
    if (self) { _expirationDate = expirationDate; _priority = priority; }
    return self;
}
- (id)expirationDate { return _expirationDate; }
- (void)setExpirationDate:(id)value { _expirationDate = value; }
- (NSInteger)priority { return _priority; }
- (void)setPriority:(NSInteger)value { _priority = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetDownloadStorageManagementPolicy: expirationDate=%p priority=%ld>", _expirationDate, (long)_priority];
}
@end

@implementation AVAssetDownloadStorageManager
// Policies held real per URL/asset handle; a nil policy removes it. No media is downloaded or evicted.
- (id)init {
    self = [super init];
    if (self) {
        for (int i = 0; i < 16; i++) { _urlKeys[i] = nil; _urlPolicies[i] = nil; _assetKeys[i] = nil; _assetPolicies[i] = nil; }
    }
    return self;
}
+ (id)sharedDownloadStorageManager {
    static AVAssetDownloadStorageManager *instance = nil;
    if (!instance) { instance = [[AVAssetDownloadStorageManager alloc] init]; }
    return instance;
}
+ (id)shared { return [self sharedDownloadStorageManager]; }
- (void)setPolicy:(id)policy forKey:(id)key keys:(id *)keys policies:(id *)policies {
    int freeSlot = -1;
    for (int i = 0; i < 16; i++) {
        if (keys[i] == key) { policies[i] = policy; if (!policy) { keys[i] = nil; } return; }
        if (!keys[i] && freeSlot < 0) { freeSlot = i; }
    }
    if (policy && freeSlot >= 0) { keys[freeSlot] = key; policies[freeSlot] = policy; }
}
- (id)policyForKey:(id)key keys:(id *)keys policies:(id *)policies {
    for (int i = 0; i < 16; i++) { if (keys[i] == key) { return policies[i]; } }
    return nil;
}
- (NSInteger)countKeys:(id *)keys {
    NSInteger n = 0;
    for (int i = 0; i < 16; i++) { if (keys[i]) { n++; } }
    return n;
}
- (void)setStorageManagementPolicy:(id)policy forURL:(id)url { [self setPolicy:policy forKey:url keys:_urlKeys policies:_urlPolicies]; }
- (id)storageManagementPolicyForURL:(id)url { return [self policyForKey:url keys:_urlKeys policies:_urlPolicies]; }
- (void)setStorageManagementPolicy:(id)policy for:(id)asset { [self setPolicy:policy forKey:asset keys:_assetKeys policies:_assetPolicies]; }
- (id)storageManagementPolicyFor:(id)asset { return [self policyForKey:asset keys:_assetKeys policies:_assetPolicies]; }
- (NSInteger)urlPolicyCount { return [self countKeys:_urlKeys]; }
- (NSInteger)assetPolicyCount { return [self countKeys:_assetPolicies]; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetDownloadStorageManager: urlPolicies=%ld assetPolicies=%ld>", (long)[self urlPolicyCount], (long)[self assetPolicyCount]];
}
@end


@implementation AVAssetExportSessionResumptionState
// Values held real as set. No export is resumed.
- (id)init {
    self = [super init];
    if (self) { _configurationFailureReason = nil; _resumingFromPreviousState = NO; _resumptionConfigured = NO; }
    return self;
}
- (id)configurationFailureReason { return _configurationFailureReason; }
- (void)setConfigurationFailureReason:(id)value { _configurationFailureReason = value; }
- (BOOL)resumingFromPreviousState { return _resumingFromPreviousState; }
- (void)setResumingFromPreviousState:(BOOL)value { _resumingFromPreviousState = value; }
- (BOOL)resumptionConfigured { return _resumptionConfigured; }
- (void)setResumptionConfigured:(BOOL)value { _resumptionConfigured = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetExportSessionResumptionState: configurationFailureReason=%p resuming=%d configured=%d>", _configurationFailureReason, (int)_resumingFromPreviousState, (int)_resumptionConfigured];
}
@end

@implementation AVAssetImageGenerator
// Values held real as set; generation requests counted, no image returned. No frame is decoded.
- (id)init {
    self = [super init];
    if (self) {
        _asset = nil; _apertureMode = nil; _appliesPreferredTrackTransform = NO;
        _maximumWidth = 0; _maximumHeight = 0;
        _requestedTimeToleranceBefore = 0; _requestedTimeToleranceAfter = 0;
        _videoComposition = nil; _customVideoCompositor = nil;
        _dynamicRangePolicy = 0; _generationRequests = 0; _cancelCount = 0;
    }
    return self;
}
- (id)initWithAsset:(id)asset {
    self = [self init];
    if (self) { _asset = asset; }
    return self;
}
+ (id)assetImageGeneratorWithAsset:(id)asset { return [[AVAssetImageGenerator alloc] initWithAsset:asset]; }
- (id)asset { return _asset; }
- (id)apertureMode { return _apertureMode; }
- (void)setApertureMode:(id)value { _apertureMode = value; }
- (BOOL)appliesPreferredTrackTransform { return _appliesPreferredTrackTransform; }
- (void)setAppliesPreferredTrackTransform:(BOOL)value { _appliesPreferredTrackTransform = value; }
- (void)setMaximumSizeWidth:(double)width height:(double)height { _maximumWidth = width; _maximumHeight = height; }
- (double)maximumWidth { return _maximumWidth; }
- (double)maximumHeight { return _maximumHeight; }
- (NSInteger)requestedTimeToleranceBefore { return _requestedTimeToleranceBefore; }
- (void)setRequestedTimeToleranceBefore:(NSInteger)value { _requestedTimeToleranceBefore = value; }
- (NSInteger)requestedTimeToleranceAfter { return _requestedTimeToleranceAfter; }
- (void)setRequestedTimeToleranceAfter:(NSInteger)value { _requestedTimeToleranceAfter = value; }
- (id)videoComposition { return _videoComposition; }
- (void)setVideoComposition:(id)value { _videoComposition = value; }
- (id)customVideoCompositor { return _customVideoCompositor; }
- (void)setCustomVideoCompositor:(id)value { _customVideoCompositor = value; }
- (NSInteger)dynamicRangePolicy { return _dynamicRangePolicy; }
- (void)setDynamicRangePolicy:(NSInteger)value { _dynamicRangePolicy = value; }
- (id)copyCGImageAtTime:(NSInteger)time { (void)time; _generationRequests++; return nil; }
- (void)generateCGImages:(NSInteger)count { _generationRequests += count; }
- (NSInteger)generationRequests { return _generationRequests; }
- (void)cancelAllCGImageGeneration { _cancelCount++; }
- (NSInteger)cancelCount { return _cancelCount; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetImageGenerator: asset=%p generationRequests=%ld>", _asset, (long)_generationRequests];
}
@end

@implementation AVAssetPlaybackAssistant
// asset and playback configuration options handles and load request count held real as set. No playback is configured.
- (id)init {
    self = [super init];
    if (self) { _asset = nil; _configurationOptions = nil; _loadRequestCount = 0; }
    return self;
}
- (id)initWithAsset:(id)asset {
    self = [self init];
    if (self) { _asset = asset; }
    return self;
}
+ (id)assetPlaybackAssistantWithAsset:(id)asset { return [[AVAssetPlaybackAssistant alloc] initWithAsset:asset]; }
- (id)asset { return _asset; }
- (id)configurationOptions { return _configurationOptions; }
- (void)setConfigurationOptions:(id)value { _configurationOptions = value; }
- (NSInteger)loadRequestCount { return _loadRequestCount; }
- (void)setLoadRequestCount:(NSInteger)value { _loadRequestCount = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetPlaybackAssistant: asset=%p configurationOptions=%p loadRequestCount=%ld>", _asset, _configurationOptions, (long)_loadRequestCount];
}
@end

@implementation AVAssetReaderOutput
// media type handle, always-copies-sample-data, supports-random-access and configuration-final flags and sample buffer count held real as set. No sample is read.
- (id)init {
    self = [super init];
    if (self) { _mediaType = nil; _alwaysCopiesSampleData = NO; _supportsRandomAccess = NO; _configurationFinal = NO; _sampleBufferCount = 0; }
    return self;
}
- (id)mediaType { return _mediaType; }
- (void)setMediaType:(id)value { _mediaType = value; }
- (BOOL)alwaysCopiesSampleData { return _alwaysCopiesSampleData; }
- (void)setAlwaysCopiesSampleData:(BOOL)value { _alwaysCopiesSampleData = value; }
- (BOOL)supportsRandomAccess { return _supportsRandomAccess; }
- (void)setSupportsRandomAccess:(BOOL)value { _supportsRandomAccess = value; }
- (BOOL)configurationFinal { return _configurationFinal; }
- (void)setConfigurationFinal:(BOOL)value { _configurationFinal = value; }
- (NSInteger)sampleBufferCount { return _sampleBufferCount; }
- (void)setSampleBufferCount:(NSInteger)value { _sampleBufferCount = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetReaderOutput: mediaType=%p alwaysCopiesSampleData=%d supportsRandomAccess=%d configurationFinal=%d sampleBufferCount=%ld>", _mediaType, (int)_alwaysCopiesSampleData, (int)_supportsRandomAccess, (int)_configurationFinal, (long)_sampleBufferCount];
}
@end

@implementation AVAssetReaderOutputCaptionAdaptor
// asset reader track output and validation delegate handles and caption group count held real as set. No caption group is read.
- (id)init {
    self = [super init];
    if (self) { _assetReaderTrackOutput = nil; _validationDelegate = nil; _captionGroupCount = 0; }
    return self;
}
- (id)initWithAssetReaderTrackOutput:(id)assetReaderTrackOutput {
    self = [self init];
    if (self) { _assetReaderTrackOutput = assetReaderTrackOutput; }
    return self;
}
+ (id)assetReaderOutputCaptionAdaptorWithAssetReaderTrackOutput:(id)assetReaderTrackOutput { return [[AVAssetReaderOutputCaptionAdaptor alloc] initWithAssetReaderTrackOutput:assetReaderTrackOutput]; }
- (id)assetReaderTrackOutput { return _assetReaderTrackOutput; }
- (id)validationDelegate { return _validationDelegate; }
- (void)setValidationDelegate:(id)value { _validationDelegate = value; }
- (NSInteger)captionGroupCount { return _captionGroupCount; }
- (void)setCaptionGroupCount:(NSInteger)value { _captionGroupCount = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetReaderOutputCaptionAdaptor: assetReaderTrackOutput=%p validationDelegate=%p captionGroupCount=%ld>", _assetReaderTrackOutput, _validationDelegate, (long)_captionGroupCount];
}
@end

@implementation AVAssetReaderOutputMetadataAdaptor
// asset reader track output handle and timed metadata group count held real as set. No metadata group is read.
- (id)init {
    self = [super init];
    if (self) { _assetReaderTrackOutput = nil; _timedMetadataGroupCount = 0; }
    return self;
}
- (id)initWithAssetReaderTrackOutput:(id)assetReaderTrackOutput {
    self = [self init];
    if (self) { _assetReaderTrackOutput = assetReaderTrackOutput; }
    return self;
}
+ (id)assetReaderOutputMetadataAdaptorWithAssetReaderTrackOutput:(id)assetReaderTrackOutput { return [[AVAssetReaderOutputMetadataAdaptor alloc] initWithAssetReaderTrackOutput:assetReaderTrackOutput]; }
- (id)assetReaderTrackOutput { return _assetReaderTrackOutput; }
- (NSInteger)timedMetadataGroupCount { return _timedMetadataGroupCount; }
- (void)setTimedMetadataGroupCount:(NSInteger)value { _timedMetadataGroupCount = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetReaderOutputMetadataAdaptor: assetReaderTrackOutput=%p timedMetadataGroupCount=%ld>", _assetReaderTrackOutput, (long)_timedMetadataGroupCount];
}
@end

@implementation AVAssetResourceLoader
// delegate and delegate queue handles and preloads-eligible-content-keys and sends-client-data flags held real as set. No resource is loaded.
- (id)init {
    self = [super init];
    if (self) { _delegate = nil; _delegateQueue = nil; _preloadsEligibleContentKeys = NO; _sendsCommonMediaClientDataAsHTTPHeaders = NO; }
    return self;
}
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)value { _delegate = value; }
- (id)delegateQueue { return _delegateQueue; }
- (void)setDelegateQueue:(id)value { _delegateQueue = value; }
- (BOOL)preloadsEligibleContentKeys { return _preloadsEligibleContentKeys; }
- (void)setPreloadsEligibleContentKeys:(BOOL)value { _preloadsEligibleContentKeys = value; }
- (BOOL)sendsCommonMediaClientDataAsHTTPHeaders { return _sendsCommonMediaClientDataAsHTTPHeaders; }
- (void)setSendsCommonMediaClientDataAsHTTPHeaders:(BOOL)value { _sendsCommonMediaClientDataAsHTTPHeaders = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetResourceLoader: delegate=%p delegateQueue=%p preloadsEligibleContentKeys=%d sendsCommonMediaClientDataAsHTTPHeaders=%d>", _delegate, _delegateQueue, (int)_preloadsEligibleContentKeys, (int)_sendsCommonMediaClientDataAsHTTPHeaders];
}
@end

@implementation AVAssetResourceLoadingContentInformationRequest
// content type, allowed content types and renewal date handles, content length and byte-range and entire-length flags held real as set. No resource is loaded.
- (id)init {
    self = [super init];
    if (self) { _contentType = nil; _allowedContentTypes = nil; _renewalDate = nil; _contentLength = 0; _byteRangeAccessSupported = NO; _entireLengthAvailableOnDemand = NO; }
    return self;
}
- (id)contentType { return _contentType; }
- (void)setContentType:(id)value { _contentType = value; }
- (id)allowedContentTypes { return _allowedContentTypes; }
- (void)setAllowedContentTypes:(id)value { _allowedContentTypes = value; }
- (id)renewalDate { return _renewalDate; }
- (void)setRenewalDate:(id)value { _renewalDate = value; }
- (NSInteger)contentLength { return _contentLength; }
- (void)setContentLength:(NSInteger)value { _contentLength = value; }
- (BOOL)byteRangeAccessSupported { return _byteRangeAccessSupported; }
- (void)setByteRangeAccessSupported:(BOOL)value { _byteRangeAccessSupported = value; }
- (BOOL)entireLengthAvailableOnDemand { return _entireLengthAvailableOnDemand; }
- (void)setEntireLengthAvailableOnDemand:(BOOL)value { _entireLengthAvailableOnDemand = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetResourceLoadingContentInformationRequest: contentType=%p allowedContentTypes=%p renewalDate=%p contentLength=%ld byteRangeAccessSupported=%d entireLengthAvailableOnDemand=%d>", _contentType, _allowedContentTypes, _renewalDate, (long)_contentLength, (int)_byteRangeAccessSupported, (int)_entireLengthAvailableOnDemand];
}
@end

@implementation AVAssetResourceLoadingDataRequest
// requested offset, requested length and current offset, requests-all-data flag and responded data handle held real as set. No resource is loaded.
- (id)init {
    self = [super init];
    if (self) { _requestedOffset = 0; _requestedLength = 0; _currentOffset = 0; _requestsAllDataToEndOfResource = NO; _respondedData = nil; }
    return self;
}
- (NSInteger)requestedOffset { return _requestedOffset; }
- (void)setRequestedOffset:(NSInteger)value { _requestedOffset = value; }
- (NSInteger)requestedLength { return _requestedLength; }
- (void)setRequestedLength:(NSInteger)value { _requestedLength = value; }
- (NSInteger)currentOffset { return _currentOffset; }
- (void)setCurrentOffset:(NSInteger)value { _currentOffset = value; }
- (BOOL)requestsAllDataToEndOfResource { return _requestsAllDataToEndOfResource; }
- (void)setRequestsAllDataToEndOfResource:(BOOL)value { _requestsAllDataToEndOfResource = value; }
- (id)respondedData { return _respondedData; }
- (void)setRespondedData:(id)value { _respondedData = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetResourceLoadingDataRequest: requestedOffset=%ld requestedLength=%ld currentOffset=%ld requestsAllDataToEndOfResource=%d respondedData=%p>", (long)_requestedOffset, (long)_requestedLength, (long)_currentOffset, (int)_requestsAllDataToEndOfResource, _respondedData];
}
@end

@implementation AVAssetResourceLoadingRequest
// request, content information request, data request, redirect, response and requestor handles and cancelled and finished flags held real as set. No resource is loaded and no content key is requested.
- (id)init {
    self = [super init];
    if (self) { _request = nil; _contentInformationRequest = nil; _dataRequest = nil; _redirect = nil; _response = nil; _requestor = nil; _cancelled = NO; _finished = NO; }
    return self;
}
- (id)request { return _request; }
- (void)setRequest:(id)value { _request = value; }
- (id)contentInformationRequest { return _contentInformationRequest; }
- (void)setContentInformationRequest:(id)value { _contentInformationRequest = value; }
- (id)dataRequest { return _dataRequest; }
- (void)setDataRequest:(id)value { _dataRequest = value; }
- (id)redirect { return _redirect; }
- (void)setRedirect:(id)value { _redirect = value; }
- (id)response { return _response; }
- (void)setResponse:(id)value { _response = value; }
- (id)requestor { return _requestor; }
- (void)setRequestor:(id)value { _requestor = value; }
- (BOOL)cancelled { return _cancelled; }
- (void)setCancelled:(BOOL)value { _cancelled = value; }
- (BOOL)finished { return _finished; }
- (void)setFinished:(BOOL)value { _finished = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetResourceLoadingRequest: request=%p contentInformationRequest=%p dataRequest=%p redirect=%p response=%p requestor=%p cancelled=%d finished=%d>", _request, _contentInformationRequest, _dataRequest, _redirect, _response, _requestor, (int)_cancelled, (int)_finished];
}
@end

@implementation AVAssetResourceLoadingRequestor
// provides-expired-session-reports flag held real as set. No session report is provided.
- (id)init {
    self = [super init];
    if (self) { _providesExpiredSessionReports = NO; }
    return self;
}
- (BOOL)providesExpiredSessionReports { return _providesExpiredSessionReports; }
- (void)setProvidesExpiredSessionReports:(BOOL)value { _providesExpiredSessionReports = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetResourceLoadingRequestor: providesExpiredSessionReports=%d>", (int)_providesExpiredSessionReports];
}
@end

@implementation AVAssetSegmentReport
// segment type and track reports handles held real as set. No segment is read.
- (id)init {
    self = [super init];
    if (self) { _segmentType = nil; _trackReports = nil; }
    return self;
}
- (id)segmentType { return _segmentType; }
- (void)setSegmentType:(id)value { _segmentType = value; }
- (id)trackReports { return _trackReports; }
- (void)setTrackReports:(id)value { _trackReports = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetSegmentReport: segmentType=%p trackReports=%p>", _segmentType, _trackReports];
}
@end

@implementation AVAssetSegmentReportSampleInformation
// sync-sample flag, length, offset and presentation timestamp held real as set. No sample is read.
- (id)init {
    self = [super init];
    if (self) { _syncSample = NO; _length = 0; _offset = 0; _presentationTimeStamp = 0; }
    return self;
}
- (BOOL)syncSample { return _syncSample; }
- (void)setSyncSample:(BOOL)value { _syncSample = value; }
- (NSInteger)length { return _length; }
- (void)setLength:(NSInteger)value { _length = value; }
- (NSInteger)offset { return _offset; }
- (void)setOffset:(NSInteger)value { _offset = value; }
- (NSInteger)presentationTimeStamp { return _presentationTimeStamp; }
- (void)setPresentationTimeStamp:(NSInteger)value { _presentationTimeStamp = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetSegmentReportSampleInformation: syncSample=%d length=%ld offset=%ld presentationTimeStamp=%ld>", (int)_syncSample, (long)_length, (long)_offset, (long)_presentationTimeStamp];
}
@end

@implementation AVAssetSegmentTrackReport
// media type and first video sample information handles, track ID, duration and earliest presentation timestamp held real as set. No segment is read.
- (id)init {
    self = [super init];
    if (self) { _mediaType = nil; _firstVideoSampleInformation = nil; _trackID = 0; _duration = 0; _earliestPresentationTimeStamp = 0; }
    return self;
}
- (id)mediaType { return _mediaType; }
- (void)setMediaType:(id)value { _mediaType = value; }
- (id)firstVideoSampleInformation { return _firstVideoSampleInformation; }
- (void)setFirstVideoSampleInformation:(id)value { _firstVideoSampleInformation = value; }
- (NSInteger)trackID { return _trackID; }
- (void)setTrackID:(NSInteger)value { _trackID = value; }
- (NSInteger)duration { return _duration; }
- (void)setDuration:(NSInteger)value { _duration = value; }
- (NSInteger)earliestPresentationTimeStamp { return _earliestPresentationTimeStamp; }
- (void)setEarliestPresentationTimeStamp:(NSInteger)value { _earliestPresentationTimeStamp = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetSegmentTrackReport: mediaType=%p firstVideoSampleInformation=%p trackID=%ld duration=%ld earliestPresentationTimeStamp=%ld>", _mediaType, _firstVideoSampleInformation, (long)_trackID, (long)_duration, (long)_earliestPresentationTimeStamp];
}
@end

@implementation AVAssetTrackGroup
// track IDs handle held real as set. No track is assembled.
- (id)init {
    self = [super init];
    if (self) { _trackIDs = nil; }
    return self;
}
- (id)trackIDs { return _trackIDs; }
- (void)setTrackIDs:(id)value { _trackIDs = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetTrackGroup: trackIDs=%p>", _trackIDs];
}
@end

@implementation AVAssetTrackPlan
// media type and segment configurations handles and assembly track ID held real as set. No track is assembled.
- (id)init {
    self = [super init];
    if (self) { _mediaType = nil; _segmentConfigurations = nil; _assemblyTrackID = 0; }
    return self;
}
- (id)mediaType { return _mediaType; }
- (void)setMediaType:(id)value { _mediaType = value; }
- (id)segmentConfigurations { return _segmentConfigurations; }
- (void)setSegmentConfigurations:(id)value { _segmentConfigurations = value; }
- (NSInteger)assemblyTrackID { return _assemblyTrackID; }
- (void)setAssemblyTrackID:(NSInteger)value { _assemblyTrackID = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetTrackPlan: mediaType=%p segmentConfigurations=%p assemblyTrackID=%ld>", _mediaType, _segmentConfigurations, (long)_assemblyTrackID];
}
@end

@implementation AVAssetTrackSegment
// empty flag and time mapping handle held real as set. No segment is read.
- (id)init {
    self = [super init];
    if (self) { _empty = NO; _timeMapping = nil; }
    return self;
}
- (BOOL)empty { return _empty; }
- (void)setEmpty:(BOOL)value { _empty = value; }
- (id)timeMapping { return _timeMapping; }
- (void)setTimeMapping:(id)value { _timeMapping = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetTrackSegment: empty=%d timeMapping=%p>", (int)_empty, _timeMapping];
}
@end

@implementation AVAssetVariant
// URL, audio attributes and video attributes handles and average and peak bit rates held real as set. No variant is read.
- (id)init {
    self = [super init];
    if (self) { _url = nil; _audioAttributes = nil; _videoAttributes = nil; _averageBitRate = 0; _peakBitRate = 0; }
    return self;
}
- (id)url { return _url; }
- (void)setUrl:(id)value { _url = value; }
- (id)audioAttributes { return _audioAttributes; }
- (void)setAudioAttributes:(id)value { _audioAttributes = value; }
- (id)videoAttributes { return _videoAttributes; }
- (void)setVideoAttributes:(id)value { _videoAttributes = value; }
- (NSInteger)averageBitRate { return _averageBitRate; }
- (void)setAverageBitRate:(NSInteger)value { _averageBitRate = value; }
- (NSInteger)peakBitRate { return _peakBitRate; }
- (void)setPeakBitRate:(NSInteger)value { _peakBitRate = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetVariant: url=%p audioAttributes=%p videoAttributes=%p averageBitRate=%ld peakBitRate=%ld>", _url, _audioAttributes, _videoAttributes, (long)_averageBitRate, (long)_peakBitRate];
}
@end

@implementation AVAssetVariantAudioAttributes
// format IDs and rendition-specific attributes handles held real as set. No variant is read.
- (id)init {
    self = [super init];
    if (self) { _formatIDs = nil; _renditionSpecificAttributes = nil; }
    return self;
}
- (id)formatIDs { return _formatIDs; }
- (void)setFormatIDs:(id)value { _formatIDs = value; }
- (id)renditionSpecificAttributes { return _renditionSpecificAttributes; }
- (void)setRenditionSpecificAttributes:(id)value { _renditionSpecificAttributes = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetVariantAudioAttributes: formatIDs=%p renditionSpecificAttributes=%p>", _formatIDs, _renditionSpecificAttributes];
}
@end

@implementation AVAssetVariantAudioRenditionSpecificAttributes
// channel count held real as set. No variant is read.
- (id)init {
    self = [super init];
    if (self) { _channelCount = 0; }
    return self;
}
- (NSInteger)channelCount { return _channelCount; }
- (void)setChannelCount:(NSInteger)value { _channelCount = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetVariantAudioRenditionSpecificAttributes: channelCount=%ld>", (long)_channelCount];
}
@end

@implementation AVAssetVariantQualifier
// predicate, variant and key path handles held real as set. No variant is qualified.
- (id)init {
    self = [super init];
    if (self) { _predicate = nil; _variant = nil; _keyPath = nil; }
    return self;
}
- (id)initWithPredicate:(id)predicate {
    self = [self init];
    if (self) { _predicate = predicate; }
    return self;
}
+ (id)assetVariantQualifierWithPredicate:(id)predicate { return [[AVAssetVariantQualifier alloc] initWithPredicate:predicate]; }
- (id)predicate { return _predicate; }
- (id)variant { return _variant; }
- (void)setVariant:(id)value { _variant = value; }
- (id)keyPath { return _keyPath; }
- (void)setKeyPath:(id)value { _keyPath = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetVariantQualifier: predicate=%p variant=%p keyPath=%p>", _predicate, _variant, _keyPath];
}
@end

@implementation AVAssetVariantVideoAttributes
// codec types, presentation size and video range handles and nominal frame rate held real as set. No variant is read.
- (id)init {
    self = [super init];
    if (self) { _codecTypes = nil; _presentationSize = nil; _videoRange = nil; _nominalFrameRate = 0; }
    return self;
}
- (id)codecTypes { return _codecTypes; }
- (void)setCodecTypes:(id)value { _codecTypes = value; }
- (id)presentationSize { return _presentationSize; }
- (void)setPresentationSize:(id)value { _presentationSize = value; }
- (id)videoRange { return _videoRange; }
- (void)setVideoRange:(id)value { _videoRange = value; }
- (double)nominalFrameRate { return _nominalFrameRate; }
- (void)setNominalFrameRate:(double)value { _nominalFrameRate = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetVariantVideoAttributes: codecTypes=%p presentationSize=%p videoRange=%p nominalFrameRate=%f>", _codecTypes, _presentationSize, _videoRange, _nominalFrameRate];
}
@end

@implementation AVAssetWriterInput
// media type, output settings, source format hint, language code, metadata and transform handles, expects-real-time, marks-track-enabled, ready and finished flags, media time scale and preferred volume held real as set. No media is written.
- (id)init {
    self = [super init];
    if (self) { _mediaType = nil; _outputSettings = nil; _sourceFormatHint = nil; _languageCode = nil; _metadata = nil; _transform = nil; _expectsMediaDataInRealTime = NO; _marksOutputTrackAsEnabled = NO; _readyForMoreMediaData = NO; _finished = NO; _mediaTimeScale = 0; _preferredVolume = 0; }
    return self;
}
- (id)initWithMediaType:(id)mediaType {
    self = [self init];
    if (self) { _mediaType = mediaType; }
    return self;
}
- (id)mediaType { return _mediaType; }
- (id)outputSettings { return _outputSettings; }
- (void)setOutputSettings:(id)value { _outputSettings = value; }
- (id)sourceFormatHint { return _sourceFormatHint; }
- (void)setSourceFormatHint:(id)value { _sourceFormatHint = value; }
- (id)languageCode { return _languageCode; }
- (void)setLanguageCode:(id)value { _languageCode = value; }
- (id)metadata { return _metadata; }
- (void)setMetadata:(id)value { _metadata = value; }
- (id)transform { return _transform; }
- (void)setTransform:(id)value { _transform = value; }
- (BOOL)expectsMediaDataInRealTime { return _expectsMediaDataInRealTime; }
- (void)setExpectsMediaDataInRealTime:(BOOL)value { _expectsMediaDataInRealTime = value; }
- (BOOL)marksOutputTrackAsEnabled { return _marksOutputTrackAsEnabled; }
- (void)setMarksOutputTrackAsEnabled:(BOOL)value { _marksOutputTrackAsEnabled = value; }
- (BOOL)readyForMoreMediaData { return _readyForMoreMediaData; }
- (void)setReadyForMoreMediaData:(BOOL)value { _readyForMoreMediaData = value; }
- (BOOL)finished { return _finished; }
- (void)setFinished:(BOOL)value { _finished = value; }
- (NSInteger)mediaTimeScale { return _mediaTimeScale; }
- (void)setMediaTimeScale:(NSInteger)value { _mediaTimeScale = value; }
- (double)preferredVolume { return _preferredVolume; }
- (void)setPreferredVolume:(double)value { _preferredVolume = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetWriterInput: mediaType=%p outputSettings=%p sourceFormatHint=%p languageCode=%p metadata=%p transform=%p expectsMediaDataInRealTime=%d marksOutputTrackAsEnabled=%d readyForMoreMediaData=%d finished=%d mediaTimeScale=%ld preferredVolume=%f>", _mediaType, _outputSettings, _sourceFormatHint, _languageCode, _metadata, _transform, (int)_expectsMediaDataInRealTime, (int)_marksOutputTrackAsEnabled, (int)_readyForMoreMediaData, (int)_finished, (long)_mediaTimeScale, _preferredVolume];
}
@end

@implementation AVAssetWriterInputCaptionAdaptor
// asset writer input handle and appended caption count held real as set. No caption is written.
- (id)init {
    self = [super init];
    if (self) { _assetWriterInput = nil; _appendedCaptionCount = 0; }
    return self;
}
- (id)initWithAssetWriterInput:(id)assetWriterInput {
    self = [self init];
    if (self) { _assetWriterInput = assetWriterInput; }
    return self;
}
+ (id)assetWriterInputCaptionAdaptorWithAssetWriterInput:(id)assetWriterInput { return [[AVAssetWriterInputCaptionAdaptor alloc] initWithAssetWriterInput:assetWriterInput]; }
- (id)assetWriterInput { return _assetWriterInput; }
- (NSInteger)appendedCaptionCount { return _appendedCaptionCount; }
- (void)setAppendedCaptionCount:(NSInteger)value { _appendedCaptionCount = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetWriterInputCaptionAdaptor: assetWriterInput=%p appendedCaptionCount=%ld>", _assetWriterInput, (long)_appendedCaptionCount];
}
@end

@implementation AVAssetWriterInputMetadataAdaptor
// asset writer input handle and appended timed metadata group count held real as set. No metadata is written.
- (id)init {
    self = [super init];
    if (self) { _assetWriterInput = nil; _appendedMetadataGroupCount = 0; }
    return self;
}
- (id)initWithAssetWriterInput:(id)assetWriterInput {
    self = [self init];
    if (self) { _assetWriterInput = assetWriterInput; }
    return self;
}
+ (id)assetWriterInputMetadataAdaptorWithAssetWriterInput:(id)assetWriterInput { return [[AVAssetWriterInputMetadataAdaptor alloc] initWithAssetWriterInput:assetWriterInput]; }
- (id)assetWriterInput { return _assetWriterInput; }
- (NSInteger)appendedMetadataGroupCount { return _appendedMetadataGroupCount; }
- (void)setAppendedMetadataGroupCount:(NSInteger)value { _appendedMetadataGroupCount = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetWriterInputMetadataAdaptor: assetWriterInput=%p appendedMetadataGroupCount=%ld>", _assetWriterInput, (long)_appendedMetadataGroupCount];
}
@end

@implementation AVAssetWriterInputPassDescription
// source time ranges handle held real as set. No pass is run.
- (id)init {
    self = [super init];
    if (self) { _sourceTimeRanges = nil; }
    return self;
}
- (id)sourceTimeRanges { return _sourceTimeRanges; }
- (void)setSourceTimeRanges:(id)value { _sourceTimeRanges = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetWriterInputPassDescription: sourceTimeRanges=%p>", _sourceTimeRanges];
}
@end

@implementation AVAssetWriterInputPixelBufferAdaptor
// asset writer input, source pixel buffer attributes and pixel buffer pool handles and appended pixel buffer count held real as set. No pixel buffer is written.
- (id)init {
    self = [super init];
    if (self) { _assetWriterInput = nil; _sourcePixelBufferAttributes = nil; _pixelBufferPool = nil; _appendedPixelBufferCount = 0; }
    return self;
}
- (id)initWithAssetWriterInput:(id)assetWriterInput {
    self = [self init];
    if (self) { _assetWriterInput = assetWriterInput; }
    return self;
}
- (id)assetWriterInput { return _assetWriterInput; }
- (id)sourcePixelBufferAttributes { return _sourcePixelBufferAttributes; }
- (void)setSourcePixelBufferAttributes:(id)value { _sourcePixelBufferAttributes = value; }
- (id)pixelBufferPool { return _pixelBufferPool; }
- (void)setPixelBufferPool:(id)value { _pixelBufferPool = value; }
- (NSInteger)appendedPixelBufferCount { return _appendedPixelBufferCount; }
- (void)setAppendedPixelBufferCount:(NSInteger)value { _appendedPixelBufferCount = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetWriterInputPixelBufferAdaptor: assetWriterInput=%p sourcePixelBufferAttributes=%p pixelBufferPool=%p appendedPixelBufferCount=%ld>", _assetWriterInput, _sourcePixelBufferAttributes, _pixelBufferPool, (long)_appendedPixelBufferCount];
}
@end

@implementation AVAssetWriterInputTaggedPixelBufferGroupAdaptor
// asset writer input and source pixel buffer attributes handles and appended tagged buffer group count held real as set. No pixel buffer is written.
- (id)init {
    self = [super init];
    if (self) { _assetWriterInput = nil; _sourcePixelBufferAttributes = nil; _appendedTaggedBufferGroupCount = 0; }
    return self;
}
- (id)initWithAssetWriterInput:(id)assetWriterInput {
    self = [self init];
    if (self) { _assetWriterInput = assetWriterInput; }
    return self;
}
- (id)assetWriterInput { return _assetWriterInput; }
- (id)sourcePixelBufferAttributes { return _sourcePixelBufferAttributes; }
- (void)setSourcePixelBufferAttributes:(id)value { _sourcePixelBufferAttributes = value; }
- (NSInteger)appendedTaggedBufferGroupCount { return _appendedTaggedBufferGroupCount; }
- (void)setAppendedTaggedBufferGroupCount:(NSInteger)value { _appendedTaggedBufferGroupCount = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetWriterInputTaggedPixelBufferGroupAdaptor: assetWriterInput=%p sourcePixelBufferAttributes=%p appendedTaggedBufferGroupCount=%ld>", _assetWriterInput, _sourcePixelBufferAttributes, (long)_appendedTaggedBufferGroupCount];
}
@end

@implementation AVAssetWritingPlanner
// temporary files directory and progress handles and executed plan count held real as set. No plan is executed.
- (id)init {
    self = [super init];
    if (self) { _directoryForTemporaryFiles = nil; _progress = nil; _executedPlanCount = 0; }
    return self;
}
- (id)initWithDirectoryForTemporaryFiles:(id)directoryForTemporaryFiles {
    self = [self init];
    if (self) { _directoryForTemporaryFiles = directoryForTemporaryFiles; }
    return self;
}
- (id)directoryForTemporaryFiles { return _directoryForTemporaryFiles; }
- (id)progress { return _progress; }
- (void)setProgress:(id)value { _progress = value; }
- (NSInteger)executedPlanCount { return _executedPlanCount; }
- (void)setExecutedPlanCount:(NSInteger)value { _executedPlanCount = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetWritingPlanner: directoryForTemporaryFiles=%p progress=%p executedPlanCount=%ld>", _directoryForTemporaryFiles, _progress, (long)_executedPlanCount];
}
@end

@implementation AVAssetWritingPlannerProgress
// overall progress and per-track progress held real as set. No plan is executed.
- (id)init {
    self = [super init];
    if (self) { _overallProgress = 0; _trackProgress = 0; }
    return self;
}
- (double)overallProgress { return _overallProgress; }
- (void)setOverallProgress:(double)value { _overallProgress = value; }
- (double)trackProgress { return _trackProgress; }
- (void)setTrackProgress:(double)value { _trackProgress = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAssetWritingPlannerProgress: overallProgress=%f trackProgress=%f>", _overallProgress, _trackProgress];
}
@end

@implementation AVAsynchronousCIImageFilteringRequest
// composition time, render width and height, source image, finished image and error handles held real as set. No image is filtered.
- (id)init {
    self = [super init];
    if (self) { _compositionTime = 0; _renderWidth = 0; _renderHeight = 0; _sourceImage = nil; _finishedImage = nil; _error = nil; }
    return self;
}
- (NSInteger)compositionTime { return _compositionTime; }
- (void)setCompositionTime:(NSInteger)value { _compositionTime = value; }
- (double)renderWidth { return _renderWidth; }
- (void)setRenderWidth:(double)value { _renderWidth = value; }
- (double)renderHeight { return _renderHeight; }
- (void)setRenderHeight:(double)value { _renderHeight = value; }
- (id)sourceImage { return _sourceImage; }
- (void)setSourceImage:(id)value { _sourceImage = value; }
- (id)finishedImage { return _finishedImage; }
- (void)setFinishedImage:(id)value { _finishedImage = value; }
- (id)error { return _error; }
- (void)setError:(id)value { _error = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAsynchronousCIImageFilteringRequest: compositionTime=%ld renderWidth=%f renderHeight=%f sourceImage=%p finishedImage=%p error=%p>", (long)_compositionTime, _renderWidth, _renderHeight, _sourceImage, _finishedImage, _error];
}
@end

@implementation AVAsynchronousVideoCompositionRequest
// composition time, render context, video composition instruction, source track IDs, finished pixel buffer and error handles and cancelled flag held real as set. No frame is composed.
- (id)init {
    self = [super init];
    if (self) { _compositionTime = 0; _renderContext = nil; _videoCompositionInstruction = nil; _sourceTrackIDs = nil; _finishedPixelBuffer = nil; _error = nil; _cancelled = NO; }
    return self;
}
- (NSInteger)compositionTime { return _compositionTime; }
- (void)setCompositionTime:(NSInteger)value { _compositionTime = value; }
- (id)renderContext { return _renderContext; }
- (void)setRenderContext:(id)value { _renderContext = value; }
- (id)videoCompositionInstruction { return _videoCompositionInstruction; }
- (void)setVideoCompositionInstruction:(id)value { _videoCompositionInstruction = value; }
- (id)sourceTrackIDs { return _sourceTrackIDs; }
- (void)setSourceTrackIDs:(id)value { _sourceTrackIDs = value; }
- (id)finishedPixelBuffer { return _finishedPixelBuffer; }
- (void)setFinishedPixelBuffer:(id)value { _finishedPixelBuffer = value; }
- (id)error { return _error; }
- (void)setError:(id)value { _error = value; }
- (BOOL)cancelled { return _cancelled; }
- (void)setCancelled:(BOOL)value { _cancelled = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAsynchronousVideoCompositionRequest: compositionTime=%ld renderContext=%p videoCompositionInstruction=%p sourceTrackIDs=%p finishedPixelBuffer=%p error=%p cancelled=%d>", (long)_compositionTime, _renderContext, _videoCompositionInstruction, _sourceTrackIDs, _finishedPixelBuffer, _error, (int)_cancelled];
}
@end

@implementation AVAudioMix
// input parameters handle held real as set. No audio is mixed.
- (id)init {
    self = [super init];
    if (self) { _inputParameters = nil; }
    return self;
}
- (id)inputParameters { return _inputParameters; }
- (void)setInputParameters:(id)value { _inputParameters = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAudioMix: inputParameters=%p>", _inputParameters];
}
@end

@implementation AVAudioMixInputParameters
// audio tap processor and audio time pitch algorithm handles, track ID and volume ramp start and end values held real as set. No audio is mixed.
- (id)init {
    self = [super init];
    if (self) { _audioTapProcessor = nil; _audioTimePitchAlgorithm = nil; _trackID = 0; _volumeRampStart = 0; _volumeRampEnd = 0; }
    return self;
}
- (id)audioTapProcessor { return _audioTapProcessor; }
- (void)setAudioTapProcessor:(id)value { _audioTapProcessor = value; }
- (id)audioTimePitchAlgorithm { return _audioTimePitchAlgorithm; }
- (void)setAudioTimePitchAlgorithm:(id)value { _audioTimePitchAlgorithm = value; }
- (NSInteger)trackID { return _trackID; }
- (void)setTrackID:(NSInteger)value { _trackID = value; }
- (double)volumeRampStart { return _volumeRampStart; }
- (void)setVolumeRampStart:(double)value { _volumeRampStart = value; }
- (double)volumeRampEnd { return _volumeRampEnd; }
- (void)setVolumeRampEnd:(double)value { _volumeRampEnd = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVAudioMixInputParameters: audioTapProcessor=%p audioTimePitchAlgorithm=%p trackID=%ld volumeRampStart=%f volumeRampEnd=%f>", _audioTapProcessor, _audioTimePitchAlgorithm, (long)_trackID, _volumeRampStart, _volumeRampEnd];
}
@end

@implementation AVCameraCalibrationData
// intrinsic matrix, extrinsic matrix, lens distortion lookup table, inverse lookup table, lens distortion center and reference dimensions handles and pixel size held real as set. No calibration is applied.
- (id)init {
    self = [super init];
    if (self) { _intrinsicMatrix = nil; _extrinsicMatrix = nil; _lensDistortionLookupTable = nil; _inverseLensDistortionLookupTable = nil; _lensDistortionCenter = nil; _intrinsicMatrixReferenceDimensions = nil; _pixelSize = 0; }
    return self;
}
- (id)intrinsicMatrix { return _intrinsicMatrix; }
- (void)setIntrinsicMatrix:(id)value { _intrinsicMatrix = value; }
- (id)extrinsicMatrix { return _extrinsicMatrix; }
- (void)setExtrinsicMatrix:(id)value { _extrinsicMatrix = value; }
- (id)lensDistortionLookupTable { return _lensDistortionLookupTable; }
- (void)setLensDistortionLookupTable:(id)value { _lensDistortionLookupTable = value; }
- (id)inverseLensDistortionLookupTable { return _inverseLensDistortionLookupTable; }
- (void)setInverseLensDistortionLookupTable:(id)value { _inverseLensDistortionLookupTable = value; }
- (id)lensDistortionCenter { return _lensDistortionCenter; }
- (void)setLensDistortionCenter:(id)value { _lensDistortionCenter = value; }
- (id)intrinsicMatrixReferenceDimensions { return _intrinsicMatrixReferenceDimensions; }
- (void)setIntrinsicMatrixReferenceDimensions:(id)value { _intrinsicMatrixReferenceDimensions = value; }
- (double)pixelSize { return _pixelSize; }
- (void)setPixelSize:(double)value { _pixelSize = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCameraCalibrationData: intrinsicMatrix=%p extrinsicMatrix=%p lensDistortionLookupTable=%p inverseLensDistortionLookupTable=%p lensDistortionCenter=%p intrinsicMatrixReferenceDimensions=%p pixelSize=%f>", _intrinsicMatrix, _extrinsicMatrix, _lensDistortionLookupTable, _inverseLensDistortionLookupTable, _lensDistortionCenter, _intrinsicMatrixReferenceDimensions, _pixelSize];
}
@end

@implementation AVCaption
// text, time range, region and animation handles and text alignment held real as set. No caption is rendered.
- (id)init {
    self = [super init];
    if (self) { _text = nil; _timeRange = nil; _region = nil; _animation = nil; _textAlignment = 0; }
    return self;
}
- (id)initWithText:(id)text {
    self = [self init];
    if (self) { _text = text; }
    return self;
}
- (id)text { return _text; }
- (id)timeRange { return _timeRange; }
- (void)setTimeRange:(id)value { _timeRange = value; }
- (id)region { return _region; }
- (void)setRegion:(id)value { _region = value; }
- (id)animation { return _animation; }
- (void)setAnimation:(id)value { _animation = value; }
- (NSInteger)textAlignment { return _textAlignment; }
- (void)setTextAlignment:(NSInteger)value { _textAlignment = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaption: text=%p timeRange=%p region=%p animation=%p textAlignment=%ld>", _text, _timeRange, _region, _animation, (long)_textAlignment];
}
@end

@implementation AVCaptionConversionAdjustment
// adjustment type held real as set. No caption is converted.
- (id)init {
    self = [super init];
    if (self) { _adjustmentType = 0; }
    return self;
}
- (NSInteger)adjustmentType { return _adjustmentType; }
- (void)setAdjustmentType:(NSInteger)value { _adjustmentType = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptionConversionAdjustment: adjustmentType=%ld>", (long)_adjustmentType];
}
@end

@implementation AVCaptionConversionValidator
// captions, time range, conversion settings and warnings handles, status and validating flag held real as set. No caption is validated.
- (id)init {
    self = [super init];
    if (self) { _captions = nil; _timeRange = nil; _conversionSettings = nil; _warnings = nil; _status = 0; _validating = NO; }
    return self;
}
- (id)initWithCaptions:(id)captions {
    self = [self init];
    if (self) { _captions = captions; }
    return self;
}
- (id)captions { return _captions; }
- (id)timeRange { return _timeRange; }
- (void)setTimeRange:(id)value { _timeRange = value; }
- (id)conversionSettings { return _conversionSettings; }
- (void)setConversionSettings:(id)value { _conversionSettings = value; }
- (id)warnings { return _warnings; }
- (void)setWarnings:(id)value { _warnings = value; }
- (NSInteger)status { return _status; }
- (void)setStatus:(NSInteger)value { _status = value; }
- (BOOL)validating { return _validating; }
- (void)setValidating:(BOOL)value { _validating = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptionConversionValidator: captions=%p timeRange=%p conversionSettings=%p warnings=%p status=%ld validating=%d>", _captions, _timeRange, _conversionSettings, _warnings, (long)_status, (int)_validating];
}
@end

@implementation AVCaptionConversionWarning
// adjustment and range of captions handles and warning type held real as set. No caption is converted.
- (id)init {
    self = [super init];
    if (self) { _adjustment = nil; _rangeOfCaptions = nil; _warningType = 0; }
    return self;
}
- (id)adjustment { return _adjustment; }
- (void)setAdjustment:(id)value { _adjustment = value; }
- (id)rangeOfCaptions { return _rangeOfCaptions; }
- (void)setRangeOfCaptions:(id)value { _rangeOfCaptions = value; }
- (NSInteger)warningType { return _warningType; }
- (void)setWarningType:(NSInteger)value { _warningType = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptionConversionWarning: adjustment=%p rangeOfCaptions=%p warningType=%ld>", _adjustment, _rangeOfCaptions, (long)_warningType];
}
@end

@implementation AVCaptionFormatConformer
// conversion settings and conformed caption handles and conforms-captions-to-time-range flag held real as set. No caption is converted.
- (id)init {
    self = [super init];
    if (self) { _conversionSettings = nil; _conformedCaption = nil; _conformsCaptionsToTimeRange = NO; }
    return self;
}
- (id)initWithConversionSettings:(id)conversionSettings {
    self = [self init];
    if (self) { _conversionSettings = conversionSettings; }
    return self;
}
- (id)conversionSettings { return _conversionSettings; }
- (id)conformedCaption { return _conformedCaption; }
- (void)setConformedCaption:(id)value { _conformedCaption = value; }
- (BOOL)conformsCaptionsToTimeRange { return _conformsCaptionsToTimeRange; }
- (void)setConformsCaptionsToTimeRange:(BOOL)value { _conformsCaptionsToTimeRange = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptionFormatConformer: conversionSettings=%p conformedCaption=%p conformsCaptionsToTimeRange=%d>", _conversionSettings, _conformedCaption, (int)_conformsCaptionsToTimeRange];
}
@end

@implementation AVCaptionGroup
// captions and time range handles held real as set. No caption is grouped.
- (id)init {
    self = [super init];
    if (self) { _captions = nil; _timeRange = nil; }
    return self;
}
- (id)initWithCaptions:(id)captions {
    self = [self init];
    if (self) { _captions = captions; }
    return self;
}
- (id)captions { return _captions; }
- (id)timeRange { return _timeRange; }
- (void)setTimeRange:(id)value { _timeRange = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptionGroup: captions=%p timeRange=%p>", _captions, _timeRange];
}
@end

@implementation AVCaptionGrouper
// added caption count and flushed flag held real as set. No caption is grouped.
- (id)init {
    self = [super init];
    if (self) { _addedCaptionCount = 0; _flushed = NO; }
    return self;
}
- (NSInteger)addedCaptionCount { return _addedCaptionCount; }
- (void)setAddedCaptionCount:(NSInteger)value { _addedCaptionCount = value; }
- (BOOL)flushed { return _flushed; }
- (void)setFlushed:(BOOL)value { _flushed = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptionGrouper: addedCaptionCount=%ld flushed=%d>", (long)_addedCaptionCount, (int)_flushed];
}
@end

@implementation AVCaptionRegion
// identifier, origin and size handles, display alignment, scroll and writing mode held real as set. No caption is rendered.
- (id)init {
    self = [super init];
    if (self) { _identifier = nil; _origin = nil; _size = nil; _displayAlignment = 0; _scroll = 0; _writingMode = 0; }
    return self;
}
- (id)identifier { return _identifier; }
- (void)setIdentifier:(id)value { _identifier = value; }
- (id)origin { return _origin; }
- (void)setOrigin:(id)value { _origin = value; }
- (id)size { return _size; }
- (void)setSize:(id)value { _size = value; }
- (NSInteger)displayAlignment { return _displayAlignment; }
- (void)setDisplayAlignment:(NSInteger)value { _displayAlignment = value; }
- (NSInteger)scroll { return _scroll; }
- (void)setScroll:(NSInteger)value { _scroll = value; }
- (NSInteger)writingMode { return _writingMode; }
- (void)setWritingMode:(NSInteger)value { _writingMode = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptionRegion: identifier=%p origin=%p size=%p displayAlignment=%ld scroll=%ld writingMode=%ld>", _identifier, _origin, _size, (long)_displayAlignment, (long)_scroll, (long)_writingMode];
}
@end

@implementation AVCaptionRenderer
// captions and bounds handles and rendered scene count held real as set. No caption is rendered.
- (id)init {
    self = [super init];
    if (self) { _captions = nil; _bounds = nil; _renderedSceneCount = 0; }
    return self;
}
- (id)captions { return _captions; }
- (void)setCaptions:(id)value { _captions = value; }
- (id)bounds { return _bounds; }
- (void)setBounds:(id)value { _bounds = value; }
- (NSInteger)renderedSceneCount { return _renderedSceneCount; }
- (void)setRenderedSceneCount:(NSInteger)value { _renderedSceneCount = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptionRenderer: captions=%p bounds=%p renderedSceneCount=%ld>", _captions, _bounds, (long)_renderedSceneCount];
}
@end

@implementation AVCaptureAncillaryDataEncoder
// current user defined ancillary data handle, enabled flag and ancillary data size remaining held real as set. No ancillary data is encoded.
- (id)init {
    self = [super init];
    if (self) { _currentUserDefinedAncillaryData = nil; _enabled = NO; _userDefinedAncillaryDataSizeRemaining = 0; }
    return self;
}
- (id)currentUserDefinedAncillaryData { return _currentUserDefinedAncillaryData; }
- (void)setCurrentUserDefinedAncillaryData:(id)value { _currentUserDefinedAncillaryData = value; }
- (BOOL)enabled { return _enabled; }
- (void)setEnabled:(BOOL)value { _enabled = value; }
- (NSInteger)userDefinedAncillaryDataSizeRemaining { return _userDefinedAncillaryDataSizeRemaining; }
- (void)setUserDefinedAncillaryDataSizeRemaining:(NSInteger)value { _userDefinedAncillaryDataSizeRemaining = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureAncillaryDataEncoder: currentUserDefinedAncillaryData=%p enabled=%d userDefinedAncillaryDataSizeRemaining=%ld>", _currentUserDefinedAncillaryData, (int)_enabled, (long)_userDefinedAncillaryDataSizeRemaining];
}
@end

@implementation AVCaptureAudioChannel
// enabled flag, volume, average power level and peak hold level held real as set. No audio is captured.
- (id)init {
    self = [super init];
    if (self) { _enabled = NO; _volume = 0; _averagePowerLevel = 0; _peakHoldLevel = 0; }
    return self;
}
- (BOOL)enabled { return _enabled; }
- (void)setEnabled:(BOOL)value { _enabled = value; }
- (double)volume { return _volume; }
- (void)setVolume:(double)value { _volume = value; }
- (double)averagePowerLevel { return _averagePowerLevel; }
- (void)setAveragePowerLevel:(double)value { _averagePowerLevel = value; }
- (double)peakHoldLevel { return _peakHoldLevel; }
- (void)setPeakHoldLevel:(double)value { _peakHoldLevel = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureAudioChannel: enabled=%d volume=%f averagePowerLevel=%f peakHoldLevel=%f>", (int)_enabled, _volume, _averagePowerLevel, _peakHoldLevel];
}
@end

@implementation AVCaptureBracketedStillImageSettings
// bracketed still image count, enabled flag and lens position held real as set. No still image is captured.
- (id)init {
    self = [super init];
    if (self) { _bracketedImageCount = 0; _enabled = NO; _lensPosition = 0; }
    return self;
}
- (NSInteger)bracketedImageCount { return _bracketedImageCount; }
- (void)setBracketedImageCount:(NSInteger)value { _bracketedImageCount = value; }
- (BOOL)enabled { return _enabled; }
- (void)setEnabled:(BOOL)value { _enabled = value; }
- (double)lensPosition { return _lensPosition; }
- (void)setLensPosition:(double)value { _lensPosition = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureBracketedStillImageSettings: bracketedImageCount=%ld enabled=%d lensPosition=%f>", (long)_bracketedImageCount, (int)_enabled, _lensPosition];
}
@end

@implementation AVCaptureConnection
// enabled and active flags, video orientation and automatically adjusts video mirroring flag held real as set. No capture connection is made.
- (id)init {
    self = [super init];
    if (self) { _enabled = NO; _active = NO; _videoOrientation = 0; _automaticallyAdjustsVideoMirroring = NO; }
    return self;
}
- (BOOL)enabled { return _enabled; }
- (void)setEnabled:(BOOL)value { _enabled = value; }
- (BOOL)active { return _active; }
- (void)setActive:(BOOL)value { _active = value; }
- (NSInteger)videoOrientation { return _videoOrientation; }
- (void)setVideoOrientation:(NSInteger)value { _videoOrientation = value; }
- (BOOL)automaticallyAdjustsVideoMirroring { return _automaticallyAdjustsVideoMirroring; }
- (void)setAutomaticallyAdjustsVideoMirroring:(BOOL)value { _automaticallyAdjustsVideoMirroring = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureConnection: enabled=%d active=%d videoOrientation=%ld automaticallyAdjustsVideoMirroring=%d>", (int)_enabled, (int)_active, (long)_videoOrientation, (int)_automaticallyAdjustsVideoMirroring];
}
@end

@implementation AVCaptureControl
// enabled flag, control value and step count held real as set. No capture control is shown.
- (id)init {
    self = [super init];
    if (self) { _enabled = NO; _controlValue = 0; _stepCount = 0; }
    return self;
}
- (BOOL)enabled { return _enabled; }
- (void)setEnabled:(BOOL)value { _enabled = value; }
- (double)controlValue { return _controlValue; }
- (void)setControlValue:(double)value { _controlValue = value; }
- (NSInteger)stepCount { return _stepCount; }
- (void)setStepCount:(NSInteger)value { _stepCount = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureControl: enabled=%d controlValue=%f stepCount=%ld>", (int)_enabled, _controlValue, (long)_stepCount];
}
@end

@implementation AVCaptureDataOutputSynchronizer
// data outputs, delegate and delegate callback queue handles held real as set. No data output is synchronized.
- (id)init {
    self = [super init];
    if (self) { _dataOutputs = nil; _delegate = nil; _delegateCallbackQueue = nil; }
    return self;
}
- (id)dataOutputs { return _dataOutputs; }
- (void)setDataOutputs:(id)value { _dataOutputs = value; }
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)value { _delegate = value; }
- (id)delegateCallbackQueue { return _delegateCallbackQueue; }
- (void)setDelegateCallbackQueue:(id)value { _delegateCallbackQueue = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureDataOutputSynchronizer: dataOutputs=%p delegate=%p delegateCallbackQueue=%p>", _dataOutputs, _delegate, _delegateCallbackQueue];
}
@end

@implementation AVCaptureDeskViewApplication
// presented flag, launch configuration handle and present count held real as set. No desk view is presented.
- (id)init {
    self = [super init];
    if (self) { _presented = NO; _launchConfiguration = nil; _presentCount = 0; }
    return self;
}
- (BOOL)presented { return _presented; }
- (void)setPresented:(BOOL)value { _presented = value; }
- (id)launchConfiguration { return _launchConfiguration; }
- (void)setLaunchConfiguration:(id)value { _launchConfiguration = value; }
- (NSInteger)presentCount { return _presentCount; }
- (void)setPresentCount:(NSInteger)value { _presentCount = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureDeskViewApplication: presented=%d launchConfiguration=%p presentCount=%ld>", (int)_presented, _launchConfiguration, (long)_presentCount];
}
@end

@implementation AVCaptureDeskViewApplicationLaunchConfiguration
// main window frame handle, requires set up mode completion flag and launch count held real as set. No desk view launch is configured.
- (id)init {
    self = [super init];
    if (self) { _mainWindowFrame = nil; _requiresSetUpModeCompletion = NO; _launchCount = 0; }
    return self;
}
- (id)mainWindowFrame { return _mainWindowFrame; }
- (void)setMainWindowFrame:(id)value { _mainWindowFrame = value; }
- (BOOL)requiresSetUpModeCompletion { return _requiresSetUpModeCompletion; }
- (void)setRequiresSetUpModeCompletion:(BOOL)value { _requiresSetUpModeCompletion = value; }
- (NSInteger)launchCount { return _launchCount; }
- (void)setLaunchCount:(NSInteger)value { _launchCount = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureDeskViewApplicationLaunchConfiguration: mainWindowFrame=%p requiresSetUpModeCompletion=%d launchCount=%ld>", _mainWindowFrame, (int)_requiresSetUpModeCompletion, (long)_launchCount];
}
@end

@implementation AVCaptureDevice
// connected flag, position and localized name handle held real as set. No capture device is opened.
- (id)init {
    self = [super init];
    if (self) { _connected = NO; _position = 0; _localizedName = nil; }
    return self;
}
- (BOOL)connected { return _connected; }
- (void)setConnected:(BOOL)value { _connected = value; }
- (NSInteger)position { return _position; }
- (void)setPosition:(NSInteger)value { _position = value; }
- (id)localizedName { return _localizedName; }
- (void)setLocalizedName:(id)value { _localizedName = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureDevice: connected=%d position=%ld localizedName=%p>", (int)_connected, (long)_position, _localizedName];
}
@end

@implementation AVCaptureDeviceDiscoverySession
// devices and supported multi cam device sets handles and discovery count held real as set. No device discovery is run.
- (id)init {
    self = [super init];
    if (self) { _devices = nil; _supportedMultiCamDeviceSets = nil; _discoveryCount = 0; }
    return self;
}
- (id)devices { return _devices; }
- (void)setDevices:(id)value { _devices = value; }
- (id)supportedMultiCamDeviceSets { return _supportedMultiCamDeviceSets; }
- (void)setSupportedMultiCamDeviceSets:(id)value { _supportedMultiCamDeviceSets = value; }
- (NSInteger)discoveryCount { return _discoveryCount; }
- (void)setDiscoveryCount:(NSInteger)value { _discoveryCount = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureDeviceDiscoverySession: devices=%p supportedMultiCamDeviceSets=%p discoveryCount=%ld>", _devices, _supportedMultiCamDeviceSets, (long)_discoveryCount];
}
@end

@implementation AVCaptureDeviceFormat
// multi cam supported flag, auto focus system and media type handle held real as set. No capture device format is queried.
- (id)init {
    self = [super init];
    if (self) { _multiCamSupported = NO; _autoFocusSystem = 0; _mediaType = nil; }
    return self;
}
- (BOOL)multiCamSupported { return _multiCamSupported; }
- (void)setMultiCamSupported:(BOOL)value { _multiCamSupported = value; }
- (NSInteger)autoFocusSystem { return _autoFocusSystem; }
- (void)setAutoFocusSystem:(NSInteger)value { _autoFocusSystem = value; }
- (id)mediaType { return _mediaType; }
- (void)setMediaType:(id)value { _mediaType = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureDeviceFormat: multiCamSupported=%d autoFocusSystem=%ld mediaType=%p>", (int)_multiCamSupported, (long)_autoFocusSystem, _mediaType];
}
@end

@implementation AVCaptureDeviceInputSource
// enabled flag, input source ID and localized name handles held real as set. No capture device input source is selected.
- (id)init {
    self = [super init];
    if (self) { _enabled = NO; _inputSourceID = nil; _localizedName = nil; }
    return self;
}
- (BOOL)enabled { return _enabled; }
- (void)setEnabled:(BOOL)value { _enabled = value; }
- (id)inputSourceID { return _inputSourceID; }
- (void)setInputSourceID:(id)value { _inputSourceID = value; }
- (id)localizedName { return _localizedName; }
- (void)setLocalizedName:(id)value { _localizedName = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureDeviceInputSource: enabled=%d inputSourceID=%p localizedName=%p>", (int)_enabled, _inputSourceID, _localizedName];
}
@end

@implementation AVCaptureExternalDisplayConfiguration
// bypass color space conversion and should match frame rate flags and preferred resolution handle held real as set. No external display is configured.
- (id)init {
    self = [super init];
    if (self) { _bypassColorSpaceConversion = NO; _shouldMatchFrameRate = NO; _preferredResolution = nil; }
    return self;
}
- (BOOL)bypassColorSpaceConversion { return _bypassColorSpaceConversion; }
- (void)setBypassColorSpaceConversion:(BOOL)value { _bypassColorSpaceConversion = value; }
- (BOOL)shouldMatchFrameRate { return _shouldMatchFrameRate; }
- (void)setShouldMatchFrameRate:(BOOL)value { _shouldMatchFrameRate = value; }
- (id)preferredResolution { return _preferredResolution; }
- (void)setPreferredResolution:(id)value { _preferredResolution = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureExternalDisplayConfiguration: bypassColorSpaceConversion=%d shouldMatchFrameRate=%d preferredResolution=%p>", (int)_bypassColorSpaceConversion, (int)_shouldMatchFrameRate, _preferredResolution];
}
@end

@implementation AVCaptureExternalDisplayConfigurator
// active flag, device and preview layer handles held real as set. No external display configurator is run.
- (id)init {
    self = [super init];
    if (self) { _active = NO; _device = nil; _previewLayer = nil; }
    return self;
}
- (BOOL)active { return _active; }
- (void)setActive:(BOOL)value { _active = value; }
- (id)device { return _device; }
- (void)setDevice:(id)value { _device = value; }
- (id)previewLayer { return _previewLayer; }
- (void)setPreviewLayer:(id)value { _previewLayer = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureExternalDisplayConfigurator: active=%d device=%p previewLayer=%p>", (int)_active, _device, _previewLayer];
}
@end

@implementation AVCaptureFraming
// enabled flag, aspect ratio handle and zoom factor held real as set. No capture framing is applied.
- (id)init {
    self = [super init];
    if (self) { _enabled = NO; _aspectRatio = nil; _zoomFactor = 0; }
    return self;
}
- (BOOL)enabled { return _enabled; }
- (void)setEnabled:(BOOL)value { _enabled = value; }
- (id)aspectRatio { return _aspectRatio; }
- (void)setAspectRatio:(id)value { _aspectRatio = value; }
- (NSInteger)zoomFactor { return _zoomFactor; }
- (void)setZoomFactor:(NSInteger)value { _zoomFactor = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureFraming: enabled=%d aspectRatio=%p zoomFactor=%ld>", (int)_enabled, _aspectRatio, (long)_zoomFactor];
}
@end

@implementation AVCaptureInput
// enabled flag, ports handle and port count held real as set. No capture input is opened.
- (id)init {
    self = [super init];
    if (self) { _enabled = NO; _ports = nil; _portCount = 0; }
    return self;
}
- (BOOL)enabled { return _enabled; }
- (void)setEnabled:(BOOL)value { _enabled = value; }
- (id)ports { return _ports; }
- (void)setPorts:(id)value { _ports = value; }
- (NSInteger)portCount { return _portCount; }
- (void)setPortCount:(NSInteger)value { _portCount = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureInput: enabled=%d ports=%p portCount=%ld>", (int)_enabled, _ports, (long)_portCount];
}
@end

@implementation AVCaptureInputPort
// enabled flag, media type and format description handles held real as set. No capture input port is opened.
- (id)init {
    self = [super init];
    if (self) { _enabled = NO; _mediaType = nil; _formatDescription = nil; }
    return self;
}
- (BOOL)enabled { return _enabled; }
- (void)setEnabled:(BOOL)value { _enabled = value; }
- (id)mediaType { return _mediaType; }
- (void)setMediaType:(id)value { _mediaType = value; }
- (id)formatDescription { return _formatDescription; }
- (void)setFormatDescription:(id)value { _formatDescription = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureInputPort: enabled=%d mediaType=%p formatDescription=%p>", (int)_enabled, _mediaType, _formatDescription];
}
@end

@implementation AVCaptureOutput
// deferred start enabled flag, connections handle and connection count held real as set. No capture output is started.
- (id)init {
    self = [super init];
    if (self) { _deferredStartEnabled = NO; _connections = nil; _connectionCount = 0; }
    return self;
}
- (BOOL)isDeferredStartEnabled { return _deferredStartEnabled; }
- (void)setDeferredStartEnabled:(BOOL)value { _deferredStartEnabled = value; }
- (id)connections { return _connections; }
- (void)setConnections:(id)value { _connections = value; }
- (NSInteger)connectionCount { return _connectionCount; }
- (void)setConnectionCount:(NSInteger)value { _connectionCount = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureOutput: isDeferredStartEnabled=%d connections=%p connectionCount=%ld>", (int)_deferredStartEnabled, _connections, (long)_connectionCount];
}
@end

@implementation AVCapturePhoto
// constant color fallback photo flag, depth data and camera calibration data handles held real as set. No capture photo is taken.
- (id)init {
    self = [super init];
    if (self) { _constantColorFallbackPhoto = NO; _depthData = nil; _cameraCalibrationData = nil; }
    return self;
}
- (BOOL)isConstantColorFallbackPhoto { return _constantColorFallbackPhoto; }
- (void)setConstantColorFallbackPhoto:(BOOL)value { _constantColorFallbackPhoto = value; }
- (id)depthData { return _depthData; }
- (void)setDepthData:(id)value { _depthData = value; }
- (id)cameraCalibrationData { return _cameraCalibrationData; }
- (void)setCameraCalibrationData:(id)value { _cameraCalibrationData = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCapturePhoto: isConstantColorFallbackPhoto=%d depthData=%p cameraCalibrationData=%p>", (int)_constantColorFallbackPhoto, _depthData, _cameraCalibrationData];
}
@end

@implementation AVCapturePhotoOutputReadinessCoordinator
// tracking flag, delegate handle and capture readiness held real as set. No photo output readiness is tracked.
- (id)init {
    self = [super init];
    if (self) { _tracking = NO; _delegate = nil; _captureReadiness = 0; }
    return self;
}
- (BOOL)tracking { return _tracking; }
- (void)setTracking:(BOOL)value { _tracking = value; }
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)value { _delegate = value; }
- (NSInteger)captureReadiness { return _captureReadiness; }
- (void)setCaptureReadiness:(NSInteger)value { _captureReadiness = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCapturePhotoOutputReadinessCoordinator: tracking=%d delegate=%p captureReadiness=%ld>", (int)_tracking, _delegate, (long)_captureReadiness];
}
@end

@implementation AVCapturePhotoSettings
// depth data delivery and camera calibration data delivery flags and embedded thumbnail photo format handle held real as set. No photo settings are applied.
- (id)init {
    self = [super init];
    if (self) { _depthDataDeliveryEnabled = NO; _cameraCalibrationDataDeliveryEnabled = NO; _embeddedThumbnailPhotoFormat = nil; }
    return self;
}
- (BOOL)depthDataDeliveryEnabled { return _depthDataDeliveryEnabled; }
- (void)setDepthDataDeliveryEnabled:(BOOL)value { _depthDataDeliveryEnabled = value; }
- (BOOL)cameraCalibrationDataDeliveryEnabled { return _cameraCalibrationDataDeliveryEnabled; }
- (void)setCameraCalibrationDataDeliveryEnabled:(BOOL)value { _cameraCalibrationDataDeliveryEnabled = value; }
- (id)embeddedThumbnailPhotoFormat { return _embeddedThumbnailPhotoFormat; }
- (void)setEmbeddedThumbnailPhotoFormat:(id)value { _embeddedThumbnailPhotoFormat = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCapturePhotoSettings: depthDataDeliveryEnabled=%d cameraCalibrationDataDeliveryEnabled=%d embeddedThumbnailPhotoFormat=%p>", (int)_depthDataDeliveryEnabled, (int)_cameraCalibrationDataDeliveryEnabled, _embeddedThumbnailPhotoFormat];
}
@end

@implementation AVCaptureReactionEffectState
// reaction type handle, start time and end time held real as set. No reaction effect is shown.
- (id)init {
    self = [super init];
    if (self) { _reactionType = nil; _startTime = 0; _endTime = 0; }
    return self;
}
- (id)reactionType { return _reactionType; }
- (void)setReactionType:(id)value { _reactionType = value; }
- (NSInteger)startTime { return _startTime; }
- (void)setStartTime:(NSInteger)value { _startTime = value; }
- (NSInteger)endTime { return _endTime; }
- (void)setEndTime:(NSInteger)value { _endTime = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureReactionEffectState: reactionType=%p startTime=%ld endTime=%ld>", _reactionType, (long)_startTime, (long)_endTime];
}
@end

@implementation AVCaptureResolvedPhotoSettings
// flash enabled flag, expected photo count and unique ID held real as set. No resolved photo settings are applied.
- (id)init {
    self = [super init];
    if (self) { _flashEnabled = NO; _expectedPhotoCount = 0; _uniqueID = 0; }
    return self;
}
- (BOOL)flashEnabled { return _flashEnabled; }
- (void)setFlashEnabled:(BOOL)value { _flashEnabled = value; }
- (NSInteger)expectedPhotoCount { return _expectedPhotoCount; }
- (void)setExpectedPhotoCount:(NSInteger)value { _expectedPhotoCount = value; }
- (NSInteger)uniqueID { return _uniqueID; }
- (void)setUniqueID:(NSInteger)value { _uniqueID = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureResolvedPhotoSettings: flashEnabled=%d expectedPhotoCount=%ld uniqueID=%ld>", (int)_flashEnabled, (long)_expectedPhotoCount, (long)_uniqueID];
}
@end


@implementation AVCaptureSession
// automatically configures application audio session flag, session preset handle and connections handle held real as set. No capture session is started.
- (id)init {
    self = [super init];
    if (self) { _automaticallyConfiguresApplicationAudioSession = NO; _sessionPreset = nil; _connections = nil; }
    return self;
}
- (BOOL)automaticallyConfiguresApplicationAudioSession { return _automaticallyConfiguresApplicationAudioSession; }
- (void)setAutomaticallyConfiguresApplicationAudioSession:(BOOL)value { _automaticallyConfiguresApplicationAudioSession = value; }
- (id)sessionPreset { return _sessionPreset; }
- (void)setSessionPreset:(id)value { _sessionPreset = value; }
- (id)connections { return _connections; }
- (void)setConnections:(id)value { _connections = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureSession: automaticallyConfiguresApplicationAudioSession=%d sessionPreset=%p connections=%p>", (int)_automaticallyConfiguresApplicationAudioSession, _sessionPreset, _connections];
}
@end


@implementation AVCaptureSmartFramingMonitor
// monitoring flag, enabled framings handle and recommended framing handle held real as set. No smart framing is monitored.
- (id)init {
    self = [super init];
    if (self) { _monitoring = NO; _enabledFramings = nil; _recommendedFraming = nil; }
    return self;
}
- (BOOL)monitoring { return _monitoring; }
- (void)setMonitoring:(BOOL)value { _monitoring = value; }
- (id)enabledFramings { return _enabledFramings; }
- (void)setEnabledFramings:(id)value { _enabledFramings = value; }
- (id)recommendedFraming { return _recommendedFraming; }
- (void)setRecommendedFraming:(id)value { _recommendedFraming = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureSmartFramingMonitor: monitoring=%d enabledFramings=%p recommendedFraming=%p>", (int)_monitoring, _enabledFramings, _recommendedFraming];
}
@end


@implementation AVCaptureSpatialAudioMetadataSampleGenerator
// timed metadata sample buffer format description handle, sample count and reset count held real as set. No spatial audio metadata is generated.
- (id)init {
    self = [super init];
    if (self) { _timedMetadataSampleBufferFormatDescription = nil; _sampleCount = 0; _resetCount = 0; }
    return self;
}
- (id)timedMetadataSampleBufferFormatDescription { return _timedMetadataSampleBufferFormatDescription; }
- (void)setTimedMetadataSampleBufferFormatDescription:(id)value { _timedMetadataSampleBufferFormatDescription = value; }
- (NSInteger)sampleCount { return _sampleCount; }
- (void)setSampleCount:(NSInteger)value { _sampleCount = value; }
- (NSInteger)resetCount { return _resetCount; }
- (void)setResetCount:(NSInteger)value { _resetCount = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureSpatialAudioMetadataSampleGenerator: timedMetadataSampleBufferFormatDescription=%p sampleCount=%ld resetCount=%ld>", _timedMetadataSampleBufferFormatDescription, (long)_sampleCount, (long)_resetCount];
}
@end


@implementation AVCaptureSynchronizedData
// timestamp, capture output handle and dropped flag held real as set. No synchronized data is delivered.
- (id)init {
    self = [super init];
    if (self) { _timestamp = 0; _captureOutput = nil; _dropped = NO; }
    return self;
}
- (NSInteger)timestamp { return _timestamp; }
- (void)setTimestamp:(NSInteger)value { _timestamp = value; }
- (id)captureOutput { return _captureOutput; }
- (void)setCaptureOutput:(id)value { _captureOutput = value; }
- (BOOL)dropped { return _dropped; }
- (void)setDropped:(BOOL)value { _dropped = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureSynchronizedData: timestamp=%ld captureOutput=%p dropped=%d>", (long)_timestamp, _captureOutput, (int)_dropped];
}
@end


@implementation AVCaptureSynchronizedDataCollection
// count, items handle and synchronized data handle held real as set. No synchronized data collection is built.
- (id)init {
    self = [super init];
    if (self) { _count = 0; _items = nil; _synchronizedData = nil; }
    return self;
}
- (NSInteger)count { return _count; }
- (void)setCount:(NSInteger)value { _count = value; }
- (id)items { return _items; }
- (void)setItems:(id)value { _items = value; }
- (id)synchronizedData { return _synchronizedData; }
- (void)setSynchronizedData:(id)value { _synchronizedData = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureSynchronizedDataCollection: count=%ld items=%p synchronizedData=%p>", (long)_count, _items, _synchronizedData];
}
@end


@implementation AVCaptureSystemPressureState
// level, factors handle and throttled flag held real as set. No system pressure state is reported.
- (id)init {
    self = [super init];
    if (self) { _level = 0; _factors = nil; _throttled = NO; }
    return self;
}
- (NSInteger)level { return _level; }
- (void)setLevel:(NSInteger)value { _level = value; }
- (id)factors { return _factors; }
- (void)setFactors:(id)value { _factors = value; }
- (BOOL)throttled { return _throttled; }
- (void)setThrottled:(BOOL)value { _throttled = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureSystemPressureState: level=%ld factors=%p throttled=%d>", (long)_level, _factors, (int)_throttled];
}
@end


@implementation AVCaptureTimecodeGenerator
// timecode handle, delegate handle and generating flag held real as set. No timecode is generated.
- (id)init {
    self = [super init];
    if (self) { _timecode = nil; _delegate = nil; _generating = NO; }
    return self;
}
- (id)timecode { return _timecode; }
- (void)setTimecode:(id)value { _timecode = value; }
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)value { _delegate = value; }
- (BOOL)generating { return _generating; }
- (void)setGenerating:(BOOL)value { _generating = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureTimecodeGenerator: timecode=%p delegate=%p generating=%d>", _timecode, _delegate, (int)_generating];
}
@end


@implementation AVCompositionTrackFormatDescriptionReplacement
// source track ID, format description handle and enabled flag held real as set. No format description replacement is applied.
- (id)init {
    self = [super init];
    if (self) { _sourceTrackID = 0; _formatDescription = nil; _enabled = NO; }
    return self;
}
- (NSInteger)sourceTrackID { return _sourceTrackID; }
- (void)setSourceTrackID:(NSInteger)value { _sourceTrackID = value; }
- (id)formatDescription { return _formatDescription; }
- (void)setFormatDescription:(id)value { _formatDescription = value; }
- (BOOL)enabled { return _enabled; }
- (void)setEnabled:(BOOL)value { _enabled = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCompositionTrackFormatDescriptionReplacement: sourceTrackID=%ld formatDescription=%p enabled=%d>", (long)_sourceTrackID, _formatDescription, (int)_enabled];
}
@end


@implementation AVContentKey
// identifier handle, key data handle and persistent flag held real as set. No content key is issued.
- (id)init {
    self = [super init];
    if (self) { _identifier = nil; _keyData = nil; _persistent = NO; }
    return self;
}
- (id)identifier { return _identifier; }
- (void)setIdentifier:(id)value { _identifier = value; }
- (id)keyData { return _keyData; }
- (void)setKeyData:(id)value { _keyData = value; }
- (BOOL)persistent { return _persistent; }
- (void)setPersistent:(BOOL)value { _persistent = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVContentKey: identifier=%p keyData=%p persistent=%d>", _identifier, _keyData, (int)_persistent];
}
@end


@implementation AVContentKeyRequest
// identifier handle, request data handle and renewing flag held real as set. No content key request is sent.
- (id)init {
    self = [super init];
    if (self) { _identifier = nil; _requestData = nil; _renewing = NO; }
    return self;
}
- (id)identifier { return _identifier; }
- (void)setIdentifier:(id)value { _identifier = value; }
- (id)requestData { return _requestData; }
- (void)setRequestData:(id)value { _requestData = value; }
- (BOOL)renewing { return _renewing; }
- (void)setRenewing:(BOOL)value { _renewing = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVContentKeyRequest: identifier=%p requestData=%p renewing=%d>", _identifier, _requestData, (int)_renewing];
}
@end


@implementation AVContentKeyResponse
// response data handle, renewal date handle and persistent flag held real as set. No content key response is processed.
- (id)init {
    self = [super init];
    if (self) { _responseData = nil; _renewalDate = nil; _persistent = NO; }
    return self;
}
- (id)responseData { return _responseData; }
- (void)setResponseData:(id)value { _responseData = value; }
- (id)renewalDate { return _renewalDate; }
- (void)setRenewalDate:(id)value { _renewalDate = value; }
- (BOOL)persistent { return _persistent; }
- (void)setPersistent:(BOOL)value { _persistent = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVContentKeyResponse: responseData=%p renewalDate=%p persistent=%d>", _responseData, _renewalDate, (int)_persistent];
}
@end


@implementation AVContentKeySession
// identifier handle, delegate handle and active flag held real as set. No content key session is opened.
- (id)init {
    self = [super init];
    if (self) { _identifier = nil; _delegate = nil; _active = NO; }
    return self;
}
- (id)identifier { return _identifier; }
- (void)setIdentifier:(id)value { _identifier = value; }
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)value { _delegate = value; }
- (BOOL)active { return _active; }
- (void)setActive:(BOOL)value { _active = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVContentKeySession: identifier=%p delegate=%p active=%d>", _identifier, _delegate, (int)_active];
}
@end


@implementation AVContentKeySpecifier
// identifier handle, key system and persistent flag held real as set. No content key specifier is resolved.
- (id)init {
    self = [super init];
    if (self) { _identifier = nil; _keySystem = 0; _persistent = NO; }
    return self;
}
- (id)identifier { return _identifier; }
- (void)setIdentifier:(id)value { _identifier = value; }
- (NSInteger)keySystem { return _keySystem; }
- (void)setKeySystem:(NSInteger)value { _keySystem = value; }
- (BOOL)persistent { return _persistent; }
- (void)setPersistent:(BOOL)value { _persistent = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVContentKeySpecifier: identifier=%p keySystem=%ld persistent=%d>", _identifier, (long)_keySystem, (int)_persistent];
}
@end


@implementation AVContinuityDevice
// connection identifier handle, connected flag and video devices handle held real as set. No continuity device is connected.
- (id)init {
    self = [super init];
    if (self) { _connectionID = nil; _isConnected = NO; _videoDevices = nil; }
    return self;
}
- (id)connectionID { return _connectionID; }
- (void)setConnectionID:(id)value { _connectionID = value; }
- (BOOL)isConnected { return _isConnected; }
- (void)setIsConnected:(BOOL)value { _isConnected = value; }
- (id)videoDevices { return _videoDevices; }
- (void)setVideoDevices:(id)value { _videoDevices = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVContinuityDevice: connectionID=%p isConnected=%d videoDevices=%p>", _connectionID, (int)_isConnected, _videoDevices];
}
@end


@implementation AVCoordinatedPlaybackParticipant
// identifier handle, ready to play flag and suspension reasons handle held real as set. No coordinated playback participant is joined.
- (id)init {
    self = [super init];
    if (self) { _identifier = nil; _readyToPlay = NO; _suspensionReasons = nil; }
    return self;
}
- (id)identifier { return _identifier; }
- (void)setIdentifier:(id)value { _identifier = value; }
- (BOOL)readyToPlay { return _readyToPlay; }
- (void)setReadyToPlay:(BOOL)value { _readyToPlay = value; }
- (id)suspensionReasons { return _suspensionReasons; }
- (void)setSuspensionReasons:(id)value { _suspensionReasons = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCoordinatedPlaybackParticipant: identifier=%p readyToPlay=%d suspensionReasons=%p>", _identifier, (int)_readyToPlay, _suspensionReasons];
}
@end


@implementation AVCoordinatedPlaybackSuspension
// begin date handle, ended flag and reason handle held real as set. No coordinated playback suspension is active.
- (id)init {
    self = [super init];
    if (self) { _beginDate = nil; _ended = NO; _reason = nil; }
    return self;
}
- (id)beginDate { return _beginDate; }
- (void)setBeginDate:(id)value { _beginDate = value; }
- (BOOL)ended { return _ended; }
- (void)setEnded:(BOOL)value { _ended = value; }
- (id)reason { return _reason; }
- (void)setReason:(id)value { _reason = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCoordinatedPlaybackSuspension: beginDate=%p ended=%d reason=%p>", _beginDate, (int)_ended, _reason];
}
@end


@implementation AVCustomMediaSelectionScheme
// available languages handle, offer language selection flag and selectors handle held real as set. No custom media selection scheme is applied.
- (id)init {
    self = [super init];
    if (self) { _availableLanguages = nil; _shouldOfferLanguageSelection = NO; _selectors = nil; }
    return self;
}
- (id)availableLanguages { return _availableLanguages; }
- (void)setAvailableLanguages:(id)value { _availableLanguages = value; }
- (BOOL)shouldOfferLanguageSelection { return _shouldOfferLanguageSelection; }
- (void)setShouldOfferLanguageSelection:(BOOL)value { _shouldOfferLanguageSelection = value; }
- (id)selectors { return _selectors; }
- (void)setSelectors:(id)value { _selectors = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCustomMediaSelectionScheme: availableLanguages=%p shouldOfferLanguageSelection=%d selectors=%p>", _availableLanguages, (int)_shouldOfferLanguageSelection, _selectors];
}
@end


@implementation AVDelegatingPlaybackCoordinatorPlaybackControlCommand
// expected current item identifier handle and originator handle held real as set. No delegating playback control command is issued.
- (id)init {
    self = [super init];
    if (self) { _expectedCurrentItemIdentifier = nil; _originator = nil; }
    return self;
}
- (id)expectedCurrentItemIdentifier { return _expectedCurrentItemIdentifier; }
- (void)setExpectedCurrentItemIdentifier:(id)value { _expectedCurrentItemIdentifier = value; }
- (id)originator { return _originator; }
- (void)setOriginator:(id)value { _originator = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVDelegatingPlaybackCoordinatorPlaybackControlCommand: expectedCurrentItemIdentifier=%p originator=%p>", _expectedCurrentItemIdentifier, _originator];
}
@end


@implementation AVDepthData
// available depth data types handle, depth data filtered flag and camera calibration data handle held real as set. No depth data is captured.
- (id)init {
    self = [super init];
    if (self) { _availableDepthDataTypes = nil; _depthDataFiltered = NO; _cameraCalibrationData = nil; }
    return self;
}
- (id)availableDepthDataTypes { return _availableDepthDataTypes; }
- (void)setAvailableDepthDataTypes:(id)value { _availableDepthDataTypes = value; }
- (BOOL)isDepthDataFiltered { return _depthDataFiltered; }
- (void)setDepthDataFiltered:(BOOL)value { _depthDataFiltered = value; }
- (id)cameraCalibrationData { return _cameraCalibrationData; }
- (void)setCameraCalibrationData:(id)value { _cameraCalibrationData = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVDepthData: availableDepthDataTypes=%p depthDataFiltered=%d cameraCalibrationData=%p>", _availableDepthDataTypes, (int)_depthDataFiltered, _cameraCalibrationData];
}
@end


@implementation AVDisplayCriteria
// refresh rate and format description handle held real as set. No display mode is switched.
- (id)init {
    self = [super init];
    if (self) { _refreshRate = 0; _formatDescription = nil; }
    return self;
}
- (double)refreshRate { return _refreshRate; }
- (void)setRefreshRate:(double)value { _refreshRate = value; }
- (id)formatDescription { return _formatDescription; }
- (void)setFormatDescription:(id)value { _formatDescription = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVDisplayCriteria: refreshRate=%f formatDescription=%p>", _refreshRate, _formatDescription];
}
@end


@implementation AVExternalStorageDevice
// display name handle, connected flag and uuid handle held real as set. No external storage device is accessed.
- (id)init {
    self = [super init];
    if (self) { _displayName = nil; _connected = NO; _uuid = nil; }
    return self;
}
- (id)displayName { return _displayName; }
- (void)setDisplayName:(id)value { _displayName = value; }
- (BOOL)isConnected { return _connected; }
- (void)setConnected:(BOOL)value { _connected = value; }
- (id)uuid { return _uuid; }
- (void)setUuid:(id)value { _uuid = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVExternalStorageDevice: displayName=%p connected=%d uuid=%p>", _displayName, (int)_connected, _uuid];
}
@end


@implementation AVExternalStorageDeviceDiscoverySession
// external storage devices handle, supported flag and shared handle held real as set. No external storage device discovery is run.
- (id)init {
    self = [super init];
    if (self) { _externalStorageDevices = nil; _supported = NO; _shared = nil; }
    return self;
}
- (id)externalStorageDevices { return _externalStorageDevices; }
- (void)setExternalStorageDevices:(id)value { _externalStorageDevices = value; }
- (BOOL)isSupported { return _supported; }
- (void)setSupported:(BOOL)value { _supported = value; }
- (id)shared { return _shared; }
- (void)setShared:(id)value { _shared = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVExternalStorageDeviceDiscoverySession: externalStorageDevices=%p supported=%d shared=%p>", _externalStorageDevices, (int)_supported, _shared];
}
@end


@implementation AVExternalSyncDevice
// uuid handle, vendor id and status held real as set. No external sync device is accessed and no clock is synchronized.
- (id)init {
    self = [super init];
    if (self) { _uuid = nil; _vendorID = 0; _status = 0; }
    return self;
}
- (id)uuid { return _uuid; }
- (void)setUuid:(id)value { _uuid = value; }
- (NSInteger)vendorID { return _vendorID; }
- (void)setVendorID:(NSInteger)value { _vendorID = value; }
- (NSInteger)status { return _status; }
- (void)setStatus:(NSInteger)value { _status = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVExternalSyncDevice: uuid=%p vendorID=%ld status=%ld>", _uuid, (long)_vendorID, (long)_status];
}
@end


@implementation AVFragmentedAssetMinder
// assets handle and minding interval held real as set. No fragmented asset is minded and no asset is loaded.
- (id)init {
    self = [super init];
    if (self) { _assets = nil; _mindingInterval = 0; }
    return self;
}
- (id)assets { return _assets; }
- (void)setAssets:(id)value { _assets = value; }
- (double)mindingInterval { return _mindingInterval; }
- (void)setMindingInterval:(double)value { _mindingInterval = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVFragmentedAssetMinder: assets=%p mindingInterval=%f>", _assets, _mindingInterval];
}
@end


@implementation AVFrameRateRange
// minimum frame rate and maximum frame rate held real as set. No frame rate is applied to any capture device.
- (id)init {
    self = [super init];
    if (self) { _minFrameRate = 0; _maxFrameRate = 0; }
    return self;
}
- (double)minFrameRate { return _minFrameRate; }
- (void)setMinFrameRate:(double)value { _minFrameRate = value; }
- (double)maxFrameRate { return _maxFrameRate; }
- (void)setMaxFrameRate:(double)value { _maxFrameRate = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVFrameRateRange: minFrameRate=%f maxFrameRate=%f>", _minFrameRate, _maxFrameRate];
}
@end



@implementation AVMediaDataStorage
// url handle and options handle held real as set. No media data is stored and no file is opened.
- (id)init {
    self = [super init];
    if (self) { _url = nil; _options = nil; }
    return self;
}
- (id)url { return _url; }
- (void)setUrl:(id)value { _url = value; }
- (id)options { return _options; }
- (void)setOptions:(id)value { _options = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVMediaDataStorage: url=%p options=%p>", _url, _options];
}
@end


@implementation AVMediaExtensionProperties
// containing bundle name, containing bundle url, extension identifier, extension name and extension url handles held real as set. No media extension is loaded and no bundle is read.
- (id)init {
    self = [super init];
    if (self) { _containingBundleName = nil; _containingBundleURL = nil; _extensionIdentifier = nil; _extensionName = nil; _extensionURL = nil; }
    return self;
}
- (id)containingBundleName { return _containingBundleName; }
- (void)setContainingBundleName:(id)value { _containingBundleName = value; }
- (id)containingBundleURL { return _containingBundleURL; }
- (void)setContainingBundleURL:(id)value { _containingBundleURL = value; }
- (id)extensionIdentifier { return _extensionIdentifier; }
- (void)setExtensionIdentifier:(id)value { _extensionIdentifier = value; }
- (id)extensionName { return _extensionName; }
- (void)setExtensionName:(id)value { _extensionName = value; }
- (id)extensionURL { return _extensionURL; }
- (void)setExtensionURL:(id)value { _extensionURL = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVMediaExtensionProperties: containingBundleName=%p containingBundleURL=%p extensionIdentifier=%p extensionName=%p extensionURL=%p>", _containingBundleName, _containingBundleURL, _extensionIdentifier, _extensionName, _extensionURL];
}
@end



@implementation AVMediaPresentationSelector
// identifier handle, settings handle and display name handle held real as set. No media presentation is selected and no locale is resolved.
- (id)init {
    self = [super init];
    if (self) { _identifier = nil; _settings = nil; _displayName = nil; }
    return self;
}
- (id)identifier { return _identifier; }
- (void)setIdentifier:(id)value { _identifier = value; }
- (id)settings { return _settings; }
- (void)setSettings:(id)value { _settings = value; }
- (void)setDisplayName:(id)value { _displayName = value; }
- (id)displayNameForLocaleIdentifier:(id)value { (void)value; return _displayName; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVMediaPresentationSelector: identifier=%p settings=%p displayName=%p>", _identifier, _settings, _displayName];
}
@end


@implementation AVMediaPresentationSetting
// media characteristic handle and display name handle held real as set. No media presentation setting is applied and no locale is resolved.
- (id)init {
    self = [super init];
    if (self) { _mediaCharacteristic = nil; _displayName = nil; }
    return self;
}
- (id)mediaCharacteristic { return _mediaCharacteristic; }
- (void)setMediaCharacteristic:(id)value { _mediaCharacteristic = value; }
- (void)setDisplayName:(id)value { _displayName = value; }
- (id)displayNameForLocaleIdentifier:(id)value { (void)value; return _displayName; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVMediaPresentationSetting: mediaCharacteristic=%p displayName=%p>", _mediaCharacteristic, _displayName];
}
@end


@implementation AVMediaSelection
// asset handle and selected media option handle held real as set. No media selection is applied and no asset is loaded.
- (id)init {
    self = [super init];
    if (self) { _asset = nil; _selectedMediaOption = nil; }
    return self;
}
- (id)asset { return _asset; }
- (void)setAsset:(id)value { _asset = value; }
- (void)setSelectedMediaOption:(id)value { _selectedMediaOption = value; }
- (id)selectedMediaOptionIn:(id)value { (void)value; return _selectedMediaOption; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVMediaSelection: asset=%p selectedMediaOption=%p>", _asset, _selectedMediaOption];
}
@end


@implementation AVMediaSelectionGroup
// options handle, default option handle and allows empty selection flag held real as set. No media selection group is resolved and no option is selected.
- (id)init {
    self = [super init];
    if (self) { _options = nil; _defaultOption = nil; _allowsEmptySelection = NO; }
    return self;
}
- (id)options { return _options; }
- (void)setOptions:(id)value { _options = value; }
- (id)defaultOption { return _defaultOption; }
- (void)setDefaultOption:(id)value { _defaultOption = value; }
- (BOOL)allowsEmptySelection { return _allowsEmptySelection; }
- (void)setAllowsEmptySelection:(BOOL)value { _allowsEmptySelection = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVMediaSelectionGroup: options=%p defaultOption=%p allowsEmptySelection=%d>", _options, _defaultOption, (int)_allowsEmptySelection];
}
@end

@implementation AVMediaSelectionOption
// display name handle, media type handle and playable flag held real as set. No media selection option is applied and no media is played.
- (id)init {
    self = [super init];
    if (self) { _displayName = nil; _mediaType = nil; _playable = NO; }
    return self;
}
- (id)displayName { return _displayName; }
- (void)setDisplayName:(id)value { _displayName = value; }
- (id)mediaType { return _mediaType; }
- (void)setMediaType:(id)value { _mediaType = value; }
- (BOOL)playable { return _playable; }
- (void)setPlayable:(BOOL)value { _playable = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVMediaSelectionOption: displayName=%p mediaType=%p playable=%d>", _displayName, _mediaType, (int)_playable];
}
@end


@implementation AVMetadataGroup
// classifying label handle, items handle and unique id handle held real as set. No metadata group is resolved and no metadata item is loaded.
- (id)init {
    self = [super init];
    if (self) { _classifyingLabel = nil; _items = nil; _uniqueID = nil; }
    return self;
}
- (id)classifyingLabel { return _classifyingLabel; }
- (void)setClassifyingLabel:(id)value { _classifyingLabel = value; }
- (id)items { return _items; }
- (void)setItems:(id)value { _items = value; }
- (id)uniqueID { return _uniqueID; }
- (void)setUniqueID:(id)value { _uniqueID = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVMetadataGroup: classifyingLabel=%p items=%p uniqueID=%p>", _classifyingLabel, _items, _uniqueID];
}
@end

@implementation AVMetadataItem
// identifier handle, key space handle and value handle held real as set. No metadata item value is loaded and no metadata is resolved.
- (id)init {
    self = [super init];
    if (self) { _identifier = nil; _keySpace = nil; _value = nil; }
    return self;
}
- (id)identifier { return _identifier; }
- (void)setIdentifier:(id)value { _identifier = value; }
- (id)keySpace { return _keySpace; }
- (void)setKeySpace:(id)value { _keySpace = value; }
- (id)value { return _value; }
- (void)setValue:(id)value { _value = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVMetadataItem: identifier=%p keySpace=%p value=%p>", _identifier, _keySpace, _value];
}
@end


@implementation AVMetadataItemFilter
// for sharing flag held real as set. No metadata item is filtered and no sharing filter is applied.
- (id)init {
    self = [super init];
    if (self) { _forSharing = NO; }
    return self;
}
- (BOOL)forSharing { return _forSharing; }
- (void)setForSharing:(BOOL)value { _forSharing = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVMetadataItemFilter: forSharing=%d>", (int)_forSharing];
}
@end


@implementation AVMetadataItemValueRequest
// metadata item handle, value handle and error handle held real as set. No metadata value request is answered and no value is loaded.
- (id)init {
    self = [super init];
    if (self) { _metadataItem = nil; _value = nil; _error = nil; }
    return self;
}
- (id)metadataItem { return _metadataItem; }
- (void)setMetadataItem:(id)value { _metadataItem = value; }
- (id)value { return _value; }
- (void)setValue:(id)value { _value = value; }
- (id)error { return _error; }
- (void)setError:(id)value { _error = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVMetadataItemValueRequest: metadataItem=%p value=%p error=%p>", _metadataItem, _value, _error];
}
@end


@implementation AVMetadataObject
// type handle, duration handle and time handle held real as set. No metadata object is detected and no bounds are computed.
- (id)init {
    self = [super init];
    if (self) { _type = nil; _duration = nil; _time = nil; }
    return self;
}
- (id)type { return _type; }
- (void)setType:(id)value { _type = value; }
- (id)duration { return _duration; }
- (void)setDuration:(id)value { _duration = value; }
- (id)time { return _time; }
- (void)setTime:(id)value { _time = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVMetadataObject: type=%p duration=%p time=%p>", _type, _duration, _time];
}
@end


@implementation AVMetricEvent
// date handle, media time handle and session id handle held real as set. No metric event is recorded and no session is tracked.
- (id)init {
    self = [super init];
    if (self) { _date = nil; _mediaTime = nil; _sessionID = nil; }
    return self;
}
- (id)date { return _date; }
- (void)setDate:(id)value { _date = value; }
- (id)mediaTime { return _mediaTime; }
- (void)setMediaTime:(id)value { _mediaTime = value; }
- (id)sessionID { return _sessionID; }
- (void)setSessionID:(id)value { _sessionID = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVMetricEvent: date=%p mediaTime=%p sessionID=%p>", _date, _mediaTime, _sessionID];
}
@end


@implementation AVMetricEventStream
// publisher handle, subscriber handle and queue handle held real as set. No metric event is published and no subscription is delivered.
- (id)init {
    self = [super init];
    if (self) { _publisher = nil; _subscriber = nil; _queue = nil; }
    return self;
}
- (id)publisher { return _publisher; }
- (void)setPublisher:(id)value { _publisher = value; }
- (id)subscriber { return _subscriber; }
- (void)setSubscriber:(id)value { _subscriber = value; }
- (id)queue { return _queue; }
- (void)setQueue:(id)value { _queue = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVMetricEventStream: publisher=%p subscriber=%p queue=%p>", _publisher, _subscriber, _queue];
}
@end


@implementation AVMetricMediaRendition
// stable id handle and url handle held real as set. No media rendition is resolved and no url is fetched.
- (id)init {
    self = [super init];
    if (self) { _stableID = nil; _url = nil; }
    return self;
}
- (id)stableID { return _stableID; }
- (void)setStableID:(id)value { _stableID = value; }
- (id)url { return _url; }
- (void)setUrl:(id)value { _url = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVMetricMediaRendition: stableID=%p url=%p>", _stableID, _url];
}
@end


@implementation AVOutputSettingsAssistant
// preset handle, audio settings handle and video settings handle held real as set. No output settings are applied and no export is configured.
- (id)init {
    self = [super init];
    if (self) { _preset = nil; _audioSettings = nil; _videoSettings = nil; }
    return self;
}
- (id)preset { return _preset; }
- (void)setPreset:(id)value { _preset = value; }
- (id)audioSettings { return _audioSettings; }
- (void)setAudioSettings:(id)value { _audioSettings = value; }
- (id)videoSettings { return _videoSettings; }
- (void)setVideoSettings:(id)value { _videoSettings = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVOutputSettingsAssistant: preset=%p audioSettings=%p videoSettings=%p>", _preset, _audioSettings, _videoSettings];
}
@end


@implementation AVPlannedSegmentConfiguration
// duration handle and output settings handle held real as set. No segment is planned and no output settings are applied.
- (id)init {
    self = [super init];
    if (self) { _duration = nil; _outputSettings = nil; }
    return self;
}
- (id)duration { return _duration; }
- (void)setDuration:(id)value { _duration = value; }
- (id)outputSettings { return _outputSettings; }
- (void)setOutputSettings:(id)value { _outputSettings = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlannedSegmentConfiguration: duration=%p outputSettings=%p>", _duration, _outputSettings];
}
@end


@implementation AVPlannedSegmentWritingRequest
// output url handle, progress handle and assembly track id handle held real as set. No segment file is written and no request is finished.
- (id)init {
    self = [super init];
    if (self) { _outputURL = nil; _progress = nil; _assemblyTrackID = nil; }
    return self;
}
- (id)outputURL { return _outputURL; }
- (void)setOutputURL:(id)value { _outputURL = value; }
- (id)progress { return _progress; }
- (void)setProgress:(id)value { _progress = value; }
- (id)assemblyTrackID { return _assemblyTrackID; }
- (void)setAssemblyTrackID:(id)value { _assemblyTrackID = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlannedSegmentWritingRequest: outputURL=%p progress=%p assemblyTrackID=%p>", _outputURL, _progress, _assemblyTrackID];
}
@end


@implementation AVPlaybackCoordinationMedium
// identifier handle and participants handle held real as set. No coordination medium is joined and no participant is contacted.
- (id)init {
    self = [super init];
    if (self) { _identifier = nil; _participants = nil; }
    return self;
}
- (id)identifier { return _identifier; }
- (void)setIdentifier:(id)value { _identifier = value; }
- (id)participants { return _participants; }
- (void)setParticipants:(id)value { _participants = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlaybackCoordinationMedium: identifier=%p participants=%p>", _identifier, _participants];
}
@end


@implementation AVPlaybackCoordinator
// delegate handle, participants handle and identifier handle held real as set. No playback is coordinated and no participant is contacted.
- (id)init {
    self = [super init];
    if (self) { _delegate = nil; _participants = nil; _identifier = nil; }
    return self;
}
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)value { _delegate = value; }
- (id)participants { return _participants; }
- (void)setParticipants:(id)value { _participants = value; }
- (id)identifier { return _identifier; }
- (void)setIdentifier:(id)value { _identifier = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlaybackCoordinator: delegate=%p participants=%p identifier=%p>", _delegate, _participants, _identifier];
}
@end


@implementation AVPlayerInterstitialEvent
// primary item handle, identifier handle, and template items handle held real as set. No interstitial event is scheduled and no primary item is played.
- (id)init {
    self = [super init];
    if (self) { _primaryItem = nil; _identifier = nil; _templateItems = nil; }
    return self;
}
- (id)primaryItem { return _primaryItem; }
- (void)setPrimaryItem:(id)value { _primaryItem = value; }
- (id)identifier { return _identifier; }
- (void)setIdentifier:(id)value { _identifier = value; }
- (id)templateItems { return _templateItems; }
- (void)setTemplateItems:(id)value { _templateItems = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlayerInterstitialEvent: primaryItem=%p identifier=%p templateItems=%p>", _primaryItem, _identifier, _templateItems];
}
@end


@implementation AVPlayerInterstitialEventMonitor
// primary player handle, interstitial player handle, and current event handle held real as set. No interstitial event is monitored and no player is observed.
- (id)init {
    self = [super init];
    if (self) { _primaryPlayer = nil; _interstitialPlayer = nil; _currentEvent = nil; }
    return self;
}
- (id)primaryPlayer { return _primaryPlayer; }
- (void)setPrimaryPlayer:(id)value { _primaryPlayer = value; }
- (id)interstitialPlayer { return _interstitialPlayer; }
- (void)setInterstitialPlayer:(id)value { _interstitialPlayer = value; }
- (id)currentEvent { return _currentEvent; }
- (void)setCurrentEvent:(id)value { _currentEvent = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlayerInterstitialEventMonitor: primaryPlayer=%p interstitialPlayer=%p currentEvent=%p>", _primaryPlayer, _interstitialPlayer, _currentEvent];
}
@end


@implementation AVPlayerItemAccessLog
// events handle, extended log data handle, and extended log data string encoding handle held real as set. No access log is collected and no event is recorded.
- (id)init {
    self = [super init];
    if (self) { _events = nil; _extendedLogData = nil; _extendedLogDataStringEncoding = nil; }
    return self;
}
- (id)events { return _events; }
- (void)setEvents:(id)value { _events = value; }
- (id)extendedLogData { return _extendedLogData; }
- (void)setExtendedLogData:(id)value { _extendedLogData = value; }
- (id)extendedLogDataStringEncoding { return _extendedLogDataStringEncoding; }
- (void)setExtendedLogDataStringEncoding:(id)value { _extendedLogDataStringEncoding = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlayerItemAccessLog: events=%p extendedLogData=%p extendedLogDataStringEncoding=%p>", _events, _extendedLogData, _extendedLogDataStringEncoding];
}
@end


@implementation AVPlayerItemAccessLogEvent
// uri handle, playback session id handle, and server address handle held real as set. No access log event is recorded and no server is contacted.
- (id)init {
    self = [super init];
    if (self) { _URI = nil; _playbackSessionID = nil; _serverAddress = nil; }
    return self;
}
- (id)URI { return _URI; }
- (void)setURI:(id)value { _URI = value; }
- (id)playbackSessionID { return _playbackSessionID; }
- (void)setPlaybackSessionID:(id)value { _playbackSessionID = value; }
- (id)serverAddress { return _serverAddress; }
- (void)setServerAddress:(id)value { _serverAddress = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlayerItemAccessLogEvent: URI=%p playbackSessionID=%p serverAddress=%p>", _URI, _playbackSessionID, _serverAddress];
}
@end


@implementation AVPlayerItemErrorLog
// events handle, extended log data handle, and extended log data string encoding handle held real as set. No error log is collected and no event is recorded.
- (id)init {
    self = [super init];
    if (self) { _events = nil; _extendedLogData = nil; _extendedLogDataStringEncoding = nil; }
    return self;
}
- (id)events { return _events; }
- (void)setEvents:(id)value { _events = value; }
- (id)extendedLogData { return _extendedLogData; }
- (void)setExtendedLogData:(id)value { _extendedLogData = value; }
- (id)extendedLogDataStringEncoding { return _extendedLogDataStringEncoding; }
- (void)setExtendedLogDataStringEncoding:(id)value { _extendedLogDataStringEncoding = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlayerItemErrorLog: events=%p extendedLogData=%p extendedLogDataStringEncoding=%p>", _events, _extendedLogData, _extendedLogDataStringEncoding];
}
@end


@implementation AVPlayerItemErrorLogEvent
// uri handle, error domain handle, and error comment handle held real as set. No error log event is recorded and no server is contacted.
- (id)init {
    self = [super init];
    if (self) { _URI = nil; _errorDomain = nil; _errorComment = nil; }
    return self;
}
- (id)URI { return _URI; }
- (void)setURI:(id)value { _URI = value; }
- (id)errorDomain { return _errorDomain; }
- (void)setErrorDomain:(id)value { _errorDomain = value; }
- (id)errorComment { return _errorComment; }
- (void)setErrorComment:(id)value { _errorComment = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlayerItemErrorLogEvent: URI=%p errorDomain=%p errorComment=%p>", _URI, _errorDomain, _errorComment];
}
@end


@implementation AVPlayerItemIntegratedTimeline
// current date handle, current snapshot handle, and current time handle held real as set. No timeline is tracked and no snapshot is taken.
- (id)init {
    self = [super init];
    if (self) { _currentDate = nil; _currentSnapshot = nil; _currentTime = nil; }
    return self;
}
- (id)currentDate { return _currentDate; }
- (void)setCurrentDate:(id)value { _currentDate = value; }
- (id)currentSnapshot { return _currentSnapshot; }
- (void)setCurrentSnapshot:(id)value { _currentSnapshot = value; }
- (id)currentTime { return _currentTime; }
- (void)setCurrentTime:(id)value { _currentTime = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlayerItemIntegratedTimeline: currentDate=%p currentSnapshot=%p currentTime=%p>", _currentDate, _currentSnapshot, _currentTime];
}
@end


@implementation AVPlayerItemIntegratedTimelineSnapshot
// current date handle, current segment handle, and segments handle held real as set. No snapshot is taken and no segment is played.
- (id)init {
    self = [super init];
    if (self) { _currentDate = nil; _currentSegment = nil; _segments = nil; }
    return self;
}
- (id)currentDate { return _currentDate; }
- (void)setCurrentDate:(id)value { _currentDate = value; }
- (id)currentSegment { return _currentSegment; }
- (void)setCurrentSegment:(id)value { _currentSegment = value; }
- (id)segments { return _segments; }
- (void)setSegments:(id)value { _segments = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlayerItemIntegratedTimelineSnapshot: currentDate=%p currentSegment=%p segments=%p>", _currentDate, _currentSegment, _segments];
}
@end


@implementation AVPlayerItemMediaDataCollector
// delegate handle, identifiers handle, queue handle held real as set. No media data is collected and no delegate is called.
- (id)init {
    self = [super init];
    if (self) { _delegate = nil; _identifiers = nil; _queue = nil; }
    return self;
}
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)value { _delegate = value; }
- (id)identifiers { return _identifiers; }
- (void)setIdentifiers:(id)value { _identifiers = value; }
- (id)queue { return _queue; }
- (void)setQueue:(id)value { _queue = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlayerItemMediaDataCollector: delegate=%p identifiers=%p queue=%p>", _delegate, _identifiers, _queue];
}
@end


@implementation AVPlayerItemOutput
// delegate handle, queue handle, suppresses player rendering handle held real as set. No output is produced and no rendering is suppressed.
- (id)init {
    self = [super init];
    if (self) { _delegate = nil; _queue = nil; _suppressesPlayerRendering = nil; }
    return self;
}
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)value { _delegate = value; }
- (id)queue { return _queue; }
- (void)setQueue:(id)value { _queue = value; }
- (id)suppressesPlayerRendering { return _suppressesPlayerRendering; }
- (void)setSuppressesPlayerRendering:(id)value { _suppressesPlayerRendering = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlayerItemOutput: delegate=%p queue=%p suppressesPlayerRendering=%p>", _delegate, _queue, _suppressesPlayerRendering];
}
@end


@implementation AVPlayerItemSampleBufferOutputConfiguration
// track ids handle, media type handle, queue handle held real as set. No sample buffer output is configured and no samples are delivered.
- (id)init {
    self = [super init];
    if (self) { _trackIDs = nil; _mediaType = nil; _queue = nil; }
    return self;
}
- (id)trackIDs { return _trackIDs; }
- (void)setTrackIDs:(id)value { _trackIDs = value; }
- (id)mediaType { return _mediaType; }
- (void)setMediaType:(id)value { _mediaType = value; }
- (id)queue { return _queue; }
- (void)setQueue:(id)value { _queue = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlayerItemSampleBufferOutputConfiguration: trackIDs=%p mediaType=%p queue=%p>", _trackIDs, _mediaType, _queue];
}
@end


@implementation AVPlayerItemSegment
// start time handle, duration handle, identifier handle held real as set. No segment is played and no time is mapped.
- (id)init {
    self = [super init];
    if (self) { _startTime = nil; _duration = nil; _identifier = nil; }
    return self;
}
- (id)startTime { return _startTime; }
- (void)setStartTime:(id)value { _startTime = value; }
- (id)duration { return _duration; }
- (void)setDuration:(id)value { _duration = value; }
- (id)identifier { return _identifier; }
- (void)setIdentifier:(id)value { _identifier = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlayerItemSegment: startTime=%p duration=%p identifier=%p>", _startTime, _duration, _identifier];
}
@end


@implementation AVPlayerItemTrack
// asset track handle, current video frame rate handle, video field mode handle held real as set. No track is played and no frame rate is measured.
- (id)init {
    self = [super init];
    if (self) { _assetTrack = nil; _currentVideoFrameRate = nil; _videoFieldMode = nil; }
    return self;
}
- (id)assetTrack { return _assetTrack; }
- (void)setAssetTrack:(id)value { _assetTrack = value; }
- (id)currentVideoFrameRate { return _currentVideoFrameRate; }
- (void)setCurrentVideoFrameRate:(id)value { _currentVideoFrameRate = value; }
- (id)videoFieldMode { return _videoFieldMode; }
- (void)setVideoFieldMode:(id)value { _videoFieldMode = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlayerItemTrack: assetTrack=%p currentVideoFrameRate=%p videoFieldMode=%p>", _assetTrack, _currentVideoFrameRate, _videoFieldMode];
}
@end


@implementation AVPlayerMediaSelectionCriteria
// preferred languages handle, preferred media characteristics handle, principal media characteristics handle held real as set. No media selection is made and no option is chosen.
- (id)init {
    self = [super init];
    if (self) { _preferredLanguages = nil; _preferredMediaCharacteristics = nil; _principalMediaCharacteristics = nil; }
    return self;
}
- (id)preferredLanguages { return _preferredLanguages; }
- (void)setPreferredLanguages:(id)value { _preferredLanguages = value; }
- (id)preferredMediaCharacteristics { return _preferredMediaCharacteristics; }
- (void)setPreferredMediaCharacteristics:(id)value { _preferredMediaCharacteristics = value; }
- (id)principalMediaCharacteristics { return _principalMediaCharacteristics; }
- (void)setPrincipalMediaCharacteristics:(id)value { _principalMediaCharacteristics = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlayerMediaSelectionCriteria: preferredLanguages=%p preferredMediaCharacteristics=%p principalMediaCharacteristics=%p>", _preferredLanguages, _preferredMediaCharacteristics, _principalMediaCharacteristics];
}
@end


@implementation AVPlayerVideoOutput
// specification handle, sample handle, tagged buffers handle held real as set. No video output is produced and no sample is copied.
- (id)init {
    self = [super init];
    if (self) { _specification = nil; _sample = nil; _taggedBuffers = nil; }
    return self;
}
- (id)specification { return _specification; }
- (void)setSpecification:(id)value { _specification = value; }
- (id)sample { return _sample; }
- (void)setSample:(id)value { _sample = value; }
- (id)taggedBuffers { return _taggedBuffers; }
- (void)setTaggedBuffers:(id)value { _taggedBuffers = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPlayerVideoOutput: specification=%p sample=%p taggedBuffers=%p>", _specification, _sample, _taggedBuffers];
}
@end


@implementation AVPortraitEffectsMatte
// matting image handle, pixel format type handle, exif orientation handle held real as set. No matte is generated and no image is matted.
- (id)init {
    self = [super init];
    if (self) { _mattingImage = nil; _pixelFormatType = nil; _exifOrientation = nil; }
    return self;
}
- (id)mattingImage { return _mattingImage; }
- (void)setMattingImage:(id)value { _mattingImage = value; }
- (id)pixelFormatType { return _pixelFormatType; }
- (void)setPixelFormatType:(id)value { _pixelFormatType = value; }
- (id)exifOrientation { return _exifOrientation; }
- (void)setExifOrientation:(id)value { _exifOrientation = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVPortraitEffectsMatte: mattingImage=%p pixelFormatType=%p exifOrientation=%p>", _mattingImage, _pixelFormatType, _exifOrientation];
}
@end


@implementation AVProVideoStorage
// initial capacity handle, remaining capacity handle, busy reasons handle held real as set. No storage is adjusted and no capacity is replenished.
- (id)init {
    self = [super init];
    if (self) { _initialCapacity = nil; _remainingCapacity = nil; _busyReasons = nil; }
    return self;
}
- (id)initialCapacity { return _initialCapacity; }
- (void)setInitialCapacity:(id)value { _initialCapacity = value; }
- (id)remainingCapacity { return _remainingCapacity; }
- (void)setRemainingCapacity:(id)value { _remainingCapacity = value; }
- (id)busyReasons { return _busyReasons; }
- (void)setBusyReasons:(id)value { _busyReasons = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVProVideoStorage: initialCapacity=%p remainingCapacity=%p busyReasons=%p>", _initialCapacity, _remainingCapacity, _busyReasons];
}
@end


@implementation AVRenderedCaptionImage
// pixel buffer handle, position handle, read only pixel buffer handle held real as set. No caption is rendered and no image is produced.
- (id)init {
    self = [super init];
    if (self) { _pixelBuffer = nil; _position = nil; _readOnlyPixelBuffer = nil; }
    return self;
}
- (id)pixelBuffer { return _pixelBuffer; }
- (void)setPixelBuffer:(id)value { _pixelBuffer = value; }
- (id)position { return _position; }
- (void)setPosition:(id)value { _position = value; }
- (id)readOnlyPixelBuffer { return _readOnlyPixelBuffer; }
- (void)setReadOnlyPixelBuffer:(id)value { _readOnlyPixelBuffer = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVRenderedCaptionImage: pixelBuffer=%p position=%p readOnlyPixelBuffer=%p>", _pixelBuffer, _position, _readOnlyPixelBuffer];
}
@end


@implementation AVRouteDetector
// detects custom routes handle, route detection enabled handle, multiple routes detected handle held real as set. No route is detected and no detection is enabled.
- (id)init {
    self = [super init];
    if (self) { _detectsCustomRoutes = nil; _routeDetectionEnabled = nil; _multipleRoutesDetected = nil; }
    return self;
}
- (id)detectsCustomRoutes { return _detectsCustomRoutes; }
- (void)setDetectsCustomRoutes:(id)value { _detectsCustomRoutes = value; }
- (id)routeDetectionEnabled { return _routeDetectionEnabled; }
- (void)setRouteDetectionEnabled:(id)value { _routeDetectionEnabled = value; }
- (id)multipleRoutesDetected { return _multipleRoutesDetected; }
- (void)setMultipleRoutesDetected:(id)value { _multipleRoutesDetected = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVRouteDetector: detectsCustomRoutes=%p routeDetectionEnabled=%p multipleRoutesDetected=%p>", _detectsCustomRoutes, _routeDetectionEnabled, _multipleRoutesDetected];
}
@end


@implementation AVSampleBufferAudioRenderer
// allowed audio spatialization formats handle, audio output device unique id handle, audio time pitch algorithm handle held real as set. No audio is rendered and no sample buffer is enqueued.
- (id)init {
    self = [super init];
    if (self) { _allowedAudioSpatializationFormats = nil; _audioOutputDeviceUniqueID = nil; _audioTimePitchAlgorithm = nil; }
    return self;
}
- (id)allowedAudioSpatializationFormats { return _allowedAudioSpatializationFormats; }
- (void)setAllowedAudioSpatializationFormats:(id)value { _allowedAudioSpatializationFormats = value; }
- (id)audioOutputDeviceUniqueID { return _audioOutputDeviceUniqueID; }
- (void)setAudioOutputDeviceUniqueID:(id)value { _audioOutputDeviceUniqueID = value; }
- (id)audioTimePitchAlgorithm { return _audioTimePitchAlgorithm; }
- (void)setAudioTimePitchAlgorithm:(id)value { _audioTimePitchAlgorithm = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVSampleBufferAudioRenderer: allowedAudioSpatializationFormats=%p audioOutputDeviceUniqueID=%p audioTimePitchAlgorithm=%p>", _allowedAudioSpatializationFormats, _audioOutputDeviceUniqueID, _audioTimePitchAlgorithm];
}
@end


@implementation AVSampleBufferGenerator
// asset handle, timebase handle, batch handle held real as set. No sample buffer is generated and no batch is made.
- (id)init {
    self = [super init];
    if (self) { _asset = nil; _timebase = nil; _batch = nil; }
    return self;
}
- (id)asset { return _asset; }
- (void)setAsset:(id)value { _asset = value; }
- (id)timebase { return _timebase; }
- (void)setTimebase:(id)value { _timebase = value; }
- (id)batch { return _batch; }
- (void)setBatch:(id)value { _batch = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVSampleBufferGenerator: asset=%p timebase=%p batch=%p>", _asset, _timebase, _batch];
}
@end


@implementation AVSampleBufferGeneratorBatch
// completion handler handle, data ready completion handler handle, cancelled handle held real as set. No data is made ready and nothing is cancelled.
- (id)init {
    self = [super init];
    if (self) { _completionHandler = nil; _dataReadyCompletionHandler = nil; _cancelled = nil; }
    return self;
}
- (id)completionHandler { return _completionHandler; }
- (void)setCompletionHandler:(id)value { _completionHandler = value; }
- (id)dataReadyCompletionHandler { return _dataReadyCompletionHandler; }
- (void)setDataReadyCompletionHandler:(id)value { _dataReadyCompletionHandler = value; }
- (id)cancelled { return _cancelled; }
- (void)setCancelled:(id)value { _cancelled = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVSampleBufferGeneratorBatch: completionHandler=%p dataReadyCompletionHandler=%p cancelled=%p>", _completionHandler, _dataReadyCompletionHandler, _cancelled];
}
@end


@implementation AVSampleBufferRenderSynchronizer
// renderers handle, rate handle, timebase handle held real as set. No renderer is synchronized and no rate is applied.
- (id)init {
    self = [super init];
    if (self) { _renderers = nil; _rate = nil; _timebase = nil; }
    return self;
}
- (id)renderers { return _renderers; }
- (void)setRenderers:(id)value { _renderers = value; }
- (id)rate { return _rate; }
- (void)setRate:(id)value { _rate = value; }
- (id)timebase { return _timebase; }
- (void)setTimebase:(id)value { _timebase = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVSampleBufferRenderSynchronizer: renderers=%p rate=%p timebase=%p>", _renderers, _rate, _timebase];
}
@end


@implementation AVSampleBufferRequest
// start cursor handle, limit cursor handle, max sample count handle held real as set. No sample buffer is requested and no cursor is advanced.
- (id)init {
    self = [super init];
    if (self) { _startCursor = nil; _limitCursor = nil; _maxSampleCount = nil; }
    return self;
}
- (id)startCursor { return _startCursor; }
- (void)setStartCursor:(id)value { _startCursor = value; }
- (id)limitCursor { return _limitCursor; }
- (void)setLimitCursor:(id)value { _limitCursor = value; }
- (id)maxSampleCount { return _maxSampleCount; }
- (void)setMaxSampleCount:(id)value { _maxSampleCount = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVSampleBufferRequest: startCursor=%p limitCursor=%p maxSampleCount=%p>", _startCursor, _limitCursor, _maxSampleCount];
}
@end


@implementation AVSampleBufferVideoRenderer
// displayed pixel buffer handle, recommended pixel buffer attributes handle, presentation time expectation handle held real as set. No video is rendered and no pixel buffer is displayed.
- (id)init {
    self = [super init];
    if (self) { _displayedPixelBuffer = nil; _recommendedPixelBufferAttributes = nil; _presentationTimeExpectation = nil; }
    return self;
}
- (id)displayedPixelBuffer { return _displayedPixelBuffer; }
- (void)setDisplayedPixelBuffer:(id)value { _displayedPixelBuffer = value; }
- (id)recommendedPixelBufferAttributes { return _recommendedPixelBufferAttributes; }
- (void)setRecommendedPixelBufferAttributes:(id)value { _recommendedPixelBufferAttributes = value; }
- (id)presentationTimeExpectation { return _presentationTimeExpectation; }
- (void)setPresentationTimeExpectation:(id)value { _presentationTimeExpectation = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVSampleBufferVideoRenderer: displayedPixelBuffer=%p recommendedPixelBufferAttributes=%p presentationTimeExpectation=%p>", _displayedPixelBuffer, _recommendedPixelBufferAttributes, _presentationTimeExpectation];
}
@end


@implementation AVSampleCursor
// current chunk info handle, current sample index in chunk handle, samples required for decoder refresh handle held real as set. No sample is stepped over and no decoder is refreshed.
- (id)init {
    self = [super init];
    if (self) { _currentChunkInfo = nil; _currentSampleIndexInChunk = nil; _samplesRequiredForDecoderRefresh = nil; }
    return self;
}
- (id)currentChunkInfo { return _currentChunkInfo; }
- (void)setCurrentChunkInfo:(id)value { _currentChunkInfo = value; }
- (id)currentSampleIndexInChunk { return _currentSampleIndexInChunk; }
- (void)setCurrentSampleIndexInChunk:(id)value { _currentSampleIndexInChunk = value; }
- (id)samplesRequiredForDecoderRefresh { return _samplesRequiredForDecoderRefresh; }
- (void)setSamplesRequiredForDecoderRefresh:(id)value { _samplesRequiredForDecoderRefresh = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVSampleCursor: currentChunkInfo=%p currentSampleIndexInChunk=%p samplesRequiredForDecoderRefresh=%p>", _currentChunkInfo, _currentSampleIndexInChunk, _samplesRequiredForDecoderRefresh];
}
@end


@implementation AVSemanticSegmentationMatte
// matte type handle, matting image handle, pixel format type handle held real as set. No matte is segmented and no image is matted.
- (id)init {
    self = [super init];
    if (self) { _matteType = nil; _mattingImage = nil; _pixelFormatType = nil; }
    return self;
}
- (id)matteType { return _matteType; }
- (void)setMatteType:(id)value { _matteType = value; }
- (id)mattingImage { return _mattingImage; }
- (void)setMattingImage:(id)value { _mattingImage = value; }
- (id)pixelFormatType { return _pixelFormatType; }
- (void)setPixelFormatType:(id)value { _pixelFormatType = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVSemanticSegmentationMatte: matteType=%p mattingImage=%p pixelFormatType=%p>", _matteType, _mattingImage, _pixelFormatType];
}
@end


@implementation AVSpatialVideoConfiguration
// camera calibration data lens collection handle, camera system baseline handle, disparity adjustment handle held real as set. No spatial video is configured and no disparity is adjusted.
- (id)init {
    self = [super init];
    if (self) { _cameraCalibrationDataLensCollection = nil; _cameraSystemBaseline = nil; _disparityAdjustment = nil; }
    return self;
}
- (id)cameraCalibrationDataLensCollection { return _cameraCalibrationDataLensCollection; }
- (void)setCameraCalibrationDataLensCollection:(id)value { _cameraCalibrationDataLensCollection = value; }
- (id)cameraSystemBaseline { return _cameraSystemBaseline; }
- (void)setCameraSystemBaseline:(id)value { _cameraSystemBaseline = value; }
- (id)disparityAdjustment { return _disparityAdjustment; }
- (void)setDisparityAdjustment:(id)value { _disparityAdjustment = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVSpatialVideoConfiguration: cameraCalibrationDataLensCollection=%p cameraSystemBaseline=%p disparityAdjustment=%p>", _cameraCalibrationDataLensCollection, _cameraSystemBaseline, _disparityAdjustment];
}
@end


@implementation AVTextStyleRule
// text markup attributes handle, text selector handle, property list handle held real as set. No text style is ruled and no markup is applied.
- (id)init {
    self = [super init];
    if (self) { _textMarkupAttributes = nil; _textSelector = nil; _propertyList = nil; }
    return self;
}
- (id)textMarkupAttributes { return _textMarkupAttributes; }
- (void)setTextMarkupAttributes:(id)value { _textMarkupAttributes = value; }
- (id)textSelector { return _textSelector; }
- (void)setTextSelector:(id)value { _textSelector = value; }
- (id)propertyList { return _propertyList; }
- (void)setPropertyList:(id)value { _propertyList = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVTextStyleRule: textMarkupAttributes=%p textSelector=%p propertyList=%p>", _textMarkupAttributes, _textSelector, _propertyList];
}
@end


@implementation AVVideoComposition
// instructions handle, animation tool handle, color primaries handle held real as set. No video is composed and no frame is rendered.
- (id)init {
    self = [super init];
    if (self) { _instructions = nil; _animationTool = nil; _colorPrimaries = nil; }
    return self;
}
- (id)instructions { return _instructions; }
- (void)setInstructions:(id)value { _instructions = value; }
- (id)animationTool { return _animationTool; }
- (void)setAnimationTool:(id)value { _animationTool = value; }
- (id)colorPrimaries { return _colorPrimaries; }
- (void)setColorPrimaries:(id)value { _colorPrimaries = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVVideoComposition: instructions=%p animationTool=%p colorPrimaries=%p>", _instructions, _animationTool, _colorPrimaries];
}
@end


@implementation AVVideoCompositionCoreAnimationTool
// animation layer handle, additional layer handle, video layer handle held real as set. No animation is tooled and no layer is composited.
- (id)init {
    self = [super init];
    if (self) { _animationLayer = nil; _additionalLayer = nil; _videoLayer = nil; }
    return self;
}
- (id)animationLayer { return _animationLayer; }
- (void)setAnimationLayer:(id)value { _animationLayer = value; }
- (id)additionalLayer { return _additionalLayer; }
- (void)setAdditionalLayer:(id)value { _additionalLayer = value; }
- (id)videoLayer { return _videoLayer; }
- (void)setVideoLayer:(id)value { _videoLayer = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVVideoCompositionCoreAnimationTool: animationLayer=%p additionalLayer=%p videoLayer=%p>", _animationLayer, _additionalLayer, _videoLayer];
}
@end


@implementation AVVideoCompositionInstruction
// time range handle, layer instructions handle, background color handle held real as set. No instruction is composed and no layer is instructed.
- (id)init {
    self = [super init];
    if (self) { _timeRange = nil; _layerInstructions = nil; _backgroundColor = nil; }
    return self;
}
- (id)timeRange { return _timeRange; }
- (void)setTimeRange:(id)value { _timeRange = value; }
- (id)layerInstructions { return _layerInstructions; }
- (void)setLayerInstructions:(id)value { _layerInstructions = value; }
- (id)backgroundColor { return _backgroundColor; }
- (void)setBackgroundColor:(id)value { _backgroundColor = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVVideoCompositionInstruction: timeRange=%p layerInstructions=%p backgroundColor=%p>", _timeRange, _layerInstructions, _backgroundColor];
}
@end


@implementation AVVideoCompositionLayerInstruction
// track ID handle, opacity ramp handle, transform ramp handle held real as set. No layer is instructed and no ramp is applied.
- (id)init {
    self = [super init];
    if (self) { _trackID = nil; _opacityRamp = nil; _transformRamp = nil; }
    return self;
}
- (id)trackID { return _trackID; }
- (void)setTrackID:(id)value { _trackID = value; }
- (id)opacityRamp { return _opacityRamp; }
- (void)setOpacityRamp:(id)value { _opacityRamp = value; }
- (id)transformRamp { return _transformRamp; }
- (void)setTransformRamp:(id)value { _transformRamp = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVVideoCompositionLayerInstruction: trackID=%p opacityRamp=%p transformRamp=%p>", _trackID, _opacityRamp, _transformRamp];
}
@end


@implementation AVVideoCompositionRenderContext
// size handle, render scale handle, video composition handle held real as set. No context is rendered and no pixel buffer is made.
- (id)init {
    self = [super init];
    if (self) { _size = nil; _renderScale = nil; _videoComposition = nil; }
    return self;
}
- (id)size { return _size; }
- (void)setSize:(id)value { _size = value; }
- (id)renderScale { return _renderScale; }
- (void)setRenderScale:(id)value { _renderScale = value; }
- (id)videoComposition { return _videoComposition; }
- (void)setVideoComposition:(id)value { _videoComposition = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVVideoCompositionRenderContext: size=%p renderScale=%p videoComposition=%p>", _size, _renderScale, _videoComposition];
}
@end


@implementation AVVideoCompositionRenderHint
// start composition time handle, end composition time handle held real as set. No hint is rendered and no composition is timed.
- (id)init {
    self = [super init];
    if (self) { _startCompositionTime = nil; _endCompositionTime = nil; }
    return self;
}
- (id)startCompositionTime { return _startCompositionTime; }
- (void)setStartCompositionTime:(id)value { _startCompositionTime = value; }
- (id)endCompositionTime { return _endCompositionTime; }
- (void)setEndCompositionTime:(id)value { _endCompositionTime = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVVideoCompositionRenderHint: startCompositionTime=%p endCompositionTime=%p>", _startCompositionTime, _endCompositionTime];
}
@end


@implementation AVVideoOutputSpecification
// default output settings handle, default pixel buffer attributes handle, preferred tag collections handle held real as set. No output is specified and no settings are applied.
- (id)init {
    self = [super init];
    if (self) { _defaultOutputSettings = nil; _defaultPixelBufferAttributes = nil; _preferredTagCollections = nil; }
    return self;
}
- (id)defaultOutputSettings { return _defaultOutputSettings; }
- (void)setDefaultOutputSettings:(id)value { _defaultOutputSettings = value; }
- (id)defaultPixelBufferAttributes { return _defaultPixelBufferAttributes; }
- (void)setDefaultPixelBufferAttributes:(id)value { _defaultPixelBufferAttributes = value; }
- (id)preferredTagCollections { return _preferredTagCollections; }
- (void)setPreferredTagCollections:(id)value { _preferredTagCollections = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVVideoOutputSpecification: defaultOutputSettings=%p defaultPixelBufferAttributes=%p preferredTagCollections=%p>", _defaultOutputSettings, _defaultPixelBufferAttributes, _preferredTagCollections];
}
@end


@implementation AVVideoPerformanceMetrics
// total number of frames handle, number of dropped frames handle, total frame delay handle held real as set. No performance is measured and no frame is counted.
- (id)init {
    self = [super init];
    if (self) { _totalNumberOfFrames = nil; _numberOfDroppedFrames = nil; _totalFrameDelay = nil; }
    return self;
}
- (id)totalNumberOfFrames { return _totalNumberOfFrames; }
- (void)setTotalNumberOfFrames:(id)value { _totalNumberOfFrames = value; }
- (id)numberOfDroppedFrames { return _numberOfDroppedFrames; }
- (void)setNumberOfDroppedFrames:(id)value { _numberOfDroppedFrames = value; }
- (id)totalFrameDelay { return _totalFrameDelay; }
- (void)setTotalFrameDelay:(id)value { _totalFrameDelay = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVVideoPerformanceMetrics: totalNumberOfFrames=%p numberOfDroppedFrames=%p totalFrameDelay=%p>", _totalNumberOfFrames, _numberOfDroppedFrames, _totalFrameDelay];
}
@end
