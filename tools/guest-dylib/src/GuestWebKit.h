// GuestWebKit: the guest WebKit dylib. WKWebView and
// friends implemented in guest code (GuestWebKit.m),
// shipping as a real arm64 Mach-O dylib in the guest
// system image at
// /System/Library/Frameworks/WebKit.framework, so guest
// apps bind their WebKit imports into guest code and
// covered selectors run as guest IMPs.
//
// State lives in the guest objects. Presentation stays
// host-side: the guest calls IOSGuestMediaBridge
// (bridge index 1020) with an op code in x0 and the web
// view address in x1; the host parses the HTML subset,
// runs JavaScript in a Boa-backed JSContext, and paints
// the laid-out blocks into the mirror view's layer
// contents. Navigation delegate callbacks are delivered
// guest-side by polling bridge op 12 after each load
// (synchronous model: loads complete inside the load
// call).
#ifndef GUEST_WEBKIT_H
#define GUEST_WEBKIT_H

#import "GuestUIKit.h"

// --- Host media bridge ------------------------------------
//
// Implemented host-side in crates/android-bridge/src/
// guest_media.rs (call_web_op). Op codes: 1 created
// (a2 = scroll view), 2 loadHTML (a2 = UTF-8 ptr,
// a3 = length) -> nav id, 3 loadRequest (a2 = URL ptr,
// a3 = length) -> nav id, 4 evalJS (a2 = script ptr,
// a3 = length, a4 = out buffer, a5 = capacity) -> repr
// length or -1, 5 setScroll (d0 = offset y), 6 getScroll
// -> double bits, 7 title (a2 = out, a3 = capacity) ->
// length, 8 url (a2 = out, a3 = capacity) -> length,
// 9 progress -> double bits, 10 loading -> 0/1,
// 11 setDelegate (a2 = delegate), 12 pollEvent -> 0/1/2/3,
// 13 contentHeight -> double bits. Double results carry
// their bits in the long return (and in v0 host-side).
long IOSGuestMediaBridge(long op, id web, long a2, long a3, long a4, long a5,
                         double d0);

static inline long gw_call(long op, id web) {
    return IOSGuestMediaBridge(op, web, 0, 0, 0, 0, 0.0);
}

static inline double gw_call_double(long op, id web) {
    union {
        long i;
        double d;
    } bits;
    bits.i = IOSGuestMediaBridge(op, web, 0, 0, 0, 0, 0.0);
    return bits.d;
}

// --- Foundation classes the host serves -------------------
//
// NSURL, NSURLRequest, and NSError are host Foundation
// classes; guest WebKit code only declares the surface
// it sends. Message sends dispatch host-side.

@interface NSURL : NSObject
+ (NSURL *)URLWithString:(NSString *)string;
- (NSString *)absoluteString;
@end

@interface NSURLRequest : NSObject
+ (NSURLRequest *)requestWithURL:(NSURL *)url;
- (NSURL *)URL;
@end

// NSError is declared in GuestFoundation.h.

// --- WKPreferences ----------------------------------------

@interface WKPreferences : NSObject {
@public
    BOOL _javaScriptEnabled;
    BOOL _javaScriptCanOpenWindowsAutomatically;
    CGFloat _minimumFontSize;
}
- (BOOL)javaScriptEnabled;
- (void)setJavaScriptEnabled:(BOOL)enabled;
- (BOOL)javaScriptCanOpenWindowsAutomatically;
- (void)setJavaScriptCanOpenWindowsAutomatically:(BOOL)enabled;
- (CGFloat)minimumFontSize;
- (void)setMinimumFontSize:(CGFloat)size;
@end

// --- WKUserScript -----------------------------------------

typedef NSInteger WKUserScriptInjectionTime;
enum {
    WKUserScriptInjectionTimeAtDocumentStart = 0,
    WKUserScriptInjectionTimeAtDocumentEnd = 1,
};

@interface WKUserScript : NSObject {
@public
    NSString *_source;
    WKUserScriptInjectionTime _injectionTime;
    BOOL _forMainFrameOnly;
}
- (id)initWithSource:(NSString *)source
       injectionTime:(WKUserScriptInjectionTime)injectionTime
    forMainFrameOnly:(BOOL)forMainFrameOnly;
- (NSString *)source;
- (WKUserScriptInjectionTime)injectionTime;
- (BOOL)isForMainFrameOnly;
@end

// --- WKUserContentController ------------------------------

@interface WKUserContentController : NSObject {
@public
    NSMutableArray *_userScripts;
}
- (NSArray *)userScripts;
- (void)addUserScript:(WKUserScript *)script;
- (void)removeAllUserScripts;
@end

// --- WKWebsiteDataStore -----------------------------------

@interface WKWebsiteDataStore : NSObject {
@public
    BOOL _persistent;
}
+ (WKWebsiteDataStore *)defaultDataStore;
+ (WKWebsiteDataStore *)nonPersistentDataStore;
- (BOOL)isPersistent;
@end

// --- WKProcessPool ----------------------------------------

@interface WKProcessPool : NSObject
@end

// --- WKWebViewConfiguration -------------------------------

@interface WKWebViewConfiguration : NSObject {
@public
    WKPreferences *_preferences;
    WKUserContentController *_userContentController;
    WKWebsiteDataStore *_websiteDataStore;
    WKProcessPool *_processPool;
}
- (WKPreferences *)preferences;
- (void)setPreferences:(WKPreferences *)preferences;
- (WKUserContentController *)userContentController;
- (void)setUserContentController:(WKUserContentController *)controller;
- (WKWebsiteDataStore *)websiteDataStore;
- (void)setWebsiteDataStore:(WKWebsiteDataStore *)store;
- (WKProcessPool *)processPool;
- (void)setProcessPool:(WKProcessPool *)pool;
@end

// --- WKNavigation -----------------------------------------

@interface WKNavigation : NSObject {
@public
    long _navId;
}
@end

// --- WKNavigationDelegate ---------------------------------

@class WKWebView;

@protocol WKNavigationDelegate
@optional
- (void)webView:(WKWebView *)webView
    didStartProvisionalNavigation:(WKNavigation *)navigation;
- (void)webView:(WKWebView *)webView
    didCommitNavigation:(WKNavigation *)navigation;
- (void)webView:(WKWebView *)webView
    didFinishNavigation:(WKNavigation *)navigation;
- (void)webView:(WKWebView *)webView
    didFailNavigation:(WKNavigation *)navigation
            withError:(NSError *)error;
- (void)webView:(WKWebView *)webView
    didFailProvisionalNavigation:(WKNavigation *)navigation
                       withError:(NSError *)error;
@end

// --- WKBackForwardList ------------------------------------
//
// History lives guest-side: every committed load appends
// an item (truncating the forward stack first), a failed
// provisional load appends nothing, and goBack/goForward
// replay the stored payload through the same host load
// ops. Items are live: title fills in after the load
// commits.

@interface WKBackForwardListItem : NSObject {
@public
    NSString *_urlString;
    NSString *_initialURLString;
    NSString *_title;
    // Internal replay payload, not public API.
    NSString *_html;
    BOOL _wasHTML;
}
- (NSURL *)URL;
- (NSURL *)initialURL;
- (NSString *)title;
@end

@class WKWebView;

@interface WKBackForwardList : NSObject {
@public
    WKWebView *_webView;
}
- (WKBackForwardListItem *)currentItem;
- (WKBackForwardListItem *)backItem;
- (WKBackForwardListItem *)forwardItem;
- (NSArray *)backList;
- (NSArray *)forwardList;
- (WKBackForwardListItem *)itemAtIndex:(NSInteger)index;
@end

// --- WKWebView --------------------------------------------

@interface WKWebView : UIView {
@public
    WKWebViewConfiguration *_configuration;
    UIScrollView *_scrollView;
    id _navigationDelegate;
    WKNavigation *_currentNavigation;
    NSString *_urlString;
    NSString *_lastHTML;
    NSString *_lastURL;
    BOOL _lastWasHTML;
    // Internal history state, read by WKBackForwardList.
    NSMutableArray *_history;
    NSInteger _historyIndex;
    WKBackForwardList *_backForwardList;
    BOOL _loadFailed;
    NSString *_failedURL;
}
- (id)initWithFrame:(CGRect)frame
      configuration:(WKWebViewConfiguration *)configuration;
- (WKWebViewConfiguration *)configuration;
- (WKNavigation *)loadHTMLString:(NSString *)string baseURL:(NSURL *)baseURL;
- (WKNavigation *)loadRequest:(NSURLRequest *)request;
- (void)evaluateJavaScript:(NSString *)javaScriptString
         completionHandler:(void (^)(id result, NSError *error))completionHandler;
- (UIScrollView *)scrollView;
- (id)navigationDelegate;
- (void)setNavigationDelegate:(id)delegate;
- (NSString *)title;
- (NSURL *)URL;
- (double)estimatedProgress;
- (BOOL)isLoading;
- (void)stopLoading;
- (WKNavigation *)reload;
- (BOOL)canGoBack;
- (BOOL)canGoForward;
- (WKNavigation *)goBack;
- (WKNavigation *)goForward;
- (WKBackForwardList *)backForwardList;
@end

@interface WKContentRuleList : NSObject {
@public
    NSUInteger _ruleCount;
    BOOL _isEnabled;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)ruleCount;
- (void)setRuleCount:(NSUInteger)value;
- (BOOL)isEnabled;
- (void)setIsEnabled:(BOOL)value;
- (NSString *)description;
@end

@interface WKContentRuleListStore : NSObject {
@public
    NSUInteger _storedCount;
    NSUInteger _lookupCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)storedCount;
- (void)setStoredCount:(NSUInteger)value;
- (NSUInteger)lookupCount;
- (void)setLookupCount:(NSUInteger)value;
- (BOOL)lookup;
- (NSString *)description;
@end

@interface WKContentWorld : NSObject {
@public
    NSUInteger _scriptCount;
    BOOL _isIsolated;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)scriptCount;
- (void)setScriptCount:(NSUInteger)value;
- (BOOL)isIsolated;
- (void)setIsIsolated:(BOOL)value;
- (NSString *)description;
@end

@interface WKContextMenuElementInfo : NSObject {
@public
    NSUInteger _linkLength;
    BOOL _hasImage;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)linkLength;
- (void)setLinkLength:(NSUInteger)value;
- (BOOL)hasImage;
- (void)setHasImage:(BOOL)value;
- (NSString *)description;
@end

@interface WKDOMNodeSnapshot : NSObject {
@public
    NSUInteger _nodeCount;
    NSUInteger _textLength;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)nodeCount;
- (void)setNodeCount:(NSUInteger)value;
- (NSUInteger)textLength;
- (void)setTextLength:(NSUInteger)value;
- (NSString *)description;
@end

@interface WKDownload : NSObject {
@public
    double _progress;
    NSUInteger _cancelCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (double)progress;
- (void)setProgress:(double)value;
- (NSUInteger)cancelCount;
- (void)setCancelCount:(NSUInteger)value;
- (void)cancel;
- (NSString *)description;
@end

@interface WKFindConfiguration : NSObject {
@public
    BOOL _isCaseSensitive;
    BOOL _wraps;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)isCaseSensitive;
- (void)setIsCaseSensitive:(BOOL)value;
- (BOOL)wraps;
- (void)setWraps:(BOOL)value;
- (NSString *)description;
@end

@interface WKFindResult : NSObject {
@public
    NSUInteger _matchCount;
    BOOL _isFound;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)matchCount;
- (void)setMatchCount:(NSUInteger)value;
- (BOOL)isFound;
- (void)setIsFound:(BOOL)value;
- (NSString *)description;
@end

@interface WKFormInfo : NSObject {
@public
    NSUInteger _formValueCount;
    BOOL _isPost;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)formValueCount;
- (void)setFormValueCount:(NSUInteger)value;
- (BOOL)isPost;
- (void)setIsPost:(BOOL)value;
- (NSString *)description;
@end

@interface WKFrameInfo : NSObject {
@public
    BOOL _isMainFrame;
    NSUInteger _requestLength;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)isMainFrame;
- (void)setIsMainFrame:(BOOL)value;
- (NSUInteger)requestLength;
- (void)setRequestLength:(NSUInteger)value;
- (NSString *)description;
@end

@interface WKHTTPCookieStore : NSObject {
@public
    NSUInteger _cookieCount;
    NSUInteger _observerCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)cookieCount;
- (void)setCookieCount:(NSUInteger)value;
- (NSUInteger)observerCount;
- (void)setObserverCount:(NSUInteger)value;
- (NSString *)description;
@end

@interface WKImmersiveEnvironment : NSObject {
@public
    BOOL _isActive;
    NSUInteger _sourceFrameLength;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)isActive;
- (void)setIsActive:(BOOL)value;
- (NSUInteger)sourceFrameLength;
- (void)setSourceFrameLength:(NSUInteger)value;
- (NSString *)description;
@end

@interface WKJSHandle : NSObject {
@public
    NSUInteger _sourceFrameLength;
    BOOL _isRetained;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)sourceFrameLength;
- (void)setSourceFrameLength:(NSUInteger)value;
- (BOOL)isRetained;
- (void)setIsRetained:(BOOL)value;
- (NSString *)description;
@end

@interface WKNavigationAction : NSObject {
@public
    NSInteger _navigationType;
    NSInteger _buttonNumber;
    BOOL _shouldPerformDownload;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)navigationType;
- (void)setNavigationType:(NSInteger)value;
- (NSInteger)buttonNumber;
- (void)setButtonNumber:(NSInteger)value;
- (BOOL)shouldPerformDownload;
- (void)setShouldPerformDownload:(BOOL)value;
- (NSString *)description;
@end

@interface WKNavigationResponse : NSObject {
@public
    BOOL _isForMainFrame;
    BOOL _canShowMimeType;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)isForMainFrame;
- (void)setIsForMainFrame:(BOOL)value;
- (BOOL)canShowMimeType;
- (void)setCanShowMimeType:(BOOL)value;
- (NSString *)description;
@end

@interface WKOpenPanelParameters : NSObject {
@public
    BOOL _allowsMultipleSelection;
    BOOL _allowsDirectories;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)allowsMultipleSelection;
- (void)setAllowsMultipleSelection:(BOOL)value;
- (BOOL)allowsDirectories;
- (void)setAllowsDirectories:(BOOL)value;
- (NSString *)description;
@end

@interface WKPDFConfiguration : NSObject {
@public
    BOOL _allowTransparentBackground;
    double _rectWidth;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)allowTransparentBackground;
- (void)setAllowTransparentBackground:(BOOL)value;
- (double)rectWidth;
- (void)setRectWidth:(double)value;
- (NSString *)description;
@end

@interface WKPreviewElementInfo : NSObject {
@public
    NSUInteger _linkLength;
    BOOL _hasImage;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)linkLength;
- (void)setLinkLength:(NSUInteger)value;
- (BOOL)hasImage;
- (void)setHasImage:(BOOL)value;
- (NSString *)description;
@end

@interface WKScriptMessage : NSObject {
@public
    NSUInteger _nameLength;
    NSUInteger _bodyLength;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)nameLength;
- (void)setNameLength:(NSUInteger)value;
- (NSUInteger)bodyLength;
- (void)setBodyLength:(NSUInteger)value;
- (NSString *)description;
@end

@interface WKSecurityOrigin : NSObject {
@public
    NSUInteger _hostLength;
    NSInteger _port;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)hostLength;
- (void)setHostLength:(NSUInteger)value;
- (NSInteger)port;
- (void)setPort:(NSInteger)value;
- (NSString *)description;
@end

@interface WKSnapshotConfiguration : NSObject {
@public
    BOOL _afterScreenUpdates;
    double _snapshotWidth;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)afterScreenUpdates;
- (void)setAfterScreenUpdates:(BOOL)value;
- (double)snapshotWidth;
- (void)setSnapshotWidth:(double)value;
- (NSString *)description;
@end

@interface WKWebExtension : NSObject {
@public
    NSUInteger _permissionCount;
    NSUInteger _contentScriptCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)permissionCount;
- (void)setPermissionCount:(NSUInteger)value;
- (NSUInteger)contentScriptCount;
- (void)setContentScriptCount:(NSUInteger)value;
- (NSString *)description;
@end

@interface WKWebExtensionContext : NSObject {
@public
    NSUInteger _tabCount;
    NSUInteger _windowCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)tabCount;
- (void)setTabCount:(NSUInteger)value;
- (NSUInteger)windowCount;
- (void)setWindowCount:(NSUInteger)value;
- (NSString *)description;
@end

@interface WKWebExtensionController : NSObject {
@public
    NSUInteger _contextCount;
    BOOL _loaded;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)contextCount;
- (void)setContextCount:(NSUInteger)value;
- (BOOL)loaded;
- (void)setLoaded:(BOOL)value;
- (NSString *)description;
@end

@interface WKWebsiteDataRecord : NSObject {
@public
    NSUInteger _dataTypeCount;
    NSUInteger _displayNameLength;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)dataTypeCount;
- (void)setDataTypeCount:(NSUInteger)value;
- (NSUInteger)displayNameLength;
- (void)setDisplayNameLength:(NSUInteger)value;
- (NSString *)description;
@end

@interface WKWindowFeatures : NSObject {
@public
    BOOL _allowsResizing;
    BOOL _statusBarVisible;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)allowsResizing;
- (void)setAllowsResizing:(BOOL)value;
- (BOOL)statusBarVisible;
- (void)setStatusBarVisible:(BOOL)value;
- (NSString *)description;
@end

@interface WebArchive : NSObject {
@public
    NSUInteger _subresourceCount;
    NSUInteger _mainResourceLength;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)subresourceCount;
- (void)setSubresourceCount:(NSUInteger)value;
- (NSUInteger)mainResourceLength;
- (void)setMainResourceLength:(NSUInteger)value;
- (NSString *)description;
@end

@interface WebBackForwardList : NSObject {
@public
    NSUInteger _backItemCount;
    NSUInteger _forwardItemCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)backItemCount;
- (void)setBackItemCount:(NSUInteger)value;
- (NSUInteger)forwardItemCount;
- (void)setForwardItemCount:(NSUInteger)value;
- (NSString *)description;
@end

@interface WebDataSource : NSObject {
@public
    NSUInteger _resourceCount;
    BOOL _loading;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)resourceCount;
- (void)setResourceCount:(NSUInteger)value;
- (BOOL)loading;
- (void)setLoading:(BOOL)value;
- (NSString *)description;
@end

@interface WebFrame : NSObject {
@public
    NSUInteger _childFrameCount;
    NSUInteger _loadCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)childFrameCount;
- (void)setChildFrameCount:(NSUInteger)value;
- (NSUInteger)loadCount;
- (void)setLoadCount:(NSUInteger)value;
- (NSString *)description;
@end

@interface WebHistory : NSObject {
@public
    NSUInteger _itemCount;
    NSUInteger _visitedCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)itemCount;
- (void)setItemCount:(NSUInteger)value;
- (NSUInteger)visitedCount;
- (void)setVisitedCount:(NSUInteger)value;
- (NSString *)description;
@end

@interface WebHistoryItem : NSObject {
@public
    NSUInteger _visitCount;
    NSInteger _lastVisitDay;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)visitCount;
- (void)setVisitCount:(NSUInteger)value;
- (NSInteger)lastVisitDay;
- (void)setLastVisitDay:(NSInteger)value;
- (NSString *)description;
@end

@interface WebPreferences : NSObject {
@public
    double _minimumFontSize;
    BOOL _loadsImagesAutomatically;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (double)minimumFontSize;
- (void)setMinimumFontSize:(double)value;
- (BOOL)loadsImagesAutomatically;
- (void)setLoadsImagesAutomatically:(BOOL)value;
- (NSString *)description;
@end

@interface WebResource : NSObject {
@public
    NSUInteger _dataLength;
    NSUInteger _frameNameLength;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)dataLength;
- (void)setDataLength:(NSUInteger)value;
- (NSUInteger)frameNameLength;
- (void)setFrameNameLength:(NSUInteger)value;
- (NSString *)description;
@end

@interface WebScriptObject : NSObject {
@public
    NSUInteger _keyCount;
    NSUInteger _exceptionCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)keyCount;
- (void)setKeyCount:(NSUInteger)value;
- (NSUInteger)exceptionCount;
- (void)setExceptionCount:(NSUInteger)value;
- (NSString *)description;
@end

@interface WebUndefined : NSObject {
@public
    BOOL _isUndefined;
    NSUInteger _placeholderCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)isUndefined;
- (void)setIsUndefined:(BOOL)value;
- (NSUInteger)placeholderCount;
- (void)setPlaceholderCount:(NSUInteger)value;
- (NSString *)description;
@end

#endif
