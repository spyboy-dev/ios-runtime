// GuestAVFoundation: the guest AVFoundation dylib.
// AVPlayer, AVPlayerItem, AVPlayerLayer, AVAsset, and
// AVURLAsset implemented in guest code, shipping as a real
// arm64 Mach-O dylib in the guest system image at
// /System/Library/Frameworks/AVFoundation.framework, so
// covered AVFoundation selectors run as guest IMPs.
//
// State lives in the guest objects. The media clock,
// decoded frames, and audio sink stay host-side: every
// playback mutation calls the IOSGuestMediaBridge bridge
// function (op in x0, player in x1), which advances the
// host clock, feeds the WAV sink, fires periodic time
// observers, and pushes the current frame into the bound
// AVPlayerLayer's host layer contents.
//
// Containers decoded host-side: the AVFX test container
// and bare PCM16 WAV files. MP4/H.264/AAC are not decoded.
#ifndef GUEST_AVFOUNDATION_H
#define GUEST_AVFOUNDATION_H

#import "GuestQuartzCore.h"

// --- CMTime ---------------------------------------------------

typedef long long CMTimeValue;
typedef int CMTimeScale;
typedef unsigned int CMTimeFlags;
typedef long long CMTimeEpoch;

typedef struct CMTime {
    CMTimeValue value;
    CMTimeScale timescale;
    CMTimeFlags flags;
    CMTimeEpoch epoch;
} CMTime;

enum {
    kCMTimeFlags_Valid = 1 << 0,
    kCMTimeFlags_HasBeenRounded = 1 << 1,
    kCMTimeFlags_PositiveInfinity = 1 << 2,
    kCMTimeFlags_NegativeInfinity = 1 << 3,
    kCMTimeFlags_Indefinite = 1 << 4,
};

extern const CMTime kCMTimeZero;
extern const CMTime kCMTimeInvalid;
extern const CMTime kCMTimePositiveInfinity;
extern const CMTime kCMTimeNegativeInfinity;
extern const CMTime kCMTimeIndefinite;

CMTime CMTimeMake(CMTimeValue value, CMTimeScale timescale);
CMTime CMTimeMakeWithSeconds(double seconds, CMTimeScale preferredTimescale);
double CMTimeGetSeconds(CMTime time);
int CMTimeCompare(CMTime time1, CMTime time2);
CMTime CMTimeAdd(CMTime time1, CMTime time2);
CMTime CMTimeSubtract(CMTime time1, CMTime time2);

// --- NSURL declarations (host Foundation serves NSURL;
// declaration only, no guest implementation) --------------------

@interface NSURL : NSObject
+ (NSURL *)fileURLWithPath:(NSString *)path;
- (NSString *)path;
- (NSString *)absoluteString;
@end

// --- Media types and gravity -----------------------------------

typedef NSString *AVMediaType;
extern AVMediaType const AVMediaTypeVideo;
extern AVMediaType const AVMediaTypeAudio;

typedef NSString *AVLayerVideoGravity;
extern AVLayerVideoGravity const AVLayerVideoGravityResize;
extern AVLayerVideoGravity const AVLayerVideoGravityResizeAspect;
extern AVLayerVideoGravity const AVLayerVideoGravityResizeAspectFill;

typedef NSInteger AVPlayerItemStatus;
enum {
    AVPlayerItemStatusUnknown = 0,
    AVPlayerItemStatusReadyToPlay = 1,
    AVPlayerItemStatusFailed = 2,
};

// --- AVAssetTrack ----------------------------------------------

@interface AVAssetTrack : NSObject {
@public
    AVMediaType _mediaType;
}
- (AVMediaType)mediaType;
@end

// --- AVAsset ---------------------------------------------------

@interface AVAsset : NSObject {
@public
    NSString *_path;
    double _durationCache;
    BOOL _durationLoaded;
}
- (CMTime)duration;
- (NSArray *)tracks;
- (NSArray *)tracksWithMediaType:(AVMediaType)mediaType;
- (BOOL)isPlayable;
@end

// --- AVURLAsset ------------------------------------------------

@interface AVURLAsset : AVAsset {
@public
    NSURL *_url;
}
+ (AVURLAsset *)URLAssetWithURL:(NSURL *)url options:(NSDictionary *)options;
- (id)initWithURL:(NSURL *)url options:(NSDictionary *)options;
- (NSURL *)URL;
@end

// --- AVPlayerItem ----------------------------------------------

@class AVPlayer;

@interface AVPlayerItem : NSObject {
@public
    AVAsset *_asset;
    AVPlayer *_player;
}
+ (AVPlayerItem *)playerItemWithAsset:(AVAsset *)asset;
- (id)initWithAsset:(AVAsset *)asset;
- (AVAsset *)asset;
- (AVPlayerItemStatus)status;
- (CMTime)duration;
- (CMTime)currentTime;
- (NSArray *)tracks;
@end

// --- AVPlayer --------------------------------------------------

@interface AVPlayer : NSObject {
@public
    AVPlayerItem *_currentItem;
    float _volume;
    BOOL _muted;
}
+ (AVPlayer *)playerWithPlayerItem:(AVPlayerItem *)item;
- (id)initWithPlayerItem:(AVPlayerItem *)item;
- (id)init;
- (void)play;
- (void)pause;
- (void)seekToTime:(CMTime)time;
- (CMTime)currentTime;
- (float)rate;
- (void)setRate:(float)rate;
- (AVPlayerItem *)currentItem;
- (void)replaceCurrentItemWithPlayerItem:(AVPlayerItem *)item;
- (id)addPeriodicTimeObserverForInterval:(CMTime)interval
                                   queue:(id)queue
                              usingBlock:(void (^)(CMTime time))block;
- (void)removeTimeObserver:(id)observer;
- (float)volume;
- (void)setVolume:(float)volume;
- (BOOL)isMuted;
- (BOOL)muted;
- (void)setMuted:(BOOL)muted;
@end

// --- AVPlayerLayer ---------------------------------------------

@interface AVPlayerLayer : CALayer {
@public
    AVPlayer *_player;
    AVLayerVideoGravity _videoGravity;
}
+ (AVPlayerLayer *)playerLayerWithPlayer:(AVPlayer *)player;
- (id)initWithPlayer:(AVPlayer *)player;
- (AVPlayer *)player;
- (void)setPlayer:(AVPlayer *)player;
- (AVLayerVideoGravity)videoGravity;
- (void)setVideoGravity:(AVLayerVideoGravity)gravity;
- (BOOL)isReadyForDisplay;
@end

// --- AVAudioSession ----------------------------------------------

@class NSError;

typedef NSString *AVAudioSessionCategory;
typedef NSUInteger AVAudioSessionCategoryOptions;

extern AVAudioSessionCategory const AVAudioSessionCategoryPlayback;
extern AVAudioSessionCategory const AVAudioSessionCategorySoloAmbient;
extern AVAudioSessionCategory const AVAudioSessionCategoryAmbient;

@interface AVAudioSession : NSObject {
@public
    AVAudioSessionCategory _category;
    BOOL _active;
}
+ (AVAudioSession *)sharedInstance;
- (BOOL)setCategory:(AVAudioSessionCategory)category error:(NSError **)error;
- (BOOL)setCategory:(AVAudioSessionCategory)category
        withOptions:(AVAudioSessionCategoryOptions)options
              error:(NSError **)error;
- (AVAudioSessionCategory)category;
- (BOOL)setActive:(BOOL)active error:(NSError **)error;
- (float)outputVolume;
@end

@interface AVAssetCache : NSObject {
@public
    BOOL _playableOffline;
    id _presentationLanguages;
    id _presentationSettings;
    id _selectionOptions;
    id _lastQuery;
}
- (id)init;
- (BOOL)isPlayableOffline;
- (BOOL)playableOffline;
- (void)setPlayableOffline:(BOOL)value;
- (void)setPresentationLanguages:(id)value;
- (id)mediaPresentationLanguagesFor:(id)query;
- (void)setPresentationSettings:(id)value;
- (id)mediaPresentationSettingsFor:(id)query;
- (void)setSelectionOptions:(id)value;
- (id)mediaSelectionOptionsIn:(id)query;
- (id)mediaSelectionOptionsInMediaSelectionGroup:(id)query;
- (id)lastQuery;
- (NSString *)description;
@end

@interface AVAssetDownloadConfiguration : NSObject {
@public
    id _asset;
    id _title;
    id _artworkData;
    id _auxiliaryContentConfigurations;
    id _primaryContentConfiguration;
    BOOL _optimizesAuxiliary;
    BOOL _downloadsInterstitial;
    id _interstitialCriteria;
    id _interstitialCharacteristic;
}
- (id)init;
- (id)initWithAsset:(id)asset title:(id)title;
+ (id)downloadConfigurationWithAsset:(id)asset title:(id)title;
- (id)asset;
- (void)setAsset:(id)value;
- (id)title;
- (void)setTitle:(id)value;
- (id)artworkData;
- (void)setArtworkData:(id)value;
- (id)auxiliaryContentConfigurations;
- (void)setAuxiliaryContentConfigurations:(id)value;
- (id)primaryContentConfiguration;
- (void)setPrimaryContentConfiguration:(id)value;
- (BOOL)optimizesAuxiliaryContentConfigurations;
- (void)setOptimizesAuxiliaryContentConfigurations:(BOOL)value;
- (BOOL)downloadsInterstitialAssets;
- (void)setDownloadsInterstitialAssets:(BOOL)value;
- (void)setInterstitialMediaSelectionCriteria:(id)criteria forMediaCharacteristic:(id)characteristic;
- (id)interstitialCriteria;
- (id)interstitialCharacteristic;
- (NSString *)description;
@end

@interface AVAssetDownloadContentConfiguration : NSObject {
@public
    id _mediaSelections;
    id _variantQualifiers;
}
- (id)init;
- (id)mediaSelections;
- (void)setMediaSelections:(id)value;
- (id)variantQualifiers;
- (void)setVariantQualifiers:(id)value;
- (NSString *)description;
@end

@interface AVAssetDownloadStorageManagementPolicy : NSObject {
@public
    id _expirationDate;
    NSInteger _priority;
}
- (id)init;
- (id)initWithExpirationDate:(id)expirationDate priority:(NSInteger)priority;
- (id)expirationDate;
- (void)setExpirationDate:(id)value;
- (NSInteger)priority;
- (void)setPriority:(NSInteger)value;
- (NSString *)description;
@end

@interface AVAssetDownloadStorageManager : NSObject {
@public
    id _urlKeys[16];
    id _urlPolicies[16];
    id _assetKeys[16];
    id _assetPolicies[16];
}
- (id)init;
+ (id)sharedDownloadStorageManager;
+ (id)shared;
- (void)setStorageManagementPolicy:(id)policy forURL:(id)url;
- (id)storageManagementPolicyForURL:(id)url;
- (void)setStorageManagementPolicy:(id)policy for:(id)asset;
- (id)storageManagementPolicyFor:(id)asset;
- (NSInteger)urlPolicyCount;
- (NSInteger)assetPolicyCount;
- (NSString *)description;
@end


@interface AVAssetExportSessionResumptionState : NSObject {
@public
    id _configurationFailureReason;
    BOOL _resumingFromPreviousState;
    BOOL _resumptionConfigured;
}
- (id)init;
- (id)configurationFailureReason;
- (void)setConfigurationFailureReason:(id)value;
- (BOOL)resumingFromPreviousState;
- (void)setResumingFromPreviousState:(BOOL)value;
- (BOOL)resumptionConfigured;
- (void)setResumptionConfigured:(BOOL)value;
- (NSString *)description;
@end

@interface AVAssetImageGenerator : NSObject {
@public
    id _asset;
    id _apertureMode;
    BOOL _appliesPreferredTrackTransform;
    double _maximumWidth;
    double _maximumHeight;
    NSInteger _requestedTimeToleranceBefore;
    NSInteger _requestedTimeToleranceAfter;
    id _videoComposition;
    id _customVideoCompositor;
    NSInteger _dynamicRangePolicy;
    NSInteger _generationRequests;
    NSInteger _cancelCount;
}
- (id)init;
- (id)initWithAsset:(id)asset;
+ (id)assetImageGeneratorWithAsset:(id)asset;
- (id)asset;
- (id)apertureMode;
- (void)setApertureMode:(id)value;
- (BOOL)appliesPreferredTrackTransform;
- (void)setAppliesPreferredTrackTransform:(BOOL)value;
- (void)setMaximumSizeWidth:(double)width height:(double)height;
- (double)maximumWidth;
- (double)maximumHeight;
- (NSInteger)requestedTimeToleranceBefore;
- (void)setRequestedTimeToleranceBefore:(NSInteger)value;
- (NSInteger)requestedTimeToleranceAfter;
- (void)setRequestedTimeToleranceAfter:(NSInteger)value;
- (id)videoComposition;
- (void)setVideoComposition:(id)value;
- (id)customVideoCompositor;
- (void)setCustomVideoCompositor:(id)value;
- (NSInteger)dynamicRangePolicy;
- (void)setDynamicRangePolicy:(NSInteger)value;
- (id)copyCGImageAtTime:(NSInteger)time;
- (void)generateCGImages:(NSInteger)count;
- (NSInteger)generationRequests;
- (void)cancelAllCGImageGeneration;
- (NSInteger)cancelCount;
- (NSString *)description;
@end

@interface AVAssetPlaybackAssistant : NSObject {
@public
    id _asset;
    id _configurationOptions;
    NSInteger _loadRequestCount;
}
- (id)init;
- (id)initWithAsset:(id)asset;
+ (id)assetPlaybackAssistantWithAsset:(id)asset;
- (id)asset;
- (id)configurationOptions;
- (void)setConfigurationOptions:(id)value;
- (NSInteger)loadRequestCount;
- (void)setLoadRequestCount:(NSInteger)value;
- (NSString *)description;
@end

@interface AVAssetReaderOutput : NSObject {
@public
    id _mediaType;
    BOOL _alwaysCopiesSampleData;
    BOOL _supportsRandomAccess;
    BOOL _configurationFinal;
    NSInteger _sampleBufferCount;
}
- (id)init;
- (id)mediaType;
- (void)setMediaType:(id)value;
- (BOOL)alwaysCopiesSampleData;
- (void)setAlwaysCopiesSampleData:(BOOL)value;
- (BOOL)supportsRandomAccess;
- (void)setSupportsRandomAccess:(BOOL)value;
- (BOOL)configurationFinal;
- (void)setConfigurationFinal:(BOOL)value;
- (NSInteger)sampleBufferCount;
- (void)setSampleBufferCount:(NSInteger)value;
- (NSString *)description;
@end

@interface AVAssetReaderOutputCaptionAdaptor : NSObject {
@public
    id _assetReaderTrackOutput;
    id _validationDelegate;
    NSInteger _captionGroupCount;
}
- (id)init;
- (id)initWithAssetReaderTrackOutput:(id)assetReaderTrackOutput;
+ (id)assetReaderOutputCaptionAdaptorWithAssetReaderTrackOutput:(id)assetReaderTrackOutput;
- (id)assetReaderTrackOutput;
- (id)validationDelegate;
- (void)setValidationDelegate:(id)value;
- (NSInteger)captionGroupCount;
- (void)setCaptionGroupCount:(NSInteger)value;
- (NSString *)description;
@end

@interface AVAssetReaderOutputMetadataAdaptor : NSObject {
@public
    id _assetReaderTrackOutput;
    NSInteger _timedMetadataGroupCount;
}
- (id)init;
- (id)initWithAssetReaderTrackOutput:(id)assetReaderTrackOutput;
+ (id)assetReaderOutputMetadataAdaptorWithAssetReaderTrackOutput:(id)assetReaderTrackOutput;
- (id)assetReaderTrackOutput;
- (NSInteger)timedMetadataGroupCount;
- (void)setTimedMetadataGroupCount:(NSInteger)value;
- (NSString *)description;
@end

@interface AVAssetResourceLoader : NSObject {
@public
    id _delegate;
    id _delegateQueue;
    BOOL _preloadsEligibleContentKeys;
    BOOL _sendsCommonMediaClientDataAsHTTPHeaders;
}
- (id)init;
- (id)delegate;
- (void)setDelegate:(id)value;
- (id)delegateQueue;
- (void)setDelegateQueue:(id)value;
- (BOOL)preloadsEligibleContentKeys;
- (void)setPreloadsEligibleContentKeys:(BOOL)value;
- (BOOL)sendsCommonMediaClientDataAsHTTPHeaders;
- (void)setSendsCommonMediaClientDataAsHTTPHeaders:(BOOL)value;
- (NSString *)description;
@end

@interface AVAssetResourceLoadingContentInformationRequest : NSObject {
@public
    id _contentType;
    id _allowedContentTypes;
    id _renewalDate;
    NSInteger _contentLength;
    BOOL _byteRangeAccessSupported;
    BOOL _entireLengthAvailableOnDemand;
}
- (id)init;
- (id)contentType;
- (void)setContentType:(id)value;
- (id)allowedContentTypes;
- (void)setAllowedContentTypes:(id)value;
- (id)renewalDate;
- (void)setRenewalDate:(id)value;
- (NSInteger)contentLength;
- (void)setContentLength:(NSInteger)value;
- (BOOL)byteRangeAccessSupported;
- (void)setByteRangeAccessSupported:(BOOL)value;
- (BOOL)entireLengthAvailableOnDemand;
- (void)setEntireLengthAvailableOnDemand:(BOOL)value;
- (NSString *)description;
@end

@interface AVAssetResourceLoadingDataRequest : NSObject {
@public
    NSInteger _requestedOffset;
    NSInteger _requestedLength;
    NSInteger _currentOffset;
    BOOL _requestsAllDataToEndOfResource;
    id _respondedData;
}
- (id)init;
- (NSInteger)requestedOffset;
- (void)setRequestedOffset:(NSInteger)value;
- (NSInteger)requestedLength;
- (void)setRequestedLength:(NSInteger)value;
- (NSInteger)currentOffset;
- (void)setCurrentOffset:(NSInteger)value;
- (BOOL)requestsAllDataToEndOfResource;
- (void)setRequestsAllDataToEndOfResource:(BOOL)value;
- (id)respondedData;
- (void)setRespondedData:(id)value;
- (NSString *)description;
@end

@interface AVAssetResourceLoadingRequest : NSObject {
@public
    id _request;
    id _contentInformationRequest;
    id _dataRequest;
    id _redirect;
    id _response;
    id _requestor;
    BOOL _cancelled;
    BOOL _finished;
}
- (id)init;
- (id)request;
- (void)setRequest:(id)value;
- (id)contentInformationRequest;
- (void)setContentInformationRequest:(id)value;
- (id)dataRequest;
- (void)setDataRequest:(id)value;
- (id)redirect;
- (void)setRedirect:(id)value;
- (id)response;
- (void)setResponse:(id)value;
- (id)requestor;
- (void)setRequestor:(id)value;
- (BOOL)cancelled;
- (void)setCancelled:(BOOL)value;
- (BOOL)finished;
- (void)setFinished:(BOOL)value;
- (NSString *)description;
@end

@interface AVAssetResourceLoadingRequestor : NSObject {
@public
    BOOL _providesExpiredSessionReports;
}
- (id)init;
- (BOOL)providesExpiredSessionReports;
- (void)setProvidesExpiredSessionReports:(BOOL)value;
- (NSString *)description;
@end

@interface AVAssetSegmentReport : NSObject {
@public
    id _segmentType;
    id _trackReports;
}
- (id)init;
- (id)segmentType;
- (void)setSegmentType:(id)value;
- (id)trackReports;
- (void)setTrackReports:(id)value;
- (NSString *)description;
@end

@interface AVAssetSegmentReportSampleInformation : NSObject {
@public
    BOOL _syncSample;
    NSInteger _length;
    NSInteger _offset;
    NSInteger _presentationTimeStamp;
}
- (id)init;
- (BOOL)syncSample;
- (void)setSyncSample:(BOOL)value;
- (NSInteger)length;
- (void)setLength:(NSInteger)value;
- (NSInteger)offset;
- (void)setOffset:(NSInteger)value;
- (NSInteger)presentationTimeStamp;
- (void)setPresentationTimeStamp:(NSInteger)value;
- (NSString *)description;
@end

@interface AVAssetSegmentTrackReport : NSObject {
@public
    id _mediaType;
    id _firstVideoSampleInformation;
    NSInteger _trackID;
    NSInteger _duration;
    NSInteger _earliestPresentationTimeStamp;
}
- (id)init;
- (id)mediaType;
- (void)setMediaType:(id)value;
- (id)firstVideoSampleInformation;
- (void)setFirstVideoSampleInformation:(id)value;
- (NSInteger)trackID;
- (void)setTrackID:(NSInteger)value;
- (NSInteger)duration;
- (void)setDuration:(NSInteger)value;
- (NSInteger)earliestPresentationTimeStamp;
- (void)setEarliestPresentationTimeStamp:(NSInteger)value;
- (NSString *)description;
@end

@interface AVAssetTrackGroup : NSObject {
@public
    id _trackIDs;
}
- (id)init;
- (id)trackIDs;
- (void)setTrackIDs:(id)value;
- (NSString *)description;
@end

@interface AVAssetTrackPlan : NSObject {
@public
    id _mediaType;
    id _segmentConfigurations;
    NSInteger _assemblyTrackID;
}
- (id)init;
- (id)mediaType;
- (void)setMediaType:(id)value;
- (id)segmentConfigurations;
- (void)setSegmentConfigurations:(id)value;
- (NSInteger)assemblyTrackID;
- (void)setAssemblyTrackID:(NSInteger)value;
- (NSString *)description;
@end

@interface AVAssetTrackSegment : NSObject {
@public
    BOOL _empty;
    id _timeMapping;
}
- (id)init;
- (BOOL)empty;
- (void)setEmpty:(BOOL)value;
- (id)timeMapping;
- (void)setTimeMapping:(id)value;
- (NSString *)description;
@end

@interface AVAssetVariant : NSObject {
@public
    id _url;
    id _audioAttributes;
    id _videoAttributes;
    NSInteger _averageBitRate;
    NSInteger _peakBitRate;
}
- (id)init;
- (id)url;
- (void)setUrl:(id)value;
- (id)audioAttributes;
- (void)setAudioAttributes:(id)value;
- (id)videoAttributes;
- (void)setVideoAttributes:(id)value;
- (NSInteger)averageBitRate;
- (void)setAverageBitRate:(NSInteger)value;
- (NSInteger)peakBitRate;
- (void)setPeakBitRate:(NSInteger)value;
- (NSString *)description;
@end

@interface AVAssetVariantAudioAttributes : NSObject {
@public
    id _formatIDs;
    id _renditionSpecificAttributes;
}
- (id)init;
- (id)formatIDs;
- (void)setFormatIDs:(id)value;
- (id)renditionSpecificAttributes;
- (void)setRenditionSpecificAttributes:(id)value;
- (NSString *)description;
@end

@interface AVAssetVariantAudioRenditionSpecificAttributes : NSObject {
@public
    NSInteger _channelCount;
}
- (id)init;
- (NSInteger)channelCount;
- (void)setChannelCount:(NSInteger)value;
- (NSString *)description;
@end

@interface AVAssetVariantQualifier : NSObject {
@public
    id _predicate;
    id _variant;
    id _keyPath;
}
- (id)init;
- (id)initWithPredicate:(id)predicate;
+ (id)assetVariantQualifierWithPredicate:(id)predicate;
- (id)predicate;
- (id)variant;
- (void)setVariant:(id)value;
- (id)keyPath;
- (void)setKeyPath:(id)value;
- (NSString *)description;
@end

@interface AVAssetVariantVideoAttributes : NSObject {
@public
    id _codecTypes;
    id _presentationSize;
    id _videoRange;
    double _nominalFrameRate;
}
- (id)init;
- (id)codecTypes;
- (void)setCodecTypes:(id)value;
- (id)presentationSize;
- (void)setPresentationSize:(id)value;
- (id)videoRange;
- (void)setVideoRange:(id)value;
- (double)nominalFrameRate;
- (void)setNominalFrameRate:(double)value;
- (NSString *)description;
@end

@interface AVAssetWriterInput : NSObject {
@public
    id _mediaType;
    id _outputSettings;
    id _sourceFormatHint;
    id _languageCode;
    id _metadata;
    id _transform;
    BOOL _expectsMediaDataInRealTime;
    BOOL _marksOutputTrackAsEnabled;
    BOOL _readyForMoreMediaData;
    BOOL _finished;
    NSInteger _mediaTimeScale;
    double _preferredVolume;
}
- (id)init;
- (id)initWithMediaType:(id)mediaType;
- (id)mediaType;
- (id)outputSettings;
- (void)setOutputSettings:(id)value;
- (id)sourceFormatHint;
- (void)setSourceFormatHint:(id)value;
- (id)languageCode;
- (void)setLanguageCode:(id)value;
- (id)metadata;
- (void)setMetadata:(id)value;
- (id)transform;
- (void)setTransform:(id)value;
- (BOOL)expectsMediaDataInRealTime;
- (void)setExpectsMediaDataInRealTime:(BOOL)value;
- (BOOL)marksOutputTrackAsEnabled;
- (void)setMarksOutputTrackAsEnabled:(BOOL)value;
- (BOOL)readyForMoreMediaData;
- (void)setReadyForMoreMediaData:(BOOL)value;
- (BOOL)finished;
- (void)setFinished:(BOOL)value;
- (NSInteger)mediaTimeScale;
- (void)setMediaTimeScale:(NSInteger)value;
- (double)preferredVolume;
- (void)setPreferredVolume:(double)value;
- (NSString *)description;
@end

@interface AVAssetWriterInputCaptionAdaptor : NSObject {
@public
    id _assetWriterInput;
    NSInteger _appendedCaptionCount;
}
- (id)init;
- (id)initWithAssetWriterInput:(id)assetWriterInput;
+ (id)assetWriterInputCaptionAdaptorWithAssetWriterInput:(id)assetWriterInput;
- (id)assetWriterInput;
- (NSInteger)appendedCaptionCount;
- (void)setAppendedCaptionCount:(NSInteger)value;
- (NSString *)description;
@end

@interface AVAssetWriterInputMetadataAdaptor : NSObject {
@public
    id _assetWriterInput;
    NSInteger _appendedMetadataGroupCount;
}
- (id)init;
- (id)initWithAssetWriterInput:(id)assetWriterInput;
+ (id)assetWriterInputMetadataAdaptorWithAssetWriterInput:(id)assetWriterInput;
- (id)assetWriterInput;
- (NSInteger)appendedMetadataGroupCount;
- (void)setAppendedMetadataGroupCount:(NSInteger)value;
- (NSString *)description;
@end

@interface AVAssetWriterInputPassDescription : NSObject {
@public
    id _sourceTimeRanges;
}
- (id)init;
- (id)sourceTimeRanges;
- (void)setSourceTimeRanges:(id)value;
- (NSString *)description;
@end

@interface AVAssetWriterInputPixelBufferAdaptor : NSObject {
@public
    id _assetWriterInput;
    id _sourcePixelBufferAttributes;
    id _pixelBufferPool;
    NSInteger _appendedPixelBufferCount;
}
- (id)init;
- (id)initWithAssetWriterInput:(id)assetWriterInput;
- (id)assetWriterInput;
- (id)sourcePixelBufferAttributes;
- (void)setSourcePixelBufferAttributes:(id)value;
- (id)pixelBufferPool;
- (void)setPixelBufferPool:(id)value;
- (NSInteger)appendedPixelBufferCount;
- (void)setAppendedPixelBufferCount:(NSInteger)value;
- (NSString *)description;
@end

@interface AVAssetWriterInputTaggedPixelBufferGroupAdaptor : NSObject {
@public
    id _assetWriterInput;
    id _sourcePixelBufferAttributes;
    NSInteger _appendedTaggedBufferGroupCount;
}
- (id)init;
- (id)initWithAssetWriterInput:(id)assetWriterInput;
- (id)assetWriterInput;
- (id)sourcePixelBufferAttributes;
- (void)setSourcePixelBufferAttributes:(id)value;
- (NSInteger)appendedTaggedBufferGroupCount;
- (void)setAppendedTaggedBufferGroupCount:(NSInteger)value;
- (NSString *)description;
@end

@interface AVAssetWritingPlanner : NSObject {
@public
    id _directoryForTemporaryFiles;
    id _progress;
    NSInteger _executedPlanCount;
}
- (id)init;
- (id)initWithDirectoryForTemporaryFiles:(id)directoryForTemporaryFiles;
- (id)directoryForTemporaryFiles;
- (id)progress;
- (void)setProgress:(id)value;
- (NSInteger)executedPlanCount;
- (void)setExecutedPlanCount:(NSInteger)value;
- (NSString *)description;
@end

@interface AVAssetWritingPlannerProgress : NSObject {
@public
    double _overallProgress;
    double _trackProgress;
}
- (id)init;
- (double)overallProgress;
- (void)setOverallProgress:(double)value;
- (double)trackProgress;
- (void)setTrackProgress:(double)value;
- (NSString *)description;
@end

@interface AVAsynchronousCIImageFilteringRequest : NSObject {
@public
    NSInteger _compositionTime;
    double _renderWidth;
    double _renderHeight;
    id _sourceImage;
    id _finishedImage;
    id _error;
}
- (id)init;
- (NSInteger)compositionTime;
- (void)setCompositionTime:(NSInteger)value;
- (double)renderWidth;
- (void)setRenderWidth:(double)value;
- (double)renderHeight;
- (void)setRenderHeight:(double)value;
- (id)sourceImage;
- (void)setSourceImage:(id)value;
- (id)finishedImage;
- (void)setFinishedImage:(id)value;
- (id)error;
- (void)setError:(id)value;
- (NSString *)description;
@end

@interface AVAsynchronousVideoCompositionRequest : NSObject {
@public
    NSInteger _compositionTime;
    id _renderContext;
    id _videoCompositionInstruction;
    id _sourceTrackIDs;
    id _finishedPixelBuffer;
    id _error;
    BOOL _cancelled;
}
- (id)init;
- (NSInteger)compositionTime;
- (void)setCompositionTime:(NSInteger)value;
- (id)renderContext;
- (void)setRenderContext:(id)value;
- (id)videoCompositionInstruction;
- (void)setVideoCompositionInstruction:(id)value;
- (id)sourceTrackIDs;
- (void)setSourceTrackIDs:(id)value;
- (id)finishedPixelBuffer;
- (void)setFinishedPixelBuffer:(id)value;
- (id)error;
- (void)setError:(id)value;
- (BOOL)cancelled;
- (void)setCancelled:(BOOL)value;
- (NSString *)description;
@end

@interface AVAudioMix : NSObject {
@public
    id _inputParameters;
}
- (id)init;
- (id)inputParameters;
- (void)setInputParameters:(id)value;
- (NSString *)description;
@end

@interface AVAudioMixInputParameters : NSObject {
@public
    id _audioTapProcessor;
    id _audioTimePitchAlgorithm;
    NSInteger _trackID;
    double _volumeRampStart;
    double _volumeRampEnd;
}
- (id)init;
- (id)audioTapProcessor;
- (void)setAudioTapProcessor:(id)value;
- (id)audioTimePitchAlgorithm;
- (void)setAudioTimePitchAlgorithm:(id)value;
- (NSInteger)trackID;
- (void)setTrackID:(NSInteger)value;
- (double)volumeRampStart;
- (void)setVolumeRampStart:(double)value;
- (double)volumeRampEnd;
- (void)setVolumeRampEnd:(double)value;
- (NSString *)description;
@end

@interface AVCameraCalibrationData : NSObject {
@public
    id _intrinsicMatrix;
    id _extrinsicMatrix;
    id _lensDistortionLookupTable;
    id _inverseLensDistortionLookupTable;
    id _lensDistortionCenter;
    id _intrinsicMatrixReferenceDimensions;
    double _pixelSize;
}
- (id)init;
- (id)intrinsicMatrix;
- (void)setIntrinsicMatrix:(id)value;
- (id)extrinsicMatrix;
- (void)setExtrinsicMatrix:(id)value;
- (id)lensDistortionLookupTable;
- (void)setLensDistortionLookupTable:(id)value;
- (id)inverseLensDistortionLookupTable;
- (void)setInverseLensDistortionLookupTable:(id)value;
- (id)lensDistortionCenter;
- (void)setLensDistortionCenter:(id)value;
- (id)intrinsicMatrixReferenceDimensions;
- (void)setIntrinsicMatrixReferenceDimensions:(id)value;
- (double)pixelSize;
- (void)setPixelSize:(double)value;
- (NSString *)description;
@end

@interface AVCaption : NSObject {
@public
    id _text;
    id _timeRange;
    id _region;
    id _animation;
    NSInteger _textAlignment;
}
- (id)init;
- (id)initWithText:(id)text;
- (id)text;
- (id)timeRange;
- (void)setTimeRange:(id)value;
- (id)region;
- (void)setRegion:(id)value;
- (id)animation;
- (void)setAnimation:(id)value;
- (NSInteger)textAlignment;
- (void)setTextAlignment:(NSInteger)value;
- (NSString *)description;
@end

@interface AVCaptionConversionAdjustment : NSObject {
@public
    NSInteger _adjustmentType;
}
- (id)init;
- (NSInteger)adjustmentType;
- (void)setAdjustmentType:(NSInteger)value;
- (NSString *)description;
@end

@interface AVCaptionConversionValidator : NSObject {
@public
    id _captions;
    id _timeRange;
    id _conversionSettings;
    id _warnings;
    NSInteger _status;
    BOOL _validating;
}
- (id)init;
- (id)initWithCaptions:(id)captions;
- (id)captions;
- (id)timeRange;
- (void)setTimeRange:(id)value;
- (id)conversionSettings;
- (void)setConversionSettings:(id)value;
- (id)warnings;
- (void)setWarnings:(id)value;
- (NSInteger)status;
- (void)setStatus:(NSInteger)value;
- (BOOL)validating;
- (void)setValidating:(BOOL)value;
- (NSString *)description;
@end

@interface AVCaptionConversionWarning : NSObject {
@public
    id _adjustment;
    id _rangeOfCaptions;
    NSInteger _warningType;
}
- (id)init;
- (id)adjustment;
- (void)setAdjustment:(id)value;
- (id)rangeOfCaptions;
- (void)setRangeOfCaptions:(id)value;
- (NSInteger)warningType;
- (void)setWarningType:(NSInteger)value;
- (NSString *)description;
@end

@interface AVCaptionFormatConformer : NSObject {
@public
    id _conversionSettings;
    id _conformedCaption;
    BOOL _conformsCaptionsToTimeRange;
}
- (id)init;
- (id)initWithConversionSettings:(id)conversionSettings;
- (id)conversionSettings;
- (id)conformedCaption;
- (void)setConformedCaption:(id)value;
- (BOOL)conformsCaptionsToTimeRange;
- (void)setConformsCaptionsToTimeRange:(BOOL)value;
- (NSString *)description;
@end

@interface AVCaptionGroup : NSObject {
@public
    id _captions;
    id _timeRange;
}
- (id)init;
- (id)initWithCaptions:(id)captions;
- (id)captions;
- (id)timeRange;
- (void)setTimeRange:(id)value;
- (NSString *)description;
@end

@interface AVCaptionGrouper : NSObject {
@public
    NSInteger _addedCaptionCount;
    BOOL _flushed;
}
- (id)init;
- (NSInteger)addedCaptionCount;
- (void)setAddedCaptionCount:(NSInteger)value;
- (BOOL)flushed;
- (void)setFlushed:(BOOL)value;
- (NSString *)description;
@end

@interface AVCaptionRegion : NSObject {
@public
    id _identifier;
    id _origin;
    id _size;
    NSInteger _displayAlignment;
    NSInteger _scroll;
    NSInteger _writingMode;
}
- (id)init;
- (id)identifier;
- (void)setIdentifier:(id)value;
- (id)origin;
- (void)setOrigin:(id)value;
- (id)size;
- (void)setSize:(id)value;
- (NSInteger)displayAlignment;
- (void)setDisplayAlignment:(NSInteger)value;
- (NSInteger)scroll;
- (void)setScroll:(NSInteger)value;
- (NSInteger)writingMode;
- (void)setWritingMode:(NSInteger)value;
- (NSString *)description;
@end

@interface AVCaptionRenderer : NSObject {
@public
    id _captions;
    id _bounds;
    NSInteger _renderedSceneCount;
}
- (id)init;
- (id)captions;
- (void)setCaptions:(id)value;
- (id)bounds;
- (void)setBounds:(id)value;
- (NSInteger)renderedSceneCount;
- (void)setRenderedSceneCount:(NSInteger)value;
- (NSString *)description;
@end

@interface AVCaptureAncillaryDataEncoder : NSObject {
@public
    id _currentUserDefinedAncillaryData;
    BOOL _enabled;
    NSInteger _userDefinedAncillaryDataSizeRemaining;
}
- (id)init;
- (id)currentUserDefinedAncillaryData;
- (void)setCurrentUserDefinedAncillaryData:(id)value;
- (BOOL)enabled;
- (void)setEnabled:(BOOL)value;
- (NSInteger)userDefinedAncillaryDataSizeRemaining;
- (void)setUserDefinedAncillaryDataSizeRemaining:(NSInteger)value;
- (NSString *)description;
@end

@interface AVCaptureAudioChannel : NSObject {
@public
    BOOL _enabled;
    double _volume;
    double _averagePowerLevel;
    double _peakHoldLevel;
}
- (id)init;
- (BOOL)enabled;
- (void)setEnabled:(BOOL)value;
- (double)volume;
- (void)setVolume:(double)value;
- (double)averagePowerLevel;
- (void)setAveragePowerLevel:(double)value;
- (double)peakHoldLevel;
- (void)setPeakHoldLevel:(double)value;
- (NSString *)description;
@end

@interface AVCaptureBracketedStillImageSettings : NSObject {
@public
    NSInteger _bracketedImageCount;
    BOOL _enabled;
    double _lensPosition;
}
- (id)init;
- (NSInteger)bracketedImageCount;
- (void)setBracketedImageCount:(NSInteger)value;
- (BOOL)enabled;
- (void)setEnabled:(BOOL)value;
- (double)lensPosition;
- (void)setLensPosition:(double)value;
- (NSString *)description;
@end

@interface AVCaptureConnection : NSObject {
@public
    BOOL _enabled;
    BOOL _active;
    NSInteger _videoOrientation;
    BOOL _automaticallyAdjustsVideoMirroring;
}
- (id)init;
- (BOOL)enabled;
- (void)setEnabled:(BOOL)value;
- (BOOL)active;
- (void)setActive:(BOOL)value;
- (NSInteger)videoOrientation;
- (void)setVideoOrientation:(NSInteger)value;
- (BOOL)automaticallyAdjustsVideoMirroring;
- (void)setAutomaticallyAdjustsVideoMirroring:(BOOL)value;
- (NSString *)description;
@end

@interface AVCaptureControl : NSObject {
@public
    BOOL _enabled;
    double _controlValue;
    NSInteger _stepCount;
}
- (id)init;
- (BOOL)enabled;
- (void)setEnabled:(BOOL)value;
- (double)controlValue;
- (void)setControlValue:(double)value;
- (NSInteger)stepCount;
- (void)setStepCount:(NSInteger)value;
- (NSString *)description;
@end

@interface AVCaptureDataOutputSynchronizer : NSObject {
@public
    id _dataOutputs;
    id _delegate;
    id _delegateCallbackQueue;
}
- (id)init;
- (id)dataOutputs;
- (void)setDataOutputs:(id)value;
- (id)delegate;
- (void)setDelegate:(id)value;
- (id)delegateCallbackQueue;
- (void)setDelegateCallbackQueue:(id)value;
- (NSString *)description;
@end

@interface AVCaptureDeskViewApplication : NSObject {
@public
    BOOL _presented;
    id _launchConfiguration;
    NSInteger _presentCount;
}
- (id)init;
- (BOOL)presented;
- (void)setPresented:(BOOL)value;
- (id)launchConfiguration;
- (void)setLaunchConfiguration:(id)value;
- (NSInteger)presentCount;
- (void)setPresentCount:(NSInteger)value;
- (NSString *)description;
@end

@interface AVCaptureDeskViewApplicationLaunchConfiguration : NSObject {
@public
    id _mainWindowFrame;
    BOOL _requiresSetUpModeCompletion;
    NSInteger _launchCount;
}
- (id)init;
- (id)mainWindowFrame;
- (void)setMainWindowFrame:(id)value;
- (BOOL)requiresSetUpModeCompletion;
- (void)setRequiresSetUpModeCompletion:(BOOL)value;
- (NSInteger)launchCount;
- (void)setLaunchCount:(NSInteger)value;
- (NSString *)description;
@end

@interface AVCaptureDevice : NSObject {
@public
    BOOL _connected;
    NSInteger _position;
    id _localizedName;
}
- (id)init;
- (BOOL)connected;
- (void)setConnected:(BOOL)value;
- (NSInteger)position;
- (void)setPosition:(NSInteger)value;
- (id)localizedName;
- (void)setLocalizedName:(id)value;
- (NSString *)description;
@end

@interface AVCaptureDeviceDiscoverySession : NSObject {
@public
    id _devices;
    id _supportedMultiCamDeviceSets;
    NSInteger _discoveryCount;
}
- (id)init;
- (id)devices;
- (void)setDevices:(id)value;
- (id)supportedMultiCamDeviceSets;
- (void)setSupportedMultiCamDeviceSets:(id)value;
- (NSInteger)discoveryCount;
- (void)setDiscoveryCount:(NSInteger)value;
- (NSString *)description;
@end

@interface AVCaptureDeviceFormat : NSObject {
@public
    BOOL _multiCamSupported;
    NSInteger _autoFocusSystem;
    id _mediaType;
}
- (id)init;
- (BOOL)multiCamSupported;
- (void)setMultiCamSupported:(BOOL)value;
- (NSInteger)autoFocusSystem;
- (void)setAutoFocusSystem:(NSInteger)value;
- (id)mediaType;
- (void)setMediaType:(id)value;
- (NSString *)description;
@end

@interface AVCaptureDeviceInputSource : NSObject {
@public
    BOOL _enabled;
    id _inputSourceID;
    id _localizedName;
}
- (id)init;
- (BOOL)enabled;
- (void)setEnabled:(BOOL)value;
- (id)inputSourceID;
- (void)setInputSourceID:(id)value;
- (id)localizedName;
- (void)setLocalizedName:(id)value;
- (NSString *)description;
@end

@interface AVCaptureExternalDisplayConfiguration : NSObject {
@public
    BOOL _bypassColorSpaceConversion;
    BOOL _shouldMatchFrameRate;
    id _preferredResolution;
}
- (id)init;
- (BOOL)bypassColorSpaceConversion;
- (void)setBypassColorSpaceConversion:(BOOL)value;
- (BOOL)shouldMatchFrameRate;
- (void)setShouldMatchFrameRate:(BOOL)value;
- (id)preferredResolution;
- (void)setPreferredResolution:(id)value;
- (NSString *)description;
@end

@interface AVCaptureExternalDisplayConfigurator : NSObject {
@public
    BOOL _active;
    id _device;
    id _previewLayer;
}
- (id)init;
- (BOOL)active;
- (void)setActive:(BOOL)value;
- (id)device;
- (void)setDevice:(id)value;
- (id)previewLayer;
- (void)setPreviewLayer:(id)value;
- (NSString *)description;
@end

@interface AVCaptureFraming : NSObject {
@public
    BOOL _enabled;
    id _aspectRatio;
    NSInteger _zoomFactor;
}
- (id)init;
- (BOOL)enabled;
- (void)setEnabled:(BOOL)value;
- (id)aspectRatio;
- (void)setAspectRatio:(id)value;
- (NSInteger)zoomFactor;
- (void)setZoomFactor:(NSInteger)value;
- (NSString *)description;
@end

@interface AVCaptureInput : NSObject {
@public
    BOOL _enabled;
    id _ports;
    NSInteger _portCount;
}
- (id)init;
- (BOOL)enabled;
- (void)setEnabled:(BOOL)value;
- (id)ports;
- (void)setPorts:(id)value;
- (NSInteger)portCount;
- (void)setPortCount:(NSInteger)value;
- (NSString *)description;
@end

@interface AVCaptureInputPort : NSObject {
@public
    BOOL _enabled;
    id _mediaType;
    id _formatDescription;
}
- (id)init;
- (BOOL)enabled;
- (void)setEnabled:(BOOL)value;
- (id)mediaType;
- (void)setMediaType:(id)value;
- (id)formatDescription;
- (void)setFormatDescription:(id)value;
- (NSString *)description;
@end

@interface AVCaptureOutput : NSObject {
@public
    BOOL _deferredStartEnabled;
    id _connections;
    NSInteger _connectionCount;
}
- (id)init;
- (BOOL)isDeferredStartEnabled;
- (void)setDeferredStartEnabled:(BOOL)value;
- (id)connections;
- (void)setConnections:(id)value;
- (NSInteger)connectionCount;
- (void)setConnectionCount:(NSInteger)value;
- (NSString *)description;
@end

@interface AVCapturePhoto : NSObject {
@public
    BOOL _constantColorFallbackPhoto;
    id _depthData;
    id _cameraCalibrationData;
}
- (id)init;
- (BOOL)isConstantColorFallbackPhoto;
- (void)setConstantColorFallbackPhoto:(BOOL)value;
- (id)depthData;
- (void)setDepthData:(id)value;
- (id)cameraCalibrationData;
- (void)setCameraCalibrationData:(id)value;
- (NSString *)description;
@end

@interface AVCapturePhotoOutputReadinessCoordinator : NSObject {
@public
    BOOL _tracking;
    id _delegate;
    NSInteger _captureReadiness;
}
- (id)init;
- (BOOL)tracking;
- (void)setTracking:(BOOL)value;
- (id)delegate;
- (void)setDelegate:(id)value;
- (NSInteger)captureReadiness;
- (void)setCaptureReadiness:(NSInteger)value;
- (NSString *)description;
@end

@interface AVCapturePhotoSettings : NSObject {
@public
    BOOL _depthDataDeliveryEnabled;
    BOOL _cameraCalibrationDataDeliveryEnabled;
    id _embeddedThumbnailPhotoFormat;
}
- (id)init;
- (BOOL)depthDataDeliveryEnabled;
- (void)setDepthDataDeliveryEnabled:(BOOL)value;
- (BOOL)cameraCalibrationDataDeliveryEnabled;
- (void)setCameraCalibrationDataDeliveryEnabled:(BOOL)value;
- (id)embeddedThumbnailPhotoFormat;
- (void)setEmbeddedThumbnailPhotoFormat:(id)value;
- (NSString *)description;
@end

@interface AVCaptureReactionEffectState : NSObject {
@public
    id _reactionType;
    NSInteger _startTime;
    NSInteger _endTime;
}
- (id)init;
- (id)reactionType;
- (void)setReactionType:(id)value;
- (NSInteger)startTime;
- (void)setStartTime:(NSInteger)value;
- (NSInteger)endTime;
- (void)setEndTime:(NSInteger)value;
- (NSString *)description;
@end

@interface AVCaptureResolvedPhotoSettings : NSObject {
@public
    BOOL _flashEnabled;
    NSInteger _expectedPhotoCount;
    NSInteger _uniqueID;
}
- (id)init;
- (BOOL)flashEnabled;
- (void)setFlashEnabled:(BOOL)value;
- (NSInteger)expectedPhotoCount;
- (void)setExpectedPhotoCount:(NSInteger)value;
- (NSInteger)uniqueID;
- (void)setUniqueID:(NSInteger)value;
- (NSString *)description;
@end

@interface AVCaptureSession : NSObject {
@public
    BOOL _automaticallyConfiguresApplicationAudioSession;
    id _sessionPreset;
    id _connections;
}
- (id)init;
- (BOOL)automaticallyConfiguresApplicationAudioSession;
- (void)setAutomaticallyConfiguresApplicationAudioSession:(BOOL)value;
- (id)sessionPreset;
- (void)setSessionPreset:(id)value;
- (id)connections;
- (void)setConnections:(id)value;
- (NSString *)description;
@end

@interface AVCaptureSmartFramingMonitor : NSObject {
@public
    BOOL _monitoring;
    id _enabledFramings;
    id _recommendedFraming;
}
- (id)init;
- (BOOL)monitoring;
- (void)setMonitoring:(BOOL)value;
- (id)enabledFramings;
- (void)setEnabledFramings:(id)value;
- (id)recommendedFraming;
- (void)setRecommendedFraming:(id)value;
- (NSString *)description;
@end

@interface AVCaptureSpatialAudioMetadataSampleGenerator : NSObject {
@public
    id _timedMetadataSampleBufferFormatDescription;
    NSInteger _sampleCount;
    NSInteger _resetCount;
}
- (id)init;
- (id)timedMetadataSampleBufferFormatDescription;
- (void)setTimedMetadataSampleBufferFormatDescription:(id)value;
- (NSInteger)sampleCount;
- (void)setSampleCount:(NSInteger)value;
- (NSInteger)resetCount;
- (void)setResetCount:(NSInteger)value;
- (NSString *)description;
@end

@interface AVCaptureSynchronizedData : NSObject {
@public
    NSInteger _timestamp;
    id _captureOutput;
    BOOL _dropped;
}
- (id)init;
- (NSInteger)timestamp;
- (void)setTimestamp:(NSInteger)value;
- (id)captureOutput;
- (void)setCaptureOutput:(id)value;
- (BOOL)dropped;
- (void)setDropped:(BOOL)value;
- (NSString *)description;
@end

@interface AVCaptureSynchronizedDataCollection : NSObject {
@public
    NSInteger _count;
    id _items;
    id _synchronizedData;
}
- (id)init;
- (NSInteger)count;
- (void)setCount:(NSInteger)value;
- (id)items;
- (void)setItems:(id)value;
- (id)synchronizedData;
- (void)setSynchronizedData:(id)value;
- (NSString *)description;
@end

@interface AVCaptureSystemPressureState : NSObject {
@public
    NSInteger _level;
    id _factors;
    BOOL _throttled;
}
- (id)init;
- (NSInteger)level;
- (void)setLevel:(NSInteger)value;
- (id)factors;
- (void)setFactors:(id)value;
- (BOOL)throttled;
- (void)setThrottled:(BOOL)value;
- (NSString *)description;
@end

@interface AVCaptureTimecodeGenerator : NSObject {
@public
    id _timecode;
    id _delegate;
    BOOL _generating;
}
- (id)init;
- (id)timecode;
- (void)setTimecode:(id)value;
- (id)delegate;
- (void)setDelegate:(id)value;
- (BOOL)generating;
- (void)setGenerating:(BOOL)value;
- (NSString *)description;
@end

@interface AVCompositionTrackFormatDescriptionReplacement : NSObject {
@public
    NSInteger _sourceTrackID;
    id _formatDescription;
    BOOL _enabled;
}
- (id)init;
- (NSInteger)sourceTrackID;
- (void)setSourceTrackID:(NSInteger)value;
- (id)formatDescription;
- (void)setFormatDescription:(id)value;
- (BOOL)enabled;
- (void)setEnabled:(BOOL)value;
- (NSString *)description;
@end

@interface AVContentKey : NSObject {
@public
    id _identifier;
    id _keyData;
    BOOL _persistent;
}
- (id)init;
- (id)identifier;
- (void)setIdentifier:(id)value;
- (id)keyData;
- (void)setKeyData:(id)value;
- (BOOL)persistent;
- (void)setPersistent:(BOOL)value;
- (NSString *)description;
@end

@interface AVContentKeyRequest : NSObject {
@public
    id _identifier;
    id _requestData;
    BOOL _renewing;
}
- (id)init;
- (id)identifier;
- (void)setIdentifier:(id)value;
- (id)requestData;
- (void)setRequestData:(id)value;
- (BOOL)renewing;
- (void)setRenewing:(BOOL)value;
- (NSString *)description;
@end

@interface AVContentKeyResponse : NSObject {
@public
    id _responseData;
    id _renewalDate;
    BOOL _persistent;
}
- (id)init;
- (id)responseData;
- (void)setResponseData:(id)value;
- (id)renewalDate;
- (void)setRenewalDate:(id)value;
- (BOOL)persistent;
- (void)setPersistent:(BOOL)value;
- (NSString *)description;
@end

@interface AVContentKeySession : NSObject {
@public
    id _identifier;
    id _delegate;
    BOOL _active;
}
- (id)init;
- (id)identifier;
- (void)setIdentifier:(id)value;
- (id)delegate;
- (void)setDelegate:(id)value;
- (BOOL)active;
- (void)setActive:(BOOL)value;
- (NSString *)description;
@end

@interface AVContentKeySpecifier : NSObject {
@public
    id _identifier;
    NSInteger _keySystem;
    BOOL _persistent;
}
- (id)init;
- (id)identifier;
- (void)setIdentifier:(id)value;
- (NSInteger)keySystem;
- (void)setKeySystem:(NSInteger)value;
- (BOOL)persistent;
- (void)setPersistent:(BOOL)value;
- (NSString *)description;
@end

@interface AVContinuityDevice : NSObject {
@public
    id _connectionID;
    BOOL _isConnected;
    id _videoDevices;
}
- (id)init;
- (id)connectionID;
- (void)setConnectionID:(id)value;
- (BOOL)isConnected;
- (void)setIsConnected:(BOOL)value;
- (id)videoDevices;
- (void)setVideoDevices:(id)value;
- (NSString *)description;
@end

@interface AVCoordinatedPlaybackParticipant : NSObject {
@public
    id _identifier;
    BOOL _readyToPlay;
    id _suspensionReasons;
}
- (id)init;
- (id)identifier;
- (void)setIdentifier:(id)value;
- (BOOL)readyToPlay;
- (void)setReadyToPlay:(BOOL)value;
- (id)suspensionReasons;
- (void)setSuspensionReasons:(id)value;
- (NSString *)description;
@end

@interface AVCoordinatedPlaybackSuspension : NSObject {
@public
    id _beginDate;
    BOOL _ended;
    id _reason;
}
- (id)init;
- (id)beginDate;
- (void)setBeginDate:(id)value;
- (BOOL)ended;
- (void)setEnded:(BOOL)value;
- (id)reason;
- (void)setReason:(id)value;
- (NSString *)description;
@end

@interface AVCustomMediaSelectionScheme : NSObject {
@public
    id _availableLanguages;
    BOOL _shouldOfferLanguageSelection;
    id _selectors;
}
- (id)init;
- (id)availableLanguages;
- (void)setAvailableLanguages:(id)value;
- (BOOL)shouldOfferLanguageSelection;
- (void)setShouldOfferLanguageSelection:(BOOL)value;
- (id)selectors;
- (void)setSelectors:(id)value;
- (NSString *)description;
@end

@interface AVDelegatingPlaybackCoordinatorPlaybackControlCommand : NSObject {
@public
    id _expectedCurrentItemIdentifier;
    id _originator;
}
- (id)init;
- (id)expectedCurrentItemIdentifier;
- (void)setExpectedCurrentItemIdentifier:(id)value;
- (id)originator;
- (void)setOriginator:(id)value;
- (NSString *)description;
@end

@interface AVDepthData : NSObject {
@public
    id _availableDepthDataTypes;
    BOOL _depthDataFiltered;
    id _cameraCalibrationData;
}
- (id)init;
- (id)availableDepthDataTypes;
- (void)setAvailableDepthDataTypes:(id)value;
- (BOOL)isDepthDataFiltered;
- (void)setDepthDataFiltered:(BOOL)value;
- (id)cameraCalibrationData;
- (void)setCameraCalibrationData:(id)value;
- (NSString *)description;
@end


@interface AVDisplayCriteria : NSObject {
@public
    double _refreshRate;
    id _formatDescription;
}
- (id)init;
- (double)refreshRate;
- (void)setRefreshRate:(double)value;
- (id)formatDescription;
- (void)setFormatDescription:(id)value;
- (NSString *)description;
@end

@interface AVExternalStorageDevice : NSObject {
@public
    id _displayName;
    BOOL _connected;
    id _uuid;
}
- (id)init;
- (id)displayName;
- (void)setDisplayName:(id)value;
- (BOOL)isConnected;
- (void)setConnected:(BOOL)value;
- (id)uuid;
- (void)setUuid:(id)value;
- (NSString *)description;
@end

@interface AVExternalStorageDeviceDiscoverySession : NSObject {
@public
    id _externalStorageDevices;
    BOOL _supported;
    id _shared;
}
- (id)init;
- (id)externalStorageDevices;
- (void)setExternalStorageDevices:(id)value;
- (BOOL)isSupported;
- (void)setSupported:(BOOL)value;
- (id)shared;
- (void)setShared:(id)value;
- (NSString *)description;
@end

@interface AVExternalSyncDevice : NSObject {
@public
    id _uuid;
    NSInteger _vendorID;
    NSInteger _status;
}
- (id)init;
- (id)uuid;
- (void)setUuid:(id)value;
- (NSInteger)vendorID;
- (void)setVendorID:(NSInteger)value;
- (NSInteger)status;
- (void)setStatus:(NSInteger)value;
- (NSString *)description;
@end

@interface AVFragmentedAssetMinder : NSObject {
@public
    id _assets;
    double _mindingInterval;
}
- (id)init;
- (id)assets;
- (void)setAssets:(id)value;
- (double)mindingInterval;
- (void)setMindingInterval:(double)value;
- (NSString *)description;
@end

@interface AVFrameRateRange : NSObject {
@public
    double _minFrameRate;
    double _maxFrameRate;
}
- (id)init;
- (double)minFrameRate;
- (void)setMinFrameRate:(double)value;
- (double)maxFrameRate;
- (void)setMaxFrameRate:(double)value;
- (NSString *)description;
@end

@interface AVMediaDataStorage : NSObject {
@public
    id _url;
    id _options;
}
- (id)init;
- (id)url;
- (void)setUrl:(id)value;
- (id)options;
- (void)setOptions:(id)value;
- (NSString *)description;
@end

@interface AVMediaExtensionProperties : NSObject {
@public
    id _containingBundleName;
    id _containingBundleURL;
    id _extensionIdentifier;
    id _extensionName;
    id _extensionURL;
}
- (id)init;
- (id)containingBundleName;
- (void)setContainingBundleName:(id)value;
- (id)containingBundleURL;
- (void)setContainingBundleURL:(id)value;
- (id)extensionIdentifier;
- (void)setExtensionIdentifier:(id)value;
- (id)extensionName;
- (void)setExtensionName:(id)value;
- (id)extensionURL;
- (void)setExtensionURL:(id)value;
- (NSString *)description;
@end

@interface AVMediaPresentationSelector : NSObject {
@public
    id _identifier;
    id _settings;
    id _displayName;
}
- (id)init;
- (id)identifier;
- (void)setIdentifier:(id)value;
- (id)settings;
- (void)setSettings:(id)value;
- (void)setDisplayName:(id)value;
- (id)displayNameForLocaleIdentifier:(id)value;
- (NSString *)description;
@end

@interface AVMediaPresentationSetting : NSObject {
@public
    id _mediaCharacteristic;
    id _displayName;
}
- (id)init;
- (id)mediaCharacteristic;
- (void)setMediaCharacteristic:(id)value;
- (void)setDisplayName:(id)value;
- (id)displayNameForLocaleIdentifier:(id)value;
- (NSString *)description;
@end


@interface AVMediaSelection : NSObject {
@public
    id _asset;
    id _selectedMediaOption;
}
- (id)init;
- (id)asset;
- (void)setAsset:(id)value;
- (void)setSelectedMediaOption:(id)value;
- (id)selectedMediaOptionIn:(id)value;
- (NSString *)description;
@end

@interface AVMediaSelectionGroup : NSObject {
@public
    id _options;
    id _defaultOption;
    BOOL _allowsEmptySelection;
}
- (id)init;
- (id)options;
- (void)setOptions:(id)value;
- (id)defaultOption;
- (void)setDefaultOption:(id)value;
- (BOOL)allowsEmptySelection;
- (void)setAllowsEmptySelection:(BOOL)value;
- (NSString *)description;
@end

@interface AVMediaSelectionOption : NSObject {
@public
    id _displayName;
    id _mediaType;
    BOOL _playable;
}
- (id)init;
- (id)displayName;
- (void)setDisplayName:(id)value;
- (id)mediaType;
- (void)setMediaType:(id)value;
- (BOOL)playable;
- (void)setPlayable:(BOOL)value;
- (NSString *)description;
@end

@interface AVMetadataGroup : NSObject {
@public
    id _classifyingLabel;
    id _items;
    id _uniqueID;
}
- (id)init;
- (id)classifyingLabel;
- (void)setClassifyingLabel:(id)value;
- (id)items;
- (void)setItems:(id)value;
- (id)uniqueID;
- (void)setUniqueID:(id)value;
- (NSString *)description;
@end

@interface AVMetadataItem : NSObject {
@public
    id _identifier;
    id _keySpace;
    id _value;
}
- (id)init;
- (id)identifier;
- (void)setIdentifier:(id)value;
- (id)keySpace;
- (void)setKeySpace:(id)value;
- (id)value;
- (void)setValue:(id)value;
- (NSString *)description;
@end

@interface AVMetadataItemFilter : NSObject {
@public
    BOOL _forSharing;
}
- (id)init;
- (BOOL)forSharing;
- (void)setForSharing:(BOOL)value;
- (NSString *)description;
@end

@interface AVMetadataItemValueRequest : NSObject {
@public
    id _metadataItem;
    id _value;
    id _error;
}
- (id)init;
- (id)metadataItem;
- (void)setMetadataItem:(id)value;
- (id)value;
- (void)setValue:(id)value;
- (id)error;
- (void)setError:(id)value;
- (NSString *)description;
@end

@interface AVMetadataObject : NSObject {
@public
    id _type;
    id _duration;
    id _time;
}
- (id)init;
- (id)type;
- (void)setType:(id)value;
- (id)duration;
- (void)setDuration:(id)value;
- (id)time;
- (void)setTime:(id)value;
- (NSString *)description;
@end

@interface AVMetricEvent : NSObject {
@public
    id _date;
    id _mediaTime;
    id _sessionID;
}
- (id)init;
- (id)date;
- (void)setDate:(id)value;
- (id)mediaTime;
- (void)setMediaTime:(id)value;
- (id)sessionID;
- (void)setSessionID:(id)value;
- (NSString *)description;
@end

@interface AVMetricEventStream : NSObject {
@public
    id _publisher;
    id _subscriber;
    id _queue;
}
- (id)init;
- (id)publisher;
- (void)setPublisher:(id)value;
- (id)subscriber;
- (void)setSubscriber:(id)value;
- (id)queue;
- (void)setQueue:(id)value;
- (NSString *)description;
@end

@interface AVMetricMediaRendition : NSObject {
@public
    id _stableID;
    id _url;
}
- (id)init;
- (id)stableID;
- (void)setStableID:(id)value;
- (id)url;
- (void)setUrl:(id)value;
- (NSString *)description;
@end

@interface AVOutputSettingsAssistant : NSObject {
@public
    id _preset;
    id _audioSettings;
    id _videoSettings;
}
- (id)init;
- (id)preset;
- (void)setPreset:(id)value;
- (id)audioSettings;
- (void)setAudioSettings:(id)value;
- (id)videoSettings;
- (void)setVideoSettings:(id)value;
- (NSString *)description;
@end

@interface AVPlannedSegmentConfiguration : NSObject {
@public
    id _duration;
    id _outputSettings;
}
- (id)init;
- (id)duration;
- (void)setDuration:(id)value;
- (id)outputSettings;
- (void)setOutputSettings:(id)value;
- (NSString *)description;
@end

@interface AVPlannedSegmentWritingRequest : NSObject {
@public
    id _outputURL;
    id _progress;
    id _assemblyTrackID;
}
- (id)init;
- (id)outputURL;
- (void)setOutputURL:(id)value;
- (id)progress;
- (void)setProgress:(id)value;
- (id)assemblyTrackID;
- (void)setAssemblyTrackID:(id)value;
- (NSString *)description;
@end

@interface AVPlaybackCoordinationMedium : NSObject {
@public
    id _identifier;
    id _participants;
}
- (id)init;
- (id)identifier;
- (void)setIdentifier:(id)value;
- (id)participants;
- (void)setParticipants:(id)value;
- (NSString *)description;
@end

@interface AVPlaybackCoordinator : NSObject {
@public
    id _delegate;
    id _participants;
    id _identifier;
}
- (id)init;
- (id)delegate;
- (void)setDelegate:(id)value;
- (id)participants;
- (void)setParticipants:(id)value;
- (id)identifier;
- (void)setIdentifier:(id)value;
- (NSString *)description;
@end

@interface AVPlayerInterstitialEvent : NSObject {
@public
    id _primaryItem;
    id _identifier;
    id _templateItems;
}
- (id)init;
- (id)primaryItem;
- (void)setPrimaryItem:(id)value;
- (id)identifier;
- (void)setIdentifier:(id)value;
- (id)templateItems;
- (void)setTemplateItems:(id)value;
- (NSString *)description;
@end

@interface AVPlayerInterstitialEventMonitor : NSObject {
@public
    id _primaryPlayer;
    id _interstitialPlayer;
    id _currentEvent;
}
- (id)init;
- (id)primaryPlayer;
- (void)setPrimaryPlayer:(id)value;
- (id)interstitialPlayer;
- (void)setInterstitialPlayer:(id)value;
- (id)currentEvent;
- (void)setCurrentEvent:(id)value;
- (NSString *)description;
@end

@interface AVPlayerItemAccessLog : NSObject {
@public
    id _events;
    id _extendedLogData;
    id _extendedLogDataStringEncoding;
}
- (id)init;
- (id)events;
- (void)setEvents:(id)value;
- (id)extendedLogData;
- (void)setExtendedLogData:(id)value;
- (id)extendedLogDataStringEncoding;
- (void)setExtendedLogDataStringEncoding:(id)value;
- (NSString *)description;
@end

@interface AVPlayerItemAccessLogEvent : NSObject {
@public
    id _URI;
    id _playbackSessionID;
    id _serverAddress;
}
- (id)init;
- (id)URI;
- (void)setURI:(id)value;
- (id)playbackSessionID;
- (void)setPlaybackSessionID:(id)value;
- (id)serverAddress;
- (void)setServerAddress:(id)value;
- (NSString *)description;
@end


@interface AVPlayerItemErrorLog : NSObject {
@public
    id _events;
    id _extendedLogData;
    id _extendedLogDataStringEncoding;
}
- (id)init;
- (id)events;
- (void)setEvents:(id)value;
- (id)extendedLogData;
- (void)setExtendedLogData:(id)value;
- (id)extendedLogDataStringEncoding;
- (void)setExtendedLogDataStringEncoding:(id)value;
- (NSString *)description;
@end

@interface AVPlayerItemErrorLogEvent : NSObject {
@public
    id _URI;
    id _errorDomain;
    id _errorComment;
}
- (id)init;
- (id)URI;
- (void)setURI:(id)value;
- (id)errorDomain;
- (void)setErrorDomain:(id)value;
- (id)errorComment;
- (void)setErrorComment:(id)value;
- (NSString *)description;
@end


@interface AVPlayerItemIntegratedTimeline : NSObject {
@public
    id _currentDate;
    id _currentSnapshot;
    id _currentTime;
}
- (id)init;
- (id)currentDate;
- (void)setCurrentDate:(id)value;
- (id)currentSnapshot;
- (void)setCurrentSnapshot:(id)value;
- (id)currentTime;
- (void)setCurrentTime:(id)value;
- (NSString *)description;
@end

@interface AVPlayerItemIntegratedTimelineSnapshot : NSObject {
@public
    id _currentDate;
    id _currentSegment;
    id _segments;
}
- (id)init;
- (id)currentDate;
- (void)setCurrentDate:(id)value;
- (id)currentSegment;
- (void)setCurrentSegment:(id)value;
- (id)segments;
- (void)setSegments:(id)value;
- (NSString *)description;
@end


@interface AVPlayerItemMediaDataCollector : NSObject {
@public
    id _delegate;
    id _identifiers;
    id _queue;
}
- (id)init;
- (id)delegate;
- (void)setDelegate:(id)value;
- (id)identifiers;
- (void)setIdentifiers:(id)value;
- (id)queue;
- (void)setQueue:(id)value;
- (NSString *)description;
@end


@interface AVPlayerItemOutput : NSObject {
@public
    id _delegate;
    id _queue;
    id _suppressesPlayerRendering;
}
- (id)init;
- (id)delegate;
- (void)setDelegate:(id)value;
- (id)queue;
- (void)setQueue:(id)value;
- (id)suppressesPlayerRendering;
- (void)setSuppressesPlayerRendering:(id)value;
- (NSString *)description;
@end


@interface AVPlayerItemSampleBufferOutputConfiguration : NSObject {
@public
    id _trackIDs;
    id _mediaType;
    id _queue;
}
- (id)init;
- (id)trackIDs;
- (void)setTrackIDs:(id)value;
- (id)mediaType;
- (void)setMediaType:(id)value;
- (id)queue;
- (void)setQueue:(id)value;
- (NSString *)description;
@end


@interface AVPlayerItemSegment : NSObject {
@public
    id _startTime;
    id _duration;
    id _identifier;
}
- (id)init;
- (id)startTime;
- (void)setStartTime:(id)value;
- (id)duration;
- (void)setDuration:(id)value;
- (id)identifier;
- (void)setIdentifier:(id)value;
- (NSString *)description;
@end


@interface AVPlayerItemTrack : NSObject {
@public
    id _assetTrack;
    id _currentVideoFrameRate;
    id _videoFieldMode;
}
- (id)init;
- (id)assetTrack;
- (void)setAssetTrack:(id)value;
- (id)currentVideoFrameRate;
- (void)setCurrentVideoFrameRate:(id)value;
- (id)videoFieldMode;
- (void)setVideoFieldMode:(id)value;
- (NSString *)description;
@end


@interface AVPlayerMediaSelectionCriteria : NSObject {
@public
    id _preferredLanguages;
    id _preferredMediaCharacteristics;
    id _principalMediaCharacteristics;
}
- (id)init;
- (id)preferredLanguages;
- (void)setPreferredLanguages:(id)value;
- (id)preferredMediaCharacteristics;
- (void)setPreferredMediaCharacteristics:(id)value;
- (id)principalMediaCharacteristics;
- (void)setPrincipalMediaCharacteristics:(id)value;
- (NSString *)description;
@end


@interface AVPlayerVideoOutput : NSObject {
@public
    id _specification;
    id _sample;
    id _taggedBuffers;
}
- (id)init;
- (id)specification;
- (void)setSpecification:(id)value;
- (id)sample;
- (void)setSample:(id)value;
- (id)taggedBuffers;
- (void)setTaggedBuffers:(id)value;
- (NSString *)description;
@end


@interface AVPortraitEffectsMatte : NSObject {
@public
    id _mattingImage;
    id _pixelFormatType;
    id _exifOrientation;
}
- (id)init;
- (id)mattingImage;
- (void)setMattingImage:(id)value;
- (id)pixelFormatType;
- (void)setPixelFormatType:(id)value;
- (id)exifOrientation;
- (void)setExifOrientation:(id)value;
- (NSString *)description;
@end

@interface AVProVideoStorage : NSObject {
@public
    id _initialCapacity;
    id _remainingCapacity;
    id _busyReasons;
}
- (id)init;
- (id)initialCapacity;
- (void)setInitialCapacity:(id)value;
- (id)remainingCapacity;
- (void)setRemainingCapacity:(id)value;
- (id)busyReasons;
- (void)setBusyReasons:(id)value;
- (NSString *)description;
@end


@interface AVRenderedCaptionImage : NSObject {
@public
    id _pixelBuffer;
    id _position;
    id _readOnlyPixelBuffer;
}
- (id)init;
- (id)pixelBuffer;
- (void)setPixelBuffer:(id)value;
- (id)position;
- (void)setPosition:(id)value;
- (id)readOnlyPixelBuffer;
- (void)setReadOnlyPixelBuffer:(id)value;
- (NSString *)description;
@end


@interface AVRouteDetector : NSObject {
@public
    id _detectsCustomRoutes;
    id _routeDetectionEnabled;
    id _multipleRoutesDetected;
}
- (id)init;
- (id)detectsCustomRoutes;
- (void)setDetectsCustomRoutes:(id)value;
- (id)routeDetectionEnabled;
- (void)setRouteDetectionEnabled:(id)value;
- (id)multipleRoutesDetected;
- (void)setMultipleRoutesDetected:(id)value;
- (NSString *)description;
@end


@interface AVSampleBufferAudioRenderer : NSObject {
@public
    id _allowedAudioSpatializationFormats;
    id _audioOutputDeviceUniqueID;
    id _audioTimePitchAlgorithm;
}
- (id)init;
- (id)allowedAudioSpatializationFormats;
- (void)setAllowedAudioSpatializationFormats:(id)value;
- (id)audioOutputDeviceUniqueID;
- (void)setAudioOutputDeviceUniqueID:(id)value;
- (id)audioTimePitchAlgorithm;
- (void)setAudioTimePitchAlgorithm:(id)value;
- (NSString *)description;
@end


@interface AVSampleBufferGenerator : NSObject {
@public
    id _asset;
    id _timebase;
    id _batch;
}
- (id)init;
- (id)asset;
- (void)setAsset:(id)value;
- (id)timebase;
- (void)setTimebase:(id)value;
- (id)batch;
- (void)setBatch:(id)value;
- (NSString *)description;
@end


@interface AVSampleBufferGeneratorBatch : NSObject {
@public
    id _completionHandler;
    id _dataReadyCompletionHandler;
    id _cancelled;
}
- (id)init;
- (id)completionHandler;
- (void)setCompletionHandler:(id)value;
- (id)dataReadyCompletionHandler;
- (void)setDataReadyCompletionHandler:(id)value;
- (id)cancelled;
- (void)setCancelled:(id)value;
- (NSString *)description;
@end


@interface AVSampleBufferRenderSynchronizer : NSObject {
@public
    id _renderers;
    id _rate;
    id _timebase;
}
- (id)init;
- (id)renderers;
- (void)setRenderers:(id)value;
- (id)rate;
- (void)setRate:(id)value;
- (id)timebase;
- (void)setTimebase:(id)value;
- (NSString *)description;
@end


@interface AVSampleBufferRequest : NSObject {
@public
    id _startCursor;
    id _limitCursor;
    id _maxSampleCount;
}
- (id)init;
- (id)startCursor;
- (void)setStartCursor:(id)value;
- (id)limitCursor;
- (void)setLimitCursor:(id)value;
- (id)maxSampleCount;
- (void)setMaxSampleCount:(id)value;
- (NSString *)description;
@end


@interface AVSampleBufferVideoRenderer : NSObject {
@public
    id _displayedPixelBuffer;
    id _recommendedPixelBufferAttributes;
    id _presentationTimeExpectation;
}
- (id)init;
- (id)displayedPixelBuffer;
- (void)setDisplayedPixelBuffer:(id)value;
- (id)recommendedPixelBufferAttributes;
- (void)setRecommendedPixelBufferAttributes:(id)value;
- (id)presentationTimeExpectation;
- (void)setPresentationTimeExpectation:(id)value;
- (NSString *)description;
@end


@interface AVSampleCursor : NSObject {
@public
    id _currentChunkInfo;
    id _currentSampleIndexInChunk;
    id _samplesRequiredForDecoderRefresh;
}
- (id)init;
- (id)currentChunkInfo;
- (void)setCurrentChunkInfo:(id)value;
- (id)currentSampleIndexInChunk;
- (void)setCurrentSampleIndexInChunk:(id)value;
- (id)samplesRequiredForDecoderRefresh;
- (void)setSamplesRequiredForDecoderRefresh:(id)value;
- (NSString *)description;
@end



@interface AVSemanticSegmentationMatte : NSObject {
@public
    id _matteType;
    id _mattingImage;
    id _pixelFormatType;
}
- (id)init;
- (id)matteType;
- (void)setMatteType:(id)value;
- (id)mattingImage;
- (void)setMattingImage:(id)value;
- (id)pixelFormatType;
- (void)setPixelFormatType:(id)value;
- (NSString *)description;
@end


@interface AVSpatialVideoConfiguration : NSObject {
@public
    id _cameraCalibrationDataLensCollection;
    id _cameraSystemBaseline;
    id _disparityAdjustment;
}
- (id)init;
- (id)cameraCalibrationDataLensCollection;
- (void)setCameraCalibrationDataLensCollection:(id)value;
- (id)cameraSystemBaseline;
- (void)setCameraSystemBaseline:(id)value;
- (id)disparityAdjustment;
- (void)setDisparityAdjustment:(id)value;
- (NSString *)description;
@end


@interface AVTextStyleRule : NSObject {
@public
    id _textMarkupAttributes;
    id _textSelector;
    id _propertyList;
}
- (id)init;
- (id)textMarkupAttributes;
- (void)setTextMarkupAttributes:(id)value;
- (id)textSelector;
- (void)setTextSelector:(id)value;
- (id)propertyList;
- (void)setPropertyList:(id)value;
- (NSString *)description;
@end


@interface AVVideoComposition : NSObject {
@public
    id _instructions;
    id _animationTool;
    id _colorPrimaries;
}
- (id)init;
- (id)instructions;
- (void)setInstructions:(id)value;
- (id)animationTool;
- (void)setAnimationTool:(id)value;
- (id)colorPrimaries;
- (void)setColorPrimaries:(id)value;
- (NSString *)description;
@end


@interface AVVideoCompositionCoreAnimationTool : NSObject {
@public
    id _animationLayer;
    id _additionalLayer;
    id _videoLayer;
}
- (id)init;
- (id)animationLayer;
- (void)setAnimationLayer:(id)value;
- (id)additionalLayer;
- (void)setAdditionalLayer:(id)value;
- (id)videoLayer;
- (void)setVideoLayer:(id)value;
- (NSString *)description;
@end


@interface AVVideoCompositionInstruction : NSObject {
@public
    id _timeRange;
    id _layerInstructions;
    id _backgroundColor;
}
- (id)init;
- (id)timeRange;
- (void)setTimeRange:(id)value;
- (id)layerInstructions;
- (void)setLayerInstructions:(id)value;
- (id)backgroundColor;
- (void)setBackgroundColor:(id)value;
- (NSString *)description;
@end


@interface AVVideoCompositionLayerInstruction : NSObject {
@public
    id _trackID;
    id _opacityRamp;
    id _transformRamp;
}
- (id)init;
- (id)trackID;
- (void)setTrackID:(id)value;
- (id)opacityRamp;
- (void)setOpacityRamp:(id)value;
- (id)transformRamp;
- (void)setTransformRamp:(id)value;
- (NSString *)description;
@end


@interface AVVideoCompositionRenderContext : NSObject {
@public
    id _size;
    id _renderScale;
    id _videoComposition;
}
- (id)init;
- (id)size;
- (void)setSize:(id)value;
- (id)renderScale;
- (void)setRenderScale:(id)value;
- (id)videoComposition;
- (void)setVideoComposition:(id)value;
- (NSString *)description;
@end


@interface AVVideoCompositionRenderHint : NSObject {
@public
    id _startCompositionTime;
    id _endCompositionTime;
}
- (id)init;
- (id)startCompositionTime;
- (void)setStartCompositionTime:(id)value;
- (id)endCompositionTime;
- (void)setEndCompositionTime:(id)value;
- (NSString *)description;
@end


@interface AVVideoOutputSpecification : NSObject {
@public
    id _defaultOutputSettings;
    id _defaultPixelBufferAttributes;
    id _preferredTagCollections;
}
- (id)init;
- (id)defaultOutputSettings;
- (void)setDefaultOutputSettings:(id)value;
- (id)defaultPixelBufferAttributes;
- (void)setDefaultPixelBufferAttributes:(id)value;
- (id)preferredTagCollections;
- (void)setPreferredTagCollections:(id)value;
- (NSString *)description;
@end



@interface AVVideoPerformanceMetrics : NSObject {
@public
    id _totalNumberOfFrames;
    id _numberOfDroppedFrames;
    id _totalFrameDelay;
}
- (id)init;
- (id)totalNumberOfFrames;
- (void)setTotalNumberOfFrames:(id)value;
- (id)numberOfDroppedFrames;
- (void)setNumberOfDroppedFrames:(id)value;
- (id)totalFrameDelay;
- (void)setTotalFrameDelay:(id)value;
- (NSString *)description;
@end


#endif
