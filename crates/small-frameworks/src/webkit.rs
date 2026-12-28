//! WebKit (gate widening).
//!
//! Values held real as set; no device service is
//! performed or faked.

/// A `WKContentRuleList`: rule count and enabled flag held real as set. No content rules are compiled or applied.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKContentRuleList {
    rule_count: usize,
    is_enabled: bool,
}

impl WKContentRuleList {
    pub fn new() -> Self { Self::default() }
    pub fn set_rule_count(&mut self, value: usize) {
        self.rule_count = value;
    }
    pub fn rule_count(&self) -> usize { self.rule_count }
    pub fn set_is_enabled(&mut self, value: bool) {
        self.is_enabled = value;
    }
    pub fn is_enabled(&self) -> bool { self.is_enabled }
    pub fn description(&self) -> String {
        format!("<WKContentRuleList: rule_count={}>", self.rule_count)
    }
}

/// A `WKContentRuleListStore`: stored list count and lookup count held real as set/called. No rule list is stored or compiled.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKContentRuleListStore {
    stored_count: usize,
    lookup_count: usize,
}

impl WKContentRuleListStore {
    pub fn new() -> Self { Self::default() }
    pub fn set_stored_count(&mut self, value: usize) {
        self.stored_count = value;
    }
    pub fn stored_count(&self) -> usize { self.stored_count }
    pub fn set_lookup_count(&mut self, value: usize) {
        self.lookup_count = value;
    }
    pub fn lookup_count(&self) -> usize { self.lookup_count }
    pub fn lookup(&mut self) -> bool {
        self.lookup_count += 1;
        false
    }
    pub fn description(&self) -> String {
        format!("<WKContentRuleListStore: stored_count={}>", self.stored_count)
    }
}

/// A `WKContentWorld`: script count and isolated flag held real as set. No script world is created or run.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKContentWorld {
    script_count: usize,
    is_isolated: bool,
}

impl WKContentWorld {
    pub fn new() -> Self { Self::default() }
    pub fn set_script_count(&mut self, value: usize) {
        self.script_count = value;
    }
    pub fn script_count(&self) -> usize { self.script_count }
    pub fn set_is_isolated(&mut self, value: bool) {
        self.is_isolated = value;
    }
    pub fn is_isolated(&self) -> bool { self.is_isolated }
    pub fn description(&self) -> String {
        format!("<WKContentWorld: script_count={}>", self.script_count)
    }
}

/// A `WKContextMenuElementInfo`: link length and image flag held real as set. No context menu is presented.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKContextMenuElementInfo {
    link_length: usize,
    has_image: bool,
}

impl WKContextMenuElementInfo {
    pub fn new() -> Self { Self::default() }
    pub fn set_link_length(&mut self, value: usize) {
        self.link_length = value;
    }
    pub fn link_length(&self) -> usize { self.link_length }
    pub fn set_has_image(&mut self, value: bool) {
        self.has_image = value;
    }
    pub fn has_image(&self) -> bool { self.has_image }
    pub fn description(&self) -> String {
        format!("<WKContextMenuElementInfo: link_length={}>", self.link_length)
    }
}

/// A `WKDOMNodeSnapshot`: node count and text length held real as set. No DOM is snapshotted.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKDOMNodeSnapshot {
    node_count: usize,
    text_length: usize,
}

impl WKDOMNodeSnapshot {
    pub fn new() -> Self { Self::default() }
    pub fn set_node_count(&mut self, value: usize) {
        self.node_count = value;
    }
    pub fn node_count(&self) -> usize { self.node_count }
    pub fn set_text_length(&mut self, value: usize) {
        self.text_length = value;
    }
    pub fn text_length(&self) -> usize { self.text_length }
    pub fn description(&self) -> String {
        format!("<WKDOMNodeSnapshot: node_count={}>", self.node_count)
    }
}

/// A `WKDownload`: progress fraction and cancel count held real as set/called. No download runs.
#[derive(Debug, Clone, Default, PartialEq, )]
pub struct WKDownload {
    progress: f64,
    cancel_count: usize,
}

impl WKDownload {
    pub fn new() -> Self { Self::default() }
    pub fn set_progress(&mut self, value: f64) {
        self.progress = value;
    }
    pub fn progress(&self) -> f64 { self.progress }
    pub fn set_cancel_count(&mut self, value: usize) {
        self.cancel_count = value;
    }
    pub fn cancel_count(&self) -> usize { self.cancel_count }
    pub fn cancel(&mut self) {
        self.cancel_count += 1;
    }
    pub fn description(&self) -> String {
        format!("<WKDownload: progress={}>", self.progress)
    }
}

/// A `WKFindConfiguration`: case sensitivity and wrap flags held real as set. No find runs.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKFindConfiguration {
    is_case_sensitive: bool,
    wraps: bool,
}

impl WKFindConfiguration {
    pub fn new() -> Self { Self::default() }
    pub fn set_is_case_sensitive(&mut self, value: bool) {
        self.is_case_sensitive = value;
    }
    pub fn is_case_sensitive(&self) -> bool { self.is_case_sensitive }
    pub fn set_wraps(&mut self, value: bool) {
        self.wraps = value;
    }
    pub fn wraps(&self) -> bool { self.wraps }
    pub fn description(&self) -> String {
        format!("<WKFindConfiguration: is_case_sensitive={}>", self.is_case_sensitive)
    }
}

/// A `WKFindResult`: match count and found flag held real as set. No search is performed.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKFindResult {
    match_count: usize,
    is_found: bool,
}

impl WKFindResult {
    pub fn new() -> Self { Self::default() }
    pub fn set_match_count(&mut self, value: usize) {
        self.match_count = value;
    }
    pub fn match_count(&self) -> usize { self.match_count }
    pub fn set_is_found(&mut self, value: bool) {
        self.is_found = value;
    }
    pub fn is_found(&self) -> bool { self.is_found }
    pub fn description(&self) -> String {
        format!("<WKFindResult: match_count={}>", self.match_count)
    }
}

/// A `WKFormInfo`: form value count and POST flag held real as set. No form is submitted.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKFormInfo {
    form_value_count: usize,
    is_post: bool,
}

impl WKFormInfo {
    pub fn new() -> Self { Self::default() }
    pub fn set_form_value_count(&mut self, value: usize) {
        self.form_value_count = value;
    }
    pub fn form_value_count(&self) -> usize { self.form_value_count }
    pub fn set_is_post(&mut self, value: bool) {
        self.is_post = value;
    }
    pub fn is_post(&self) -> bool { self.is_post }
    pub fn description(&self) -> String {
        format!("<WKFormInfo: form_value_count={}>", self.form_value_count)
    }
}

/// A `WKFrameInfo`: main-frame flag and request length held real as set. No frame is loaded.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKFrameInfo {
    is_main_frame: bool,
    request_length: usize,
}

impl WKFrameInfo {
    pub fn new() -> Self { Self::default() }
    pub fn set_is_main_frame(&mut self, value: bool) {
        self.is_main_frame = value;
    }
    pub fn is_main_frame(&self) -> bool { self.is_main_frame }
    pub fn set_request_length(&mut self, value: usize) {
        self.request_length = value;
    }
    pub fn request_length(&self) -> usize { self.request_length }
    pub fn description(&self) -> String {
        format!("<WKFrameInfo: is_main_frame={}>", self.is_main_frame)
    }
}

/// A `WKHTTPCookieStore`: cookie and observer counts held real as set. No cookie is stored or fetched.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKHTTPCookieStore {
    cookie_count: usize,
    observer_count: usize,
}

impl WKHTTPCookieStore {
    pub fn new() -> Self { Self::default() }
    pub fn set_cookie_count(&mut self, value: usize) {
        self.cookie_count = value;
    }
    pub fn cookie_count(&self) -> usize { self.cookie_count }
    pub fn set_observer_count(&mut self, value: usize) {
        self.observer_count = value;
    }
    pub fn observer_count(&self) -> usize { self.observer_count }
    pub fn description(&self) -> String {
        format!("<WKHTTPCookieStore: cookie_count={}>", self.cookie_count)
    }
}

/// A `WKImmersiveEnvironment`: active flag and source frame length held real as set. No environment is presented.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKImmersiveEnvironment {
    is_active: bool,
    source_frame_length: usize,
}

impl WKImmersiveEnvironment {
    pub fn new() -> Self { Self::default() }
    pub fn set_is_active(&mut self, value: bool) {
        self.is_active = value;
    }
    pub fn is_active(&self) -> bool { self.is_active }
    pub fn set_source_frame_length(&mut self, value: usize) {
        self.source_frame_length = value;
    }
    pub fn source_frame_length(&self) -> usize { self.source_frame_length }
    pub fn description(&self) -> String {
        format!("<WKImmersiveEnvironment: is_active={}>", self.is_active)
    }
}

/// A `WKJSHandle`: source frame length and retained flag held real as set. No script object is held.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKJSHandle {
    source_frame_length: usize,
    is_retained: bool,
}

impl WKJSHandle {
    pub fn new() -> Self { Self::default() }
    pub fn set_source_frame_length(&mut self, value: usize) {
        self.source_frame_length = value;
    }
    pub fn source_frame_length(&self) -> usize { self.source_frame_length }
    pub fn set_is_retained(&mut self, value: bool) {
        self.is_retained = value;
    }
    pub fn is_retained(&self) -> bool { self.is_retained }
    pub fn description(&self) -> String {
        format!("<WKJSHandle: source_frame_length={}>", self.source_frame_length)
    }
}

/// A `WKNavigationAction`: navigation type, button number and download flag held real as set. No navigation is performed.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKNavigationAction {
    navigation_type: i64,
    button_number: i64,
    should_perform_download: bool,
}

impl WKNavigationAction {
    pub fn new() -> Self { Self::default() }
    pub fn set_navigation_type(&mut self, value: i64) {
        self.navigation_type = value;
    }
    pub fn navigation_type(&self) -> i64 { self.navigation_type }
    pub fn set_button_number(&mut self, value: i64) {
        self.button_number = value;
    }
    pub fn button_number(&self) -> i64 { self.button_number }
    pub fn set_should_perform_download(&mut self, value: bool) {
        self.should_perform_download = value;
    }
    pub fn should_perform_download(&self) -> bool { self.should_perform_download }
    pub fn description(&self) -> String {
        format!("<WKNavigationAction: navigation_type={}>", self.navigation_type)
    }
}

/// A `WKNavigationResponse`: main-frame and can-show-MIME flags held real as set. No response is loaded.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKNavigationResponse {
    is_for_main_frame: bool,
    can_show_mime_type: bool,
}

impl WKNavigationResponse {
    pub fn new() -> Self { Self::default() }
    pub fn set_is_for_main_frame(&mut self, value: bool) {
        self.is_for_main_frame = value;
    }
    pub fn is_for_main_frame(&self) -> bool { self.is_for_main_frame }
    pub fn set_can_show_mime_type(&mut self, value: bool) {
        self.can_show_mime_type = value;
    }
    pub fn can_show_mime_type(&self) -> bool { self.can_show_mime_type }
    pub fn description(&self) -> String {
        format!("<WKNavigationResponse: is_for_main_frame={}>", self.is_for_main_frame)
    }
}

/// A `WKOpenPanelParameters`: multiple-selection and directories flags held real as set. No panel is opened.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKOpenPanelParameters {
    allows_multiple_selection: bool,
    allows_directories: bool,
}

impl WKOpenPanelParameters {
    pub fn new() -> Self { Self::default() }
    pub fn set_allows_multiple_selection(&mut self, value: bool) {
        self.allows_multiple_selection = value;
    }
    pub fn allows_multiple_selection(&self) -> bool { self.allows_multiple_selection }
    pub fn set_allows_directories(&mut self, value: bool) {
        self.allows_directories = value;
    }
    pub fn allows_directories(&self) -> bool { self.allows_directories }
    pub fn description(&self) -> String {
        format!("<WKOpenPanelParameters: allows_multiple_selection={}>", self.allows_multiple_selection)
    }
}

/// A `WKPDFConfiguration`: transparent-background flag and rect width held real as set. No PDF is created.
#[derive(Debug, Clone, Default, PartialEq, )]
pub struct WKPDFConfiguration {
    allow_transparent_background: bool,
    rect_width: f64,
}

impl WKPDFConfiguration {
    pub fn new() -> Self { Self::default() }
    pub fn set_allow_transparent_background(&mut self, value: bool) {
        self.allow_transparent_background = value;
    }
    pub fn allow_transparent_background(&self) -> bool { self.allow_transparent_background }
    pub fn set_rect_width(&mut self, value: f64) {
        self.rect_width = value;
    }
    pub fn rect_width(&self) -> f64 { self.rect_width }
    pub fn description(&self) -> String {
        format!("<WKPDFConfiguration: allow_transparent_background={}>", self.allow_transparent_background)
    }
}

/// A `WKPreviewElementInfo`: link length and has-image flag held real as set. No preview is shown.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKPreviewElementInfo {
    link_length: usize,
    has_image: bool,
}

impl WKPreviewElementInfo {
    pub fn new() -> Self { Self::default() }
    pub fn set_link_length(&mut self, value: usize) {
        self.link_length = value;
    }
    pub fn link_length(&self) -> usize { self.link_length }
    pub fn set_has_image(&mut self, value: bool) {
        self.has_image = value;
    }
    pub fn has_image(&self) -> bool { self.has_image }
    pub fn description(&self) -> String {
        format!("<WKPreviewElementInfo: link_length={}>", self.link_length)
    }
}

/// A `WKScriptMessage`: name and body lengths held real as set. No message is delivered.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKScriptMessage {
    name_length: usize,
    body_length: usize,
}

impl WKScriptMessage {
    pub fn new() -> Self { Self::default() }
    pub fn set_name_length(&mut self, value: usize) {
        self.name_length = value;
    }
    pub fn name_length(&self) -> usize { self.name_length }
    pub fn set_body_length(&mut self, value: usize) {
        self.body_length = value;
    }
    pub fn body_length(&self) -> usize { self.body_length }
    pub fn description(&self) -> String {
        format!("<WKScriptMessage: name_length={}>", self.name_length)
    }
}

/// A `WKSecurityOrigin`: host length and port held real as set. No origin is resolved.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKSecurityOrigin {
    host_length: usize,
    port: i64,
}

impl WKSecurityOrigin {
    pub fn new() -> Self { Self::default() }
    pub fn set_host_length(&mut self, value: usize) {
        self.host_length = value;
    }
    pub fn host_length(&self) -> usize { self.host_length }
    pub fn set_port(&mut self, value: i64) {
        self.port = value;
    }
    pub fn port(&self) -> i64 { self.port }
    pub fn description(&self) -> String {
        format!("<WKSecurityOrigin: host_length={}>", self.host_length)
    }
}

/// A `WKSnapshotConfiguration`: after-screen-updates flag and snapshot width held real as set. No snapshot is taken.
#[derive(Debug, Clone, Default, PartialEq, )]
pub struct WKSnapshotConfiguration {
    after_screen_updates: bool,
    snapshot_width: f64,
}

impl WKSnapshotConfiguration {
    pub fn new() -> Self { Self::default() }
    pub fn set_after_screen_updates(&mut self, value: bool) {
        self.after_screen_updates = value;
    }
    pub fn after_screen_updates(&self) -> bool { self.after_screen_updates }
    pub fn set_snapshot_width(&mut self, value: f64) {
        self.snapshot_width = value;
    }
    pub fn snapshot_width(&self) -> f64 { self.snapshot_width }
    pub fn description(&self) -> String {
        format!("<WKSnapshotConfiguration: after_screen_updates={}>", self.after_screen_updates)
    }
}

/// A `WKWebExtension`: permission and content-script counts held real as set. No extension is loaded.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKWebExtension {
    permission_count: usize,
    content_script_count: usize,
}

impl WKWebExtension {
    pub fn new() -> Self { Self::default() }
    pub fn set_permission_count(&mut self, value: usize) {
        self.permission_count = value;
    }
    pub fn permission_count(&self) -> usize { self.permission_count }
    pub fn set_content_script_count(&mut self, value: usize) {
        self.content_script_count = value;
    }
    pub fn content_script_count(&self) -> usize { self.content_script_count }
    pub fn description(&self) -> String {
        format!("<WKWebExtension: permission_count={}>", self.permission_count)
    }
}

/// A `WKWebExtensionContext`: tab and window counts held real as set. No extension context is created.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKWebExtensionContext {
    tab_count: usize,
    window_count: usize,
}

impl WKWebExtensionContext {
    pub fn new() -> Self { Self::default() }
    pub fn set_tab_count(&mut self, value: usize) {
        self.tab_count = value;
    }
    pub fn tab_count(&self) -> usize { self.tab_count }
    pub fn set_window_count(&mut self, value: usize) {
        self.window_count = value;
    }
    pub fn window_count(&self) -> usize { self.window_count }
    pub fn description(&self) -> String {
        format!("<WKWebExtensionContext: tab_count={}>", self.tab_count)
    }
}

/// A `WKWebExtensionController`: context count and loaded flag held real as set. No extension controller is loaded.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKWebExtensionController {
    context_count: usize,
    loaded: bool,
}

impl WKWebExtensionController {
    pub fn new() -> Self { Self::default() }
    pub fn set_context_count(&mut self, value: usize) {
        self.context_count = value;
    }
    pub fn context_count(&self) -> usize { self.context_count }
    pub fn set_loaded(&mut self, value: bool) {
        self.loaded = value;
    }
    pub fn loaded(&self) -> bool { self.loaded }
    pub fn description(&self) -> String {
        format!("<WKWebExtensionController: context_count={}>", self.context_count)
    }
}

/// A `WKWebsiteDataRecord`: data-type count and display-name length held real as set. No data record is read.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKWebsiteDataRecord {
    data_type_count: usize,
    display_name_length: usize,
}

impl WKWebsiteDataRecord {
    pub fn new() -> Self { Self::default() }
    pub fn set_data_type_count(&mut self, value: usize) {
        self.data_type_count = value;
    }
    pub fn data_type_count(&self) -> usize { self.data_type_count }
    pub fn set_display_name_length(&mut self, value: usize) {
        self.display_name_length = value;
    }
    pub fn display_name_length(&self) -> usize { self.display_name_length }
    pub fn description(&self) -> String {
        format!("<WKWebsiteDataRecord: data_type_count={}>", self.data_type_count)
    }
}

/// A `WKWindowFeatures`: allows-resizing and status-bar-visible flags held real as set. No window is opened.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WKWindowFeatures {
    allows_resizing: bool,
    status_bar_visible: bool,
}

impl WKWindowFeatures {
    pub fn new() -> Self { Self::default() }
    pub fn set_allows_resizing(&mut self, value: bool) {
        self.allows_resizing = value;
    }
    pub fn allows_resizing(&self) -> bool { self.allows_resizing }
    pub fn set_status_bar_visible(&mut self, value: bool) {
        self.status_bar_visible = value;
    }
    pub fn status_bar_visible(&self) -> bool { self.status_bar_visible }
    pub fn description(&self) -> String {
        format!("<WKWindowFeatures: allows_resizing={}>", self.allows_resizing)
    }
}

/// A `WebArchive`: subresource count and main-resource length held real as set. No archive is loaded.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WebArchive {
    subresource_count: usize,
    main_resource_length: usize,
}

impl WebArchive {
    pub fn new() -> Self { Self::default() }
    pub fn set_subresource_count(&mut self, value: usize) {
        self.subresource_count = value;
    }
    pub fn subresource_count(&self) -> usize { self.subresource_count }
    pub fn set_main_resource_length(&mut self, value: usize) {
        self.main_resource_length = value;
    }
    pub fn main_resource_length(&self) -> usize { self.main_resource_length }
    pub fn description(&self) -> String {
        format!("<WebArchive: subresource_count={}>", self.subresource_count)
    }
}

/// A `WebBackForwardList`: back and forward item counts held real as set. No navigation is performed.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WebBackForwardList {
    back_item_count: usize,
    forward_item_count: usize,
}

impl WebBackForwardList {
    pub fn new() -> Self { Self::default() }
    pub fn set_back_item_count(&mut self, value: usize) {
        self.back_item_count = value;
    }
    pub fn back_item_count(&self) -> usize { self.back_item_count }
    pub fn set_forward_item_count(&mut self, value: usize) {
        self.forward_item_count = value;
    }
    pub fn forward_item_count(&self) -> usize { self.forward_item_count }
    pub fn description(&self) -> String {
        format!("<WebBackForwardList: back_item_count={}>", self.back_item_count)
    }
}

/// A `WebDataSource`: resource count and loading flag held real as set. No data is loaded.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WebDataSource {
    resource_count: usize,
    loading: bool,
}

impl WebDataSource {
    pub fn new() -> Self { Self::default() }
    pub fn set_resource_count(&mut self, value: usize) {
        self.resource_count = value;
    }
    pub fn resource_count(&self) -> usize { self.resource_count }
    pub fn set_loading(&mut self, value: bool) {
        self.loading = value;
    }
    pub fn loading(&self) -> bool { self.loading }
    pub fn description(&self) -> String {
        format!("<WebDataSource: resource_count={}>", self.resource_count)
    }
}

/// A `WebFrame`: child-frame and load counts held real as set. No frame is rendered.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WebFrame {
    child_frame_count: usize,
    load_count: usize,
}

impl WebFrame {
    pub fn new() -> Self { Self::default() }
    pub fn set_child_frame_count(&mut self, value: usize) {
        self.child_frame_count = value;
    }
    pub fn child_frame_count(&self) -> usize { self.child_frame_count }
    pub fn set_load_count(&mut self, value: usize) {
        self.load_count = value;
    }
    pub fn load_count(&self) -> usize { self.load_count }
    pub fn description(&self) -> String {
        format!("<WebFrame: child_frame_count={}>", self.child_frame_count)
    }
}

/// A `WebHistory`: item and visited counts held real as set. No history is read or written.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WebHistory {
    item_count: usize,
    visited_count: usize,
}

impl WebHistory {
    pub fn new() -> Self { Self::default() }
    pub fn set_item_count(&mut self, value: usize) {
        self.item_count = value;
    }
    pub fn item_count(&self) -> usize { self.item_count }
    pub fn set_visited_count(&mut self, value: usize) {
        self.visited_count = value;
    }
    pub fn visited_count(&self) -> usize { self.visited_count }
    pub fn description(&self) -> String {
        format!("<WebHistory: item_count={}>", self.item_count)
    }
}

/// A `WebHistoryItem`: visit count and last-visit day held real as set. No history is read or written.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WebHistoryItem {
    visit_count: usize,
    last_visit_day: i64,
}

impl WebHistoryItem {
    pub fn new() -> Self { Self::default() }
    pub fn set_visit_count(&mut self, value: usize) {
        self.visit_count = value;
    }
    pub fn visit_count(&self) -> usize { self.visit_count }
    pub fn set_last_visit_day(&mut self, value: i64) {
        self.last_visit_day = value;
    }
    pub fn last_visit_day(&self) -> i64 { self.last_visit_day }
    pub fn description(&self) -> String {
        format!("<WebHistoryItem: visit_count={}>", self.visit_count)
    }
}

/// A `WebPreferences`: minimum font size and loads-images flag held real as set. No preferences are applied.
#[derive(Debug, Clone, Default, PartialEq, )]
pub struct WebPreferences {
    minimum_font_size: f64,
    loads_images_automatically: bool,
}

impl WebPreferences {
    pub fn new() -> Self { Self::default() }
    pub fn set_minimum_font_size(&mut self, value: f64) {
        self.minimum_font_size = value;
    }
    pub fn minimum_font_size(&self) -> f64 { self.minimum_font_size }
    pub fn set_loads_images_automatically(&mut self, value: bool) {
        self.loads_images_automatically = value;
    }
    pub fn loads_images_automatically(&self) -> bool { self.loads_images_automatically }
    pub fn description(&self) -> String {
        format!("<WebPreferences: minimum_font_size={}>", self.minimum_font_size)
    }
}

/// A `WebResource`: data and frame-name lengths held real as set. No resource is loaded.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WebResource {
    data_length: usize,
    frame_name_length: usize,
}

impl WebResource {
    pub fn new() -> Self { Self::default() }
    pub fn set_data_length(&mut self, value: usize) {
        self.data_length = value;
    }
    pub fn data_length(&self) -> usize { self.data_length }
    pub fn set_frame_name_length(&mut self, value: usize) {
        self.frame_name_length = value;
    }
    pub fn frame_name_length(&self) -> usize { self.frame_name_length }
    pub fn description(&self) -> String {
        format!("<WebResource: data_length={}>", self.data_length)
    }
}

/// A `WebScriptObject`: key and exception counts held real as set. No script is evaluated.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WebScriptObject {
    key_count: usize,
    exception_count: usize,
}

impl WebScriptObject {
    pub fn new() -> Self { Self::default() }
    pub fn set_key_count(&mut self, value: usize) {
        self.key_count = value;
    }
    pub fn key_count(&self) -> usize { self.key_count }
    pub fn set_exception_count(&mut self, value: usize) {
        self.exception_count = value;
    }
    pub fn exception_count(&self) -> usize { self.exception_count }
    pub fn description(&self) -> String {
        format!("<WebScriptObject: key_count={}>", self.key_count)
    }
}

/// A `WebUndefined`: undefined flag and placeholder count held real as set. No script is evaluated.
#[derive(Debug, Clone, Default, PartialEq, Eq, )]
pub struct WebUndefined {
    is_undefined: bool,
    placeholder_count: usize,
}

impl WebUndefined {
    pub fn new() -> Self { Self::default() }
    pub fn set_is_undefined(&mut self, value: bool) {
        self.is_undefined = value;
    }
    pub fn is_undefined(&self) -> bool { self.is_undefined }
    pub fn set_placeholder_count(&mut self, value: usize) {
        self.placeholder_count = value;
    }
    pub fn placeholder_count(&self) -> usize { self.placeholder_count }
    pub fn description(&self) -> String {
        format!("<WebUndefined: is_undefined={}>", self.is_undefined)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_rule_list_and_store_hold_real_values() {
        let mut list = WKContentRuleList::new();
        assert_eq!(list.rule_count(), 0);
        assert_eq!(list.is_enabled(), false);
        list.set_rule_count(12);
        assert_eq!(list.rule_count(), 12);
        list.set_is_enabled(true);
        assert_eq!(list.is_enabled(), true);
        assert!(list.description().contains("WKContentRuleList"));

        let mut store = WKContentRuleListStore::new();
        assert_eq!(store.stored_count(), 0);
        assert_eq!(store.lookup_count(), 0);
        store.set_stored_count(2);
        assert_eq!(store.stored_count(), 2);
        assert!(!store.lookup());
        assert_eq!(store.lookup_count(), 1);
        assert!(store.description().contains("WKContentRuleListStore"));
    }

    #[test]
    fn content_world_and_context_menu_info_hold_real_values() {
        let mut world = WKContentWorld::new();
        assert_eq!(world.script_count(), 0);
        assert_eq!(world.is_isolated(), false);
        world.set_script_count(7);
        assert_eq!(world.script_count(), 7);
        world.set_is_isolated(true);
        assert_eq!(world.is_isolated(), true);
        assert!(world.description().contains("WKContentWorld"));

        let mut info = WKContextMenuElementInfo::new();
        assert_eq!(info.link_length(), 0);
        assert_eq!(info.has_image(), false);
        info.set_link_length(24);
        assert_eq!(info.link_length(), 24);
        info.set_has_image(true);
        assert_eq!(info.has_image(), true);
        assert!(info.description().contains("WKContextMenuElementInfo"));
    }

    #[test]
    fn dom_snapshot_and_download_hold_real_values() {
        let mut snapshot = WKDOMNodeSnapshot::new();
        assert_eq!(snapshot.node_count(), 0);
        assert_eq!(snapshot.text_length(), 0);
        snapshot.set_node_count(42);
        assert_eq!(snapshot.node_count(), 42);
        snapshot.set_text_length(128);
        assert_eq!(snapshot.text_length(), 128);
        assert!(snapshot.description().contains("WKDOMNodeSnapshot"));

        let mut download = WKDownload::new();
        assert_eq!(download.progress(), 0.0);
        assert_eq!(download.cancel_count(), 0);
        download.set_progress(0.75);
        assert_eq!(download.progress(), 0.75);
        download.cancel();
        assert_eq!(download.cancel_count(), 1);
        assert!(download.description().contains("WKDownload"));
    }

    #[test]
    fn find_configuration_and_result_hold_real_values() {
        let mut config = WKFindConfiguration::new();
        assert_eq!(config.is_case_sensitive(), false);
        assert_eq!(config.wraps(), false);
        config.set_is_case_sensitive(true);
        assert_eq!(config.is_case_sensitive(), true);
        config.set_wraps(true);
        assert_eq!(config.wraps(), true);
        assert!(config.description().contains("WKFindConfiguration"));

        let mut result = WKFindResult::new();
        assert_eq!(result.match_count(), 0);
        assert_eq!(result.is_found(), false);
        result.set_match_count(9);
        assert_eq!(result.match_count(), 9);
        result.set_is_found(true);
        assert_eq!(result.is_found(), true);
        assert!(result.description().contains("WKFindResult"));
    }

    #[test]
    fn form_info_and_frame_info_hold_real_values() {
        let mut form = WKFormInfo::new();
        assert_eq!(form.form_value_count(), 0);
        assert_eq!(form.is_post(), false);
        form.set_form_value_count(3);
        assert_eq!(form.form_value_count(), 3);
        form.set_is_post(true);
        assert_eq!(form.is_post(), true);
        assert!(form.description().contains("WKFormInfo"));

        let mut frame = WKFrameInfo::new();
        assert_eq!(frame.is_main_frame(), false);
        assert_eq!(frame.request_length(), 0);
        frame.set_is_main_frame(true);
        assert_eq!(frame.is_main_frame(), true);
        frame.set_request_length(24);
        assert_eq!(frame.request_length(), 24);
        assert!(frame.description().contains("WKFrameInfo"));
    }

    #[test]
    fn http_cookie_store_and_immersive_environment_hold_real_values() {
        let mut store = WKHTTPCookieStore::new();
        assert_eq!(store.cookie_count(), 0);
        assert_eq!(store.observer_count(), 0);
        store.set_cookie_count(5);
        assert_eq!(store.cookie_count(), 5);
        store.set_observer_count(2);
        assert_eq!(store.observer_count(), 2);
        assert!(store.description().contains("WKHTTPCookieStore"));

        let mut environment = WKImmersiveEnvironment::new();
        assert_eq!(environment.is_active(), false);
        assert_eq!(environment.source_frame_length(), 0);
        environment.set_is_active(true);
        assert_eq!(environment.is_active(), true);
        environment.set_source_frame_length(18);
        assert_eq!(environment.source_frame_length(), 18);
        assert!(environment.description().contains("WKImmersiveEnvironment"));
    }

    #[test]
    fn js_handle_and_navigation_action_hold_real_values() {
        let mut handle = WKJSHandle::new();
        assert_eq!(handle.source_frame_length(), 0);
        assert_eq!(handle.is_retained(), false);
        handle.set_source_frame_length(18);
        assert_eq!(handle.source_frame_length(), 18);
        handle.set_is_retained(true);
        assert_eq!(handle.is_retained(), true);
        assert!(handle.description().contains("WKJSHandle"));

        let mut action = WKNavigationAction::new();
        assert_eq!(action.navigation_type(), 0);
        assert_eq!(action.button_number(), 0);
        assert_eq!(action.should_perform_download(), false);
        action.set_navigation_type(0);
        assert_eq!(action.navigation_type(), 0);
        action.set_button_number(1);
        assert_eq!(action.button_number(), 1);
        action.set_should_perform_download(true);
        assert_eq!(action.should_perform_download(), true);
        assert!(action.description().contains("WKNavigationAction"));
    }

    #[test]
    fn navigation_response_and_open_panel_parameters_hold_real_values() {
        let mut response = WKNavigationResponse::new();
        assert_eq!(response.is_for_main_frame(), false);
        assert_eq!(response.can_show_mime_type(), false);
        response.set_is_for_main_frame(true);
        assert_eq!(response.is_for_main_frame(), true);
        response.set_can_show_mime_type(true);
        assert_eq!(response.can_show_mime_type(), true);
        assert!(response.description().contains("WKNavigationResponse"));

        let mut parameters = WKOpenPanelParameters::new();
        assert_eq!(parameters.allows_multiple_selection(), false);
        assert_eq!(parameters.allows_directories(), false);
        parameters.set_allows_multiple_selection(true);
        assert_eq!(parameters.allows_multiple_selection(), true);
        parameters.set_allows_directories(true);
        assert_eq!(parameters.allows_directories(), true);
        assert!(parameters.description().contains("WKOpenPanelParameters"));
    }

    #[test]
    fn pdf_configuration_and_preview_element_info_hold_real_values() {
        let mut configuration = WKPDFConfiguration::new();
        assert_eq!(configuration.allow_transparent_background(), false);
        assert_eq!(configuration.rect_width(), 0.0);
        configuration.set_allow_transparent_background(true);
        assert_eq!(configuration.allow_transparent_background(), true);
        configuration.set_rect_width(612.0);
        assert_eq!(configuration.rect_width(), 612.0);
        assert!(configuration.description().contains("WKPDFConfiguration"));

        let mut info = WKPreviewElementInfo::new();
        assert_eq!(info.link_length(), 0);
        assert_eq!(info.has_image(), false);
        info.set_link_length(24);
        assert_eq!(info.link_length(), 24);
        info.set_has_image(true);
        assert_eq!(info.has_image(), true);
        assert!(info.description().contains("WKPreviewElementInfo"));
    }

    #[test]
    fn script_message_and_security_origin_hold_real_values() {
        let mut message = WKScriptMessage::new();
        assert_eq!(message.name_length(), 0);
        assert_eq!(message.body_length(), 0);
        message.set_name_length(7);
        assert_eq!(message.name_length(), 7);
        message.set_body_length(42);
        assert_eq!(message.body_length(), 42);
        assert!(message.description().contains("WKScriptMessage"));

        let mut origin = WKSecurityOrigin::new();
        assert_eq!(origin.host_length(), 0);
        assert_eq!(origin.port(), 0);
        origin.set_host_length(11);
        assert_eq!(origin.host_length(), 11);
        origin.set_port(443);
        assert_eq!(origin.port(), 443);
        assert!(origin.description().contains("WKSecurityOrigin"));
    }

    #[test]
    fn snapshot_configuration_and_web_extension_hold_real_values() {
        let mut configuration = WKSnapshotConfiguration::new();
        assert_eq!(configuration.after_screen_updates(), false);
        assert_eq!(configuration.snapshot_width(), 0.0);
        configuration.set_after_screen_updates(true);
        assert_eq!(configuration.after_screen_updates(), true);
        configuration.set_snapshot_width(390.0);
        assert_eq!(configuration.snapshot_width(), 390.0);
        assert!(configuration.description().contains("WKSnapshotConfiguration"));

        let mut extension = WKWebExtension::new();
        assert_eq!(extension.permission_count(), 0);
        assert_eq!(extension.content_script_count(), 0);
        extension.set_permission_count(3);
        assert_eq!(extension.permission_count(), 3);
        extension.set_content_script_count(2);
        assert_eq!(extension.content_script_count(), 2);
        assert!(extension.description().contains("WKWebExtension"));
    }

    #[test]
    fn web_extension_context_and_controller_hold_real_values() {
        let mut context = WKWebExtensionContext::new();
        assert_eq!(context.tab_count(), 0);
        assert_eq!(context.window_count(), 0);
        context.set_tab_count(2);
        assert_eq!(context.tab_count(), 2);
        context.set_window_count(1);
        assert_eq!(context.window_count(), 1);
        assert!(context.description().contains("WKWebExtensionContext"));

        let mut controller = WKWebExtensionController::new();
        assert_eq!(controller.context_count(), 0);
        assert_eq!(controller.loaded(), false);
        controller.set_context_count(2);
        assert_eq!(controller.context_count(), 2);
        controller.set_loaded(true);
        assert_eq!(controller.loaded(), true);
        assert!(controller.description().contains("WKWebExtensionController"));
    }

    #[test]
    fn website_data_record_and_window_features_hold_real_values() {
        let mut record = WKWebsiteDataRecord::new();
        assert_eq!(record.data_type_count(), 0);
        assert_eq!(record.display_name_length(), 0);
        record.set_data_type_count(4);
        assert_eq!(record.data_type_count(), 4);
        record.set_display_name_length(12);
        assert_eq!(record.display_name_length(), 12);
        assert!(record.description().contains("WKWebsiteDataRecord"));

        let mut features = WKWindowFeatures::new();
        assert_eq!(features.allows_resizing(), false);
        assert_eq!(features.status_bar_visible(), false);
        features.set_allows_resizing(true);
        assert_eq!(features.allows_resizing(), true);
        features.set_status_bar_visible(true);
        assert_eq!(features.status_bar_visible(), true);
        assert!(features.description().contains("WKWindowFeatures"));
    }

    #[test]
    fn web_archive_and_back_forward_list_hold_real_values() {
        let mut archive = WebArchive::new();
        assert_eq!(archive.subresource_count(), 0);
        assert_eq!(archive.main_resource_length(), 0);
        archive.set_subresource_count(3);
        assert_eq!(archive.subresource_count(), 3);
        archive.set_main_resource_length(1024);
        assert_eq!(archive.main_resource_length(), 1024);
        assert!(archive.description().contains("WebArchive"));

        let mut list = WebBackForwardList::new();
        assert_eq!(list.back_item_count(), 0);
        assert_eq!(list.forward_item_count(), 0);
        list.set_back_item_count(2);
        assert_eq!(list.back_item_count(), 2);
        list.set_forward_item_count(1);
        assert_eq!(list.forward_item_count(), 1);
        assert!(list.description().contains("WebBackForwardList"));
    }

    #[test]
    fn web_data_source_and_frame_hold_real_values() {
        let mut source = WebDataSource::new();
        assert_eq!(source.resource_count(), 0);
        assert_eq!(source.loading(), false);
        source.set_resource_count(5);
        assert_eq!(source.resource_count(), 5);
        source.set_loading(true);
        assert_eq!(source.loading(), true);
        assert!(source.description().contains("WebDataSource"));

        let mut frame = WebFrame::new();
        assert_eq!(frame.child_frame_count(), 0);
        assert_eq!(frame.load_count(), 0);
        frame.set_child_frame_count(2);
        assert_eq!(frame.child_frame_count(), 2);
        frame.set_load_count(1);
        assert_eq!(frame.load_count(), 1);
        assert!(frame.description().contains("WebFrame"));
    }

    #[test]
    fn web_history_and_history_item_hold_real_values() {
        let mut history = WebHistory::new();
        assert_eq!(history.item_count(), 0);
        assert_eq!(history.visited_count(), 0);
        history.set_item_count(7);
        assert_eq!(history.item_count(), 7);
        history.set_visited_count(5);
        assert_eq!(history.visited_count(), 5);
        assert!(history.description().contains("WebHistory"));

        let mut item = WebHistoryItem::new();
        assert_eq!(item.visit_count(), 0);
        assert_eq!(item.last_visit_day(), 0);
        item.set_visit_count(3);
        assert_eq!(item.visit_count(), 3);
        item.set_last_visit_day(28);
        assert_eq!(item.last_visit_day(), 28);
        assert!(item.description().contains("WebHistoryItem"));
    }

    #[test]
    fn web_preferences_and_resource_hold_real_values() {
        let mut preferences = WebPreferences::new();
        assert_eq!(preferences.minimum_font_size(), 0.0);
        assert_eq!(preferences.loads_images_automatically(), false);
        preferences.set_minimum_font_size(12.0);
        assert_eq!(preferences.minimum_font_size(), 12.0);
        preferences.set_loads_images_automatically(true);
        assert_eq!(preferences.loads_images_automatically(), true);
        assert!(preferences.description().contains("WebPreferences"));

        let mut resource = WebResource::new();
        assert_eq!(resource.data_length(), 0);
        assert_eq!(resource.frame_name_length(), 0);
        resource.set_data_length(2048);
        assert_eq!(resource.data_length(), 2048);
        resource.set_frame_name_length(4);
        assert_eq!(resource.frame_name_length(), 4);
        assert!(resource.description().contains("WebResource"));
    }

    #[test]
    fn web_script_object_and_undefined_hold_real_values() {
        let mut object = WebScriptObject::new();
        assert_eq!(object.key_count(), 0);
        assert_eq!(object.exception_count(), 0);
        object.set_key_count(2);
        assert_eq!(object.key_count(), 2);
        object.set_exception_count(1);
        assert_eq!(object.exception_count(), 1);
        assert!(object.description().contains("WebScriptObject"));

        let mut undefined = WebUndefined::new();
        assert_eq!(undefined.is_undefined(), false);
        assert_eq!(undefined.placeholder_count(), 0);
        undefined.set_is_undefined(true);
        assert_eq!(undefined.is_undefined(), true);
        undefined.set_placeholder_count(1);
        assert_eq!(undefined.placeholder_count(), 1);
        assert!(undefined.description().contains("WebUndefined"));
    }
}
