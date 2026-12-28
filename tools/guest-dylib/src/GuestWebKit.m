// GuestWebKit implementation. See GuestWebKit.h for the
// bridge contract. Loads are synchronous: the host
// parses and paints inside the load bridge call, then
// the guest polls navigation events and delivers them
// to the delegate before the load call returns.
#import "GuestWebKit.h"

#ifndef NULL
#define NULL ((void *)0)
#endif

static long gw_strlen(const char *text) {
    long length = 0;
    while (text[length]) {
        length++;
    }
    return length;
}

// Parse a decimal double ("-12.5e3") without libm/libc.
static double gw_parse_double(const char *text) {
    double value = 0;
    double sign = 1;
    long index = 0;
    if (text[index] == '-') {
        sign = -1;
        index++;
    } else if (text[index] == '+') {
        index++;
    }
    while (text[index] >= '0' && text[index] <= '9') {
        value = value * 10 + (text[index] - '0');
        index++;
    }
    if (text[index] == '.') {
        index++;
        double place = 0.1;
        while (text[index] >= '0' && text[index] <= '9') {
            value += (text[index] - '0') * place;
            place *= 0.1;
            index++;
        }
    }
    if (text[index] == 'e' || text[index] == 'E') {
        index++;
        long exponent = 0;
        long exponentSign = 1;
        if (text[index] == '-') {
            exponentSign = -1;
            index++;
        } else if (text[index] == '+') {
            index++;
        }
        while (text[index] >= '0' && text[index] <= '9') {
            exponent = exponent * 10 + (text[index] - '0');
            index++;
        }
        while (exponent > 0) {
            value = exponentSign > 0 ? value * 10 : value / 10;
            exponent--;
        }
    }
    return value * sign;
}

static char gw_eval_buffer[8192];
static char gw_string_buffer[1024];

// --- WKPreferences ----------------------------------------

@implementation WKPreferences

- (id)init {
    self = [super init];
    if (!self) {
        return nil;
    }
    _javaScriptEnabled = YES;
    _javaScriptCanOpenWindowsAutomatically = NO;
    _minimumFontSize = 0;
    return self;
}

- (BOOL)javaScriptEnabled {
    return _javaScriptEnabled;
}

- (void)setJavaScriptEnabled:(BOOL)enabled {
    _javaScriptEnabled = enabled;
}

- (BOOL)javaScriptCanOpenWindowsAutomatically {
    return _javaScriptCanOpenWindowsAutomatically;
}

- (void)setJavaScriptCanOpenWindowsAutomatically:(BOOL)enabled {
    _javaScriptCanOpenWindowsAutomatically = enabled;
}

- (CGFloat)minimumFontSize {
    return _minimumFontSize;
}

- (void)setMinimumFontSize:(CGFloat)size {
    _minimumFontSize = size;
}

@end

// --- WKUserScript -----------------------------------------

@implementation WKUserScript

- (id)initWithSource:(NSString *)source
       injectionTime:(WKUserScriptInjectionTime)injectionTime
    forMainFrameOnly:(BOOL)forMainFrameOnly {
    self = [super init];
    if (!self) {
        return nil;
    }
    _source = source;
    _injectionTime = injectionTime;
    _forMainFrameOnly = forMainFrameOnly;
    return self;
}

- (NSString *)source {
    return _source;
}

- (WKUserScriptInjectionTime)injectionTime {
    return _injectionTime;
}

- (BOOL)isForMainFrameOnly {
    return _forMainFrameOnly;
}

@end

// --- WKUserContentController ------------------------------

@implementation WKUserContentController

- (id)init {
    self = [super init];
    if (!self) {
        return nil;
    }
    _userScripts = [NSMutableArray array];
    return self;
}

- (NSArray *)userScripts {
    return _userScripts;
}

- (void)addUserScript:(WKUserScript *)script {
    if (script) {
        [_userScripts addObject:script];
    }
}

- (void)removeAllUserScripts {
    _userScripts = [NSMutableArray array];
}

@end

// --- WKWebsiteDataStore -----------------------------------

@implementation WKWebsiteDataStore

+ (WKWebsiteDataStore *)defaultDataStore {
    static WKWebsiteDataStore *store = nil;
    if (!store) {
        store = [[WKWebsiteDataStore alloc] init];
        store->_persistent = YES;
    }
    return store;
}

+ (WKWebsiteDataStore *)nonPersistentDataStore {
    WKWebsiteDataStore *store = [[WKWebsiteDataStore alloc] init];
    store->_persistent = NO;
    return store;
}

- (BOOL)isPersistent {
    return _persistent;
}

@end

// --- WKProcessPool ----------------------------------------

@implementation WKProcessPool
@end

// --- WKWebViewConfiguration -------------------------------

@implementation WKWebViewConfiguration

- (id)init {
    self = [super init];
    if (!self) {
        return nil;
    }
    _preferences = [[WKPreferences alloc] init];
    _userContentController = [[WKUserContentController alloc] init];
    _websiteDataStore = [WKWebsiteDataStore defaultDataStore];
    _processPool = [[WKProcessPool alloc] init];
    return self;
}

- (WKPreferences *)preferences {
    return _preferences;
}

- (void)setPreferences:(WKPreferences *)preferences {
    _preferences = preferences;
}

- (WKUserContentController *)userContentController {
    return _userContentController;
}

- (void)setUserContentController:(WKUserContentController *)controller {
    _userContentController = controller;
}

- (WKWebsiteDataStore *)websiteDataStore {
    return _websiteDataStore;
}

- (void)setWebsiteDataStore:(WKWebsiteDataStore *)store {
    _websiteDataStore = store;
}

- (WKProcessPool *)processPool {
    return _processPool;
}

- (void)setProcessPool:(WKProcessPool *)pool {
    _processPool = pool;
}

@end

// --- WKNavigation -----------------------------------------

@implementation WKNavigation
@end

// --- WKBackForwardList ------------------------------------

@implementation WKBackForwardListItem

- (NSURL *)URL {
    return _urlString ? [NSURL URLWithString:_urlString] : nil;
}

- (NSURL *)initialURL {
    return _initialURLString ? [NSURL URLWithString:_initialURLString]
                              : nil;
}

- (NSString *)title {
    return _title ? _title : @"";
}

@end

@implementation WKBackForwardList

- (WKBackForwardListItem *)itemAtIndex:(NSInteger)index {
    NSInteger at = _webView->_historyIndex + index;
    if (at < 0 || at >= (NSInteger)[_webView->_history count]) {
        return nil;
    }
    return [_webView->_history objectAtIndex:(NSUInteger)at];
}

- (WKBackForwardListItem *)currentItem {
    return [self itemAtIndex:0];
}

- (WKBackForwardListItem *)backItem {
    return [self itemAtIndex:-1];
}

- (WKBackForwardListItem *)forwardItem {
    return [self itemAtIndex:1];
}

- (NSArray *)backList {
    NSMutableArray *items = [NSMutableArray array];
    for (NSInteger i = 0; i < _webView->_historyIndex; i++) {
        [items addObject:[_webView->_history objectAtIndex:(NSUInteger)i]];
    }
    return items;
}

- (NSArray *)forwardList {
    NSMutableArray *items = [NSMutableArray array];
    for (NSInteger i = _webView->_historyIndex + 1;
         i < (NSInteger)[_webView->_history count]; i++) {
        [items addObject:[_webView->_history objectAtIndex:(NSUInteger)i]];
    }
    return items;
}

@end

// --- WKScrollView (internal) ------------------------------
//
// The web view's scroll view: a guest UIScrollView that
// forwards every offset change to the media bridge so
// the host repaints the web content shifted.

@interface WKScrollView : UIScrollView {
@public
    WKWebView *_webView;
}
@end

@implementation WKScrollView

- (void)setContentOffset:(CGPoint)offset animated:(BOOL)animated {
    [super setContentOffset:offset animated:animated];
    if (_webView) {
        IOSGuestMediaBridge(5, _webView, 0, 0, 0, 0, [self contentOffset].y);
    }
}

@end

// --- WKWebView --------------------------------------------

@implementation WKWebView

- (id)initWithFrame:(CGRect)frame {
    return [self initWithFrame:frame
                 configuration:[[WKWebViewConfiguration alloc] init]];
}

- (id)initWithFrame:(CGRect)frame
      configuration:(WKWebViewConfiguration *)configuration {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _configuration = configuration ? configuration
                                   : [[WKWebViewConfiguration alloc] init];
    // The UIView initializer reported kind 0 (WKWebView
    // lives outside the UIKit dylib's kind table);
    // re-report as kind 25 so the host records the
    // web-view mirror.
    IOSGuestViewCreated(self, 25, frame.origin.x, frame.origin.y,
                        frame.size.width, frame.size.height);
    [self setClipsToBounds:YES];
    _scrollView = [[WKScrollView alloc]
        initWithFrame:CGRectMake(0, 0, frame.size.width, frame.size.height)];
    ((WKScrollView *)_scrollView)->_webView = self;
    [_scrollView setShowsVerticalScrollIndicator:NO];
    [_scrollView setShowsHorizontalScrollIndicator:NO];
    [self addSubview:_scrollView];
    _history = [NSMutableArray array];
    _historyIndex = -1;
    _backForwardList = [[WKBackForwardList alloc] init];
    _backForwardList->_webView = self;
    IOSGuestMediaBridge(1, self, (long)_scrollView, 0, 0, 0, 0.0);
    return self;
}

- (void)setFrame:(CGRect)frame {
    [super setFrame:frame];
    if (_scrollView) {
        [_scrollView setFrame:CGRectMake(0, 0, frame.size.width, frame.size.height)];
        IOSGuestMediaBridge(5, self, 0, 0, 0, 0,
                            [_scrollView contentOffset].y);
    }
}

- (void)layoutSubviews {
    [super layoutSubviews];
    if (_scrollView) {
        CGRect bounds = [self bounds];
        CGRect scrollFrame = [_scrollView frame];
        if (scrollFrame.size.width != bounds.size.width ||
            scrollFrame.size.height != bounds.size.height) {
            [_scrollView setFrame:CGRectMake(0, 0, bounds.size.width,
                                             bounds.size.height)];
        }
    }
}

- (WKWebViewConfiguration *)configuration {
    return _configuration;
}

- (UIScrollView *)scrollView {
    return _scrollView;
}

- (id)navigationDelegate {
    return _navigationDelegate;
}

- (void)setNavigationDelegate:(id)delegate {
    _navigationDelegate = delegate;
    IOSGuestMediaBridge(11, self, (long)delegate, 0, 0, 0, 0.0);
}

- (void)gw_syncScrollContentSize {
    double height = gw_call_double(13, self);
    [_scrollView setContentSize:CGSizeMake([self bounds].size.width, height)];
}

- (void)gw_pollEvents {
    for (long round = 0; round < 8; round++) {
        long event = gw_call(12, self);
        if (event == 0) {
            break;
        }
        if (event == 3) {
            _loadFailed = YES;
        }
        if (!_navigationDelegate) {
            continue;
        }
        if (event == 1 &&
            [_navigationDelegate respondsToSelector:
                                     @selector(webView:
                                                   didStartProvisionalNavigation:)]) {
            [_navigationDelegate webView:self
                didStartProvisionalNavigation:_currentNavigation];
        } else if (event == 2 &&
                   [_navigationDelegate respondsToSelector:
                                            @selector(webView:
                                                          didFinishNavigation:)]) {
            [_navigationDelegate webView:self
                didFinishNavigation:_currentNavigation];
        } else if (event == 3 &&
                   [_navigationDelegate respondsToSelector:
                                            @selector(webView:
                                                          didFailNavigation:
                                                          withError:)]) {
            NSError *error = [NSError errorWithDomain:@"WKErrorDomain"
                                                 code:1
                                             userInfo:nil];
            [_navigationDelegate webView:self
                didFailNavigation:_currentNavigation
                        withError:error];
        }
    }
}

- (WKNavigation *)gw_finishLoad:(long)navId {
    WKNavigation *navigation = [[WKNavigation alloc] init];
    navigation->_navId = navId;
    _currentNavigation = navigation;
    _loadFailed = NO;
    [self gw_syncScrollContentSize];
    [self gw_pollEvents];
    return navigation;
}

// Replay one history item through the host load ops
// without touching the history stack. On commit the
// item title refreshes from the loaded page.
- (WKNavigation *)gw_loadItem:(WKBackForwardListItem *)item {
    _urlString = item->_urlString;
    _lastWasHTML = item->_wasHTML;
    long navId;
    if (item->_wasHTML) {
        _lastHTML = item->_html;
        const char *utf8 = item->_html ? [item->_html UTF8String] : "";
        navId = IOSGuestMediaBridge(2, self, (long)utf8,
                                    gw_strlen(utf8), 0, 0, 0.0);
    } else {
        _lastURL = item->_urlString;
        const char *utf8 = item->_urlString
                               ? [item->_urlString UTF8String]
                               : "";
        navId = IOSGuestMediaBridge(3, self, (long)utf8,
                                    gw_strlen(utf8), 0, 0, 0.0);
    }
    WKNavigation *navigation = [self gw_finishLoad:navId];
    if (!_loadFailed) {
        item->_title = [self title];
        item->_urlString = _urlString;
        _failedURL = nil;
    }
    return navigation;
}

// A fresh navigation: truncate the forward stack, append
// the item, load it. A failed provisional load commits
// nothing, so its item comes back off the stack.
- (WKNavigation *)gw_pushItem:(WKBackForwardListItem *)item {
    while ((NSInteger)[_history count] > _historyIndex + 1) {
        [_history removeLastObject];
    }
    [_history addObject:item];
    _historyIndex++;
    WKNavigation *navigation = [self gw_loadItem:item];
    if (_loadFailed) {
        [_history removeLastObject];
        _historyIndex--;
        // The committed page never changed: URL and the
        // reload payload still describe the current item.
        WKBackForwardListItem *current = [_backForwardList currentItem];
        _urlString = current ? current->_urlString : nil;
        _lastWasHTML = current ? current->_wasHTML : NO;
        _lastHTML = current ? current->_html : nil;
        _lastURL = current ? current->_urlString : nil;
        // Reload retries the failed request, like the
        // browser reload button after a failed load.
        _failedURL = item->_wasHTML ? nil : item->_urlString;
    }
    return navigation;
}

- (WKNavigation *)loadHTMLString:(NSString *)string baseURL:(NSURL *)baseURL {
    WKBackForwardListItem *item = [[WKBackForwardListItem alloc] init];
    item->_urlString = baseURL ? [baseURL absoluteString] : @"about:blank";
    item->_initialURLString = item->_urlString;
    item->_html = string;
    item->_wasHTML = YES;
    return [self gw_pushItem:item];
}

- (WKNavigation *)loadRequest:(NSURLRequest *)request {
    WKBackForwardListItem *item = [[WKBackForwardListItem alloc] init];
    item->_urlString = [[request URL] absoluteString];
    item->_initialURLString = item->_urlString;
    item->_wasHTML = NO;
    return [self gw_pushItem:item];
}

- (void)evaluateJavaScript:(NSString *)javaScriptString
         completionHandler:(void (^)(id result, NSError *error))completionHandler {
    const char *utf8 = javaScriptString ? [javaScriptString UTF8String] : "";
    long length = IOSGuestMediaBridge(4, self, (long)utf8, gw_strlen(utf8),
                                      (long)gw_eval_buffer,
                                      (long)sizeof(gw_eval_buffer) - 1, 0.0);
    if (length < 0) {
        if (completionHandler) {
            NSError *error = [NSError errorWithDomain:@"WKErrorDomain"
                                                 code:4
                                             userInfo:nil];
            completionHandler(nil, error);
        }
        return;
    }
    gw_eval_buffer[length] = 0;
    id result = nil;
    char tag = gw_eval_buffer[0];
    if (tag == 'n') {
        result = [NSNumber numberWithDouble:gw_parse_double(gw_eval_buffer + 1)];
    } else if (tag == 'b') {
        result = [NSNumber numberWithBool:gw_eval_buffer[1] == 't'];
    } else if (tag == 's') {
        result = [NSString stringWithUTF8String:gw_eval_buffer + 1];
    } else if (tag == '0') {
        result = [NSNull null];
    } else {
        result = nil;
    }
    if (completionHandler) {
        completionHandler(result, nil);
    }
}

- (NSString *)title {
    long length = IOSGuestMediaBridge(7, self, (long)gw_string_buffer,
                                      (long)sizeof(gw_string_buffer) - 1, 0, 0, 0.0);
    if (length <= 0) {
        return @"";
    }
    gw_string_buffer[length] = 0;
    return [NSString stringWithUTF8String:gw_string_buffer];
}

- (NSURL *)URL {
    if (!_urlString) {
        return nil;
    }
    return [NSURL URLWithString:_urlString];
}

- (double)estimatedProgress {
    return gw_call_double(9, self);
}

- (BOOL)isLoading {
    return gw_call(10, self) != 0;
}

- (void)stopLoading {
    // Loads complete synchronously inside the load call;
    // nothing is in flight to cancel. Drain any events
    // the delegate has not seen without delivering them.
    for (long round = 0; round < 8; round++) {
        if (gw_call(12, self) == 0) {
            break;
        }
    }
}

- (WKNavigation *)reload {
    if (_failedURL) {
        return [self loadRequest:[NSURLRequest
            requestWithURL:[NSURL URLWithString:_failedURL]]];
    }
    WKBackForwardListItem *item = [_backForwardList currentItem];
    if (!item) {
        return nil;
    }
    return [self gw_loadItem:item];
}

- (BOOL)canGoBack {
    return _historyIndex > 0;
}

- (BOOL)canGoForward {
    return _historyIndex + 1 < (NSInteger)[_history count];
}

- (WKNavigation *)goBack {
    if (![self canGoBack]) {
        return nil;
    }
    _historyIndex--;
    return [self gw_loadItem:[_backForwardList currentItem]];
}

- (WKNavigation *)goForward {
    if (![self canGoForward]) {
        return nil;
    }
    _historyIndex++;
    return [self gw_loadItem:[_backForwardList currentItem]];
}

- (WKBackForwardList *)backForwardList {
    return _backForwardList;
}

@end

@implementation WKContentRuleList
// Rule count and enabled held real. No rules are compiled or applied.
- (id)init {
    self = [super init];
    if (self) { _ruleCount = 0; _isEnabled = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)ruleCount { return _ruleCount; }
- (void)setRuleCount:(NSUInteger)value {
    _ruleCount = value;
}
- (BOOL)isEnabled { return _isEnabled; }
- (void)setIsEnabled:(BOOL)value {
    _isEnabled = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKContentRuleList: rule_count=%lu>", (unsigned long)_ruleCount];
}
@end

@implementation WKContentRuleListStore
// Stored count and lookup count held real; lookup returns NO, nothing is stored.
- (id)init {
    self = [super init];
    if (self) { _storedCount = 0; _lookupCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)storedCount { return _storedCount; }
- (void)setStoredCount:(NSUInteger)value {
    _storedCount = value;
}
- (NSUInteger)lookupCount { return _lookupCount; }
- (void)setLookupCount:(NSUInteger)value {
    _lookupCount = value;
}
- (BOOL)lookup {
    _lookupCount++;
    return NO;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKContentRuleListStore: stored_count=%lu>", (unsigned long)_storedCount];
}
@end

@implementation WKContentWorld
// Script count and isolated held real. No script world is run.
- (id)init {
    self = [super init];
    if (self) { _scriptCount = 0; _isIsolated = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)scriptCount { return _scriptCount; }
- (void)setScriptCount:(NSUInteger)value {
    _scriptCount = value;
}
- (BOOL)isIsolated { return _isIsolated; }
- (void)setIsIsolated:(BOOL)value {
    _isIsolated = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKContentWorld: script_count=%lu>", (unsigned long)_scriptCount];
}
@end

@implementation WKContextMenuElementInfo
// Link length and image flag held real. No menu is presented.
- (id)init {
    self = [super init];
    if (self) { _linkLength = 0; _hasImage = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)linkLength { return _linkLength; }
- (void)setLinkLength:(NSUInteger)value {
    _linkLength = value;
}
- (BOOL)hasImage { return _hasImage; }
- (void)setHasImage:(BOOL)value {
    _hasImage = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKContextMenuElementInfo: link_length=%lu>", (unsigned long)_linkLength];
}
@end

@implementation WKDOMNodeSnapshot
// Node count and text length held real. No DOM is snapshotted.
- (id)init {
    self = [super init];
    if (self) { _nodeCount = 0; _textLength = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)nodeCount { return _nodeCount; }
- (void)setNodeCount:(NSUInteger)value {
    _nodeCount = value;
}
- (NSUInteger)textLength { return _textLength; }
- (void)setTextLength:(NSUInteger)value {
    _textLength = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKDOMNodeSnapshot: node_count=%lu>", (unsigned long)_nodeCount];
}
@end

@implementation WKDownload
// Progress and cancel count held real. No download runs.
- (id)init {
    self = [super init];
    if (self) { _progress = 0; _cancelCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (double)progress { return _progress; }
- (void)setProgress:(double)value {
    _progress = value;
}
- (NSUInteger)cancelCount { return _cancelCount; }
- (void)setCancelCount:(NSUInteger)value {
    _cancelCount = value;
}
- (void)cancel {
    _cancelCount++;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKDownload: progress=%f>", _progress];
}
@end

@implementation WKFindConfiguration
// Case and wrap flags held real. No find runs.
- (id)init {
    self = [super init];
    if (self) { _isCaseSensitive = NO; _wraps = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (BOOL)isCaseSensitive { return _isCaseSensitive; }
- (void)setIsCaseSensitive:(BOOL)value {
    _isCaseSensitive = value;
}
- (BOOL)wraps { return _wraps; }
- (void)setWraps:(BOOL)value {
    _wraps = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKFindConfiguration: is_case_sensitive=%d>", (int)_isCaseSensitive];
}
@end

@implementation WKFindResult
// Match count and found held real. No search is performed.
- (id)init {
    self = [super init];
    if (self) { _matchCount = 0; _isFound = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)matchCount { return _matchCount; }
- (void)setMatchCount:(NSUInteger)value {
    _matchCount = value;
}
- (BOOL)isFound { return _isFound; }
- (void)setIsFound:(BOOL)value {
    _isFound = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKFindResult: match_count=%lu>", (unsigned long)_matchCount];
}
@end

@implementation WKFormInfo
// Form value count and POST flag held real. No form is submitted.
- (id)init {
    self = [super init];
    if (self) { _formValueCount = 0; _isPost = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)formValueCount { return _formValueCount; }
- (void)setFormValueCount:(NSUInteger)value {
    _formValueCount = value;
}
- (BOOL)isPost { return _isPost; }
- (void)setIsPost:(BOOL)value {
    _isPost = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKFormInfo: form_value_count=%lu>", (unsigned long)_formValueCount];
}
@end

@implementation WKFrameInfo
// Main-frame flag and request length held real. No frame is loaded.
- (id)init {
    self = [super init];
    if (self) { _isMainFrame = NO; _requestLength = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (BOOL)isMainFrame { return _isMainFrame; }
- (void)setIsMainFrame:(BOOL)value {
    _isMainFrame = value;
}
- (NSUInteger)requestLength { return _requestLength; }
- (void)setRequestLength:(NSUInteger)value {
    _requestLength = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKFrameInfo: is_main_frame=%d>", (int)_isMainFrame];
}
@end

@implementation WKHTTPCookieStore
// Cookie and observer counts held real. No cookie is stored or fetched.
- (id)init {
    self = [super init];
    if (self) { _cookieCount = 0; _observerCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)cookieCount { return _cookieCount; }
- (void)setCookieCount:(NSUInteger)value {
    _cookieCount = value;
}
- (NSUInteger)observerCount { return _observerCount; }
- (void)setObserverCount:(NSUInteger)value {
    _observerCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKHTTPCookieStore: cookie_count=%lu>", (unsigned long)_cookieCount];
}
@end

@implementation WKImmersiveEnvironment
// Active flag and source frame length held real. No environment is presented.
- (id)init {
    self = [super init];
    if (self) { _isActive = NO; _sourceFrameLength = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (BOOL)isActive { return _isActive; }
- (void)setIsActive:(BOOL)value {
    _isActive = value;
}
- (NSUInteger)sourceFrameLength { return _sourceFrameLength; }
- (void)setSourceFrameLength:(NSUInteger)value {
    _sourceFrameLength = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKImmersiveEnvironment: is_active=%d>", (int)_isActive];
}
@end

@implementation WKJSHandle
// Source frame length and retained flag held real. No script object is held.
- (id)init {
    self = [super init];
    if (self) { _sourceFrameLength = 0; _isRetained = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)sourceFrameLength { return _sourceFrameLength; }
- (void)setSourceFrameLength:(NSUInteger)value {
    _sourceFrameLength = value;
}
- (BOOL)isRetained { return _isRetained; }
- (void)setIsRetained:(BOOL)value {
    _isRetained = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKJSHandle: source_frame_length=%lu>", (unsigned long)_sourceFrameLength];
}
@end

@implementation WKNavigationAction
// Navigation type, button number and download flag held real. No navigation is performed.
- (id)init {
    self = [super init];
    if (self) { _navigationType = 0; _buttonNumber = 0; _shouldPerformDownload = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)navigationType { return _navigationType; }
- (void)setNavigationType:(NSInteger)value {
    _navigationType = value;
}
- (NSInteger)buttonNumber { return _buttonNumber; }
- (void)setButtonNumber:(NSInteger)value {
    _buttonNumber = value;
}
- (BOOL)shouldPerformDownload { return _shouldPerformDownload; }
- (void)setShouldPerformDownload:(BOOL)value {
    _shouldPerformDownload = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKNavigationAction: navigation_type=%ld>", (long)_navigationType];
}
@end

@implementation WKNavigationResponse
// Main-frame and can-show-MIME flags held real. No response is loaded.
- (id)init {
    self = [super init];
    if (self) { _isForMainFrame = NO; _canShowMimeType = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (BOOL)isForMainFrame { return _isForMainFrame; }
- (void)setIsForMainFrame:(BOOL)value {
    _isForMainFrame = value;
}
- (BOOL)canShowMimeType { return _canShowMimeType; }
- (void)setCanShowMimeType:(BOOL)value {
    _canShowMimeType = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKNavigationResponse: is_for_main_frame=%d>", (int)_isForMainFrame];
}
@end

@implementation WKOpenPanelParameters
// Multiple-selection and directories flags held real. No panel is opened.
- (id)init {
    self = [super init];
    if (self) { _allowsMultipleSelection = NO; _allowsDirectories = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (BOOL)allowsMultipleSelection { return _allowsMultipleSelection; }
- (void)setAllowsMultipleSelection:(BOOL)value {
    _allowsMultipleSelection = value;
}
- (BOOL)allowsDirectories { return _allowsDirectories; }
- (void)setAllowsDirectories:(BOOL)value {
    _allowsDirectories = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKOpenPanelParameters: allows_multiple_selection=%d>", (int)_allowsMultipleSelection];
}
@end

@implementation WKPDFConfiguration
// Transparent-background flag and rect width held real. No PDF is created.
- (id)init {
    self = [super init];
    if (self) { _allowTransparentBackground = NO; _rectWidth = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (BOOL)allowTransparentBackground { return _allowTransparentBackground; }
- (void)setAllowTransparentBackground:(BOOL)value {
    _allowTransparentBackground = value;
}
- (double)rectWidth { return _rectWidth; }
- (void)setRectWidth:(double)value {
    _rectWidth = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKPDFConfiguration: allow_transparent_background=%d>", (int)_allowTransparentBackground];
}
@end

@implementation WKPreviewElementInfo
// Link length and has-image flag held real. No preview is shown.
- (id)init {
    self = [super init];
    if (self) { _linkLength = 0; _hasImage = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)linkLength { return _linkLength; }
- (void)setLinkLength:(NSUInteger)value {
    _linkLength = value;
}
- (BOOL)hasImage { return _hasImage; }
- (void)setHasImage:(BOOL)value {
    _hasImage = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKPreviewElementInfo: link_length=%lu>", (unsigned long)_linkLength];
}
@end

@implementation WKScriptMessage
// Name and body lengths held real. No message is delivered.
- (id)init {
    self = [super init];
    if (self) { _nameLength = 0; _bodyLength = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)nameLength { return _nameLength; }
- (void)setNameLength:(NSUInteger)value {
    _nameLength = value;
}
- (NSUInteger)bodyLength { return _bodyLength; }
- (void)setBodyLength:(NSUInteger)value {
    _bodyLength = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKScriptMessage: name_length=%lu>", (unsigned long)_nameLength];
}
@end

@implementation WKSecurityOrigin
// Host length and port held real. No origin is resolved.
- (id)init {
    self = [super init];
    if (self) { _hostLength = 0; _port = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)hostLength { return _hostLength; }
- (void)setHostLength:(NSUInteger)value {
    _hostLength = value;
}
- (NSInteger)port { return _port; }
- (void)setPort:(NSInteger)value {
    _port = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKSecurityOrigin: host_length=%lu>", (unsigned long)_hostLength];
}
@end

@implementation WKSnapshotConfiguration
// After-screen-updates flag and snapshot width held real. No snapshot is taken.
- (id)init {
    self = [super init];
    if (self) { _afterScreenUpdates = NO; _snapshotWidth = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (BOOL)afterScreenUpdates { return _afterScreenUpdates; }
- (void)setAfterScreenUpdates:(BOOL)value {
    _afterScreenUpdates = value;
}
- (double)snapshotWidth { return _snapshotWidth; }
- (void)setSnapshotWidth:(double)value {
    _snapshotWidth = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKSnapshotConfiguration: after_screen_updates=%d>", (int)_afterScreenUpdates];
}
@end

@implementation WKWebExtension
// Permission and content-script counts held real. No extension is loaded.
- (id)init {
    self = [super init];
    if (self) { _permissionCount = 0; _contentScriptCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)permissionCount { return _permissionCount; }
- (void)setPermissionCount:(NSUInteger)value {
    _permissionCount = value;
}
- (NSUInteger)contentScriptCount { return _contentScriptCount; }
- (void)setContentScriptCount:(NSUInteger)value {
    _contentScriptCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKWebExtension: permission_count=%lu>", (unsigned long)_permissionCount];
}
@end

@implementation WKWebExtensionContext
// Tab and window counts held real. No extension context is created.
- (id)init {
    self = [super init];
    if (self) { _tabCount = 0; _windowCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)tabCount { return _tabCount; }
- (void)setTabCount:(NSUInteger)value {
    _tabCount = value;
}
- (NSUInteger)windowCount { return _windowCount; }
- (void)setWindowCount:(NSUInteger)value {
    _windowCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKWebExtensionContext: tab_count=%lu>", (unsigned long)_tabCount];
}
@end

@implementation WKWebExtensionController
// Context count and loaded flag held real. No extension controller is loaded.
- (id)init {
    self = [super init];
    if (self) { _contextCount = 0; _loaded = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)contextCount { return _contextCount; }
- (void)setContextCount:(NSUInteger)value {
    _contextCount = value;
}
- (BOOL)loaded { return _loaded; }
- (void)setLoaded:(BOOL)value {
    _loaded = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKWebExtensionController: context_count=%lu>", (unsigned long)_contextCount];
}
@end

@implementation WKWebsiteDataRecord
// Data-type count and display-name length held real. No data record is read.
- (id)init {
    self = [super init];
    if (self) { _dataTypeCount = 0; _displayNameLength = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)dataTypeCount { return _dataTypeCount; }
- (void)setDataTypeCount:(NSUInteger)value {
    _dataTypeCount = value;
}
- (NSUInteger)displayNameLength { return _displayNameLength; }
- (void)setDisplayNameLength:(NSUInteger)value {
    _displayNameLength = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKWebsiteDataRecord: data_type_count=%lu>", (unsigned long)_dataTypeCount];
}
@end

@implementation WKWindowFeatures
// Allows-resizing and status-bar-visible flags held real. No window is opened.
- (id)init {
    self = [super init];
    if (self) { _allowsResizing = NO; _statusBarVisible = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (BOOL)allowsResizing { return _allowsResizing; }
- (void)setAllowsResizing:(BOOL)value {
    _allowsResizing = value;
}
- (BOOL)statusBarVisible { return _statusBarVisible; }
- (void)setStatusBarVisible:(BOOL)value {
    _statusBarVisible = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WKWindowFeatures: allows_resizing=%d>", (int)_allowsResizing];
}
@end

@implementation WebArchive
// Subresource count and main-resource length held real. No archive is loaded.
- (id)init {
    self = [super init];
    if (self) { _subresourceCount = 0; _mainResourceLength = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)subresourceCount { return _subresourceCount; }
- (void)setSubresourceCount:(NSUInteger)value {
    _subresourceCount = value;
}
- (NSUInteger)mainResourceLength { return _mainResourceLength; }
- (void)setMainResourceLength:(NSUInteger)value {
    _mainResourceLength = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WebArchive: subresource_count=%lu>", (unsigned long)_subresourceCount];
}
@end

@implementation WebBackForwardList
// Back and forward item counts held real. No navigation is performed.
- (id)init {
    self = [super init];
    if (self) { _backItemCount = 0; _forwardItemCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)backItemCount { return _backItemCount; }
- (void)setBackItemCount:(NSUInteger)value {
    _backItemCount = value;
}
- (NSUInteger)forwardItemCount { return _forwardItemCount; }
- (void)setForwardItemCount:(NSUInteger)value {
    _forwardItemCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WebBackForwardList: back_item_count=%lu>", (unsigned long)_backItemCount];
}
@end

@implementation WebDataSource
// Resource count and loading flag held real. No data is loaded.
- (id)init {
    self = [super init];
    if (self) { _resourceCount = 0; _loading = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)resourceCount { return _resourceCount; }
- (void)setResourceCount:(NSUInteger)value {
    _resourceCount = value;
}
- (BOOL)loading { return _loading; }
- (void)setLoading:(BOOL)value {
    _loading = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WebDataSource: resource_count=%lu>", (unsigned long)_resourceCount];
}
@end

@implementation WebFrame
// Child-frame and load counts held real. No frame is rendered.
- (id)init {
    self = [super init];
    if (self) { _childFrameCount = 0; _loadCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)childFrameCount { return _childFrameCount; }
- (void)setChildFrameCount:(NSUInteger)value {
    _childFrameCount = value;
}
- (NSUInteger)loadCount { return _loadCount; }
- (void)setLoadCount:(NSUInteger)value {
    _loadCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WebFrame: child_frame_count=%lu>", (unsigned long)_childFrameCount];
}
@end

@implementation WebHistory
// Item and visited counts held real. No history is read or written.
- (id)init {
    self = [super init];
    if (self) { _itemCount = 0; _visitedCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)itemCount { return _itemCount; }
- (void)setItemCount:(NSUInteger)value {
    _itemCount = value;
}
- (NSUInteger)visitedCount { return _visitedCount; }
- (void)setVisitedCount:(NSUInteger)value {
    _visitedCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WebHistory: item_count=%lu>", (unsigned long)_itemCount];
}
@end

@implementation WebHistoryItem
// Visit count and last-visit day held real. No history is read or written.
- (id)init {
    self = [super init];
    if (self) { _visitCount = 0; _lastVisitDay = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)visitCount { return _visitCount; }
- (void)setVisitCount:(NSUInteger)value {
    _visitCount = value;
}
- (NSInteger)lastVisitDay { return _lastVisitDay; }
- (void)setLastVisitDay:(NSInteger)value {
    _lastVisitDay = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WebHistoryItem: visit_count=%lu>", (unsigned long)_visitCount];
}
@end

@implementation WebPreferences
// Minimum font size and loads-images flag held real. No preferences are applied.
- (id)init {
    self = [super init];
    if (self) { _minimumFontSize = 0; _loadsImagesAutomatically = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (double)minimumFontSize { return _minimumFontSize; }
- (void)setMinimumFontSize:(double)value {
    _minimumFontSize = value;
}
- (BOOL)loadsImagesAutomatically { return _loadsImagesAutomatically; }
- (void)setLoadsImagesAutomatically:(BOOL)value {
    _loadsImagesAutomatically = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WebPreferences: minimum_font_size=%f>", (double)_minimumFontSize];
}
@end

@implementation WebResource
// Data and frame-name lengths held real. No resource is loaded.
- (id)init {
    self = [super init];
    if (self) { _dataLength = 0; _frameNameLength = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)dataLength { return _dataLength; }
- (void)setDataLength:(NSUInteger)value {
    _dataLength = value;
}
- (NSUInteger)frameNameLength { return _frameNameLength; }
- (void)setFrameNameLength:(NSUInteger)value {
    _frameNameLength = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WebResource: data_length=%lu>", (unsigned long)_dataLength];
}
@end

@implementation WebScriptObject
// Key and exception counts held real. No script is evaluated.
- (id)init {
    self = [super init];
    if (self) { _keyCount = 0; _exceptionCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)keyCount { return _keyCount; }
- (void)setKeyCount:(NSUInteger)value {
    _keyCount = value;
}
- (NSUInteger)exceptionCount { return _exceptionCount; }
- (void)setExceptionCount:(NSUInteger)value {
    _exceptionCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WebScriptObject: key_count=%lu>", (unsigned long)_keyCount];
}
@end

@implementation WebUndefined
// Undefined flag and placeholder count held real. No script is evaluated.
- (id)init {
    self = [super init];
    if (self) { _isUndefined = NO; _placeholderCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (BOOL)isUndefined { return _isUndefined; }
- (void)setIsUndefined:(BOOL)value {
    _isUndefined = value;
}
- (NSUInteger)placeholderCount { return _placeholderCount; }
- (void)setPlaceholderCount:(NSUInteger)value {
    _placeholderCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WebUndefined: is_undefined=%d>", (int)_isUndefined];
}
@end
