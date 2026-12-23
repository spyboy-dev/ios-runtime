//! Foundation-compatible types backed by real Rust storage and
//! exposed through the Objective-C runtime.
//!
//! Each Foundation object lives in a registry keyed by an object
//! handle. Methods run as Rust code, not as guest code: the
//! Objective-C runtime holds the class and selector registrations
//! so lookup and interning work, and `FoundationRuntime::send_message`
//! dispatches a registered method to its Rust implementation.
//! Unknown classes, selectors, objects, and out-of-range indices
//! return a typed error, never a fabricated value.
//!
//! NSString stores UTF-8 and reports length in UTF-16 code units,
//! matching NSString. NSArray is immutable, NSMutableArray is its
//! mutable subclass in behaviour. NSDictionary keys are NSString
//! handles. NSDate stores seconds since 1970. NSURL parses
//! scheme, host, and path from the string.

pub mod archiver;
pub mod calendars;
pub mod cf_file_descriptor;
pub mod coordinator;
pub mod expression;
pub mod filemanager;
pub mod formatter;
pub mod host_locale;
pub mod json;
pub mod kvc;
pub mod locale;
pub mod operation;
pub mod pasteboard;
pub mod plist;
pub mod regex;
pub mod selectors_foundation;
pub mod round2;
pub mod round3;
pub mod round4;
pub mod runloop;
pub mod system;
pub mod undo;
pub mod values;
pub mod wave1;
pub mod xml;

pub use archiver::{ArchivedValue, ArchiveError, NSKeyedArchiver, NSKeyedUnarchiver};
pub use cf_file_descriptor::{
    CFFileDescriptor, CFFileDescriptorCallBack, CFFileDescriptorContext,
    CFFileDescriptorError, CFFileDescriptorRunLoopSource,
    CF_FILE_DESCRIPTOR_READ_CALLBACK, CF_FILE_DESCRIPTOR_WRITE_CALLBACK,
};
pub use expression::{
    AggregateOp, ComparisonOp, CompoundKind, EvalContext, ExprValue, ExpressionError,
    NSCompoundPredicate, NSExpression, NSPredicate,
};
pub use kvc::CollectionOperator;
pub use locale::{
    LocaleError, NSCalendar, NSDateComponents, NSLocale, NSMeasurement, NSTimeZone, NSUnit,
    UnitDimension,
};
pub use host_locale::{
    derive_apple_languages, derive_apple_locale, nearest_content_size_category,
    parse_language_tag, ApplyReport, GuestLocalePrefs, GuestLocaleStore,
    HostLocaleSettings, LanguageTag, LocaleField,
};
pub use coordinator::{CoordinatorError, FilePresenter, NSFileCoordinator};
pub use system::{
    NSCondition, NSConditionLock, NSFileHandle, NSLock, NSMethodSignature, NSProcessInfo,
    NSRecursiveLock, SystemError,
};
pub use pasteboard::{PasteboardError, UIPasteboard, UTI_PLAIN_TEXT, UTI_PNG, UTI_URL};
pub use undo::{NSUndoManager, UndoAction, UndoError};
pub use values::{
    NSCountedSet, NSDecimal, NSDecimalNumber, NSDecimalNumberHandler, NSHashTable, NSIndexSet,
    NSMapTable, NSNull, NSOrderedSet, NSPointerArray, NSRoundingMode, NSUUID, NSValue,
    PointerFunctionsOptions, ValueError,
};

use objc_runtime::{ObjCClass, ObjCMethod, ObjCRuntime};
use std::collections::HashMap;
use std::fmt;

/// A Foundation object handle, used as the receiver in
/// `send_message` and as the value in `FoundationValue::Object`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ObjectId(pub u64);

#[derive(Debug, Clone, PartialEq)]
pub enum NumberValue {
    Int(i64),
    UInt(u64),
    Double(f64),
    Bool(bool),
    Char(i8),
    UChar(u8),
    Short(i16),
    UShort(u16),
    LongLong(i64),
    ULongLong(u64),
    Float(f32),
}

impl NumberValue {
    /// The Objective-C type encoding NSNumber reports through
    /// objCType for this storage kind.
    pub fn objc_type(&self) -> &'static str {
        match self {
            Self::Int(_) => "i",
            Self::UInt(_) => "I",
            Self::Double(_) => "d",
            Self::Bool(_) => "c",
            Self::Char(_) => "c",
            Self::UChar(_) => "C",
            Self::Short(_) => "s",
            Self::UShort(_) => "S",
            Self::LongLong(_) => "q",
            Self::ULongLong(_) => "Q",
            Self::Float(_) => "f",
        }
    }

    pub fn as_bool(&self) -> bool {
        match self {
            Self::Bool(v) => *v,
            Self::Double(v) => *v != 0.0,
            Self::Float(v) => *v != 0.0,
            _ => self.as_i64() != 0,
        }
    }

    pub fn as_i64(&self) -> i64 {
        match self {
            Self::Int(v) => *v,
            Self::UInt(v) => *v as i64,
            Self::Double(v) => *v as i64,
            Self::Bool(v) => *v as i64,
            Self::Char(v) => *v as i64,
            Self::UChar(v) => *v as i64,
            Self::Short(v) => *v as i64,
            Self::UShort(v) => *v as i64,
            Self::LongLong(v) => *v,
            Self::ULongLong(v) => *v as i64,
            Self::Float(v) => *v as i64,
        }
    }

    pub fn as_u64(&self) -> u64 {
        match self {
            Self::Int(v) => *v as u64,
            Self::UInt(v) => *v,
            Self::Double(v) => *v as u64,
            Self::Bool(v) => *v as u64,
            Self::Char(v) => *v as u64,
            Self::UChar(v) => *v as u64,
            Self::Short(v) => *v as u64,
            Self::UShort(v) => *v as u64,
            Self::LongLong(v) => *v as u64,
            Self::ULongLong(v) => *v,
            Self::Float(v) => *v as u64,
        }
    }

    pub fn as_f64(&self) -> f64 {
        match self {
            Self::Int(v) => *v as f64,
            Self::UInt(v) => *v as f64,
            Self::Double(v) => *v,
            Self::Bool(v) => *v as i64 as f64,
            Self::Char(v) => *v as f64,
            Self::UChar(v) => *v as f64,
            Self::Short(v) => *v as f64,
            Self::UShort(v) => *v as f64,
            Self::LongLong(v) => *v as f64,
            Self::ULongLong(v) => *v as f64,
            Self::Float(v) => *v as f64,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UrlParts {
    pub string: String,
    pub scheme: Option<String>,
    pub host: Option<String>,
    pub path: String,
}

/// Parse the leading number of a string, as NSString
/// doubleValue does: whitespace skipped, 0.0 when the string
/// does not start with a number.
fn parse_leading_double(s: &str) -> f64 {
    let trimmed = s.trim_start();
    for end in (1..=trimmed.len()).rev() {
        if !trimmed.is_char_boundary(end) {
            continue;
        }
        if let Ok(v) = trimmed[..end].parse::<f64>() {
            return v;
        }
    }
    0.0
}

/// NSNumber equality: numeric value, across storage kinds.
/// Integers compare exactly; anything involving a float or
/// double compares as f64 (as NSNumber does for mixed kinds).
pub(crate) fn numbers_equal(a: &NumberValue, b: &NumberValue) -> bool {
    let floaty = |n: &NumberValue| matches!(n, NumberValue::Double(_) | NumberValue::Float(_));
    if floaty(a) || floaty(b) {
        a.as_f64() == b.as_f64()
    } else {
        a.as_i64() == b.as_i64() && a.as_u64() == b.as_u64()
    }
}

/// NSNumber stringValue/description rendering.
pub(crate) fn number_string(n: &NumberValue) -> String {
    match n {
        NumberValue::Bool(v) => {
            if *v {
                "1".to_string()
            } else {
                "0".to_string()
            }
        }
        NumberValue::Double(v) => format_double(*v),
        NumberValue::Float(v) => format_double(*v as f64),
        _ => n.as_i64().to_string(),
    }
}

/// Double rendering as NSNumber uses it: shortest round-trip
/// decimal, with integral values printed without a fraction.
pub fn format_double(v: f64) -> String {
    if v.is_nan() {
        return "nan".to_string();
    }
    if v.is_infinite() {
        return if v > 0.0 { "inf".to_string() } else { "-inf".to_string() };
    }
    let s = format!("{v}");
    s
}

pub(crate) fn parse_url(s: &str) -> UrlParts {
    let (scheme, rest) = match s.find("://") {
        Some(i) => (Some(s[..i].to_string()), &s[i + 3..]),
        None => (None, s),
    };
    let (host, path) = match rest.find('/') {
        Some(i) => {
            let host = &rest[..i];
            let raw_path = &rest[i..];
            let path_end = raw_path
                .find(['?', '#'])
                .unwrap_or(raw_path.len());
            let path = &raw_path[..path_end];
            (
                if host.is_empty() { None } else { Some(host.to_string()) },
                path.to_string(),
            )
        }
        None => (
            if rest.is_empty() { None } else { Some(rest.to_string()) },
            String::new(),
        ),
    };
    UrlParts {
        string: s.to_string(),
        scheme,
        host,
        path,
    }
}

/// One attribute run of an NSAttributedString: a UTF-16 range
/// and the NSDictionary of attributes over it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct AttrRun {
    pub location: u64,
    pub length: u64,
    pub attributes: ObjectId,
}

/// NSParagraphStyle field set. Values are the documented
/// defaults of `+defaultParagraphStyle`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ParagraphFields {
    pub alignment: i64,
    pub line_spacing: f64,
    pub paragraph_spacing: f64,
    pub paragraph_spacing_before: f64,
    pub first_line_head_indent: f64,
    pub head_indent: f64,
    pub tail_indent: f64,
    pub line_break_mode: i64,
    pub minimum_line_height: f64,
    pub maximum_line_height: f64,
    pub line_height_multiple: f64,
    pub hyphenation_factor: f32,
    pub default_tab_interval: f64,
    pub allows_default_tightening: bool,
    pub line_break_strategy: i64,
    pub tab_stops: Vec<f64>,
    pub base_writing_direction: i64,
    pub text_blocks: Vec<ObjectId>,
    pub text_lists: Vec<ObjectId>,
}

impl Default for ParagraphFields {
    fn default() -> Self {
        Self {
            alignment: 0,
            line_spacing: 0.0,
            paragraph_spacing: 0.0,
            paragraph_spacing_before: 0.0,
            first_line_head_indent: 0.0,
            head_indent: 0.0,
            tail_indent: 0.0,
            line_break_mode: 0,
            minimum_line_height: 0.0,
            maximum_line_height: 0.0,
            line_height_multiple: 0.0,
            hyphenation_factor: 0.0,
            default_tab_interval: 0.0,
            allows_default_tightening: false,
            line_break_strategy: 0,
            tab_stops: Vec::new(),
            base_writing_direction: -1,
            text_blocks: Vec::new(),
            text_lists: Vec::new(),
        }
    }
}

/// The payload an NSValue boxes.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ValuePayload {
    Int(i64),
    UInt(u64),
    Double(f64),
    Bool(bool),
    Range(u64, u64),
    Point(f64, f64),
    Size(f64, f64),
    Rect(f64, f64, f64, f64),
    Transform([f64; 6]),
    Insets(f64, f64, f64, f64),
    Pointer(u64),
    NonretainedObject(u64),
    Bytes(Vec<u8>, String),
}

impl ValuePayload {
    pub fn objc_type(&self) -> &str {
        match self {
            Self::Int(_) => "q",
            Self::UInt(_) => "Q",
            Self::Double(_) => "d",
            Self::Bool(_) => "c",
            Self::Range(..) => "{_NSRange=QQ}",
            Self::Point(..) => "{CGPoint=dd}",
            Self::Size(..) => "{CGSize=dd}",
            Self::Rect(..) => "{CGRect={CGPoint=dd}{CGSize=dd}}",
            Self::Transform(_) => "{CGAffineTransform=dddddd}",
            Self::Insets(..) => "{UIEdgeInsets=dddd}",
            Self::Pointer(_) => "^v",
            Self::NonretainedObject(_) => "@",
            Self::Bytes(_, types) => types,
        }
    }

    /// The payload as raw little-endian bytes, as getValue:
    /// writes them.
    pub fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        let mut push_f64 = |v: f64| out.extend_from_slice(&v.to_le_bytes());
        match self {
            Self::Int(v) => out.extend_from_slice(&v.to_le_bytes()),
            Self::UInt(v) => out.extend_from_slice(&v.to_le_bytes()),
            Self::Double(v) => push_f64(*v),
            Self::Bool(v) => out.push(u8::from(*v)),
            Self::Range(a, b) => {
                out.extend_from_slice(&a.to_le_bytes());
                out.extend_from_slice(&b.to_le_bytes());
            }
            Self::Point(a, b) | Self::Size(a, b) => {
                push_f64(*a);
                push_f64(*b);
            }
            Self::Rect(a, b, c, d) | Self::Insets(a, b, c, d) => {
                push_f64(*a);
                push_f64(*b);
                push_f64(*c);
                push_f64(*d);
            }
            Self::Transform(v) => {
                for x in v {
                    push_f64(*x);
                }
            }
            Self::Pointer(v) | Self::NonretainedObject(v) => {
                out.extend_from_slice(&v.to_le_bytes())
            }
            Self::Bytes(bytes, _) => out.extend_from_slice(bytes),
        }
        out
    }
}

#[derive(Debug, Clone, PartialEq)]
enum FoundationObject {
    /// A plain NSObject instance with no subclass state.
    PlainObject,
    String(String),
    MutableString(String),
    Number(NumberValue),
    Array(Vec<ObjectId>),
    MutableArray(Vec<ObjectId>),
    Dictionary {
        entries: Vec<(ObjectId, ObjectId)>,
        mutable: bool,
    },
    Date(f64),
    Url(UrlParts),
    Data(Vec<u8>),
    MutableData(Vec<u8>),
    Set(Vec<ObjectId>),
    MutableSet(Vec<ObjectId>),
    CountedSet(Vec<(ObjectId, usize)>),
    OrderedSet(Vec<ObjectId>),
    MutableOrderedSet(Vec<ObjectId>),
    Error {
        domain: String,
        code: i64,
        user_info: Option<ObjectId>,
    },
    Uuid(String),
    Value(ValuePayload),
    Null,
    IndexPath(Vec<i64>),
    IndexSet {
        ranges: Vec<(u64, u64)>,
        mutable: bool,
    },
    CharacterSet {
        ranges: Vec<(u32, u32)>,
        mutable: bool,
    },
    AttributedString {
        text: String,
        runs: Vec<AttrRun>,
        mutable: bool,
    },
    ParagraphStyle {
        fields: ParagraphFields,
        mutable: bool,
    },
    Cache {
        /// Entries in least-to-most recently used order;
        /// limit eviction takes from the front.
        entries: Vec<(ObjectId, ObjectId, usize)>,
        count_limit: usize,
        total_cost_limit: usize,
        name: Option<String>,
        delegate: Option<ObjectId>,
        evicts_discarded: bool,
    },
    UrlComponents(crate::wave1::UrlComponentsState),
    QueryItem {
        name: String,
        value: Option<String>,
    },
    DateComponents(crate::wave1::DateComponentsState),
    Calendar(crate::wave1::CalendarState),
    TimeZone {
        name: String,
    },
    Locale {
        identifier: String,
    },
    Formatter,
    DateFormatter(crate::wave1::DateFormatterState),
    NumberFormatter(crate::wave1::NumberFormatterState),
    ByteCountFormatter(crate::wave1::ByteCountFormatterState),
    MeasurementFormatter(crate::wave1::MeasurementFormatterState),
    ListFormatter {
        locale: Option<ObjectId>,
        item_formatter: Option<ObjectId>,
    },
    RelativeDateTimeFormatter(crate::wave1::RelativeDateTimeFormatterState),
    DateComponentsFormatter(crate::wave1::DateComponentsFormatterState),
    DateIntervalFormatter(crate::wave1::DateIntervalFormatterState),
    DateInterval {
        start: f64,
        duration: f64,
    },
    DecimalNumber(crate::values::NSDecimalNumber),
    DecimalNumberHandler(crate::values::NSDecimalNumberHandler),
    Regex(crate::wave1::RegexState),
    TextCheckingResult(crate::wave1::TextCheckingState),
    Predicate(crate::wave1::PredicateState),
    Expression(crate::wave1::ExpressionState),
    SortDescriptor {
        key: String,
        ascending: bool,
        selector: Option<String>,
    },
    Notification {
        name: String,
        object: Option<ObjectId>,
        user_info: Option<ObjectId>,
    },
    NotificationCenter(crate::wave1::NotificationCenterState),
    /// NSNotificationQueue (gate widening 86). Queued
    /// notifications in this guest process only, posted
    /// through the held center (nil means the default
    /// center) on the next run-loop due-work pass for
    /// ASAP/idle styles, at once for PostNow. Entries are
    /// (notification, posting style, run-loop modes); an
    /// empty mode list means the default mode.
    NotificationQueue {
        center: Option<ObjectId>,
        queued: Vec<(ObjectId, i64, Vec<String>)>,
    },
    /// NSExtensionItem (gate widening 87). One extension
    /// item in this guest process only: attributed title
    /// and content text, attachments and userInfo are
    /// real values held here. There is no extension host
    /// or share-sheet service and none is faked, so no
    /// item is ever vended by or delivered to a host;
    /// items exist only when constructed in-process.
    ExtensionItem {
        attributed_title: Option<ObjectId>,
        attributed_content_text: Option<ObjectId>,
        attachments: Option<ObjectId>,
        user_info: Option<ObjectId>,
    },
    /// NSBackgroundActivityScheduler (gate widening 88).
    /// Identifier and scheduling values are real values
    /// held in this guest process only. There is no
    /// background-activity daemon and none is faked, so
    /// a scheduled block is recorded here and never
    /// invoked: no daemon ever grants the activity.
    /// `pending_block` is the recorded guest block
    /// address (0 = none); invalidate drops it.
    BackgroundActivityScheduler {
        identifier: Option<String>,
        repeats: bool,
        interval: f64,
        tolerance: f64,
        quality_of_service: i64,
        pending_block: u64,
    },
    /// NSAttributedStringMarkdownSourcePosition (gate
    /// widening 89). One-based line/column span held as
    /// real values; rangeInString: walks the given
    /// string. No markdown parser service is faked.
    MarkdownSourcePosition {
        start_line: i64,
        start_column: i64,
        end_line: i64,
        end_column: i64,
    },
    Timer(crate::wave1::TimerState),
    RunLoop(crate::wave1::RunLoopState),
    Operation(crate::wave1::OperationState),
    BlockOperation(crate::wave1::BlockOperationState),
    InvocationOperation(crate::wave1::InvocationOperationState),
    OperationQueue(crate::wave1::OperationQueueState),
    UndoManager(crate::wave1::UndoManagerState),
    Lock {
        count: u32,
        name: Option<String>,
        recursive: bool,
    },
    Condition {
        lock_count: u32,
        name: Option<String>,
    },
    ConditionLock {
        condition: i32,
        locked: bool,
        name: Option<String>,
    },
    MethodSignature {
        types: String,
    },
    Invocation(crate::wave1::InvocationState),
    KeyedArchiver(crate::wave1::ArchiverState),
    KeyedUnarchiver(crate::wave1::UnarchiverState),
    Coder(crate::wave1::CoderState),
    FileHandle(crate::wave1::FileHandleState),
    Pipe(crate::wave1::PipeState),
    FileManager,
    Bundle(crate::wave1::BundleState),
    ProcessInfo,
    Progress(crate::wave1::ProgressState),
    UserActivity(crate::wave1::UserActivityState),
    ItemProvider(crate::wave1::ItemProviderState),
    Stream(crate::wave1::StreamState),
    HttpCookie(crate::wave1::HttpCookieState),
    HttpCookieStorage(crate::wave1::HttpCookieStorageState),
    Host(crate::wave1::HostState),
    NetService(crate::wave1::NetServiceState),
    NetServiceBrowser(crate::wave1::NetServiceBrowserState),
    UrlCache(crate::wave1::UrlCacheState),
    CachedUrlResponse(crate::wave1::CachedUrlResponseState),
    UrlCredential(crate::wave1::UrlCredentialState),
    UrlCredentialStorage(crate::wave1::UrlCredentialStorageState),
    UrlProtectionSpace(crate::wave1::UrlProtectionSpaceState),
    UrlAuthenticationChallenge(crate::wave1::UrlAuthenticationChallengeState),
    UrlRequest(crate::wave1::UrlRequestState),
    UrlResponse(crate::wave1::UrlResponseState),
    UrlSession(crate::wave1::UrlSessionState),
    UrlSessionConfiguration(crate::wave1::UrlSessionConfigurationState),
    UrlSessionTask(crate::wave1::UrlSessionTaskState),
    Measurement {
        value: f64,
        unit: ObjectId,
    },
    Unit {
        symbol: String,
        dimension: String,
        coefficient: f64,
        constant: f64,
    },
    Enumerator {
        items: Vec<ObjectId>,
        index: usize,
    },
    MapTable(crate::wave1::MapTableState),
    HashTable(crate::wave1::HashTableState),
    PointerArray(crate::wave1::PointerArrayState),
    XmlParser(crate::wave1::XmlParserState),
    FileWrapper(crate::wave1::FileWrapperState),
    UserDefaults {
        suite: String,
    },
    /// NSUbiquitousKeyValueStore handle. Every handle
    /// shares the one local store in the runtime; there
    /// is no iCloud account or Apple server behind it.
    UbiquitousKeyValueStore,
    ValueTransformer {
        name: Option<String>,
    },
    AutoreleasePool {
        depth: usize,
    },
    Exception {
        name: String,
        reason: Option<String>,
        user_info: Option<ObjectId>,
    },
    Thread {
        name: Option<String>,
        dictionary: Option<ObjectId>,
        main: bool,
        cancelled: bool,
        finished: bool,
        executing: bool,
        target_addr: u64,
        target: Option<ObjectId>,
        selector: String,
        object: Option<ObjectId>,
        block: u64,
        stack_size: i64,
        priority: f64,
        quality_of_service: i64,
    },
    Port {
        name: Option<String>,
        host: Option<String>,
        valid: bool,
        delegate_addr: u64,
        mach_port: i64,
        kind: &'static str,
        scheduled: Vec<(ObjectId, String)>,
        registered: Vec<(String, ObjectId)>,
        socket_family: i64,
        socket_type: i64,
        socket_protocol: i64,
        socket_fd: i64,
        address: Option<Vec<u8>>,
    },
    LinguisticTagger {
        schemes: Vec<String>,
        options: i64,
        string: Option<String>,
        orthography: Option<ObjectId>,
        orthography_range: Option<(u64, u64)>,
    },
    Orthography {
        dominant_script: String,
        language_map: Vec<(String, Vec<String>)>,
    },
    PersonNameComponents {
        given_name: Option<String>,
        family_name: Option<String>,
        middle_name: Option<String>,
        name_prefix: Option<String>,
        name_suffix: Option<String>,
        nickname: Option<String>,
        phonetic: Option<ObjectId>,
    },
    PersonNameFormatter {
        style: i64,
        phonetic: bool,
        locale: Option<ObjectId>,
    },
    Iso8601Formatter {
        options: i64,
        time_zone: Option<ObjectId>,
    },
    EnergyFormatter {
        number_formatter: Option<ObjectId>,
        for_food: bool,
        unit_style: i64,
    },
    MassFormatter {
        number_formatter: Option<ObjectId>,
        for_person: bool,
        unit_style: i64,
    },
    LengthFormatter {
        number_formatter: Option<ObjectId>,
        for_person: bool,
        unit_style: i64,
    },
    /// NSAffineTransform matrix in NSAffineTransformStruct
    /// order: m11, m12, m21, m22, tX, tY. A point maps as
    /// x' = m11*x + m21*y + tX, y' = m12*x + m22*y + tY.
    AffineTransform {
        matrix: [f64; 6],
    },
    Scanner(crate::wave1::ScannerState),
    DiffChange {
        change_type: i64,
        index: i64,
        object: ObjectId,
        associated_index: i64,
    },
    Diff {
        insertions: Vec<ObjectId>,
        removals: Vec<ObjectId>,
    },
    BundleResourceRequest {
        tags: Vec<ObjectId>,
        priority: f64,
        accessing: bool,
        progress: Option<ObjectId>,
        bundle: Option<ObjectId>,
    },
    FileVersion {
        url: ObjectId,
        resolved: bool,
        discardable: bool,
        removed: bool,
    },
    /// NSDistributedLock (gate widening 120). Path, held
    /// state and lock date held as real values in-process;
    /// contention is by path across lock objects in this
    /// process. No lock directory is created on disk and
    /// no other process is arbitrated with.
    DistributedLock {
        path: Option<String>,
        locked: bool,
        lock_date: Option<f64>,
    },
    /// NSPortCoder (gate widening 121). Receive port, send
    /// port, components and encoded port objects held as
    /// real values in-process. No connection is created
    /// and no port message is sent or received.
    PortCoder {
        receive_port: Option<ObjectId>,
        send_port: Option<ObjectId>,
        components: Vec<ObjectId>,
        encoded_ports: Vec<ObjectId>,
    },
    /// NSDistantObject (gate widening 122). Target or
    /// local object and proxy protocol held as real
    /// values in-process. No NSConnection is created
    /// and no message is forwarded anywhere.
    DistantObject {
        target: Option<u64>,
        local: bool,
        protocol: Option<u64>,
    },
    /// NSConnection (gate widening 123). Receive
    /// and send ports, root object, delegate,
    /// request modes and timeouts held as real
    /// values in-process. No port message is
    /// sent or received and no distant object
    /// is vended.
    Connection {
        receive_port: Option<ObjectId>,
        send_port: Option<ObjectId>,
        root_object: Option<u64>,
        delegate: Option<u64>,
        request_modes: Vec<String>,
        request_timeout: f64,
        reply_timeout: f64,
        valid: bool,
    },
    /// NSProtocolChecker (gate widening 124).
    /// Target and protocol held as real values
    /// in-process. No message is checked
    /// against the protocol or forwarded to
    /// the target anywhere.
    ProtocolChecker {
        target: Option<u64>,
        protocol: Option<u64>,
    },
    /// NSDistantObjectRequest (gate widening
    /// 125). Reply exception held as a real
    /// value in-process; no connection,
    /// conversation, or invocation is created
    /// and no reply is sent anywhere.
    DistantObjectRequest {
        reply_exception: Option<u64>,
        replied: bool,
    },
    /// NSAttributedStringMarkdownParsingOptions
    /// (gate widening 126). Extended-attribute
    /// and source-position flags, failure
    /// policy, interpreted syntax and language
    /// code held as real values in-process. No
    /// markdown is parsed anywhere.
    MarkdownParsingOptions {
        allows_extended_attributes: bool,
        applies_source_position_attributes: bool,
        failure_policy: i64,
        interpreted_syntax: i64,
        language_code: Option<ObjectId>,
        language_code_addr: u64,
    },
    /// NSClassDescription (gate widening
    /// 127). Described class and registered
    /// description/class pair held as real
    /// values in-process. No scripting
    /// suite is loaded and no class is
    /// introspected anywhere.
    ClassDescription {
        described: Option<ObjectId>,
        described_addr: u64,
        registered: Option<ObjectId>,
        registered_addr: u64,
        registered_for: Option<ObjectId>,
        registered_for_addr: u64,
    },
    /// NSScriptClassDescription (gate
    /// widening 128). Suite name, class
    /// name and the suite dictionary held
    /// as real values in-process; key and
    /// command queries read the held
    /// dictionary when it is host-readable.
    /// No scripting suite is loaded from
    /// disk and no Apple Event is sent.
    ScriptClassDescription {
        suite_name: Option<String>,
        class_name: Option<String>,
        described: Option<ObjectId>,
        described_addr: u64,
        dictionary: Option<ObjectId>,
        dictionary_addr: u64,
    },
    /// NSScriptCoercionHandler (gate
    /// widening 129). Registered coercers
    /// held as real (from class, to class,
    /// coercer, selector) values
    /// in-process; built-in NSString,
    /// NSNumber, NSURL, NSArray and NSSet
    /// coercions run for real, and a
    /// host-readable registered coercer is
    /// dispatched for real. A guest coercer
    /// is held opaque. No Apple Event is
    /// sent anywhere.
    ScriptCoercionHandler {
        coercers: Vec<(
            String,
            String,
            Option<ObjectId>,
            u64,
            String,
        )>,
    },
    /// NSScriptCommand (gate widening
    /// 130). Command description, arguments,
    /// direct parameter, receivers specifier,
    /// Apple event and script error state
    /// held as real values in-process. The
    /// base command has no verb
    /// implementation in-process and no
    /// Apple Event is sent or received
    /// anywhere.
    ScriptCommand {
        command_description: Option<ObjectId>,
        command_description_addr: u64,
        arguments: Option<ObjectId>,
        arguments_addr: u64,
        direct_parameter: Option<ObjectId>,
        direct_parameter_addr: u64,
        receivers_specifier: Option<ObjectId>,
        receivers_specifier_addr: u64,
        apple_event: Option<ObjectId>,
        apple_event_addr: u64,
        script_error_number: i64,
        script_error_string: Option<String>,
        offending_descriptor: Option<ObjectId>,
        offending_descriptor_addr: u64,
        expected_type_descriptor: Option<ObjectId>,
        expected_type_descriptor_addr: u64,
        suspended: bool,
        result: Option<ObjectId>,
        result_addr: u64,
    },
    /// NSScriptCommandDescription (gate
    /// widening 131). Suite name, command
    /// name and the suite dictionary held
    /// as real values in-process. Queries
    /// read the held dictionary; no suite
    /// is loaded and no Apple Event is
    /// sent anywhere.
    ScriptCommandDescription {
        suite_name: Option<String>,
        command_name: Option<String>,
        dictionary: Option<ObjectId>,
        dictionary_addr: u64,
    },
    FileAccessIntent {
        url: ObjectId,
        writing: bool,
        options: i64,
    },
    /// NSFileCoordinator. Coordination is single guest
    /// process only: there is no other process to arbitrate
    /// with and none is faked, so access is granted at once
    /// and registered presenters in this process are told
    /// after a coordinated write or move.
    FileCoordinator {
        presenter: Option<ObjectId>,
        purpose: Option<ObjectId>,
        cancelled: bool,
    },
    /// NSFileProviderDomain (gate widening 81). A named
    /// domain in this guest process only: there is no
    /// file-provider daemon or extension host here and
    /// none is faked.
    FileProviderDomain {
        identifier: Option<String>,
        display_name: Option<String>,
        path_relative: Option<String>,
    },
    /// NSFileProviderManager (gate widening 81). Manages
    /// the in-process domain registry; signaling an
    /// enumerator needs the daemon that does not exist
    /// here, so it answers an error, never a fake success.
    FileProviderManager {
        domain: Option<ObjectId>,
    },
    /// NSFileProviderService (gate widening 82). A named
    /// service handle in this guest process only: there
    /// is no file-provider daemon or extension host to
    /// vend a connection, and none is faked.
    FileProviderService {
        name: Option<String>,
    },
    /// NSMetadataItem (gate widening 84). One file URL
    /// in this guest process only: attributes are read
    /// from the real file under the sandbox at access
    /// time. There is no Spotlight index or metadata
    /// daemon here and none is faked, so only filesystem
    /// attributes exist; indexed attributes (authors,
    /// keywords, EXIF and the rest) answer nil.
    MetadataItem {
        path: Option<String>,
    },
    /// NSMetadataQueryResultGroup (gate widening 85).
    /// One grouping bucket in this guest process only:
    /// attribute, value, its NSMetadataItem results and
    /// nested subgroups are real values held here. There
    /// is no Spotlight index or metadata daemon and none
    /// is faked, so NSMetadataQuery never vends a group
    /// (its groupedResults stay empty); groups exist
    /// only when constructed in-process.
    MetadataQueryResultGroup {
        attribute: Option<String>,
        value: Option<ObjectId>,
        results: Vec<ObjectId>,
        subgroups: Vec<ObjectId>,
    },
    /// NSMetadataQueryAttributeValueTuple (gate widening
    /// 85). One value-list row in this guest process
    /// only: attribute, value and count are real values
    /// held here. No Spotlight index or metadata daemon
    /// exists and none is faked, so NSMetadataQuery
    /// never vends a tuple (its valueLists stay empty).
    MetadataQueryAttributeValueTuple {
        attribute: Option<String>,
        value: Option<ObjectId>,
        count: i64,
    },
    /// NSMetadataQuery (gate widening 83). Query state in
    /// this guest process only: there is no Spotlight
    /// index or metadata daemon here and none is faked,
    /// so a started query gathers nothing and results
    /// stay empty.
    MetadataQuery {
        predicate: Option<ObjectId>,
        delegate: Option<ObjectId>,
        operation_queue: Option<ObjectId>,
        search_scopes: Option<ObjectId>,
        search_items: Option<ObjectId>,
        sort_descriptors: Option<ObjectId>,
        grouping_attributes: Option<ObjectId>,
        value_list_attributes: Option<ObjectId>,
        batching_interval: f64,
        started: bool,
        stopped: bool,
        updates_enabled: bool,
    },
    TaskMetrics(crate::wave1::TaskMetricsState),
    TransactionMetrics(crate::wave1::TransactionMetricsState),
    WebSocketMessage {
        kind: i64,
        data: Option<ObjectId>,
        string: Option<String>,
    },
    UrlProtocol {
        request: Option<ObjectId>,
        cached: Option<ObjectId>,
        client_addr: u64,
        task: Option<ObjectId>,
    },
    UrlConnection {
        request: Option<ObjectId>,
        delegate_addr: u64,
        delegate_queue: Option<ObjectId>,
        started: bool,
        cancelled: bool,
        modes: Vec<String>,
    },
    UrlDownload {
        request: Option<ObjectId>,
        delegate_addr: u64,
        resume_data: Option<ObjectId>,
        destination: Option<String>,
        allow_overwrite: bool,
        deletes_file_upon_failure: bool,
        cancelled: bool,
    },
    AssertionHandler,
    PointerFunctions {
        options: i64,
        functions: Vec<(String, u64)>,
        uses_weak_barriers: bool,
        uses_strong_barrier: bool,
        personality: i64,
        memory_type: i64,
    },
    TextTab {
        alignment: i64,
        location: f64,
        options: Option<ObjectId>,
    },
    TextBlock {
        values: Vec<(i64, f64, i64)>,
        widths: Vec<(i64, i64, f64, i64)>,
        background_color: Option<ObjectId>,
        border_colors: Vec<(i64, ObjectId)>,
    },
    TextList {
        marker_format: String,
        options: i64,
        starting_item_number: i64,
    },
    /// Recording proxy returned by
    /// -[NSUndoManager prepareWithInvocationTarget:].
    UndoProxy {
        manager: ObjectId,
        target: Option<ObjectId>,
        target_addr: u64,
    },
    /// Proxy returned by KVC mutable collection accessors.
    /// kind: 0 array, 1 set, 2 ordered set.
    KvcProxy {
        target: ObjectId,
        key: String,
        kind: i64,
    },
    /// Token returned by NSProcessInfo activity APIs.
    ActivityToken {
        id: u64,
    },
    /// An object outside the Foundation registry (a guest
    /// object or another framework's object) held by address.
    External {
        addr: u64,
        class: String,
    },
}

/// NSNotFound: the location of a range that was not found.
pub const NS_NOT_FOUND: u64 = i64::MAX as u64;

/// A value passed to or returned from a Foundation method.
#[derive(Debug, Clone, PartialEq)]
pub enum FoundationValue {
    Int(i64),
    Double(f64),
    Bool(bool),
    String(String),
    Object(ObjectId),
    /// An NSRange: location and length in UTF-16 code units.
    Range { location: u64, length: u64 },
    /// A CGPoint (x, y).
    Point(f64, f64),
    /// A CGSize (width, height).
    Size(f64, f64),
    /// A CGRect (x, y, width, height).
    Rect(f64, f64, f64, f64),
    /// A CGAffineTransform (a, b, c, d, tx, ty).
    Transform([f64; 6]),
    /// A UIEdgeInsets (top, left, bottom, right).
    Insets(f64, f64, f64, f64),
    /// A raw guest address: a block, a target, or an object
    /// outside the Foundation registry.
    GuestAddr(u64),
    /// Raw bytes (NSData payloads crossing the bridge).
    Bytes(Vec<u8>),
    /// A C struct passed by value, as its little-endian
    /// bytes (NSOperatingSystemVersion, NSDecimal, ...).
    StructBytes(Vec<u8>),
    Null,
    /// A void method's return.
    Void,
}

impl FoundationValue {
    pub fn as_int(&self) -> Option<i64> {
        match self {
            Self::Int(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<ObjectId> {
        match self {
            Self::Object(id) => Some(*id),
            _ => None,
        }
    }

    pub fn as_double(&self) -> Option<f64> {
        match self {
            Self::Double(v) => Some(*v),
            Self::Int(v) => Some(*v as f64),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(v) => Some(*v),
            Self::Int(v) => Some(*v != 0),
            _ => None,
        }
    }

    pub fn as_range(&self) -> Option<(u64, u64)> {
        match self {
            Self::Range { location, length } => Some((*location, *length)),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FoundationError {
    UnknownClass(String),
    UnknownSelector(String),
    NoMethod { class: String, selector: String },
    InvalidObject(ObjectId),
    TypeMismatch { expected: &'static str, value: String },
    OutOfBounds { index: usize, count: usize },
    InvalidArgument { call: &'static str, value: String },
    /// A failure an NSError reports: the bridge turns this
    /// into an NSError object for `error:` out-parameters.
    Cocoa {
        domain: String,
        code: i64,
        description: String,
    },
}

impl fmt::Display for FoundationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownClass(n) => write!(f, "unknown Foundation class {n}"),
            Self::UnknownSelector(n) => write!(f, "unknown Foundation selector {n}"),
            Self::NoMethod { class, selector } => {
                write!(f, "class {class} has no method {selector}")
            }
            Self::InvalidObject(id) => write!(f, "invalid Foundation object {}", id.0),
            Self::TypeMismatch { expected, value } => {
                write!(f, "expected {expected}, got {value}")
            }
            Self::OutOfBounds { index, count } => {
                write!(f, "index {index} out of bounds (count {count})")
            }
            Self::InvalidArgument { call, value } => {
                write!(f, "invalid argument to {call}: {value}")
            }
            Self::Cocoa {
                domain,
                code,
                description,
            } => write!(f, "{domain} error {code}: {description}"),
        }
    }
}

impl std::error::Error for FoundationError {}

fn method(class: &str, name: &str, types: &str) -> ObjCMethod {
    let _ = class;
    ObjCMethod {
        name: name.to_string(),
        types: types.to_string(),
        imp: 0,
        sel_ptr: 0,
    }
}

fn class_entry(name: &str, methods: Vec<ObjCMethod>) -> ObjCClass {
    ObjCClass {
        id: objc_runtime::ClassId(0),
        name: name.to_string(),
        superclass: None,
        class_vmaddr: 0,
        methods,
        ivars: Vec::new(),
        properties: Vec::new(),
    }
}

/// Superclass of a Foundation class, by the public headers.
/// Classes outside the table are NSObject subclasses.
fn is_mutable_counterpart(receiver_class: &str, defining_class: &str) -> bool {
    matches!(
        (receiver_class, defining_class),
        ("NSMutableString", "NSString")
            | ("NSMutableArray", "NSArray")
            | ("NSMutableDictionary", "NSDictionary")
            | ("NSMutableSet", "NSSet")
            | ("NSMutableData", "NSData")
            | ("NSMutableAttributedString", "NSAttributedString")
            | ("NSMutableParagraphStyle", "NSParagraphStyle")
            | ("NSMutableIndexSet", "NSIndexSet")
            | ("NSMutableCharacterSet", "NSCharacterSet")
            | ("NSMutableOrderedSet", "NSOrderedSet")
            | ("NSMutableURLRequest", "NSURLRequest")
    )
}

pub fn foundation_superclass(name: &str) -> Option<&'static str> {
    Some(match name {
        "NSObject" => return None,
        "NSMutableString" => "NSString",
        "NSDecimalNumber" => "NSNumber",
        "NSNumber" => "NSValue",
        "NSMutableArray" => "NSArray",
        "NSMutableDictionary" => "NSDictionary",
        "NSMutableSet" => "NSSet",
        "NSCountedSet" => "NSMutableSet",
        "NSMutableOrderedSet" => "NSOrderedSet",
        "NSMutableData" => "NSData",
        "NSMutableIndexSet" => "NSIndexSet",
        "NSMutableCharacterSet" => "NSCharacterSet",
        "NSMutableAttributedString" => "NSAttributedString",
        "NSMutableParagraphStyle" => "NSParagraphStyle",
        "NSCompoundPredicate" => "NSPredicate",
        "NSComparisonPredicate" => "NSPredicate",
        "NSBlockOperation" => "NSOperation",
        "NSInvocationOperation" => "NSOperation",
        "NSLock" => "NSObject",
        "NSRecursiveLock" => "NSObject",
        "NSCondition" => "NSObject",
        "NSConditionLock" => "NSObject",
        "NSHashTable" => "NSObject",
        "NSMapTable" => "NSObject",
        "NSPointerArray" => "NSObject",
        "NSPointerFunctions" => "NSObject",
        "NSPipe" => "NSObject",
        "NSFileHandle" => "NSObject",
        "NSDataDetector" => "NSRegularExpression",
        "NSOrthography" => "NSObject",
        "NSLinguisticTagger" => "NSObject",
        "NSXMLParser" => "NSObject",
        "NSFileWrapper" => "NSObject",
        "NSKeyedArchiver" => "NSArchiver",
        "NSKeyedUnarchiver" => "NSUnarchiver",
        "NSDateFormatter" => "NSFormatter",
        "NSNumberFormatter" => "NSFormatter",
        "NSByteCountFormatter" => "NSFormatter",
        "NSMeasurementFormatter" => "NSFormatter",
        "NSListFormatter" => "NSFormatter",
        "NSRelativeDateTimeFormatter" => "NSFormatter",
        "NSDateComponentsFormatter" => "NSFormatter",
        "NSDateIntervalFormatter" => "NSFormatter",
        "NSHTTPURLResponse" => "NSURLResponse",
        "NSMutableURLRequest" => "NSURLRequest",
        "NSURLSessionDataTask" => "NSURLSessionTask",
        "NSURLSessionDownloadTask" => "NSURLSessionTask",
        "NSURLSessionUploadTask" => "NSURLSessionDataTask",
        "NSURLSessionStreamTask" => "NSURLSessionTask",
        "NSURLSessionWebSocketTask" => "NSURLSessionTask",
        "NSStream" => "NSObject",
        "NSInputStream" => "NSStream",
        "NSOutputStream" => "NSStream",
        "NSHTTPCookie" => "NSObject",
        "NSHTTPCookieStorage" => "NSObject",
        "NSHost" => "NSObject",
        "NSNetService" => "NSObject",
        "NSNetServiceBrowser" => "NSObject",
        "NSUbiquitousKeyValueStore" => "NSObject",
        "NSFileCoordinator" => "NSObject",
        "NSFileAccessIntent" => "NSObject",
        "NSItemProvider" => "NSObject",
        "NSFilePromiseProvider" => "NSItemProvider",
        "NSFileProviderDomain" => "NSObject",
        "NSFileProviderManager" => "NSObject",
        "NSFileProviderService" => "NSObject",
        "NSMetadataItem" => "NSObject",
        "NSMetadataQueryResultGroup" => "NSObject",
        "NSMetadataQueryAttributeValueTuple" => "NSObject",
        "NSMetadataQuery" => "NSObject",
        "NSNotificationQueue" => "NSObject",
        "NSExtensionItem" => "NSObject",
        "NSBackgroundActivityScheduler" => "NSObject",
        "NSUnitConverterLinear" => "NSUnitConverter",
        "NSDimension" => "NSUnit",
        "NSArchiver" => "NSCoder",
        "NSUnarchiver" => "NSCoder",
        "NSDirectoryEnumerator" => "NSEnumerator",
        "NSISO8601DateFormatter" => "NSFormatter",
        "NSPersonNameComponentsFormatter" => "NSFormatter",
        "NSEnergyFormatter" => "NSFormatter",
        "NSMassFormatter" => "NSFormatter",
        "NSLengthFormatter" => "NSFormatter",
        "NSMachPort" => "NSPort",
        "NSMessagePort" => "NSPort",
        "NSMachPortNameServer" => "NSPortNameServer",
        "NSMessagePortNameServer" => "NSPortNameServer",
        "NSDistributedNotificationCenter" => "NSNotificationCenter",
        "NSUnitLength" | "NSUnitAngle" | "NSUnitArea" | "NSUnitDuration" | "NSUnitMass"
        | "NSUnitTemperature" | "NSUnitVolume" | "NSUnitSpeed" | "NSUnitEnergy"
        | "NSUnitPower" | "NSUnitPressure" | "NSUnitElectricCharge"
        | "NSUnitElectricCurrent" | "NSUnitElectricPotentialDifference"
        | "NSUnitElectricResistance" | "NSUnitFrequency" | "NSUnitIlluminance"
        | "NSUnitInformationStorage" | "NSUnitAcceleration" | "NSUnitConcentrationMass"
        | "NSUnitDispersion" | "NSUnitFuelEfficiency" => "NSDimension",
        _ => "NSObject",
    })
}

/// True when `actual` is `class` or a subclass of it in the
/// Foundation hierarchy.
pub fn is_subclass_of(actual: &str, class: &str) -> bool {
    let mut current = Some(actual);
    for _ in 0..32 {
        let Some(name) = current else { return false };
        if name == class {
            return true;
        }
        current = foundation_superclass(name);
    }
    false
}

/// Dictionaries at least this large get a value-hash key
/// index; smaller ones keep the linear scan, which is faster
/// than hashing at that size.
pub(crate) const DICT_INDEX_THRESHOLD: usize = 16;

/// Value-hash index over one dictionary's entries: entry
/// positions bucketed by key hash, plus the positions of
/// keys that cannot be hashed by value (mutable keys, whose
/// value can change after insertion, and identity-equality
/// types). Lookup checks bucket and fallback positions
/// merged in entry order, so first-match and entry order
/// match the linear scan exactly.
#[derive(Debug, Clone)]
pub(crate) struct DictKeyIndex {
    buckets: HashMap<u64, Vec<usize>>,
    fallback: Vec<usize>,
    len: usize,
    first_key: Option<ObjectId>,
    last_key: Option<ObjectId>,
}

#[cfg(test)]
thread_local! {
    /// Top-level objects_equal calls on this thread; lets
    /// tests prove dictionary lookup is not a linear scan.
    pub(crate) static OBJECTS_EQUAL_CALLS: std::cell::Cell<u64> =
        const { std::cell::Cell::new(0) };
}

/// The Foundation runtime: object registry plus the Objective-C
/// class and selector registrations for the implemented classes.
pub struct FoundationRuntime {
    pub objc: ObjCRuntime,
    objects: HashMap<ObjectId, FoundationObject>,
    next_id: u64,
    /// Singleton objects by role: "notificationCenter",
    /// "runLoop", "mainRunLoop", "processInfo", "fileManager",
    /// "mainBundle", "null", "cookieStorage", "urlCache",
    /// "credentialStorage", "operationQueue.main".
    pub(crate) singletons: HashMap<&'static str, ObjectId>,
    /// Host directory guest sandbox paths resolve under.
    pub(crate) sandbox_root: std::path::PathBuf,
    /// The app bundle's file table (relative path to bytes),
    /// filled by the bridge at launch.
    pub(crate) bundle_name: String,
    pub(crate) bundle_files: HashMap<String, Vec<u8>>,
    pub(crate) bundle_info: Option<ObjectId>,
    pub(crate) process_arguments: Vec<String>,
    pub(crate) process_environment: HashMap<String, String>,
    /// NSProcessInfo setProcessName: override; None answers
    /// the basename of argv[0].
    pub(crate) process_name_override: Option<String>,
    /// Live NSProcessInfo activity tokens:
    /// (token id, options, reason), ended by endActivity:.
    pub(crate) active_activities: Vec<(u64, i64, String)>,
    /// NSProcessInfo disable/enableSuddenTermination count.
    pub(crate) sudden_termination_disable_count: i64,
    /// Reasons holding automatic termination disabled.
    pub(crate) automatic_termination_reasons: Vec<String>,
    /// NSProcessInfo automaticTerminationSupportEnabled.
    pub(crate) automatic_termination_support_enabled: bool,
    /// Test clock override for NSDate/NSTimer/NSRunLoop.
    pub(crate) now_override: Option<f64>,
    pub(crate) kvo: Vec<crate::wave1::KvoEntry>,
    pub(crate) scheduled_performs: Vec<crate::wave1::ScheduledPerform>,
    /// KVO changes waiting for bridge delivery.
    pub(crate) pending_kvo: Vec<crate::wave1::PendingKvo>,
    /// performSelector requests waiting for bridge delivery.
    pub(crate) pending_performs: Vec<crate::wave1::PendingPerform>,
    /// Notifications waiting for bridge delivery to guest
    /// observers.
    pub(crate) pending_notifications: Vec<crate::wave1::PendingNotification>,
    /// NSNotificationQueues with ASAP/idle entries waiting
    /// for the next run-loop due-work pass.
    pub(crate) notification_queues: Vec<ObjectId>,
    /// Timers waiting for bridge delivery (target/selector
    /// and block timers).
    pub(crate) pending_timers: Vec<crate::wave1::PendingTimer>,
    /// XML parser delegate events waiting for bridge delivery.
    pub(crate) pending_xml_events: Vec<crate::wave1::PendingXmlEvent>,
    /// NSStream delegate events waiting for bridge delivery.
    pub(crate) pending_stream_events: Vec<crate::wave1::PendingStreamEvent>,
    /// NSNetService/Browser delegate events waiting for bridge delivery.
    pub(crate) pending_net_events: Vec<crate::wave1::PendingNetEvent>,
    /// Local Bonjour registry: published services, searching
    /// browsers and TXT monitors. No mDNS traffic ever leaves
    /// the sandbox; publish, browse and resolve meet here.
    pub(crate) net_published: Vec<ObjectId>,
    pub(crate) net_browsers: Vec<ObjectId>,
    pub(crate) net_monitors: Vec<ObjectId>,
    /// Block invocations waiting for bridge execution:
    /// (block address, integer arguments).
    pub(crate) pending_blocks: Vec<crate::wave1::PendingBlock>,
    /// NSCache limit evictions waiting for bridge delivery
    /// of cache:willEvictObject: to the delegate.
    pub(crate) pending_cache_evictions: Vec<crate::wave1::PendingCacheEviction>,
    pub(crate) current_progress: Option<ObjectId>,
    pub(crate) start_time: f64,
    /// NSUserDefaults persistent domains by suite name.
    pub(crate) defaults_stores: HashMap<String, Vec<(String, ObjectId)>>,
    /// NSUserDefaults registration domain.
    pub(crate) defaults_registration: Vec<(String, ObjectId)>,
    /// NSUbiquitousKeyValueStore local entries. iCloud
    /// sync is impossible here (no Apple account or
    /// server), so the store persists only in the app
    /// sandbox and never leaves the device.
    pub(crate) kv_entries: Vec<(String, ObjectId)>,
    pub(crate) kv_loaded: bool,
    pub(crate) kv_initial_sync_done: bool,
    /// NSFileCoordinator class registry of presenters in
    /// this guest process, in registration order.
    pub(crate) file_presenters: Vec<ObjectId>,
    /// NSFileProviderManager in-process domain registry,
    /// in registration order. No daemon backs it.
    pub(crate) file_provider_domains: Vec<ObjectId>,
    /// Presenter callbacks waiting for bridge delivery.
    /// Kept apart from net events so the bridge drains
    /// them after accessor blocks: a presenter hears
    /// presentedItemDidChange only once the coordinated
    /// write it describes has actually run.
    pub(crate) pending_presenter_events: Vec<crate::wave1::PendingNetEvent>,
    /// Counter naming ForUploading snapshot copies.
    pub(crate) coordinator_upload_seq: u64,
    /// Counter naming NSItemProvider file copies.
    pub(crate) provider_file_seq: u64,
    /// NSURL resource values set by the app, by URL string.
    pub(crate) url_resource_values: HashMap<String, Vec<(String, ObjectId)>>,
    /// Registered NSValueTransformers by name.
    pub(crate) value_transformers: Vec<(String, ObjectId)>,
    /// Fast-enumeration mutation counters by collection.
    pub(crate) mutation_counters: HashMap<ObjectId, u64>,
    pub(crate) next_activity_id: u64,
    /// Guest NSURLProtocol subclasses registered by address.
    pub(crate) registered_protocol_classes: Vec<u64>,
    /// NSURLProtocol properties by request, key and value.
    pub(crate) protocol_properties: Vec<(ObjectId, String, ObjectId)>,
    /// The default time zone name (setDefaultTimeZone:).
    pub(crate) default_time_zone: Option<String>,
    /// The shared NSURLCache override (setSharedURLCache:).
    pub(crate) shared_url_cache: Option<ObjectId>,
    /// Fields harvested from guest objects' encodeWithCoder:,
    /// by the object's foundation id, for archiving.
    pub(crate) archived_fields: Vec<(ObjectId, Vec<(String, crate::wave1::ArchivedField)>)>,
    /// Guest-class objects produced by unarchiving, waiting
    /// for the bridge to allocate the guest instance and call
    /// initWithCoder:.
    pub(crate) pending_unarchives: Vec<(ObjectId, Vec<(String, crate::wave1::ArchivedField)>)>,
    /// NSProgress becomeCurrent stack.
    pub(crate) progress_stack: Vec<ObjectId>,
    /// NSProgress performAsCurrent receivers to resign
    /// after their blocks are delivered.
    pub(crate) progress_perform_resign: Vec<ObjectId>,
    /// Queue whose operation blocks are awaiting bridge
    /// delivery; +currentQueue answers it until the
    /// bridge finishes the outermost drain.
    pub(crate) current_operation_queue: Option<ObjectId>,
    /// Next NSURLSessionTask identifier.
    pub(crate) next_task_id: u64,
    pub(crate) default_archiver_class_names: Vec<(String, String)>,
    pub(crate) default_unarchiver_class_map: Vec<(String, String)>,
    pub(crate) external_objects: Vec<(u64, ObjectId)>,
    pub(crate) dependent_keys:
        std::collections::HashMap<(String, String), Vec<String>>,
    pub(crate) default_decimal_behavior: Option<ObjectId>,
    pub(crate) attr_string_backing: std::collections::HashMap<ObjectId, ObjectId>,
    /// Value-hash key indexes for large dictionaries, by
    /// dictionary id. Maintained by every dictionary
    /// mutation path; a stale index (length or end keys
    /// disagreeing with the entries) is ignored on lookup.
    pub(crate) dict_indexes: HashMap<ObjectId, DictKeyIndex>,
    /// Interned NSNumber instances for -128..=127 and the
    /// two booleans, as NSNumber caches small values.
    interned_small_ints: [Option<ObjectId>; 256],
    interned_bools: [Option<ObjectId>; 2],
    /// Guest locale/appearance prefs following the host
    /// settings, with per-field change stamps.
    pub(crate) guest_locale: crate::host_locale::GuestLocaleStore,
    /// Property values stored by the selectors_foundation
    /// batch handlers, by (receiver, property).
    pub(crate) batch_properties: HashMap<(ObjectId, String), FoundationValue>,
    /// Shared instances vended by batch singleton factories.
    pub(crate) batch_singletons: HashMap<String, ObjectId>,
    /// NSHost cache: enabled by default, keyed by
    /// "name:<lowercased>" and "addr:<canonical>".
    pub(crate) host_cache_enabled: bool,
    pub(crate) host_cache: Vec<(String, ObjectId)>,
}

impl FoundationRuntime {
    pub fn new() -> Self {
        let start_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0);
        let mut runtime = Self {
            objc: ObjCRuntime::new(),
            objects: HashMap::new(),
            next_id: 1,
            singletons: HashMap::new(),
            sandbox_root: std::env::temp_dir().join("ios-runtime-sandbox"),
            bundle_name: "App".to_string(),
            bundle_files: HashMap::new(),
            bundle_info: None,
            process_arguments: vec!["iOSRuntime".to_string()],
            process_environment: HashMap::new(),
            process_name_override: None,
            active_activities: Vec::new(),
            sudden_termination_disable_count: 0,
            automatic_termination_reasons: Vec::new(),
            automatic_termination_support_enabled: false,
            now_override: None,
            kvo: Vec::new(),
            scheduled_performs: Vec::new(),
            pending_kvo: Vec::new(),
            pending_performs: Vec::new(),
            pending_notifications: Vec::new(),
            notification_queues: Vec::new(),
            pending_timers: Vec::new(),
            pending_xml_events: Vec::new(),
            pending_stream_events: Vec::new(),
            pending_net_events: Vec::new(),
            net_published: Vec::new(),
            net_browsers: Vec::new(),
            net_monitors: Vec::new(),
            pending_blocks: Vec::new(),
            pending_cache_evictions: Vec::new(),
            current_progress: None,
            start_time,
            defaults_stores: HashMap::new(),
            defaults_registration: Vec::new(),
            kv_entries: Vec::new(),
            kv_loaded: false,
            kv_initial_sync_done: false,
            file_presenters: Vec::new(),
            file_provider_domains: Vec::new(),
            pending_presenter_events: Vec::new(),
            coordinator_upload_seq: 0,
            provider_file_seq: 0,
            url_resource_values: HashMap::new(),
            value_transformers: Vec::new(),
            mutation_counters: HashMap::new(),
            next_activity_id: 1,
            registered_protocol_classes: Vec::new(),
            protocol_properties: Vec::new(),
            default_time_zone: None,
            shared_url_cache: None,
            archived_fields: Vec::new(),
            pending_unarchives: Vec::new(),
            progress_stack: Vec::new(),
            progress_perform_resign: Vec::new(),
            current_operation_queue: None,
            next_task_id: 1,
            default_archiver_class_names: Vec::new(),
            default_unarchiver_class_map: Vec::new(),
            external_objects: Vec::new(),
            dependent_keys: std::collections::HashMap::new(),
            default_decimal_behavior: None,
            attr_string_backing: std::collections::HashMap::new(),
            dict_indexes: HashMap::new(),
            interned_small_ints: [None; 256],
            interned_bools: [None; 2],
            guest_locale: crate::host_locale::GuestLocaleStore::new(),
            batch_properties: HashMap::new(),
            batch_singletons: HashMap::new(),
            host_cache_enabled: true,
            host_cache: Vec::new(),
        };
        runtime.register_classes();
        runtime
    }

    /// Point guest sandbox paths at a host directory.
    pub fn set_sandbox_root(&mut self, root: std::path::PathBuf) {
        self.sandbox_root = root;
    }

    /// Install the app bundle's files (relative paths such as
    /// "Info.plist" and "Localizable.strings").
    pub fn set_bundle(&mut self, name: String, files: HashMap<String, Vec<u8>>) {
        self.bundle_name = name;
        self.bundle_files = files;
        self.bundle_info = None;
    }

    pub fn set_process_info(
        &mut self,
        arguments: Vec<String>,
        environment: HashMap<String, String>,
    ) {
        self.process_arguments = arguments;
        self.process_environment = environment;
        // A new process identity drops any guest-set name.
        self.process_name_override = None;
    }

    /// Pin the clock (tests); None restores the wall clock.
    pub fn set_now_override(&mut self, now: Option<f64>) {
        self.now_override = now;
    }

    /// Inject host (Android) locale/appearance settings.
    /// Each guest preference is rewritten only when the
    /// host value changed since the last write, so a
    /// guest-side choice survives until the host changes.
    /// Reading the host settings themselves is packaging;
    /// see `host_locale`.
    pub fn apply_host_locale_settings(
        &mut self,
        settings: &crate::host_locale::HostLocaleSettings,
    ) -> crate::host_locale::ApplyReport {
        self.guest_locale.apply_host_settings(settings)
    }

    /// The guest locale/appearance preferences currently
    /// in effect.
    pub fn guest_locale_prefs(&self) -> &crate::host_locale::GuestLocalePrefs {
        &self.guest_locale.current
    }

    pub fn now(&self) -> f64 {
        self.now_override.unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs_f64())
                .unwrap_or(0.0)
        })
    }

    fn register_classes(&mut self) {
        let classes = crate::selectors_foundation::merge_batch_classes(crate::wave1::all_classes());
        for (i, mut class) in classes.into_iter().enumerate() {
            class.id = objc_runtime::ClassId((i + 1) as u32);
            for m in &class.methods {
                self.objc.register_selector(&m.name);
            }
            self.objc.classes.push(class);
        }
    }

    fn alloc(&mut self, object: FoundationObject) -> ObjectId {
        // A dictionary created with its entries in place
        // (plist/JSON/copy paths) gets its key index here,
        // the one construction choke point.
        let index = match &object {
            FoundationObject::Dictionary { entries, .. } => self.build_dict_index(entries),
            _ => None,
        };
        let id = ObjectId(self.next_id);
        self.next_id += 1;
        self.objects.insert(id, object);
        if let Some(index) = index {
            self.dict_indexes.insert(id, index);
        }
        id
    }

    fn get(&self, id: ObjectId) -> Result<&FoundationObject, FoundationError> {
        self.objects
            .get(&id)
            .ok_or(FoundationError::InvalidObject(id))
    }

    fn get_mut(&mut self, id: ObjectId) -> Result<&mut FoundationObject, FoundationError> {
        self.objects
            .get_mut(&id)
            .ok_or(FoundationError::InvalidObject(id))
    }

    /// The class name of a registered object, for KVC dispatch.
    pub fn object_class_name(&self, id: ObjectId) -> Result<String, FoundationError> {
        self.class_name_of(id)
    }

    pub fn class_name_of(&self, id: ObjectId) -> Result<String, FoundationError> {
        Ok(match self.get(id)? {
            FoundationObject::PlainObject => "NSObject".to_string(),
            FoundationObject::String(_) => "NSString".to_string(),
            FoundationObject::MutableString(_) => "NSMutableString".to_string(),
            FoundationObject::Number(_) => "NSNumber".to_string(),
            FoundationObject::Array(_) => "NSArray".to_string(),
            FoundationObject::MutableArray(_) => "NSMutableArray".to_string(),
            FoundationObject::Dictionary { mutable, .. } => {
                if *mutable {
                    "NSMutableDictionary".to_string()
                } else {
                    "NSDictionary".to_string()
                }
            }
            FoundationObject::Date(_) => "NSDate".to_string(),
            FoundationObject::Url(_) => "NSURL".to_string(),
            FoundationObject::Data(_) => "NSData".to_string(),
            FoundationObject::MutableData(_) => "NSMutableData".to_string(),
            FoundationObject::Set(_) => "NSSet".to_string(),
            FoundationObject::MutableSet(_) => "NSMutableSet".to_string(),
            FoundationObject::CountedSet(_) => "NSCountedSet".to_string(),
            FoundationObject::OrderedSet(_) => "NSOrderedSet".to_string(),
            FoundationObject::MutableOrderedSet(_) => "NSMutableOrderedSet".to_string(),
            FoundationObject::Error { .. } => "NSError".to_string(),
            FoundationObject::Uuid(_) => "NSUUID".to_string(),
            FoundationObject::Value(_) => "NSValue".to_string(),
            FoundationObject::Null => "NSNull".to_string(),
            FoundationObject::IndexPath(_) => "NSIndexPath".to_string(),
            FoundationObject::IndexSet { mutable, .. } => {
                if *mutable {
                    "NSMutableIndexSet".to_string()
                } else {
                    "NSIndexSet".to_string()
                }
            }
            FoundationObject::CharacterSet { mutable, .. } => {
                if *mutable {
                    "NSMutableCharacterSet".to_string()
                } else {
                    "NSCharacterSet".to_string()
                }
            }
            FoundationObject::AttributedString { mutable, .. } => {
                if *mutable {
                    "NSMutableAttributedString".to_string()
                } else {
                    "NSAttributedString".to_string()
                }
            }
            FoundationObject::ParagraphStyle { mutable, .. } => {
                if *mutable {
                    "NSMutableParagraphStyle".to_string()
                } else {
                    "NSParagraphStyle".to_string()
                }
            }
            FoundationObject::Cache { .. } => "NSCache".to_string(),
            FoundationObject::UrlComponents(_) => "NSURLComponents".to_string(),
            FoundationObject::QueryItem { .. } => "NSURLQueryItem".to_string(),
            FoundationObject::DateComponents(_) => "NSDateComponents".to_string(),
            FoundationObject::Calendar(_) => "NSCalendar".to_string(),
            FoundationObject::TimeZone { .. } => "NSTimeZone".to_string(),
            FoundationObject::Locale { .. } => "NSLocale".to_string(),
            FoundationObject::Formatter => "NSFormatter".to_string(),
            FoundationObject::DateFormatter(_) => "NSDateFormatter".to_string(),
            FoundationObject::NumberFormatter(_) => "NSNumberFormatter".to_string(),
            FoundationObject::ByteCountFormatter(_) => "NSByteCountFormatter".to_string(),
            FoundationObject::MeasurementFormatter(_) => "NSMeasurementFormatter".to_string(),
            FoundationObject::ListFormatter { .. } => "NSListFormatter".to_string(),
            FoundationObject::RelativeDateTimeFormatter(_) => {
                "NSRelativeDateTimeFormatter".to_string()
            }
            FoundationObject::DateComponentsFormatter(_) => {
                "NSDateComponentsFormatter".to_string()
            }
            FoundationObject::DateIntervalFormatter(_) => "NSDateIntervalFormatter".to_string(),
            FoundationObject::DateInterval { .. } => "NSDateInterval".to_string(),
            FoundationObject::DecimalNumber(_) => "NSDecimalNumber".to_string(),
            FoundationObject::DecimalNumberHandler(_) => "NSDecimalNumberHandler".to_string(),
            FoundationObject::Regex(state) => {
                if state.checking_types.is_some() {
                    "NSDataDetector".to_string()
                } else {
                    "NSRegularExpression".to_string()
                }
            }
            FoundationObject::TextCheckingResult(_) => "NSTextCheckingResult".to_string(),
            FoundationObject::Predicate(state) => state.class_name().to_string(),
            FoundationObject::Expression(_) => "NSExpression".to_string(),
            FoundationObject::SortDescriptor { .. } => "NSSortDescriptor".to_string(),
            FoundationObject::Notification { .. } => "NSNotification".to_string(),
            FoundationObject::NotificationCenter(_) => "NSNotificationCenter".to_string(),
            FoundationObject::NotificationQueue { .. } => {
                "NSNotificationQueue".to_string()
            }
            FoundationObject::ExtensionItem { .. } => {
                "NSExtensionItem".to_string()
            }
            FoundationObject::BackgroundActivityScheduler { .. } => {
                "NSBackgroundActivityScheduler".to_string()
            }
            FoundationObject::MarkdownSourcePosition { .. } => {
                "NSAttributedStringMarkdownSourcePosition".to_string()
            }
            FoundationObject::Timer(_) => "NSTimer".to_string(),
            FoundationObject::RunLoop(_) => "NSRunLoop".to_string(),
            FoundationObject::Operation(_) => "NSOperation".to_string(),
            FoundationObject::BlockOperation(_) => "NSBlockOperation".to_string(),
            FoundationObject::InvocationOperation(_) => {
                "NSInvocationOperation".to_string()
            }
            FoundationObject::OperationQueue(_) => "NSOperationQueue".to_string(),
            FoundationObject::UndoManager(_) => "NSUndoManager".to_string(),
            FoundationObject::Lock { recursive, .. } => {
                if *recursive {
                    "NSRecursiveLock".to_string()
                } else {
                    "NSLock".to_string()
                }
            }
            FoundationObject::Condition { .. } => "NSCondition".to_string(),
            FoundationObject::ConditionLock { .. } => "NSConditionLock".to_string(),
            FoundationObject::MethodSignature { .. } => "NSMethodSignature".to_string(),
            FoundationObject::Invocation(_) => "NSInvocation".to_string(),
            FoundationObject::KeyedArchiver(_) => "NSKeyedArchiver".to_string(),
            FoundationObject::KeyedUnarchiver(_) => "NSKeyedUnarchiver".to_string(),
            FoundationObject::Coder(_) => "NSCoder".to_string(),
            FoundationObject::FileHandle(_) => "NSFileHandle".to_string(),
            FoundationObject::Pipe(_) => "NSPipe".to_string(),
            FoundationObject::FileManager => "NSFileManager".to_string(),
            FoundationObject::Bundle(_) => "NSBundle".to_string(),
            FoundationObject::ProcessInfo => "NSProcessInfo".to_string(),
            FoundationObject::Progress(_) => "NSProgress".to_string(),
            FoundationObject::UserActivity(_) => "NSUserActivity".to_string(),
            FoundationObject::ItemProvider(state) => {
                if state.promise {
                    "NSFilePromiseProvider".to_string()
                } else {
                    "NSItemProvider".to_string()
                }
            }
            FoundationObject::Stream(state) => state.class_name().to_string(),
            FoundationObject::HttpCookie(_) => "NSHTTPCookie".to_string(),
            FoundationObject::HttpCookieStorage(_) => "NSHTTPCookieStorage".to_string(),
            FoundationObject::Host(_) => "NSHost".to_string(),
            FoundationObject::NetService(_) => "NSNetService".to_string(),
            FoundationObject::NetServiceBrowser(_) => "NSNetServiceBrowser".to_string(),
            FoundationObject::UrlCache(_) => "NSURLCache".to_string(),
            FoundationObject::CachedUrlResponse(_) => "NSCachedURLResponse".to_string(),
            FoundationObject::UrlCredential(_) => "NSURLCredential".to_string(),
            FoundationObject::UrlCredentialStorage(_) => "NSURLCredentialStorage".to_string(),
            FoundationObject::UrlProtectionSpace(_) => "NSURLProtectionSpace".to_string(),
            FoundationObject::UrlAuthenticationChallenge(_) => {
                "NSURLAuthenticationChallenge".to_string()
            }
            FoundationObject::UrlRequest(state) => {
                if state.mutable {
                    "NSMutableURLRequest".to_string()
                } else {
                    "NSURLRequest".to_string()
                }
            }
            FoundationObject::UrlResponse(state) => {
                if state.http {
                    "NSHTTPURLResponse".to_string()
                } else {
                    "NSURLResponse".to_string()
                }
            }
            FoundationObject::UrlSession(_) => "NSURLSession".to_string(),
            FoundationObject::UrlSessionConfiguration(_) => {
                "NSURLSessionConfiguration".to_string()
            }
            FoundationObject::UrlSessionTask(state) => state.class_name().to_string(),
            FoundationObject::Measurement { .. } => "NSMeasurement".to_string(),
            FoundationObject::Unit { dimension, .. } => dimension.clone(),
            FoundationObject::Enumerator { .. } => "NSEnumerator".to_string(),
            FoundationObject::MapTable(_) => "NSMapTable".to_string(),
            FoundationObject::HashTable(_) => "NSHashTable".to_string(),
            FoundationObject::PointerArray(_) => "NSPointerArray".to_string(),
            FoundationObject::XmlParser(_) => "NSXMLParser".to_string(),
            FoundationObject::FileWrapper(_) => "NSFileWrapper".to_string(),
            FoundationObject::UserDefaults { .. } => "NSUserDefaults".to_string(),
            FoundationObject::UbiquitousKeyValueStore => {
                "NSUbiquitousKeyValueStore".to_string()
            }
            FoundationObject::ValueTransformer { .. } => "NSValueTransformer".to_string(),
            FoundationObject::AutoreleasePool { .. } => "NSAutoreleasePool".to_string(),
            FoundationObject::Exception { .. } => "NSException".to_string(),
            FoundationObject::Thread { .. } => "NSThread".to_string(),
            FoundationObject::Port { kind, .. } => kind.to_string(),
            FoundationObject::LinguisticTagger { .. } => "NSLinguisticTagger".to_string(),
            FoundationObject::Orthography { .. } => "NSOrthography".to_string(),
            FoundationObject::PersonNameComponents { .. } => {
                "NSPersonNameComponents".to_string()
            }
            FoundationObject::PersonNameFormatter { .. } => {
                "NSPersonNameComponentsFormatter".to_string()
            }
            FoundationObject::Iso8601Formatter { .. } => "NSISO8601DateFormatter".to_string(),
            FoundationObject::EnergyFormatter { .. } => "NSEnergyFormatter".to_string(),
            FoundationObject::MassFormatter { .. } => "NSMassFormatter".to_string(),
            FoundationObject::LengthFormatter { .. } => "NSLengthFormatter".to_string(),
            FoundationObject::AffineTransform { .. } => "NSAffineTransform".to_string(),
            FoundationObject::Scanner(_) => "NSScanner".to_string(),
            FoundationObject::DiffChange { .. } => "NSOrderedCollectionChange".to_string(),
            FoundationObject::Diff { .. } => "NSOrderedCollectionDifference".to_string(),
            FoundationObject::BundleResourceRequest { .. } => {
                "NSBundleResourceRequest".to_string()
            }
            FoundationObject::FileVersion { .. } => "NSFileVersion".to_string(),
            FoundationObject::DistributedLock { .. } => {
                "NSDistributedLock".to_string()
            }
            FoundationObject::PortCoder { .. } => {
                "NSPortCoder".to_string()
            }
            FoundationObject::DistantObject { .. } => {
                "NSDistantObject".to_string()
            }
            FoundationObject::Connection { .. } => {
                "NSConnection".to_string()
            }
            FoundationObject::ProtocolChecker { .. } => {
                "NSProtocolChecker".to_string()
            }
            FoundationObject::DistantObjectRequest {
                ..
            } => "NSDistantObjectRequest".to_string(),
            FoundationObject::MarkdownParsingOptions {
                ..
            } => {
                "NSAttributedStringMarkdownParsingOptions"
                    .to_string()
            }
            FoundationObject::ClassDescription {
                ..
            } => "NSClassDescription".to_string(),
            FoundationObject::ScriptClassDescription {
                ..
            } => "NSScriptClassDescription".to_string(),
            FoundationObject::ScriptCoercionHandler {
                ..
            } => "NSScriptCoercionHandler".to_string(),
            FoundationObject::ScriptCommand {
                ..
            } => "NSScriptCommand".to_string(),
            FoundationObject::ScriptCommandDescription {
                ..
            } => "NSScriptCommandDescription".to_string(),
            FoundationObject::FileAccessIntent { .. } => "NSFileAccessIntent".to_string(),
            FoundationObject::FileCoordinator { .. } => "NSFileCoordinator".to_string(),
            FoundationObject::FileProviderDomain { .. } => {
                "NSFileProviderDomain".to_string()
            }
            FoundationObject::FileProviderManager { .. } => {
                "NSFileProviderManager".to_string()
            }
            FoundationObject::FileProviderService { .. } => {
                "NSFileProviderService".to_string()
            }
            FoundationObject::MetadataItem { .. } => {
                "NSMetadataItem".to_string()
            }
            FoundationObject::MetadataQueryResultGroup { .. } => {
                "NSMetadataQueryResultGroup".to_string()
            }
            FoundationObject::MetadataQueryAttributeValueTuple {
                ..
            } => "NSMetadataQueryAttributeValueTuple".to_string(),
            FoundationObject::MetadataQuery { .. } => {
                "NSMetadataQuery".to_string()
            }
            FoundationObject::TaskMetrics(_) => "NSURLSessionTaskMetrics".to_string(),
            FoundationObject::TransactionMetrics(_) => {
                "NSURLSessionTaskTransactionMetrics".to_string()
            }
            FoundationObject::WebSocketMessage { .. } => {
                "NSURLSessionWebSocketMessage".to_string()
            }
            FoundationObject::UrlProtocol { .. } => "NSURLProtocol".to_string(),
            FoundationObject::UrlConnection { .. } => "NSURLConnection".to_string(),
            FoundationObject::UrlDownload { .. } => "NSURLDownload".to_string(),
            FoundationObject::AssertionHandler => "NSAssertionHandler".to_string(),
            FoundationObject::PointerFunctions { .. } => "NSPointerFunctions".to_string(),
            FoundationObject::TextTab { .. } => "NSTextTab".to_string(),
            FoundationObject::TextBlock { .. } => "NSTextBlock".to_string(),
            FoundationObject::TextList { .. } => "NSTextList".to_string(),
            FoundationObject::UndoProxy { .. } => "NSUndoManagerProxy".to_string(),
            FoundationObject::KvcProxy { .. } => "NSKVCProxy".to_string(),
            FoundationObject::ActivityToken { .. } => "NSObject".to_string(),
            FoundationObject::External { class, .. } => class.clone(),
        })
    }

    /// The guest address an External object stands for.
    pub fn external_addr(&self, id: ObjectId) -> Option<u64> {
        match self.objects.get(&id) {
            Some(FoundationObject::External { addr, .. }) => Some(*addr),
            _ => None,
        }
    }

    /// Register (or fetch) the External stand-in for a guest
    /// address outside the Foundation registry.
    pub fn external(&mut self, addr: u64, class: &str) -> ObjectId {
        for (id, object) in &self.objects {
            if let FoundationObject::External { addr: a, .. } = object {
                if *a == addr {
                    return *id;
                }
            }
        }
        self.alloc(FoundationObject::External {
            addr,
            class: class.to_string(),
        })
    }

    /// Create an NSString.
    pub fn nsstring(&mut self, s: &str) -> ObjectId {
        self.alloc(FoundationObject::String(s.to_string()))
    }

    /// The UTF-8 contents of an NSString or NSMutableString, or
    /// None for other types.
    /// Serialize NSUserDefaults persistent domains to a
    /// line format the bridge persists in the app sandbox:
    /// suite, key, type tag, escaped value. Strings, numbers,
    /// booleans, and arrays of strings round-trip; other
    /// value types are skipped.
    /// All persistent-domain entries as (suite, key, id),
    /// for bridge-side materialization of guest values.
    pub fn defaults_entries(&self) -> Vec<(String, String, ObjectId)> {
        let mut out = Vec::new();
        for (suite, store) in &self.defaults_stores {
            for (key, id) in store {
                out.push((suite.clone(), key.clone(), *id));
            }
        }
        out
    }

    /// Replace one persistent-domain value (materialized
    /// guest values become foundation values here).
    pub fn set_default_value(&mut self, suite: &str, key: &str, id: ObjectId) {
        let store = self.defaults_stores.entry(suite.to_string()).or_default();
        if let Some(slot) = store.iter_mut().find(|(k, _)| k == key) {
            slot.1 = id;
        } else {
            store.push((key.to_string(), id));
        }
    }

    /// A foundation NSArray of foundation NSStrings.
    pub fn make_string_array(&mut self, items: &[String]) -> ObjectId {
        let ids: Vec<ObjectId> = items
            .iter()
            .map(|item| self.alloc(FoundationObject::String(item.clone())))
            .collect();
        self.alloc(FoundationObject::Array(ids))
    }

    pub fn export_defaults(&self) -> String {
        fn esc(v: &str) -> String {
            v.replace('\\', "\\\\")
                .replace('\t', "\\t")
                .replace('\n', "\\n")
                .replace('\u{1f}', "\\u001f")
        }
        let mut out = String::new();
        let mut suites: Vec<&String> = self.defaults_stores.keys().collect();
        suites.sort();
        for suite in suites {
            for (key, id) in &self.defaults_stores[suite] {
                let (tag, value) = match self.objects.get(id) {
                    Some(FoundationObject::String(v))
                    | Some(FoundationObject::MutableString(v)) => ("s", esc(v)),
                    Some(FoundationObject::Number(n)) => match n {
                        NumberValue::Bool(b) => ("b", if *b { "1".into() } else { "0".into() }),
                        NumberValue::Int(i) => ("i", i.to_string()),
                        NumberValue::UInt(u) => ("i", u.to_string()),
                        NumberValue::Double(d) => ("f", d.to_string()),
                        NumberValue::Float(f) => ("f", f.to_string()),
                        other => ("i", format!("{}", other.as_i64())),
                    },
                    Some(FoundationObject::Array(items))
                    | Some(FoundationObject::MutableArray(items)) => {
                        let parts: Vec<String> = items
                            .iter()
                            .filter_map(|item| self.nsstring_value(*item))
                            .map(|v| esc(&v))
                            .collect();
                        ("a", parts.join("\u{1f}"))
                    }
                    _ => continue,
                };
                out.push_str(&format!("{}\t{}\t{}\t{}\n", esc(suite), esc(key), tag, value));
            }
        }
        out
    }

    /// Load NSUserDefaults persistent domains written by
    /// `export_defaults`.
    pub fn import_defaults(&mut self, text: &str) {
        fn unesc(v: &str) -> String {
            let mut out = String::new();
            let mut chars = v.chars();
            while let Some(c) = chars.next() {
                if c == '\\' {
                    match chars.next() {
                        Some('t') => out.push('\t'),
                        Some('n') => out.push('\n'),
                        Some('u') => {
                            let hex: String = chars.by_ref().take(4).collect();
                            if let Ok(n) = u32::from_str_radix(&hex, 16) {
                                if let Some(ch) = char::from_u32(n) {
                                    out.push(ch);
                                }
                            }
                        }
                        Some(other) => out.push(other),
                        None => out.push('\\'),
                    }
                } else {
                    out.push(c);
                }
            }
            out
        }
        for line in text.lines() {
            let fields: Vec<&str> = line.splitn(4, '\t').collect();
            if fields.len() != 4 {
                continue;
            }
            let suite = unesc(fields[0]);
            let key = unesc(fields[1]);
            let id = match fields[2] {
                "s" => self.alloc(FoundationObject::String(unesc(fields[3]))),
                "b" => self.alloc(FoundationObject::Number(NumberValue::Bool(fields[3] == "1"))),
                "i" => match fields[3].parse::<i64>() {
                    Ok(v) => self.alloc(FoundationObject::Number(NumberValue::Int(v))),
                    Err(_) => continue,
                },
                "f" => match fields[3].parse::<f64>() {
                    Ok(v) => self.alloc(FoundationObject::Number(NumberValue::Double(v))),
                    Err(_) => continue,
                },
                "a" => {
                    let items: Vec<ObjectId> = if fields[3].is_empty() {
                        Vec::new()
                    } else {
                        fields[3]
                            .split('\u{1f}')
                            .map(|v| self.alloc(FoundationObject::String(unesc(v))))
                            .collect()
                    };
                    self.alloc(FoundationObject::Array(items))
                }
                _ => continue,
            };
            let store = self.defaults_stores.entry(suite).or_default();
            store.retain(|(k, _)| *k != key);
            store.push((key, id));
        }
    }

    /// The NSEnergyFormatterUnit stringFromJoules: picks for
    /// this formatter, for the bridge's usedUnit: out-pointer
    /// write. None when the receiver is not an energy
    /// formatter.
    pub fn energy_formatter_used_unit(&self, id: ObjectId, joules: f64) -> Option<i64> {
        match self.objects.get(&id) {
            Some(FoundationObject::EnergyFormatter { for_food, .. }) => {
                Some(crate::wave1::energy_display(joules, *for_food).1)
            }
            _ => None,
        }
    }

    /// The NSMassFormatterUnit stringFromKilograms: picks
    /// for this formatter, for the bridge's usedUnit:
    /// out-pointer write. None when the receiver is not a
    /// mass formatter.
    pub fn mass_formatter_used_unit(&self, id: ObjectId, kg: f64) -> Option<i64> {
        match self.objects.get(&id) {
            Some(FoundationObject::MassFormatter { for_person, .. }) => {
                Some(crate::wave1::mass_display(kg, *for_person).1)
            }
            _ => None,
        }
    }

    /// The NSLengthFormatterUnit stringFromMeters: picks
    /// for this formatter, for the bridge's usedUnit:
    /// out-pointer write. None when the receiver is not a
    /// length formatter.
    pub fn length_formatter_used_unit(&self, id: ObjectId, meters: f64) -> Option<i64> {
        match self.objects.get(&id) {
            Some(FoundationObject::LengthFormatter { for_person, .. }) => {
                Some(crate::wave1::length_display(meters, *for_person).1)
            }
            _ => None,
        }
    }

    pub fn nsstring_value(&self, id: ObjectId) -> Option<String> {
        match self.objects.get(&id) {
            Some(FoundationObject::String(s)) => Some(s.clone()),
            Some(FoundationObject::MutableString(s)) => Some(s.clone()),
            _ => None,
        }
    }

    /// NSString length in UTF-16 code units.
    pub fn nsstring_length(&self, id: ObjectId) -> Result<usize, FoundationError> {
        match self.get(id)? {
            FoundationObject::String(s) => Ok(s.encode_utf16().count()),
            FoundationObject::MutableString(s) => Ok(s.encode_utf16().count()),
            _ => Err(FoundationError::TypeMismatch {
                expected: "NSString",
                value: format!("{:?}", self.get(id)?),
            }),
        }
    }

    /// Create an empty NSMutableString.
    pub fn nsmutable_string(&mut self) -> ObjectId {
        self.alloc(FoundationObject::MutableString(String::new()))
    }

    /// Create an NSMutableString with contents.
    pub fn nsmutable_string_with(&mut self, s: &str) -> ObjectId {
        self.alloc(FoundationObject::MutableString(s.to_string()))
    }

    fn mutable_string(&mut self, id: ObjectId) -> Result<&mut String, FoundationError> {
        // Validate first so a missing id reports InvalidObject.
        let _ = self.get(id)?;
        match self.get_mut(id)? {
            FoundationObject::MutableString(s) => Ok(s),
            _ => Err(FoundationError::TypeMismatch {
                expected: "NSMutableString",
                value: format!("object {}", id.0),
            }),
        }
    }

    /// Append a Rust string to an NSMutableString.
    pub fn mutable_string_append_str(&mut self, id: ObjectId, s: &str) -> Result<(), FoundationError> {
        self.mutable_string(id)?.push_str(s);
        Ok(())
    }

    /// Replace an NSMutableString's contents.
    pub fn mutable_string_set(&mut self, id: ObjectId, s: &str) -> Result<(), FoundationError> {
        *self.mutable_string(id)? = s.to_string();
        Ok(())
    }

    /// NSString doubleValue: parse the leading number, skipping
    /// whitespace; 0.0 when the string does not start with one.
    pub fn nsstring_double_value(&self, id: ObjectId) -> Result<f64, FoundationError> {
        let s = self.nsstring_value(id).ok_or(FoundationError::TypeMismatch {
            expected: "NSString",
            value: format!("{:?}", self.get(id)?),
        })?;
        Ok(parse_leading_double(&s))
    }

    /// Find a substring, in UTF-16 code units. Not found is
    /// (NSNotFound, 0).
    pub fn nsstring_range_of(
        &self,
        id: ObjectId,
        needle: &str,
    ) -> Result<(u64, u64), FoundationError> {
        let s = self.nsstring_value(id).ok_or(FoundationError::TypeMismatch {
            expected: "NSString",
            value: format!("{:?}", self.get(id)?),
        })?;
        let hay: Vec<u16> = s.encode_utf16().collect();
        let ndl: Vec<u16> = needle.encode_utf16().collect();
        if ndl.is_empty() {
            return Ok((0, 0));
        }
        if ndl.len() > hay.len() {
            return Ok((NS_NOT_FOUND, 0));
        }
        for start in 0..=(hay.len() - ndl.len()) {
            if hay[start..start + ndl.len()] == ndl[..] {
                return Ok((start as u64, ndl.len() as u64));
            }
        }
        Ok((NS_NOT_FOUND, 0))
    }

    /// The UTF-16 code unit at an index.
    pub fn nsstring_character_at(
        &self,
        id: ObjectId,
        index: usize,
    ) -> Result<u16, FoundationError> {
        let s = self.nsstring_value(id).ok_or(FoundationError::TypeMismatch {
            expected: "NSString",
            value: format!("{:?}", self.get(id)?),
        })?;
        let units: Vec<u16> = s.encode_utf16().collect();
        units.get(index).copied().ok_or(FoundationError::OutOfBounds {
            index,
            count: units.len(),
        })
    }

    /// Replace a UTF-16 range with a replacement string.
    pub fn mutable_string_replace_range(
        &mut self,
        id: ObjectId,
        location: usize,
        length: usize,
        replacement: &str,
    ) -> Result<(), FoundationError> {
        let mut units: Vec<u16> = self
            .nsstring_value(id)
            .ok_or(FoundationError::TypeMismatch {
                expected: "NSMutableString",
                value: format!("{:?}", self.get(id)?),
            })?
            .encode_utf16()
            .collect();
        if location > units.len() || location + length > units.len() {
            return Err(FoundationError::OutOfBounds {
                index: location,
                count: units.len(),
            });
        }
        let repl: Vec<u16> = replacement.encode_utf16().collect();
        units.splice(location..location + length, repl);
        let new_string = String::from_utf16_lossy(&units);
        self.mutable_string_set(id, &new_string)
    }

    /// Create an NSNumber holding an integer. Small values
    /// (-128..=127) are interned: repeated calls return the
    /// same object, as NSNumber's small-value cache does.
    pub fn nsnumber_int(&mut self, v: i64) -> ObjectId {
        if (-128..=127).contains(&v) {
            let slot = (v + 128) as usize;
            if let Some(id) = self.interned_small_ints[slot] {
                return id;
            }
            let id = self.alloc(FoundationObject::Number(NumberValue::Int(v)));
            self.interned_small_ints[slot] = Some(id);
            return id;
        }
        self.alloc(FoundationObject::Number(NumberValue::Int(v)))
    }

    pub fn nsnumber_double(&mut self, v: f64) -> ObjectId {
        self.alloc(FoundationObject::Number(NumberValue::Double(v)))
    }

    pub fn nsnumber_bool(&mut self, v: bool) -> ObjectId {
        let slot = usize::from(v);
        if let Some(id) = self.interned_bools[slot] {
            return id;
        }
        let id = self.alloc(FoundationObject::Number(NumberValue::Bool(v)));
        self.interned_bools[slot] = Some(id);
        id
    }

    /// NSNumber intValue: integers pass through, doubles truncate,
    /// booleans are 1 or 0.
    pub fn nsnumber_int_value(&self, id: ObjectId) -> Result<i64, FoundationError> {
        match self.get(id)? {
            FoundationObject::Number(v) => Ok(v.as_i64()),
            FoundationObject::DecimalNumber(d) => Ok(d.trunc_i128() as i64),
            _ => Err(FoundationError::TypeMismatch {
                expected: "NSNumber",
                value: format!("{:?}", self.get(id)?),
            }),
        }
    }

    pub fn nsnumber_double_value(&self, id: ObjectId) -> Result<f64, FoundationError> {
        match self.get(id)? {
            FoundationObject::Number(v) => Ok(v.as_f64()),
            FoundationObject::DecimalNumber(d) => Ok(d.double_value()),
            _ => Err(FoundationError::TypeMismatch {
                expected: "NSNumber",
                value: format!("{:?}", self.get(id)?),
            }),
        }
    }

    pub fn nsnumber_value(&self, id: ObjectId) -> Option<NumberValue> {
        match self.objects.get(&id) {
            Some(FoundationObject::Number(v)) => Some(v.clone()),
            Some(FoundationObject::DecimalNumber(d)) => {
                Some(NumberValue::Double(d.double_value()))
            }
            _ => None,
        }
    }

    /// Create an NSArray from object handles.
    pub fn nsarray(&mut self, items: &[ObjectId]) -> ObjectId {
        self.alloc(FoundationObject::Array(items.to_vec()))
    }

    /// Create an NSSet from object handles.
    pub fn nsset(&mut self, items: &[ObjectId]) -> ObjectId {
        self.alloc(FoundationObject::Set(items.to_vec()))
    }

    /// The shared NSNull instance.
    pub fn nsnull(&mut self) -> ObjectId {
        if let Some(id) = self.singletons.get("null") {
            return *id;
        }
        let id = self.alloc(FoundationObject::Null);
        self.singletons.insert("null", id);
        id
    }

    /// Hash of a dictionary key by value, consistent with
    /// objects_equal: equal keys hash equal. Covers NSString,
    /// NSNumber/NSDecimalNumber (canonical numeric hash, so
    /// Int(1), Double(1.0), Bool(true) and a decimal 1 agree,
    /// matching numbers_equal), NSData, NSDate, NSURL,
    /// NSUUID and NSNull. A stored NSMutableString or
    /// NSMutableData key returns None: its value can change
    /// after insertion, so it stays in the fallback scan and
    /// keeps matching by its current value. As a lookup probe
    /// the mutable forms hash like their immutable twins.
    /// Every other type is identity-equality and returns None.
    fn dict_key_hash(&self, key: ObjectId, stored: bool) -> Option<u64> {
        fn hash(tag: u8, bytes: &[u8]) -> u64 {
            let mut hash: u64 = 0xcbf29ce484222325;
            for byte in std::iter::once(&tag).chain(bytes) {
                hash ^= *byte as u64;
                hash = hash.wrapping_mul(0x100000001b3);
            }
            hash
        }
        // numbers_equal compares as f64 once a float is
        // involved and exactly otherwise; hashing the f64
        // value (as i64 when integral and exact) makes every
        // equal pair agree, including -0.0 with 0 and large
        // integers that round to the same double.
        fn number_hash(tag: u8, d: f64) -> u64 {
            if d == d.trunc() && d.abs() < 9.007_199_254_740_992e15 {
                hash(tag, &(d as i64).to_le_bytes())
            } else {
                hash(tag, &d.to_bits().to_le_bytes())
            }
        }
        use FoundationObject as O;
        match self.objects.get(&key)? {
            O::String(s) => Some(hash(1, s.as_bytes())),
            O::MutableString(s) if !stored => Some(hash(1, s.as_bytes())),
            O::Number(n) => Some(number_hash(2, n.as_f64())),
            O::DecimalNumber(d) => Some(number_hash(2, d.double_value())),
            O::Data(b) => Some(hash(3, b)),
            O::MutableData(b) if !stored => Some(hash(3, b)),
            // -0.0 equals 0.0 as a date; canonicalize the bits.
            O::Date(t) => Some(hash(
                4,
                &(if *t == 0.0 { 0 } else { t.to_bits() }).to_le_bytes(),
            )),
            O::Url(p) => Some(hash(5, p.string.as_bytes())),
            O::Uuid(s) => Some(hash(6, s.as_bytes())),
            O::Null => Some(hash(7, &[])),
            _ => None,
        }
    }

    fn build_dict_index(&self, entries: &[(ObjectId, ObjectId)]) -> Option<DictKeyIndex> {
        if entries.len() < DICT_INDEX_THRESHOLD {
            return None;
        }
        let mut index = DictKeyIndex {
            buckets: HashMap::new(),
            fallback: Vec::new(),
            len: entries.len(),
            first_key: entries.first().map(|(k, _)| *k),
            last_key: entries.last().map(|(k, _)| *k),
        };
        for (position, (key, _)) in entries.iter().enumerate() {
            match self.dict_key_hash(*key, true) {
                Some(hash) => index.buckets.entry(hash).or_default().push(position),
                None => index.fallback.push(position),
            }
        }
        Some(index)
    }

    /// Rebuild (or drop) a dictionary's key index after a
    /// bulk entry replacement or a removal shifted positions.
    pub(crate) fn refresh_dict_index(&mut self, id: ObjectId) {
        let index = match self.objects.get(&id) {
            Some(FoundationObject::Dictionary { entries, .. }) => {
                self.build_dict_index(entries)
            }
            _ => None,
        };
        match index {
            Some(index) => {
                self.dict_indexes.insert(id, index);
            }
            None => {
                self.dict_indexes.remove(&id);
            }
        }
    }

    fn dict_index_valid(index: &DictKeyIndex, entries: &[(ObjectId, ObjectId)]) -> bool {
        index.len == entries.len()
            && index.first_key == entries.first().map(|(k, _)| *k)
            && index.last_key == entries.last().map(|(k, _)| *k)
    }

    /// Entry positions that could hold a key equal to (or
    /// identical to) the probe, merged in entry order, or
    /// None when the caller must scan every entry: no index,
    /// a stale index, or a probe id with no object (identity
    /// against a stored key is then the only match).
    fn dict_candidate_positions(
        &self,
        id: ObjectId,
        entries: &[(ObjectId, ObjectId)],
        key: ObjectId,
    ) -> Option<Vec<usize>> {
        if !self.objects.contains_key(&key) {
            return None;
        }
        let index = self.dict_indexes.get(&id)?;
        if !Self::dict_index_valid(index, entries) {
            return None;
        }
        let bucket: &[usize] = match self.dict_key_hash(key, false) {
            Some(hash) => index.buckets.get(&hash).map_or(&[], Vec::as_slice),
            // An unhashable probe can only equal fallback
            // keys: every value-equal cross-type pair
            // (string/mutable string, data/mutable data,
            // number/decimal) hashes on both sides.
            None => &[],
        };
        let mut positions = Vec::with_capacity(bucket.len() + index.fallback.len());
        let (mut a, mut b) = (0, 0);
        while a < bucket.len() && b < index.fallback.len() {
            if bucket[a] < index.fallback[b] {
                positions.push(bucket[a]);
                a += 1;
            } else {
                positions.push(index.fallback[b]);
                b += 1;
            }
        }
        positions.extend_from_slice(&bucket[a..]);
        positions.extend_from_slice(&index.fallback[b..]);
        Some(positions)
    }

    /// Position of the first entry whose key is value-equal
    /// to the probe, as the linear scan finds it.
    pub(crate) fn dict_position(&self, id: ObjectId, key: ObjectId) -> Option<usize> {
        let entries = match self.objects.get(&id) {
            Some(FoundationObject::Dictionary { entries, .. }) => entries,
            _ => return None,
        };
        match self.dict_candidate_positions(id, entries, key) {
            Some(positions) => positions
                .into_iter()
                .find(|&position| self.objects_equal(entries[position].0, key)),
            None => entries
                .iter()
                .position(|(k, _)| self.objects_equal(*k, key)),
        }
    }

    /// The value for a key by value equality, or None.
    pub(crate) fn dict_lookup_value(&self, id: ObjectId, key: ObjectId) -> Option<ObjectId> {
        let position = self.dict_position(id, key)?;
        match self.objects.get(&id) {
            Some(FoundationObject::Dictionary { entries, .. }) => {
                entries.get(position).map(|(_, value)| *value)
            }
            _ => None,
        }
    }

    /// Record a just-appended entry in the index, building
    /// the index when the dictionary crosses the threshold.
    fn dict_index_append(&mut self, id: ObjectId, key: ObjectId, position: usize) {
        let hash = self.dict_key_hash(key, true);
        let extendable = match (self.dict_indexes.get(&id), self.objects.get(&id)) {
            (
                Some(index),
                Some(FoundationObject::Dictionary { entries, .. }),
            ) => {
                index.len == position
                    && entries.len() == position + 1
                    && index.first_key == entries.first().map(|(k, _)| *k)
                    && (position == 0
                        || index.last_key == Some(entries[position - 1].0))
            }
            _ => false,
        };
        if extendable {
            let index = self.dict_indexes.get_mut(&id).expect("checked above");
            match hash {
                Some(hash) => index.buckets.entry(hash).or_default().push(position),
                None => index.fallback.push(position),
            }
            index.len = position + 1;
            index.last_key = Some(key);
            if position == 0 {
                index.first_key = Some(key);
            }
        } else if position + 1 >= DICT_INDEX_THRESHOLD {
            self.refresh_dict_index(id);
        }
    }

    /// Set by value equality: an equal key keeps its object
    /// and position and takes the new value; a new key
    /// appends. No mutability check; callers enforce it.
    pub(crate) fn dict_set_value(&mut self, id: ObjectId, key: ObjectId, value: ObjectId) {
        match self.dict_position(id, key) {
            Some(position) => {
                if let Some(FoundationObject::Dictionary { entries, .. }) =
                    self.objects.get_mut(&id)
                {
                    entries[position].1 = value;
                }
                self.refresh_dict_index_if_stale(id);
            }
            None => {
                let position =
                    match self.objects.get_mut(&id) {
                        Some(FoundationObject::Dictionary { entries, .. }) => {
                            entries.push((key, value));
                            entries.len() - 1
                        }
                        _ => return,
                    };
                self.dict_index_append(id, key, position);
            }
        }
    }

    /// Remove every entry whose key is value-equal to the
    /// probe, in place.
    pub(crate) fn dict_remove_value(&mut self, id: ObjectId, key: ObjectId) {
        self.dict_remove_matching(id, key, true);
    }

    /// Set by key identity, for the subscript/KVC paths that
    /// have always matched that way.
    pub(crate) fn dict_set_identity(&mut self, id: ObjectId, key: ObjectId, value: ObjectId) {
        match self.dict_identity_position(id, key) {
            Some(position) => {
                if let Some(FoundationObject::Dictionary { entries, .. }) =
                    self.objects.get_mut(&id)
                {
                    entries[position].1 = value;
                }
                self.refresh_dict_index_if_stale(id);
            }
            None => {
                let position =
                    match self.objects.get_mut(&id) {
                        Some(FoundationObject::Dictionary { entries, .. }) => {
                            entries.push((key, value));
                            entries.len() - 1
                        }
                        _ => return,
                    };
                self.dict_index_append(id, key, position);
            }
        }
    }

    /// Remove every entry whose key is the probe object.
    pub(crate) fn dict_remove_identity(&mut self, id: ObjectId, key: ObjectId) {
        self.dict_remove_matching(id, key, false);
    }

    fn dict_identity_position(&self, id: ObjectId, key: ObjectId) -> Option<usize> {
        let entries = match self.objects.get(&id) {
            Some(FoundationObject::Dictionary { entries, .. }) => entries,
            _ => return None,
        };
        match self.dict_candidate_positions(id, entries, key) {
            Some(positions) => positions
                .into_iter()
                .find(|&position| entries[position].0 == key),
            None => entries.iter().position(|(k, _)| *k == key),
        }
    }

    fn dict_remove_matching(&mut self, id: ObjectId, key: ObjectId, by_value: bool) {
        let positions: Vec<usize> = {
            let entries = match self.objects.get(&id) {
                Some(FoundationObject::Dictionary { entries, .. }) => entries,
                _ => return,
            };
            let candidates = match self.dict_candidate_positions(id, entries, key) {
                Some(positions) => positions,
                None => (0..entries.len()).collect(),
            };
            candidates
                .into_iter()
                .filter(|&position| {
                    if by_value {
                        self.objects_equal(entries[position].0, key)
                    } else {
                        entries[position].0 == key
                    }
                })
                .collect()
        };
        if positions.is_empty() {
            return;
        }
        if let Some(FoundationObject::Dictionary { entries, .. }) = self.objects.get_mut(&id) {
            for position in positions.into_iter().rev() {
                entries.remove(position);
            }
        }
        // Removal shifted the positions after each gap.
        self.refresh_dict_index(id);
    }

    fn refresh_dict_index_if_stale(&mut self, id: ObjectId) {
        let stale = match (self.dict_indexes.get(&id), self.objects.get(&id)) {
            (Some(index), Some(FoundationObject::Dictionary { entries, .. })) => {
                !Self::dict_index_valid(index, entries)
            }
            (None, Some(FoundationObject::Dictionary { entries, .. })) => {
                entries.len() >= DICT_INDEX_THRESHOLD
            }
            _ => false,
        };
        if stale {
            self.refresh_dict_index(id);
        }
    }

    /// Set a value in a mutable dictionary.
    pub fn nsmutabledictionary_set_object_for_key(
        &mut self,
        dict: ObjectId,
        object: ObjectId,
        key: ObjectId,
    ) -> Result<(), FoundationError> {
        match self.get(dict)? {
            FoundationObject::Dictionary { mutable: true, .. } => {}
            FoundationObject::Dictionary { mutable: false, .. } => {
                return Err(FoundationError::TypeMismatch {
                    expected: "NSMutableDictionary",
                    value: "NSDictionary".to_string(),
                })
            }
            _ => {
                return Err(FoundationError::TypeMismatch {
                    expected: "NSMutableDictionary",
                    value: format!("{:?}", self.get(dict)?),
                })
            }
        }
        self.dict_set_value(dict, key, object);
        Ok(())
    }

    /// Remove a key from a mutable dictionary.
    pub fn nsmutabledictionary_remove_object_for_key(
        &mut self,
        dict: ObjectId,
        key: ObjectId,
    ) -> Result<(), FoundationError> {
        match self.get(dict)? {
            FoundationObject::Dictionary { mutable: true, .. } => {}
            FoundationObject::Dictionary { mutable: false, .. } => {
                return Err(FoundationError::TypeMismatch {
                    expected: "NSMutableDictionary",
                    value: "NSDictionary".to_string(),
                })
            }
            _ => {
                return Err(FoundationError::TypeMismatch {
                    expected: "NSMutableDictionary",
                    value: format!("{:?}", self.get(dict)?),
                })
            }
        }
        self.dict_remove_value(dict, key);
        Ok(())
    }

    /// Create an empty NSMutableArray.
    pub fn nsmutable_array(&mut self) -> ObjectId {
        self.alloc(FoundationObject::MutableArray(Vec::new()))
    }

    pub fn nsarray_count(&self, id: ObjectId) -> Result<usize, FoundationError> {
        match self.get(id)? {
            FoundationObject::Array(items) => Ok(items.len()),
            FoundationObject::MutableArray(items) => Ok(items.len()),
            _ => Err(FoundationError::TypeMismatch {
                expected: "NSArray",
                value: format!("{:?}", self.get(id)?),
            }),
        }
    }

    pub fn nsarray_object_at(&self, id: ObjectId, index: usize) -> Result<ObjectId, FoundationError> {
        let items = match self.get(id)? {
            FoundationObject::Array(items) => items,
            FoundationObject::MutableArray(items) => items,
            _ => {
                return Err(FoundationError::TypeMismatch {
                    expected: "NSArray",
                    value: format!("{:?}", self.get(id)?),
                })
            }
        };
        items.get(index).copied().ok_or(FoundationError::OutOfBounds {
            index,
            count: items.len(),
        })
    }

    /// Sum the intValues of every NSNumber in an array.
    pub fn array_sum_ints(&self, id: ObjectId) -> Result<i64, FoundationError> {
        let count = self.nsarray_count(id)?;
        let mut sum = 0i64;
        for i in 0..count {
            let item = self.nsarray_object_at(id, i)?;
            sum += self.nsnumber_int_value(item)?;
        }
        Ok(sum)
    }

    pub fn mutable_array_add(&mut self, id: ObjectId, item: ObjectId) -> Result<(), FoundationError> {
        match self.get_mut(id)? {
            FoundationObject::MutableArray(items) => {
                items.push(item);
                Ok(())
            }
            _ => Err(FoundationError::TypeMismatch {
                expected: "NSMutableArray",
                value: "not a mutable array".to_string(),
            }),
        }
    }

    pub fn mutable_array_remove_at(&mut self, id: ObjectId, index: usize) -> Result<(), FoundationError> {
        match self.get_mut(id)? {
            FoundationObject::MutableArray(items) => {
                if index >= items.len() {
                    return Err(FoundationError::OutOfBounds {
                        index,
                        count: items.len(),
                    });
                }
                items.remove(index);
                Ok(())
            }
            _ => Err(FoundationError::TypeMismatch {
                expected: "NSMutableArray",
                value: "not a mutable array".to_string(),
            }),
        }
    }

    /// Create an NSDictionary from (key, value) pairs. Keys
    /// match by value equality, as NSDictionary keys do.
    pub fn nsdictionary(&mut self, pairs: &[(ObjectId, ObjectId)]) -> Result<ObjectId, FoundationError> {
        let id = self.alloc(FoundationObject::Dictionary {
            entries: Vec::new(),
            mutable: false,
        });
        for (key, value) in pairs {
            self.nsdictionary_set(id, *key, *value)?;
        }
        Ok(id)
    }

    pub fn nsmutable_dictionary(&mut self) -> ObjectId {
        self.alloc(FoundationObject::Dictionary {
            entries: Vec::new(),
            mutable: true,
        })
    }

    pub fn nsdictionary_count(&self, id: ObjectId) -> Result<usize, FoundationError> {
        match self.get(id)? {
            FoundationObject::Dictionary { entries, .. } => Ok(entries.len()),
            _ => Err(FoundationError::TypeMismatch {
                expected: "NSDictionary",
                value: format!("{:?}", self.get(id)?),
            }),
        }
    }

    pub fn nsdictionary_object_for_key(
        &self,
        id: ObjectId,
        key: ObjectId,
    ) -> Result<Option<ObjectId>, FoundationError> {
        match self.get(id)? {
            FoundationObject::Dictionary { .. } => Ok(self.dict_lookup_value(id, key)),
            _ => Err(FoundationError::TypeMismatch {
                expected: "NSDictionary",
                value: format!("{:?}", self.get(id)?),
            }),
        }
    }

    pub fn nsdictionary_set(
        &mut self,
        id: ObjectId,
        key: ObjectId,
        value: ObjectId,
    ) -> Result<(), FoundationError> {
        match self.get(id)? {
            FoundationObject::Dictionary { .. } => {}
            _ => {
                return Err(FoundationError::TypeMismatch {
                    expected: "NSDictionary",
                    value: "not a dictionary".to_string(),
                })
            }
        }
        self.dict_set_value(id, key, value);
        Ok(())
    }

    pub fn nsdictionary_entries(
        &self,
        id: ObjectId,
    ) -> Result<Vec<(ObjectId, ObjectId)>, FoundationError> {
        match self.get(id)? {
            FoundationObject::Dictionary { entries, .. } => Ok(entries.clone()),
            _ => Err(FoundationError::TypeMismatch {
                expected: "NSDictionary",
                value: format!("{:?}", self.get(id)?),
            }),
        }
    }

    /// Create an NSData from bytes.
    pub fn nsdata(&mut self, bytes: &[u8]) -> ObjectId {
        self.alloc(FoundationObject::Data(bytes.to_vec()))
    }

    /// Create an NSUUID from its canonical string form.
    pub fn nsuuid(&mut self, text: &str) -> ObjectId {
        self.alloc(FoundationObject::Uuid(text.to_string()))
    }

    /// Create an NSMutableData from bytes.
    pub fn nsmutable_data(&mut self, bytes: &[u8]) -> ObjectId {
        self.alloc(FoundationObject::MutableData(bytes.to_vec()))
    }

    /// The bytes of an NSData or NSMutableData.
    pub fn nsdata_bytes(&self, id: ObjectId) -> Option<Vec<u8>> {
        match self.objects.get(&id) {
            Some(FoundationObject::Data(b)) => Some(b.clone()),
            Some(FoundationObject::MutableData(b)) => Some(b.clone()),
            _ => None,
        }
    }

    /// Create an NSDate. Stored seconds are since the
    /// 2001 reference date, the convention every wave1
    /// NSDate/NSCalendar path uses; this constructor and
    /// nsdate_interval convert at the boundary. Before
    /// this, nsdate stored unix seconds raw and
    /// timeIntervalSince1970 returned the stored value,
    /// so a date minted by dateWithTimeIntervalSince1970:
    /// (which stores reference seconds) read back 31
    /// years early.
    pub fn nsdate(&mut self, seconds_since_1970: f64) -> ObjectId {
        self.alloc(FoundationObject::Date(
            seconds_since_1970 - 978_307_200.0,
        ))
    }

    /// Seconds since 1970 for an NSDate.
    pub fn nsdate_interval(&self, id: ObjectId) -> Result<f64, FoundationError> {
        match self.get(id)? {
            FoundationObject::Date(t) => Ok(*t + 978_307_200.0),
            _ => Err(FoundationError::TypeMismatch {
                expected: "NSDate",
                value: format!("{:?}", self.get(id)?),
            }),
        }
    }

    /// Create an NSURL.
    pub fn nsurl(&mut self, s: &str) -> ObjectId {
        self.alloc(FoundationObject::Url(parse_url(s)))
    }

    pub fn nsurl_absolute_string(&self, id: ObjectId) -> Result<String, FoundationError> {
        match self.get(id)? {
            FoundationObject::Url(parts) => Ok(parts.string.clone()),
            _ => Err(FoundationError::TypeMismatch {
                expected: "NSURL",
                value: format!("{:?}", self.get(id)?),
            }),
        }
    }

    pub fn nsurl_host(&self, id: ObjectId) -> Result<Option<String>, FoundationError> {
        match self.get(id)? {
            FoundationObject::Url(parts) => Ok(parts.host.clone()),
            _ => Err(FoundationError::TypeMismatch {
                expected: "NSURL",
                value: format!("{:?}", self.get(id)?),
            }),
        }
    }

    pub fn nsurl_path(&self, id: ObjectId) -> Result<String, FoundationError> {
        match self.get(id)? {
            FoundationObject::Url(parts) => Ok(match parts.path.strip_suffix('/') {
                // Directory URLs store a trailing slash;
                // NSURL path drops it, root keeps it.
                Some(stripped) if !stripped.is_empty() => stripped.to_string(),
                _ => parts.path.clone(),
            }),
            _ => Err(FoundationError::TypeMismatch {
                expected: "NSURL",
                value: format!("{:?}", self.get(id)?),
            }),
        }
    }

    pub fn nsurl_scheme(&self, id: ObjectId) -> Result<Option<String>, FoundationError> {
        match self.get(id)? {
            FoundationObject::Url(parts) => Ok(parts.scheme.clone()),
            _ => Err(FoundationError::TypeMismatch {
                expected: "NSURL",
                value: format!("{:?}", self.get(id)?),
            }),
        }
    }

    /// Value equality as isEqual: defines it for the value
    /// classes; identity for everything else. Collections
    /// compare element-wise.
    pub fn objects_equal(&self, a: ObjectId, b: ObjectId) -> bool {
        #[cfg(test)]
        OBJECTS_EQUAL_CALLS.with(|calls| calls.set(calls.get() + 1));
        self.objects_equal_depth(a, b, 0)
    }

    fn objects_equal_depth(&self, a: ObjectId, b: ObjectId, depth: usize) -> bool {
        if a == b {
            return true;
        }
        if depth > 32 {
            return false;
        }
        let (Some(x), Some(y)) = (self.objects.get(&a), self.objects.get(&b)) else {
            return false;
        };
        use FoundationObject as O;
        match (x, y) {
            (O::String(s), O::String(t))
            | (O::String(s), O::MutableString(t))
            | (O::MutableString(s), O::String(t))
            | (O::MutableString(s), O::MutableString(t)) => s == t,
            (O::Number(n), O::Number(m)) => numbers_equal(n, m),
            (O::DecimalNumber(d), O::DecimalNumber(e)) => {
                d.compare(e) == std::cmp::Ordering::Equal
            }
            (O::Number(n), O::DecimalNumber(d)) | (O::DecimalNumber(d), O::Number(n)) => {
                n.as_f64() == d.double_value()
            }
            (O::Array(v), O::Array(w))
            | (O::Array(v), O::MutableArray(w))
            | (O::MutableArray(v), O::Array(w))
            | (O::MutableArray(v), O::MutableArray(w)) => {
                v.len() == w.len()
                    && v.iter()
                        .zip(w.iter())
                        .all(|(p, q)| self.objects_equal_depth(*p, *q, depth + 1))
            }
            (O::Dictionary { entries: v, .. }, O::Dictionary { entries: w, .. }) => {
                v.len() == w.len()
                    && v.iter().all(|(k, val)| {
                        w.iter().any(|(k2, v2)| {
                            self.objects_equal_depth(*k, *k2, depth + 1)
                                && self.objects_equal_depth(*val, *v2, depth + 1)
                        })
                    })
            }
            (O::Date(t), O::Date(u)) => t == u,
            (
                O::DateInterval { start: s, duration: d },
                O::DateInterval { start: t, duration: e },
            ) => s == t && d == e,
            (O::Url(p), O::Url(q)) => p.string == q.string,
            (O::Data(v), O::Data(w))
            | (O::Data(v), O::MutableData(w))
            | (O::MutableData(v), O::Data(w))
            | (O::MutableData(v), O::MutableData(w)) => v == w,
            (O::Set(v), O::Set(w))
            | (O::Set(v), O::MutableSet(w))
            | (O::MutableSet(v), O::Set(w))
            | (O::MutableSet(v), O::MutableSet(w)) => {
                v.len() == w.len()
                    && v.iter()
                        .all(|p| w.iter().any(|q| self.objects_equal_depth(*p, *q, depth + 1)))
            }
            (O::OrderedSet(v), O::OrderedSet(w))
            | (O::OrderedSet(v), O::MutableOrderedSet(w))
            | (O::MutableOrderedSet(v), O::OrderedSet(w))
            | (O::MutableOrderedSet(v), O::MutableOrderedSet(w)) => {
                v.len() == w.len()
                    && v.iter()
                        .zip(w.iter())
                        .all(|(p, q)| self.objects_equal_depth(*p, *q, depth + 1))
            }
            (O::Uuid(s), O::Uuid(t)) => s == t,
            (
                O::QueryItem { name: n, value: v },
                O::QueryItem { name: m, value: w },
            ) => n == m && v == w,
            (O::UrlComponents(s), O::UrlComponents(u)) => s == u,
            (O::Regex(r), O::Regex(t)) => {
                r.pattern == t.pattern
                    && r.options == t.options
                    && r.checking_types == t.checking_types
            }
            (
                O::Orthography {
                    dominant_script: script,
                    language_map: map,
                },
                O::Orthography {
                    dominant_script: other_script,
                    language_map: other_map,
                },
            ) => {
                // The language map is a dictionary: script
                // order does not matter, language order
                // within a script does.
                script == other_script
                    && map.len() == other_map.len()
                    && map.iter().all(|(name, languages)| {
                        other_map
                            .iter()
                            .any(|(other_name, other_languages)| {
                                name == other_name && languages == other_languages
                            })
                    })
            }
            (O::Value(p), O::Value(q)) => p == q,
            (O::Null, O::Null) => true,
            (O::IndexPath(v), O::IndexPath(w)) => v == w,
            (
                O::IndexSet { ranges: v, .. },
                O::IndexSet { ranges: w, .. },
            ) => v == w,
            (
                O::CharacterSet { ranges: v, .. },
                O::CharacterSet { ranges: w, .. },
            ) => v == w,
            (
                O::AttributedString {
                    text: s, runs: r, ..
                },
                O::AttributedString {
                    text: t, runs: u, ..
                },
            ) => {
                s == t
                    && r.len() == u.len()
                    && r.iter().zip(u.iter()).all(|(p, q)| {
                        p.location == q.location
                            && p.length == q.length
                            && self.objects_equal_depth(p.attributes, q.attributes, depth + 1)
                    })
            }
            (
                O::ParagraphStyle { fields: p, .. },
                O::ParagraphStyle { fields: q, .. },
            ) => {
                p.alignment == q.alignment
                    && p.line_spacing == q.line_spacing
                    && p.paragraph_spacing == q.paragraph_spacing
                    && p.paragraph_spacing_before == q.paragraph_spacing_before
                    && p.first_line_head_indent == q.first_line_head_indent
                    && p.head_indent == q.head_indent
                    && p.tail_indent == q.tail_indent
                    && p.line_break_mode == q.line_break_mode
                    && p.minimum_line_height == q.minimum_line_height
                    && p.maximum_line_height == q.maximum_line_height
                    && p.line_height_multiple == q.line_height_multiple
                    && p.hyphenation_factor == q.hyphenation_factor
                    && p.default_tab_interval == q.default_tab_interval
                    && p.allows_default_tightening == q.allows_default_tightening
                    && p.line_break_strategy == q.line_break_strategy
                    && p.tab_stops == q.tab_stops
                    && p.base_writing_direction == q.base_writing_direction
                    && p.text_blocks.len() == q.text_blocks.len()
                    && p.text_blocks.iter().zip(q.text_blocks.iter()).all(|(x, y)| {
                        self.objects_equal_depth(*x, *y, depth + 1)
                    })
                    && p.text_lists.len() == q.text_lists.len()
                    && p.text_lists.iter().zip(q.text_lists.iter()).all(|(x, y)| {
                        self.objects_equal_depth(*x, *y, depth + 1)
                    })
            }
            (
                O::Error {
                    domain: d,
                    code: c,
                    user_info: u,
                },
                O::Error {
                    domain: e,
                    code: f,
                    user_info: v,
                },
            ) => {
                d == e
                    && c == f
                    && match (u, v) {
                        (None, None) => true,
                        (Some(p), Some(q)) => self.objects_equal_depth(*p, *q, depth + 1),
                        _ => false,
                    }
            }
            (
                O::SortDescriptor { key: k, ascending: a, selector: s },
                O::SortDescriptor { key: l, ascending: b, selector: t },
            ) => {
                k == l
                    && a == b
                    && s.as_deref().unwrap_or("compare:")
                        == t.as_deref().unwrap_or("compare:")
            }
            (O::CountedSet(v), O::CountedSet(w)) => {
                // Counted equality carries multiplicity: same
                // distinct objects with the same counts.
                v.len() == w.len()
                    && v.iter().all(|(id, count)| {
                        w.iter().any(|(other, other_count)| {
                            count == other_count
                                && self.objects_equal_depth(*id, *other, depth + 1)
                        })
                    })
            }
            (O::Host(s), O::Host(t)) => {
                // isEqual: is exact identity of the resolved
                // name and address sets; isEqualToHost: is
                // the broader share-any-name-or-address test.
                s.names.len() == t.names.len()
                    && s.names.iter().all(|n| t.names.contains(n))
                    && s.addresses.len() == t.addresses.len()
                    && s.addresses.iter().all(|a| t.addresses.contains(a))
            }
            (O::External { addr: p, .. }, O::External { addr: q, .. }) => p == q,
            (
                O::Unit {
                    symbol: s,
                    dimension: d,
                    coefficient: c,
                    constant: k,
                },
                O::Unit {
                    symbol: t,
                    dimension: e,
                    coefficient: f,
                    constant: l,
                },
            ) => s == t && d == e && c == f && k == l,
            (
                O::Measurement {
                    value: v,
                    unit: u,
                },
                O::Measurement {
                    value: w,
                    unit: x,
                },
            ) => {
                // Equal across units of one dimension: 1 km
                // equals 1000 m, compared in the base unit. A
                // plain NSUnit converts only to its own symbol.
                match (self.measurement_base(*v, *u), self.measurement_base(*w, *x)) {
                    (Some((d, base)), Some((e, other))) => d == e && base == other,
                    _ => false,
                }
            }
            _ => false,
        }
    }

    /// (dimension key, base-unit value) for a measurement, or
    /// None when its unit is not a unit object. A plain
    /// NSUnit keys on its symbol, since it converts only to
    /// itself; dimensions key on the dimension class.
    pub(crate) fn measurement_base(
        &self,
        value: f64,
        unit: ObjectId,
    ) -> Option<(String, f64)> {
        use FoundationObject as O;
        match self.objects.get(&unit) {
            Some(O::Unit {
                symbol,
                dimension,
                coefficient,
                constant,
            }) => {
                let key = if dimension == "NSUnit" {
                    format!("NSUnit:{symbol}")
                } else {
                    dimension.clone()
                };
                Some((
                    key,
                    crate::wave1::unit_to_base(symbol, *coefficient, *constant, value),
                ))
            }
            _ => None,
        }
    }

    /// A hash consistent with objects_equal, as hash defines
    /// it for the value classes; identity otherwise.
    pub fn object_hash(&self, id: ObjectId) -> u64 {
        fn fnv(bytes: &[u8]) -> u64 {
            let mut hash: u64 = 0xcbf29ce484222325;
            for byte in bytes {
                hash ^= *byte as u64;
                hash = hash.wrapping_mul(0x100000001b3);
            }
            hash
        }
        use FoundationObject as O;
        match self.objects.get(&id) {
            Some(O::String(s)) | Some(O::MutableString(s)) => fnv(s.as_bytes()),
            Some(O::Number(n)) => {
                // Equal numbers hash equal across storage kinds:
                // hash the f64 value when it is integral-safe.
                let d = n.as_f64();
                if d == d.trunc() && d.abs() < 9.007_199_254_740_992e15 {
                    fnv(&(d as i64).to_le_bytes())
                } else {
                    fnv(&d.to_bits().to_le_bytes())
                }
            }
            Some(O::DecimalNumber(d)) => fnv(&d.double_value().to_bits().to_le_bytes()),
            Some(O::Data(v)) | Some(O::MutableData(v)) => fnv(v),
            Some(O::Date(t)) => fnv(&t.to_bits().to_le_bytes()),
            Some(O::DateInterval { start, duration }) => {
                // Equal intervals hash equal: start plus
                // duration, with -0.0 normalized away.
                let start = if *start == 0.0 { 0.0 } else { *start };
                let duration = if *duration == 0.0 { 0.0 } else { *duration };
                let mut bytes = start.to_bits().to_le_bytes().to_vec();
                bytes.extend_from_slice(&duration.to_bits().to_le_bytes());
                fnv(&bytes)
            }
            Some(O::Url(p)) => fnv(p.string.as_bytes()),
            Some(O::Uuid(s)) => fnv(s.as_bytes()),
            Some(O::Host(state)) => {
                // Order-insensitive over names and addresses
                // so equal hosts hash equal.
                let mut names = state.names.clone();
                names.sort();
                let mut addresses = state.addresses.clone();
                addresses.sort();
                let mut bytes = Vec::new();
                for name in &names {
                    bytes.extend_from_slice(name.as_bytes());
                    bytes.push(0);
                }
                bytes.push(1);
                for address in &addresses {
                    bytes.extend_from_slice(address.as_bytes());
                    bytes.push(0);
                }
                fnv(&bytes)
            }
            Some(O::QueryItem { name, value }) => {
                let mut bytes = name.as_bytes().to_vec();
                bytes.push(0);
                if let Some(value) = value {
                    bytes.push(1);
                    bytes.extend_from_slice(value.as_bytes());
                }
                fnv(&bytes)
            }
            Some(O::UrlComponents(s)) => fnv(format!("{s:?}").as_bytes()),
            Some(O::Regex(r)) => {
                let mut bytes = r.pattern.as_bytes().to_vec();
                bytes.extend_from_slice(&r.options.to_le_bytes());
                bytes.extend_from_slice(&r.checking_types.unwrap_or(-1).to_le_bytes());
                fnv(&bytes)
            }
            Some(O::Orthography {
                dominant_script,
                language_map,
            }) => {
                // Order-insensitive over scripts so equal
                // orthographies hash equal; language order
                // within a script counts.
                let mut hash = fnv(dominant_script.as_bytes());
                for (script, languages) in language_map {
                    let mut bytes = script.as_bytes().to_vec();
                    for language in languages {
                        bytes.push(0);
                        bytes.extend_from_slice(language.as_bytes());
                    }
                    hash ^= fnv(&bytes);
                }
                hash
            }
            Some(O::IndexPath(v)) => {
                let mut bytes = Vec::new();
                for index in v {
                    bytes.extend_from_slice(&index.to_le_bytes());
                }
                fnv(&bytes)
            }
            Some(O::Array(v)) | Some(O::MutableArray(v)) => {
                // NSArray hash is its count.
                v.len() as u64
            }
            Some(O::Dictionary { entries, .. }) => entries.len() as u64,
            Some(O::Set(v)) | Some(O::MutableSet(v)) => v.len() as u64,
            // Ordered/counted set hash is the count, as with
            // NSArray and NSSet, so equal sets hash equal.
            Some(O::OrderedSet(v)) | Some(O::MutableOrderedSet(v)) => v.len() as u64,
            Some(O::CountedSet(v)) => v.len() as u64,
            Some(O::CharacterSet { ranges, .. }) => {
                // Equal sets hash equal: hash the ranges.
                let mut bytes = Vec::new();
                for (lo, hi) in ranges {
                    bytes.extend_from_slice(&lo.to_le_bytes());
                    bytes.extend_from_slice(&hi.to_le_bytes());
                }
                fnv(&bytes)
            }
            Some(O::IndexSet { ranges, .. }) => {
                let mut bytes = Vec::new();
                for (lo, hi) in ranges {
                    bytes.extend_from_slice(&lo.to_le_bytes());
                    bytes.extend_from_slice(&hi.to_le_bytes());
                }
                fnv(&bytes)
            }
            Some(O::SortDescriptor { key, ascending, selector }) => {
                let mut bytes = key.as_bytes().to_vec();
                bytes.push(*ascending as u8);
                bytes.extend_from_slice(
                    selector.as_deref().unwrap_or("compare:").as_bytes(),
                );
                fnv(&bytes)
            }
            Some(O::AttributedString { text, runs, .. }) => {
                // Equal attributed strings hash equal: text plus
                // each run range and its attribute count. An
                // empty-attribute run is normalized away, so a
                // plain string and one with {} attributes agree.
                let mut bytes = text.as_bytes().to_vec();
                for run in runs {
                    bytes.extend_from_slice(&run.location.to_le_bytes());
                    bytes.extend_from_slice(&run.length.to_le_bytes());
                    bytes.extend_from_slice(
                        &(self.object_hash(run.attributes)).to_le_bytes(),
                    );
                }
                fnv(&bytes)
            }
            Some(O::ParagraphStyle { fields, .. }) => {
                let mut bytes = Vec::new();
                bytes.extend_from_slice(&fields.alignment.to_le_bytes());
                for value in [
                    fields.line_spacing,
                    fields.paragraph_spacing,
                    fields.paragraph_spacing_before,
                    fields.first_line_head_indent,
                    fields.head_indent,
                    fields.tail_indent,
                    fields.minimum_line_height,
                    fields.maximum_line_height,
                    fields.line_height_multiple,
                    fields.default_tab_interval,
                ] {
                    bytes.extend_from_slice(&value.to_bits().to_le_bytes());
                }
                bytes.extend_from_slice(&fields.line_break_mode.to_le_bytes());
                bytes.extend_from_slice(&fields.hyphenation_factor.to_bits().to_le_bytes());
                bytes.push(fields.allows_default_tightening as u8);
                bytes.extend_from_slice(&fields.line_break_strategy.to_le_bytes());
                bytes.extend_from_slice(&fields.base_writing_direction.to_le_bytes());
                for stop in &fields.tab_stops {
                    bytes.extend_from_slice(&stop.to_bits().to_le_bytes());
                }
                fnv(&bytes)
            }
            Some(O::Unit {
                symbol,
                dimension,
                coefficient,
                constant,
            }) => {
                let mut bytes = dimension.as_bytes().to_vec();
                bytes.push(0);
                bytes.extend_from_slice(symbol.as_bytes());
                bytes.extend_from_slice(&coefficient.to_bits().to_le_bytes());
                bytes.extend_from_slice(&constant.to_bits().to_le_bytes());
                fnv(&bytes)
            }
            Some(O::Measurement { value, unit }) => {
                // Hash the base-unit value so equal measurements
                // in different units hash equal.
                match self.measurement_base(*value, *unit) {
                    Some((key, base)) => {
                        let mut bytes = key.into_bytes();
                        let base = if base == 0.0 { 0.0 } else { base };
                        bytes.extend_from_slice(&base.to_bits().to_le_bytes());
                        fnv(&bytes)
                    }
                    None => id.0,
                }
            }
            Some(O::Value(p)) => fnv(&p.bytes()),
            Some(O::External { addr, .. }) => *addr,
            _ => id.0,
        }
    }

    /// The description string of an object, as -description
    /// produces it: strings describe as themselves, collections
    /// in the plist-style layout, others as <Class: 0xADDR> is
    /// left to the bridge (it knows the guest address); here a
    /// class-only form is used for non-value objects.
    pub fn object_description(&self, id: ObjectId) -> String {
        self.description_depth(id, 0)
    }

    fn description_depth(&self, id: ObjectId, depth: usize) -> String {
        use FoundationObject as O;
        let Some(object) = self.objects.get(&id) else {
            return "(null)".to_string();
        };
        match object {
            O::String(s) | O::MutableString(s) => s.clone(),
            O::Number(n) => number_string(n),
            O::DecimalNumber(d) => d.to_string(),
            O::Array(v) | O::MutableArray(v) => {
                if depth > 8 {
                    return "(...)".to_string();
                }
                let items: Vec<String> = v
                    .iter()
                    .map(|item| self.description_depth(*item, depth + 1))
                    .collect();
                format!("({})", items.join(", "))
            }
            O::Dictionary { entries, .. } => {
                if depth > 8 {
                    return "{...}".to_string();
                }
                let mut parts: Vec<String> = entries
                    .iter()
                    .map(|(k, v)| {
                        format!(
                            "{} = {};",
                            self.description_depth(*k, depth + 1),
                            self.description_depth(*v, depth + 1)
                        )
                    })
                    .collect();
                parts.sort();
                format!("{{{}}}", parts.join(" "))
            }
            O::Set(v) | O::MutableSet(v) => {
                if depth > 8 {
                    return "{(...)}".to_string();
                }
                let items: Vec<String> = v
                    .iter()
                    .map(|item| self.description_depth(*item, depth + 1))
                    .collect();
                format!("{{({})}}", items.join(", "))
            }
            O::CountedSet(v) => {
                if depth > 8 {
                    return "{(...)}".to_string();
                }
                let items: Vec<String> = v
                    .iter()
                    .map(|(item, _)| self.description_depth(*item, depth + 1))
                    .collect();
                format!("{{({})}}", items.join(", "))
            }
            O::OrderedSet(v) | O::MutableOrderedSet(v) => {
                if depth > 8 {
                    return "{(...)}".to_string();
                }
                let items: Vec<String> = v
                    .iter()
                    .map(|item| self.description_depth(*item, depth + 1))
                    .collect();
                format!("{{({})}}", items.join(", "))
            }
            O::Date(t) => crate::wave1::date_description(*t),
            O::DateInterval { start, duration } => {
                let duration_text = if *duration == duration.trunc() && duration.abs() < 1e15 {
                    format!("{}", *duration as i64)
                } else {
                    format!("{duration}")
                };
                format!(
                    "<NSDateInterval: 0x{:x}> {{startDate = {}; endDate = {}; duration = {}}}",
                    id.0,
                    crate::wave1::date_description(*start),
                    crate::wave1::date_description(start + duration),
                    duration_text
                )
            }
            O::Url(p) => p.string.clone(),
            O::Data(v) | O::MutableData(v) => {
                let hex: Vec<String> = v.iter().map(|b| format!("{b:02x}")).collect();
                let mut out = String::from("<");
                for (i, chunk) in hex.chunks(4).enumerate() {
                    if i > 0 {
                        out.push(' ');
                    }
                    out.push_str(&chunk.join(""));
                }
                out.push('>');
                out
            }
            O::Uuid(s) => s.clone(),
            O::QueryItem { name, value } => match value {
                Some(value) => format!("{name}={value}"),
                None => name.clone(),
            },
            O::UrlComponents(s) => crate::wave1::components_description(s),
            O::Regex(r) => match r.checking_types {
                Some(types) => format!("<NSDataDetector: types {types}>"),
                None => r.pattern.clone(),
            },
            O::Orthography {
                dominant_script,
                language_map,
            } => {
                let mut scripts: Vec<&(String, Vec<String>)> =
                    language_map.iter().collect();
                scripts.sort_by(|a, b| {
                    let rank = |script: &String| script != dominant_script;
                    rank(&a.0).cmp(&rank(&b.0)).then_with(|| a.0.cmp(&b.0))
                });
                let parts: Vec<String> = scripts
                    .iter()
                    .map(|(script, languages)| {
                        format!("{script} = ({})", languages.join(", "))
                    })
                    .collect();
                format!(
                    "<NSOrthography: 0x{:x}> {{dominantScript = {}; languageMap = {{{}}}}}",
                    id.0,
                    dominant_script,
                    parts.join("; ")
                )
            }
            O::FileWrapper(state) => {
                let kind = match state.kind {
                    2 => "directory",
                    3 => "symbolic link",
                    _ => "regular file",
                };
                let name = state
                    .filename
                    .clone()
                    .or_else(|| state.preferred_filename.clone())
                    .unwrap_or_else(|| "(unnamed)".to_string());
                format!(
                    "<NSFileWrapper: 0x{:x}> {{filename = {}; kind = {}; children = {}}}",
                    id.0,
                    name,
                    kind,
                    state.children.len()
                )
            }
            O::Host(state) => format!(
                "<NSHost: 0x{:x}> {{name = {}; addresses = ({})}}",
                id.0,
                state.names.first().map(|n| n.as_str()).unwrap_or("(null)"),
                state.addresses.join(", ")
            ),
            O::NetService(state) => format!(
                "<NSNetService: 0x{:x}> {{domain = {}; type = {}; name = {}; port = {}}}",
                id.0, state.domain, state.service_type, state.name, state.port
            ),
            O::NetServiceBrowser(state) => format!(
                "<NSNetServiceBrowser: 0x{:x}> {{searching = {}}}",
                id.0,
                state.search.is_some()
            ),
            O::Null => "<null>".to_string(),
            O::Error { domain, code, .. } => {
                format!("Error Domain={domain} Code={code}")
            }
            O::AttributedString { text, .. } => text.clone(),
            O::Unit { symbol, .. } => symbol.clone(),
            O::Measurement { value, unit } => {
                let symbol = match self.objects.get(unit) {
                    Some(O::Unit { symbol, .. }) => symbol.clone(),
                    _ => String::new(),
                };
                let number = if *value == value.trunc() && value.abs() < 1e15 {
                    format!("{}", *value as i64)
                } else {
                    let text = format!("{value:.6}");
                    text.trim_end_matches('0').trim_end_matches('.').to_string()
                };
                if symbol.is_empty() {
                    number
                } else {
                    format!("{number} {symbol}")
                }
            }
            O::IndexPath(v) => {
                let parts: Vec<String> =
                    v.iter().map(|i| (*i as u64).to_string()).collect();
                format!(
                    "<NSIndexPath: 0x{:x}>{{length = {}, path = {}}}",
                    id.0,
                    v.len(),
                    parts.join(" - ")
                )
            }
            O::IndexSet { ranges, mutable } => {
                let count: u64 = ranges.iter().map(|(_, len)| *len).sum();
                let parts: Vec<String> = ranges
                    .iter()
                    .map(|(loc, len)| {
                        if *len > 1 {
                            format!("{}-{}", loc, loc + len - 1)
                        } else {
                            format!("{loc}")
                        }
                    })
                    .collect();
                format!(
                    "<{}: 0x{:x}> [number of indexes: {} (in {} ranges), indexes: ({})]",
                    if *mutable { "NSMutableIndexSet" } else { "NSIndexSet" },
                    id.0,
                    count,
                    ranges.len(),
                    parts.join(" ")
                )
            }
            O::Value(p) => format!("<NSValue: {}>", p.objc_type()),
            O::External { addr, class } => format!("<{class}: 0x{addr:x}>"),
            other => {
                let class = self
                    .class_name_of(id)
                    .unwrap_or_else(|_| "NSObject".to_string());
                let _ = other;
                format!("<{class}: 0x{:x}>", id.0)
            }
        }
    }

    /// Copy an object as copy/mutableCopy do: value classes
    /// copy their contents; everything else retains (returns
    /// the same handle), matching NSObject's default for
    /// classes that do not implement NSCopying is an exception
    /// on iOS, but the bridge treats copy of a non-copying
    /// object as retain rather than aborting the guest.
    pub fn copy_object(
        &mut self,
        id: ObjectId,
        mutable: bool,
    ) -> Result<ObjectId, FoundationError> {
        use FoundationObject as O;
        let object = self.get(id)?.clone();
        Ok(match object {
            O::String(s) => {
                if mutable {
                    self.alloc(O::MutableString(s))
                } else {
                    self.alloc(O::String(s))
                }
            }
            O::MutableString(s) => {
                if mutable {
                    self.alloc(O::MutableString(s))
                } else {
                    self.alloc(O::String(s))
                }
            }
            O::Array(v) | O::MutableArray(v) => {
                if mutable {
                    self.alloc(O::MutableArray(v))
                } else {
                    self.alloc(O::Array(v))
                }
            }
            O::Dictionary { entries, .. } => self.alloc(O::Dictionary {
                entries,
                mutable,
            }),
            O::Data(v) | O::MutableData(v) => {
                if mutable {
                    self.alloc(O::MutableData(v))
                } else {
                    self.alloc(O::Data(v))
                }
            }
            // Immutable NSSet copy is retained self (real
            // Foundation semantics; Swift Set bridging may
            // copyWithZone: the touches set and must get the
            // same object back). Mutable set copy is a new
            // immutable set; mutableCopy is a new mutable set.
            O::Set(v) => {
                if mutable {
                    self.alloc(O::MutableSet(v))
                } else {
                    id
                }
            }
            O::MutableSet(v) => {
                if mutable {
                    self.alloc(O::MutableSet(v))
                } else {
                    self.alloc(O::Set(v))
                }
            }
            O::CountedSet(v) => self.alloc(O::CountedSet(v)),
            O::OrderedSet(v) | O::MutableOrderedSet(v) => {
                if mutable {
                    self.alloc(O::MutableOrderedSet(v))
                } else {
                    self.alloc(O::OrderedSet(v))
                }
            }
            O::IndexSet { ranges, .. } => self.alloc(O::IndexSet {
                ranges,
                mutable,
            }),
            // Immutable character sets copy to themselves;
            // mutableCopy (and copying a mutable set) is a
            // distinct set with the requested mutability.
            O::CharacterSet { ranges, mutable: was } => {
                if !mutable && !was {
                    id
                } else {
                    self.alloc(O::CharacterSet { ranges, mutable })
                }
            }
            O::AttributedString { text, runs, .. } => self.alloc(O::AttributedString {
                text,
                runs,
                mutable,
            }),
            O::ParagraphStyle { fields, .. } => self.alloc(O::ParagraphStyle {
                fields,
                mutable,
            }),
            O::QueryItem { name, value } => self.alloc(O::QueryItem { name, value }),
            // Formatters copy to a distinct formatter with
            // the same options and zone (NSCopying).
            O::Iso8601Formatter { options, time_zone } => {
                self.alloc(O::Iso8601Formatter { options, time_zone })
            }
            O::ByteCountFormatter(state) => self.alloc(O::ByteCountFormatter(state)),
            // NSCopying: a distinct interval with the same
            // start and duration.
            O::DateInterval { start, duration } => {
                self.alloc(O::DateInterval { start, duration })
            }
            O::UrlComponents(s) => self.alloc(O::UrlComponents(s)),
            // Deep copy: children copy recursively so the
            // copy's tree is independent of the original.
            O::FileWrapper(state) => {
                let mut copied = state.clone();
                let mut children = Vec::new();
                for (key, child) in &state.children {
                    let child_copy = self.copy_object(*child, mutable)?;
                    children.push((key.clone(), child_copy));
                }
                copied.children = children;
                self.alloc(O::FileWrapper(copied))
            }
            O::Orthography {
                dominant_script,
                language_map,
            } => self.alloc(O::Orthography {
                dominant_script,
                language_map,
            }),
            O::Number(_) | O::DecimalNumber(_) | O::Date(_) | O::Url(_) | O::Uuid(_)
            | O::Value(_) | O::Null | O::IndexPath(_) | O::Error { .. } => id,
            _ => id,
        })
    }

    /// Render an NSString format string, consuming the varargs
    /// in order. Supports %d %i %u %ld %lu %lld %f %.Nf %g %e %@
    /// %s %c %%. A %@ object renders as its description.
    pub fn format_string(
        &self,
        fmt: &str,
        args: &[FoundationValue],
    ) -> Result<String, FoundationError> {
        let mut out = String::new();
        let mut chars = fmt.chars().peekable();
        let mut arg_i = 0usize;
        let next = |arg_i: &mut usize| -> Result<&FoundationValue, FoundationError> {
            let v = args.get(*arg_i).ok_or(FoundationError::InvalidArgument {
                call: "stringWithFormat:",
                value: "missing format argument".to_string(),
            })?;
            *arg_i += 1;
            Ok(v)
        };
        while let Some(c) = chars.next() {
            if c != '%' {
                out.push(c);
                continue;
            }
            let mut precision: Option<usize> = None;
            if chars.peek() == Some(&'.') {
                chars.next();
                let mut digits = String::new();
                while let Some(d) = chars.peek() {
                    if d.is_ascii_digit() {
                        digits.push(*d);
                        chars.next();
                    } else {
                        break;
                    }
                }
                precision = digits.parse().ok();
            }
            let mut conv = chars.next().ok_or(FoundationError::InvalidArgument {
                call: "stringWithFormat:",
                value: "dangling %".to_string(),
            })?;
            // Long modifiers: %ld %lu %lld %lli.
            let mut long = false;
            if conv == 'l' {
                long = true;
                conv = chars.next().ok_or(FoundationError::InvalidArgument {
                    call: "stringWithFormat:",
                    value: "dangling %l".to_string(),
                })?;
                if conv == 'l' {
                    conv = chars.next().ok_or(FoundationError::InvalidArgument {
                        call: "stringWithFormat:",
                        value: "dangling %ll".to_string(),
                    })?;
                }
            }
            let _ = long;
            match conv {
                '%' => out.push('%'),
                'd' | 'i' => {
                    let v = next(&mut arg_i)?;
                    let n = match v {
                        FoundationValue::Int(n) => *n,
                        FoundationValue::Double(d) => *d as i64,
                        FoundationValue::Bool(b) => *b as i64,
                        other => {
                            return Err(FoundationError::TypeMismatch {
                                expected: "integer for %d",
                                value: format!("{other:?}"),
                            })
                        }
                    };
                    out.push_str(&n.to_string());
                }
                'u' => {
                    let v = next(&mut arg_i)?;
                    let n = match v {
                        FoundationValue::Int(n) => *n as u64,
                        FoundationValue::Double(d) => *d as u64,
                        FoundationValue::Bool(b) => *b as u64,
                        other => {
                            return Err(FoundationError::TypeMismatch {
                                expected: "integer for %u",
                                value: format!("{other:?}"),
                            })
                        }
                    };
                    out.push_str(&n.to_string());
                }
                'f' => {
                    let v = next(&mut arg_i)?;
                    let d = match v {
                        FoundationValue::Double(d) => *d,
                        FoundationValue::Int(n) => *n as f64,
                        other => {
                            return Err(FoundationError::TypeMismatch {
                                expected: "number for %f",
                                value: format!("{other:?}"),
                            })
                        }
                    };
                    let prec = precision.unwrap_or(6);
                    out.push_str(&format!("{d:.prec$}"));
                }
                'g' => {
                    let v = next(&mut arg_i)?;
                    let d = match v {
                        FoundationValue::Double(d) => *d,
                        FoundationValue::Int(n) => *n as f64,
                        other => {
                            return Err(FoundationError::TypeMismatch {
                                expected: "number for %g",
                                value: format!("{other:?}"),
                            })
                        }
                    };
                    out.push_str(&d.to_string());
                }
                'e' => {
                    let v = next(&mut arg_i)?;
                    let d = match v {
                        FoundationValue::Double(d) => *d,
                        FoundationValue::Int(n) => *n as f64,
                        other => {
                            return Err(FoundationError::TypeMismatch {
                                expected: "number for %e",
                                value: format!("{other:?}"),
                            })
                        }
                    };
                    out.push_str(&format!("{d:e}"));
                }
                '@' | 's' => {
                    let v = next(&mut arg_i)?;
                    match v {
                        FoundationValue::String(s) => out.push_str(s),
                        FoundationValue::Object(id) => {
                            out.push_str(&self.object_description(*id));
                        }
                        FoundationValue::Int(n) => out.push_str(&n.to_string()),
                        FoundationValue::Double(d) => out.push_str(&d.to_string()),
                        FoundationValue::Bool(b) => out.push_str(&b.to_string()),
                        FoundationValue::Range { location, length } => {
                            out.push_str(&format!("{{{location}, {length}}}"));
                        }
                        FoundationValue::GuestAddr(addr) => {
                            out.push_str(&format!("<0x{addr:x}>"));
                        }
                        FoundationValue::Bytes(bytes) => {
                            out.push_str(&format!("<{} bytes>", bytes.len()));
                        }
                        FoundationValue::Null => out.push_str("(null)"),
                        FoundationValue::Point(x, y) => {
                            out.push_str(&format!("{{{x}, {y}}}"));
                        }
                        FoundationValue::Size(w, h) => {
                            out.push_str(&format!("{{{w}, {h}}}"));
                        }
                        FoundationValue::Rect(x, y, w, h) => {
                            out.push_str(&format!("{{{{{x}, {y}}}, {{{w}, {h}}}}}"));
                        }
                        FoundationValue::Transform(t) => {
                            out.push_str(&format!(
                                "[{}, {}, {}, {}, {}, {}]",
                                t[0], t[1], t[2], t[3], t[4], t[5]
                            ));
                        }
                        FoundationValue::Insets(t, l, b, r) => {
                            out.push_str(&format!("{{{t}, {l}, {b}, {r}}}"));
                        }
                        FoundationValue::Void => out.push_str("(null)"),
                        FoundationValue::StructBytes(bytes) => {
                            out.push_str(&format!("<struct {} bytes>", bytes.len()));
                        }
                    }
                }
                'c' => {
                    let v = next(&mut arg_i)?;
                    let n = match v {
                        FoundationValue::Int(n) => *n,
                        other => {
                            return Err(FoundationError::TypeMismatch {
                                expected: "integer for %c",
                                value: format!("{other:?}"),
                            })
                        }
                    };
                    if let Some(ch) = char::from_u32(n as u32) {
                        out.push(ch);
                    }
                }
                other => {
                    out.push('%');
                    out.push(other);
                }
            }
        }
        Ok(out)
    }

    fn object_arg(&self, arg: &FoundationValue) -> Result<ObjectId, FoundationError> {
        match arg {
            FoundationValue::Object(id) => Ok(*id),
            other => Err(FoundationError::TypeMismatch {
                expected: "object",
                value: format!("{other:?}"),
            }),
        }
    }

    fn int_arg(&self, arg: &FoundationValue) -> Result<i64, FoundationError> {
        match arg {
            FoundationValue::Int(v) => Ok(*v),
            other => Err(FoundationError::TypeMismatch {
                expected: "integer",
                value: format!("{other:?}"),
            }),
        }
    }

    /// The class in `class`'s superclass chain that declares
    /// `selector`, or None when no class in the chain does.
    fn defining_class(&self, class: &str, selector: &str) -> Option<String> {
        let sel_id = self.objc.selector_id(selector)?;
        let mut current = Some(class.to_string());
        for _ in 0..32 {
            let name = current?;
            if let Some(class_id) = self.objc.class_id(&name) {
                if self.objc.lookup_method(class_id, sel_id).is_some() {
                    return Some(name);
                }
            }
            current = foundation_superclass(&name).map(|s| s.to_string());
        }
        None
    }

    /// Dispatch a message through the registered Objective-C
    /// classes: look the method up in the runtime, then run the
    /// Rust implementation for that class and selector. The
    /// receiver is a Foundation object handle.
    pub fn send_message(
        &mut self,
        class: &str,
        selector: &str,
        receiver: ObjectId,
        args: &[FoundationValue],
    ) -> Result<FoundationValue, FoundationError> {
        // The undo recording proxy answers every selector by
        // registering it with its undo manager.
        if let Some(crate::FoundationObject::UndoProxy { manager, target, .. }) =
            self.objects.get(&receiver).cloned()
        {
            if let Some(target) = target {
                let object = match args.first() {
                    Some(FoundationValue::Object(id)) => Some(*id),
                    _ => None,
                };
                self.register_undo(manager, target, selector.to_string(), object);
            }
            return Ok(FoundationValue::Null);
        }
        // The authentication challenge sender is a protocol
        // object with no registered class; route it directly.
        if let Some(crate::FoundationObject::External { class, .. }) =
            self.objects.get(&receiver)
        {
            if class == "NSURLAuthenticationChallengeSender" {
                return self.sender_send_message(selector, receiver, args);
            }
        }
        // Resolve the defining class by walking the superclass
        // chain, as objc_msgSend does: a subclass receiver
        // answers its superclass's methods. The walk starts
        // at the receiver's actual class, so an
        // NSMutableString receiver finds NSMutableString
        // methods even when the caller named NSString.
        if self.objc.class_id(class).is_none() {
            return Err(FoundationError::UnknownClass(class.to_string()));
        }
        let actual = self.class_name_of(receiver)?;
        let walk_start = if self.objc.class_id(&actual).is_some() {
            actual.as_str()
        } else {
            class
        };
        // Some Foundation variants cover a subclass pair
        // (NSEnumerator/NSDirectoryEnumerator): the actual
        // class name is the superclass, so fall back to the
        // caller's class when the actual walk finds nothing.
        let defining = self
            .defining_class(walk_start, selector)
            .or_else(|| self.defining_class(class, selector))
            .ok_or(FoundationError::NoMethod {
                class: class.to_string(),
                selector: selector.to_string(),
            })?;
        let caller_class = class;
        let class = defining.as_str();
        // Subclass receivers are valid: an NSMutableArray
        // answers NSArray methods, and so on down the
        // Foundation hierarchy. A variant-collapsed
        // receiver (actual is the caller's superclass) is
        // valid when the caller class answers the method.
        let receiver_ok = is_subclass_of(&actual, class)
            || (is_subclass_of(caller_class, class) && is_subclass_of(caller_class, &actual));
        if !receiver_ok {
            return Err(FoundationError::TypeMismatch {
                expected: "receiver class",
                value: format!("{actual} is not {class}"),
            });
        }
        match (class, selector) {
            ("NSString", "length") | ("NSMutableString", "length") => {
                Ok(FoundationValue::Int(
                    self.nsstring_length(receiver)? as i64,
                ))
            }
            ("NSString", "isEqualToString:") => {
                let other = self.object_arg(args.first().ok_or(FoundationError::InvalidArgument {
                    call: "isEqualToString:",
                    value: "missing argument".to_string(),
                })?)?;
                let a = self.nsstring_value(receiver).unwrap_or_default();
                let b = self.nsstring_value(other).unwrap_or_default();
                Ok(FoundationValue::Bool(a == b))
            }
            ("NSString", "stringByAppendingString:") => {
                let other = self.object_arg(args.first().ok_or(FoundationError::InvalidArgument {
                    call: "stringByAppendingString:",
                    value: "missing argument".to_string(),
                })?)?;
                let a = self.nsstring_value(receiver).unwrap_or_default();
                let b = self.nsstring_value(other).unwrap_or_default();
                Ok(FoundationValue::Object(self.nsstring(&format!("{a}{b}"))))
            }
            ("NSString", "UTF8String") => Ok(FoundationValue::String(
                self.nsstring_value(receiver).unwrap_or_default(),
            )),
            ("NSString", "rangeOfString:") | ("NSMutableString", "rangeOfString:") => {
                let other = self.object_arg(args.first().ok_or(FoundationError::InvalidArgument {
                    call: "rangeOfString:",
                    value: "missing argument".to_string(),
                })?)?;
                let needle = self.nsstring_value(other).unwrap_or_default();
                let (location, length) = self.nsstring_range_of(receiver, &needle)?;
                Ok(FoundationValue::Range { location, length })
            }
            ("NSString", "characterAtIndex:")
            | ("NSMutableString", "characterAtIndex:") => {
                let index = self.int_arg(args.first().ok_or(FoundationError::InvalidArgument {
                    call: "characterAtIndex:",
                    value: "missing argument".to_string(),
                })?)?;
                if index < 0 {
                    return Err(FoundationError::OutOfBounds {
                        index: index as usize,
                        count: self.nsstring_length(receiver)?,
                    });
                }
                let ch = self.nsstring_character_at(receiver, index as usize)?;
                Ok(FoundationValue::Int(ch as i64))
            }
            ("NSMutableString", "doubleValue") => Ok(FoundationValue::Double(
                self.nsstring_double_value(receiver)?,
            )),
            ("NSMutableString", "appendString:") => {
                let other = self.object_arg(args.first().ok_or(FoundationError::InvalidArgument {
                    call: "appendString:",
                    value: "missing argument".to_string(),
                })?)?;
                let text = self.nsstring_value(other).unwrap_or_default();
                self.mutable_string_append_str(receiver, &text)?;
                Ok(FoundationValue::Null)
            }
            ("NSMutableString", "appendFormat:") => {
                let fmt_obj = self.object_arg(args.first().ok_or(FoundationError::InvalidArgument {
                    call: "appendFormat:",
                    value: "missing format".to_string(),
                })?)?;
                let fmt = self.nsstring_value(fmt_obj).unwrap_or_default();
                // Expanded variadic values format here; a single
                // argument is the bridge's pre-formatted string.
                let text = if args.len() > 1 {
                    self.format_string(&fmt, &args[1..])?
                } else {
                    fmt
                };
                self.mutable_string_append_str(receiver, &text)?;
                Ok(FoundationValue::Null)
            }
            ("NSMutableString", "setString:") => {
                let other = self.object_arg(args.first().ok_or(FoundationError::InvalidArgument {
                    call: "setString:",
                    value: "missing argument".to_string(),
                })?)?;
                let text = self.nsstring_value(other).unwrap_or_default();
                self.mutable_string_set(receiver, &text)?;
                Ok(FoundationValue::Null)
            }
            ("NSMutableString", "replaceCharactersInRange:withString:") => {
                let (location, length) =
                    args.first()
                        .and_then(|a| a.as_range())
                        .ok_or(FoundationError::InvalidArgument {
                            call: "replaceCharactersInRange:withString:",
                            value: "missing range".to_string(),
                        })?;
                let other = self.object_arg(args.get(1).ok_or(FoundationError::InvalidArgument {
                    call: "replaceCharactersInRange:withString:",
                    value: "missing replacement".to_string(),
                })?)?;
                let text = self.nsstring_value(other).unwrap_or_default();
                self.mutable_string_replace_range(
                    receiver,
                    location as usize,
                    length as usize,
                    &text,
                )?;
                Ok(FoundationValue::Null)
            }
            ("NSNumber", "intValue") => Ok(FoundationValue::Int(
                self.nsnumber_int_value(receiver)?,
            )),
            ("NSNumber", "doubleValue") => Ok(FoundationValue::Double(
                self.nsnumber_double_value(receiver)?,
            )),
            ("NSNumber", "boolValue") => Ok(FoundationValue::Bool(
                // Not int truncation: 0.1 and NaN are true.
                match self.objects.get(&receiver) {
                    Some(FoundationObject::DecimalNumber(d)) => {
                        d.is_nan() || d.mantissa != 0
                    }
                    _ => self.nsnumber_double_value(receiver)? != 0.0,
                },
            )),
            ("NSArray", "count") | ("NSMutableArray", "count") => Ok(FoundationValue::Int(
                self.nsarray_count(receiver)? as i64,
            )),
            ("NSArray", "objectAtIndex:") | ("NSMutableArray", "objectAtIndex:") => {
                let index = self.int_arg(args.first().ok_or(FoundationError::InvalidArgument {
                    call: "objectAtIndex:",
                    value: "missing argument".to_string(),
                })?)?;
                if index < 0 {
                    return Err(FoundationError::OutOfBounds {
                        index: index as usize,
                        count: self.nsarray_count(receiver)?,
                    });
                }
                Ok(FoundationValue::Object(
                    self.nsarray_object_at(receiver, index as usize)?,
                ))
            }
            ("NSArray", "containsObject:") => {
                let other = self.object_arg(args.first().ok_or(FoundationError::InvalidArgument {
                    call: "containsObject:",
                    value: "missing argument".to_string(),
                })?)?;
                let count = self.nsarray_count(receiver)?;
                let mut found = false;
                for i in 0..count {
                    if self.nsarray_object_at(receiver, i)? == other {
                        found = true;
                        break;
                    }
                }
                Ok(FoundationValue::Bool(found))
            }
            ("NSMutableArray", "addObject:") => {
                let other = self.object_arg(args.first().ok_or(FoundationError::InvalidArgument {
                    call: "addObject:",
                    value: "missing argument".to_string(),
                })?)?;
                self.mutable_array_add(receiver, other)?;
                Ok(FoundationValue::Null)
            }
            ("NSMutableArray", "removeObjectAtIndex:") => {
                let index = self.int_arg(args.first().ok_or(FoundationError::InvalidArgument {
                    call: "removeObjectAtIndex:",
                    value: "missing argument".to_string(),
                })?)?;
                self.mutable_array_remove_at(receiver, index as usize)?;
                Ok(FoundationValue::Null)
            }
            ("NSDictionary", "count") => Ok(FoundationValue::Int(
                self.nsdictionary_count(receiver)? as i64,
            )),
            ("NSDictionary", "objectForKey:") => {
                let key = self.object_arg(args.first().ok_or(FoundationError::InvalidArgument {
                    call: "objectForKey:",
                    value: "missing argument".to_string(),
                })?)?;
                match self.nsdictionary_object_for_key(receiver, key)? {
                    Some(id) => Ok(FoundationValue::Object(id)),
                    None => Ok(FoundationValue::Null),
                }
            }
            ("NSDictionary", "setObject:forKey:") => {
                let value = self.object_arg(args.first().ok_or(FoundationError::InvalidArgument {
                    call: "setObject:forKey:",
                    value: "missing value".to_string(),
                })?)?;
                let key = self.object_arg(args.get(1).ok_or(FoundationError::InvalidArgument {
                    call: "setObject:forKey:",
                    value: "missing key".to_string(),
                })?)?;
                self.nsdictionary_set(receiver, key, value)?;
                Ok(FoundationValue::Null)
            }
            ("NSArray", "valueForKey:")
            | ("NSMutableArray", "valueForKey:")
            | ("NSDictionary", "valueForKey:") => {
                let key = self.object_arg(args.first().ok_or(FoundationError::InvalidArgument {
                    call: "valueForKey:",
                    value: "missing key".to_string(),
                })?)?;
                let key_string = self.nsstring_value(key).unwrap_or_default();
                self.value_for_key(receiver, &key_string)
            }
            ("NSArray", "valueForKeyPath:")
            | ("NSMutableArray", "valueForKeyPath:")
            | ("NSDictionary", "valueForKeyPath:") => {
                let path = self.object_arg(args.first().ok_or(FoundationError::InvalidArgument {
                    call: "valueForKeyPath:",
                    value: "missing key path".to_string(),
                })?)?;
                let path_string = self.nsstring_value(path).unwrap_or_default();
                self.value_for_key_path(receiver, &path_string)
            }
            ("NSDate", "timeIntervalSince1970") => Ok(FoundationValue::Double(
                self.nsdate_interval(receiver)?,
            )),
            ("NSURL", "absoluteString") => Ok(FoundationValue::String(
                self.nsurl_absolute_string(receiver)?,
            )),
            ("NSURL", "host") => match self.nsurl_host(receiver)? {
                Some(h) => Ok(FoundationValue::String(h)),
                None => Ok(FoundationValue::Null),
            },
            ("NSURL", "path") => Ok(FoundationValue::String(
                self.nsurl_path(receiver)?,
            )),
            ("NSURL", "scheme") => match self.nsurl_scheme(receiver)? {
                Some(s) => Ok(FoundationValue::String(s)),
                None => Ok(FoundationValue::Null),
            },
            _ => match self.selectors_foundation_send(class, selector, receiver, args) {
                Some(result) => result,
                None => self.wave1_send_message(class, selector, receiver, args),
            },
        }
    }

    /// Dispatch a class method: no receiver object, the class
    /// itself is the target. Used for +stringWithString:,
    /// +stringWithFormat: and +numberWithDouble:.
    pub fn send_class_message(
        &mut self,
        class: &str,
        selector: &str,
        args: &[FoundationValue],
    ) -> Result<FoundationValue, FoundationError> {
        if self.objc.class_id(class).is_none() {
            return Err(FoundationError::UnknownClass(class.to_string()));
        }
        let defining = self.defining_class(class, selector).ok_or(
            FoundationError::NoMethod {
                class: class.to_string(),
                selector: selector.to_string(),
            },
        )?;
        // Class-cluster constructors allocate the receiver
        // class: [NSMutableString stringWithString:] returns
        // an NSMutableString even though NSString defines
        // the method. Dispatch as the defining class, then
        // convert an object result to the mutable variant.
        let receiver_class = class.to_string();
        let class = defining.as_str();
        let result = match (class, selector) {
            ("NSString", "stringWithFormat:") => {
                let fmt_obj = self.object_arg(args.first().ok_or(FoundationError::InvalidArgument {
                    call: "stringWithFormat:",
                    value: "missing format".to_string(),
                })?)?;
                let fmt = self.nsstring_value(fmt_obj).unwrap_or_default();
                let text = if args.len() > 1 {
                    self.format_string(&fmt, &args[1..])?
                } else {
                    fmt
                };
                Ok(FoundationValue::Object(self.nsstring(&text)))
            }
            ("NSMutableString", "stringWithString:") => {
                let other = self.object_arg(args.first().ok_or(FoundationError::InvalidArgument {
                    call: "stringWithString:",
                    value: "missing argument".to_string(),
                })?)?;
                let text = self.nsstring_value(other).unwrap_or_default();
                Ok(FoundationValue::Object(self.nsmutable_string_with(&text)))
            }
            ("NSMutableString", "stringWithFormat:") => {
                let fmt_obj = self.object_arg(args.first().ok_or(FoundationError::InvalidArgument {
                    call: "stringWithFormat:",
                    value: "missing format".to_string(),
                })?)?;
                let fmt = self.nsstring_value(fmt_obj).unwrap_or_default();
                let text = if args.len() > 1 {
                    self.format_string(&fmt, &args[1..])?
                } else {
                    fmt
                };
                Ok(FoundationValue::Object(self.nsmutable_string_with(&text)))
            }
            ("NSNumber", "numberWithDouble:") => {
                let v = args.first().ok_or(FoundationError::InvalidArgument {
                    call: "numberWithDouble:",
                    value: "missing argument".to_string(),
                })?;
                let d = match v {
                    FoundationValue::Double(d) => *d,
                    FoundationValue::Int(n) => *n as f64,
                    other => {
                        return Err(FoundationError::TypeMismatch {
                            expected: "number for numberWithDouble:",
                            value: format!("{other:?}"),
                        })
                    }
                };
                Ok(FoundationValue::Object(self.nsnumber_double(d)))
            }
            _ => match self.selectors_foundation_send_class(class, selector, args) {
                Some(result) => result,
                None => self.wave1_send_class_message(class, selector, args),
            },
        };
        let result = result?;
        if receiver_class != class {
            if let FoundationValue::Object(id) = result {
                if receiver_class == "NSCountedSet" && class == "NSSet" {
                    let items = self.bridge_set_items(id);
                    let counted: Vec<(ObjectId, usize)> =
                        items.into_iter().map(|item| (item, 1)).collect();
                    return Ok(FoundationValue::Object(
                        self.alloc(FoundationObject::CountedSet(counted)),
                    ));
                }
                if is_mutable_counterpart(&receiver_class, class) {
                    if let Ok(mutable_id) = self.copy_object(id, true) {
                        return Ok(FoundationValue::Object(mutable_id));
                    }
                }
            }
        }
        Ok(result)
    }
}

impl Default for FoundationRuntime {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;


    fn tz_name(rt: &mut FoundationRuntime, selector: &str) -> String {
        let zone = rt
            .send_class_message("NSTimeZone", selector, &[])
            .unwrap()
            .as_object()
            .unwrap();
        let name = rt
            .send_message("NSTimeZone", "name", zone, &[])
            .unwrap()
            .as_object()
            .unwrap();
        rt.nsstring_value(name).unwrap()
    }

    #[test]
    fn system_and_default_time_zones_are_split() {
        let _guard = crate::locale::TZ_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let saved = std::env::var("IOS_RUNTIME_TIME_ZONE").ok();
        std::env::set_var("IOS_RUNTIME_TIME_ZONE", "Asia/Kolkata");
        let mut rt = FoundationRuntime::new();
        rt.send_class_message("NSTimeZone", "resetSystemTimeZone", &[])
            .unwrap();
        assert_eq!(tz_name(&mut rt, "systemTimeZone"), "Asia/Kolkata");
        assert_eq!(tz_name(&mut rt, "localTimeZone"), "Asia/Kolkata");
        assert_eq!(tz_name(&mut rt, "defaultTimeZone"), "Asia/Kolkata");
        // setDefaultTimeZone: moves default and local, not system.
        let berlin_name = rt.nsstring("Europe/Berlin");
        let berlin = rt
            .send_class_message(
                "NSTimeZone",
                "timeZoneWithName:",
                &[FoundationValue::Object(berlin_name)],
            )
            .unwrap()
            .as_object()
            .unwrap();
        rt.send_class_message(
            "NSTimeZone",
            "setDefaultTimeZone:",
            &[FoundationValue::Object(berlin)],
        )
        .unwrap();
        assert_eq!(tz_name(&mut rt, "defaultTimeZone"), "Europe/Berlin");
        assert_eq!(tz_name(&mut rt, "localTimeZone"), "Europe/Berlin");
        assert_eq!(tz_name(&mut rt, "systemTimeZone"), "Asia/Kolkata");
        // resetSystemTimeZone picks up a changed host zone and
        // leaves the default alone.
        std::env::set_var("IOS_RUNTIME_TIME_ZONE", "Australia/Sydney");
        rt.send_class_message("NSTimeZone", "resetSystemTimeZone", &[])
            .unwrap();
        assert_eq!(tz_name(&mut rt, "systemTimeZone"), "Australia/Sydney");
        assert_eq!(tz_name(&mut rt, "defaultTimeZone"), "Europe/Berlin");
        // A bad host name keeps the previous system zone.
        std::env::set_var("IOS_RUNTIME_TIME_ZONE", "../etc/passwd");
        rt.send_class_message("NSTimeZone", "resetSystemTimeZone", &[])
            .unwrap();
        assert_eq!(tz_name(&mut rt, "systemTimeZone"), "Australia/Sydney");
        match saved {
            Some(v) => std::env::set_var("IOS_RUNTIME_TIME_ZONE", v),
            None => std::env::remove_var("IOS_RUNTIME_TIME_ZONE"),
        }
        crate::locale::NSTimeZone::reset_system_time_zone();
    }

    #[test]
    fn formatter_and_calendar_default_to_system_zone() {
        let _guard = crate::locale::TZ_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let saved = std::env::var("IOS_RUNTIME_TIME_ZONE").ok();
        std::env::set_var("IOS_RUNTIME_TIME_ZONE", "Asia/Kolkata");
        crate::locale::NSTimeZone::reset_system_time_zone();
        let mut rt = FoundationRuntime::new();
        let formatter = rt.alloc_default("NSDateFormatter").unwrap();
        let zone = rt
            .send_message("NSDateFormatter", "timeZone", formatter, &[])
            .unwrap()
            .as_object()
            .unwrap();
        let name = rt
            .send_message("NSTimeZone", "name", zone, &[])
            .unwrap()
            .as_object()
            .unwrap();
        assert_eq!(rt.nsstring_value(name).unwrap(), "Asia/Kolkata");
        let calendar = rt
            .send_class_message("NSCalendar", "currentCalendar", &[])
            .unwrap()
            .as_object()
            .unwrap();
        let zone = rt
            .send_message("NSCalendar", "timeZone", calendar, &[])
            .unwrap()
            .as_object()
            .unwrap();
        let name = rt
            .send_message("NSTimeZone", "name", zone, &[])
            .unwrap()
            .as_object()
            .unwrap();
        assert_eq!(rt.nsstring_value(name).unwrap(), "Asia/Kolkata");
        match saved {
            Some(v) => std::env::set_var("IOS_RUNTIME_TIME_ZONE", v),
            None => std::env::remove_var("IOS_RUNTIME_TIME_ZONE"),
        }
        crate::locale::NSTimeZone::reset_system_time_zone();
    }

    #[test]
    fn nsstring_length_counts_utf16_units() {
        let mut rt = FoundationRuntime::new();
        let s = rt.nsstring("hello");
        assert_eq!(rt.nsstring_length(s).unwrap(), 5);
        let emoji = rt.nsstring("a\u{1F600}");
        assert_eq!(rt.nsstring_length(emoji).unwrap(), 3);
        let len = rt
            .send_message("NSString", "length", s, &[])
            .unwrap()
            .as_int()
            .unwrap();
        assert_eq!(len, 5);
    }

    #[test]
    fn nsstring_append_and_equality_go_through_dispatch() {
        let mut rt = FoundationRuntime::new();
        let a = rt.nsstring("foo");
        let b = rt.nsstring("bar");
        let joined = rt
            .send_message(
                "NSString",
                "stringByAppendingString:",
                a,
                &[FoundationValue::Object(b)],
            )
            .unwrap()
            .as_object()
            .unwrap();
        assert_eq!(rt.nsstring_value(joined).unwrap(), "foobar");
        let foo_again = rt.nsstring("foo");
        let eq = rt
            .send_message(
                "NSString",
                "isEqualToString:",
                a,
                &[FoundationValue::Object(foo_again)],
            )
            .unwrap();
        assert_eq!(eq, FoundationValue::Bool(true));
        let ne = rt
            .send_message(
                "NSString",
                "isEqualToString:",
                a,
                &[FoundationValue::Object(b)],
            )
            .unwrap();
        assert_eq!(ne, FoundationValue::Bool(false));
    }

    #[test]
    fn nsarray_count_index_and_sum() {
        let mut rt = FoundationRuntime::new();
        let items: Vec<ObjectId> = [10i64, 20, 12]
            .iter()
            .map(|v| rt.nsnumber_int(*v))
            .collect();
        let array = rt.nsarray(&items);
        assert_eq!(rt.nsarray_count(array).unwrap(), 3);
        assert_eq!(rt.array_sum_ints(array).unwrap(), 42);
        let second = rt.nsarray_object_at(array, 1).unwrap();
        assert_eq!(rt.nsnumber_int_value(second).unwrap(), 20);
        assert!(matches!(
            rt.nsarray_object_at(array, 3),
            Err(FoundationError::OutOfBounds { index: 3, count: 3 })
        ));
        let count = rt
            .send_message("NSArray", "count", array, &[])
            .unwrap()
            .as_int()
            .unwrap();
        assert_eq!(count, 3);
    }

    #[test]
    fn mutable_array_add_and_remove() {
        let mut rt = FoundationRuntime::new();
        let array = rt.nsmutable_array();
        let one = rt.nsnumber_int(1);
        let two = rt.nsnumber_int(2);
        rt.send_message(
            "NSMutableArray",
            "addObject:",
            array,
            &[FoundationValue::Object(one)],
        )
        .unwrap();
        rt.mutable_array_add(array, two).unwrap();
        assert_eq!(rt.nsarray_count(array).unwrap(), 2);
        rt.mutable_array_remove_at(array, 0).unwrap();
        assert_eq!(rt.nsarray_count(array).unwrap(), 1);
        assert_eq!(rt.nsarray_object_at(array, 0).unwrap(), two);
    }

    #[test]
    fn nsdictionary_lookup_set_and_missing_key() {
        let mut rt = FoundationRuntime::new();
        let key = rt.nsstring("answer");
        let value = rt.nsnumber_int(42);
        let dict = rt.nsmutable_dictionary();
        rt.send_message(
            "NSMutableDictionary",
            "setObject:forKey:",
            dict,
            &[
                FoundationValue::Object(value),
                FoundationValue::Object(key),
            ],
        )
        .unwrap();
        assert_eq!(rt.nsdictionary_count(dict).unwrap(), 1);
        let found = rt
            .send_message(
                "NSDictionary",
                "objectForKey:",
                dict,
                &[FoundationValue::Object(key)],
            )
            .unwrap()
            .as_object()
            .unwrap();
        assert_eq!(rt.nsnumber_int_value(found).unwrap(), 42);
        let missing = rt.nsstring("nope");
        let none = rt
            .send_message(
                "NSDictionary",
                "objectForKey:",
                dict,
                &[FoundationValue::Object(missing)],
            )
            .unwrap();
        assert_eq!(none, FoundationValue::Null);
        let key2 = rt.nsstring("other");
        let value2 = rt.nsnumber_int(7);
        rt.send_message(
            "NSMutableDictionary",
            "setObject:forKey:",
            dict,
            &[
                FoundationValue::Object(value2),
                FoundationValue::Object(key2),
            ],
        )
        .unwrap();
        assert_eq!(rt.nsdictionary_count(dict).unwrap(), 2);
    }

    #[test]
    fn nsdate_and_nsurl_parse() {
        let mut rt = FoundationRuntime::new();
        let date = rt.nsdate(1_700_000_000.0);
        let t = rt
            .send_message("NSDate", "timeIntervalSince1970", date, &[])
            .unwrap();
        assert_eq!(t, FoundationValue::Double(1_700_000_000.0));
        let minted = rt
            .send_class_message(
                "NSDate",
                "dateWithTimeIntervalSince1970:",
                &[FoundationValue::Double(1_700_000_000.0)],
            )
            .unwrap();
        let minted_id = match minted {
            FoundationValue::Object(id) => id,
            other => panic!("expected date object, got {other:?}"),
        };
        assert_eq!(
            rt.send_message("NSDate", "timeIntervalSince1970", minted_id, &[])
                .unwrap(),
            FoundationValue::Double(1_700_000_000.0)
        );
        let url = rt.nsurl("https://example.com/path/to/page");
        assert_eq!(
            rt.send_message("NSURL", "absoluteString", url, &[]).unwrap(),
            FoundationValue::String("https://example.com/path/to/page".to_string())
        );
        assert_eq!(
            rt.send_message("NSURL", "host", url, &[]).unwrap(),
            FoundationValue::String("example.com".to_string())
        );
        assert_eq!(
            rt.send_message("NSURL", "path", url, &[]).unwrap(),
            FoundationValue::String("/path/to/page".to_string())
        );
        assert_eq!(
            rt.send_message("NSURL", "scheme", url, &[]).unwrap(),
            FoundationValue::String("https".to_string())
        );
    }

    #[test]
    fn dispatch_rejects_unknown_class_selector_and_object() {
        let mut rt = FoundationRuntime::new();
        let s = rt.nsstring("x");
        assert!(matches!(
            rt.send_message("NoSuchClass", "length", s, &[]),
            Err(FoundationError::UnknownClass(_))
        ));
        assert!(matches!(
            rt.send_message("NSString", "noSuchMethod", s, &[]),
            Err(FoundationError::NoMethod { .. })
        ));
        assert!(matches!(
            rt.send_message("NSString", "length", ObjectId(9999), &[]),
            Err(FoundationError::InvalidObject(_))
        ));
        // A number is not a string: length is a type mismatch.
        let n = rt.nsnumber_int(1);
        assert!(matches!(
            rt.send_message("NSString", "length", n, &[]),
            Err(FoundationError::TypeMismatch { .. })
        ));
    }

    #[test]
    fn objc_runtime_holds_foundation_classes_and_selectors() {
        let rt = FoundationRuntime::new();
        assert!(rt.objc.class_id("NSString").is_some());
        assert!(rt.objc.class_id("NSArray").is_some());
        assert!(rt.objc.class_id("NSDictionary").is_some());
        assert!(rt.objc.selector_id("objectAtIndex:").is_some());
        let class = rt.objc.class_id("NSArray").unwrap();
        let sel = rt.objc.selector_id("count").unwrap();
        assert!(rt.objc.lookup_method(class, sel).is_some());
    }

    #[test]
    fn mutable_string_build_format_and_replace() {
        let mut rt = FoundationRuntime::new();
        let ms = rt.nsmutable_string();
        let one = rt.nsstring("1");
        rt.send_message(
            "NSMutableString",
            "appendString:",
            ms,
            &[FoundationValue::Object(one)],
        )
        .unwrap();
        let two = rt.nsstring("2");
        rt.send_message(
            "NSMutableString",
            "appendString:",
            ms,
            &[FoundationValue::Object(two)],
        )
        .unwrap();
        assert_eq!(rt.nsstring_value(ms).unwrap(), "12");
        // appendFormat: with %g, like a calculator display update.
        let fmt = rt.nsstring("%g");
        rt.send_message(
            "NSMutableString",
            "appendFormat:",
            ms,
            &[FoundationValue::Object(fmt), FoundationValue::Double(3.5)],
        )
        .unwrap();
        assert_eq!(rt.nsstring_value(ms).unwrap(), "123.5");
        // doubleValue parses the leading number.
        let d = rt
            .send_message("NSMutableString", "doubleValue", ms, &[])
            .unwrap();
        assert_eq!(d, FoundationValue::Double(123.5));
        // rangeOfString: finds "3.5" at UTF-16 offset 2.
        let needle = rt.nsstring("3.5");
        let range = rt
            .send_message("NSMutableString", "rangeOfString:", ms, &[FoundationValue::Object(needle)])
            .unwrap();
        assert_eq!(range, FoundationValue::Range { location: 2, length: 3 });
        // characterAtIndex: returns the UTF-16 unit.
        let ch = rt
            .send_message(
                "NSMutableString",
                "characterAtIndex:",
                ms,
                &[FoundationValue::Int(0)],
            )
            .unwrap();
        assert_eq!(ch, FoundationValue::Int(b'1' as i64));
        // replaceCharactersInRange: swap "3.5" for "4".
        let four = rt.nsstring("4");
        rt.send_message(
            "NSMutableString",
            "replaceCharactersInRange:withString:",
            ms,
            &[
                FoundationValue::Range { location: 2, length: 3 },
                FoundationValue::Object(four),
            ],
        )
        .unwrap();
        assert_eq!(rt.nsstring_value(ms).unwrap(), "124");
        // setString: replaces the whole contents.
        let zero = rt.nsstring("0");
        rt.send_message(
            "NSMutableString",
            "setString:",
            ms,
            &[FoundationValue::Object(zero)],
        )
        .unwrap();
        assert_eq!(rt.nsstring_value(ms).unwrap(), "0");
        // rangeOfString: misses with NSNotFound.
        let nope = rt.nsstring("9");
        let missed = rt
            .send_message("NSMutableString", "rangeOfString:", ms, &[FoundationValue::Object(nope)])
            .unwrap();
        assert_eq!(
            missed,
            FoundationValue::Range { location: NS_NOT_FOUND, length: 0 }
        );
        // NSString rangeOfString:/characterAtIndex: work too.
        let s = rt.nsstring("hello");
        let el = rt.nsstring("l");
        let found = rt
            .send_message("NSString", "rangeOfString:", s, &[FoundationValue::Object(el)])
            .unwrap();
        assert_eq!(found, FoundationValue::Range { location: 2, length: 1 });
        let at = rt
            .send_message("NSString", "characterAtIndex:", s, &[FoundationValue::Int(1)])
            .unwrap();
        assert_eq!(at, FoundationValue::Int(b'e' as i64));
    }

    #[test]
    fn class_methods_string_with_string_and_number_with_double() {
        let mut rt = FoundationRuntime::new();
        let src = rt.nsstring("42");
        let copy = rt
            .send_class_message(
                "NSMutableString",
                "stringWithString:",
                &[FoundationValue::Object(src)],
            )
            .unwrap()
            .as_object()
            .unwrap();
        assert_eq!(rt.nsstring_value(copy).unwrap(), "42");
        let fmt = rt.nsstring("ans=%d");
        let formatted = rt
            .send_class_message(
                "NSMutableString",
                "stringWithFormat:",
                &[FoundationValue::Object(fmt), FoundationValue::Int(42)],
            )
            .unwrap()
            .as_object()
            .unwrap();
        assert_eq!(rt.nsstring_value(formatted).unwrap(), "ans=42");
        let num = rt
            .send_class_message(
                "NSNumber",
                "numberWithDouble:",
                &[FoundationValue::Double(42.5)],
            )
            .unwrap()
            .as_object()
            .unwrap();
        assert_eq!(rt.nsnumber_double_value(num).unwrap(), 42.5);
    }

    #[test]
    fn format_string_specifiers() {
        let mut rt = FoundationRuntime::new();
        let name = rt.nsstring("calc");
        let rendered = rt
            .format_string(
                "%@=%d %.2f %g %%",
                &[
                    FoundationValue::Object(name),
                    FoundationValue::Int(42),
                    FoundationValue::Double(3.14159),
                    FoundationValue::Double(2.5),
                ],
            )
            .unwrap();
        assert_eq!(rendered, "calc=42 3.14 2.5 %");
        // doubleValue parses a leading number and stops at text.
        let mut rt = FoundationRuntime::new();
        let s = rt.nsstring("  -12.5abc");
        assert_eq!(rt.nsstring_double_value(s).unwrap(), -12.5);
        let t = rt.nsstring("no number here");
        assert_eq!(rt.nsstring_double_value(t).unwrap(), 0.0);
    }

    // --- Wave 1 dispatch tests ---

    fn obj(v: FoundationValue) -> ObjectId {
        match v {
            FoundationValue::Object(id) => id,
            other => panic!("expected object, got {other:?}"),
        }
    }

    fn int(v: FoundationValue) -> i64 {
        match v {
            FoundationValue::Int(n) => n,
            other => panic!("expected int, got {other:?}"),
        }
    }

    fn send(
        rt: &mut FoundationRuntime,
        class: &str,
        selector: &str,
        receiver: ObjectId,
        args: &[FoundationValue],
    ) -> FoundationValue {
        rt.send_message(class, selector, receiver, args)
            .unwrap_or_else(|e| panic!("{class} {selector}: {e}"))
    }

    fn send_class(
        rt: &mut FoundationRuntime,
        class: &str,
        selector: &str,
        args: &[FoundationValue],
    ) -> FoundationValue {
        rt.send_class_message(class, selector, args)
            .unwrap_or_else(|e| panic!("{class} {selector}: {e}"))
    }

    fn text(rt: &FoundationRuntime, id: ObjectId) -> String {
        rt.string_value(id).unwrap_or_default()
    }

    fn strval(rt: &FoundationRuntime, value: FoundationValue) -> String {
        match value {
            FoundationValue::String(s) => s,
            FoundationValue::Object(id) => text(rt, id),
            other => panic!("expected string value, got {other:?}"),
        }
    }

    #[test]
    fn wave1_nsstring_surface() {
        let mut rt = FoundationRuntime::new();
        let s = rt.nsstring("Hello, World");
        assert_eq!(int(send(&mut rt, "NSString", "length", s, &[])), 12);
        let upper = obj(send(&mut rt, "NSString", "uppercaseString", s, &[]));
        assert_eq!(text(&rt, upper), "HELLO, WORLD");
        let world = rt.nsstring("World");
        let range = send(&mut rt, "NSString", "rangeOfString:", s, &[FoundationValue::Object(world)]);
        assert!(matches!(range, FoundationValue::Range { location: 7, length: 5 }));
        let comma = rt.nsstring(", ");
        let parts = obj(send(&mut rt, "NSString", "componentsSeparatedByString:", s, &[FoundationValue::Object(comma)]));
        assert_eq!(rt.bridge_array_items(parts).len(), 2);
        let there = rt.nsstring("There");
        let replaced = obj(send(
            &mut rt,
            "NSString",
            "stringByReplacingOccurrencesOfString:withString:",
            s,
            &[FoundationValue::Object(world), FoundationValue::Object(there)],
        ));
        assert_eq!(text(&rt, replaced), "Hello, There");
        let emoji = rt.nsstring("a\u{1F600}b");
        assert_eq!(int(send(&mut rt, "NSString", "length", emoji, &[])), 4);
        let path = rt.nsstring("/a/b/file.txt");
        let last = obj(send(&mut rt, "NSString", "lastPathComponent", path, &[]));
        assert_eq!(text(&rt, last), "file.txt");
        let no_ext = obj(send(&mut rt, "NSString", "stringByDeletingPathExtension", path, &[]));
        assert_eq!(text(&rt, no_ext), "/a/b/file");
        let data = obj(send(&mut rt, "NSString", "dataUsingEncoding:", s, &[FoundationValue::Int(4)]));
        assert_eq!(rt.data_value(data).unwrap(), b"Hello, World".to_vec());
        let hell = rt.nsstring("Hell");
        let prefix = send(&mut rt, "NSString", "hasPrefix:", s, &[FoundationValue::Object(hell)]);
        assert!(matches!(prefix, FoundationValue::Bool(true)));
    }

    #[test]
    fn wave1_class_cluster_constructors_keep_receiver_class() {
        let mut rt = FoundationRuntime::new();
        // [NSMutableString stringWithString:] must produce an
        // NSMutableString even though NSString defines the
        // method; the calculator's resultText depends on it.
        let zero = rt.nsstring("0");
        let mutable = obj(send_class(
            &mut rt,
            "NSMutableString",
            "stringWithString:",
            &[FoundationValue::Object(zero)],
        ));
        assert_eq!(rt.class_name_of(mutable).unwrap(), "NSMutableString");
        let seven = rt.nsstring("7");
        let _ = send(
            &mut rt,
            "NSMutableString",
            "appendString:",
            mutable,
            &[FoundationValue::Object(seven)],
        );
        assert_eq!(text(&rt, mutable), "07");
        // Instance dispatch walks from the receiver's actual
        // class: appendString: resolves even when the caller
        // names NSString.
        let eight = rt.nsstring("8");
        let _ = send(
            &mut rt,
            "NSString",
            "appendString:",
            mutable,
            &[FoundationValue::Object(eight)],
        );
        assert_eq!(text(&rt, mutable), "078");
        // [NSMutableArray arrayWithObject:] is mutable.
        let array = obj(send_class(
            &mut rt,
            "NSMutableArray",
            "arrayWithObject:",
            &[FoundationValue::Object(zero)],
        ));
        assert_eq!(rt.class_name_of(array).unwrap(), "NSMutableArray");
        let _ = send(
            &mut rt,
            "NSMutableArray",
            "addObject:",
            array,
            &[FoundationValue::Object(zero)],
        );
        assert_eq!(int(send(&mut rt, "NSArray", "count", array, &[])), 2);
    }

    #[test]
    fn wave1_format_selectors_format_expanded_args() {
        let mut rt = FoundationRuntime::new();
        // appendFormat: with expanded variadic values formats
        // them; appending the format string literally was the
        // calculator stage 7 defect ("0%d" reads back as "0").
        let zero = rt.nsstring("0");
        let mutable = obj(send_class(
            &mut rt,
            "NSMutableString",
            "stringWithString:",
            &[FoundationValue::Object(zero)],
        ));
        let fmt = rt.nsstring("%d");
        let _ = send(
            &mut rt,
            "NSMutableString",
            "appendFormat:",
            mutable,
            &[FoundationValue::Object(fmt), FoundationValue::Int(7)],
        );
        assert_eq!(text(&rt, mutable), "07");
        // A single argument is the bridge's pre-formatted
        // string and appends literally.
        let pct = rt.nsstring("100%");
        let _ = send(
            &mut rt,
            "NSMutableString",
            "appendFormat:",
            mutable,
            &[FoundationValue::Object(pct)],
        );
        assert_eq!(text(&rt, mutable), "07100%");
        // stringWithFormat: and stringByAppendingFormat: format
        // expanded values the same way.
        let pair_fmt = rt.nsstring("%@=%d");
        let key = rt.nsstring("n");
        let made = obj(send_class(
            &mut rt,
            "NSString",
            "stringWithFormat:",
            &[
                FoundationValue::Object(pair_fmt),
                FoundationValue::Object(key),
                FoundationValue::Int(42),
            ],
        ));
        assert_eq!(text(&rt, made), "n=42");
        let appended = obj(send(
            &mut rt,
            "NSString",
            "stringByAppendingFormat:",
            made,
            &[FoundationValue::Object(fmt), FoundationValue::Int(3)],
        ));
        assert_eq!(text(&rt, appended), "n=423");
    }

    #[test]
    fn wave1_nsnumber_and_decimal() {
        let mut rt = FoundationRuntime::new();
        let a = obj(send_class(&mut rt, "NSNumber", "numberWithDouble:", &[FoundationValue::Double(2.5)]));
        let b = obj(send_class(&mut rt, "NSNumber", "numberWithInt:", &[FoundationValue::Int(3)]));
        let cmp = send(&mut rt, "NSNumber", "compare:", a, &[FoundationValue::Object(b)]);
        assert_eq!(int(cmp), -1);
        let one_twenty = rt.nsstring("1.20");
        let d1 = obj(send_class(&mut rt, "NSDecimalNumber", "decimalNumberWithString:", &[FoundationValue::Object(one_twenty)]));
        let two_thirty = rt.nsstring("2.30");
        let d2 = obj(send_class(&mut rt, "NSDecimalNumber", "decimalNumberWithString:", &[FoundationValue::Object(two_thirty)]));
        let sum = obj(send(&mut rt, "NSDecimalNumber", "decimalNumberByAdding:", d1, &[FoundationValue::Object(d2)]));
        let sum_text = obj(send(&mut rt, "NSDecimalNumber", "stringValue", sum, &[]));
        assert_eq!(text(&rt, sum_text), "3.5");
        let zero = obj(send_class(&mut rt, "NSDecimalNumber", "zero", &[]));
        let divided = rt.send_message("NSDecimalNumber", "decimalNumberByDividingBy:", d1, &[FoundationValue::Object(zero)]);
        assert!(matches!(
            divided,
            Err(FoundationError::Cocoa { ref domain, .. }) if domain == "NSDecimalNumberDivideByZeroException"
        ));
    }

    #[test]
    fn wave1_decimal_scanning_locale_handler_accessors() {
        let mut rt = FoundationRuntime::new();
        let decimal = |rt: &mut FoundationRuntime, s: &str| {
            let text = rt.nsstring(s);
            obj(send_class(rt, "NSDecimalNumber", "decimalNumberWithString:", &[FoundationValue::Object(text)]))
        };
        let string_value = |rt: &mut FoundationRuntime, id: ObjectId| {
            let value = obj(send(rt, "NSDecimalNumber", "stringValue", id, &[]));
            text(rt, value)
        };
        // Scanning parse stops at junk; no digits is NaN.
        let scanned = decimal(&mut rt, "12abc");
        assert_eq!(string_value(&mut rt, scanned), "12");
        let invalid = decimal(&mut rt, "abc");
        assert_eq!(string_value(&mut rt, invalid), "NaN");
        // Locale separator through NSLocale.
        let german_id = rt.nsstring("de_DE");
        let german = obj(send_class(&mut rt, "NSLocale", "localeWithLocaleIdentifier:", &[FoundationValue::Object(german_id)]));
        let comma = rt.nsstring("1,5");
        let localized = obj(send_class(&mut rt, "NSDecimalNumber", "decimalNumberWithString:locale:", &[FoundationValue::Object(comma), FoundationValue::Object(german)]));
        assert_eq!(string_value(&mut rt, localized), "1.5");
        let described = obj(send(&mut rt, "NSDecimalNumber", "descriptionWithLocale:", localized, &[FoundationValue::Object(german)]));
        assert_eq!(text(&rt, described), "1,5");
        // Division keeps 38 significant digits.
        let one = obj(send_class(&mut rt, "NSDecimalNumber", "one", &[]));
        let three = decimal(&mut rt, "3");
        let third = obj(send(&mut rt, "NSDecimalNumber", "decimalNumberByDividingBy:", one, &[FoundationValue::Object(three)]));
        assert_eq!(string_value(&mut rt, third), format!("0.{}", "3".repeat(38)));
        // Stock handler is plain with NSDecimalNoScale;
        // bankers and negative scale round as declared.
        let stock = obj(send_class(&mut rt, "NSDecimalNumberHandler", "defaultDecimalNumberHandler", &[]));
        assert_eq!(int(send(&mut rt, "NSDecimalNumberHandler", "scale", stock, &[])), 32767);
        assert_eq!(int(send(&mut rt, "NSDecimalNumberHandler", "roundingMode", stock, &[])), 0);
        let bankers = obj(send_class(&mut rt, "NSDecimalNumberHandler", "decimalNumberHandlerWithRoundingMode:scale:raiseOnExactness:raiseOnOverflow:raiseOnUnderflow:raiseOnDivideByZero:", &[FoundationValue::Int(3), FoundationValue::Int(0), FoundationValue::Bool(false), FoundationValue::Bool(true), FoundationValue::Bool(true), FoundationValue::Bool(true)]));
        let two_half = decimal(&mut rt, "2.5");
        let rounded = obj(send(&mut rt, "NSDecimalNumber", "decimalNumberByRoundingAccordingToBehavior:", two_half, &[FoundationValue::Object(bankers)]));
        assert_eq!(string_value(&mut rt, rounded), "2");
        let hundreds = obj(send_class(&mut rt, "NSDecimalNumberHandler", "decimalNumberHandlerWithRoundingMode:scale:raiseOnExactness:raiseOnOverflow:raiseOnUnderflow:raiseOnDivideByZero:", &[FoundationValue::Int(0), FoundationValue::Int(-2), FoundationValue::Bool(false), FoundationValue::Bool(true), FoundationValue::Bool(true), FoundationValue::Bool(true)]));
        let big = decimal(&mut rt, "12350");
        let rounded = obj(send(&mut rt, "NSDecimalNumber", "decimalNumberByRoundingAccordingToBehavior:", big, &[FoundationValue::Object(hundreds)]));
        assert_eq!(string_value(&mut rt, rounded), "12400");
        // NSNumber factories/inits on the subclass, the
        // zero/one/NaN/max/min class values, and the old
        // locale-dictionary separator form.
        let made = obj(send_class(&mut rt, "NSDecimalNumber", "numberWithInt:", &[FoundationValue::Int(42)]));
        assert_eq!(string_value(&mut rt, made), "42");
        let alloc = decimal(&mut rt, "0");
        let inited = obj(send(&mut rt, "NSDecimalNumber", "initWithInt:", alloc, &[FoundationValue::Int(7)]));
        assert_eq!(string_value(&mut rt, inited), "7");
        let zero = obj(send_class(&mut rt, "NSDecimalNumber", "zero", &[]));
        assert_eq!(string_value(&mut rt, zero), "0");
        assert_eq!(string_value(&mut rt, one), "1");
        let nan = obj(send_class(&mut rt, "NSDecimalNumber", "notANumber", &[]));
        assert_eq!(string_value(&mut rt, nan), "NaN");
        assert_eq!(int(send(&mut rt, "NSDecimalNumber", "compare:", nan, &[FoundationValue::Object(one)])), 1);
        let maximum = obj(send_class(&mut rt, "NSDecimalNumber", "maximumDecimalNumber", &[]));
        let minimum = obj(send_class(&mut rt, "NSDecimalNumber", "minimumDecimalNumber", &[]));
        assert_eq!(int(send(&mut rt, "NSDecimalNumber", "compare:", maximum, &[FoundationValue::Object(minimum)])), 1);
        assert_eq!(int(send(&mut rt, "NSDecimalNumber", "compare:", minimum, &[FoundationValue::Object(zero)])), -1);
        let separator_key = rt.nsstring("NSLocaleDecimalSeparator");
        let separator_value = rt.nsstring(",");
        let locale_dict = rt.nsdictionary(&[(separator_key, separator_value)]).unwrap();
        let comma_two = rt.nsstring("2,5");
        let dict_localized = obj(send_class(&mut rt, "NSDecimalNumber", "decimalNumberWithString:locale:", &[FoundationValue::Object(comma_two), FoundationValue::Object(locale_dict)]));
        assert_eq!(string_value(&mut rt, dict_localized), "2.5");
        // boolValue is not int truncation; NSDecimal struct
        // is 20 bytes with the bitfield word at byte 1 and
        // mantissa limbs at byte 4.
        let tenth = decimal(&mut rt, "0.1");
        assert!(matches!(
            send(&mut rt, "NSDecimalNumber", "boolValue", tenth, &[]),
            FoundationValue::Bool(true)
        ));
        assert!(matches!(
            send(&mut rt, "NSDecimalNumber", "boolValue", nan, &[]),
            FoundationValue::Bool(true)
        ));
        let negative = decimal(&mut rt, "-1.25");
        match send(&mut rt, "NSDecimalNumber", "decimalValue", negative, &[]) {
            FoundationValue::StructBytes(bytes) => {
                assert_eq!(bytes.len(), 20);
                assert_eq!(bytes[0] as i8, -2);
                assert_eq!(bytes[1] & 0xf, 1);
                assert_ne!(bytes[1] & (1 << 4), 0);
                assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]), 125);
            }
            other => panic!("decimalValue: {other:?}"),
        }
        // Exact integer accessors past f64 precision.
        let exact = decimal(&mut rt, "9007199254740993");
        assert_eq!(int(send(&mut rt, "NSDecimalNumber", "longLongValue", exact, &[])), 9007199254740993);
        let negative = decimal(&mut rt, "-1.9");
        assert_eq!(int(send(&mut rt, "NSDecimalNumber", "intValue", negative, &[])), -1);
    }

    #[test]
    fn wave1_index_set_semantics() {
        let mut rt = FoundationRuntime::new();
        let range = |location: u64, length: u64| FoundationValue::Range { location, length };
        let set = obj(send_class(
            &mut rt,
            "NSMutableIndexSet",
            "indexSetWithIndexesInRange:",
            &[range(2, 3)],
        ));
        send(&mut rt, "NSMutableIndexSet", "addIndex:", set, &[FoundationValue::Int(7)]);
        send(&mut rt, "NSMutableIndexSet", "addIndex:", set, &[FoundationValue::Int(7)]);
        assert_eq!(int(send(&mut rt, "NSMutableIndexSet", "count", set, &[])), 4);
        assert_eq!(int(send(&mut rt, "NSMutableIndexSet", "firstIndex", set, &[])), 2);
        assert_eq!(int(send(&mut rt, "NSMutableIndexSet", "lastIndex", set, &[])), 7);
        assert_eq!(
            int(send(&mut rt, "NSMutableIndexSet", "indexLessThanIndex:", set, &[FoundationValue::Int(7)])),
            4
        );
        assert_eq!(
            int(send(&mut rt, "NSMutableIndexSet", "indexGreaterThanIndex:", set, &[FoundationValue::Int(7)])),
            i64::MAX
        );
        // Equal sets hash equal; description names the ranges.
        let same = obj(send_class(
            &mut rt,
            "NSIndexSet",
            "indexSetWithIndexesInRange:",
            &[range(2, 3)],
        ));
        let mutable_same = rt.copy_object(same, true).unwrap();
        send(&mut rt, "NSMutableIndexSet", "addIndex:", mutable_same, &[FoundationValue::Int(7)]);
        assert!(rt.objects_equal(set, mutable_same));
        assert_eq!(rt.object_hash(set), rt.object_hash(mutable_same));
        let description = rt.object_description(set);
        assert!(description.contains("number of indexes: 4 (in 2 ranges)"), "{description}");
        assert!(description.contains("indexes: (2-4 7)"), "{description}");
        // Negative shift removes indexes landing below the
        // starting index instead of clamping them to zero.
        let shifted = obj(send_class(
            &mut rt,
            "NSMutableIndexSet",
            "indexSetWithIndexesInRange:",
            &[range(5, 3)],
        ));
        send(
            &mut rt,
            "NSMutableIndexSet",
            "shiftIndexesStartingAtIndex:by:",
            shifted,
            &[FoundationValue::Int(5), FoundationValue::Int(-2)],
        );
        assert_eq!(int(send(&mut rt, "NSMutableIndexSet", "count", shifted, &[])), 1);
        assert_eq!(int(send(&mut rt, "NSMutableIndexSet", "firstIndex", shifted, &[])), 5);
        // A range ending at NSUIntegerMax does not wrap.
        assert_eq!(
            int(send(
                &mut rt,
                "NSMutableIndexSet",
                "countOfIndexesInRange:",
                set,
                &[range(0, u64::MAX)]
            )),
            4
        );
    }

    #[test]
    fn wave1_ordered_and_counted_set_semantics() {
        let mut rt = FoundationRuntime::new();
        let strings = |rt: &mut FoundationRuntime, values: &[&str]| {
            let ids: Vec<ObjectId> = values.iter().map(|v| rt.nsstring(v)).collect();
            rt.nsarray(&ids)
        };
        // Constructors dedupe, first occurrence wins.
        let array = strings(&mut rt, &["b", "a", "b", "c", "a"]);
        let set = obj(send_class(&mut rt, "NSOrderedSet", "orderedSetWithArray:", &[FoundationValue::Object(array)]));
        assert_eq!(int(send(&mut rt, "NSOrderedSet", "count", set, &[])), 3);
        let first = obj(send(&mut rt, "NSOrderedSet", "objectAtIndex:", set, &[FoundationValue::Int(0)]));
        assert_eq!(text(&rt, first), "b");
        let variadic_args: Vec<FoundationValue> = ["x", "y", "x"]
            .iter()
            .map(|v| FoundationValue::Object(rt.nsstring(v)))
            .collect();
        let variadic = obj(send_class(&mut rt, "NSOrderedSet", "orderedSetWithObjects:", &variadic_args));
        assert_eq!(int(send(&mut rt, "NSOrderedSet", "count", variadic, &[])), 2);
        // Equal ordered sets hash equal (count hash).
        let array = strings(&mut rt, &["b", "a", "c"]);
        let same = obj(send_class(&mut rt, "NSOrderedSet", "orderedSetWithArray:", &[FoundationValue::Object(array)]));
        assert!(rt.objects_equal(set, same));
        assert_eq!(rt.object_hash(set), rt.object_hash(same));
        // Mutable factories on the subclass stay mutable.
        let mutable = obj(send_class(&mut rt, "NSMutableOrderedSet", "orderedSetWithObjects:", &variadic_args));
        let zed = rt.nsstring("z");
        send(&mut rt, "NSMutableOrderedSet", "addObject:", mutable, &[FoundationValue::Object(zed)]);
        assert_eq!(int(send(&mut rt, "NSMutableOrderedSet", "count", mutable, &[])), 3);
        // Counted set: count is distinct, countForObject is
        // multiplicity, equality compares counts.
        let array = strings(&mut rt, &["a", "a", "b", "a", "c", "b"]);
        let counted = obj(send_class(&mut rt, "NSCountedSet", "setWithArray:", &[FoundationValue::Object(array)]));
        assert_eq!(int(send(&mut rt, "NSCountedSet", "count", counted, &[])), 3);
        let a = rt.nsstring("a");
        assert_eq!(int(send(&mut rt, "NSCountedSet", "countForObject:", counted, &[FoundationValue::Object(a)])), 3);
        let array = strings(&mut rt, &["c", "b", "b", "a", "a", "a"]);
        let counted_same = obj(send_class(&mut rt, "NSCountedSet", "setWithArray:", &[FoundationValue::Object(array)]));
        assert!(rt.objects_equal(counted, counted_same));
        assert_eq!(rt.object_hash(counted), rt.object_hash(counted_same));
        let array = strings(&mut rt, &["a", "b", "c"]);
        let counted_different = obj(send_class(&mut rt, "NSCountedSet", "setWithArray:", &[FoundationValue::Object(array)]));
        assert!(!rt.objects_equal(counted, counted_different));
        assert!(rt.object_description(counted).starts_with("{("));
    }

    #[test]
    fn wave1_collections_predicates() {
        let mut rt = FoundationRuntime::new();
        let n3 = rt.nsnumber_int(3);
        let n1 = rt.nsnumber_int(1);
        let n2 = rt.nsnumber_int(2);
        let numbers = rt.nsarray(&[n3, n1, n2]);
        let sorted = obj(send(&mut rt, "NSArray", "sortedArrayUsingSelector:", numbers, &[FoundationValue::String("compare:".to_string())]));
        let items = rt.bridge_array_items(sorted);
        assert_eq!(rt.nsnumber_int_value(items[0]).unwrap(), 1);
        assert_eq!(rt.nsnumber_int_value(items[2]).unwrap(), 3);
        let format = rt.nsstring("SELF > 1");
        let predicate = obj(send_class(&mut rt, "NSPredicate", "predicateWithFormat:", &[FoundationValue::Object(format)]));
        let filtered = obj(send(&mut rt, "NSArray", "filteredArrayUsingPredicate:", numbers, &[FoundationValue::Object(predicate)]));
        assert_eq!(rt.bridge_array_items(filtered).len(), 2);
        let v1 = rt.nsstring("v1");
        let k1 = rt.nsstring("k1");
        let v2 = rt.nsstring("v2");
        let k2 = rt.nsstring("k2");
        let dict = obj(send_class(
            &mut rt,
            "NSDictionary",
            "dictionaryWithObjectsAndKeys:",
            &[
                FoundationValue::Object(v1),
                FoundationValue::Object(k1),
                FoundationValue::Object(v2),
                FoundationValue::Object(k2),
            ],
        ));
        assert_eq!(int(send(&mut rt, "NSDictionary", "count", dict, &[])), 2);
        let value = obj(send(&mut rt, "NSDictionary", "objectForKey:", dict, &[FoundationValue::Object(k2)]));
        assert_eq!(text(&rt, value), "v2");
        let set = obj(send_class(&mut rt, "NSSet", "setWithArray:", &[FoundationValue::Object(numbers)]));
        assert_eq!(int(send(&mut rt, "NSSet", "count", set, &[])), 3);
        let two = rt.nsnumber_int(2);
        let contains = send(&mut rt, "NSSet", "containsObject:", set, &[FoundationValue::Object(two)]);
        assert!(matches!(contains, FoundationValue::Bool(true)));
    }

    #[test]
    fn wave1_data_json_plist() {
        let mut rt = FoundationRuntime::new();
        let data = rt.make_data(b"hello".to_vec());
        let b64 = obj(send(&mut rt, "NSData", "base64EncodedStringWithOptions:", data, &[FoundationValue::Int(0)]));
        assert_eq!(text(&rt, b64), "aGVsbG8=");
        let b64_text = rt.nsstring("aGVsbG8=");
        let decoded = rt.alloc_default("NSData").unwrap();
        let decoded = obj(send(
            &mut rt,
            "NSData",
            "initWithBase64EncodedString:options:",
            decoded,
            &[FoundationValue::Object(b64_text), FoundationValue::Int(0)],
        ));
        assert_eq!(rt.data_value(decoded).unwrap(), b"hello".to_vec());
        let json = rt.make_data(br#"{"name":"x","n":42,"list":[1,true,null]}"#.to_vec());
        let parsed = obj(send_class(
            &mut rt,
            "NSJSONSerialization",
            "JSONObjectWithData:options:error:",
            &[FoundationValue::Object(json), FoundationValue::Int(0), FoundationValue::GuestAddr(0)],
        ));
        let name_key = rt.nsstring("name");
        let name = obj(send(&mut rt, "NSDictionary", "objectForKey:", parsed, &[FoundationValue::Object(name_key)]));
        assert_eq!(text(&rt, name), "x");
        let written = obj(send_class(
            &mut rt,
            "NSJSONSerialization",
            "dataWithJSONObject:options:error:",
            &[FoundationValue::Object(parsed), FoundationValue::Int(2), FoundationValue::GuestAddr(0)],
        ));
        let written_text = String::from_utf8(rt.data_value(written).unwrap()).unwrap();
        assert!(written_text.contains("\"name\":\"x\"") || written_text.contains("\"name\": \"x\""));
        let date = rt.nsdate(0.0);
        let rejected = rt.send_class_message(
            "NSJSONSerialization",
            "dataWithJSONObject:options:error:",
            &[FoundationValue::Object(date), FoundationValue::Int(0), FoundationValue::GuestAddr(0)],
        );
        assert!(rejected.is_err());
        let n_key = rt.nsstring("n");
        let plist_name = rt.nsstring("x");
        let plist_n = rt.nsnumber_int(42);
        let plist_dict = obj(send_class(
            &mut rt,
            "NSDictionary",
            "dictionaryWithObjectsAndKeys:",
            &[
                FoundationValue::Object(plist_name),
                FoundationValue::Object(name_key),
                FoundationValue::Object(plist_n),
                FoundationValue::Object(n_key),
            ],
        ));
        let plist_data = obj(send_class(
            &mut rt,
            "NSPropertyListSerialization",
            "dataWithPropertyList:format:options:error:",
            &[FoundationValue::Object(plist_dict), FoundationValue::Int(200), FoundationValue::Int(0), FoundationValue::GuestAddr(0)],
        ));
        assert!(rt.data_value(plist_data).unwrap().starts_with(b"bplist00"));
        let round_trip = obj(send_class(
            &mut rt,
            "NSPropertyListSerialization",
            "propertyListWithData:options:format:error:",
            &[FoundationValue::Object(plist_data), FoundationValue::Int(0), FoundationValue::GuestAddr(0), FoundationValue::GuestAddr(0)],
        ));
        let n_key = rt.nsstring("n");
        let n = obj(send(&mut rt, "NSDictionary", "objectForKey:", round_trip, &[FoundationValue::Object(n_key)]));
        assert_eq!(rt.nsnumber_int_value(n).unwrap(), 42);
    }

    #[test]
    fn wave1_url_and_components() {
        let mut rt = FoundationRuntime::new();
        let url_text = rt.nsstring("https://example.com/a/b?x=1#frag");
        let url = obj(send_class(&mut rt, "NSURL", "URLWithString:", &[FoundationValue::Object(url_text)]));
        let host = send(&mut rt, "NSURL", "host", url, &[]);
        assert_eq!(strval(&rt, host), "example.com");
        let path = send(&mut rt, "NSURL", "path", url, &[]);
        assert_eq!(strval(&rt, path), "/a/b");
        let component = rt.nsstring("c.txt");
        let appended = obj(send(&mut rt, "NSURL", "URLByAppendingPathComponent:", url, &[FoundationValue::Object(component)]));
        let absolute = send(&mut rt, "NSURL", "absoluteString", appended, &[]);
        assert_eq!(strval(&rt, absolute), "https://example.com/a/b/c.txt?x=1#frag");
        let base_text = rt.nsstring("https://example.com/a/b/");
        let base = obj(send_class(&mut rt, "NSURL", "URLWithString:", &[FoundationValue::Object(base_text)]));
        let rel_text = rt.nsstring("../c");
        let relative = obj(send_class(
            &mut rt,
            "NSURL",
            "URLWithString:relativeToURL:",
            &[FoundationValue::Object(rel_text), FoundationValue::Object(base)],
        ));
        let resolved = obj(send(&mut rt, "NSURL", "absoluteURL", relative, &[]));
        let resolved_text = send(&mut rt, "NSURL", "absoluteString", resolved, &[]);
        assert_eq!(strval(&rt, resolved_text), "https://example.com/a/c");
        let components_text = rt.nsstring("https://example.com/p?a=1&b=2");
        let components = obj(send_class(&mut rt, "NSURLComponents", "componentsWithString:", &[FoundationValue::Object(components_text)]));
        let items = obj(send(&mut rt, "NSURLComponents", "queryItems", components, &[]));
        assert_eq!(rt.bridge_array_items(items).len(), 2);
    }

    #[test]
    fn wave1_url_components_percent_encoding() {
        let mut rt = FoundationRuntime::new();
        let get = |rt: &mut FoundationRuntime, id: ObjectId, sel: &str| {
            send(rt, "NSURLComponents", sel, id, &[])
        };
        let get_str = |rt: &mut FoundationRuntime, id: ObjectId, sel: &str| {
            let value = send(rt, "NSURLComponents", sel, id, &[]);
            strval(rt, value)
        };
        // Parse: decoded getters, encoded percentEncoded*
        // getters, exact string round-trip, plus stays plus.
        let src = rt.nsstring(
            "https://user:p%40ss@example.com:8443/a%20b/c?q=hello%20world&flag&empty=&plus=a+b#sec%20tion",
        );
        let c = obj(send_class(
            &mut rt,
            "NSURLComponents",
            "componentsWithString:",
            &[FoundationValue::Object(src)],
        ));
        assert_eq!(get_str(&mut rt, c, "scheme"), "https");
        assert_eq!(get_str(&mut rt, c, "user"), "user");
        assert_eq!(get_str(&mut rt, c, "password"), "p@ss");
        assert_eq!(get_str(&mut rt, c, "percentEncodedPassword"), "p%40ss");
        assert_eq!(get_str(&mut rt, c, "host"), "example.com");
        let port = obj(get(&mut rt, c, "port"));
        assert_eq!(rt.nsnumber_int_value(port).unwrap(), 8443);
        assert_eq!(get_str(&mut rt, c, "path"), "/a b/c");
        assert_eq!(get_str(&mut rt, c, "percentEncodedPath"), "/a%20b/c");
        assert_eq!(
            get_str(&mut rt, c, "query"),
            "q=hello world&flag&empty=&plus=a+b"
        );
        assert_eq!(
            get_str(&mut rt, c, "percentEncodedQuery"),
            "q=hello%20world&flag&empty=&plus=a+b"
        );
        assert_eq!(get_str(&mut rt, c, "fragment"), "sec tion");
        assert_eq!(get_str(&mut rt, c, "percentEncodedFragment"), "sec%20tion");
        assert_eq!(
            get_str(&mut rt, c, "string"),
            "https://user:p%40ss@example.com:8443/a%20b/c?q=hello%20world&flag&empty=&plus=a+b#sec%20tion"
        );
        let items = obj(get(&mut rt, c, "queryItems"));
        let ids = rt.bridge_array_items(items);
        assert_eq!(ids.len(), 4);
        let name0 = send(&mut rt, "NSURLQueryItem", "name", ids[0], &[]);
        assert_eq!(strval(&rt, name0), "q");
        let val0 = send(&mut rt, "NSURLQueryItem", "value", ids[0], &[]);
        assert_eq!(strval(&rt, val0), "hello world");
        assert!(matches!(
            send(&mut rt, "NSURLQueryItem", "value", ids[1], &[]),
            FoundationValue::Null
        ));
        let val2 = send(&mut rt, "NSURLQueryItem", "value", ids[2], &[]);
        assert_eq!(strval(&rt, val2), "");
        let val3 = send(&mut rt, "NSURLQueryItem", "value", ids[3], &[]);
        assert_eq!(strval(&rt, val3), "a+b");
        // percentEncodedQueryItems keeps the encoded forms.
        let enc_items = obj(get(&mut rt, c, "percentEncodedQueryItems"));
        let enc_ids = rt.bridge_array_items(enc_items);
        let enc_val = send(&mut rt, "NSURLQueryItem", "value", enc_ids[0], &[]);
        assert_eq!(strval(&rt, enc_val), "hello%20world");
        // Ranges into the encoded string.
        assert!(matches!(
            get(&mut rt, c, "rangeOfScheme"),
            FoundationValue::Range { location: 0, length: 5 }
        ));
        assert!(matches!(
            get(&mut rt, c, "rangeOfHost"),
            FoundationValue::Range { location: 20, length: 11 }
        ));
        // Equality/hash/description/copy by value.
        let src2 = rt.nsstring(
            "https://user:p%40ss@example.com:8443/a%20b/c?q=hello%20world&flag&empty=&plus=a+b#sec%20tion",
        );
        let c2 = obj(send_class(
            &mut rt,
            "NSURLComponents",
            "componentsWithString:",
            &[FoundationValue::Object(src2)],
        ));
        assert!(rt.objects_equal(c, c2));
        assert_eq!(rt.object_hash(c), rt.object_hash(c2));
        assert_eq!(
            rt.object_description(c),
            "https://user:p%40ss@example.com:8443/a%20b/c?q=hello%20world&flag&empty=&plus=a+b#sec%20tion"
        );
        let copied = rt.copy_object(c, false).unwrap();
        assert_ne!(copied, c);
        assert!(rt.objects_equal(c, copied));

        // Build from scratch: setters encode, queryItems
        // encode & and = but leave + alone.
        let built = rt.alloc_default("NSURLComponents").unwrap();
        for (sel, value) in [
            ("setScheme:", "HTTPS"),
            ("setHost:", "api.example.com"),
            ("setPath:", "/v1/search items"),
            ("setFragment:", "sec tion"),
        ] {
            let v = rt.nsstring(value);
            let _ = send(&mut rt, "NSURLComponents", sel, built, &[FoundationValue::Object(v)]);
        }
        assert_eq!(get_str(&mut rt, built, "scheme"), "https");
        let mk_item = |rt: &mut FoundationRuntime, name: &str, value: Option<&str>| {
            let n = rt.nsstring(name);
            let v = match value {
                Some(value) => FoundationValue::Object(rt.nsstring(value)),
                None => FoundationValue::Null,
            };
            obj(send_class(
                rt,
                "NSURLQueryItem",
                "queryItemWithName:value:",
                &[FoundationValue::Object(n), v],
            ))
        };
        let q1 = mk_item(&mut rt, "q", Some("a&b=c"));
        let q2 = mk_item(&mut rt, "page", Some("2"));
        let q3 = mk_item(&mut rt, "flag", None);
        let q4 = mk_item(&mut rt, "sym", Some("a+b"));
        let arr = rt.nsarray(&[q1, q2, q3, q4]);
        let _ = send(
            &mut rt,
            "NSURLComponents",
            "setQueryItems:",
            built,
            &[FoundationValue::Object(arr)],
        );
        assert_eq!(
            get_str(&mut rt, built, "string"),
            "https://api.example.com/v1/search%20items?q=a%26b%3Dc&page=2&flag&sym=a+b#sec%20tion"
        );
        assert_eq!(
            get_str(&mut rt, built, "query"),
            "q=a&b=c&page=2&flag&sym=a+b"
        );
        let url = obj(get(&mut rt, built, "URL"));
        let absolute = send(&mut rt, "NSURL", "absoluteString", url, &[]);
        assert_eq!(
            strval(&rt, absolute),
            "https://api.example.com/v1/search%20items?q=a%26b%3Dc&page=2&flag&sym=a+b#sec%20tion"
        );
        // Query item equality/hash/description.
        let q1b = mk_item(&mut rt, "q", Some("a&b=c"));
        assert!(rt.objects_equal(q1, q1b));
        assert_eq!(rt.object_hash(q1), rt.object_hash(q1b));
        assert_eq!(rt.object_description(q1), "q=a&b=c");
        assert_eq!(rt.object_description(q3), "flag");

        // setQuery encodes spaces; percentEncoded setters
        // decode without double-encoding.
        let q = rt.nsstring("a=hello world&b=2");
        let _ = send(&mut rt, "NSURLComponents", "setQuery:", built, &[FoundationValue::Object(q)]);
        assert_eq!(get_str(&mut rt, built, "percentEncodedQuery"), "a=hello%20world&b=2");
        let pq = rt.nsstring("q=a%26b");
        let _ = send(
            &mut rt,
            "NSURLComponents",
            "setPercentEncodedQuery:",
            built,
            &[FoundationValue::Object(pq)],
        );
        assert_eq!(get_str(&mut rt, built, "query"), "q=a&b");
        let items = obj(get(&mut rt, built, "queryItems"));
        assert_eq!(rt.bridge_array_items(items).len(), 1);

        // No query: query/queryItems nil. Empty items:
        // empty query string. Nil items: back to nil.
        let plain_src = rt.nsstring("https://example.com/p");
        let plain = obj(send_class(
            &mut rt,
            "NSURLComponents",
            "componentsWithString:",
            &[FoundationValue::Object(plain_src)],
        ));
        assert!(matches!(get(&mut rt, plain, "query"), FoundationValue::Null));
        assert!(matches!(get(&mut rt, plain, "queryItems"), FoundationValue::Null));
        assert!(matches!(
            get(&mut rt, plain, "percentEncodedQueryItems"),
            FoundationValue::Null
        ));
        assert!(matches!(get(&mut rt, plain, "port"), FoundationValue::Null));
        assert!(matches!(get(&mut rt, plain, "fragment"), FoundationValue::Null));
        let empty = rt.nsarray(&[]);
        let _ = send(
            &mut rt,
            "NSURLComponents",
            "setQueryItems:",
            plain,
            &[FoundationValue::Object(empty)],
        );
        assert_eq!(get_str(&mut rt, plain, "query"), "");
        assert_eq!(get_str(&mut rt, plain, "string"), "https://example.com/p?");
        let _ = send(
            &mut rt,
            "NSURLComponents",
            "setQueryItems:",
            plain,
            &[FoundationValue::Null],
        );
        assert!(matches!(get(&mut rt, plain, "query"), FoundationValue::Null));
        assert_eq!(get_str(&mut rt, plain, "string"), "https://example.com/p");

        // Invalid inputs and invalid component shapes.
        let bad = rt.nsstring("http://exa mple.com/");
        assert!(matches!(
            send_class(
                &mut rt,
                "NSURLComponents",
                "componentsWithString:",
                &[FoundationValue::Object(bad)]
            ),
            FoundationValue::Null
        ));
        let relpath = rt.alloc_default("NSURLComponents").unwrap();
        for (sel, value) in [("setScheme:", "https"), ("setHost:", "example.com"), ("setPath:", "relative")] {
            let v = rt.nsstring(value);
            let _ = send(&mut rt, "NSURLComponents", sel, relpath, &[FoundationValue::Object(v)]);
        }
        assert!(matches!(get(&mut rt, relpath, "string"), FoundationValue::Null));
        assert!(matches!(get(&mut rt, relpath, "URL"), FoundationValue::Null));
        let nohost = rt.alloc_default("NSURLComponents").unwrap();
        let scheme = rt.nsstring("https");
        let _ = send(&mut rt, "NSURLComponents", "setScheme:", nohost, &[FoundationValue::Object(scheme)]);
        let port_num = rt.nsnumber_int(8080);
        let _ = send(
            &mut rt,
            "NSURLComponents",
            "setPort:",
            nohost,
            &[FoundationValue::Object(port_num)],
        );
        assert!(matches!(get(&mut rt, nohost, "string"), FoundationValue::Null));

        // encodingInvalidCharacters encodes spaces instead
        // of failing; without it the same string is nil.
        let loose = rt.nsstring("https://example.com/a b?q=hello world");
        let loose_c = obj(send_class(
            &mut rt,
            "NSURLComponents",
            "componentsWithString:encodingInvalidCharacters:",
            &[FoundationValue::Object(loose), FoundationValue::Bool(true)],
        ));
        assert_eq!(get_str(&mut rt, loose_c, "path"), "/a b");
        assert_eq!(get_str(&mut rt, loose_c, "query"), "q=hello world");
        assert_eq!(
            get_str(&mut rt, loose_c, "string"),
            "https://example.com/a%20b?q=hello%20world"
        );
        assert_eq!(get_str(&mut rt, loose_c, "encodedHost"), "example.com");
        let loose2 = rt.nsstring("https://example.com/a b");
        assert!(matches!(
            send_class(
                &mut rt,
                "NSURLComponents",
                "componentsWithString:encodingInvalidCharacters:",
                &[FoundationValue::Object(loose2), FoundationValue::Bool(false)]
            ),
            FoundationValue::Null
        ));

        // IPv6 literal round-trips.
        let v6_src = rt.nsstring("http://[::1]:8080/p");
        let v6 = obj(send_class(
            &mut rt,
            "NSURLComponents",
            "componentsWithString:",
            &[FoundationValue::Object(v6_src)],
        ));
        assert_eq!(get_str(&mut rt, v6, "host"), "::1");
        assert_eq!(get_str(&mut rt, v6, "string"), "http://[::1]:8080/p");
    }

    #[test]
    fn wave1_keyed_archiving_round_trip() {
        let mut rt = FoundationRuntime::new();
        let one = rt.nsstring("one");
        let two = rt.nsnumber_int(2);
        let inner = rt.nsarray(&[one, two]);
        let date = rt.nsdate(1000.0);
        let list_key = rt.nsstring("list");
        let when_key = rt.nsstring("when");
        let name_key = rt.nsstring("name");
        let name_value = rt.nsstring("test");
        let dict = rt
            .nsdictionary(&[(list_key, inner), (when_key, date), (name_key, name_value)])
            .unwrap();
        let data = obj(send_class(&mut rt, "NSKeyedArchiver", "archivedDataWithRootObject:", &[FoundationValue::Object(dict)]));
        let bytes = rt.data_value(data).unwrap();
        assert!(bytes.starts_with(b"bplist00"));
        let restored = obj(send_class(&mut rt, "NSKeyedUnarchiver", "unarchiveObjectWithData:", &[FoundationValue::Object(data)]));
        let name = obj(send(&mut rt, "NSDictionary", "objectForKey:", restored, &[FoundationValue::Object(name_key)]));
        assert_eq!(text(&rt, name), "test");
        let list = obj(send(&mut rt, "NSDictionary", "objectForKey:", restored, &[FoundationValue::Object(list_key)]));
        assert_eq!(rt.bridge_array_items(list).len(), 2);
        let when = obj(send(&mut rt, "NSDictionary", "objectForKey:", restored, &[FoundationValue::Object(when_key)]));
        // Stored date seconds are since the 2001 reference
        // date; nsdate(1000) is unix 1000.
        assert_eq!(rt.date_value(when).unwrap(), 1000.0 - 978_307_200.0);
        assert_eq!(rt.nsdate_interval(when).unwrap(), 1000.0);
    }

    #[test]
    fn wave1_archiver_top_level_coder_fields_round_trip() {
        // Regression (gate-archive F:5@318): fields encoded at
        // the top level with no root object must land in $top
        // and decode back by key. They were folded into a
        // synthetic root dictionary whose archived-fields
        // override replaced NS.keys/NS.objects, so the archive
        // decoded as an empty dictionary and every key missed.
        let mut rt = FoundationRuntime::new();
        let mutable = rt.alloc(FoundationObject::MutableData(Vec::new()));
        let archiver = rt.alloc(FoundationObject::KeyedArchiver(
            crate::wave1::ArchiverState::default(),
        ));
        send(
            &mut rt,
            "NSKeyedArchiver",
            "initForWritingWithMutableData:",
            archiver,
            &[FoundationValue::Object(mutable)],
        );
        let name_key = rt.nsstring("name");
        let name_value = rt.nsstring("Spy");
        let count_key = rt.nsstring("count");
        let flag_key = rt.nsstring("flag");
        let ratio_key = rt.nsstring("ratio");
        send(
            &mut rt,
            "NSKeyedArchiver",
            "encodeObject:forKey:",
            archiver,
            &[
                FoundationValue::Object(name_value),
                FoundationValue::Object(name_key),
            ],
        );
        send(
            &mut rt,
            "NSKeyedArchiver",
            "encodeInteger:forKey:",
            archiver,
            &[FoundationValue::Int(7), FoundationValue::Object(count_key)],
        );
        send(
            &mut rt,
            "NSKeyedArchiver",
            "encodeBool:forKey:",
            archiver,
            &[FoundationValue::Bool(true), FoundationValue::Object(flag_key)],
        );
        send(
            &mut rt,
            "NSKeyedArchiver",
            "encodeDouble:forKey:",
            archiver,
            &[FoundationValue::Double(1.5), FoundationValue::Object(ratio_key)],
        );
        send(&mut rt, "NSKeyedArchiver", "finishEncoding", archiver, &[]);
        assert!(!rt.data_value(mutable).unwrap().is_empty());

        let unarchiver = rt.alloc(FoundationObject::KeyedUnarchiver(
            crate::wave1::UnarchiverState::default(),
        ));
        send(
            &mut rt,
            "NSKeyedUnarchiver",
            "initForReadingFromData:error:",
            unarchiver,
            &[FoundationValue::Object(mutable), FoundationValue::Null],
        );
        let contains = send(
            &mut rt,
            "NSKeyedUnarchiver",
            "containsValueForKey:",
            unarchiver,
            &[FoundationValue::Object(name_key)],
        );
        assert_eq!(contains, FoundationValue::Bool(true));
        let missing_key = rt.nsstring("missing");
        let contains = send(
            &mut rt,
            "NSKeyedUnarchiver",
            "containsValueForKey:",
            unarchiver,
            &[FoundationValue::Object(missing_key)],
        );
        assert_eq!(contains, FoundationValue::Bool(false));
        let name = obj(send(
            &mut rt,
            "NSKeyedUnarchiver",
            "decodeObjectForKey:",
            unarchiver,
            &[FoundationValue::Object(name_key)],
        ));
        assert_eq!(text(&rt, name), "Spy");
        let count = send(
            &mut rt,
            "NSKeyedUnarchiver",
            "decodeIntegerForKey:",
            unarchiver,
            &[FoundationValue::Object(count_key)],
        );
        assert_eq!(count, FoundationValue::Int(7));
        let flag = send(
            &mut rt,
            "NSKeyedUnarchiver",
            "decodeBoolForKey:",
            unarchiver,
            &[FoundationValue::Object(flag_key)],
        );
        assert_eq!(flag, FoundationValue::Bool(true));
        let ratio = send(
            &mut rt,
            "NSKeyedUnarchiver",
            "decodeDoubleForKey:",
            unarchiver,
            &[FoundationValue::Object(ratio_key)],
        );
        assert_eq!(ratio, FoundationValue::Double(1.5));
    }

    #[test]
    fn encode_candidates_treats_strings_as_leaves() {
        // Regression: encode_candidates walked the synthetic
        // NS.string field of every NSString, which allocates a
        // fresh string each call, so archiving any graph
        // containing a string looped forever (gate-archive).
        let mut rt = FoundationRuntime::new();
        let name_key = rt.nsstring("name");
        let name_value = rt.nsstring("Spy");
        let guest_key = rt.nsstring("guest");
        let guest = rt.external(0x1234, "GateGuestObject");
        let dict = rt
            .nsdictionary(&[(name_key, name_value), (guest_key, guest)])
            .unwrap();
        assert_eq!(rt.encode_candidates(dict), vec![guest]);
        // NSNull in a collection archives as UID 0 and must
        // read back as an element, not a dropped slot.
        let null = rt.nsnull();
        let shared = rt.nsarray(&[name_value, null]);
        let data = obj(send_class(
            &mut rt,
            "NSKeyedArchiver",
            "archivedDataWithRootObject:",
            &[FoundationValue::Object(shared)],
        ));
        let restored = obj(send_class(
            &mut rt,
            "NSKeyedUnarchiver",
            "unarchiveObjectWithData:",
            &[FoundationValue::Object(data)],
        ));
        let items = rt.bridge_array_items(restored);
        assert_eq!(items.len(), 2);
        assert_eq!(items[1], null);
    }

    #[test]
    fn archive_class_check_and_plist_mutability() {
        let mut rt = FoundationRuntime::new();
        let key = rt.nsstring("name");
        let value = rt.nsstring("Spy");
        let dict = rt.nsdictionary(&[(key, value)]).unwrap();
        let data = obj(send_class(
            &mut rt,
            "NSKeyedArchiver",
            "archivedDataWithRootObject:",
            &[FoundationValue::Object(dict)],
        ));
        // Wrong root class is a 4864 error, not the object.
        let array_class = rt.external(101, "NSArray");
        let wrong = rt.send_class_message(
            "NSKeyedUnarchiver",
            "unarchivedObjectOfClass:fromData:error:",
            &[
                FoundationValue::Object(array_class),
                FoundationValue::Object(data),
                FoundationValue::GuestAddr(0),
            ],
        );
        assert!(matches!(
            wrong,
            Err(FoundationError::Cocoa { code: 4864, .. })
        ));
        let dict_class = rt.external(102, "NSDictionary");
        let classes = rt.alloc(FoundationObject::Set(vec![array_class, dict_class]));
        let ok = obj(send_class(
            &mut rt,
            "NSKeyedUnarchiver",
            "unarchivedObjectOfClasses:fromData:error:",
            &[
                FoundationValue::Object(classes),
                FoundationValue::Object(data),
                FoundationValue::GuestAddr(0),
            ],
        ));
        assert_eq!(rt.class_name_of(ok).unwrap(), "NSDictionary");
        // No class-name substitution registered by default.
        let name = send_class(
            &mut rt,
            "NSKeyedArchiver",
            "classNameForClass:",
            &[FoundationValue::Object(dict_class)],
        );
        assert!(matches!(name, FoundationValue::Null));
        // Plist mutability options and invalid format.
        let plist = obj(send_class(
            &mut rt,
            "NSPropertyListSerialization",
            "dataWithPropertyList:format:options:error:",
            &[
                FoundationValue::Object(dict),
                FoundationValue::Int(200),
                FoundationValue::Int(0),
                FoundationValue::GuestAddr(0),
            ],
        ));
        let mutable = obj(send_class(
            &mut rt,
            "NSPropertyListSerialization",
            "propertyListWithData:options:format:error:",
            &[
                FoundationValue::Object(plist),
                FoundationValue::Int(2),
                FoundationValue::GuestAddr(0),
                FoundationValue::GuestAddr(0),
            ],
        ));
        assert_eq!(rt.class_name_of(mutable).unwrap(), "NSMutableDictionary");
        let leaf_key = rt.nsstring("name");
        let leaf = obj(send(
            &mut rt,
            "NSDictionary",
            "objectForKey:",
            mutable,
            &[FoundationValue::Object(leaf_key)],
        ));
        assert_eq!(rt.class_name_of(leaf).unwrap(), "NSMutableString");
        let invalid = rt.send_class_message(
            "NSPropertyListSerialization",
            "dataWithPropertyList:format:options:error:",
            &[
                FoundationValue::Object(dict),
                FoundationValue::Int(999),
                FoundationValue::Int(0),
                FoundationValue::GuestAddr(0),
            ],
        );
        assert!(matches!(
            invalid,
            Err(FoundationError::Cocoa { code: 3840, .. })
        ));
        let valid = send_class(
            &mut rt,
            "NSPropertyListSerialization",
            "propertyList:isValidForFormat:",
            &[FoundationValue::Object(dict), FoundationValue::Int(999)],
        );
        assert!(matches!(valid, FoundationValue::Bool(false)));
    }

    #[test]
    fn wave1_notifications_and_timers() {
        let mut rt = FoundationRuntime::new();
        let center = obj(send_class(&mut rt, "NSNotificationCenter", "defaultCenter", &[]));
        let note_name = rt.nsstring("TestNote");
        let token = send(
            &mut rt,
            "NSNotificationCenter",
            "addObserverForName:object:queue:usingBlock:",
            center,
            &[
                FoundationValue::Object(note_name),
                FoundationValue::Null,
                FoundationValue::Null,
                FoundationValue::GuestAddr(4242),
            ],
        );
        assert!(matches!(token, FoundationValue::Object(_)));
        let _ = send(
            &mut rt,
            "NSNotificationCenter",
            "postNotificationName:object:",
            center,
            &[FoundationValue::Object(note_name), FoundationValue::Null],
        );
        let pending = rt.take_pending_notifications();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].block, 4242);
        let _timer = obj(send_class(
            &mut rt,
            "NSTimer",
            "scheduledTimerWithTimeInterval:repeats:block:",
            &[FoundationValue::Double(5.0), FoundationValue::Bool(false), FoundationValue::GuestAddr(777)],
        ));
        let now = rt.now_reference();
        assert!(!rt.advance_run_loop(now + 1.0));
        assert!(rt.advance_run_loop(now + 10.0));
        let timers = rt.take_pending_timers();
        assert_eq!(timers.len(), 1);
        assert_eq!(timers[0].block, 777);
    }

    #[test]
    fn wave1_operations_and_undo() {
        let mut rt = FoundationRuntime::new();
        let queue = obj(send_class(&mut rt, "NSOperationQueue", "mainQueue", &[]));
        let _ = send(&mut rt, "NSOperationQueue", "addOperationWithBlock:", queue, &[FoundationValue::GuestAddr(99)]);
        let blocks = rt.take_pending_blocks();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].block, 99);
        let undo = rt.alloc_default("NSUndoManager").unwrap();
        let target = rt.nsmutable_string();
        let before = rt.nsstring("before");
        let _ = send(&mut rt, "NSMutableString", "setString:", target, &[FoundationValue::Object(before)]);
        let _ = send(
            &mut rt,
            "NSUndoManager",
            "registerUndoWithTarget:selector:object:",
            undo,
            &[
                FoundationValue::Object(target),
                FoundationValue::String("setString:".to_string()),
                FoundationValue::Object(before),
            ],
        );
        let after = rt.nsstring("after");
        let _ = send(&mut rt, "NSMutableString", "setString:", target, &[FoundationValue::Object(after)]);
        assert_eq!(text(&rt, target), "after");
        assert!(matches!(send(&mut rt, "NSUndoManager", "canUndo", undo, &[]), FoundationValue::Bool(true)));
        let _ = send(&mut rt, "NSUndoManager", "undo", undo, &[]);
        assert_eq!(text(&rt, target), "before");
        // setString: registers no inverse during undo, so
        // there is nothing to redo (real NSUndoManager
        // behavior for selector-registered actions).
        assert!(matches!(send(&mut rt, "NSUndoManager", "canRedo", undo, &[]), FoundationValue::Bool(false)));
        assert!(matches!(send(&mut rt, "NSUndoManager", "canUndo", undo, &[]), FoundationValue::Bool(false)));
    }

    #[test]
    fn operation_queue_priority_barrier_suspended_cancel_and_edges() {
        let mut rt = FoundationRuntime::new();
        let bool_of = |v: FoundationValue| match v {
            FoundationValue::Bool(b) => b,
            other => panic!("expected bool, got {other:?}"),
        };
        let int_of = |v: FoundationValue| match v {
            FoundationValue::Int(i) => i,
            other => panic!("expected int, got {other:?}"),
        };
        let block_op = |rt: &mut FoundationRuntime, addr: u64, priority: i64| {
            let op = obj(send_class(
                rt,
                "NSBlockOperation",
                "blockOperationWithBlock:",
                &[FoundationValue::GuestAddr(addr)],
            ));
            let _ = send(rt, "NSBlockOperation", "setQueuePriority:", op,
                &[FoundationValue::Int(priority)]);
            op
        };

        // Defaults and main/current queue shape.
        let queue = rt.alloc_default("NSOperationQueue").unwrap();
        assert_eq!(int_of(send(&mut rt, "NSOperationQueue",
            "maxConcurrentOperationCount", queue, &[])), -1);
        assert!(!bool_of(send(&mut rt, "NSOperationQueue", "suspended", queue, &[])));
        assert!(matches!(
            send_class(&mut rt, "NSOperationQueue", "currentQueue", &[]),
            FoundationValue::Null));
        let main = obj(send_class(&mut rt, "NSOperationQueue", "mainQueue", &[]));
        assert_eq!(int_of(send(&mut rt, "NSOperationQueue",
            "maxConcurrentOperationCount", main, &[])), 1);
        assert_eq!(main, obj(send_class(&mut rt, "NSOperationQueue", "mainQueue", &[])));

        // Suspended queue holds; priority orders the drain;
        // barrier waits for earlier, later waits for barrier.
        let _ = send(&mut rt, "NSOperationQueue", "setSuspended:", queue,
            &[FoundationValue::Bool(true)]);
        let low = block_op(&mut rt, 11, -8);
        let high = block_op(&mut rt, 12, 8);
        let normal = block_op(&mut rt, 13, 0);
        for op in [low, high, normal] {
            let _ = send(&mut rt, "NSOperationQueue", "addOperation:", queue,
                &[FoundationValue::Object(op)]);
        }
        // Duplicate add is ignored.
        let _ = send(&mut rt, "NSOperationQueue", "addOperation:", queue,
            &[FoundationValue::Object(low)]);
        let _ = send(&mut rt, "NSOperationQueue", "addBarrierBlock:", queue,
            &[FoundationValue::GuestAddr(14)]);
        let after = block_op(&mut rt, 15, 8);
        let _ = send(&mut rt, "NSOperationQueue", "addOperation:", queue,
            &[FoundationValue::Object(after)]);
        assert_eq!(int_of(send(&mut rt, "NSOperationQueue",
            "operationCount", queue, &[])), 5);
        assert!(rt.take_pending_blocks().is_empty());
        let _ = send(&mut rt, "NSOperationQueue", "setSuspended:", queue,
            &[FoundationValue::Bool(false)]);
        let order: Vec<u64> = rt.take_pending_blocks().iter().map(|b| b.block).collect();
        assert_eq!(order, vec![12, 13, 11, 14, 15]);
        assert_eq!(int_of(send(&mut rt, "NSOperationQueue",
            "operationCount", queue, &[])), 0);
        let ops = obj(send(&mut rt, "NSOperationQueue", "operations", queue, &[]));
        assert_eq!(int_of(send(&mut rt, "NSArray", "count", ops, &[])), 0);
        // currentQueue is the queue until the bridge finishes.
        assert_eq!(obj(send_class(&mut rt, "NSOperationQueue", "currentQueue", &[])), queue);
        rt.finish_current_operation_queue();
        assert!(matches!(
            send_class(&mut rt, "NSOperationQueue", "currentQueue", &[]),
            FoundationValue::Null));
        // Progress counted lifetime added/finished.
        let progress = obj(send(&mut rt, "NSOperationQueue", "progress", queue, &[]));
        assert_eq!(int_of(send(&mut rt, "NSProgress", "totalUnitCount", progress, &[])), 5);
        assert_eq!(int_of(send(&mut rt, "NSProgress", "completedUnitCount", progress, &[])), 5);
        // Cancel after finish does nothing.
        let _ = send(&mut rt, "NSBlockOperation", "cancel", high, &[]);
        assert!(!bool_of(send(&mut rt, "NSBlockOperation", "cancelled", high, &[])));
        assert!(bool_of(send(&mut rt, "NSBlockOperation", "finished", high, &[])));
        assert!(!bool_of(send(&mut rt, "NSBlockOperation", "ready", high, &[])));

        // Dependencies gate readiness; cancelled operations
        // finish without blocks but completion still runs.
        let queue2 = rt.alloc_default("NSOperationQueue").unwrap();
        let _ = send(&mut rt, "NSOperationQueue", "setQualityOfService:", queue2,
            &[FoundationValue::Int(25)]);
        let _ = send(&mut rt, "NSOperationQueue", "setSuspended:", queue2,
            &[FoundationValue::Bool(true)]);
        let dep = block_op(&mut rt, 21, 0);
        let dependent = block_op(&mut rt, 22, 8);
        let _ = send(&mut rt, "NSBlockOperation", "addDependency:", dependent,
            &[FoundationValue::Object(dep)]);
        let _ = send(&mut rt, "NSBlockOperation", "addDependency:", dependent,
            &[FoundationValue::Object(dependent)]);
        let deps = obj(send(&mut rt, "NSBlockOperation", "dependencies", dependent, &[]));
        assert_eq!(int_of(send(&mut rt, "NSArray", "count", deps, &[])), 1);
        assert!(!bool_of(send(&mut rt, "NSBlockOperation", "isReady", dependent, &[])));
        let cancelled = block_op(&mut rt, 23, 0);
        let _ = send(&mut rt, "NSBlockOperation", "setCompletionBlock:", cancelled,
            &[FoundationValue::GuestAddr(24)]);
        let _ = send(&mut rt, "NSBlockOperation", "cancel", cancelled, &[]);
        for op in [dependent, dep, cancelled] {
            let _ = send(&mut rt, "NSOperationQueue", "addOperation:", queue2,
                &[FoundationValue::Object(op)]);
        }
        // Queue QoS inherited by operations without their own.
        assert_eq!(int_of(send(&mut rt, "NSBlockOperation",
            "qualityOfService", dep, &[])), 25);
        let _ = send(&mut rt, "NSOperationQueue", "setSuspended:", queue2,
            &[FoundationValue::Bool(false)]);
        let order: Vec<u64> = rt.take_pending_blocks().iter().map(|b| b.block).collect();
        assert_eq!(order, vec![21, 22, 24]);
        assert!(bool_of(send(&mut rt, "NSBlockOperation", "isFinished", cancelled, &[])));
        rt.finish_current_operation_queue();

        // maxConcurrentOperationCount 0 holds; cancelAll on a
        // suspended queue leaves operations unfinished until
        // unsuspended, then they finish without blocks.
        let queue3 = rt.alloc_default("NSOperationQueue").unwrap();
        let _ = send(&mut rt, "NSOperationQueue", "setMaxConcurrentOperationCount:",
            queue3, &[FoundationValue::Int(0)]);
        let held = block_op(&mut rt, 31, 0);
        let _ = send(&mut rt, "NSOperationQueue", "addOperation:", queue3,
            &[FoundationValue::Object(held)]);
        assert!(!bool_of(send(&mut rt, "NSBlockOperation", "isFinished", held, &[])));
        let _ = send(&mut rt, "NSOperationQueue", "setMaxConcurrentOperationCount:",
            queue3, &[FoundationValue::Int(-1)]);
        assert!(bool_of(send(&mut rt, "NSBlockOperation", "isFinished", held, &[])));
        assert_eq!(rt.take_pending_blocks().len(), 1);
        rt.finish_current_operation_queue();

        // threadPriority clamps; blocks added after finish drop.
        let solo = block_op(&mut rt, 41, 0);
        let _ = send(&mut rt, "NSBlockOperation", "setThreadPriority:", solo,
            &[FoundationValue::Double(2.5)]);
        assert!(matches!(
            send(&mut rt, "NSBlockOperation", "threadPriority", solo, &[]),
            FoundationValue::Double(v) if v == 1.0));
        let _ = send(&mut rt, "NSBlockOperation", "start", solo, &[]);
        let _ = send(&mut rt, "NSBlockOperation", "addExecutionBlock:", solo,
            &[FoundationValue::GuestAddr(42)]);
        let blocks = obj(send(&mut rt, "NSBlockOperation", "executionBlocks", solo, &[]));
        assert_eq!(int_of(send(&mut rt, "NSArray", "count", blocks, &[])), 1);
        assert_eq!(rt.take_pending_blocks().len(), 1);
    }


    #[test]
    fn invocation_operation_target_invocation_result_and_edges() {
        let mut rt = FoundationRuntime::new();
        let bool_of = |v: FoundationValue| match v {
            FoundationValue::Bool(b) => b,
            other => panic!("expected bool, got {other:?}"),
        };
        let err_domain = |rt: &mut FoundationRuntime, op: ObjectId| {
            match rt.send_message("NSInvocationOperation", "result", op, &[]) {
                Err(FoundationError::Cocoa { domain, .. }) => domain,
                other => panic!("expected result exception, got {other:?}"),
            }
        };
        let mutable = |rt: &mut FoundationRuntime, s: &str| {
            let id = rt.alloc_default("NSMutableString").unwrap();
            let value = rt.nsstring(s);
            let _ = send(rt, "NSMutableString", "setString:", id,
                &[FoundationValue::Object(value)]);
            id
        };

        // initWithTarget:selector:object: result is nil
        // before the operation runs, then the return value.
        let target = mutable(&mut rt, "base");
        let suffix = rt.nsstring("-x");
        let op = rt.alloc_default("NSInvocationOperation").unwrap();
        let _ = send(&mut rt, "NSInvocationOperation",
            "initWithTarget:selector:object:", op, &[
                FoundationValue::Object(target),
                FoundationValue::String(
                    "stringByAppendingString:".to_string()),
                FoundationValue::Object(suffix),
            ]);
        assert!(matches!(
            send(&mut rt, "NSInvocationOperation", "result", op, &[]),
            FoundationValue::Null));
        let invocation = obj(send(&mut rt, "NSInvocationOperation",
            "invocation", op, &[]));
        assert!(bool_of(send(&mut rt, "NSInvocation",
            "argumentsRetained", invocation, &[])));
        assert!(bool_of(send(&mut rt, "NSInvocationOperation",
            "isReady", op, &[])));
        let queue = rt.alloc_default("NSOperationQueue").unwrap();
        let _ = send(&mut rt, "NSOperationQueue", "addOperation:", queue,
            &[FoundationValue::Object(op)]);
        assert!(bool_of(send(&mut rt, "NSInvocationOperation",
            "isFinished", op, &[])));
        let result = obj(send(&mut rt, "NSInvocationOperation",
            "result", op, &[]));
        assert_eq!(text(&rt, result), "base-x");
        rt.finish_current_operation_queue();

        // initWithInvocation: with a void signature runs
        // the method; -result raises the void exception.
        let void_target = mutable(&mut rt, "a");
        let types = rt.nsstring("v@:@");
        let signature = obj(send_class(&mut rt, "NSMethodSignature",
            "signatureWithObjCTypes:", &[FoundationValue::Object(types)]));
        let inv = obj(send_class(&mut rt, "NSInvocation",
            "invocationWithMethodSignature:",
            &[FoundationValue::Object(signature)]));
        let _ = send(&mut rt, "NSInvocation", "setTarget:", inv,
            &[FoundationValue::Object(void_target)]);
        let _ = send(&mut rt, "NSInvocation", "setSelector:", inv,
            &[FoundationValue::String("appendString:".to_string())]);
        let extra = rt.nsstring("b");
        rt.invocation_set_argument(inv, 2, extra.0.to_le_bytes().to_vec());
        let void_op = rt.alloc_default("NSInvocationOperation").unwrap();
        let _ = send(&mut rt, "NSInvocationOperation",
            "initWithInvocation:", void_op,
            &[FoundationValue::Object(inv)]);
        assert_eq!(obj(send(&mut rt, "NSInvocationOperation",
            "invocation", void_op, &[])), inv);
        let _ = send(&mut rt, "NSInvocationOperation", "start", void_op, &[]);
        assert_eq!(text(&rt, void_target), "ab");
        assert_eq!(err_domain(&mut rt, void_op),
            "NSInvocationOperationVoidResultException");

        // Cancelled operations never invoke; -result
        // raises the cancelled exception.
        let cancel_target = mutable(&mut rt, "keep");
        let cancel_op = rt.alloc_default("NSInvocationOperation").unwrap();
        let bang = rt.nsstring("!");
        let _ = send(&mut rt, "NSInvocationOperation",
            "initWithTarget:selector:object:", cancel_op, &[
                FoundationValue::Object(cancel_target),
                FoundationValue::String("appendString:".to_string()),
                FoundationValue::Object(bang),
            ]);
        let _ = send(&mut rt, "NSInvocationOperation", "cancel",
            cancel_op, &[]);
        let _ = send(&mut rt, "NSInvocationOperation", "start",
            cancel_op, &[]);
        assert_eq!(text(&rt, cancel_target), "keep");
        assert!(bool_of(send(&mut rt, "NSInvocationOperation",
            "isFinished", cancel_op, &[])));
        assert_eq!(err_domain(&mut rt, cancel_op),
            "NSInvocationOperationCancelledException");

        // -main invokes once; a later -start does not
        // invoke again.
        let main_target = mutable(&mut rt, "m");
        let main_op = rt.alloc_default("NSInvocationOperation").unwrap();
        let tail = rt.nsstring("n");
        let _ = send(&mut rt, "NSInvocationOperation",
            "initWithTarget:selector:object:", main_op, &[
                FoundationValue::Object(main_target),
                FoundationValue::String("appendString:".to_string()),
                FoundationValue::Object(tail),
            ]);
        let _ = send(&mut rt, "NSInvocationOperation", "main", main_op, &[]);
        let _ = send(&mut rt, "NSInvocationOperation", "start", main_op, &[]);
        assert_eq!(text(&rt, main_target), "mn");

        // Nil target and targetless invocations are
        // rejected at init.
        let bad = rt.alloc_default("NSInvocationOperation").unwrap();
        assert!(matches!(
            rt.send_message("NSInvocationOperation",
                "initWithTarget:selector:object:", bad, &[
                    FoundationValue::Null,
                    FoundationValue::String("appendString:".to_string()),
                    FoundationValue::Null,
                ]),
            Err(FoundationError::Cocoa { ref domain, .. })
                if domain == "NSInvalidArgumentException"));
        let empty_types = rt.nsstring("@@:@");
        let empty_sig = obj(send_class(&mut rt, "NSMethodSignature",
            "signatureWithObjCTypes:",
            &[FoundationValue::Object(empty_types)]));
        let empty_inv = obj(send_class(&mut rt, "NSInvocation",
            "invocationWithMethodSignature:",
            &[FoundationValue::Object(empty_sig)]));
        let bad2 = rt.alloc_default("NSInvocationOperation").unwrap();
        assert!(matches!(
            rt.send_message("NSInvocationOperation",
                "initWithInvocation:", bad2,
                &[FoundationValue::Object(empty_inv)]),
            Err(FoundationError::Cocoa { ref domain, .. })
                if domain == "NSInvalidArgumentException"));
    }

    #[test]
    fn progress_tree_implicit_discrete_cancel_and_user_info() {
        let mut rt = FoundationRuntime::new();
        let bool_of = |v: FoundationValue| match v {
            FoundationValue::Bool(b) => b,
            other => panic!("expected bool, got {other:?}"),
        };
        let frac = |rt: &mut FoundationRuntime, id: ObjectId| match send(
            rt, "NSProgress", "fractionCompleted", id, &[],
        ) {
            FoundationValue::Double(v) => v,
            other => panic!("expected double, got {other:?}"),
        };
        // Defaults: indeterminate, cancellable, not pausable.
        let fresh = rt.alloc_default("NSProgress").unwrap();
        assert!(bool_of(send(&mut rt, "NSProgress", "indeterminate", fresh, &[])));
        assert!(bool_of(send(&mut rt, "NSProgress", "cancellable", fresh, &[])));
        assert!(!bool_of(send(&mut rt, "NSProgress", "pausable", fresh, &[])));
        assert!(!bool_of(send(&mut rt, "NSProgress", "finished", fresh, &[])));

        // Implicit child rolls up; discrete does not attach.
        let parent = obj(send_class(&mut rt, "NSProgress",
            "discreteProgressWithTotalUnitCount:", &[FoundationValue::Int(100)]));
        let _ = send(&mut rt, "NSProgress", "becomeCurrentWithPendingUnitCount:",
            parent, &[FoundationValue::Int(40)]);
        let implicit = obj(send_class(&mut rt, "NSProgress",
            "progressWithTotalUnitCount:", &[FoundationValue::Int(10)]));
        let discrete = obj(send_class(&mut rt, "NSProgress",
            "discreteProgressWithTotalUnitCount:", &[FoundationValue::Int(10)]));
        let _ = send(&mut rt, "NSProgress", "resignCurrent", parent, &[]);
        let _ = send(&mut rt, "NSProgress", "setCompletedUnitCount:",
            implicit, &[FoundationValue::Int(5)]);
        let _ = send(&mut rt, "NSProgress", "setCompletedUnitCount:",
            discrete, &[FoundationValue::Int(10)]);
        assert!((frac(&mut rt, parent) - 0.2).abs() < 1e-9);

        // Explicit child; re-adding updates pending only.
        let explicit = obj(send_class(&mut rt, "NSProgress",
            "progressWithTotalUnitCount:parent:pendingUnitCount:",
            &[FoundationValue::Int(60), FoundationValue::Object(parent),
              FoundationValue::Int(60)]));
        let _ = send(&mut rt, "NSProgress", "setCompletedUnitCount:",
            explicit, &[FoundationValue::Int(30)]);
        let _ = send(&mut rt, "NSProgress", "addChild:withPendingUnitCount:",
            parent, &[FoundationValue::Object(explicit), FoundationValue::Int(60)]);
        assert!((frac(&mut rt, parent) - 0.5).abs() < 1e-9);
        let _ = send(&mut rt, "NSProgress", "setCompletedUnitCount:",
            implicit, &[FoundationValue::Int(10)]);
        let _ = send(&mut rt, "NSProgress", "setCompletedUnitCount:",
            explicit, &[FoundationValue::Int(60)]);
        assert!(bool_of(send(&mut rt, "NSProgress", "finished", parent, &[])));
        assert!(matches!(
            send(&mut rt, "NSProgress", "completedUnitCount", parent, &[]),
            FoundationValue::Int(100)));

        // Cancel/pause/resume propagate, handlers once.
        let root = obj(send_class(&mut rt, "NSProgress",
            "discreteProgressWithTotalUnitCount:", &[FoundationValue::Int(10)]));
        let child = obj(send_class(&mut rt, "NSProgress",
            "progressWithTotalUnitCount:parent:pendingUnitCount:",
            &[FoundationValue::Int(5), FoundationValue::Object(root),
              FoundationValue::Int(10)]));
        let _ = send(&mut rt, "NSProgress", "setCancellationHandler:",
            child, &[FoundationValue::GuestAddr(0x1234)]);
        let _ = send(&mut rt, "NSProgress", "cancel", root, &[]);
        assert!(bool_of(send(&mut rt, "NSProgress", "cancelled", child, &[])));
        assert_eq!(rt.take_pending_blocks().len(), 1);
        let _ = send(&mut rt, "NSProgress", "cancel", root, &[]);
        assert_eq!(rt.take_pending_blocks().len(), 0);
        let _ = send(&mut rt, "NSProgress", "pause", root, &[]);
        assert!(bool_of(send(&mut rt, "NSProgress", "paused", child, &[])));
        let _ = send(&mut rt, "NSProgress", "resume", root, &[]);
        assert!(!bool_of(send(&mut rt, "NSProgress", "paused", child, &[])));

        // Typed properties sync with userInfo keys both ways.
        let file = obj(send_class(&mut rt, "NSProgress",
            "discreteProgressWithTotalUnitCount:", &[FoundationValue::Int(100)]));
        let _ = send(&mut rt, "NSProgress", "setFileTotalCount:",
            file, &[FoundationValue::Int(8)]);
        let info = obj(send(&mut rt, "NSProgress", "userInfo", file, &[]));
        let key = rt.nsstring("NSProgressFileTotalCountKey");
        let value = obj(send(&mut rt, "NSDictionary", "objectForKey:",
            info, &[FoundationValue::Object(key)]));
        assert_eq!(rt.nsnumber_int_value(value).unwrap(), 8);
        let nine = rt.nsnumber_int(9);
        let key = rt.nsstring("NSProgressFileTotalCountKey");
        let _ = send(&mut rt, "NSProgress", "setUserInfoObject:forKey:",
            file, &[FoundationValue::Object(nine), FoundationValue::Object(key)]);
        assert!(matches!(
            send(&mut rt, "NSProgress", "fileTotalCount", file, &[]),
            FoundationValue::Int(9)));

        // performAsCurrent: current during block delivery,
        // resigned by finish_progress_performs.
        let performer = obj(send_class(&mut rt, "NSProgress",
            "discreteProgressWithTotalUnitCount:", &[FoundationValue::Int(10)]));
        let _ = send(&mut rt, "NSProgress",
            "performAsCurrentWithPendingUnitCount:usingBlock:",
            performer, &[FoundationValue::Int(10), FoundationValue::GuestAddr(0x5678)]);
        let current = obj(send_class(&mut rt, "NSProgress", "currentProgress", &[]));
        assert_eq!(current, performer);
        assert_eq!(rt.take_pending_blocks().len(), 1);
        rt.finish_progress_performs();
        assert!(matches!(
            send_class(&mut rt, "NSProgress", "currentProgress", &[]),
            FoundationValue::Null));
    }

    #[test]
    fn undo_manager_groups_handler_levels_and_edges() {
        let mut rt = FoundationRuntime::new();
        let manager = rt.alloc_default("NSUndoManager").unwrap();
        let doc = rt.nsmutable_string();
        let set = |rt: &mut FoundationRuntime, value: &str| {
            let old = rt.nsstring(&text(rt, doc));
            let _ = send(
                rt,
                "NSUndoManager",
                "registerUndoWithTarget:selector:object:",
                manager,
                &[
                    FoundationValue::Object(doc),
                    FoundationValue::String("setString:".to_string()),
                    FoundationValue::Object(old),
                ],
            );
            let new = rt.nsstring(value);
            let _ = send(rt, "NSMutableString", "setString:", doc, &[FoundationValue::Object(new)]);
        };
        let ask = |rt: &mut FoundationRuntime, selector: &str| {
            send(rt, "NSUndoManager", selector, manager, &[])
        };
        // Defaults: empty names, plain menu titles.
        let v = ask(&mut rt, "undoActionName"); assert_eq!(strval(&rt, v), "");
        let v = ask(&mut rt, "undoMenuItemTitle"); assert_eq!(strval(&rt, v), "Undo");
        assert!(matches!(ask(&mut rt, "undoRegistrationEnabled"), FoundationValue::Bool(true)));
        assert!(matches!(ask(&mut rt, "undoing"), FoundationValue::Bool(false)));
        // Nested groups fold into one undo step.
        let _ = ask(&mut rt, "beginUndoGrouping");
        set(&mut rt, "a");
        let _ = ask(&mut rt, "beginUndoGrouping");
        assert!(matches!(ask(&mut rt, "groupingLevel"), FoundationValue::Int(2)));
        set(&mut rt, "b");
        let name = rt.nsstring("Inner");
        let _ = send(&mut rt, "NSUndoManager", "setActionName:", manager, &[FoundationValue::Object(name)]);
        let _ = ask(&mut rt, "endUndoGrouping");
        set(&mut rt, "c");
        let _ = ask(&mut rt, "endUndoGrouping");
        let v = ask(&mut rt, "undoActionName"); assert_eq!(strval(&rt, v), "Inner");
        let _ = ask(&mut rt, "undo");
        assert_eq!(text(&rt, doc), "");
        // setString: registers no inverse, so no redo.
        assert!(matches!(ask(&mut rt, "canRedo"), FoundationValue::Bool(false)));
        // undoNestedGroup runs only the innermost group.
        let _ = ask(&mut rt, "beginUndoGrouping");
        set(&mut rt, "x");
        let _ = ask(&mut rt, "beginUndoGrouping");
        set(&mut rt, "y");
        let _ = ask(&mut rt, "undoNestedGroup");
        assert_eq!(text(&rt, doc), "x");
        assert!(matches!(ask(&mut rt, "groupingLevel"), FoundationValue::Int(1)));
        let _ = ask(&mut rt, "endUndoGrouping");
        let _ = ask(&mut rt, "undo");
        assert_eq!(text(&rt, doc), "");
        // Handler actions queue a pending block carrying
        // the target; the inverse registered while it is
        // in flight becomes the redo group on finish.
        let guest = rt.external_object(0xabc0, "GateDoc");
        let _ = send(
            &mut rt,
            "NSUndoManager",
            "registerUndoWithTarget:handler:",
            manager,
            &[FoundationValue::Object(guest), FoundationValue::GuestAddr(4242)],
        );
        let _ = ask(&mut rt, "undo");
        let blocks = rt.take_pending_blocks();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].block, 4242);
        assert_eq!(blocks[0].objects, vec![guest]);
        assert!(matches!(ask(&mut rt, "undoing"), FoundationValue::Bool(true)));
        set(&mut rt, "redo-me");
        rt.finish_pending_undos();
        assert!(matches!(ask(&mut rt, "undoing"), FoundationValue::Bool(false)));
        assert!(matches!(ask(&mut rt, "canRedo"), FoundationValue::Bool(true)));
        let _ = ask(&mut rt, "redo");
        assert_eq!(text(&rt, doc), "");
        // levelsOfUndo trims at registration and when set.
        let _ = send(&mut rt, "NSUndoManager", "setLevelsOfUndo:", manager, &[FoundationValue::Int(2)]);
        set(&mut rt, "1");
        set(&mut rt, "2");
        set(&mut rt, "3");
        let _ = ask(&mut rt, "undo");
        let _ = ask(&mut rt, "undo");
        assert_eq!(text(&rt, doc), "1");
        assert!(matches!(ask(&mut rt, "canUndo"), FoundationValue::Bool(false)));
        // Disabling nests.
        let _ = ask(&mut rt, "disableUndoRegistration");
        let _ = ask(&mut rt, "disableUndoRegistration");
        set(&mut rt, "off");
        let _ = ask(&mut rt, "enableUndoRegistration");
        assert!(matches!(ask(&mut rt, "isUndoRegistrationEnabled"), FoundationValue::Bool(false)));
        set(&mut rt, "still-off");
        assert!(matches!(ask(&mut rt, "canUndo"), FoundationValue::Bool(false)));
        let _ = ask(&mut rt, "enableUndoRegistration");
        set(&mut rt, "on");
        assert!(matches!(ask(&mut rt, "canUndo"), FoundationValue::Bool(true)));
        // Discardable on the open group, then removeAll.
        let _ = ask(&mut rt, "beginUndoGrouping");
        set(&mut rt, "gone");
        let _ = send(&mut rt, "NSUndoManager", "setActionIsDiscardable:", manager, &[FoundationValue::Bool(true)]);
        assert!(matches!(ask(&mut rt, "undoActionIsDiscardable"), FoundationValue::Bool(true)));
        let _ = ask(&mut rt, "removeAllActions");
        assert!(matches!(ask(&mut rt, "groupingLevel"), FoundationValue::Int(0)));
        assert!(matches!(ask(&mut rt, "canUndo"), FoundationValue::Bool(false)));
        assert!(matches!(ask(&mut rt, "undoActionIsDiscardable"), FoundationValue::Bool(false)));
    }

    #[test]
    fn wave1_file_manager_and_bundle() {
        let mut rt = FoundationRuntime::new();
        let root = std::env::temp_dir().join(format!("wave1-fm-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        rt.set_sandbox_root(root.clone());
        let manager = obj(send_class(&mut rt, "NSFileManager", "defaultManager", &[]));
        let dir = rt.nsstring("/docs");
        let created = send(
            &mut rt,
            "NSFileManager",
            "createDirectoryAtPath:withIntermediateDirectories:attributes:error:",
            manager,
            &[FoundationValue::Object(dir), FoundationValue::Bool(true), FoundationValue::Null, FoundationValue::GuestAddr(0)],
        );
        assert!(matches!(created, FoundationValue::Bool(true)));
        let file = rt.nsstring("/docs/a.txt");
        let contents = rt.make_data(b"abc".to_vec());
        let written = send(
            &mut rt,
            "NSFileManager",
            "createFileAtPath:contents:attributes:",
            manager,
            &[FoundationValue::Object(file), FoundationValue::Object(contents), FoundationValue::Null],
        );
        assert!(matches!(written, FoundationValue::Bool(true)));
        let listing = obj(send(
            &mut rt,
            "NSFileManager",
            "contentsOfDirectoryAtPath:error:",
            manager,
            &[FoundationValue::Object(dir), FoundationValue::GuestAddr(0)],
        ));
        let names = rt.bridge_array_items(listing);
        assert_eq!(names.len(), 1);
        assert_eq!(text(&rt, names[0]), "a.txt");
        let attrs = obj(send(
            &mut rt,
            "NSFileManager",
            "attributesOfItemAtPath:error:",
            manager,
            &[FoundationValue::Object(file), FoundationValue::GuestAddr(0)],
        ));
        let size_key = rt.nsstring("NSFileSize");
        let size = obj(send(&mut rt, "NSDictionary", "objectForKey:", attrs, &[FoundationValue::Object(size_key)]));
        assert_eq!(rt.nsnumber_int_value(size).unwrap(), 3);
        let removed = send(
            &mut rt,
            "NSFileManager",
            "removeItemAtPath:error:",
            manager,
            &[FoundationValue::Object(file), FoundationValue::GuestAddr(0)],
        );
        assert!(matches!(removed, FoundationValue::Bool(true)));
        let bundle = obj(send_class(&mut rt, "NSBundle", "mainBundle", &[]));
        let path = obj(send(&mut rt, "NSBundle", "bundlePath", bundle, &[]));
        assert!(text(&rt, path).starts_with('/'));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn file_manager_destination_and_missing_semantics() {
        let mut rt = FoundationRuntime::new();
        let root = std::env::temp_dir().join(format!("fm-semantics-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        rt.set_sandbox_root(root.clone());
        let manager = obj(send_class(&mut rt, "NSFileManager", "defaultManager", &[]));
        let call = |rt: &mut FoundationRuntime, selector: &str, args: &[FoundationValue]| {
            rt.send_message("NSFileManager", selector, manager, args)
        };
        let path = |rt: &mut FoundationRuntime, text: &str| {
            FoundationValue::Object(rt.nsstring(text))
        };
        // createFileAtPath: with a missing parent is NO and
        // creates nothing; it has no error out-parameter.
        let orphan = path(&mut rt, "/no-dir/f.txt");
        let data = FoundationValue::Object(rt.make_data(b"x".to_vec()));
        let created = call(
            &mut rt,
            "createFileAtPath:contents:attributes:",
            &[orphan, data, FoundationValue::Null],
        );
        assert!(matches!(created, Ok(FoundationValue::Bool(false))));
        assert!(!root.join("no-dir").exists());
        // A missing directory listing is 260, not empty.
        let missing = path(&mut rt, "/missing-dir");
        let listing = call(
            &mut rt,
            "contentsOfDirectoryAtPath:error:",
            &[missing, FoundationValue::GuestAddr(0)],
        );
        assert!(matches!(
            listing,
            Err(FoundationError::Cocoa { code: 260, .. })
        ));
        // Copy and move onto an existing destination are
        // 516 and leave both sides intact.
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("a.txt"), b"hello").unwrap();
        std::fs::write(root.join("b.txt"), b"keep").unwrap();
        for selector in ["copyItemAtPath:toPath:error:", "moveItemAtPath:toPath:error:"] {
            let src = path(&mut rt, "/a.txt");
            let dst = path(&mut rt, "/b.txt");
            let result = call(
                &mut rt,
                selector,
                &[src, dst, FoundationValue::GuestAddr(0)],
            );
            assert!(
                matches!(result, Err(FoundationError::Cocoa { code: 516, .. })),
                "{selector}: {result:?}"
            );
        }
        assert_eq!(std::fs::read(root.join("a.txt")).unwrap(), b"hello");
        assert_eq!(std::fs::read(root.join("b.txt")).unwrap(), b"keep");
        // A relative symlink round-trips its destination
        // text and reports its own type in attributes.
        let link = path(&mut rt, "/link.txt");
        let dest = path(&mut rt, "a.txt");
        let linked = call(
            &mut rt,
            "createSymbolicLinkAtPath:withDestinationPath:error:",
            &[link, dest, FoundationValue::GuestAddr(0)],
        );
        assert!(matches!(linked, Ok(FoundationValue::Bool(true))));
        assert_eq!(
            std::fs::read_link(root.join("link.txt")).unwrap(),
            std::path::PathBuf::from("a.txt")
        );
        let link = path(&mut rt, "/link.txt");
        let attrs = obj(call(
            &mut rt,
            "attributesOfItemAtPath:error:",
            &[link, FoundationValue::GuestAddr(0)],
        )
        .unwrap());
        let type_key = rt.nsstring("NSFileType");
        let file_type = obj(send(
            &mut rt,
            "NSDictionary",
            "objectForKey:",
            attrs,
            &[FoundationValue::Object(type_key)],
        ));
        assert_eq!(text(&rt, file_type), "NSFileTypeSymbolicLink");
        // subpathsAtPath: and enumeratorAtPath: on a missing
        // directory are nil, not empty collections.
        let missing = path(&mut rt, "/missing-dir");
        assert!(matches!(
            call(&mut rt, "subpathsAtPath:", &[missing]),
            Ok(FoundationValue::Null)
        ));
        let missing = path(&mut rt, "/missing-dir");
        assert!(matches!(
            call(&mut rt, "enumeratorAtPath:", &[missing]),
            Ok(FoundationValue::Null)
        ));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn dotdot_lookup_classifies_prefixes() {
        let mut rt = FoundationRuntime::new();
        let root = std::env::temp_dir().join(format!("dotdot-fm-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        rt.set_sandbox_root(root.clone());
        let manager = obj(send_class(&mut rt, "NSFileManager", "defaultManager", &[]));
        let make_dir = |rt: &mut FoundationRuntime, path: &str| {
            let p = rt.nsstring(path);
            send(
                rt,
                "NSFileManager",
                "createDirectoryAtPath:withIntermediateDirectories:attributes:error:",
                manager,
                &[
                    FoundationValue::Object(p),
                    FoundationValue::Bool(true),
                    FoundationValue::Null,
                    FoundationValue::GuestAddr(0),
                ],
            )
        };
        let make_file = |rt: &mut FoundationRuntime, path: &str, bytes: &[u8]| {
            let p = rt.nsstring(path);
            let data = rt.make_data(bytes.to_vec());
            send(
                rt,
                "NSFileManager",
                "createFileAtPath:contents:attributes:",
                manager,
                &[
                    FoundationValue::Object(p),
                    FoundationValue::Object(data),
                    FoundationValue::Null,
                ],
            )
        };
        let exists = |rt: &mut FoundationRuntime, path: &str| {
            let p = rt.nsstring(path);
            matches!(
                send(
                    rt,
                    "NSFileManager",
                    "fileExistsAtPath:",
                    manager,
                    &[FoundationValue::Object(p)]
                ),
                FoundationValue::Bool(true)
            )
        };
        let contents = |rt: &mut FoundationRuntime, path: &str| {
            let p = rt.nsstring(path);
            send(
                rt,
                "NSFileManager",
                "contentsAtPath:",
                manager,
                &[FoundationValue::Object(p)],
            )
        };
        assert!(matches!(
            make_dir(&mut rt, "/dir/sub"),
            FoundationValue::Bool(true)
        ));
        assert!(matches!(
            make_dir(&mut rt, "/other/dir"),
            FoundationValue::Bool(true)
        ));
        assert!(matches!(
            make_file(&mut rt, "/dir/file", b"DIRFILE"),
            FoundationValue::Bool(true)
        ));
        assert!(matches!(
            make_file(&mut rt, "/file", b"ROOTFILE"),
            FoundationValue::Bool(true)
        ));
        assert!(matches!(
            make_file(&mut rt, "/other/file", b"OTHER"),
            FoundationValue::Bool(true)
        ));
        let link = rt.nsstring("/link");
        let dest = rt.nsstring("/other/dir");
        let linked = send(
            &mut rt,
            "NSFileManager",
            "createSymbolicLinkAtPath:withDestinationPath:error:",
            manager,
            &[
                FoundationValue::Object(link),
                FoundationValue::Object(dest),
                FoundationValue::GuestAddr(0),
            ],
        );
        assert!(matches!(linked, FoundationValue::Bool(true)));
        // File and missing prefixes classify instead of
        // collapsing to the lexical parent.
        assert!(!exists(&mut rt, "/dir/file/.."));
        assert!(!exists(&mut rt, "/missing/../dir"));
        assert!(matches!(
            contents(&mut rt, "/missing/../dir/file"),
            FoundationValue::Null
        ));
        assert!(matches!(
            contents(&mut rt, "/file/../other/file"),
            FoundationValue::Null
        ));
        // Ordinary dot-dot and the symlink parent resolve.
        assert!(exists(&mut rt, "/dir/sub/../file"));
        assert!(exists(&mut rt, "/dir/."));
        assert!(exists(&mut rt, "/../file"));
        let other = obj(contents(&mut rt, "/link/../file"));
        assert_eq!(rt.data_value(other).unwrap(), b"OTHER".to_vec());
        // Creating under a file is an ENOTDIR error, and
        // attributes through a missing prefix are ENOENT.
        let bad_dir = rt.nsstring("/file/sub");
        let created = rt.send_message(
            "NSFileManager",
            "createDirectoryAtPath:withIntermediateDirectories:attributes:error:",
            manager,
            &[
                FoundationValue::Object(bad_dir),
                FoundationValue::Bool(true),
                FoundationValue::Null,
                FoundationValue::GuestAddr(0),
            ],
        );
        assert!(matches!(
            created,
            Err(FoundationError::Cocoa { code: 20, .. })
        ));
        let missing_attrs = rt.nsstring("/missing/../file");
        let attrs = rt.send_message(
            "NSFileManager",
            "attributesOfItemAtPath:error:",
            manager,
            &[
                FoundationValue::Object(missing_attrs),
                FoundationValue::GuestAddr(0),
            ],
        );
        assert!(matches!(attrs, Err(FoundationError::Cocoa { code: 2, .. })));
        // Escape attempts stay inside the sandbox root: a
        // symlink naming a host file outside the root reads
        // as missing, and `..` past the root clamps.
        let outside = std::env::temp_dir().join(format!("dotdot-fm-outside-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&outside);
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("secret"), b"SECRET").unwrap();
        std::os::unix::fs::symlink(outside.join("secret"), root.join("escape")).unwrap();
        assert!(!exists(&mut rt, "/escape"));
        assert!(matches!(contents(&mut rt, "/escape"), FoundationValue::Null));
        let clamped = obj(contents(&mut rt, "/../../../file"));
        assert_eq!(rt.data_value(clamped).unwrap(), b"ROOTFILE".to_vec());
        let _ = std::fs::remove_dir_all(&outside);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn wave1_calendar_timezone_locale() {
        let mut rt = FoundationRuntime::new();
        let calendar = obj(send_class(&mut rt, "NSCalendar", "currentCalendar", &[]));
        let components = rt.alloc_default("NSDateComponents").unwrap();
        for (selector, value) in [("setYear:", 2024), ("setMonth:", 1), ("setDay:", 15), ("setHour:", 12)] {
            let _ = send(&mut rt, "NSDateComponents", selector, components, &[FoundationValue::Int(value)]);
        }
        let date = obj(send(&mut rt, "NSCalendar", "dateFromComponents:", calendar, &[FoundationValue::Object(components)]));
        let back = obj(send(
            &mut rt,
            "NSCalendar",
            "components:fromDate:",
            calendar,
            &[FoundationValue::Int(4 | 8 | 16 | 32), FoundationValue::Object(date)],
        ));
        assert_eq!(int(send(&mut rt, "NSDateComponents", "year", back, &[])), 2024);
        assert_eq!(int(send(&mut rt, "NSDateComponents", "month", back, &[])), 1);
        assert_eq!(int(send(&mut rt, "NSDateComponents", "day", back, &[])), 15);
        assert_eq!(int(send(&mut rt, "NSDateComponents", "hour", back, &[])), 12);
        let zone_name = rt.nsstring("Asia/Kolkata");
        let zone = obj(send_class(&mut rt, "NSTimeZone", "timeZoneWithName:", &[FoundationValue::Object(zone_name)]));
        assert_eq!(int(send(&mut rt, "NSTimeZone", "secondsFromGMT", zone, &[])), 19800);
        let locale_id = rt.nsstring("en_US");
        let locale = obj(send_class(&mut rt, "NSLocale", "localeWithLocaleIdentifier:", &[FoundationValue::Object(locale_id)]));
        let language = obj(send(&mut rt, "NSLocale", "languageCode", locale, &[]));
        assert_eq!(text(&rt, language), "en");
        let country = obj(send(&mut rt, "NSLocale", "countryCode", locale, &[]));
        assert_eq!(text(&rt, country), "US");
    }

    #[test]
    fn wave1_calendar_dst_and_validity() {
        let mut rt = FoundationRuntime::new();
        let zone_name = rt.nsstring("America/New_York");
        let zone = obj(send_class(&mut rt, "NSTimeZone", "timeZoneWithName:", &[FoundationValue::Object(zone_name)]));
        let calendar = rt.alloc_default("NSCalendar").unwrap();
        let _ = send(&mut rt, "NSCalendar", "setTimeZone:", calendar, &[FoundationValue::Object(zone)]);
        let epoch = |rt: &mut FoundationRuntime, date: ObjectId| match send(rt, "NSDate", "timeIntervalSince1970", date, &[]) {
            FoundationValue::Double(v) => v,
            other => panic!("expected double, got {other:?}"),
        };
        let make_date = |rt: &mut FoundationRuntime, value: f64| {
            obj(send_class(rt, "NSDate", "dateWithTimeIntervalSince1970:", &[FoundationValue::Double(value)]))
        };
        // Day adds are wall-clock across DST: 2024-03-09
        // 12:00 EST + 1 day is 2024-03-10 12:00 EDT, 23h
        // later; fall back is a 25h day.
        let spring = make_date(&mut rt, 1_710_003_600.0);
        let spring_next = obj(send(&mut rt, "NSCalendar", "dateByAddingUnit:value:toDate:options:", calendar, &[FoundationValue::Int(16), FoundationValue::Int(1), FoundationValue::Object(spring), FoundationValue::Int(0)]));
        assert_eq!(epoch(&mut rt, spring_next), 1_710_086_400.0);
        let fall = make_date(&mut rt, 1_730_563_200.0);
        let fall_next = obj(send(&mut rt, "NSCalendar", "dateByAddingUnit:value:toDate:options:", calendar, &[FoundationValue::Int(16), FoundationValue::Int(1), FoundationValue::Object(fall), FoundationValue::Int(0)]));
        assert_eq!(epoch(&mut rt, fall_next), 1_730_653_200.0);
        // Setting the day keeps the rest of the instant.
        let utc_name = rt.nsstring("UTC");
        let utc_zone = obj(send_class(&mut rt, "NSTimeZone", "timeZoneWithName:", &[FoundationValue::Object(utc_name)]));
        let _ = send(&mut rt, "NSCalendar", "setTimeZone:", calendar, &[FoundationValue::Object(utc_zone)]);
        let date = make_date(&mut rt, 1_700_000_000.0);
        let first = obj(send(&mut rt, "NSCalendar", "dateBySettingUnit:value:ofDate:options:", calendar, &[FoundationValue::Int(16), FoundationValue::Int(1), FoundationValue::Object(date), FoundationValue::Int(0)]));
        assert_eq!(epoch(&mut rt, first), 1_700_000_000.0 - 13.0 * 86_400.0);
        // isValidDate rejects overflow shapes; date is nil
        // until a calendar is set on the components.
        for (year, month, day, hour, valid) in [
            (2023, 2, 29, 0, false),
            (2024, 2, 29, 0, true),
            (2023, 13, 1, 0, false),
            (2023, 4, 31, 0, false),
            (2023, 11, 14, 24, false),
        ] {
            let components = rt.alloc_default("NSDateComponents").unwrap();
            for (selector, value) in [("setYear:", year), ("setMonth:", month), ("setDay:", day), ("setHour:", hour)] {
                let _ = send(&mut rt, "NSDateComponents", selector, components, &[FoundationValue::Int(value)]);
            }
            assert!(matches!(send(&mut rt, "NSDateComponents", "date", components, &[]), FoundationValue::Null));
            let _ = send(&mut rt, "NSDateComponents", "setCalendar:", components, &[FoundationValue::Object(calendar)]);
            assert_eq!(
                send(&mut rt, "NSDateComponents", "isValidDate", components, &[]),
                FoundationValue::Bool(valid),
                "{year}-{month}-{day} {hour}"
            );
        }
    }

    #[test]
    fn guest_locale_follows_host_first_language() {
        let mut rt = FoundationRuntime::new();
        // Before injection: the old built-in defaults.
        let locale = obj(send_class(&mut rt, "NSLocale", "currentLocale", &[]));
        let id = obj(send(&mut rt, "NSLocale", "localeIdentifier", locale, &[]));
        assert_eq!(text(&rt, id), "en_US");

        // First language Hindi, host default English:
        // current/system/preferred follow the first entry.
        let settings = crate::host_locale::HostLocaleSettings {
            languages: vec!["hi-IN".to_string(), "en-US".to_string()],
            default_language: Some("en-US".to_string()),
            dark_mode: Some(true),
            font_scale: Some(1.3),
            ..Default::default()
        };
        let report = rt.apply_host_locale_settings(&settings);
        assert!(!report.written.is_empty() && report.refused.is_empty());
        for selector in ["currentLocale", "systemLocale", "autoupdatingCurrentLocale"] {
            let locale = obj(send_class(&mut rt, "NSLocale", selector, &[]));
            let id = obj(send(&mut rt, "NSLocale", "localeIdentifier", locale, &[]));
            assert_eq!(text(&rt, id), "hi_IN", "{selector}");
        }
        let languages = obj(send_class(&mut rt, "NSLocale", "preferredLanguages", &[]));
        let first = obj(send(
            &mut rt,
            "NSArray",
            "objectAtIndex:",
            languages,
            &[FoundationValue::Int(0)],
        ));
        assert_eq!(text(&rt, first), "hi-IN");
        assert_eq!(rt.guest_locale_prefs().dark_mode, Some(true));
        assert_eq!(
            rt.guest_locale_prefs().content_size_category.as_deref(),
            Some("UICTContentSizeCategoryXXXL")
        );

        // Unchanged host re-apply writes nothing.
        assert!(rt.apply_host_locale_settings(&settings).written.is_empty());
    }

    #[test]
    fn wave1_formatters() {
        let mut rt = FoundationRuntime::new();
        let formatter = rt.alloc_default("NSDateFormatter").unwrap();
        let format = rt.nsstring("yyyy-MM-dd HH:mm");
        let _ = send(&mut rt, "NSDateFormatter", "setDateFormat:", formatter, &[FoundationValue::Object(format)]);
        let date_text = rt.nsstring("2024-01-15 12:30");
        let date = obj(send(&mut rt, "NSDateFormatter", "dateFromString:", formatter, &[FoundationValue::Object(date_text)]));
        let rendered = obj(send(&mut rt, "NSDateFormatter", "stringFromDate:", formatter, &[FoundationValue::Object(date)]));
        assert_eq!(text(&rt, rendered), "2024-01-15 12:30");
        // Non-lenient: Feb 29 in a common year and Apr 31 fail
        // instead of rolling over; Feb 29 in a leap year parses.
        for invalid in ["2023-02-29 00:00", "2024-04-31 00:00", "2024-01-15 24:00"] {
            let bad = rt.nsstring(invalid);
            let parsed = send(&mut rt, "NSDateFormatter", "dateFromString:", formatter, &[FoundationValue::Object(bad)]);
            assert!(matches!(parsed, FoundationValue::Null), "{invalid}");
        }
        let leap = rt.nsstring("2024-02-29 00:00");
        let parsed = send(&mut rt, "NSDateFormatter", "dateFromString:", formatter, &[FoundationValue::Object(leap)]);
        assert!(matches!(parsed, FoundationValue::Object(_)));
        let number_formatter = rt.alloc_default("NSNumberFormatter").unwrap();
        let _ = send(&mut rt, "NSNumberFormatter", "setNumberStyle:", number_formatter, &[FoundationValue::Int(2)]);
        let amount = rt.nsnumber_double(1234.5);
        let money = obj(send(&mut rt, "NSNumberFormatter", "stringFromNumber:", number_formatter, &[FoundationValue::Object(amount)]));
        assert_eq!(text(&rt, money), "$1,234.50");
        let bytes = obj(send_class(
            &mut rt,
            "NSByteCountFormatter",
            "stringFromByteCount:countStyle:",
            &[FoundationValue::Int(1500), FoundationValue::Int(0)],
        ));
        assert_eq!(text(&rt, bytes), "1.5 KB");
        let a = rt.nsstring("a");
        let b = rt.nsstring("b");
        let c = rt.nsstring("c");
        let list = rt.nsarray(&[a, b, c]);
        let joined = obj(send_class(&mut rt, "NSListFormatter", "localizedStringByJoiningStrings:", &[FoundationValue::Object(list)]));
        assert_eq!(text(&rt, joined), "a, b, and c");
    }

    #[test]
    fn byte_count_formatter_styles_units_and_edges() {
        let mut rt = FoundationRuntime::new();
        let fmt = rt.alloc_default("NSByteCountFormatter").unwrap();
        let render = |rt: &mut FoundationRuntime, count: i64| {
            let v = send(
                rt,
                "NSByteCountFormatter",
                "stringFromByteCount:",
                fmt,
                &[FoundationValue::Int(count)],
            );
            text(rt, obj(v))
        };
        // Defaults: file style, UseDefault units, adaptive,
        // nonnumeric zero, unit and count included.
        assert_eq!(
            send(&mut rt, "NSByteCountFormatter", "countStyle", fmt, &[]),
            FoundationValue::Int(0)
        );
        assert_eq!(
            send(&mut rt, "NSByteCountFormatter", "allowedUnits", fmt, &[]),
            FoundationValue::Int(0)
        );
        assert_eq!(
            send(&mut rt, "NSByteCountFormatter", "adaptive", fmt, &[]),
            FoundationValue::Bool(true)
        );
        assert_eq!(render(&mut rt, 0), "Zero bytes");
        assert_eq!(render(&mut rt, 1), "1 byte");
        assert_eq!(render(&mut rt, 500), "500 bytes");
        assert_eq!(render(&mut rt, 1500), "1.5 KB");
        assert_eq!(render(&mut rt, 12345), "12.3 KB");
        assert_eq!(render(&mut rt, -12345), "-12.3 KB");
        assert_eq!(render(&mut rt, 1234567), "1.23 MB");
        // Rounding promotes instead of printing 1,000 KB.
        assert_eq!(render(&mut rt, 999499), "999 KB");
        assert_eq!(render(&mut rt, 999950), "1 MB");
        // Class one-shot per style: memory keeps KB labels
        // at 1024, binary switches to KiB labels.
        for (count, style, want) in [
            (1500, 0, "1.5 KB"),
            (1536, 1, "1.5 KB"),
            (1536, 3, "1.5 KiB"),
            (1048576, 3, "1 MiB"),
            (1048575, 3, "1 MiB"),
            (2500000, 2, "2.5 MB"),
        ] {
            let v = send_class(
                &mut rt,
                "NSByteCountFormatter",
                "stringFromByteCount:countStyle:",
                &[FoundationValue::Int(count), FoundationValue::Int(style)],
            );
            assert_eq!(text(&rt, obj(v)), want, "{count} style {style}");
        }
        // Allowed units cap scaling and group the count.
        let _ = send(
            &mut rt,
            "NSByteCountFormatter",
            "setAllowedUnits:",
            fmt,
            &[FoundationValue::Int(1 << 1)],
        );
        assert_eq!(render(&mut rt, 2000000), "2,000 KB");
        assert_eq!(render(&mut rt, 500), "0.5 KB");
        let _ = send(
            &mut rt,
            "NSByteCountFormatter",
            "setAllowedUnits:",
            fmt,
            &[FoundationValue::Int(1)],
        );
        assert_eq!(render(&mut rt, 1234567), "1,234,567 bytes");
        let _ = send(
            &mut rt,
            "NSByteCountFormatter",
            "setAllowedUnits:",
            fmt,
            &[FoundationValue::Int(0)],
        );
        // Actual byte count is grouped; zero pads keep the
        // adaptive fraction digits; nonnumeric off is numeric.
        let _ = send(
            &mut rt,
            "NSByteCountFormatter",
            "setIncludesActualByteCount:",
            fmt,
            &[FoundationValue::Bool(true)],
        );
        assert_eq!(render(&mut rt, 1500000), "1.5 MB (1,500,000 bytes)");
        let _ = send(
            &mut rt,
            "NSByteCountFormatter",
            "setIncludesActualByteCount:",
            fmt,
            &[FoundationValue::Bool(false)],
        );
        let _ = send(
            &mut rt,
            "NSByteCountFormatter",
            "setZeroPadsFractionDigits:",
            fmt,
            &[FoundationValue::Bool(true)],
        );
        assert_eq!(render(&mut rt, 1000000), "1.00 MB");
        let _ = send(
            &mut rt,
            "NSByteCountFormatter",
            "setZeroPadsFractionDigits:",
            fmt,
            &[FoundationValue::Bool(false)],
        );
        let _ = send(
            &mut rt,
            "NSByteCountFormatter",
            "setAllowsNonnumericFormatting:",
            fmt,
            &[FoundationValue::Bool(false)],
        );
        assert_eq!(render(&mut rt, 0), "0 bytes");
        // Count/unit inclusion switches.
        let _ = send(
            &mut rt,
            "NSByteCountFormatter",
            "setIncludesUnit:",
            fmt,
            &[FoundationValue::Bool(false)],
        );
        assert_eq!(render(&mut rt, 1500), "1.5");
        let _ = send(
            &mut rt,
            "NSByteCountFormatter",
            "setIncludesUnit:",
            fmt,
            &[FoundationValue::Bool(true)],
        );
        let _ = send(
            &mut rt,
            "NSByteCountFormatter",
            "setIncludesCount:",
            fmt,
            &[FoundationValue::Bool(false)],
        );
        assert_eq!(render(&mut rt, 1500), "KB");
        let _ = send(
            &mut rt,
            "NSByteCountFormatter",
            "setIncludesCount:",
            fmt,
            &[FoundationValue::Bool(true)],
        );
        // stringForObjectValue: number renders, nil and
        // non-number answer nil.
        let number = rt.nsnumber_double(1500.0);
        let v = send(
            &mut rt,
            "NSByteCountFormatter",
            "stringForObjectValue:",
            fmt,
            &[FoundationValue::Object(number)],
        );
        assert_eq!(text(&rt, obj(v)), "1.5 KB");
        let v = send(
            &mut rt,
            "NSByteCountFormatter",
            "stringForObjectValue:",
            fmt,
            &[FoundationValue::Null],
        );
        assert!(matches!(v, FoundationValue::Null));
        let word = rt.nsstring("1500");
        let v = send(
            &mut rt,
            "NSByteCountFormatter",
            "stringForObjectValue:",
            fmt,
            &[FoundationValue::Object(word)],
        );
        assert!(matches!(v, FoundationValue::Null));
        // Copy is distinct and independent.
        let copy = rt.copy_object(fmt, false).unwrap();
        assert_ne!(copy, fmt);
        let _ = send(
            &mut rt,
            "NSByteCountFormatter",
            "setCountStyle:",
            copy,
            &[FoundationValue::Int(3)],
        );
        assert_eq!(
            send(&mut rt, "NSByteCountFormatter", "countStyle", fmt, &[]),
            FoundationValue::Int(0)
        );
        // Parse-back accepts grouped and KiB forms, rejects
        // garbage.
        for (input, want) in [
            ("1.5 KB", true),
            ("1,234,567 bytes", true),
            ("1.5 KiB", true),
            ("Zero bytes", true),
            ("lots", false),
            ("1.5 XB", false),
        ] {
            let s = rt.nsstring(input);
            let v = send(
                &mut rt,
                "NSByteCountFormatter",
                "getObjectValue:forString:range:error:",
                fmt,
                &[
                    FoundationValue::Null,
                    FoundationValue::Object(s),
                    FoundationValue::Null,
                    FoundationValue::Null,
                ],
            );
            assert_eq!(v, FoundationValue::Bool(want), "{input}");
        }
    }

    #[test]
    fn date_interval_closed_bounds_aliases_and_edges() {
        let mut rt = FoundationRuntime::new();
        let date = |rt: &mut FoundationRuntime, seconds: f64| {
            rt.alloc(FoundationObject::Date(seconds))
        };
        let make = |rt: &mut FoundationRuntime, start: f64, duration: f64| {
            let interval = rt.alloc_default("NSDateInterval").unwrap();
            let s = date(rt, start);
            obj(send(
                rt,
                "NSDateInterval",
                "initWithStartDate:duration:",
                interval,
                &[FoundationValue::Object(s), FoundationValue::Double(duration)],
            ))
        };
        let a = make(&mut rt, 0.0, 3600.0);
        // Start/end/duration round-trip; end = start+duration.
        let start_id = obj(send(&mut rt, "NSDateInterval", "startDate", a, &[]));
        assert_eq!(rt.date_value(start_id).unwrap(), 0.0);
        let end_id = obj(send(&mut rt, "NSDateInterval", "endDate", a, &[]));
        assert_eq!(rt.date_value(end_id).unwrap(), 3600.0);
        assert_eq!(
            send(&mut rt, "NSDateInterval", "duration", a, &[]),
            FoundationValue::Double(3600.0)
        );
        // initWithStartDate:endDate: and the Swift aliases
        // build the same interval, not batch stubs.
        let b = rt.alloc_default("NSDateInterval").unwrap();
        let (s, e) = (date(&mut rt, 0.0), date(&mut rt, 3600.0));
        send(
            &mut rt,
            "NSDateInterval",
            "initWithStart:end:",
            b,
            &[FoundationValue::Object(s), FoundationValue::Object(e)],
        );
        assert!(rt.objects_equal(a, b));
        assert_eq!(rt.object_hash(a), rt.object_hash(b));
        for selector in ["isEqualToDateInterval:", "isEqualTo:", "isEqual:"] {
            assert_eq!(
                send(&mut rt, "NSDateInterval", selector, a, &[FoundationValue::Object(b)]),
                FoundationValue::Bool(true),
                "{selector}"
            );
        }
        // Closed bounds: both endpoints contained, outside not.
        for (seconds, want) in [(-1.0, false), (0.0, true), (1800.0, true), (3600.0, true), (3601.0, false)] {
            let d = date(&mut rt, seconds);
            for selector in ["containsDate:", "contains:"] {
                assert_eq!(
                    send(&mut rt, "NSDateInterval", selector, a, &[FoundationValue::Object(d)]),
                    FoundationValue::Bool(want),
                    "{selector} {seconds}"
                );
            }
        }
        // Overlap, touching, disjoint; intersection shapes.
        let overlap = make(&mut rt, 1800.0, 3600.0);
        let touching = make(&mut rt, 3600.0, 3600.0);
        let disjoint = make(&mut rt, 7201.0, 60.0);
        for (other, want) in [(overlap, true), (touching, true), (disjoint, false)] {
            for selector in ["intersectsDateInterval:", "intersects:"] {
                assert_eq!(
                    send(&mut rt, "NSDateInterval", selector, a, &[FoundationValue::Object(other)]),
                    FoundationValue::Bool(want),
                    "{selector}"
                );
            }
        }
        let cut = obj(send(
            &mut rt,
            "NSDateInterval",
            "intersectionWith:",
            a,
            &[FoundationValue::Object(overlap)],
        ));
        let cut_start = obj(send(&mut rt, "NSDateInterval", "startDate", cut, &[]));
        assert_eq!(rt.date_value(cut_start).unwrap(), 1800.0);
        assert_eq!(
            send(&mut rt, "NSDateInterval", "duration", cut, &[]),
            FoundationValue::Double(1800.0)
        );
        // Touching intersects in a zero-duration interval.
        let point = obj(send(
            &mut rt,
            "NSDateInterval",
            "intersectionWithDateInterval:",
            a,
            &[FoundationValue::Object(touching)],
        ));
        assert_eq!(
            send(&mut rt, "NSDateInterval", "duration", point, &[]),
            FoundationValue::Double(0.0)
        );
        assert!(matches!(
            send(&mut rt, "NSDateInterval", "intersectionWith:", a, &[FoundationValue::Object(disjoint)]),
            FoundationValue::Null
        ));
        // Zero duration contains only its instant.
        let zero = make(&mut rt, 100.0, 0.0);
        for (seconds, want) in [(99.0, false), (100.0, true), (101.0, false)] {
            let d = date(&mut rt, seconds);
            assert_eq!(
                send(&mut rt, "NSDateInterval", "containsDate:", zero, &[FoundationValue::Object(d)]),
                FoundationValue::Bool(want)
            );
        }
        // Compare: start first, then duration.
        let shorter = make(&mut rt, 0.0, 60.0);
        let later = make(&mut rt, 60.0, 60.0);
        assert_eq!(
            send(&mut rt, "NSDateInterval", "compare:", shorter, &[FoundationValue::Object(a)]),
            FoundationValue::Int(-1)
        );
        assert_eq!(
            send(&mut rt, "NSDateInterval", "compare:", a, &[FoundationValue::Object(shorter)]),
            FoundationValue::Int(1)
        );
        assert_eq!(
            send(&mut rt, "NSDateInterval", "compare:", a, &[FoundationValue::Object(b)]),
            FoundationValue::Int(0)
        );
        assert_eq!(
            send(&mut rt, "NSDateInterval", "compare:", later, &[FoundationValue::Object(a)]),
            FoundationValue::Int(1)
        );
        // Copy is distinct and equal; description names the
        // class, bounds and duration.
        let copy = rt.copy_object(a, false).unwrap();
        assert_ne!(copy, a);
        assert!(rt.objects_equal(copy, a));
        let described = rt.object_description(a);
        assert!(described.contains("NSDateInterval"), "{described}");
        assert!(described.contains("duration = 3600"), "{described}");
        // Default init: zero duration starting near now.
        let fresh = rt.alloc_default("NSDateInterval").unwrap();
        send(&mut rt, "NSDateInterval", "init", fresh, &[]);
        assert_eq!(
            send(&mut rt, "NSDateInterval", "duration", fresh, &[]),
            FoundationValue::Double(0.0)
        );
        let fresh_start = obj(send(&mut rt, "NSDateInterval", "startDate", fresh, &[]));
        let drift = (rt.date_value(fresh_start).unwrap() - rt.now_reference()).abs();
        assert!(drift < 60.0, "init start drift {drift}");
        // Nil answers: not equal, no intersect, no cut.
        for selector in ["isEqualToDateInterval:", "isEqual:", "intersects:", "intersectsDateInterval:"] {
            assert_eq!(
                send(&mut rt, "NSDateInterval", selector, a, &[FoundationValue::Null]),
                FoundationValue::Bool(false),
                "{selector} nil"
            );
        }
        assert!(matches!(
            send(&mut rt, "NSDateInterval", "intersectionWith:", a, &[FoundationValue::Null]),
            FoundationValue::Null
        ));
        // Negative duration, end before start, nil dates and
        // nil compare raise NSInvalidArgumentException.
        let bad = rt.alloc_default("NSDateInterval").unwrap();
        let s = date(&mut rt, 0.0);
        let err = rt
            .send_message(
                "NSDateInterval",
                "initWithStartDate:duration:",
                bad,
                &[FoundationValue::Object(s), FoundationValue::Double(-1.0)],
            )
            .unwrap_err();
        assert!(format!("{err}").contains("less than zero"), "{err}");
        let (s, e) = (date(&mut rt, 3600.0), date(&mut rt, 0.0));
        assert!(rt
            .send_message(
                "NSDateInterval",
                "initWithStartDate:endDate:",
                bad,
                &[FoundationValue::Object(s), FoundationValue::Object(e)],
            )
            .is_err());
        assert!(rt
            .send_message(
                "NSDateInterval",
                "initWithStartDate:duration:",
                bad,
                &[FoundationValue::Null, FoundationValue::Double(1.0)],
            )
            .is_err());
        assert!(rt
            .send_message("NSDateInterval", "containsDate:", a, &[FoundationValue::Null])
            .is_err());
        assert!(rt
            .send_message("NSDateInterval", "compare:", a, &[FoundationValue::Null])
            .is_err());
    }

    #[test]
    fn date_interval_formatter_styles_zone_template_and_edges() {
        let mut rt = FoundationRuntime::new();
        let fmt = rt.alloc_default("NSDateIntervalFormatter").unwrap();
        let class = "NSDateIntervalFormatter";
        // Apple default is medium date and medium time.
        assert_eq!(
            send(&mut rt, class, "dateStyle", fmt, &[]),
            FoundationValue::Int(2)
        );
        assert_eq!(
            send(&mut rt, class, "timeStyle", fmt, &[]),
            FoundationValue::Int(2)
        );
        let utc = rt.alloc(FoundationObject::TimeZone {
            name: "UTC".to_string(),
        });
        let _ = send(
            &mut rt,
            class,
            "setTimeZone:",
            fmt,
            &[FoundationValue::Object(utc)],
        );
        // Reference-date seconds: 0 is Jan 1, 2001 UTC.
        let range = |rt: &mut FoundationRuntime, from: f64, to: f64| {
            let a = rt.alloc(FoundationObject::Date(from));
            let b = rt.alloc(FoundationObject::Date(to));
            let v = send(
                rt,
                class,
                "stringFromDate:toDate:",
                fmt,
                &[FoundationValue::Object(a), FoundationValue::Object(b)],
            );
            text(rt, obj(v))
        };
        // Same day medium/medium states the date once.
        assert_eq!(
            range(&mut rt, 32_400.0, 36_000.0),
            "Jan 1, 2001, 9:00:00 AM \u{2013} 10:00:00 AM"
        );
        // Date-only elision: same month, same year, cross year.
        let _ = send(&mut rt, class, "setTimeStyle:", fmt, &[FoundationValue::Int(0)]);
        assert_eq!(range(&mut rt, 0.0, 172_800.0), "Jan 1 \u{2013} 3, 2001");
        assert_eq!(range(&mut rt, 0.0, 2_678_400.0), "Jan 1 \u{2013} Feb 1, 2001");
        assert_eq!(
            range(&mut rt, 0.0, 31_536_000.0),
            "Jan 1, 2001 \u{2013} Jan 1, 2002"
        );
        // Short keeps both numeric dates; long spells the month.
        let _ = send(&mut rt, class, "setDateStyle:", fmt, &[FoundationValue::Int(1)]);
        assert_eq!(range(&mut rt, 0.0, 172_800.0), "1/1/01 \u{2013} 1/3/01");
        let _ = send(&mut rt, class, "setDateStyle:", fmt, &[FoundationValue::Int(3)]);
        assert_eq!(range(&mut rt, 0.0, 172_800.0), "January 1 \u{2013} 3, 2001");
        // Time-only never invents a date; both none is empty.
        let _ = send(&mut rt, class, "setDateStyle:", fmt, &[FoundationValue::Int(0)]);
        let _ = send(&mut rt, class, "setTimeStyle:", fmt, &[FoundationValue::Int(1)]);
        assert_eq!(range(&mut rt, 32_400.0, 36_000.0), "9:00 AM \u{2013} 10:00 AM");
        let _ = send(&mut rt, class, "setTimeStyle:", fmt, &[FoundationValue::Int(0)]);
        assert_eq!(range(&mut rt, 0.0, 172_800.0), "");
        // The set zone shifts wall time and rolls the date.
        let kolkata = rt.alloc(FoundationObject::TimeZone {
            name: "Asia/Kolkata".to_string(),
        });
        let _ = send(
            &mut rt,
            class,
            "setTimeZone:",
            fmt,
            &[FoundationValue::Object(kolkata)],
        );
        let _ = send(&mut rt, class, "setTimeStyle:", fmt, &[FoundationValue::Int(1)]);
        assert_eq!(range(&mut rt, 0.0, 3_600.0), "5:30 AM \u{2013} 6:30 AM");
        let _ = send(&mut rt, class, "setDateStyle:", fmt, &[FoundationValue::Int(2)]);
        let _ = send(&mut rt, class, "setTimeStyle:", fmt, &[FoundationValue::Int(0)]);
        assert_eq!(range(&mut rt, 68_400.0, 72_000.0), "Jan 2, 2001");
        let _ = send(
            &mut rt,
            class,
            "setTimeZone:",
            fmt,
            &[FoundationValue::Object(utc)],
        );
        // A template wins over styles; nil restores them.
        let template = rt.nsstring("yyyy-MM-dd");
        let _ = send(
            &mut rt,
            class,
            "setDateTemplate:",
            fmt,
            &[FoundationValue::Object(template)],
        );
        assert_eq!(range(&mut rt, 0.0, 172_800.0), "2001-01-01 \u{2013} 2001-01-03");
        assert_eq!(range(&mut rt, 0.0, 0.0), "2001-01-01");
        let _ = send(
            &mut rt,
            class,
            "setDateTemplate:",
            fmt,
            &[FoundationValue::Null],
        );
        assert_eq!(range(&mut rt, 0.0, 172_800.0), "Jan 1 \u{2013} 3, 2001");
        // Interval and stringForObjectValue: agree; nil and
        // other classes answer nil.
        let interval = rt.alloc(FoundationObject::DateInterval {
            start: 0.0,
            duration: 172_800.0,
        });
        for selector in ["stringFromDateInterval:", "stringForObjectValue:"] {
            let v = send(
                &mut rt,
                class,
                selector,
                fmt,
                &[FoundationValue::Object(interval)],
            );
            assert_eq!(text(&rt, obj(v)), "Jan 1 \u{2013} 3, 2001", "{selector}");
            let v = send(&mut rt, class, selector, fmt, &[FoundationValue::Null]);
            assert!(matches!(v, FoundationValue::Null), "{selector}");
        }
        let word = rt.nsstring("Jan 1");
        let v = send(
            &mut rt,
            class,
            "stringForObjectValue:",
            fmt,
            &[FoundationValue::Object(word)],
        );
        assert!(matches!(v, FoundationValue::Null));
        let a = rt.alloc(FoundationObject::Date(0.0));
        let v = send(
            &mut rt,
            class,
            "stringFromDate:toDate:",
            fmt,
            &[FoundationValue::Object(a), FoundationValue::Null],
        );
        assert!(matches!(v, FoundationValue::Null));
        // Copy is distinct and independent.
        let copy = obj(send(&mut rt, class, "copy", fmt, &[]));
        assert_ne!(copy, fmt);
        let _ = send(&mut rt, class, "setDateStyle:", copy, &[FoundationValue::Int(1)]);
        assert_eq!(
            send(&mut rt, class, "dateStyle", fmt, &[]),
            FoundationValue::Int(2)
        );
    }

    #[test]
    fn relative_date_formatter_styles_interval_and_edges() {
        let mut rt = FoundationRuntime::new();
        let fmt = rt.alloc_default("NSRelativeDateTimeFormatter").unwrap();
        let class = "NSRelativeDateTimeFormatter";
        // Apple defaults are numeric style and full units.
        assert_eq!(
            send(&mut rt, class, "dateTimeStyle", fmt, &[]),
            FoundationValue::Int(0)
        );
        assert_eq!(
            send(&mut rt, class, "unitsStyle", fmt, &[]),
            FoundationValue::Int(0)
        );
        let relative = |rt: &mut FoundationRuntime, delta: f64| {
            let a = rt.alloc(FoundationObject::Date(delta));
            let b = rt.alloc(FoundationObject::Date(0.0));
            let v = send(
                rt,
                class,
                "localizedStringForDate:relativeToDate:",
                fmt,
                &[FoundationValue::Object(a), FoundationValue::Object(b)],
            );
            text(rt, obj(v))
        };
        // Past reads "ago", future "in", zero is future.
        assert_eq!(relative(&mut rt, -3_600.0), "1 hour ago");
        assert_eq!(relative(&mut rt, 7_200.0), "in 2 hours");
        assert_eq!(relative(&mut rt, 0.0), "in 0 seconds");
        assert_eq!(relative(&mut rt, -86_400.0), "1 day ago");
        assert_eq!(relative(&mut rt, 604_800.0), "in 1 week");
        assert_eq!(relative(&mut rt, -31_557_600.0), "1 year ago");
        // Rounding promotes at the cap.
        assert_eq!(relative(&mut rt, -59.6), "1 minute ago");
        assert_eq!(relative(&mut rt, 3_599.6), "in 1 hour");
        assert_eq!(relative(&mut rt, -86_399.0), "1 day ago");
        // Units styles reshape the same delta.
        let _ = send(&mut rt, class, "setUnitsStyle:", fmt, &[FoundationValue::Int(1)]);
        assert_eq!(relative(&mut rt, -172_800.0), "2d ago");
        let _ = send(&mut rt, class, "setUnitsStyle:", fmt, &[FoundationValue::Int(2)]);
        assert_eq!(relative(&mut rt, 7_200.0), "in 2 hr");
        let _ = send(&mut rt, class, "setUnitsStyle:", fmt, &[FoundationValue::Int(3)]);
        assert_eq!(relative(&mut rt, -7_200.0), "two hours ago");
        let _ = send(&mut rt, class, "setUnitsStyle:", fmt, &[FoundationValue::Int(0)]);
        // Named landmarks with numeric fallback.
        let _ = send(&mut rt, class, "setDateTimeStyle:", fmt, &[FoundationValue::Int(1)]);
        assert_eq!(relative(&mut rt, 0.0), "now");
        assert_eq!(relative(&mut rt, -86_400.0), "yesterday");
        assert_eq!(relative(&mut rt, 86_400.0), "tomorrow");
        assert_eq!(relative(&mut rt, -604_800.0), "last week");
        assert_eq!(relative(&mut rt, 604_800.0), "next week");
        assert_eq!(relative(&mut rt, -172_800.0), "2 days ago");
        let _ = send(&mut rt, class, "setDateTimeStyle:", fmt, &[FoundationValue::Int(0)]);
        // The time-interval form agrees with the date pair.
        for (interval, want) in [
            (-3_600.0, "1 hour ago"),
            (3_600.0, "in 1 hour"),
            (0.0, "in 0 seconds"),
        ] {
            let v = send(
                &mut rt,
                class,
                "localizedStringFromTimeInterval:",
                fmt,
                &[FoundationValue::Double(interval)],
            );
            assert_eq!(text(&rt, obj(v)), want, "{interval}");
        }
        // stringForObjectValue: date relative to now only;
        // nil and other classes answer nil. Nil dates too.
        let epoch = rt.alloc(FoundationObject::Date(0.0));
        let v = send(
            &mut rt,
            class,
            "stringForObjectValue:",
            fmt,
            &[FoundationValue::Object(epoch)],
        );
        assert!(text(&rt, obj(v)).ends_with("years ago"));
        let word = rt.nsstring("1 hour ago");
        for arg in [FoundationValue::Null, FoundationValue::Object(word)] {
            let v = send(&mut rt, class, "stringForObjectValue:", fmt, &[arg]);
            assert!(matches!(v, FoundationValue::Null));
        }
        let v = send(
            &mut rt,
            class,
            "localizedStringForDate:relativeToDate:",
            fmt,
            &[FoundationValue::Null, FoundationValue::Object(epoch)],
        );
        assert!(matches!(v, FoundationValue::Null));
        let v = send(
            &mut rt,
            class,
            "localizedStringFromDateComponents:",
            fmt,
            &[FoundationValue::Null],
        );
        assert!(matches!(v, FoundationValue::Null));
        // Copy is distinct and independent.
        let copy = obj(send(&mut rt, class, "copy", fmt, &[]));
        assert_ne!(copy, fmt);
        let _ = send(&mut rt, class, "setUnitsStyle:", copy, &[FoundationValue::Int(1)]);
        assert_eq!(
            send(&mut rt, class, "unitsStyle", fmt, &[]),
            FoundationValue::Int(0)
        );
    }

    #[test]
    fn list_formatter_join_item_formatter_locale_and_edges() {
        let mut rt = FoundationRuntime::new();
        let fmt = rt.alloc_default("NSListFormatter").unwrap();
        let class = "NSListFormatter";
        let list = |rt: &mut FoundationRuntime, items: &[&str]| {
            let ids: Vec<ObjectId> = items.iter().map(|s| rt.nsstring(s)).collect();
            rt.nsarray(&ids)
        };
        let join = |rt: &mut FoundationRuntime, items: &[&str]| {
            let array = list(rt, items);
            let v = send(
                rt,
                class,
                "stringFromItems:",
                fmt,
                &[FoundationValue::Object(array)],
            );
            text(rt, obj(v))
        };
        // English default: empty, one, pair, Oxford comma.
        assert_eq!(join(&mut rt, &[]), "");
        assert_eq!(join(&mut rt, &["a"]), "a");
        assert_eq!(join(&mut rt, &["a", "b"]), "a and b");
        assert_eq!(join(&mut rt, &["a", "b", "c"]), "a, b, and c");
        assert_eq!(join(&mut rt, &["a", "b", "c", "d"]), "a, b, c, and d");
        // No item formatter by default; locale defaults en_US.
        assert_eq!(
            send(&mut rt, class, "itemFormatter", fmt, &[]),
            FoundationValue::Null
        );
        let locale = obj(send(&mut rt, class, "locale", fmt, &[]));
        let ident = obj(send(&mut rt, "NSLocale", "localeIdentifier", locale, &[]));
        assert_eq!(text(&rt, ident), "en_US");
        // Class one-shot agrees; nil joins to empty.
        let array = list(&mut rt, &["a", "b", "c"]);
        let v = send_class(
            &mut rt,
            class,
            "localizedStringByJoiningStrings:",
            &[FoundationValue::Object(array)],
        );
        assert_eq!(text(&rt, obj(v)), "a, b, and c");
        let v = send_class(
            &mut rt,
            class,
            "localizedStringByJoiningStrings:",
            &[FoundationValue::Null],
        );
        assert_eq!(text(&rt, obj(v)), "");
        // Locale reshapes the conjunction and drops the
        // Oxford comma outside English.
        for (identifier, want) in [
            ("de_DE", "a, b und c"),
            ("fr_FR", "a, b et c"),
            ("es_ES", "a, b y c"),
            ("ja_JP", "a\u{3001}b\u{3001}c"),
        ] {
            let locale = rt.alloc(FoundationObject::Locale {
                identifier: identifier.to_string(),
            });
            let _ = send(
                &mut rt,
                class,
                "setLocale:",
                fmt,
                &[FoundationValue::Object(locale)],
            );
            assert_eq!(join(&mut rt, &["a", "b", "c"]), want, "{identifier}");
        }
        // Spanish y becomes e before an i sound.
        let locale = rt.alloc(FoundationObject::Locale {
            identifier: "es_ES".to_string(),
        });
        let _ = send(
            &mut rt,
            class,
            "setLocale:",
            fmt,
            &[FoundationValue::Object(locale)],
        );
        assert_eq!(join(&mut rt, &["padres", "hijos"]), "padres e hijos");
        let _ = send(&mut rt, class, "setLocale:", fmt, &[FoundationValue::Null]);
        assert_eq!(join(&mut rt, &["a", "b", "c"]), "a, b, and c");
        // itemFormatter formats each item through its
        // stringForObjectValue: (decimal grouping here);
        // an item it answers nil for falls back to its
        // description.
        let numbers = rt.alloc_default("NSNumberFormatter").unwrap();
        let _ = send(
            &mut rt,
            "NSNumberFormatter",
            "setNumberStyle:",
            numbers,
            &[FoundationValue::Int(1)],
        );
        let _ = send(
            &mut rt,
            class,
            "setItemFormatter:",
            fmt,
            &[FoundationValue::Object(numbers)],
        );
        assert_eq!(
            send(&mut rt, class, "itemFormatter", fmt, &[]),
            FoundationValue::Object(numbers)
        );
        let ids = [
            rt.nsnumber_int(1000),
            rt.nsnumber_int(2000),
            rt.nsnumber_int(3000),
        ];
        let array = rt.nsarray(&ids);
        let v = send(
            &mut rt,
            class,
            "stringFromItems:",
            fmt,
            &[FoundationValue::Object(array)],
        );
        assert_eq!(text(&rt, obj(v)), "1,000, 2,000, and 3,000");
        let mixed = [rt.nsnumber_int(1000), rt.nsstring("x")];
        let array = rt.nsarray(&mixed);
        let v = send(
            &mut rt,
            class,
            "stringFromItems:",
            fmt,
            &[FoundationValue::Object(array)],
        );
        assert_eq!(text(&rt, obj(v)), "1,000 and x");
        // stringForObjectValue: takes an array only; nil
        // and other classes answer nil, as does
        // stringFromItems: on nil.
        let array = list(&mut rt, &["a", "b"]);
        let _ = send(&mut rt, class, "setItemFormatter:", fmt, &[FoundationValue::Null]);
        let v = send(
            &mut rt,
            class,
            "stringForObjectValue:",
            fmt,
            &[FoundationValue::Object(array)],
        );
        assert_eq!(text(&rt, obj(v)), "a and b");
        for selector in ["stringForObjectValue:", "stringFromItems:"] {
            assert_eq!(
                send(&mut rt, class, selector, fmt, &[FoundationValue::Null]),
                FoundationValue::Null,
                "{selector} nil"
            );
            let word = rt.nsstring("a");
            assert_eq!(
                send(
                    &mut rt,
                    class,
                    selector,
                    fmt,
                    &[FoundationValue::Object(word)]
                ),
                FoundationValue::Null,
                "{selector} non-array"
            );
        }
        // Copy is distinct, keeps locale and item
        // formatter, and edits do not leak back.
        let _ = send(
            &mut rt,
            class,
            "setItemFormatter:",
            fmt,
            &[FoundationValue::Object(numbers)],
        );
        let copy = obj(send(&mut rt, class, "copy", fmt, &[]));
        assert_ne!(copy, fmt);
        assert_eq!(
            send(&mut rt, class, "itemFormatter", copy, &[]),
            FoundationValue::Object(numbers)
        );
        let german = rt.alloc(FoundationObject::Locale {
            identifier: "de_DE".to_string(),
        });
        let _ = send(
            &mut rt,
            class,
            "setLocale:",
            copy,
            &[FoundationValue::Object(german)],
        );
        let _ = send(
            &mut rt,
            class,
            "setItemFormatter:",
            copy,
            &[FoundationValue::Null],
        );
        assert_eq!(join(&mut rt, &["a", "b", "c"]), "a, b, and c");
        assert_eq!(
            send(&mut rt, class, "itemFormatter", fmt, &[]),
            FoundationValue::Object(numbers)
        );
    }

    #[test]
    fn person_name_formatter_styles_phonetic_locale_and_edges() {
        let mut rt = FoundationRuntime::new();
        let fmt = rt
            .alloc_default("NSPersonNameComponentsFormatter")
            .unwrap();
        let class = "NSPersonNameComponentsFormatter";
        let comp_class = "NSPersonNameComponents";
        let make = |rt: &mut FoundationRuntime| {
            let person = rt.alloc_default(comp_class).unwrap();
            for (selector, value) in [
                ("setNamePrefix:", "Dr."),
                ("setGivenName:", "John"),
                ("setMiddleName:", "Quincy"),
                ("setFamilyName:", "Public"),
                ("setNameSuffix:", "Jr."),
                ("setNickname:", "Johnny"),
            ] {
                let text = rt.nsstring(value);
                let _ = send(
                    rt,
                    comp_class,
                    selector,
                    person,
                    &[FoundationValue::Object(text)],
                );
            }
            person
        };
        let person = make(&mut rt);
        let format = |rt: &mut FoundationRuntime, style: i64| {
            let _ = send(rt, class, "setStyle:", fmt, &[FoundationValue::Int(style)]);
            let v = send(
                rt,
                class,
                "stringFromPersonNameComponents:",
                fmt,
                &[FoundationValue::Object(person)],
            );
            text(rt, obj(v))
        };
        // Defaults: style 0, not phonetic, en_US locale.
        assert_eq!(send(&mut rt, class, "style", fmt, &[]), FoundationValue::Int(0));
        assert_eq!(
            send(&mut rt, class, "isPhonetic", fmt, &[]),
            FoundationValue::Bool(false)
        );
        assert_eq!(
            send(&mut rt, class, "phonetic", fmt, &[]),
            FoundationValue::Bool(false)
        );
        let locale = obj(send(&mut rt, class, "locale", fmt, &[]));
        let ident = obj(send(&mut rt, "NSLocale", "localeIdentifier", locale, &[]));
        assert_eq!(text(&rt, ident), "en_US");
        // Styles: default/medium given family, short
        // nickname plus family initial, long with prefix,
        // quoted nickname and suffix, abbreviated initials.
        assert_eq!(format(&mut rt, 0), "John Public");
        assert_eq!(format(&mut rt, 2), "John Public");
        assert_eq!(format(&mut rt, 1), "Johnny P.");
        assert_eq!(
            format(&mut rt, 3),
            "Dr. John \"Johnny\" Quincy Public Jr."
        );
        assert_eq!(format(&mut rt, 4), "JQP");
        // Family-first locales reverse default/medium;
        // ja joins with no separator, ko with a space.
        let _ = send(&mut rt, class, "setStyle:", fmt, &[FoundationValue::Int(2)]);
        for (identifier, want) in [
            ("ja_JP", "PublicJohn"),
            ("ko_KR", "Public John"),
            ("de_DE", "John Public"),
        ] {
            let locale = rt.alloc(FoundationObject::Locale {
                identifier: identifier.to_string(),
            });
            let _ = send(
                &mut rt,
                class,
                "setLocale:",
                fmt,
                &[FoundationValue::Object(locale)],
            );
            let v = send(
                &mut rt,
                class,
                "stringFromPersonNameComponents:",
                fmt,
                &[FoundationValue::Object(person)],
            );
            assert_eq!(text(&rt, obj(v)), want, "{identifier}");
        }
        let _ = send(&mut rt, class, "setLocale:", fmt, &[FoundationValue::Null]);
        assert_eq!(format(&mut rt, 2), "John Public");
        // Phonetic formatting reads the phonetic
        // representation; without one it falls back.
        let phonetic = rt.alloc_default(comp_class).unwrap();
        for (selector, value) in [
            ("setGivenName:", "Jon"),
            ("setFamilyName:", "Publik"),
        ] {
            let text_id = rt.nsstring(value);
            let _ = send(
                &mut rt,
                comp_class,
                selector,
                phonetic,
                &[FoundationValue::Object(text_id)],
            );
        }
        let _ = send(
            &mut rt,
            comp_class,
            "setPhoneticRepresentation:",
            person,
            &[FoundationValue::Object(phonetic)],
        );
        let _ = send(
            &mut rt,
            class,
            "setPhonetic:",
            fmt,
            &[FoundationValue::Bool(true)],
        );
        assert_eq!(format(&mut rt, 2), "Jon Publik");
        // The class one-shot: style argument, phonetic
        // option bit 2, nil answers nil.
        let v = send_class(
            &mut rt,
            class,
            "localizedStringFromPersonNameComponents:style:options:",
            &[
                FoundationValue::Object(person),
                FoundationValue::Int(1),
                FoundationValue::Int(0),
            ],
        );
        assert_eq!(text(&rt, obj(v)), "Johnny P.");
        let v = send_class(
            &mut rt,
            class,
            "localizedStringFromPersonNameComponents:style:options:",
            &[
                FoundationValue::Object(person),
                FoundationValue::Int(2),
                FoundationValue::Int(2),
            ],
        );
        assert_eq!(text(&rt, obj(v)), "Jon Publik");
        assert_eq!(
            send_class(
                &mut rt,
                class,
                "localizedStringFromPersonNameComponents:style:options:",
                &[
                    FoundationValue::Null,
                    FoundationValue::Int(2),
                    FoundationValue::Int(0),
                ],
            ),
            FoundationValue::Null
        );
        let _ = send(
            &mut rt,
            class,
            "setPhonetic:",
            fmt,
            &[FoundationValue::Bool(false)],
        );
        // Annotated string carries the formatted text.
        let _ = send(&mut rt, class, "setStyle:", fmt, &[FoundationValue::Int(2)]);
        let annotated = obj(send(
            &mut rt,
            class,
            "annotatedStringFromPersonNameComponents:",
            fmt,
            &[FoundationValue::Object(person)],
        ));
        let inner = obj(send(
            &mut rt,
            "NSAttributedString",
            "string",
            annotated,
            &[],
        ));
        assert_eq!(text(&rt, inner), "John Public");
        assert_eq!(
            send(
                &mut rt,
                class,
                "annotatedStringFromPersonNameComponents:",
                fmt,
                &[FoundationValue::Null],
            ),
            FoundationValue::Null
        );
        // Parsing splits prefix, quoted nickname, middle,
        // family and suffix; empty and nil parse to nil.
        let source = rt.nsstring("Dr. John \"Johnny\" Quincy Public Jr.");
        let parsed = obj(send(
            &mut rt,
            class,
            "personNameComponentsFromString:",
            fmt,
            &[FoundationValue::Object(source)],
        ));
        for (selector, want) in [
            ("namePrefix", "Dr."),
            ("givenName", "John"),
            ("nickname", "Johnny"),
            ("middleName", "Quincy"),
            ("familyName", "Public"),
            ("nameSuffix", "Jr."),
        ] {
            let value = obj(send(&mut rt, comp_class, selector, parsed, &[]));
            assert_eq!(text(&rt, value), want, "{selector}");
        }
        let source = rt.nsstring("Madonna");
        let parsed = obj(send(
            &mut rt,
            class,
            "personNameComponentsFromString:",
            fmt,
            &[FoundationValue::Object(source)],
        ));
        let given = obj(send(&mut rt, comp_class, "givenName", parsed, &[]));
        assert_eq!(text(&rt, given), "Madonna");
        assert_eq!(
            send(&mut rt, comp_class, "familyName", parsed, &[]),
            FoundationValue::Null
        );
        for value in [FoundationValue::Null] {
            assert_eq!(
                send(&mut rt, class, "personNameComponentsFromString:", fmt, &[value]),
                FoundationValue::Null
            );
        }
        let empty = rt.nsstring("   ");
        assert_eq!(
            send(
                &mut rt,
                class,
                "personNameComponentsFromString:",
                fmt,
                &[FoundationValue::Object(empty)],
            ),
            FoundationValue::Null
        );
        // stringForObjectValue: takes components only;
        // nil and other classes answer nil, as does
        // stringFromPersonNameComponents: on nil.
        let v = send(
            &mut rt,
            class,
            "stringForObjectValue:",
            fmt,
            &[FoundationValue::Object(person)],
        );
        assert_eq!(text(&rt, obj(v)), "John Public");
        for selector in [
            "stringForObjectValue:",
            "stringFromPersonNameComponents:",
        ] {
            assert_eq!(
                send(&mut rt, class, selector, fmt, &[FoundationValue::Null]),
                FoundationValue::Null,
                "{selector} nil"
            );
            let word = rt.nsstring("John");
            assert_eq!(
                send(
                    &mut rt,
                    class,
                    selector,
                    fmt,
                    &[FoundationValue::Object(word)],
                ),
                FoundationValue::Null,
                "{selector} non-components"
            );
        }
        // Copy is distinct, keeps style and phonetic, and
        // edits do not leak back. Components copy too.
        let _ = send(&mut rt, class, "setStyle:", fmt, &[FoundationValue::Int(3)]);
        let copy = obj(send(&mut rt, class, "copy", fmt, &[]));
        assert_ne!(copy, fmt);
        assert_eq!(
            send(&mut rt, class, "style", copy, &[]),
            FoundationValue::Int(3)
        );
        let _ = send(&mut rt, class, "setStyle:", copy, &[FoundationValue::Int(1)]);
        assert_eq!(
            send(&mut rt, class, "style", fmt, &[]),
            FoundationValue::Int(3)
        );
        let person_copy = obj(send(&mut rt, comp_class, "copy", person, &[]));
        assert_ne!(person_copy, person);
        let changed = rt.nsstring("Jane");
        let _ = send(
            &mut rt,
            comp_class,
            "setGivenName:",
            person_copy,
            &[FoundationValue::Object(changed)],
        );
        let given = obj(send(&mut rt, comp_class, "givenName", person, &[]));
        assert_eq!(text(&rt, given), "John");
    }



    #[test]
    fn energy_formatter_units_food_styles_and_edges() {
        let mut rt = FoundationRuntime::new();
        let fmt = rt.alloc_default("NSEnergyFormatter").unwrap();
        let class = "NSEnergyFormatter";
        let joules = |rt: &mut FoundationRuntime, value: f64| {
            let v = send(
                rt,
                class,
                "stringFromJoules:",
                fmt,
                &[FoundationValue::Double(value)],
            );
            text(rt, obj(v))
        };
        // Defaults: medium unit style, not food energy.
        assert_eq!(
            send(&mut rt, class, "unitStyle", fmt, &[]),
            FoundationValue::Int(2)
        );
        assert_eq!(
            send(&mut rt, class, "isForFoodEnergyUse", fmt, &[]),
            FoundationValue::Bool(false)
        );
        assert_eq!(
            send(&mut rt, class, "forFoodEnergyUse", fmt, &[]),
            FoundationValue::Bool(false)
        );
        // Joules under a kilojoule, kilojoules at and above,
        // grouping and sign preserved.
        assert_eq!(joules(&mut rt, 0.0), "0 J");
        assert_eq!(joules(&mut rt, 500.0), "500 J");
        assert_eq!(joules(&mut rt, 999.0), "999 J");
        assert_eq!(joules(&mut rt, 1000.0), "1 kJ");
        assert_eq!(joules(&mut rt, 1500.0), "1.5 kJ");
        assert_eq!(joules(&mut rt, 8368.0), "8.37 kJ");
        assert_eq!(joules(&mut rt, -2500.0), "-2.5 kJ");
        assert_eq!(joules(&mut rt, 4_184_000.0), "4,184 kJ");
        // Value in a named unit converts through joules:
        // joule=0, kilojoule=1, calorie=2, kilocalorie=3.
        for (value, unit, want) in [
            (250.0, 0, "250 J"),
            (1.5, 1, "1.5 kJ"),
            (500.0, 2, "2.09 kJ"),
            (2.0, 3, "8.37 kJ"),
        ] {
            let v = send(
                &mut rt,
                class,
                "stringFromValue:unit:",
                fmt,
                &[FoundationValue::Double(value), FoundationValue::Int(unit)],
            );
            assert_eq!(text(&rt, obj(v)), want, "{value} unit {unit}");
        }
        // Long style reads words, singular at exactly one;
        // short style reads the symbol like medium.
        let _ = send(&mut rt, class, "setUnitStyle:", fmt, &[FoundationValue::Int(3)]);
        assert_eq!(joules(&mut rt, 1.0), "1 joule");
        assert_eq!(joules(&mut rt, 2.0), "2 joules");
        assert_eq!(joules(&mut rt, 1000.0), "1 kilojoule");
        assert_eq!(joules(&mut rt, 2000.0), "2 kilojoules");
        for (value, unit, want) in [
            (1.0, 2, "calorie"),
            (2.0, 2, "calories"),
            (1.0, 3, "kilocalorie"),
            (2.0, 3, "kilocalories"),
        ] {
            let v = send(
                &mut rt,
                class,
                "unitStringFromValue:unit:",
                fmt,
                &[FoundationValue::Double(value), FoundationValue::Int(unit)],
            );
            assert_eq!(text(&rt, obj(v)), want, "{value} unit {unit}");
        }
        let _ = send(&mut rt, class, "setUnitStyle:", fmt, &[FoundationValue::Int(1)]);
        assert_eq!(joules(&mut rt, 1500.0), "1.5 kJ");
        // Food energy always reads in Calories.
        let _ = send(&mut rt, class, "setUnitStyle:", fmt, &[FoundationValue::Int(2)]);
        let _ = send(
            &mut rt,
            class,
            "setForFoodEnergyUse:",
            fmt,
            &[FoundationValue::Bool(true)],
        );
        assert_eq!(
            send(&mut rt, class, "forFoodEnergyUse", fmt, &[]),
            FoundationValue::Bool(true)
        );
        assert_eq!(joules(&mut rt, 4184.0), "1 Cal");
        assert_eq!(joules(&mut rt, 8368.0), "2 Cal");
        assert_eq!(joules(&mut rt, 418.4), "0.1 Cal");
        assert_eq!(joules(&mut rt, 0.0), "0 Cal");
        let _ = send(&mut rt, class, "setUnitStyle:", fmt, &[FoundationValue::Int(3)]);
        assert_eq!(joules(&mut rt, 4184.0), "1 Calorie");
        assert_eq!(joules(&mut rt, 8368.0), "2 Calories");
        // unitStringFromJoules: names the picked unit; the
        // used-unit helper behind the out-pointer agrees.
        let _ = send(&mut rt, class, "setUnitStyle:", fmt, &[FoundationValue::Int(2)]);
        let v = send(
            &mut rt,
            class,
            "unitStringFromJoules:usedUnit:",
            fmt,
            &[FoundationValue::Double(4184.0), FoundationValue::GuestAddr(0)],
        );
        assert_eq!(text(&rt, obj(v)), "Cal");
        assert_eq!(rt.energy_formatter_used_unit(fmt, 4184.0), Some(3));
        let _ = send(
            &mut rt,
            class,
            "setForFoodEnergyUse:",
            fmt,
            &[FoundationValue::Bool(false)],
        );
        assert_eq!(rt.energy_formatter_used_unit(fmt, 500.0), Some(0));
        assert_eq!(rt.energy_formatter_used_unit(fmt, 1500.0), Some(1));
        // stringForObjectValue: takes an NSNumber of joules
        // only; nil and other classes answer nil.
        let number = rt.alloc(FoundationObject::Number(NumberValue::Double(1500.0)));
        let v = send(
            &mut rt,
            class,
            "stringForObjectValue:",
            fmt,
            &[FoundationValue::Object(number)],
        );
        assert_eq!(text(&rt, obj(v)), "1.5 kJ");
        assert_eq!(
            send(&mut rt, class, "stringForObjectValue:", fmt, &[FoundationValue::Null]),
            FoundationValue::Null
        );
        let word = rt.nsstring("1500");
        assert_eq!(
            send(
                &mut rt,
                class,
                "stringForObjectValue:",
                fmt,
                &[FoundationValue::Object(word)],
            ),
            FoundationValue::Null
        );
        // Parsing is unsupported.
        assert_eq!(
            send(
                &mut rt,
                class,
                "getObjectValue:forString:errorDescription:",
                fmt,
                &[
                    FoundationValue::GuestAddr(0),
                    FoundationValue::Object(word),
                    FoundationValue::GuestAddr(0),
                ],
            ),
            FoundationValue::Bool(false)
        );
        // The default number formatter is stable and edits
        // through the getter stick.
        let nf = obj(send(&mut rt, class, "numberFormatter", fmt, &[]));
        assert_eq!(obj(send(&mut rt, class, "numberFormatter", fmt, &[])), nf);
        let _ = send(
            &mut rt,
            "NSNumberFormatter",
            "setMaximumFractionDigits:",
            nf,
            &[FoundationValue::Int(0)],
        );
        assert_eq!(joules(&mut rt, 8368.0), "8 kJ");
        let _ = send(
            &mut rt,
            "NSNumberFormatter",
            "setMinimumFractionDigits:",
            nf,
            &[FoundationValue::Int(2)],
        );
        let _ = send(
            &mut rt,
            "NSNumberFormatter",
            "setMaximumFractionDigits:",
            nf,
            &[FoundationValue::Int(2)],
        );
        assert_eq!(joules(&mut rt, 1500.0), "1.50 kJ");
        // Copies are distinct, keep the number formatter,
        // and edits do not leak back.
        let copy = obj(send(&mut rt, class, "copy", fmt, &[]));
        assert_ne!(copy, fmt);
        assert_eq!(
            obj(send(&mut rt, class, "numberFormatter", copy, &[])),
            nf
        );
        let _ = send(
            &mut rt,
            class,
            "setForFoodEnergyUse:",
            copy,
            &[FoundationValue::Bool(true)],
        );
        assert_eq!(
            send(&mut rt, class, "isForFoodEnergyUse", fmt, &[]),
            FoundationValue::Bool(false)
        );
    }


    #[test]
    fn mass_formatter_units_person_styles_and_edges() {
        let mut rt = FoundationRuntime::new();
        let fmt = rt.alloc_default("NSMassFormatter").unwrap();
        let class = "NSMassFormatter";
        let kilograms = |rt: &mut FoundationRuntime, value: f64| {
            let v = send(
                rt,
                class,
                "stringFromKilograms:",
                fmt,
                &[FoundationValue::Double(value)],
            );
            text(rt, obj(v))
        };
        // Defaults: medium unit style, not person mass.
        assert_eq!(
            send(&mut rt, class, "unitStyle", fmt, &[]),
            FoundationValue::Int(2)
        );
        assert_eq!(
            send(&mut rt, class, "isForPersonMassUse", fmt, &[]),
            FoundationValue::Bool(false)
        );
        assert_eq!(
            send(&mut rt, class, "forPersonMassUse", fmt, &[]),
            FoundationValue::Bool(false)
        );
        // Grams under a kilogram, kilograms at and above,
        // grouping and sign preserved.
        assert_eq!(kilograms(&mut rt, 0.0), "0 g");
        assert_eq!(kilograms(&mut rt, 0.5), "500 g");
        assert_eq!(kilograms(&mut rt, 0.999), "999 g");
        assert_eq!(kilograms(&mut rt, 1.0), "1 kg");
        assert_eq!(kilograms(&mut rt, 1.5), "1.5 kg");
        assert_eq!(kilograms(&mut rt, -2.5), "-2.5 kg");
        assert_eq!(kilograms(&mut rt, 1234.0), "1,234 kg");
        // Value in a named unit converts through kilograms:
        // gram=0, kilogram=1, ounce=2, pound=3, stone=4.
        for (value, unit, want) in [
            (250.0, 0, "250 g"),
            (1.5, 1, "1.5 kg"),
            (32.0, 2, "907.18 g"),
            (2.0, 3, "907.18 g"),
            (1.0, 4, "6.35 kg"),
            (100.0, 3, "45.36 kg"),
        ] {
            let v = send(
                &mut rt,
                class,
                "stringFromValue:unit:",
                fmt,
                &[FoundationValue::Double(value), FoundationValue::Int(unit)],
            );
            assert_eq!(text(&rt, obj(v)), want, "{value} unit {unit}");
        }
        // Long style reads words, singular at exactly one;
        // short style reads the symbol like medium.
        let _ = send(&mut rt, class, "setUnitStyle:", fmt, &[FoundationValue::Int(3)]);
        assert_eq!(kilograms(&mut rt, 0.001), "1 gram");
        assert_eq!(kilograms(&mut rt, 0.002), "2 grams");
        assert_eq!(kilograms(&mut rt, 1.0), "1 kilogram");
        assert_eq!(kilograms(&mut rt, 2.0), "2 kilograms");
        for (value, unit, want) in [
            (1.0, 2, "ounce"),
            (2.0, 2, "ounces"),
            (1.0, 3, "pound"),
            (2.0, 3, "pounds"),
            (1.0, 4, "stone"),
            (2.0, 4, "stones"),
        ] {
            let v = send(
                &mut rt,
                class,
                "unitStringFromValue:unit:",
                fmt,
                &[FoundationValue::Double(value), FoundationValue::Int(unit)],
            );
            assert_eq!(text(&rt, obj(v)), want, "{value} unit {unit}");
        }
        let _ = send(&mut rt, class, "setUnitStyle:", fmt, &[FoundationValue::Int(1)]);
        assert_eq!(kilograms(&mut rt, 1.5), "1.5 kg");
        // Person mass always reads in pounds.
        let _ = send(&mut rt, class, "setUnitStyle:", fmt, &[FoundationValue::Int(2)]);
        let _ = send(
            &mut rt,
            class,
            "setForPersonMassUse:",
            fmt,
            &[FoundationValue::Bool(true)],
        );
        assert_eq!(
            send(&mut rt, class, "forPersonMassUse", fmt, &[]),
            FoundationValue::Bool(true)
        );
        assert_eq!(kilograms(&mut rt, 70.0), "154.32 lb");
        assert_eq!(kilograms(&mut rt, 0.45359237), "1 lb");
        assert_eq!(kilograms(&mut rt, 0.0), "0 lb");
        let _ = send(&mut rt, class, "setUnitStyle:", fmt, &[FoundationValue::Int(3)]);
        assert_eq!(kilograms(&mut rt, 0.45359237), "1 pound");
        assert_eq!(kilograms(&mut rt, 0.90718474), "2 pounds");
        // unitStringFromKilograms: names the picked unit;
        // the used-unit helper behind the out-pointer
        // agrees.
        let _ = send(&mut rt, class, "setUnitStyle:", fmt, &[FoundationValue::Int(2)]);
        let v = send(
            &mut rt,
            class,
            "unitStringFromKilograms:usedUnit:",
            fmt,
            &[FoundationValue::Double(70.0), FoundationValue::GuestAddr(0)],
        );
        assert_eq!(text(&rt, obj(v)), "lb");
        assert_eq!(rt.mass_formatter_used_unit(fmt, 70.0), Some(3));
        let _ = send(
            &mut rt,
            class,
            "setForPersonMassUse:",
            fmt,
            &[FoundationValue::Bool(false)],
        );
        assert_eq!(rt.mass_formatter_used_unit(fmt, 0.5), Some(0));
        assert_eq!(rt.mass_formatter_used_unit(fmt, 1.5), Some(1));
        // stringForObjectValue: takes an NSNumber of
        // kilograms only; nil and other classes answer nil.
        let number = rt.alloc(FoundationObject::Number(NumberValue::Double(1.5)));
        let v = send(
            &mut rt,
            class,
            "stringForObjectValue:",
            fmt,
            &[FoundationValue::Object(number)],
        );
        assert_eq!(text(&rt, obj(v)), "1.5 kg");
        assert_eq!(
            send(&mut rt, class, "stringForObjectValue:", fmt, &[FoundationValue::Null]),
            FoundationValue::Null
        );
        let word = rt.nsstring("1.5");
        assert_eq!(
            send(
                &mut rt,
                class,
                "stringForObjectValue:",
                fmt,
                &[FoundationValue::Object(word)],
            ),
            FoundationValue::Null
        );
        // Parsing is unsupported.
        assert_eq!(
            send(
                &mut rt,
                class,
                "getObjectValue:forString:errorDescription:",
                fmt,
                &[
                    FoundationValue::GuestAddr(0),
                    FoundationValue::Object(word),
                    FoundationValue::GuestAddr(0),
                ],
            ),
            FoundationValue::Bool(false)
        );
        // The default number formatter is stable and edits
        // through the getter stick.
        let nf = obj(send(&mut rt, class, "numberFormatter", fmt, &[]));
        assert_eq!(obj(send(&mut rt, class, "numberFormatter", fmt, &[])), nf);
        let _ = send(
            &mut rt,
            "NSNumberFormatter",
            "setMaximumFractionDigits:",
            nf,
            &[FoundationValue::Int(0)],
        );
        assert_eq!(kilograms(&mut rt, 1.567), "2 kg");
        let _ = send(
            &mut rt,
            "NSNumberFormatter",
            "setMinimumFractionDigits:",
            nf,
            &[FoundationValue::Int(2)],
        );
        let _ = send(
            &mut rt,
            "NSNumberFormatter",
            "setMaximumFractionDigits:",
            nf,
            &[FoundationValue::Int(2)],
        );
        assert_eq!(kilograms(&mut rt, 1.5), "1.50 kg");
        // Copies are distinct, keep the number formatter,
        // and edits do not leak back.
        let copy = obj(send(&mut rt, class, "copy", fmt, &[]));
        assert_ne!(copy, fmt);
        assert_eq!(
            obj(send(&mut rt, class, "numberFormatter", copy, &[])),
            nf
        );
        let _ = send(
            &mut rt,
            class,
            "setForPersonMassUse:",
            copy,
            &[FoundationValue::Bool(true)],
        );
        assert_eq!(
            send(&mut rt, class, "isForPersonMassUse", fmt, &[]),
            FoundationValue::Bool(false)
        );
    }


    #[test]
    fn affine_transform_compose_invert_and_edges() {
        let mut rt = FoundationRuntime::new();
        let class = "NSAffineTransform";
        let point = |rt: &mut FoundationRuntime, id: ObjectId, x: f64, y: f64| {
            match send(rt, class, "transformPoint:", id, &[FoundationValue::Point(x, y)]) {
                FoundationValue::Point(px, py) => (px, py),
                other => panic!("transformPoint: {other:?}"),
            }
        };
        let matrix = |rt: &mut FoundationRuntime, id: ObjectId| {
            match send(rt, class, "transformStruct", id, &[]) {
                FoundationValue::Transform(values) => values,
                other => panic!("transformStruct: {other:?}"),
            }
        };
        // +transform is a fresh identity every call.
        let a = obj(rt.send_class_message(class, "transform", &[]).unwrap());
        let b = obj(rt.send_class_message(class, "transform", &[]).unwrap());
        assert_ne!(a, b);
        assert_eq!(matrix(&mut rt, a), [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
        assert_eq!(point(&mut rt, a, 3.0, -4.0), (3.0, -4.0));
        let description = obj(send(&mut rt, class, "description", a, &[]));
        assert_eq!(
            text(&rt, description),
            "{m11=1, m12=0, m21=0, m22=1, tX=0, tY=0}"
        );
        // Conveniences prepend: translate then scale scales
        // points before the translation lands, so the
        // translation itself is not scaled. Scale then
        // translate scales the translation.
        let _ = send(
            &mut rt,
            class,
            "translateXBy:yBy:",
            a,
            &[FoundationValue::Double(10.0), FoundationValue::Double(20.0)],
        );
        let _ = send(&mut rt, class, "scaleBy:", a, &[FoundationValue::Double(2.0)]);
        assert_eq!(matrix(&mut rt, a), [2.0, 0.0, 0.0, 2.0, 10.0, 20.0]);
        assert_eq!(point(&mut rt, a, 1.0, 1.0), (12.0, 22.0));
        let _ = send(&mut rt, class, "scaleXBy:yBy:", b, &[
            FoundationValue::Double(2.0),
            FoundationValue::Double(3.0),
        ]);
        let _ = send(
            &mut rt,
            class,
            "translateXBy:yBy:",
            b,
            &[FoundationValue::Double(10.0), FoundationValue::Double(20.0)],
        );
        assert_eq!(matrix(&mut rt, b), [2.0, 0.0, 0.0, 3.0, 20.0, 60.0]);
        assert_eq!(point(&mut rt, b, 1.0, 1.0), (22.0, 63.0));
        // Rotation is counterclockwise in a y-up space:
        // 90 degrees sends (1, 0) to (0, 1), by degrees
        // and by radians alike; -90 undoes it.
        let r = rt.alloc_default(class).unwrap();
        let _ = send(&mut rt, class, "rotateByDegrees:", r, &[FoundationValue::Double(90.0)]);
        let (px, py) = point(&mut rt, r, 1.0, 0.0);
        assert!(px.abs() < 1e-12 && (py - 1.0).abs() < 1e-12, "{px} {py}");
        let _ = send(
            &mut rt,
            class,
            "rotateByRadians:",
            r,
            &[FoundationValue::Double(-std::f64::consts::FRAC_PI_2)],
        );
        let (px, py) = point(&mut rt, r, 5.0, 7.0);
        assert!((px - 5.0).abs() < 1e-12 && (py - 7.0).abs() < 1e-12, "{px} {py}");
        // Translate then rotate turns around the translated
        // origin: (1, 0) rotates first, then moves.
        let c = rt.alloc_default(class).unwrap();
        let _ = send(
            &mut rt,
            class,
            "translateXBy:yBy:",
            c,
            &[FoundationValue::Double(100.0), FoundationValue::Double(100.0)],
        );
        let _ = send(&mut rt, class, "rotateByDegrees:", c, &[FoundationValue::Double(90.0)]);
        let (px, py) = point(&mut rt, c, 1.0, 0.0);
        assert!((px - 100.0).abs() < 1e-12 && (py - 101.0).abs() < 1e-12, "{px} {py}");
        // transformSize: ignores translation, keeps sign.
        let size = send(&mut rt, class, "transformSize:", c, &[FoundationValue::Size(2.0, 3.0)]);
        match size {
            FoundationValue::Size(w, h) => {
                assert!((w + 3.0).abs() < 1e-12 && (h - 2.0).abs() < 1e-12, "{w} {h}");
            }
            other => panic!("transformSize: {other:?}"),
        }
        // appendTransform: applies the argument after the
        // receiver; prependTransform: before it. The short
        // append:/prepend: spellings agree.
        let shift = rt.alloc_default(class).unwrap();
        let _ = send(
            &mut rt,
            class,
            "setTransformStruct:",
            shift,
            &[FoundationValue::Transform([1.0, 0.0, 0.0, 1.0, 10.0, 0.0])],
        );
        let grow = rt.alloc_default(class).unwrap();
        let _ = send(&mut rt, class, "scaleBy:", grow, &[FoundationValue::Double(2.0)]);
        let appended = obj(send(&mut rt, class, "copy", shift, &[]));
        assert_ne!(appended, shift);
        let _ = send(&mut rt, class, "appendTransform:", appended, &[FoundationValue::Object(grow)]);
        assert_eq!(point(&mut rt, appended, 1.0, 0.0), (22.0, 0.0));
        let prepended = obj(send(&mut rt, class, "copy", shift, &[]));
        let _ = send(&mut rt, class, "prepend:", prepended, &[FoundationValue::Object(grow)]);
        assert_eq!(point(&mut rt, prepended, 1.0, 0.0), (12.0, 0.0));
        // Copy is independent of the original.
        let _ = send(&mut rt, class, "scaleBy:", appended, &[FoundationValue::Double(10.0)]);
        assert_eq!(point(&mut rt, shift, 1.0, 0.0), (11.0, 0.0));
        // Nil append/prepend change nothing; another class
        // is rejected.
        let _ = send(&mut rt, class, "appendTransform:", shift, &[FoundationValue::Null]);
        assert_eq!(matrix(&mut rt, shift), [1.0, 0.0, 0.0, 1.0, 10.0, 0.0]);
        let text_id = rt.alloc(FoundationObject::String("nope".to_string()));
        assert!(rt
            .send_message(class, "appendTransform:", shift, &[FoundationValue::Object(text_id)])
            .is_err());
        // setTransformStruct: also reads the raw 48-byte
        // struct the bridge passes by reference; a shear
        // maps (2, 3) through m21.
        let shear = rt.alloc_default(class).unwrap();
        let mut bytes = Vec::new();
        for value in [1.0f64, 0.0, 0.5, 1.0, 0.0, 0.0] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        let _ = send(
            &mut rt,
            class,
            "setTransformStruct:",
            shear,
            &[FoundationValue::StructBytes(bytes)],
        );
        assert_eq!(point(&mut rt, shear, 2.0, 3.0), (3.5, 3.0));
        // invert undoes scale and translation; inverting
        // again restores the matrix. A singular matrix is
        // left unchanged.
        let inv = rt.alloc_default(class).unwrap();
        let _ = send(
            &mut rt,
            class,
            "setTransformStruct:",
            inv,
            &[FoundationValue::Transform([2.0, 0.0, 0.0, 4.0, 10.0, 20.0])],
        );
        let _ = send(&mut rt, class, "invert", inv, &[]);
        assert_eq!(matrix(&mut rt, inv), [0.5, 0.0, 0.0, 0.25, -5.0, -5.0]);
        assert_eq!(point(&mut rt, inv, 12.0, 24.0), (1.0, 1.0));
        let _ = send(&mut rt, class, "invert", inv, &[]);
        assert_eq!(matrix(&mut rt, inv), [2.0, 0.0, 0.0, 4.0, 10.0, 20.0]);
        let singular = rt.alloc_default(class).unwrap();
        let _ = send(
            &mut rt,
            class,
            "setTransformStruct:",
            singular,
            &[FoundationValue::Transform([1.0, 2.0, 2.0, 4.0, 5.0, 6.0])],
        );
        let _ = send(&mut rt, class, "invert", singular, &[]);
        assert_eq!(matrix(&mut rt, singular), [1.0, 2.0, 2.0, 4.0, 5.0, 6.0]);
        // initWithTransform: copies, independent after;
        // nil is identity; another class is rejected.
        let seeded = rt.alloc_default(class).unwrap();
        let _ = send(
            &mut rt,
            class,
            "initWithTransform:",
            seeded,
            &[FoundationValue::Object(inv)],
        );
        assert_eq!(matrix(&mut rt, seeded), [2.0, 0.0, 0.0, 4.0, 10.0, 20.0]);
        let _ = send(&mut rt, class, "scaleBy:", seeded, &[FoundationValue::Double(3.0)]);
        assert_eq!(matrix(&mut rt, inv), [2.0, 0.0, 0.0, 4.0, 10.0, 20.0]);
        let nil_seeded = rt.alloc_default(class).unwrap();
        let _ = send(&mut rt, class, "initWithTransform:", nil_seeded, &[FoundationValue::Null]);
        assert_eq!(matrix(&mut rt, nil_seeded), [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
        assert!(rt
            .send_message(class, "initWithTransform:", nil_seeded, &[FoundationValue::Object(text_id)])
            .is_err());
        // Equality is by matrix, hash agrees; nil and other
        // classes are unequal. init resets to identity;
        // concat and set change nothing.
        let twin = obj(send(&mut rt, class, "copy", inv, &[]));
        assert_eq!(
            send(&mut rt, class, "isEqual:", inv, &[FoundationValue::Object(twin)]),
            FoundationValue::Bool(true)
        );
        assert_eq!(
            send(&mut rt, class, "hash", inv, &[]),
            send(&mut rt, class, "hash", twin, &[])
        );
        assert_eq!(
            send(&mut rt, class, "isEqual:", inv, &[FoundationValue::Null]),
            FoundationValue::Bool(false)
        );
        assert_eq!(
            send(&mut rt, class, "isEqual:", inv, &[FoundationValue::Object(text_id)]),
            FoundationValue::Bool(false)
        );
        let _ = send(&mut rt, class, "concat", inv, &[]);
        let _ = send(&mut rt, class, "set", inv, &[]);
        assert_eq!(matrix(&mut rt, inv), [2.0, 0.0, 0.0, 4.0, 10.0, 20.0]);
        let _ = send(&mut rt, class, "init", inv, &[]);
        assert_eq!(matrix(&mut rt, inv), [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
    }

    #[test]
    fn pipe_file_handle_edges() {
        let mut rt = FoundationRuntime::new();
        let domain = |e: &FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain.clone(),
            other => format!("{other:?}"),
        };
        let objv = |id: ObjectId| FoundationValue::Object(id);
        // NSPipe: one read and one write handle instance,
        // distinct non-negative descriptors, bytes queue
        // in order and drain in pieces.
        let pipe = obj(send_class(&mut rt, "NSPipe", "pipe", &[]));
        let read = obj(send(&mut rt, "NSPipe", "fileHandleForReading", pipe, &[]));
        let write = obj(send(&mut rt, "NSPipe", "fileHandleForWriting", pipe, &[]));
        assert_eq!(obj(send(&mut rt, "NSPipe", "fileHandleForReading", pipe, &[])), read);
        assert_eq!(obj(send(&mut rt, "NSPipe", "fileHandleForWriting", pipe, &[])), write);
        assert_ne!(read, write);
        let read_fd = int(send(&mut rt, "NSFileHandle", "fileDescriptor", read, &[]));
        let write_fd = int(send(&mut rt, "NSFileHandle", "fileDescriptor", write, &[]));
        assert!(read_fd >= 0 && write_fd >= 0 && read_fd != write_fd);
        let hello = rt.nsdata(b"hello");
        let world = rt.nsdata(b" world");
        send(&mut rt, "NSFileHandle", "writeData:", write, &[objv(hello)]);
        assert_eq!(
            send(&mut rt, "NSFileHandle", "writeData:error:", write, &[objv(world)]),
            FoundationValue::Bool(true)
        );
        let piece = obj(send(&mut rt, "NSFileHandle", "readDataOfLength:", read, &[FoundationValue::Int(5)]));
        assert_eq!(rt.nsdata_bytes(piece).unwrap(), b"hello");
        let rest = obj(send(&mut rt, "NSFileHandle", "availableData", read, &[]));
        assert_eq!(rt.nsdata_bytes(rest).unwrap(), b" world");
        // Empty queue, writer open: empty, no block.
        let empty = obj(send(&mut rt, "NSFileHandle", "availableData", read, &[]));
        assert_eq!(rt.nsdata_bytes(empty).unwrap(), b"");
        // Wrong direction raises; modern spellings
        // answer NO/nil instead of raising.
        let e = rt.send_message("NSFileHandle", "writeData:", read, &[objv(hello)]).unwrap_err();
        assert_eq!(domain(&e), "NSFileHandleOperationException");
        let e = rt.send_message("NSFileHandle", "readDataToEndOfFile", write, &[]).unwrap_err();
        assert_eq!(domain(&e), "NSFileHandleOperationException");
        assert_eq!(
            send(&mut rt, "NSFileHandle", "readDataUpToLength:error:", write, &[FoundationValue::Int(1)]),
            FoundationValue::Null
        );
        // nil / non-data write raises invalid argument,
        // modern spelling answers NO.
        let e = rt.send_message("NSFileHandle", "writeData:", write, &[FoundationValue::Null]).unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        let not_data = rt.nsstring("nope");
        let e = rt.send_message("NSFileHandle", "writeData:", write, &[objv(not_data)]).unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        assert_eq!(
            send(&mut rt, "NSFileHandle", "writeData:error:", write, &[FoundationValue::Null]),
            FoundationValue::Bool(false)
        );
        // Pipes are not seekable.
        for selector in ["offsetInFile", "seekToEndOfFile"] {
            let e = rt.send_message("NSFileHandle", selector, read, &[]).unwrap_err();
            assert_eq!(domain(&e), "NSFileHandleOperationException", "{selector}");
        }
        let e = rt.send_message("NSFileHandle", "seekToFileOffset:", read, &[FoundationValue::Int(0)]).unwrap_err();
        assert_eq!(domain(&e), "NSFileHandleOperationException");
        let e = rt.send_message("NSFileHandle", "truncateFileAtOffset:", write, &[FoundationValue::Int(0)]).unwrap_err();
        assert_eq!(domain(&e), "NSFileHandleOperationException");
        assert_eq!(
            send(&mut rt, "NSFileHandle", "seekToOffset:error:", read, &[FoundationValue::Int(0)]),
            FoundationValue::Bool(false)
        );
        assert_eq!(
            send(&mut rt, "NSFileHandle", "truncateAtOffset:error:", write, &[FoundationValue::Int(0)]),
            FoundationValue::Bool(false)
        );
        assert_eq!(
            send(&mut rt, "NSFileHandle", "getOffset:error:", read, &[]),
            FoundationValue::Bool(false)
        );
        // Closing the writer: queued bytes drain, then
        // EOF empty; writes after close raise, modern
        // close answers YES once then NO.
        send(&mut rt, "NSFileHandle", "writeData:", write, &[objv(hello)]);
        assert_eq!(
            send(&mut rt, "NSFileHandle", "closeAndReturnError:", write, &[]),
            FoundationValue::Bool(true)
        );
        assert_eq!(
            send(&mut rt, "NSFileHandle", "closeAndReturnError:", write, &[]),
            FoundationValue::Bool(false)
        );
        let e = rt.send_message("NSFileHandle", "writeData:", write, &[objv(hello)]).unwrap_err();
        assert_eq!(domain(&e), "NSFileHandleOperationException");
        let tail = obj(send(&mut rt, "NSFileHandle", "readDataToEndOfFileAndReturnError:", read, &[]));
        assert_eq!(rt.nsdata_bytes(tail).unwrap(), b"hello");
        let eof = obj(send(&mut rt, "NSFileHandle", "readDataToEndOfFile", read, &[]));
        assert_eq!(rt.nsdata_bytes(eof).unwrap(), b"");
        // Closing the reader makes writes fail.
        let pipe2 = obj(send_class(&mut rt, "NSPipe", "pipe", &[]));
        let read2 = obj(send(&mut rt, "NSPipe", "fileHandleForReading", pipe2, &[]));
        let write2 = obj(send(&mut rt, "NSPipe", "fileHandleForWriting", pipe2, &[]));
        send(&mut rt, "NSFileHandle", "closeFile", read2, &[]);
        let e = rt.send_message("NSFileHandle", "writeData:", write2, &[objv(hello)]).unwrap_err();
        assert_eq!(domain(&e), "NSFileHandleOperationException");
        assert_eq!(
            send(&mut rt, "NSFileHandle", "writeData:error:", write2, &[objv(hello)]),
            FoundationValue::Bool(false)
        );
        let e = rt.send_message("NSFileHandle", "readDataOfLength:", read2, &[FoundationValue::Int(1)]).unwrap_err();
        assert_eq!(domain(&e), "NSFileHandleOperationException");
        // Re-init is a fresh pipe with new handles.
        let pipe3 = obj(send(&mut rt, "NSPipe", "init", pipe2, &[]));
        assert_eq!(pipe3, pipe2);
        let read3 = obj(send(&mut rt, "NSPipe", "fileHandleForReading", pipe3, &[]));
        let write3 = obj(send(&mut rt, "NSPipe", "fileHandleForWriting", pipe3, &[]));
        assert_ne!(read3, read2);
        send(&mut rt, "NSFileHandle", "writeData:", write3, &[objv(world)]);
        let again = obj(send(&mut rt, "NSFileHandle", "availableData", read3, &[]));
        assert_eq!(rt.nsdata_bytes(again).unwrap(), b" world");
        // Standard handles keep 0/1/2, null device reads
        // empty, accept on a non-socket raises.
        for (selector, fd) in [
            ("fileHandleWithStandardInput", 0),
            ("fileHandleWithStandardOutput", 1),
            ("fileHandleWithStandardError", 2),
        ] {
            let handle = obj(send_class(&mut rt, "NSFileHandle", selector, &[]));
            assert_eq!(int(send(&mut rt, "NSFileHandle", "fileDescriptor", handle, &[])), fd);
        }
        let null = obj(send_class(&mut rt, "NSFileHandle", "fileHandleWithNullDevice", &[]));
        let nothing = obj(send(&mut rt, "NSFileHandle", "readDataToEndOfFile", null, &[]));
        assert_eq!(rt.nsdata_bytes(nothing).unwrap(), b"");
        let e = rt.send_message("NSFileHandle", "acceptConnectionInBackgroundAndNotify", null, &[]).unwrap_err();
        assert_eq!(domain(&e), "NSFileHandleOperationException");
        assert_eq!(foundation_superclass("NSPipe"), Some("NSObject"));
        assert_eq!(foundation_superclass("NSFileHandle"), Some("NSObject"));
    }

    #[test]
    fn data_detector_types_matches_and_edges() {
        let mut rt = FoundationRuntime::new();
        let domain = |e: &FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain.clone(),
            other => format!("{other:?}"),
        };
        let objv = |id: ObjectId| FoundationValue::Object(id);
        let make = |rt: &mut FoundationRuntime, types: i64| {
            obj(send_class(
                rt,
                "NSDataDetector",
                "dataDetectorWithTypes:error:",
                &[FoundationValue::Int(types), FoundationValue::GuestAddr(0)],
            ))
        };
        let matches = |rt: &mut FoundationRuntime,
                       detector: ObjectId,
                       source: &str,
                       options: i64,
                       location: u64,
                       length: u64| {
            let source_id = rt.nsstring(source);
            let array = obj(send(
                rt,
                "NSDataDetector",
                "matchesInString:options:range:",
                detector,
                &[
                    objv(source_id),
                    FoundationValue::Int(options),
                    FoundationValue::Range { location, length },
                ],
            ));
            rt.bridge_array_items(array)
        };
        let result_type = |rt: &mut FoundationRuntime, result: ObjectId| {
            int(send(rt, "NSTextCheckingResult", "resultType", result, &[]))
        };
        let range_of = |rt: &mut FoundationRuntime, result: ObjectId| {
            match send(rt, "NSTextCheckingResult", "range", result, &[]) {
                FoundationValue::Range { location, length } => (location, length),
                other => panic!("range: {other:?}"),
            }
        };

        // Link + phone in one string, in range order, with
        // exact UTF-16 ranges and payload accessors.
        let detector = make(&mut rt, 32 | 2048);
        assert_eq!(
            int(send(&mut rt, "NSDataDetector", "checkingTypes", detector, &[])),
            32 | 2048
        );
        assert_eq!(rt.class_name_of(detector).unwrap(), "NSDataDetector");
        assert_eq!(
            foundation_superclass("NSDataDetector"),
            Some("NSRegularExpression")
        );
        assert!(is_subclass_of("NSDataDetector", "NSRegularExpression"));
        assert_eq!(
            int(send(
                &mut rt,
                "NSRegularExpression",
                "numberOfCaptureGroups",
                detector,
                &[]
            )),
            0
        );
        let found = matches(
            &mut rt,
            detector,
            "Call 415-555-0132 or visit https://example.com/path.",
            0,
            0,
            52,
        );
        assert_eq!(found.len(), 2);
        assert_eq!(result_type(&mut rt, found[0]), 2048);
        assert_eq!(range_of(&mut rt, found[0]), (5, 12));
        let phone = obj(send(
            &mut rt,
            "NSTextCheckingResult",
            "phoneNumber",
            found[0],
            &[],
        ));
        assert_eq!(text(&rt, phone), "415-555-0132");
        assert_eq!(result_type(&mut rt, found[1]), 32);
        assert_eq!(range_of(&mut rt, found[1]), (27, 24));
        let url = obj(send(&mut rt, "NSTextCheckingResult", "URL", found[1], &[]));
        let absolute = send(&mut rt, "NSURL", "absoluteString", url, &[]);
        assert_eq!(strval(&rt, absolute), "https://example.com/path");
        assert_eq!(
            int(send(
                &mut rt,
                "NSTextCheckingResult",
                "numberOfRanges",
                found[0],
                &[]
            )),
            1
        );

        // Date + address + transit, payloads included.
        let detector = make(&mut rt, 8 | 16 | 4096);
        let source = "Meet December 31, 2026 at 1 Infinite Loop, Cupertino, CA 95014 then UA 123";
        let found = matches(&mut rt, detector, source, 0, 0, source.len() as u64);
        assert_eq!(found.len(), 3);
        assert_eq!(result_type(&mut rt, found[0]), 8);
        assert_eq!(range_of(&mut rt, found[0]), (5, 17));
        let date = obj(send(&mut rt, "NSTextCheckingResult", "date", found[0], &[]));
        let epoch = send(&mut rt, "NSDate", "timeIntervalSince1970", date, &[]);
        assert_eq!(epoch, FoundationValue::Double(1_798_675_200.0));
        assert_eq!(result_type(&mut rt, found[1]), 16);
        let components = obj(send(
            &mut rt,
            "NSTextCheckingResult",
            "addressComponents",
            found[1],
            &[],
        ));
        for (key, want) in [
            ("Street", "1 Infinite Loop"),
            ("City", "Cupertino"),
            ("State", "CA"),
            ("ZIP", "95014"),
        ] {
            let key_id = rt.nsstring(key);
            let value = obj(send(
                &mut rt,
                "NSDictionary",
                "objectForKey:",
                components,
                &[objv(key_id)],
            ));
            assert_eq!(text(&rt, value), want, "{key}");
        }
        assert_eq!(result_type(&mut rt, found[2]), 4096);
        let components = obj(send(
            &mut rt,
            "NSTextCheckingResult",
            "components",
            found[2],
            &[],
        ));
        let key_id = rt.nsstring("Flight");
        let flight = obj(send(
            &mut rt,
            "NSDictionary",
            "objectForKey:",
            components,
            &[objv(key_id)],
        ));
        assert_eq!(text(&rt, flight), "123");

        // Validation: no supported bit fails, unsupported
        // bits are masked, AllSystemTypes keeps the subset.
        for types in [0, 2, 1 | 4 | 1024] {
            let e = rt
                .send_class_message(
                    "NSDataDetector",
                    "dataDetectorWithTypes:error:",
                    &[FoundationValue::Int(types), FoundationValue::GuestAddr(0)],
                )
                .unwrap_err();
            assert_eq!(domain(&e), "NSCocoaErrorDomain", "{types}");
        }
        let masked = make(&mut rt, 32 | 2);
        assert_eq!(
            int(send(&mut rt, "NSDataDetector", "checkingTypes", masked, &[])),
            32
        );
        let all = make(&mut rt, 0xFFFF_FFFF);
        assert_eq!(
            int(send(&mut rt, "NSDataDetector", "checkingTypes", all, &[])),
            8 | 16 | 32 | 2048 | 4096
        );
        // The no-error spelling answers nil, not a raise.
        let plain = rt.alloc_default("NSDataDetector").unwrap();
        assert_eq!(
            send(
                &mut rt,
                "NSDataDetector",
                "initWithTypes:",
                plain,
                &[FoundationValue::Int(0)]
            ),
            FoundationValue::Null
        );
        assert_eq!(
            int(send(&mut rt, "NSDataDetector", "checkingTypes", plain, &[])),
            0
        );
        // Plain init detects nothing; re-init replaces types.
        let found = matches(&mut rt, plain, "https://example.com", 0, 0, 19);
        assert!(found.is_empty());
        let again = obj(send(
            &mut rt,
            "NSDataDetector",
            "initWithTypes:error:",
            plain,
            &[FoundationValue::Int(2048), FoundationValue::GuestAddr(0)],
        ));
        assert_eq!(again, plain);
        assert_eq!(
            int(send(&mut rt, "NSDataDetector", "checkingTypes", plain, &[])),
            2048
        );

        // Email and www. links, international phone, ISO
        // date with time, invalid calendar date rejected.
        let detector = make(&mut rt, 32 | 2048 | 8);
        let source = "mail bob@example.com or www.example.com, call +1 (415) 555-0132 on 2026-12-31 at 3:30 PM, not 2026-02-30";
        let found = matches(&mut rt, detector, source, 0, 0, source.len() as u64);
        assert_eq!(found.len(), 4);
        let url = obj(send(&mut rt, "NSTextCheckingResult", "URL", found[0], &[]));
        let absolute = send(&mut rt, "NSURL", "absoluteString", url, &[]);
        assert_eq!(strval(&rt, absolute), "mailto:bob@example.com");
        let url = obj(send(&mut rt, "NSTextCheckingResult", "URL", found[1], &[]));
        let absolute = send(&mut rt, "NSURL", "absoluteString", url, &[]);
        assert_eq!(strval(&rt, absolute), "http://www.example.com");
        assert_eq!(result_type(&mut rt, found[2]), 2048);
        let phone = obj(send(
            &mut rt,
            "NSTextCheckingResult",
            "phoneNumber",
            found[2],
            &[],
        ));
        assert_eq!(text(&rt, phone), "+1 (415) 555-0132");
        assert_eq!(result_type(&mut rt, found[3]), 8);
        let date = obj(send(&mut rt, "NSTextCheckingResult", "date", found[3], &[]));
        let epoch = send(&mut rt, "NSDate", "timeIntervalSince1970", date, &[]);
        assert_eq!(
            epoch,
            FoundationValue::Double(1_798_675_200.0 + 15.5 * 3600.0)
        );

        // Range restriction, anchored option, first/count/
        // rangeOfFirst, template replacement with $0.
        let detector = make(&mut rt, 32);
        let source = "https://a.example.com https://b.example.com";
        let found = matches(&mut rt, detector, source, 0, 22, 21);
        assert_eq!(found.len(), 1);
        assert_eq!(range_of(&mut rt, found[0]), (22, 21));
        let found = matches(&mut rt, detector, source, 4, 1, 42);
        assert!(found.is_empty());
        let source_id = rt.nsstring(source);
        assert_eq!(
            int(send(
                &mut rt,
                "NSDataDetector",
                "numberOfMatchesInString:options:range:",
                detector,
                &[
                    objv(source_id),
                    FoundationValue::Int(0),
                    FoundationValue::Range { location: 0, length: 43 },
                ],
            )),
            2
        );
        assert_eq!(
            send(
                &mut rt,
                "NSDataDetector",
                "rangeOfFirstMatchInString:options:range:",
                detector,
                &[
                    objv(source_id),
                    FoundationValue::Int(0),
                    FoundationValue::Range { location: 0, length: 43 },
                ],
            ),
            FoundationValue::Range { location: 0, length: 21 }
        );
        let none = rt.nsstring("nothing here");
        assert_eq!(
            send(
                &mut rt,
                "NSDataDetector",
                "firstMatchInString:options:range:",
                detector,
                &[
                    objv(none),
                    FoundationValue::Int(0),
                    FoundationValue::Range { location: 0, length: 12 },
                ],
            ),
            FoundationValue::Null
        );
        let template = rt.nsstring("[$0]");
        let replaced = obj(send(
            &mut rt,
            "NSDataDetector",
            "stringByReplacingMatchesInString:options:range:withTemplate:",
            detector,
            &[
                objv(source_id),
                FoundationValue::Int(0),
                FoundationValue::Range { location: 0, length: 43 },
                objv(template),
            ],
        ));
        assert_eq!(
            text(&rt, replaced),
            "[https://a.example.com] [https://b.example.com]"
        );

        // Nil string raises invalid argument, a range past
        // the end raises NSRangeException.
        let e = rt
            .send_message(
                "NSDataDetector",
                "matchesInString:options:range:",
                detector,
                &[
                    FoundationValue::Null,
                    FoundationValue::Int(0),
                    FoundationValue::Range { location: 0, length: 0 },
                ],
            )
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        let short = rt.nsstring("ab");
        let e = rt
            .send_message(
                "NSDataDetector",
                "matchesInString:options:range:",
                detector,
                &[
                    objv(short),
                    FoundationValue::Int(0),
                    FoundationValue::Range { location: 0, length: 3 },
                ],
            )
            .unwrap_err();
        assert_eq!(domain(&e), "NSRangeException");

        // Equality and hash follow checking types; a plain
        // empty regex is not a detector.
        let same = make(&mut rt, 32);
        let other = make(&mut rt, 2048);
        assert!(rt.objects_equal(detector, same));
        assert_eq!(rt.object_hash(detector), rt.object_hash(same));
        assert!(!rt.objects_equal(detector, other));
        let pattern = rt.nsstring("");
        let regex = obj(send_class(
            &mut rt,
            "NSRegularExpression",
            "regularExpressionWithPattern:options:error:",
            &[
                objv(pattern),
                FoundationValue::Int(0),
                FoundationValue::GuestAddr(0),
            ],
        ));
        assert!(!rt.objects_equal(detector, regex));
    }

    #[test]
    fn orthography_default_map_and_edges() {
        let mut rt = FoundationRuntime::new();
        let domain = |e: &FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain.clone(),
            other => format!("{other:?}"),
        };
        let objv = |id: ObjectId| FoundationValue::Object(id);
        let strings = |rt: &mut FoundationRuntime, values: &[&str]| {
            let ids: Vec<ObjectId> = values.iter().map(|v| rt.nsstring(v)).collect();
            rt.nsarray(&ids)
        };
        let texts = |rt: &FoundationRuntime, id: ObjectId| -> Vec<String> {
            rt.bridge_array_items(id)
                .iter()
                .map(|item| text(rt, *item))
                .collect()
        };
        let make = |rt: &mut FoundationRuntime,
                    script: &str,
                    entries: &[(&str, &[&str])]| {
            let script_id = rt.nsstring(script);
            let mut pairs = Vec::new();
            for (name, languages) in entries {
                let key = rt.nsstring(name);
                let ids: Vec<ObjectId> =
                    languages.iter().map(|v| rt.nsstring(v)).collect();
                let value = rt.nsarray(&ids);
                pairs.push((key, value));
            }
            let map = rt.nsdictionary(&pairs).unwrap();
            obj(send_class(
                rt,
                "NSOrthography",
                "orthographyWithDominantScript:languageMap:",
                &[objv(script_id), objv(map)],
            ))
        };
        let field = |rt: &mut FoundationRuntime, ortho: ObjectId, selector: &str| {
            obj(send(rt, "NSOrthography", selector, ortho, &[]))
        };

        // Custom map: script codes canonicalize, dominant
        // script leads allScripts/allLanguages, duplicate
        // languages keep first position.
        let ortho = make(
            &mut rt,
            "latn",
            &[
                ("Cyrl", &["ru", "uk"][..]),
                ("Latn", &["en", "fr", "en"][..]),
                ("Grek", &["el"][..]),
            ],
        );
        assert_eq!(rt.class_name_of(ortho).unwrap(), "NSOrthography");
        assert_eq!(foundation_superclass("NSOrthography"), Some("NSObject"));
        assert_eq!({ let id = field(&mut rt, ortho, "dominantScript"); text(&rt, id) }, "Latn");
        assert_eq!({ let id = field(&mut rt, ortho, "dominantLanguage"); text(&rt, id) }, "en");
        assert_eq!(
            { let id = field(&mut rt, ortho, "allScripts"); texts(&rt, id) },
            vec!["Latn", "Cyrl", "Grek"]
        );
        assert_eq!(
            { let id = field(&mut rt, ortho, "allLanguages"); texts(&rt, id) },
            vec!["en", "fr", "ru", "uk", "el"]
        );
        let cyrl = rt.nsstring("CYRL");
        let cyrl_languages = obj(send(
            &mut rt,
            "NSOrthography",
            "languagesForScript:",
            ortho,
            &[objv(cyrl)],
        ));
        assert_eq!(texts(&rt, cyrl_languages), vec!["ru", "uk"]);
        let grek = rt.nsstring("Grek");
        let grek_language = obj(send(
            &mut rt,
            "NSOrthography",
            "dominantLanguageForScript:",
            ortho,
            &[objv(grek)],
        ));
        assert_eq!(text(&rt, grek_language), "el");
        // Unknown script answers nil, not an empty array.
        let arab = rt.nsstring("Arab");
        assert_eq!(
            send(&mut rt, "NSOrthography", "languagesForScript:", ortho, &[objv(arab)]),
            FoundationValue::Null
        );
        assert_eq!(
            send(
                &mut rt,
                "NSOrthography",
                "dominantLanguageForScript:",
                ortho,
                &[objv(arab)],
            ),
            FoundationValue::Null
        );
        // languageMap is a fresh snapshot each call.
        let map1 = field(&mut rt, ortho, "languageMap");
        let map2 = field(&mut rt, ortho, "languageMap");
        assert_ne!(map1, map2);
        assert!(rt.objects_equal(map1, map2));

        // Equality ignores script order, hash agrees, copy
        // is a distinct equal object, description names
        // the dominant script.
        let twin = make(
            &mut rt,
            "Latn",
            &[
                ("Grek", &["el"][..]),
                ("Latn", &["en", "fr"][..]),
                ("Cyrl", &["ru", "uk"][..]),
            ],
        );
        assert!(rt.objects_equal(ortho, twin));
        assert_eq!(rt.object_hash(ortho), rt.object_hash(twin));
        assert_eq!(
            send(&mut rt, "NSOrthography", "isEqual:", ortho, &[objv(twin)]),
            FoundationValue::Bool(true)
        );
        assert_eq!(
            send(&mut rt, "NSOrthography", "isEqual:", ortho, &[FoundationValue::Null]),
            FoundationValue::Bool(false)
        );
        let copied = field(&mut rt, ortho, "copy");
        assert_ne!(copied, ortho);
        assert!(rt.objects_equal(ortho, copied));
        assert!(rt
            .object_description(ortho)
            .contains("dominantScript = Latn"));

        // Default orthographies by language tag: region
        // and script subtags, non-Latin scripts, unknown
        // language falls back to Latn.
        for (language, script, dominant) in [
            ("en", "Latn", "en"),
            ("en-US", "Latn", "en"),
            ("fr", "Latn", "fr"),
            ("ru", "Cyrl", "ru"),
            ("el", "Grek", "el"),
            ("ar", "Arab", "ar"),
            ("he", "Hebr", "he"),
            ("hi", "Deva", "hi"),
            ("zh", "Hans", "zh"),
            ("zh-Hant", "Hant", "zh"),
            ("zh-TW", "Hant", "zh"),
            ("ja", "Jpan", "ja"),
            ("ko", "Kore", "ko"),
            ("sr-Latn", "Latn", "sr"),
            ("xx", "Latn", "xx"),
        ] {
            let language_id = rt.nsstring(language);
            let ortho = obj(send_class(
                &mut rt,
                "NSOrthography",
                "defaultOrthographyForLanguage:",
                &[objv(language_id)],
            ));
            assert_eq!(
                { let id = field(&mut rt, ortho, "dominantScript"); text(&rt, id) },
                script,
                "{language}"
            );
            assert_eq!(
                { let id = field(&mut rt, ortho, "dominantLanguage"); text(&rt, id) },
                dominant,
                "{language}"
            );
            assert_eq!(
                { let id = field(&mut rt, ortho, "allScripts"); texts(&rt, id) },
                vec![script],
                "{language}"
            );
        }
        assert_eq!(
            send_class(&mut rt, "NSOrthography", "supportsSecureCoding", &[]),
            FoundationValue::Bool(true)
        );

        // Plain init is the English Latin orthography;
        // re-init replaces script and map, and a dominant
        // script outside the map has no dominant language.
        let plain = rt.alloc_default("NSOrthography").unwrap();
        let plain = obj(send(&mut rt, "NSOrthography", "init", plain, &[]));
        assert_eq!({ let id = field(&mut rt, plain, "dominantScript"); text(&rt, id) }, "Latn");
        assert_eq!({ let id = field(&mut rt, plain, "dominantLanguage"); text(&rt, id) }, "en");
        let arab_id = rt.nsstring("Arab");
        let cyrl_key = rt.nsstring("Cyrl");
        let ru = strings(&mut rt, &["ru"]);
        let map = rt.nsdictionary(&[(cyrl_key, ru)]).unwrap();
        let plain = obj(send(
            &mut rt,
            "NSOrthography",
            "initWithDominantScript:languageMap:",
            plain,
            &[objv(arab_id), objv(map)],
        ));
        assert_eq!({ let id = field(&mut rt, plain, "dominantScript"); text(&rt, id) }, "Arab");
        assert_eq!(
            send(&mut rt, "NSOrthography", "dominantLanguage", plain, &[]),
            FoundationValue::Null
        );
        assert_eq!(
            { let id = field(&mut rt, plain, "allScripts"); texts(&rt, id) },
            vec!["Cyrl"]
        );

        // Nil or wrong-type arguments raise
        // NSInvalidArgumentException, including a map
        // whose values are not string arrays.
        let latn = rt.nsstring("Latn");
        let empty_map = rt.nsdictionary(&[]).unwrap();
        for args in [
            vec![FoundationValue::Null, objv(empty_map)],
            vec![objv(latn), FoundationValue::Null],
        ] {
            let e = rt
                .send_class_message(
                    "NSOrthography",
                    "orthographyWithDominantScript:languageMap:",
                    &args,
                )
                .unwrap_err();
            assert_eq!(domain(&e), "NSInvalidArgumentException");
        }
        let number = rt.nsnumber_int(3);
        let e = rt
            .send_class_message(
                "NSOrthography",
                "defaultOrthographyForLanguage:",
                &[objv(number)],
            )
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        let e = rt
            .send_class_message(
                "NSOrthography",
                "defaultOrthographyForLanguage:",
                &[FoundationValue::Null],
            )
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        let bad_value = rt.nsstring("en");
        let bad_map = rt.nsdictionary(&[(latn, bad_value)]).unwrap();
        let e = rt
            .send_class_message(
                "NSOrthography",
                "orthographyWithDominantScript:languageMap:",
                &[objv(latn), objv(bad_map)],
            )
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        let e = rt
            .send_message(
                "NSOrthography",
                "languagesForScript:",
                ortho,
                &[FoundationValue::Null],
            )
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");

        // Keyed archive round-trip keeps script and map.
        let data = obj(send_class(
            &mut rt,
            "NSKeyedArchiver",
            "archivedDataWithRootObject:",
            &[objv(ortho)],
        ));
        let restored = obj(send_class(
            &mut rt,
            "NSKeyedUnarchiver",
            "unarchiveObjectWithData:",
            &[objv(data)],
        ));
        assert_eq!(rt.class_name_of(restored).unwrap(), "NSOrthography");
        assert!(rt.objects_equal(ortho, restored));
        assert_eq!(
            { let id = field(&mut rt, restored, "dominantLanguage"); text(&rt, id) },
            "en"
        );
    }

    #[test]
    fn linguistic_tagger_schemes_tags_and_edges() {
        let mut rt = FoundationRuntime::new();
        let domain = |e: &FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain.clone(),
            other => format!("{other:?}"),
        };
        let objv = |id: ObjectId| FoundationValue::Object(id);
        let texts = |rt: &FoundationRuntime, id: ObjectId| -> Vec<String> {
            rt.bridge_array_items(id)
                .iter()
                .map(|item| text(rt, *item))
                .collect()
        };
        let range = |location: u64, length: u64| FoundationValue::Range {
            location,
            length,
        };
        const SCHEMES: [&str; 7] = [
            "NSLinguisticTagSchemeTokenType",
            "NSLinguisticTagSchemeLexicalClass",
            "NSLinguisticTagSchemeNameType",
            "NSLinguisticTagSchemeNameTypeOrLexicalClass",
            "NSLinguisticTagSchemeLemma",
            "NSLinguisticTagSchemeLanguage",
            "NSLinguisticTagSchemeScript",
        ];
        let scheme_ids: Vec<ObjectId> =
            SCHEMES.iter().map(|name| rt.nsstring(name)).collect();
        let schemes = rt.nsarray(&scheme_ids);
        let make_tagger = |rt: &mut FoundationRuntime, schemes: ObjectId| {
            let tagger = rt.alloc_default("NSLinguisticTagger").unwrap();
            obj(send(
                rt,
                "NSLinguisticTagger",
                "initWithTagSchemes:options:",
                tagger,
                &[objv(schemes), FoundationValue::Int(0)],
            ))
        };
        let set_text = |rt: &mut FoundationRuntime, tagger: ObjectId, value: &str| {
            let id = rt.nsstring(value);
            send(
                rt,
                "NSLinguisticTagger",
                "setString:",
                tagger,
                &[objv(id)],
            );
        };
        let tags_in = |rt: &mut FoundationRuntime,
                       tagger: ObjectId,
                       scheme: &str,
                       options: i64,
                       length: u64| {
            let scheme_id = rt.nsstring(scheme);
            let id = obj(send(
                rt,
                "NSLinguisticTagger",
                "tagsInRange:scheme:options:tokenRanges:",
                tagger,
                &[
                    range(0, length),
                    objv(scheme_id),
                    FoundationValue::Int(options),
                    FoundationValue::GuestAddr(0),
                ],
            ));
            texts(rt, id)
        };

        // Available schemes by unit and language.
        let en = rt.nsstring("en");
        let word_en = obj(send_class(
            &mut rt,
            "NSLinguisticTagger",
            "availableTagSchemesForUnit:language:",
            &[FoundationValue::Int(0), objv(en)],
        ));
        assert_eq!(texts(&rt, word_en), SCHEMES);
        let sentence_en = obj(send_class(
            &mut rt,
            "NSLinguisticTagger",
            "availableTagSchemesForUnit:language:",
            &[FoundationValue::Int(1), objv(en)],
        ));
        assert_eq!(
            texts(&rt, sentence_en),
            vec![
                "NSLinguisticTagSchemeLanguage",
                "NSLinguisticTagSchemeScript"
            ]
        );
        let zh = rt.nsstring("zh");
        let word_zh = obj(send_class(
            &mut rt,
            "NSLinguisticTagger",
            "availableTagSchemesForUnit:language:",
            &[FoundationValue::Int(0), objv(zh)],
        ));
        assert_eq!(texts(&rt, word_zh).len(), 4);
        assert_eq!(foundation_superclass("NSLinguisticTagger"), Some("NSObject"));

        // Lexical, name and lemma tags with omit options.
        let tagger = make_tagger(&mut rt, schemes);
        assert_eq!(rt.class_name_of(tagger).unwrap(), "NSLinguisticTagger");
        let body = "The quick brown fox jumps over 42 lazy dogs. \
                    Mary Smith lives in New York City!";
        set_text(&mut rt, tagger, body);
        let length = body.encode_utf16().count() as u64;
        assert_eq!(length, 79);
        assert_eq!(
            tags_in(&mut rt, tagger, SCHEMES[1], 6, length),
            vec![
                "Determiner", "Adjective", "Adjective", "Noun", "Verb",
                "Preposition", "Number", "Adjective", "Noun", "Noun",
                "Noun", "Verb", "Preposition", "Adjective", "Noun", "Noun",
            ]
        );
        assert_eq!(
            tags_in(&mut rt, tagger, SCHEMES[3], 6, length),
            vec![
                "Determiner", "Adjective", "Adjective", "Noun", "Verb",
                "Preposition", "Number", "Adjective", "Noun",
                "PersonalName", "PersonalName", "Verb", "Preposition",
                "Adjective", "PersonalName", "PlaceName",
            ]
        );
        assert_eq!(
            tags_in(&mut rt, tagger, SCHEMES[2], 0, length),
            vec!["PersonalName", "PersonalName", "PersonalName", "PlaceName"]
        );
        // JoinNames merges consecutive names into one entry.
        assert_eq!(
            tags_in(&mut rt, tagger, SCHEMES[2], 16, length).len(),
            2
        );
        let entries = rt
            .tagger_tags(tagger, (0, length), 0, SCHEMES[2], 16)
            .unwrap();
        assert_eq!(entries[0].range, (45, 10));
        assert_eq!(entries[1].range, (69, 9));
        assert_eq!(entries[0].sentence_range, (45, 34));

        // Tag at index and possible tags through the
        // bridge helpers, with exact ranges.
        let (tag, token, sentence) = rt
            .tagger_tag_at(tagger, 16, 0, SCHEMES[1])
            .unwrap()
            .unwrap();
        assert_eq!(tag, "Noun");
        assert_eq!(token, (16, 3));
        assert_eq!(sentence, (0, 45));
        let (possible, token, _) = rt
            .tagger_possible_tags(tagger, 20, SCHEMES[1])
            .unwrap()
            .unwrap();
        assert_eq!(possible[0].0, "Verb");
        assert!(possible[0].1 > 0.5);
        assert_eq!(token, (20, 5));
        // Name type on a non-name answers nil.
        assert!(rt
            .tagger_tag_at(tagger, 16, 0, SCHEMES[2])
            .unwrap()
            .is_none());

        // Sentence/token ranges and dominant language.
        assert_eq!(
            send(
                &mut rt,
                "NSLinguisticTagger",
                "sentenceRangeForRange:",
                tagger,
                &[range(50, 5)],
            ),
            range(45, 34)
        );
        assert_eq!(
            send(
                &mut rt,
                "NSLinguisticTagger",
                "tokenRangeAtIndex:unit:",
                tagger,
                &[FoundationValue::Int(46), FoundationValue::Int(1)],
            ),
            range(45, 34)
        );
        let dominant = obj(send(
            &mut rt,
            "NSLinguisticTagger",
            "dominantLanguage",
            tagger,
            &[],
        ));
        assert_eq!(text(&rt, dominant), "en");
        let orthography = obj(send(
            &mut rt,
            "NSLinguisticTagger",
            "orthography",
            tagger,
            &[],
        ));
        let script = obj(send(
            &mut rt,
            "NSOrthography",
            "dominantScript",
            orthography,
            &[],
        ));
        assert_eq!(text(&rt, script), "Latn");

        // Class spellings: lemma tags, tag at index,
        // dominant language by script and stopwords.
        let lemma_text = rt.nsstring("The children went running.");
        let lemma_scheme = rt.nsstring(SCHEMES[4]);
        let lemmas = obj(send_class(
            &mut rt,
            "NSLinguisticTagger",
            "tagsForString:range:unit:scheme:options:orthography:tokenRanges:",
            &[
                objv(lemma_text),
                range(0, 26),
                FoundationValue::Int(0),
                objv(lemma_scheme),
                FoundationValue::Int(6),
                FoundationValue::Null,
                FoundationValue::GuestAddr(0),
            ],
        ));
        assert_eq!(texts(&rt, lemmas), vec!["the", "child", "go", "run"]);
        for (value, language) in [
            ("Le chat est dans la maison et le chien est dans le jardin", "fr"),
            ("El perro y el gato estan en la casa con los ninos", "es"),
            ("Привет мир", "ru"),
            ("こんにちは世界", "ja"),
            ("你好世界", "zh"),
            ("안녕하세요", "ko"),
            ("Γειά σου κόσμε", "el"),
        ] {
            let id = rt.nsstring(value);
            let found = obj(send_class(
                &mut rt,
                "NSLinguisticTagger",
                "dominantLanguageForString:",
                &[objv(id)],
            ));
            assert_eq!(text(&rt, found), language, "{value}");
        }
        for value in ["", "12345", "  "] {
            let id = rt.nsstring(value);
            assert_eq!(
                send_class(
                    &mut rt,
                    "NSLinguisticTagger",
                    "dominantLanguageForString:",
                    &[objv(id)],
                ),
                FoundationValue::Null,
                "{value:?}"
            );
        }

        // Orthography ranged set and at-index answers.
        let fr = rt.nsstring("fr");
        let french = obj(send_class(
            &mut rt,
            "NSOrthography",
            "defaultOrthographyForLanguage:",
            &[objv(fr)],
        ));
        send(
            &mut rt,
            "NSLinguisticTagger",
            "setOrthography:range:",
            tagger,
            &[objv(french), range(45, 34)],
        );
        let (at, effective) = rt
            .tagger_orthography_at(tagger, 50, "orthographyAtIndex:effectiveRange:")
            .unwrap();
        assert_eq!(effective, (45, 34));
        let at_language = obj(send(
            &mut rt,
            "NSOrthography",
            "dominantLanguage",
            at,
            &[],
        ));
        assert_eq!(text(&rt, at_language), "fr");
        let (at, effective) = rt
            .tagger_orthography_at(tagger, 0, "orthographyAtIndex:effectiveRange:")
            .unwrap();
        assert_eq!(effective, (0, 79));
        let at_language = obj(send(
            &mut rt,
            "NSOrthography",
            "dominantLanguage",
            at,
            &[],
        ));
        assert_eq!(text(&rt, at_language), "en");

        // Plain init, re-init, nil string clears.
        let plain = rt.alloc_default("NSLinguisticTagger").unwrap();
        let plain = obj(send(&mut rt, "NSLinguisticTagger", "init", plain, &[]));
        assert_eq!(
            send(&mut rt, "NSLinguisticTagger", "string", plain, &[]),
            FoundationValue::Null
        );
        assert_eq!(
            send(&mut rt, "NSLinguisticTagger", "dominantLanguage", plain, &[]),
            FoundationValue::Null
        );
        set_text(&mut rt, plain, "Dogs");
        send(
            &mut rt,
            "NSLinguisticTagger",
            "setString:",
            plain,
            &[FoundationValue::Null],
        );
        assert_eq!(
            send(&mut rt, "NSLinguisticTagger", "string", plain, &[]),
            FoundationValue::Null
        );

        // Exceptions: nil/wrong-type/unknown scheme and a
        // scheme not specified at initialization raise
        // NSInvalidArgumentException; index/range past the
        // end raise NSRangeException.
        let e = rt
            .send_class_message(
                "NSLinguisticTagger",
                "dominantLanguageForString:",
                &[FoundationValue::Null],
            )
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        let number = rt.nsnumber_int(3);
        let e = rt
            .send_class_message(
                "NSLinguisticTagger",
                "availableTagSchemesForUnit:language:",
                &[FoundationValue::Int(0), objv(number)],
            )
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        let e = rt
            .send_class_message(
                "NSLinguisticTagger",
                "availableTagSchemesForUnit:language:",
                &[FoundationValue::Int(9), objv(en)],
            )
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        let bogus = rt.nsstring("NSLinguisticTagSchemeBogus");
        let bogus_schemes = {
            let ids = [bogus];
            rt.nsarray(&ids)
        };
        let fresh = rt.alloc_default("NSLinguisticTagger").unwrap();
        let e = rt
            .send_message(
                "NSLinguisticTagger",
                "initWithTagSchemes:options:",
                fresh,
                &[objv(bogus_schemes), FoundationValue::Int(0)],
            )
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        let lemma_only = {
            let id = rt.nsstring(SCHEMES[4]);
            rt.nsarray(&[id])
        };
        let narrow = make_tagger(&mut rt, lemma_only);
        set_text(&mut rt, narrow, "Hello world");
        let lexical = rt.nsstring(SCHEMES[1]);
        let e = rt
            .send_message(
                "NSLinguisticTagger",
                "tagAtIndex:scheme:tokenRange:",
                narrow,
                &[
                    FoundationValue::Int(0),
                    objv(lexical),
                    FoundationValue::GuestAddr(0),
                ],
            )
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        let e = rt
            .send_message(
                "NSLinguisticTagger",
                "setString:",
                narrow,
                &[objv(number)],
            )
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        let e = rt
            .send_message(
                "NSLinguisticTagger",
                "setOrthography:",
                narrow,
                &[objv(number)],
            )
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        let lemma = rt.nsstring(SCHEMES[4]);
        let e = rt
            .send_message(
                "NSLinguisticTagger",
                "tagAtIndex:scheme:tokenRange:",
                narrow,
                &[
                    FoundationValue::Int(99),
                    objv(lemma),
                    FoundationValue::GuestAddr(0),
                ],
            )
            .unwrap_err();
        assert_eq!(domain(&e), "NSRangeException");
        let e = rt
            .send_message(
                "NSLinguisticTagger",
                "tagsInRange:scheme:options:tokenRanges:",
                narrow,
                &[
                    range(0, 99),
                    objv(lemma),
                    FoundationValue::Int(0),
                    FoundationValue::GuestAddr(0),
                ],
            )
            .unwrap_err();
        assert_eq!(domain(&e), "NSRangeException");
        let e = rt
            .send_message(
                "NSLinguisticTagger",
                "sentenceRangeForRange:",
                narrow,
                &[range(0, 99)],
            )
            .unwrap_err();
        assert_eq!(domain(&e), "NSRangeException");
    }

    #[test]
    fn hash_map_pointer_table_edges() {
        let mut rt = FoundationRuntime::new();
        let domain = |e: &FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain.clone(),
            other => format!("{other:?}"),
        };
        let a = rt.nsstring("alpha");
        let a2 = rt.nsstring("alpha");
        let b = rt.nsstring("beta");
        let c = rt.nsstring("gamma");
        let objv = |id: ObjectId| FoundationValue::Object(id);
        // NSHashTable: duplicate equal add keeps count
        // and the first instance, Swift aliases add:/
        // contains:/remove: are real, member: answers
        // the stored instance, contains/member of nil
        // answer NO/nil, add/remove of nil raise
        // NSInvalidArgumentException, anyObject is nil
        // when empty, allObjects/setRepresentation/
        // enumerator snapshot the members.
        let hash = obj(send_class(&mut rt, "NSHashTable", "weakObjects", &[]));
        assert_eq!(send(&mut rt, "NSHashTable", "count", hash, &[]), FoundationValue::Int(0));
        assert_eq!(send(&mut rt, "NSHashTable", "anyObject", hash, &[]), FoundationValue::Null);
        send(&mut rt, "NSHashTable", "addObject:", hash, &[objv(a)]);
        send(&mut rt, "NSHashTable", "add:", hash, &[objv(a2)]);
        send(&mut rt, "NSHashTable", "addObject:", hash, &[objv(b)]);
        assert_eq!(send(&mut rt, "NSHashTable", "count", hash, &[]), FoundationValue::Int(2));
        assert_eq!(send(&mut rt, "NSHashTable", "member:", hash, &[objv(a2)]), objv(a));
        assert_eq!(
            send(&mut rt, "NSHashTable", "contains:", hash, &[objv(b)]),
            FoundationValue::Bool(true)
        );
        assert_eq!(
            send(&mut rt, "NSHashTable", "containsObject:", hash, &[objv(c)]),
            FoundationValue::Bool(false)
        );
        assert_eq!(
            send(&mut rt, "NSHashTable", "containsObject:", hash, &[FoundationValue::Null]),
            FoundationValue::Bool(false)
        );
        assert_eq!(
            send(&mut rt, "NSHashTable", "member:", hash, &[FoundationValue::Null]),
            FoundationValue::Null
        );
        let e = rt.send_message("NSHashTable", "addObject:", hash, &[FoundationValue::Null]).unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        let e = rt.send_message("NSHashTable", "remove:", hash, &[FoundationValue::Null]).unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        let all = obj(send(&mut rt, "NSHashTable", "allObjects", hash, &[]));
        assert_eq!(rt.bridge_array_items(all), vec![a, b]);
        let set = obj(send(&mut rt, "NSHashTable", "setRepresentation", hash, &[]));
        assert_eq!(rt.bridge_set_items(set).len(), 2);
        let pf = obj(send(&mut rt, "NSHashTable", "pointerFunctions", hash, &[]));
        assert_eq!(
            send(&mut rt, "NSPointerFunctions", "memoryType", pf, &[]),
            FoundationValue::Int(1)
        );
        assert_eq!(
            send(&mut rt, "NSPointerFunctions", "usesWeakReadAndWriteBarriers", pf, &[]),
            FoundationValue::Bool(true)
        );
        // Set algebra through both spellings; nil and
        // wrong-class operands raise, except equality
        // which answers NO.
        let other = obj(send_class(&mut rt, "NSHashTable", "hashTableWithOptions:", &[FoundationValue::Int(0)]));
        send(&mut rt, "NSHashTable", "addObject:", other, &[objv(b)]);
        send(&mut rt, "NSHashTable", "addObject:", other, &[objv(c)]);
        assert_eq!(
            send(&mut rt, "NSHashTable", "intersects:", hash, &[objv(other)]),
            FoundationValue::Bool(true)
        );
        assert_eq!(
            send(&mut rt, "NSHashTable", "isSubsetOfHashTable:", hash, &[objv(other)]),
            FoundationValue::Bool(false)
        );
        assert_eq!(
            send(&mut rt, "NSHashTable", "isEqualTo:", hash, &[FoundationValue::Null]),
            FoundationValue::Bool(false)
        );
        let e = rt.send_message("NSHashTable", "union:", hash, &[FoundationValue::Null]).unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        let e = rt.send_message("NSHashTable", "minusHashTable:", hash, &[objv(a)]).unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        send(&mut rt, "NSHashTable", "unionHashTable:", hash, &[objv(other)]);
        assert_eq!(send(&mut rt, "NSHashTable", "count", hash, &[]), FoundationValue::Int(3));
        send(&mut rt, "NSHashTable", "minus:", hash, &[objv(other)]);
        assert_eq!(send(&mut rt, "NSHashTable", "count", hash, &[]), FoundationValue::Int(1));
        assert_eq!(send(&mut rt, "NSHashTable", "anyObject", hash, &[]), objv(a));
        send(&mut rt, "NSHashTable", "intersect:", hash, &[objv(other)]);
        assert_eq!(send(&mut rt, "NSHashTable", "count", hash, &[]), FoundationValue::Int(0));
        // initWithOptions: resets members and options;
        // initWithPointerFunctions:capacity: reads the
        // functions options, nil raises.
        send(&mut rt, "NSHashTable", "addObject:", hash, &[objv(a)]);
        send(&mut rt, "NSHashTable", "initWithOptions:", hash, &[FoundationValue::Int(0)]);
        assert_eq!(send(&mut rt, "NSHashTable", "count", hash, &[]), FoundationValue::Int(0));
        let weak_pf = obj(send_class(
            &mut rt,
            "NSPointerFunctions",
            "pointerFunctionsWithOptions:",
            &[FoundationValue::Int(1 | (2 << 8))],
        ));
        send(&mut rt, "NSHashTable", "initWithPointerFunctions:capacity:", hash, &[objv(weak_pf), FoundationValue::Int(4)]);
        let pf = obj(send(&mut rt, "NSHashTable", "pointerFunctions", hash, &[]));
        assert_eq!(
            send(&mut rt, "NSPointerFunctions", "personality", pf, &[]),
            FoundationValue::Int(2)
        );
        let e = rt
            .send_message("NSHashTable", "initWithPointerFunctions:capacity:", hash, &[FoundationValue::Null, FoundationValue::Int(0)])
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        // NSMapTable: overwrite keeps count, nil object
        // removes, nil key raises on every keyed
        // selector, missing key answers nil, removing
        // a missing key is a no-op, dictionary
        // representation and enumerators snapshot,
        // key/value pointer functions follow the
        // factory sides.
        let map = obj(send_class(&mut rt, "NSMapTable", "weakToStrongObjects", &[]));
        let kpf = obj(send(&mut rt, "NSMapTable", "keyPointerFunctions", map, &[]));
        assert_eq!(
            send(&mut rt, "NSPointerFunctions", "memoryType", kpf, &[]),
            FoundationValue::Int(1)
        );
        let vpf = obj(send(&mut rt, "NSMapTable", "valuePointerFunctions", map, &[]));
        assert_eq!(
            send(&mut rt, "NSPointerFunctions", "memoryType", vpf, &[]),
            FoundationValue::Int(0)
        );
        assert_eq!(
            send(&mut rt, "NSPointerFunctions", "usesStrongWriteBarrier", vpf, &[]),
            FoundationValue::Bool(true)
        );
        send(&mut rt, "NSMapTable", "setObject:forKey:", map, &[objv(a), objv(b)]);
        send(&mut rt, "NSMapTable", "setObject:forKey:", map, &[objv(c), objv(b)]);
        assert_eq!(send(&mut rt, "NSMapTable", "count", map, &[]), FoundationValue::Int(1));
        assert_eq!(send(&mut rt, "NSMapTable", "objectForKey:", map, &[objv(b)]), objv(c));
        assert_eq!(send(&mut rt, "NSMapTable", "objectForKey:", map, &[objv(a)]), FoundationValue::Null);
        send(&mut rt, "NSMapTable", "setObject:forKey:", map, &[objv(a), objv(c)]);
        let dict = obj(send(&mut rt, "NSMapTable", "dictionaryRepresentation", map, &[]));
        assert_eq!(send(&mut rt, "NSDictionary", "count", dict, &[]), FoundationValue::Int(2));
        let keys = obj(send(&mut rt, "NSMapTable", "keyEnumerator", map, &[]));
        assert_eq!(send(&mut rt, "NSEnumerator", "nextObject", keys, &[]), objv(b));
        send(&mut rt, "NSMapTable", "removeObjectForKey:", map, &[objv(a)]);
        assert_eq!(send(&mut rt, "NSMapTable", "count", map, &[]), FoundationValue::Int(2));
        send(&mut rt, "NSMapTable", "setObject:forKey:", map, &[FoundationValue::Null, objv(b)]);
        assert_eq!(send(&mut rt, "NSMapTable", "count", map, &[]), FoundationValue::Int(1));
        for selector in ["objectForKey:", "removeObjectForKey:"] {
            let e = rt.send_message("NSMapTable", selector, map, &[FoundationValue::Null]).unwrap_err();
            assert_eq!(domain(&e), "NSInvalidArgumentException", "{selector}");
        }
        let e = rt
            .send_message("NSMapTable", "setObject:forKey:", map, &[objv(a), FoundationValue::Null])
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        // initWithKeyOptions:valueOptions: resets;
        // pointer-functions init reads both sides.
        send(&mut rt, "NSMapTable", "initWithKeyOptions:valueOptions:", map, &[FoundationValue::Int(0), FoundationValue::Int(1)]);
        assert_eq!(send(&mut rt, "NSMapTable", "count", map, &[]), FoundationValue::Int(0));
        let vpf = obj(send(&mut rt, "NSMapTable", "valuePointerFunctions", map, &[]));
        assert_eq!(
            send(&mut rt, "NSPointerFunctions", "memoryType", vpf, &[]),
            FoundationValue::Int(1)
        );
        send(
            &mut rt,
            "NSMapTable",
            "initWithKeyPointerFunctions:valuePointerFunctions:capacity:",
            map,
            &[objv(weak_pf), objv(weak_pf), FoundationValue::Int(2)],
        );
        let kpf = obj(send(&mut rt, "NSMapTable", "keyPointerFunctions", map, &[]));
        assert_eq!(
            send(&mut rt, "NSPointerFunctions", "personality", kpf, &[]),
            FoundationValue::Int(2)
        );
        // NSPointerArray: NULL slots count, allObjects
        // skips them, compact drops them, setCount:
        // pads with NULL and truncates, insert at
        // count appends, out-of-range pointerAt:/
        // insert/remove/replace raise NSRangeException,
        // replace with NULL clears the slot, Swift
        // aliases are real, pointerFunctions follow
        // the factory.
        let pa = obj(send_class(&mut rt, "NSPointerArray", "weakObjects", &[]));
        let pf = obj(send(&mut rt, "NSPointerArray", "pointerFunctions", pa, &[]));
        assert_eq!(
            send(&mut rt, "NSPointerFunctions", "memoryType", pf, &[]),
            FoundationValue::Int(1)
        );
        send(&mut rt, "NSPointerArray", "addPointer:", pa, &[FoundationValue::GuestAddr(0x1000)]);
        send(&mut rt, "NSPointerArray", "addPointer:", pa, &[FoundationValue::GuestAddr(0)]);
        send(&mut rt, "NSPointerArray", "insertPointer:at:", pa, &[FoundationValue::GuestAddr(0x2000), FoundationValue::Int(2)]);
        assert_eq!(send(&mut rt, "NSPointerArray", "count", pa, &[]), FoundationValue::Int(3));
        assert_eq!(
            send(&mut rt, "NSPointerArray", "pointerAt:", pa, &[FoundationValue::Int(0)]),
            FoundationValue::GuestAddr(0x1000)
        );
        assert_eq!(
            send(&mut rt, "NSPointerArray", "pointerAtIndex:", pa, &[FoundationValue::Int(1)]),
            FoundationValue::GuestAddr(0)
        );
        let all = obj(send(&mut rt, "NSPointerArray", "allObjects", pa, &[]));
        assert_eq!(rt.bridge_array_items(all).len(), 2);
        send(&mut rt, "NSPointerArray", "compact", pa, &[]);
        assert_eq!(send(&mut rt, "NSPointerArray", "count", pa, &[]), FoundationValue::Int(2));
        send(&mut rt, "NSPointerArray", "setCount:", pa, &[FoundationValue::Int(4)]);
        assert_eq!(
            send(&mut rt, "NSPointerArray", "pointerAtIndex:", pa, &[FoundationValue::Int(3)]),
            FoundationValue::GuestAddr(0)
        );
        send(&mut rt, "NSPointerArray", "replacePointerAt:withPointer:", pa, &[FoundationValue::Int(0), FoundationValue::GuestAddr(0)]);
        let all = obj(send(&mut rt, "NSPointerArray", "allObjects", pa, &[]));
        assert_eq!(rt.bridge_array_items(all).len(), 1);
        send(&mut rt, "NSPointerArray", "setCount:", pa, &[FoundationValue::Int(1)]);
        assert_eq!(send(&mut rt, "NSPointerArray", "count", pa, &[]), FoundationValue::Int(1));
        for (selector, args) in [
            ("pointerAtIndex:", vec![FoundationValue::Int(1)]),
            ("pointerAt:", vec![FoundationValue::Int(-1)]),
            ("removePointerAt:", vec![FoundationValue::Int(5)]),
            (
                "insertPointer:atIndex:",
                vec![FoundationValue::GuestAddr(0x3000), FoundationValue::Int(3)],
            ),
            (
                "replacePointerAtIndex:withPointer:",
                vec![FoundationValue::Int(2), FoundationValue::GuestAddr(0x3000)],
            ),
        ] {
            let e = rt.send_message("NSPointerArray", selector, pa, &args).unwrap_err();
            assert_eq!(domain(&e), "NSRangeException", "{selector}");
        }
        send(&mut rt, "NSPointerArray", "removePointerAtIndex:", pa, &[FoundationValue::Int(0)]);
        assert_eq!(send(&mut rt, "NSPointerArray", "count", pa, &[]), FoundationValue::Int(0));
        // initWithPointerFunctions: resets and reads
        // options; the options factory stores them.
        send(&mut rt, "NSPointerArray", "initWithPointerFunctions:", pa, &[objv(weak_pf)]);
        let pf = obj(send(&mut rt, "NSPointerArray", "pointerFunctions", pa, &[]));
        assert_eq!(
            send(&mut rt, "NSPointerFunctions", "personality", pf, &[]),
            FoundationValue::Int(2)
        );
        let e = rt
            .send_message("NSPointerArray", "initWithPointerFunctions:", pa, &[FoundationValue::Null])
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
    }

    #[test]
    fn lock_condition_family_edges() {
        let mut rt = FoundationRuntime::new();
        let date = rt.alloc_default("NSDate").unwrap();
        let past = FoundationValue::Object(date);
        let domain = |e: &FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain.clone(),
            other => format!("{other:?}"),
        };
        // NSLock: tryLock contention, free lockBefore:
        // alias acquires past the deadline, held lock
        // times out, nil/non-date deadline raises
        // NSInvalidArgumentException, double lock and
        // extra unlock raise NSLockException, name
        // defaults nil, round-trips, clears on nil.
        let lock = rt.alloc_default("NSLock").unwrap();
        assert_eq!(send(&mut rt, "NSLock", "name", lock, &[]), FoundationValue::Null);
        let name = rt.nsstring("gate-lock");
        send(&mut rt, "NSLock", "setName:", lock, &[FoundationValue::Object(name)]);
        let got = send(&mut rt, "NSLock", "name", lock, &[]);
        assert_eq!(strval(&rt, got), "gate-lock");
        assert_eq!(send(&mut rt, "NSLock", "try", lock, &[]), FoundationValue::Bool(true));
        assert_eq!(send(&mut rt, "NSLock", "tryLock", lock, &[]), FoundationValue::Bool(false));
        assert_eq!(
            send(&mut rt, "NSLock", "lockBeforeDate:", lock, &[past.clone()]),
            FoundationValue::Bool(false)
        );
        let e = rt.send_message("NSLock", "lock", lock, &[]).unwrap_err();
        assert_eq!(domain(&e), "NSLockException");
        send(&mut rt, "NSLock", "unlock", lock, &[]);
        assert_eq!(
            send(&mut rt, "NSLock", "lockBefore:", lock, &[past.clone()]),
            FoundationValue::Bool(true)
        );
        send(&mut rt, "NSLock", "unlock", lock, &[]);
        let e = rt
            .send_message("NSLock", "lockBeforeDate:", lock, &[FoundationValue::Null])
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        let word = rt.nsstring("not-a-date");
        let e = rt
            .send_message("NSLock", "lockBefore:", lock, &[FoundationValue::Object(word)])
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        let e = rt.send_message("NSLock", "unlock", lock, &[]).unwrap_err();
        assert_eq!(domain(&e), "NSLockException");
        send(&mut rt, "NSLock", "setName:", lock, &[FoundationValue::Null]);
        assert_eq!(send(&mut rt, "NSLock", "name", lock, &[]), FoundationValue::Null);
        // NSRecursiveLock counts nested holds, try and
        // lockBefore: included; extra unlock raises.
        let rlock = rt.alloc_default("NSRecursiveLock").unwrap();
        send(&mut rt, "NSRecursiveLock", "lock", rlock, &[]);
        send(&mut rt, "NSRecursiveLock", "lock", rlock, &[]);
        assert_eq!(
            send(&mut rt, "NSRecursiveLock", "try", rlock, &[]),
            FoundationValue::Bool(true)
        );
        assert_eq!(
            send(&mut rt, "NSRecursiveLock", "lockBefore:", rlock, &[past.clone()]),
            FoundationValue::Bool(true)
        );
        for _ in 0..4 {
            send(&mut rt, "NSRecursiveLock", "unlock", rlock, &[]);
        }
        let e = rt.send_message("NSRecursiveLock", "unlock", rlock, &[]).unwrap_err();
        assert_eq!(domain(&e), "NSLockException");
        // NSCondition: wait and waitUntil: without the
        // lock raise NSLockException; held, waitUntil:
        // times out NO keeping the lock (one unlock
        // then frees it), wait returns holding it,
        // signal/broadcast need no lock, nil deadline
        // raises NSInvalidArgumentException.
        let cond = rt.alloc_default("NSCondition").unwrap();
        let e = rt.send_message("NSCondition", "wait", cond, &[]).unwrap_err();
        assert_eq!(domain(&e), "NSLockException");
        let e = rt
            .send_message("NSCondition", "waitUntil:", cond, &[past.clone()])
            .unwrap_err();
        assert_eq!(domain(&e), "NSLockException");
        send(&mut rt, "NSCondition", "signal", cond, &[]);
        send(&mut rt, "NSCondition", "broadcast", cond, &[]);
        send(&mut rt, "NSCondition", "lock", cond, &[]);
        assert_eq!(
            send(&mut rt, "NSCondition", "waitUntilDate:", cond, &[past.clone()]),
            FoundationValue::Bool(false)
        );
        send(&mut rt, "NSCondition", "wait", cond, &[]);
        let e = rt
            .send_message("NSCondition", "waitUntil:", cond, &[FoundationValue::Null])
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        send(&mut rt, "NSCondition", "unlock", cond, &[]);
        let e = rt.send_message("NSCondition", "wait", cond, &[]).unwrap_err();
        assert_eq!(domain(&e), "NSLockException");
        // NSConditionLock: default condition 0, init
        // sets it and preserves a name set earlier,
        // mismatch answers NO without locking on try,
        // tryLockWhenCondition: and both beforeDate:
        // spellings, unlockWithCondition: hands over,
        // lockWhenCondition: mismatch raises
        // NSConditionLockException, nil deadline
        // raises NSInvalidArgumentException.
        let clock = rt.alloc_default("NSConditionLock").unwrap();
        assert_eq!(
            send(&mut rt, "NSConditionLock", "condition", clock, &[]),
            FoundationValue::Int(0)
        );
        let cname = rt.nsstring("gate-clock");
        send(
            &mut rt,
            "NSConditionLock",
            "setName:",
            clock,
            &[FoundationValue::Object(cname)],
        );
        send(
            &mut rt,
            "NSConditionLock",
            "initWithCondition:",
            clock,
            &[FoundationValue::Int(7)],
        );
        let got = send(&mut rt, "NSConditionLock", "name", clock, &[]);
        assert_eq!(strval(&rt, got), "gate-clock");
        assert_eq!(
            send(&mut rt, "NSConditionLock", "condition", clock, &[]),
            FoundationValue::Int(7)
        );
        assert_eq!(
            send(&mut rt, "NSConditionLock", "tryLockWhenCondition:", clock, &[
                FoundationValue::Int(6)
            ]),
            FoundationValue::Bool(false)
        );
        assert_eq!(
            send(
                &mut rt,
                "NSConditionLock",
                "lockWhenCondition:before:",
                clock,
                &[FoundationValue::Int(6), past.clone()]
            ),
            FoundationValue::Bool(false)
        );
        assert_eq!(
            send(&mut rt, "NSConditionLock", "try", clock, &[]),
            FoundationValue::Bool(true)
        );
        assert_eq!(
            send(&mut rt, "NSConditionLock", "lockBefore:", clock, &[past.clone()]),
            FoundationValue::Bool(false)
        );
        send(
            &mut rt,
            "NSConditionLock",
            "unlockWithCondition:",
            clock,
            &[FoundationValue::Int(9)],
        );
        assert_eq!(
            send(&mut rt, "NSConditionLock", "condition", clock, &[]),
            FoundationValue::Int(9)
        );
        let e = rt
            .send_message("NSConditionLock", "lockWhenCondition:", clock, &[
                FoundationValue::Int(7),
            ])
            .unwrap_err();
        assert_eq!(domain(&e), "NSConditionLockException");
        send(
            &mut rt,
            "NSConditionLock",
            "lockWhenCondition:",
            clock,
            &[FoundationValue::Int(9)],
        );
        send(&mut rt, "NSConditionLock", "unlock", clock, &[]);
        let e = rt
            .send_message(
                "NSConditionLock",
                "lockWhenCondition:beforeDate:",
                clock,
                &[FoundationValue::Int(9), FoundationValue::Null],
            )
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
    }

    #[test]
    fn value_transformer_registry_builtins_and_edges() {
        let mut rt = FoundationRuntime::new();
        let class = "NSValueTransformer";
        let lookup = |rt: &mut FoundationRuntime, name: &str| {
            let key = rt.nsstring(name);
            send_class(rt, class, "valueTransformerForName:", &[
                FoundationValue::Object(key),
            ])
        };
        let names = |rt: &mut FoundationRuntime| {
            let list = obj(send_class(rt, class, "valueTransformerNames", &[]));
            rt.bridge_array_items(list)
                .iter()
                .map(|id| text(rt, *id))
                .collect::<Vec<_>>()
        };
        let bool_result = |rt: &mut FoundationRuntime,
                           transformer: ObjectId,
                           selector: &str,
                           value: FoundationValue| {
            let out = obj(send(rt, class, selector, transformer, &[value]));
            match send(rt, "NSNumber", "boolValue", out, &[]) {
                FoundationValue::Bool(b) => b,
                other => panic!("boolValue: {other:?}"),
            }
        };
        let yes = rt.alloc(FoundationObject::Number(NumberValue::Bool(true)));
        let no = rt.alloc(FoundationObject::Number(NumberValue::Bool(false)));
        let two = rt.nsnumber_int(2);

        // Names start as the six builtins, no duplicates.
        let initial = names(&mut rt);
        assert_eq!(initial.len(), 6, "{initial:?}");
        for builtin in [
            "NSNegateBooleanTransformer",
            "NSIsNilTransformer",
            "NSIsNotNilTransformer",
            "NSUnarchiveFromDataTransformer",
            "NSKeyedUnarchiveFromDataTransformer",
            "NSSecureUnarchiveFromDataTransformer",
        ] {
            assert!(initial.iter().any(|n| n == builtin), "{builtin}");
        }
        // Unknown and nil names answer nil.
        assert_eq!(lookup(&mut rt, "GateNoSuchTransformer"), FoundationValue::Null);
        assert_eq!(
            send_class(&mut rt, class, "valueTransformerForName:", &[
                FoundationValue::Null,
            ]),
            FoundationValue::Null
        );
        // Base class answers: no reverse, NSObject class.
        assert_eq!(
            send_class(&mut rt, class, "allowsReverseTransformation", &[]),
            FoundationValue::Bool(false)
        );
        let base_class = obj(send_class(&mut rt, class, "transformedValueClass", &[]));
        assert_eq!(rt.class_name_of(base_class).unwrap(), "NSObject");

        // One shared instance per builtin name.
        let negate = obj(lookup(&mut rt, "NSNegateBooleanTransformer"));
        assert_eq!(obj(lookup(&mut rt, "NSNegateBooleanTransformer")), negate);
        let is_nil = obj(lookup(&mut rt, "NSIsNilTransformer"));
        let is_not_nil = obj(lookup(&mut rt, "NSIsNotNilTransformer"));
        assert_ne!(negate, is_nil);

        // Negate reads boolValue both ways; nil is NO, so
        // nil negates to YES; strings parse like NSString.
        assert!(!bool_result(&mut rt, negate, "transformedValue:",
            FoundationValue::Object(yes)));
        assert!(bool_result(&mut rt, negate, "transformedValue:",
            FoundationValue::Object(no)));
        assert!(!bool_result(&mut rt, negate, "transformedValue:",
            FoundationValue::Object(two)));
        assert!(bool_result(&mut rt, negate, "transformedValue:",
            FoundationValue::Null));
        assert!(bool_result(&mut rt, negate, "reverseTransformedValue:",
            FoundationValue::Object(no)));
        let true_text = rt.nsstring("true");
        let zero_text = rt.nsstring("0");
        assert!(!bool_result(&mut rt, negate, "transformedValue:",
            FoundationValue::Object(true_text)));
        assert!(bool_result(&mut rt, negate, "transformedValue:",
            FoundationValue::Object(zero_text)));
        // NSNull has no boolValue: negate raises.
        let null = rt.nsnull();
        assert!(matches!(
            rt.send_message(class, "transformedValue:", negate, &[
                FoundationValue::Object(null),
            ]),
            Err(FoundationError::Cocoa { ref domain, .. })
                if domain == "NSInvalidArgumentException"));
        assert_eq!(
            send(&mut rt, class, "allowsReverseTransformation", negate, &[]),
            FoundationValue::Bool(true)
        );
        let negate_class = obj(send(&mut rt, class, "transformedValueClass", negate, &[]));
        assert_eq!(rt.class_name_of(negate_class).unwrap(), "NSNumber");
        let description = obj(send(&mut rt, class, "description", negate, &[]));
        assert!(text(&rt, description).contains("NSNegateBooleanTransformer"));

        // Is-nil distinguishes nil from NSNull and empty
        // values; neither allows reverse transformation.
        assert!(bool_result(&mut rt, is_nil, "transformedValue:",
            FoundationValue::Null));
        assert!(!bool_result(&mut rt, is_nil, "transformedValue:",
            FoundationValue::Object(null)));
        assert!(!bool_result(&mut rt, is_nil, "transformedValue:",
            FoundationValue::Object(no)));
        assert!(!bool_result(&mut rt, is_not_nil, "transformedValue:",
            FoundationValue::Null));
        assert!(bool_result(&mut rt, is_not_nil, "transformedValue:",
            FoundationValue::Object(null)));
        for transformer in [is_nil, is_not_nil] {
            assert_eq!(
                send(&mut rt, class, "allowsReverseTransformation", transformer, &[]),
                FoundationValue::Bool(false)
            );
            assert!(matches!(
                rt.send_message(class, "reverseTransformedValue:", transformer, &[
                    FoundationValue::Object(yes),
                ]),
                Err(FoundationError::Cocoa { ref domain, .. })
                    if domain == "NSInvalidArgumentException"));
        }

        // The unarchive family round-trips through data;
        // nil stays nil, non-data and corrupt data read nil.
        for name in [
            "NSUnarchiveFromDataTransformer",
            "NSKeyedUnarchiveFromDataTransformer",
            "NSSecureUnarchiveFromDataTransformer",
        ] {
            let transformer = obj(lookup(&mut rt, name));
            assert_eq!(
                send(&mut rt, class, "allowsReverseTransformation", transformer, &[]),
                FoundationValue::Bool(true)
            );
            let word = rt.nsstring("gate-transformer");
            let data = obj(send(&mut rt, class, "reverseTransformedValue:",
                transformer, &[FoundationValue::Object(word)]));
            assert_eq!(rt.class_name_of(data).unwrap(), "NSData");
            let back = obj(send(&mut rt, class, "transformedValue:",
                transformer, &[FoundationValue::Object(data)]));
            assert_eq!(text(&rt, back), "gate-transformer");
            assert_eq!(
                send(&mut rt, class, "transformedValue:", transformer, &[
                    FoundationValue::Null,
                ]),
                FoundationValue::Null
            );
            assert_eq!(
                send(&mut rt, class, "reverseTransformedValue:", transformer, &[
                    FoundationValue::Null,
                ]),
                FoundationValue::Null
            );
            assert_eq!(
                send(&mut rt, class, "transformedValue:", transformer, &[
                    FoundationValue::Object(word),
                ]),
                FoundationValue::Null
            );
            let corrupt = rt.alloc(FoundationObject::Data(vec![1, 2, 3]));
            assert_eq!(
                send(&mut rt, class, "transformedValue:", transformer, &[
                    FoundationValue::Object(corrupt),
                ]),
                FoundationValue::Null
            );
        }

        // The plain base class raises instead of passing
        // values through, forward and reverse.
        let plain = rt.alloc_default(class).unwrap();
        let _ = send(&mut rt, class, "init", plain, &[]);
        for selector in ["transformedValue:", "reverseTransformedValue:"] {
            assert!(matches!(
                rt.send_message(class, selector, plain, &[
                    FoundationValue::Object(yes),
                ]),
                Err(FoundationError::Cocoa { ref domain, .. })
                    if domain == "NSInvalidArgumentException"));
        }

        // Custom registration: exact instance back, names
        // grow once, re-registering replaces.
        let custom = rt.alloc_default(class).unwrap();
        let custom_name = rt.nsstring("GateCustomTransformer");
        let _ = send_class(&mut rt, class, "setValueTransformer:forName:", &[
            FoundationValue::Object(custom),
            FoundationValue::Object(custom_name),
        ]);
        assert_eq!(obj(lookup(&mut rt, "GateCustomTransformer")), custom);
        assert_eq!(names(&mut rt).len(), 7);
        let replacement = rt.alloc_default(class).unwrap();
        let _ = send_class(&mut rt, class, "setValueTransformer:forName:", &[
            FoundationValue::Object(replacement),
            FoundationValue::Object(custom_name),
        ]);
        assert_eq!(obj(lookup(&mut rt, "GateCustomTransformer")), replacement);
        assert_eq!(names(&mut rt).len(), 7);

        // Shadowing a builtin name serves the custom
        // instance; removing it resurfaces a builtin.
        let negate_name = rt.nsstring("NSNegateBooleanTransformer");
        let _ = send_class(&mut rt, class, "setValueTransformer:forName:", &[
            FoundationValue::Object(custom),
            FoundationValue::Object(negate_name),
        ]);
        assert_eq!(obj(lookup(&mut rt, "NSNegateBooleanTransformer")), custom);
        assert_eq!(names(&mut rt).len(), 7);
        let _ = send_class(&mut rt, class, "setValueTransformer:forName:", &[
            FoundationValue::Null,
            FoundationValue::Object(negate_name),
        ]);
        let resurfaced = obj(lookup(&mut rt, "NSNegateBooleanTransformer"));
        assert_ne!(resurfaced, custom);
        assert!(!bool_result(&mut rt, resurfaced, "transformedValue:",
            FoundationValue::Object(yes)));

        // Removing the custom name drops it from names and
        // lookup; nil names and non-transformers raise.
        let _ = send_class(&mut rt, class, "setValueTransformer:forName:", &[
            FoundationValue::Null,
            FoundationValue::Object(custom_name),
        ]);
        assert_eq!(lookup(&mut rt, "GateCustomTransformer"), FoundationValue::Null);
        assert_eq!(names(&mut rt).len(), 6);
        assert!(matches!(
            rt.send_class_message(class, "setValueTransformer:forName:", &[
                FoundationValue::Object(custom),
                FoundationValue::Null,
            ]),
            Err(FoundationError::Cocoa { ref domain, .. })
                if domain == "NSInvalidArgumentException"));
        let not_transformer = rt.nsstring("nope");
        assert!(matches!(
            rt.send_class_message(class, "setValueTransformer:forName:", &[
                FoundationValue::Object(not_transformer),
                FoundationValue::Object(custom_name),
            ]),
            Err(FoundationError::Cocoa { ref domain, .. })
                if domain == "NSInvalidArgumentException"));

        // A name matching the class itself instantiates
        // and registers a plain transformer.
        let by_class_name = obj(lookup(&mut rt, "NSValueTransformer"));
        assert_eq!(obj(lookup(&mut rt, "NSValueTransformer")), by_class_name);
        assert_eq!(names(&mut rt).len(), 7);
    }

    #[test]
    fn length_formatter_units_person_styles_and_edges() {
        let mut rt = FoundationRuntime::new();
        let fmt = rt.alloc_default("NSLengthFormatter").unwrap();
        let class = "NSLengthFormatter";
        let meters = |rt: &mut FoundationRuntime, value: f64| {
            let v = send(
                rt,
                class,
                "stringFromMeters:",
                fmt,
                &[FoundationValue::Double(value)],
            );
            text(rt, obj(v))
        };
        // Defaults: medium unit style, not person height.
        assert_eq!(
            send(&mut rt, class, "unitStyle", fmt, &[]),
            FoundationValue::Int(2)
        );
        assert_eq!(
            send(&mut rt, class, "isForPersonHeightUse", fmt, &[]),
            FoundationValue::Bool(false)
        );
        assert_eq!(
            send(&mut rt, class, "forPersonHeightUse", fmt, &[]),
            FoundationValue::Bool(false)
        );
        // Millimeters under a centimeter, centimeters
        // under a meter, meters under a kilometer,
        // kilometers at and above; zero reads meters.
        assert_eq!(meters(&mut rt, 0.0), "0 m");
        assert_eq!(meters(&mut rt, 0.005), "5 mm");
        assert_eq!(meters(&mut rt, 0.01), "1 cm");
        assert_eq!(meters(&mut rt, 0.5), "50 cm");
        assert_eq!(meters(&mut rt, 0.999), "99.9 cm");
        assert_eq!(meters(&mut rt, 1.0), "1 m");
        assert_eq!(meters(&mut rt, 1.5), "1.5 m");
        assert_eq!(meters(&mut rt, -2.5), "-2.5 m");
        assert_eq!(meters(&mut rt, 999.0), "999 m");
        assert_eq!(meters(&mut rt, 1000.0), "1 km");
        assert_eq!(meters(&mut rt, 1234000.0), "1,234 km");
        // Value in a named unit converts through meters:
        // millimeter=0, centimeter=1, meter=2,
        // kilometer=3, inch=4, foot=5, yard=6, mile=7.
        for (value, unit, want) in [
            (250.0, 0, "25 cm"),
            (100.0, 1, "1 m"),
            (1.5, 2, "1.5 m"),
            (2.0, 3, "2 km"),
            (12.0, 4, "30.48 cm"),
            (1.0, 5, "30.48 cm"),
            (1.0, 6, "91.44 cm"),
            (1.0, 7, "1.61 km"),
        ] {
            let v = send(
                &mut rt,
                class,
                "stringFromValue:unit:",
                fmt,
                &[FoundationValue::Double(value), FoundationValue::Int(unit)],
            );
            assert_eq!(text(&rt, obj(v)), want, "{value} unit {unit}");
        }
        // Long style reads words, singular at exactly one;
        // short style reads the symbol like medium.
        let _ = send(&mut rt, class, "setUnitStyle:", fmt, &[FoundationValue::Int(3)]);
        assert_eq!(meters(&mut rt, 0.001), "1 millimeter");
        assert_eq!(meters(&mut rt, 0.002), "2 millimeters");
        assert_eq!(meters(&mut rt, 0.01), "1 centimeter");
        assert_eq!(meters(&mut rt, 1.0), "1 meter");
        assert_eq!(meters(&mut rt, 2.0), "2 meters");
        assert_eq!(meters(&mut rt, 1000.0), "1 kilometer");
        for (value, unit, want) in [
            (1.0, 4, "inch"),
            (2.0, 4, "inches"),
            (1.0, 5, "foot"),
            (2.0, 5, "feet"),
            (1.0, 6, "yard"),
            (2.0, 7, "miles"),
        ] {
            let v = send(
                &mut rt,
                class,
                "unitStringFromValue:unit:",
                fmt,
                &[FoundationValue::Double(value), FoundationValue::Int(unit)],
            );
            assert_eq!(text(&rt, obj(v)), want, "{value} unit {unit}");
        }
        let _ = send(&mut rt, class, "setUnitStyle:", fmt, &[FoundationValue::Int(1)]);
        assert_eq!(meters(&mut rt, 1.5), "1.5 m");
        // Person height reads feet and whole inches,
        // rounding carrying into the next foot.
        let _ = send(&mut rt, class, "setUnitStyle:", fmt, &[FoundationValue::Int(2)]);
        let _ = send(
            &mut rt,
            class,
            "setForPersonHeightUse:",
            fmt,
            &[FoundationValue::Bool(true)],
        );
        assert_eq!(
            send(&mut rt, class, "forPersonHeightUse", fmt, &[]),
            FoundationValue::Bool(true)
        );
        assert_eq!(meters(&mut rt, 1.75), "5\u{2032} 9\u{2033}");
        assert_eq!(meters(&mut rt, 1.8288), "6\u{2032} 0\u{2033}");
        assert_eq!(meters(&mut rt, 1.828), "6\u{2032} 0\u{2033}");
        assert_eq!(meters(&mut rt, 0.0), "0\u{2032} 0\u{2033}");
        assert_eq!(meters(&mut rt, -1.75), "-5\u{2032} 9\u{2033}");
        // unitStringFromMeters: names the picked unit;
        // the used-unit helper behind the out-pointer
        // agrees.
        let v = send(
            &mut rt,
            class,
            "unitStringFromMeters:usedUnit:",
            fmt,
            &[FoundationValue::Double(1.75), FoundationValue::GuestAddr(0)],
        );
        assert_eq!(text(&rt, obj(v)), "ft");
        assert_eq!(rt.length_formatter_used_unit(fmt, 1.75), Some(5));
        let _ = send(
            &mut rt,
            class,
            "setForPersonHeightUse:",
            fmt,
            &[FoundationValue::Bool(false)],
        );
        assert_eq!(rt.length_formatter_used_unit(fmt, 0.005), Some(0));
        assert_eq!(rt.length_formatter_used_unit(fmt, 0.5), Some(1));
        assert_eq!(rt.length_formatter_used_unit(fmt, 1.5), Some(2));
        assert_eq!(rt.length_formatter_used_unit(fmt, 1500.0), Some(3));
        // stringForObjectValue: takes an NSNumber of
        // meters only; nil and other classes answer nil.
        let number = rt.alloc(FoundationObject::Number(NumberValue::Double(1.5)));
        let v = send(
            &mut rt,
            class,
            "stringForObjectValue:",
            fmt,
            &[FoundationValue::Object(number)],
        );
        assert_eq!(text(&rt, obj(v)), "1.5 m");
        assert_eq!(
            send(&mut rt, class, "stringForObjectValue:", fmt, &[FoundationValue::Null]),
            FoundationValue::Null
        );
        let word = rt.nsstring("1.5");
        assert_eq!(
            send(
                &mut rt,
                class,
                "stringForObjectValue:",
                fmt,
                &[FoundationValue::Object(word)],
            ),
            FoundationValue::Null
        );
        // Parsing is unsupported.
        assert_eq!(
            send(
                &mut rt,
                class,
                "getObjectValue:forString:errorDescription:",
                fmt,
                &[
                    FoundationValue::GuestAddr(0),
                    FoundationValue::Object(word),
                    FoundationValue::GuestAddr(0),
                ],
            ),
            FoundationValue::Bool(false)
        );
        // The default number formatter is stable and edits
        // through the getter stick.
        let nf = obj(send(&mut rt, class, "numberFormatter", fmt, &[]));
        assert_eq!(obj(send(&mut rt, class, "numberFormatter", fmt, &[])), nf);
        let _ = send(
            &mut rt,
            "NSNumberFormatter",
            "setMaximumFractionDigits:",
            nf,
            &[FoundationValue::Int(0)],
        );
        assert_eq!(meters(&mut rt, 1.567), "2 m");
        let _ = send(
            &mut rt,
            "NSNumberFormatter",
            "setMinimumFractionDigits:",
            nf,
            &[FoundationValue::Int(2)],
        );
        let _ = send(
            &mut rt,
            "NSNumberFormatter",
            "setMaximumFractionDigits:",
            nf,
            &[FoundationValue::Int(2)],
        );
        assert_eq!(meters(&mut rt, 1.5), "1.50 m");
        // Copies are distinct, keep the number formatter,
        // and edits do not leak back.
        let copy = obj(send(&mut rt, class, "copy", fmt, &[]));
        assert_ne!(copy, fmt);
        assert_eq!(
            obj(send(&mut rt, class, "numberFormatter", copy, &[])),
            nf
        );
        let _ = send(
            &mut rt,
            class,
            "setForPersonHeightUse:",
            copy,
            &[FoundationValue::Bool(true)],
        );
        assert_eq!(
            send(&mut rt, class, "isForPersonHeightUse", fmt, &[]),
            FoundationValue::Bool(false)
        );
    }

    #[test]
    fn date_components_formatter_styles_phrases_and_edges() {
        let mut rt = FoundationRuntime::new();
        let fmt = rt.alloc_default("NSDateComponentsFormatter").unwrap();
        let class = "NSDateComponentsFormatter";
        // Apple defaults: positional units, no phrases, no
        // reference date, unlimited unit count.
        assert_eq!(
            send(&mut rt, class, "unitsStyle", fmt, &[]),
            FoundationValue::Int(0)
        );
        assert_eq!(
            send(&mut rt, class, "maximumUnitCount", fmt, &[]),
            FoundationValue::Int(0)
        );
        assert_eq!(
            send(&mut rt, class, "includesApproximationPhrase", fmt, &[]),
            FoundationValue::Bool(false)
        );
        assert_eq!(
            send(&mut rt, class, "includesTimeRemainingPhrase", fmt, &[]),
            FoundationValue::Bool(false)
        );
        assert!(matches!(
            send(&mut rt, class, "referenceDate", fmt, &[]),
            FoundationValue::Null
        ));
        let interval = |rt: &mut FoundationRuntime, seconds: f64| {
            let v = send(
                rt,
                class,
                "stringFromTimeInterval:",
                fmt,
                &[FoundationValue::Double(seconds)],
            );
            text(rt, obj(v))
        };
        // Positional is a clock reading; sign is kept.
        assert_eq!(interval(&mut rt, 3_723.0), "1:02:03");
        assert_eq!(interval(&mut rt, -3_723.0), "-1:02:03");
        assert_eq!(interval(&mut rt, 125.0), "2:05");
        // Units styles reshape the same duration.
        for (style, want) in [
            (1, "1h 2m 3s"),
            (2, "1 hr, 2 min, 3 sec"),
            (3, "1 hour, 2 minutes, and 3 seconds"),
            (4, "one hour, two minutes, and three seconds"),
            (5, "1h 2m 3s"),
        ] {
            let _ = send(&mut rt, class, "setUnitsStyle:", fmt, &[FoundationValue::Int(style)]);
            assert_eq!(interval(&mut rt, 3_723.0), want, "style {style}");
        }
        let _ = send(&mut rt, class, "setUnitsStyle:", fmt, &[FoundationValue::Int(3)]);
        assert_eq!(interval(&mut rt, 3_600.0), "1 hour");
        assert_eq!(interval(&mut rt, 7_200.0), "2 hours");
        // Allowed units truncate below the smallest allowed.
        let _ = send(
            &mut rt,
            class,
            "setAllowedUnits:",
            fmt,
            &[FoundationValue::Int(32 | 64)],
        );
        assert_eq!(interval(&mut rt, 3_723.0), "1 hour and 2 minutes");
        let _ = send(&mut rt, class, "setAllowedUnits:", fmt, &[FoundationValue::Int(0)]);
        // Maximum unit count caps; fractional folds the rest.
        let _ = send(
            &mut rt,
            class,
            "setMaximumUnitCount:",
            fmt,
            &[FoundationValue::Int(1)],
        );
        assert_eq!(interval(&mut rt, 5_400.0), "1 hour");
        let _ = send(
            &mut rt,
            class,
            "setAllowsFractionalUnits:",
            fmt,
            &[FoundationValue::Bool(true)],
        );
        assert_eq!(interval(&mut rt, 5_400.0), "1.5 hours");
        let _ = send(
            &mut rt,
            class,
            "setAllowsFractionalUnits:",
            fmt,
            &[FoundationValue::Bool(false)],
        );
        let _ = send(
            &mut rt,
            class,
            "setMaximumUnitCount:",
            fmt,
            &[FoundationValue::Int(0)],
        );
        // Approximation and time-remaining phrases combine.
        let _ = send(
            &mut rt,
            class,
            "setIncludesApproximationPhrase:",
            fmt,
            &[FoundationValue::Bool(true)],
        );
        assert_eq!(interval(&mut rt, 3_600.0), "About 1 hour");
        let _ = send(
            &mut rt,
            class,
            "setIncludesTimeRemainingPhrase:",
            fmt,
            &[FoundationValue::Bool(true)],
        );
        assert_eq!(interval(&mut rt, 3_600.0), "About 1 hour remaining");
        let _ = send(
            &mut rt,
            class,
            "setIncludesApproximationPhrase:",
            fmt,
            &[FoundationValue::Bool(false)],
        );
        let _ = send(
            &mut rt,
            class,
            "setIncludesTimeRemainingPhrase:",
            fmt,
            &[FoundationValue::Bool(false)],
        );
        // Components and date-pair forms agree; the class
        // one-shot is real, not a batch stub.
        let components = rt.alloc_default("NSDateComponents").unwrap();
        for (selector, value) in [("setHour:", 1), ("setMinute:", 2), ("setSecond:", 3)] {
            let _ = send(
                &mut rt,
                "NSDateComponents",
                selector,
                components,
                &[FoundationValue::Int(value)],
            );
        }
        let v = send(
            &mut rt,
            class,
            "stringFromDateComponents:",
            fmt,
            &[FoundationValue::Object(components)],
        );
        assert_eq!(text(&rt, obj(v)), "1 hour, 2 minutes, and 3 seconds");
        let v = send_class(
            &mut rt,
            class,
            "localizedStringFromDateComponents:unitsStyle:",
            &[FoundationValue::Object(components), FoundationValue::Int(1)],
        );
        assert_eq!(text(&rt, obj(v)), "1h 2m 3s");
        let from = rt.alloc(FoundationObject::Date(0.0));
        let to = rt.alloc(FoundationObject::Date(3_723.0));
        let v = send(
            &mut rt,
            class,
            "stringFromDate:toDate:",
            fmt,
            &[FoundationValue::Object(from), FoundationValue::Object(to)],
        );
        assert_eq!(text(&rt, obj(v)), "1 hour, 2 minutes, and 3 seconds");
        // Reference date round-trips and clears to nil.
        let _ = send(
            &mut rt,
            class,
            "setReferenceDate:",
            fmt,
            &[FoundationValue::Object(from)],
        );
        assert_eq!(
            send(&mut rt, class, "referenceDate", fmt, &[]),
            FoundationValue::Object(from)
        );
        let _ = send(
            &mut rt,
            class,
            "setReferenceDate:",
            fmt,
            &[FoundationValue::Null],
        );
        assert!(matches!(
            send(&mut rt, class, "referenceDate", fmt, &[]),
            FoundationValue::Null
        ));
        // stringForObjectValue: components only; nil dates,
        // nil components and other classes answer nil.
        let v = send(
            &mut rt,
            class,
            "stringForObjectValue:",
            fmt,
            &[FoundationValue::Object(components)],
        );
        assert_eq!(text(&rt, obj(v)), "1 hour, 2 minutes, and 3 seconds");
        let word = rt.nsstring("1 hour");
        for arg in [
            FoundationValue::Null,
            FoundationValue::Object(word),
            FoundationValue::Object(from),
        ] {
            let v = send(&mut rt, class, "stringForObjectValue:", fmt, &[arg]);
            assert!(matches!(v, FoundationValue::Null));
        }
        let v = send(
            &mut rt,
            class,
            "stringFromDateComponents:",
            fmt,
            &[FoundationValue::Null],
        );
        assert!(matches!(v, FoundationValue::Null));
        let v = send(
            &mut rt,
            class,
            "stringFromDate:toDate:",
            fmt,
            &[FoundationValue::Null, FoundationValue::Object(to)],
        );
        assert!(matches!(v, FoundationValue::Null));
        // Copy is distinct and independent.
        let copy = obj(send(&mut rt, class, "copy", fmt, &[]));
        assert_ne!(copy, fmt);
        let _ = send(&mut rt, class, "setUnitsStyle:", copy, &[FoundationValue::Int(1)]);
        assert_eq!(
            send(&mut rt, class, "unitsStyle", fmt, &[]),
            FoundationValue::Int(3)
        );
    }

    #[test]
    fn cache_lru_eviction_and_delegate_queue() {
        let mut rt = FoundationRuntime::new();
        let cache = rt.alloc_default("NSCache").unwrap();
        let delegate = rt.alloc_default("NSObject").unwrap();
        let _ = send(&mut rt, "NSCache", "setDelegate:", cache, &[FoundationValue::Object(delegate)]);
        let _ = send(&mut rt, "NSCache", "setCountLimit:", cache, &[FoundationValue::Int(2)]);
        let (ka, kb, kc) = (rt.nsstring("a"), rt.nsstring("b"), rt.nsstring("c"));
        let (va, vb, vc) = (rt.nsstring("A"), rt.nsstring("B"), rt.nsstring("C"));
        for (v, k) in [(va, ka), (vb, kb)] {
            let _ = send(&mut rt, "NSCache", "setObject:forKey:", cache, &[FoundationValue::Object(v), FoundationValue::Object(k)]);
        }
        // Touching a makes b least recently used; inserting
        // c evicts b and queues one delegate notice.
        let hit = obj(send(&mut rt, "NSCache", "objectForKey:", cache, &[FoundationValue::Object(ka)]));
        assert_eq!(text(&rt, hit), "A");
        let _ = send(&mut rt, "NSCache", "setObject:forKey:", cache, &[FoundationValue::Object(vc), FoundationValue::Object(kc)]);
        assert!(matches!(
            send(&mut rt, "NSCache", "objectForKey:", cache, &[FoundationValue::Object(kb)]),
            FoundationValue::Null
        ));
        let evictions = rt.take_pending_cache_evictions();
        assert_eq!(evictions.len(), 1);
        assert_eq!(evictions[0].delegate, delegate);
        assert_eq!(evictions[0].cache, cache);
        assert_eq!(text(&rt, evictions[0].object), "B");
        // Explicit removal and same-key replacement queue
        // no delegate notice.
        let _ = send(&mut rt, "NSCache", "removeObjectForKey:", cache, &[FoundationValue::Object(ka)]);
        let va2 = rt.nsstring("A2");
        let _ = send(&mut rt, "NSCache", "setObject:forKey:", cache, &[FoundationValue::Object(va2), FoundationValue::Object(kc)]);
        assert!(rt.take_pending_cache_evictions().is_empty());
        // Cost limit evicts least recently used first.
        let costed = rt.alloc_default("NSCache").unwrap();
        let _ = send(&mut rt, "NSCache", "setTotalCostLimit:", costed, &[FoundationValue::Int(10)]);
        let _ = send(&mut rt, "NSCache", "setObject:forKey:cost:", costed, &[FoundationValue::Object(va), FoundationValue::Object(ka), FoundationValue::Int(6)]);
        let _ = send(&mut rt, "NSCache", "setObject:forKey:cost:", costed, &[FoundationValue::Object(vb), FoundationValue::Object(kb), FoundationValue::Int(6)]);
        assert!(matches!(
            send(&mut rt, "NSCache", "objectForKey:", costed, &[FoundationValue::Object(ka)]),
            FoundationValue::Null
        ));
        // Defaults: empty name, evicts flag on, no limits;
        // the flag and a nil name round-trip.
        let fresh = rt.alloc_default("NSCache").unwrap();
        let name = obj(send(&mut rt, "NSCache", "name", fresh, &[]));
        assert_eq!(text(&rt, name), "");
        assert!(matches!(
            send(&mut rt, "NSCache", "evictsObjectsWithDiscardedContent", fresh, &[]),
            FoundationValue::Bool(true)
        ));
        let _ = send(&mut rt, "NSCache", "setEvictsObjectsWithDiscardedContent:", fresh, &[FoundationValue::Bool(false)]);
        assert!(matches!(
            send(&mut rt, "NSCache", "evictsObjectsWithDiscardedContent", fresh, &[]),
            FoundationValue::Bool(false)
        ));
        let _ = send(&mut rt, "NSCache", "setName:", fresh, &[FoundationValue::Null]);
        assert!(matches!(
            send(&mut rt, "NSCache", "name", fresh, &[]),
            FoundationValue::Null
        ));
        // Nil object or key is an invalid-argument error,
        // never a stored entry.
        assert!(rt
            .send_message("NSCache", "setObject:forKey:", fresh, &[FoundationValue::Null, FoundationValue::Object(ka)])
            .is_err());
        assert!(rt
            .send_message("NSCache", "objectForKey:", fresh, &[FoundationValue::Null])
            .is_err());
    }

    #[test]
    fn wave1_number_formatter_locale_and_rounding() {
        let mut rt = FoundationRuntime::new();
        let fmt = |rt: &mut FoundationRuntime, style: i64, locale: &str| {
            let f = rt.alloc_default("NSNumberFormatter").unwrap();
            let id = rt.nsstring(locale);
            let loc = obj(send_class(rt, "NSLocale", "localeWithLocaleIdentifier:", &[FoundationValue::Object(id)]));
            let _ = send(rt, "NSNumberFormatter", "setLocale:", f, &[FoundationValue::Object(loc)]);
            let _ = send(rt, "NSNumberFormatter", "setNumberStyle:", f, &[FoundationValue::Int(style)]);
            f
        };
        let render = |rt: &mut FoundationRuntime, f: ObjectId, v: f64| {
            let n = rt.nsnumber_double(v);
            let id = obj(send(rt, "NSNumberFormatter", "stringFromNumber:", f, &[FoundationValue::Object(n)]));
            text(rt, id)
        };
        let parse = |rt: &mut FoundationRuntime, f: ObjectId, s: &str| {
            let id = rt.nsstring(s);
            match send(rt, "NSNumberFormatter", "numberFromString:", f, &[FoundationValue::Object(id)]) {
                FoundationValue::Object(n) => Some(rt.nsnumber_double_value(n).unwrap()),
                _ => None,
            }
        };
        // Decimal grouping: en_US 3s, en_IN 3 then 2s.
        let us = fmt(&mut rt, 1, "en_US");
        assert_eq!(render(&mut rt, us, 1234567.891), "1,234,567.891");
        assert_eq!(render(&mut rt, us, -1234.5), "-1,234.5");
        let india = fmt(&mut rt, 1, "en_IN");
        assert_eq!(render(&mut rt, india, 1234567.891), "12,34,567.891");
        assert_eq!(int(send(&mut rt, "NSNumberFormatter", "secondaryGroupingSize", india, &[])), 2);
        assert_eq!(parse(&mut rt, india, "12,34,567.891"), Some(1234567.891));
        // Currency defaults follow the locale; 2 fraction
        // digits, explicit 0 honoured after the style set.
        let inr = fmt(&mut rt, 2, "en_IN");
        let code = obj(send(&mut rt, "NSNumberFormatter", "currencyCode", inr, &[]));
        assert_eq!(text(&rt, code), "INR");
        assert_eq!(render(&mut rt, inr, 123456.789), "\u{20b9}1,23,456.79");
        assert_eq!(parse(&mut rt, inr, "\u{20b9}1,23,456.79"), Some(123456.79));
        let usd = fmt(&mut rt, 2, "en_US");
        assert_eq!(render(&mut rt, usd, 1234.567), "$1,234.57");
        assert_eq!(render(&mut rt, usd, -1234.5), "-$1,234.50");
        let _ = send(&mut rt, "NSNumberFormatter", "setMaximumFractionDigits:", usd, &[FoundationValue::Int(0)]);
        let _ = send(&mut rt, "NSNumberFormatter", "setMinimumFractionDigits:", usd, &[FoundationValue::Int(0)]);
        assert_eq!(render(&mut rt, usd, 1234.5), "$1,234");
        // Percent: 0 fraction digits by default, explicit
        // digits after the style set, parse divides by 100.
        let pct = fmt(&mut rt, 3, "en_US");
        assert_eq!(render(&mut rt, pct, 0.1234), "12%");
        let _ = send(&mut rt, "NSNumberFormatter", "setMinimumFractionDigits:", pct, &[FoundationValue::Int(1)]);
        let _ = send(&mut rt, "NSNumberFormatter", "setMaximumFractionDigits:", pct, &[FoundationValue::Int(1)]);
        assert_eq!(render(&mut rt, pct, 0.1234), "12.3%");
        assert!((parse(&mut rt, pct, "12.3%").unwrap() - 0.123).abs() < 1e-12);
        // Fraction bounds and signed rounding modes.
        let dec = fmt(&mut rt, 1, "en_US");
        let _ = send(&mut rt, "NSNumberFormatter", "setMinimumFractionDigits:", dec, &[FoundationValue::Int(2)]);
        let _ = send(&mut rt, "NSNumberFormatter", "setMaximumFractionDigits:", dec, &[FoundationValue::Int(2)]);
        assert_eq!(render(&mut rt, dec, 1.5), "1.50");
        let _ = send(&mut rt, "NSNumberFormatter", "setMaximumFractionDigits:", dec, &[FoundationValue::Int(0)]);
        let _ = send(&mut rt, "NSNumberFormatter", "setMinimumFractionDigits:", dec, &[FoundationValue::Int(0)]);
        assert_eq!(render(&mut rt, dec, 2.5), "2");
        assert_eq!(render(&mut rt, dec, 3.5), "4");
        let _ = send(&mut rt, "NSNumberFormatter", "setRoundingMode:", dec, &[FoundationValue::Int(0)]);
        assert_eq!(render(&mut rt, dec, -1.2), "-1");
        let _ = send(&mut rt, "NSNumberFormatter", "setRoundingMode:", dec, &[FoundationValue::Int(1)]);
        assert_eq!(render(&mut rt, dec, -1.2), "-2");
        let _ = send(&mut rt, "NSNumberFormatter", "setRoundingMode:", dec, &[FoundationValue::Int(6)]);
        assert_eq!(render(&mut rt, dec, 2.5), "3");
        let _ = send(&mut rt, "NSNumberFormatter", "setUsesGroupingSeparator:", dec, &[FoundationValue::Bool(false)]);
        assert_eq!(render(&mut rt, dec, 1234567.0), "1234567");
        assert_eq!(parse(&mut rt, dec, "not a number"), None);
        assert_eq!(parse(&mut rt, us, "1,234,567.891"), Some(1234567.891));
    }

    #[test]
    fn wave1_data_uuid_base64_and_strict_parsing() {
        let mut rt = FoundationRuntime::new();
        let encode = |rt: &mut FoundationRuntime, bytes: &[u8], options: i64| {
            let data = rt.nsdata(bytes);
            let id = obj(send(rt, "NSData", "base64EncodedStringWithOptions:", data, &[FoundationValue::Int(options)]));
            text(rt, id)
        };
        let decode = |rt: &mut FoundationRuntime, encoded: &str, options: i64| {
            let receiver = rt.alloc_default("NSData").unwrap();
            let arg = rt.nsstring(encoded);
            match send(rt, "NSData", "initWithBase64EncodedString:options:", receiver, &[FoundationValue::Object(arg), FoundationValue::Int(options)]) {
                FoundationValue::Object(id) => rt.nsdata_bytes(id),
                _ => None,
            }
        };
        // Padding shapes and round-trips.
        assert_eq!(encode(&mut rt, b"Hello", 0), "SGVsbG8=");
        assert_eq!(encode(&mut rt, b"f", 0), "Zg==");
        assert_eq!(encode(&mut rt, b"fo", 0), "Zm8=");
        assert_eq!(encode(&mut rt, b"foo", 0), "Zm9v");
        assert_eq!(decode(&mut rt, "SGVsbG8sIFdvcmxkIQ==", 0).unwrap(), b"Hello, World!");
        assert_eq!(decode(&mut rt, "", 0).unwrap(), b"");
        // Line wrapping honours length and ending options.
        let sixty = [b'A'; 60];
        let wrapped = encode(&mut rt, &sixty, 1);
        assert_eq!(wrapped.len(), 81);
        assert_eq!(&wrapped[64..65], "\n");
        let wrapped76 = encode(&mut rt, &sixty, 2);
        assert_eq!(&wrapped76[76..77], "\n");
        let wrapped_cr = encode(&mut rt, &sixty, 1 | 16);
        assert_eq!(wrapped_cr.len(), 81);
        assert_eq!(&wrapped_cr[64..66], "\rQ");
        let wrapped_crlf = encode(&mut rt, &sixty, 1 | 16 | 32);
        assert_eq!(wrapped_crlf.len(), 82);
        assert_eq!(&wrapped_crlf[64..67], "\r\nQ");
        // Wrapped text needs ignore-unknown to decode.
        assert_eq!(decode(&mut rt, &wrapped, 1).unwrap(), sixty.to_vec());
        assert_eq!(decode(&mut rt, &wrapped, 0), None);
        assert_eq!(decode(&mut rt, "SGVs bG8=\n", 1).unwrap(), b"Hello");
        // Strict invalid input is nil.
        for bad in ["!!!", "QQ", "QQ==QQ==", "Q===", "=QQ=", "QQ=Q", "SGVsbG8"] {
            assert_eq!(decode(&mut rt, bad, 0), None, "{bad}");
        }
        // Equality against nil and non-data is false.
        let hello = rt.nsdata(b"Hello");
        assert_eq!(send(&mut rt, "NSData", "isEqualToData:", hello, &[FoundationValue::Null]), FoundationValue::Bool(false));
        let word = rt.nsstring("Hello");
        assert_eq!(send(&mut rt, "NSData", "isEqualToData:", hello, &[FoundationValue::Object(word)]), FoundationValue::Bool(false));
        let hello2 = rt.nsdata(b"Hello");
        assert_eq!(send(&mut rt, "NSData", "isEqualToData:", hello, &[FoundationValue::Object(hello2)]), FoundationValue::Bool(true));
        // rangeOfData options: backwards, anchored, restricted.
        let haystack = rt.nsdata(b"hello hello");
        let needle = rt.nsdata(b"llo");
        let range = |rt: &mut FoundationRuntime, options: i64, loc: u64, len: u64| {
            send(rt, "NSData", "rangeOfData:options:range:", haystack, &[FoundationValue::Object(needle), FoundationValue::Int(options), FoundationValue::Range { location: loc, length: len }])
        };
        assert_eq!(range(&mut rt, 0, 0, 11), FoundationValue::Range { location: 2, length: 3 });
        assert_eq!(range(&mut rt, 1, 0, 11), FoundationValue::Range { location: 8, length: 3 });
        assert_eq!(range(&mut rt, 3, 0, 11), FoundationValue::Range { location: 8, length: 3 });
        assert_eq!(range(&mut rt, 1, 0, 5), FoundationValue::Range { location: 2, length: 3 });
        // NSMutableData replace past the end fails instead of
        // clamping; in-range replace grows and shrinks.
        let mutable = rt.alloc_default("NSMutableData").unwrap();
        let _ = send(&mut rt, "NSMutableData", "initWithLength:", mutable, &[FoundationValue::Int(4)]);
        let replacement = FoundationValue::Bytes(b"XYZ".to_vec());
        let ok = send(&mut rt, "NSMutableData", "replaceBytesInRange:withBytes:length:", mutable, &[FoundationValue::Range { location: 1, length: 1 }, replacement.clone()]);
        assert_eq!(ok, FoundationValue::Void);
        assert_eq!(rt.nsdata_bytes(mutable).unwrap(), vec![0, b'X', b'Y', b'Z', 0, 0]);
        let past = rt.send_message("NSMutableData", "replaceBytesInRange:withBytes:length:", mutable, &[FoundationValue::Range { location: 5, length: 4 }, replacement]);
        assert!(past.is_err());
        // NSUUID strict parsing and case normalization.
        let parse = |rt: &mut FoundationRuntime, value: &str| {
            let receiver = rt.alloc_default("NSUUID").unwrap();
            let arg = rt.nsstring(value);
            match send(rt, "NSUUID", "initWithUUIDString:", receiver, &[FoundationValue::Object(arg)]) {
                FoundationValue::Object(id) => {
                    let text_id = obj(send(rt, "NSUUID", "UUIDString", id, &[]));
                    Some(text(rt, text_id))
                }
                _ => None,
            }
        };
        assert_eq!(parse(&mut rt, "e621e1f8-c36c-495a-93fc-0c247a3e6e5f").unwrap(), "E621E1F8-C36C-495A-93FC-0C247A3E6E5F");
        for bad in [
            "E621E1F8C36C495A93FC0C247A3E6E5F",
            "E621E1F-8C36C-495A-93FC-0C247A3E6E5F",
            "{E621E1F8-C36C-495A-93FC-0C247A3E6E5F}",
            "E621E1F8-C36C-495A-93FC",
            "E621E1F8-C36C-495A-93FC-0C247A3E6E5G",
            "",
            "E621E1F8-C36C-495A-93FC-0C247A3E6E5F0",
        ] {
            assert_eq!(parse(&mut rt, bad), None, "{bad}");
        }
        // Random UUIDs are version 4 and distinct back to back.
        let a = obj(send_class(&mut rt, "NSUUID", "UUID", &[]));
        let b = obj(send_class(&mut rt, "NSUUID", "UUID", &[]));
        let a_text_id = obj(send(&mut rt, "NSUUID", "UUIDString", a, &[]));
        let a_text = text(&rt, a_text_id);
        let b_text_id = obj(send(&mut rt, "NSUUID", "UUIDString", b, &[]));
        assert_ne!(a_text, text(&rt, b_text_id));
        assert_eq!(a_text.as_bytes()[14], b'4');
        assert!(matches!(a_text.as_bytes()[19], b'8' | b'9' | b'A' | b'B'));
    }

    #[test]
    fn wave1_data_file_round_trip_via_temporary_directory() {
        let mut rt = FoundationRuntime::new();
        let root = std::env::temp_dir().join(format!("ios-runtime-data-file-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        rt.set_sandbox_root(root.clone());
        let data = rt.nsdata(b"final!?");
        let manager = obj(send_class(&mut rt, "NSFileManager", "defaultManager", &[]));
        let tmp = obj(send(&mut rt, "NSFileManager", "temporaryDirectory", manager, &[]));
        let name = rt.nsstring("gate-datauuid.bin");
        let file_url = obj(send(&mut rt, "NSURL", "URLByAppendingPathComponent:", tmp, &[FoundationValue::Object(name)]));
        let written = send(&mut rt, "NSMutableData", "writeToURL:atomically:", data, &[FoundationValue::Object(file_url), FoundationValue::Bool(true)]);
        assert_eq!(written, FoundationValue::Bool(true));
        let back = obj(send_class(&mut rt, "NSData", "dataWithContentsOfURL:", &[FoundationValue::Object(file_url)]));
        assert_eq!(rt.nsdata_bytes(back).unwrap(), b"final!?".to_vec());
        let path_value = send(&mut rt, "NSURL", "path", file_url, &[]);
        let path = strval(&rt, path_value);
        assert_eq!(path, "/tmp/gate-datauuid.bin");
        let path_id = rt.nsstring(&path);
        let written = send(&mut rt, "NSMutableData", "writeToFile:atomically:", data, &[FoundationValue::Object(path_id), FoundationValue::Bool(false)]);
        assert_eq!(written, FoundationValue::Bool(true));
        let receiver = rt.alloc_default("NSData").unwrap();
        let loaded = obj(send(&mut rt, "NSData", "initWithContentsOfFile:", receiver, &[FoundationValue::Object(path_id)]));
        assert_eq!(rt.nsdata_bytes(loaded).unwrap(), b"final!?".to_vec());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn wave1_directory_url_paths_drop_trailing_slash() {
        let mut rt = FoundationRuntime::new();
        let root = std::env::temp_dir().join(format!("ios-runtime-dir-url-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        rt.set_sandbox_root(root.clone());
        let manager = obj(send_class(&mut rt, "NSFileManager", "defaultManager", &[]));
        let path_of = |rt: &mut FoundationRuntime, url: ObjectId| {
            let value = send(rt, "NSURL", "path", url, &[]);
            strval(rt, value)
        };
        let tmp = obj(send(&mut rt, "NSFileManager", "temporaryDirectory", manager, &[]));
        assert_eq!(path_of(&mut rt, tmp), "/tmp");
        for (directory, want) in [(9, "/Documents"), (13, "/Library/Caches")] {
            let urls = obj(send(
                &mut rt,
                "NSFileManager",
                "URLsForDirectory:inDomains:",
                manager,
                &[FoundationValue::Int(directory), FoundationValue::Int(1)],
            ));
            let items = rt.bridge_array_items(urls);
            assert_eq!(items.len(), 1);
            assert_eq!(path_of(&mut rt, items[0]), want);
        }
        let home = obj(send(&mut rt, "NSFileManager", "homeDirectoryForCurrentUser", manager, &[]));
        assert_eq!(path_of(&mut rt, home), "/");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn wave1_predicate_sort_descriptor_edges() {
        let mut rt = FoundationRuntime::new();
        // Nil-key descriptor compares the objects themselves;
        // key/keyPath are nil, reversed flips the order.
        let nil_key = obj(send_class(
            &mut rt,
            "NSSortDescriptor",
            "sortDescriptorWithKey:ascending:",
            &[FoundationValue::Null, FoundationValue::Bool(true)],
        ));
        assert!(matches!(
            send(&mut rt, "NSSortDescriptor", "key", nil_key, &[]),
            FoundationValue::Null
        ));
        assert!(matches!(
            send(&mut rt, "NSSortDescriptor", "keyPath", nil_key, &[]),
            FoundationValue::Null
        ));
        let words = {
            let a = rt.nsstring("pear");
            let b = rt.nsstring("apple");
            let c = rt.nsstring("kiwi");
            rt.nsarray(&[a, b, c])
        };
        let descriptors = rt.nsarray(&[nil_key]);
        let sorted = obj(send(
            &mut rt,
            "NSArray",
            "sortedArrayUsingDescriptors:",
            words,
            &[FoundationValue::Object(descriptors)],
        ));
        let items = rt.bridge_array_items(sorted);
        assert_eq!(text(&rt, items[0]), "apple");
        assert_eq!(text(&rt, items[2]), "pear");
        let reversed = obj(send(
            &mut rt,
            "NSSortDescriptor",
            "reversedSortDescriptor",
            nil_key,
            &[],
        ));
        let descriptors = rt.nsarray(&[reversed]);
        let sorted = obj(send(
            &mut rt,
            "NSArray",
            "sortedArrayUsingDescriptors:",
            words,
            &[FoundationValue::Object(descriptors)],
        ));
        assert_eq!(text(&rt, rt.bridge_array_items(sorted)[0]), "pear");
        // initWithKeyPath:ascending: and value equality/hash:
        // explicit compare: equals the default selector.
        let name = rt.nsstring("name");
        let by_name = rt.alloc_default("NSSortDescriptor").unwrap();
        send(
            &mut rt,
            "NSSortDescriptor",
            "initWithKeyPath:ascending:",
            by_name,
            &[FoundationValue::Object(name), FoundationValue::Bool(false)],
        );
        let key_path = obj(send(&mut rt, "NSSortDescriptor", "keyPath", by_name, &[]));
        assert_eq!(text(&rt, key_path), "name");
        let name = rt.nsstring("name");
        let explicit = obj(send_class(
            &mut rt,
            "NSSortDescriptor",
            "sortDescriptorWithKey:ascending:selector:",
            &[
                FoundationValue::Object(name),
                FoundationValue::Bool(false),
                FoundationValue::String("compare:".to_string()),
            ],
        ));
        assert!(rt.objects_equal(by_name, explicit));
        assert_eq!(rt.object_hash(by_name), rt.object_hash(explicit));
        assert!(matches!(
            send(
                &mut rt,
                "NSSortDescriptor",
                "isEqual:",
                by_name,
                &[FoundationValue::Object(explicit)]
            ),
            FoundationValue::Bool(true)
        ));
        send(&mut rt, "NSSortDescriptor", "allowEvaluation", by_name, &[]);
        // Missing key values sort first ascending.
        let named = {
            let k = rt.nsstring("name");
            let v = rt.nsstring("b");
            rt.nsdictionary(&[(k, v)]).unwrap()
        };
        let unnamed = {
            let k = rt.nsstring("age");
            let v = rt.nsnumber_int(3);
            rt.nsdictionary(&[(k, v)]).unwrap()
        };
        let people = rt.nsarray(&[named, unnamed]);
        let name = rt.nsstring("name");
        let ascending = obj(send_class(
            &mut rt,
            "NSSortDescriptor",
            "sortDescriptorWithKey:ascending:",
            &[FoundationValue::Object(name), FoundationValue::Bool(true)],
        ));
        let descriptors = rt.nsarray(&[ascending]);
        let sorted = obj(send(
            &mut rt,
            "NSArray",
            "sortedArrayUsingDescriptors:",
            people,
            &[FoundationValue::Object(descriptors)],
        ));
        assert_eq!(rt.bridge_array_items(sorted)[0], unnamed);
        // Predicate initializers and format round-trip with
        // comparison options attached to the operator.
        let format = rt.nsstring("name BEGINSWITH[cd] %@");
        let argument = rt.nsstring("cafe");
        let arguments = rt.nsarray(&[argument]);
        let predicate = rt.alloc_default("NSPredicate").unwrap();
        send(
            &mut rt,
            "NSPredicate",
            "initWithFormat:argumentArray:",
            predicate,
            &[
                FoundationValue::Object(format),
                FoundationValue::Object(arguments),
            ],
        );
        let person = {
            let k = rt.nsstring("name");
            let v = rt.nsstring("Café Central");
            rt.nsdictionary(&[(k, v)]).unwrap()
        };
        assert!(matches!(
            send(
                &mut rt,
                "NSPredicate",
                "evaluateWithObject:",
                predicate,
                &[FoundationValue::Object(person)]
            ),
            FoundationValue::Bool(true)
        ));
        let printed_id = obj(send(
            &mut rt,
            "NSPredicate",
            "predicateFormat",
            predicate,
            &[],
        ));
        let printed = text(&rt, printed_id);
        assert!(printed.contains("BEGINSWITH[cd]"), "{printed}");
        let described = obj(send(&mut rt, "NSPredicate", "description", predicate, &[]));
        assert_eq!(text(&rt, described), printed);
        send(&mut rt, "NSPredicate", "allowEvaluation", predicate, &[]);
        let always = rt.alloc_default("NSPredicate").unwrap();
        send(
            &mut rt,
            "NSPredicate",
            "initWithValue:",
            always,
            &[FoundationValue::Bool(true)],
        );
        assert!(matches!(
            send(
                &mut rt,
                "NSPredicate",
                "evaluateWithObject:",
                always,
                &[FoundationValue::Object(person)]
            ),
            FoundationValue::Bool(true)
        ));
        let always_format = obj(send(
            &mut rt,
            "NSPredicate",
            "predicateFormat",
            always,
            &[],
        ));
        assert_eq!(text(&rt, always_format), "TRUEPREDICATE");
    }

    #[test]
    fn wave1_indexpath_edges() {
        let mut rt = FoundationRuntime::new();
        let path = obj(send_class(
            &mut rt,
            "NSIndexPath",
            "indexPathForRow:inSection:",
            &[FoundationValue::Int(3), FoundationValue::Int(1)],
        ));
        let same = obj(send_class(
            &mut rt,
            "NSIndexPath",
            "indexPathWithIndexes:length:",
            &[FoundationValue::Int(1), FoundationValue::Int(3)],
        ));
        assert_eq!(rt.object_hash(path), rt.object_hash(same));
        assert!(rt
            .object_description(path)
            .contains("{length = 2, path = 1 - 3}"));
        // NSNotFound row and NSUIntegerMax index round-trip
        // instead of clamping to zero.
        let none = obj(send_class(
            &mut rt,
            "NSIndexPath",
            "indexPathForRow:inSection:",
            &[FoundationValue::Int(i64::MAX), FoundationValue::Int(0)],
        ));
        assert_eq!(
            int(send(&mut rt, "NSIndexPath", "row", none, &[])),
            i64::MAX
        );
        let max = obj(send_class(
            &mut rt,
            "NSIndexPath",
            "indexPathWithIndex:",
            &[FoundationValue::Int(-1)],
        ));
        assert_eq!(
            int(send(
                &mut rt,
                "NSIndexPath",
                "indexAtPosition:",
                max,
                &[FoundationValue::Int(0)]
            )),
            -1
        );
        assert_eq!(
            int(send(
                &mut rt,
                "NSIndexPath",
                "compare:",
                max,
                &[FoundationValue::Object(path)]
            )),
            1
        );
    }

    #[test]
    fn wave1_attributed_string_paragraph_edges() {
        let mut rt = FoundationRuntime::new();
        // Class factories, with and without attributes. An
        // empty attribute dictionary equals no attributes.
        let hello = rt.nsstring("hello world");
        let plain = obj(send_class(
            &mut rt,
            "NSAttributedString",
            "attributedStringWithString:",
            &[FoundationValue::Object(hello)],
        ));
        let empty = rt.nsdictionary(&[]).unwrap();
        let hello = rt.nsstring("hello world");
        let with_empty = obj(send_class(
            &mut rt,
            "NSAttributedString",
            "attributedStringWithString:attributes:",
            &[FoundationValue::Object(hello), FoundationValue::Object(empty)],
        ));
        assert!(rt.objects_equal(plain, with_empty));
        assert_eq!(rt.object_hash(plain), rt.object_hash(with_empty));
        assert!(matches!(
            send(
                &mut rt,
                "NSAttributedString",
                "isEqualToAttributedString:",
                plain,
                &[FoundationValue::Object(with_empty)]
            ),
            FoundationValue::Bool(true)
        ));
        // Segments include the attribute-free gap between runs.
        let key = rt.nsstring("NSFont");
        let bold = rt.nsstring("bold");
        let attrs = rt.nsdictionary(&[(key, bold)]).unwrap();
        let mutable = rt.alloc_default("NSMutableAttributedString").unwrap();
        let text_id = rt.nsstring("aa--bb");
        send(
            &mut rt,
            "NSMutableAttributedString",
            "initWithString:",
            mutable,
            &[FoundationValue::Object(text_id)],
        );
        send(
            &mut rt,
            "NSMutableAttributedString",
            "addAttributes:range:",
            mutable,
            &[
                FoundationValue::Object(attrs),
                FoundationValue::Range { location: 0, length: 2 },
            ],
        );
        let key = rt.nsstring("NSFont");
        let bold = rt.nsstring("bold");
        let attrs = rt.nsdictionary(&[(key, bold)]).unwrap();
        send(
            &mut rt,
            "NSMutableAttributedString",
            "addAttributes:range:",
            mutable,
            &[
                FoundationValue::Object(attrs),
                FoundationValue::Range { location: 4, length: 2 },
            ],
        );
        let segments = rt.attributed_segments(mutable, (0, 6));
        assert_eq!(segments.len(), 3);
        assert_eq!(segments[1], (None, 2, 2));
        assert_eq!((segments[2].1, segments[2].2), (4, 2));
        // Equal attributed strings built separately hash equal.
        let copy = rt.copy_object(mutable, false).unwrap();
        assert!(rt.objects_equal(mutable, copy));
        assert_eq!(rt.object_hash(mutable), rt.object_hash(copy));
        // setParagraphStyle: copies every field, and paragraph
        // styles compare and hash by value.
        let source = rt.alloc_default("NSMutableParagraphStyle").unwrap();
        send(&mut rt, "NSMutableParagraphStyle", "setAlignment:", source, &[FoundationValue::Int(2)]);
        send(&mut rt, "NSMutableParagraphStyle", "setLineSpacing:", source, &[FoundationValue::Double(4.5)]);
        send(&mut rt, "NSMutableParagraphStyle", "setParagraphSpacing:", source, &[FoundationValue::Double(9.0)]);
        send(&mut rt, "NSMutableParagraphStyle", "setFirstLineHeadIndent:", source, &[FoundationValue::Double(18.0)]);
        send(&mut rt, "NSMutableParagraphStyle", "setLineBreakMode:", source, &[FoundationValue::Int(4)]);
        send(&mut rt, "NSMutableParagraphStyle", "setHyphenationFactor:", source, &[FoundationValue::Double(0.5)]);
        let target = rt.alloc_default("NSMutableParagraphStyle").unwrap();
        send(
            &mut rt,
            "NSMutableParagraphStyle",
            "setParagraphStyle:",
            target,
            &[FoundationValue::Object(source)],
        );
        assert_eq!(int(send(&mut rt, "NSParagraphStyle", "alignment", target, &[])), 2);
        assert!(matches!(
            send(&mut rt, "NSParagraphStyle", "lineSpacing", target, &[]),
            FoundationValue::Double(v) if (v - 4.5).abs() < 1e-9
        ));
        assert!(matches!(
            send(&mut rt, "NSParagraphStyle", "paragraphSpacing", target, &[]),
            FoundationValue::Double(v) if (v - 9.0).abs() < 1e-9
        ));
        assert!(matches!(
            send(&mut rt, "NSParagraphStyle", "firstLineHeadIndent", target, &[]),
            FoundationValue::Double(v) if (v - 18.0).abs() < 1e-9
        ));
        assert_eq!(int(send(&mut rt, "NSParagraphStyle", "lineBreakMode", target, &[])), 4);
        assert!(rt.objects_equal(source, target));
        assert_eq!(rt.object_hash(source), rt.object_hash(target));
        let defaults = obj(send_class(
            &mut rt,
            "NSParagraphStyle",
            "defaultParagraphStyle",
            &[],
        ));
        assert!(!rt.objects_equal(source, defaults));
    }

    #[test]
    fn wave1_regex_predicate_expression() {
        let mut rt = FoundationRuntime::new();
        let pattern = rt.nsstring("(\\d+)");
        let regex = obj(send_class(
            &mut rt,
            "NSRegularExpression",
            "regularExpressionWithPattern:options:error:",
            &[FoundationValue::Object(pattern), FoundationValue::Int(0), FoundationValue::GuestAddr(0)],
        ));
        let source = rt.nsstring("a12 b345");
        let count = send(
            &mut rt,
            "NSRegularExpression",
            "numberOfMatchesInString:options:range:",
            regex,
            &[FoundationValue::Object(source), FoundationValue::Int(0), FoundationValue::Range { location: 0, length: 8 }],
        );
        assert_eq!(int(count), 2);
        let template = rt.nsstring("[$1]");
        let replaced = obj(send(
            &mut rt,
            "NSRegularExpression",
            "stringByReplacingMatchesInString:options:range:withTemplate:",
            regex,
            &[
                FoundationValue::Object(source),
                FoundationValue::Int(0),
                FoundationValue::Range { location: 0, length: 8 },
                FoundationValue::Object(template),
            ],
        ));
        assert_eq!(text(&rt, replaced), "a[12] b[345]");
        let name_key = rt.nsstring("name");
        let name_value = rt.nsstring("x");
        let age_key = rt.nsstring("age");
        let age_value = rt.nsnumber_int(5);
        let person = rt.nsdictionary(&[(name_key, name_value), (age_key, age_value)]).unwrap();
        let format = rt.nsstring("name == 'x' AND age > 3");
        let predicate = obj(send_class(&mut rt, "NSPredicate", "predicateWithFormat:", &[FoundationValue::Object(format)]));
        let matched = send(&mut rt, "NSPredicate", "evaluateWithObject:", predicate, &[FoundationValue::Object(person)]);
        assert!(matches!(matched, FoundationValue::Bool(true)));
        let key_path = rt.nsstring("age");
        let expression = obj(send_class(&mut rt, "NSExpression", "expressionForKeyPath:", &[FoundationValue::Object(key_path)]));
        let value = obj(send(
            &mut rt,
            "NSExpression",
            "expressionValueWithObject:context:",
            expression,
            &[FoundationValue::Object(person), FoundationValue::Null],
        ));
        assert_eq!(rt.nsnumber_int_value(value).unwrap(), 5);
    }

    #[test]
    fn wave1_regex_matching_options_and_region_bounds() {
        let mut rt = FoundationRuntime::new();
        let make = |rt: &mut FoundationRuntime, pattern: &str, options: i64| {
            let pattern_id = rt.nsstring(pattern);
            obj(send_class(
                rt,
                "NSRegularExpression",
                "regularExpressionWithPattern:options:error:",
                &[
                    FoundationValue::Object(pattern_id),
                    FoundationValue::Int(options),
                    FoundationValue::GuestAddr(0),
                ],
            ))
        };
        let count = |rt: &mut FoundationRuntime,
                     regex: ObjectId,
                     source: &str,
                     matching: i64,
                     location: u64,
                     length: u64| {
            let source_id = rt.nsstring(source);
            int(send(
                rt,
                "NSRegularExpression",
                "numberOfMatchesInString:options:range:",
                regex,
                &[
                    FoundationValue::Object(source_id),
                    FoundationValue::Int(matching),
                    FoundationValue::Range { location, length },
                ],
            ))
        };
        // NSMatchingAnchored (4) only matches at the range start.
        let digits = make(&mut rt, r"\d+", 0);
        assert_eq!(count(&mut rt, digits, "a12", 0, 0, 3), 1);
        assert_eq!(count(&mut rt, digits, "a12", 4, 0, 3), 0);
        assert_eq!(count(&mut rt, digits, "a12", 4, 1, 2), 1);
        // Region bounds anchor ^ by default; WithoutAnchoringBounds
        // (16) removes that, WithTransparentBounds (8) lets
        // lookbehind see before the range.
        let caret = make(&mut rt, "^b", 0);
        assert_eq!(count(&mut rt, caret, "ab", 0, 1, 1), 1);
        assert_eq!(count(&mut rt, caret, "ab", 16, 1, 1), 0);
        let behind = make(&mut rt, "(?<=a)b", 0);
        assert_eq!(count(&mut rt, behind, "ab", 0, 1, 1), 0);
        assert_eq!(count(&mut rt, behind, "ab", 8, 1, 1), 1);
        // A range past the end raises NSRangeException.
        let source = rt.nsstring("ab");
        let err = rt
            .send_message(
                "NSRegularExpression",
                "numberOfMatchesInString:options:range:",
                digits,
                &[
                    FoundationValue::Object(source),
                    FoundationValue::Int(0),
                    FoundationValue::Range { location: 0, length: 3 },
                ],
            )
            .unwrap_err();
        assert!(matches!(
            err,
            FoundationError::Cocoa { ref domain, .. } if domain == "NSRangeException"
        ));
        // Capture-group count comes from the compiled pattern:
        // (?P<name>) captures, \Q(a)\E does not.
        let named = make(&mut rt, r"(?P<word>\w+)@(\w+)", 0);
        assert_eq!(
            int(send(&mut rt, "NSRegularExpression", "numberOfCaptureGroups", named, &[])),
            2
        );
        let quoted = make(&mut rt, r"\Q(a)\E", 0);
        assert_eq!(
            int(send(&mut rt, "NSRegularExpression", "numberOfCaptureGroups", quoted, &[])),
            0
        );
        // rangeWithName: resolves (?P<name>) groups.
        let source = rt.nsstring("bob@host");
        let first = obj(send(
            &mut rt,
            "NSRegularExpression",
            "firstMatchInString:options:range:",
            named,
            &[
                FoundationValue::Object(source),
                FoundationValue::Int(0),
                FoundationValue::Range { location: 0, length: 8 },
            ],
        ));
        let name = rt.nsstring("word");
        let named_range = send(
            &mut rt,
            "NSTextCheckingResult",
            "rangeWithName:",
            first,
            &[FoundationValue::Object(name)],
        );
        assert_eq!(
            named_range,
            FoundationValue::Range { location: 0, length: 3 }
        );
        // replacementStringForResult: offset shifts the ranges
        // into the supplied string.
        let shifted = rt.nsstring("xxbob@host");
        let template = rt.nsstring("$2/$1");
        let replacement = obj(send(
            &mut rt,
            "NSRegularExpression",
            "replacementStringForResult:inString:offset:template:",
            named,
            &[
                FoundationValue::Object(first),
                FoundationValue::Object(shifted),
                FoundationValue::Int(2),
                FoundationValue::Object(template),
            ],
        ));
        assert_eq!(text(&rt, replacement), "host/bob");
        // Invalid patterns are errors, not empty regexes.
        let bad = rt.nsstring("*a");
        assert!(rt
            .send_class_message(
                "NSRegularExpression",
                "regularExpressionWithPattern:options:error:",
                &[
                    FoundationValue::Object(bad),
                    FoundationValue::Int(0),
                    FoundationValue::GuestAddr(0),
                ],
            )
            .is_err());
    }

    #[test]
    fn wave1_regex_anchored_template_offset_equality() {
        let mut rt = FoundationRuntime::new();
        let make = |rt: &mut FoundationRuntime, pattern: &str, options: i64| {
            let pattern = rt.nsstring(pattern);
            obj(send_class(
                rt,
                "NSRegularExpression",
                "regularExpressionWithPattern:options:error:",
                &[
                    FoundationValue::Object(pattern),
                    FoundationValue::Int(options),
                    FoundationValue::GuestAddr(0),
                ],
            ))
        };
        // Anchored: matches must start at the range start
        // and continue consecutively; a gap ends the run.
        let digits = make(&mut rt, "\\d", 0);
        let digits_text = rt.nsstring("12a34");
        let count = |rt: &mut FoundationRuntime, options: i64, location: u64, length: u64| {
            int(send(
                rt,
                "NSRegularExpression",
                "numberOfMatchesInString:options:range:",
                digits,
                &[
                    FoundationValue::Object(digits_text),
                    FoundationValue::Int(options),
                    FoundationValue::Range { location, length },
                ],
            ))
        };
        assert_eq!(count(&mut rt, 0, 0, 5), 4);
        assert_eq!(count(&mut rt, 4, 0, 5), 2);
        assert_eq!(count(&mut rt, 4, 2, 3), 0);
        assert_eq!(count(&mut rt, 4, 3, 2), 2);
        // Anchored replace only touches the anchored run.
        let template = rt.nsstring("[$0]");
        let replaced = obj(send(
            &mut rt,
            "NSRegularExpression",
            "stringByReplacingMatchesInString:options:range:withTemplate:",
            digits,
            &[
                FoundationValue::Object(digits_text),
                FoundationValue::Int(4),
                FoundationValue::Range { location: 0, length: 5 },
                FoundationValue::Object(template),
            ],
        ));
        assert_eq!(text(&rt, replaced), "[1][2]a34");
        // Template $10 with one group is group 1 plus "0".
        let one = make(&mut rt, "(\\d+)", 0);
        let source = rt.nsstring("a12");
        let template = rt.nsstring("$10");
        let replaced = obj(send(
            &mut rt,
            "NSRegularExpression",
            "stringByReplacingMatchesInString:options:range:withTemplate:",
            one,
            &[
                FoundationValue::Object(source),
                FoundationValue::Int(0),
                FoundationValue::Range { location: 0, length: 3 },
                FoundationValue::Object(template),
            ],
        ));
        assert_eq!(text(&rt, replaced), "a120");
        // replacementStringForResult offset shifts ranges
        // into an edited string.
        let first = obj(send(
            &mut rt,
            "NSRegularExpression",
            "firstMatchInString:options:range:",
            one,
            &[
                FoundationValue::Object(source),
                FoundationValue::Int(0),
                FoundationValue::Range { location: 0, length: 3 },
            ],
        ));
        let edited = rt.nsstring("xxa12");
        let template = rt.nsstring("<$1>");
        let replacement = obj(send(
            &mut rt,
            "NSRegularExpression",
            "replacementStringForResult:inString:offset:template:",
            one,
            &[
                FoundationValue::Object(first),
                FoundationValue::Object(edited),
                FoundationValue::Int(2),
                FoundationValue::Object(template),
            ],
        ));
        assert_eq!(text(&rt, replacement), "<12>");
        // Equality and hash by pattern + options; the
        // description is the pattern.
        let same = make(&mut rt, "(\\d+)", 0);
        let other_options = make(&mut rt, "(\\d+)", 1);
        assert!(rt.objects_equal(one, same));
        assert_eq!(rt.object_hash(one), rt.object_hash(same));
        assert!(!rt.objects_equal(one, other_options));
        assert_eq!(rt.object_description(one), "(\\d+)");
    }


    #[test]
    fn http_cookie_storage_policy_matching_persistence_and_edges() {
        let mut rt = FoundationRuntime::new();
        let root = std::env::temp_dir().join(format!(
            "ios-runtime-cookie-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        rt.set_sandbox_root(root.clone());
        assert_eq!(foundation_superclass("NSHTTPCookie"), Some("NSObject"));
        assert_eq!(
            foundation_superclass("NSHTTPCookieStorage"),
            Some("NSObject")
        );
        let domain = |e: &FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain.clone(),
            other => format!("{other:?}"),
        };
        let ov = FoundationValue::Object;
        let boolean = |v: FoundationValue| matches!(v, FoundationValue::Bool(true));
        let dict = |rt: &mut FoundationRuntime, pairs: &[(&str, ObjectId)]| {
            let entries = pairs
                .iter()
                .map(|(k, v)| (rt.nsstring(k), *v))
                .collect();
            rt.alloc(FoundationObject::Dictionary {
                entries,
                mutable: false,
            })
        };
        let s = |rt: &mut FoundationRuntime, v: &str| rt.nsstring(v);
        let cookie = |rt: &mut FoundationRuntime,
                      name: &str,
                      value: &str,
                      domain: &str,
                      path: &str| {
            let (n, v, d, p) = (
                s(rt, name),
                s(rt, value),
                s(rt, domain),
                s(rt, path),
            );
            let props = dict(
                rt,
                &[
                    ("NSHTTPCookieName", n),
                    ("NSHTTPCookieValue", v),
                    ("NSHTTPCookieDomain", d),
                    ("NSHTTPCookiePath", p),
                ],
            );
            obj(send_class(rt, "NSHTTPCookie", "cookieWithProperties:", &[ov(props)]))
        };
        let url = |rt: &mut FoundationRuntime, v: &str| {
            rt.alloc(FoundationObject::Url(crate::parse_url(v)))
        };
        let names = |rt: &mut FoundationRuntime, array: ObjectId| -> Vec<String> {
            match rt.objects.get(&array) {
                Some(FoundationObject::Array(items)) => items
                    .clone()
                    .into_iter()
                    .map(|id| {
                        let value = send(rt, "NSHTTPCookie", "name", id, &[]);
                        strval(rt, value)
                    })
                    .collect(),
                _ => panic!("not an array"),
            }
        };
        let count = |rt: &FoundationRuntime, array: ObjectId| match rt.objects.get(&array) {
            Some(FoundationObject::Array(items)) => items.len(),
            _ => panic!("not an array"),
        };
        let future = rt.now() - crate::wave1::REFERENCE_DATE_EPOCH + 3600.0;

        // Properties: secure/HTTPOnly/SameSite/expiry and
        // the Swift-name aliases; invalid answers nil,
        // nil/wrong-type arguments raise.
        let (n, v, d, p, sec, ss) = (
            s(&mut rt, "sid"),
            s(&mut rt, "abc=1"),
            s(&mut rt, ".Example.COM"),
            s(&mut rt, "/app"),
            s(&mut rt, "TRUE"),
            s(&mut rt, "strict"),
        );
        let http_only = rt.alloc(FoundationObject::Number(NumberValue::Bool(true)));
        let expires = rt.alloc(FoundationObject::Date(future));
        let props = dict(
            &mut rt,
            &[
                ("NSHTTPCookieName", n),
                ("NSHTTPCookieValue", v),
                ("NSHTTPCookieDomain", d),
                ("NSHTTPCookiePath", p),
                ("NSHTTPCookieSecure", sec),
                ("NSHTTPCookieHTTPOnly", http_only),
                ("NSHTTPCookieSameSitePolicy", ss),
                ("NSHTTPCookieExpires", expires),
            ],
        );
        let sid = obj(send_class(
            &mut rt,
            "NSHTTPCookie",
            "cookieWithProperties:",
            &[ov(props)],
        ));
        let domain_value = send(&mut rt, "NSHTTPCookie", "domain", sid, &[]);
        assert_eq!(strval(&rt, domain_value), "example.com");
        assert!(boolean(send(&mut rt, "NSHTTPCookie", "secure", sid, &[])));
        assert!(boolean(send(&mut rt, "NSHTTPCookie", "HTTPOnly", sid, &[])));
        assert!(!boolean(send(&mut rt, "NSHTTPCookie", "sessionOnly", sid, &[])));
        let same_site = send(&mut rt, "NSHTTPCookie", "sameSitePolicy", sid, &[]);
        assert_eq!(strval(&rt, same_site), "Strict");
        let (bn, bv, bd, bp) = (
            s(&mut rt, "bad name"),
            s(&mut rt, "1"),
            s(&mut rt, "example.com"),
            s(&mut rt, "/"),
        );
        let bad_props = dict(
            &mut rt,
            &[
                ("NSHTTPCookieName", bn),
                ("NSHTTPCookieValue", bv),
                ("NSHTTPCookieDomain", bd),
                ("NSHTTPCookiePath", bp),
            ],
        );
        assert!(matches!(
            send_class(&mut rt, "NSHTTPCookie", "cookieWithProperties:", &[ov(bad_props)]),
            FoundationValue::Null
        ));
        let err = rt
            .send_class_message(
                "NSHTTPCookie",
                "cookieWithProperties:",
                &[FoundationValue::Null],
            )
            .unwrap_err();
        assert_eq!(domain(&err), "NSInvalidArgumentException");
        let not_dict = s(&mut rt, "junk");
        let err = rt
            .send_class_message("NSHTTPCookie", "cookieWithProperties:", &[ov(not_dict)])
            .unwrap_err();
        assert_eq!(domain(&err), "NSInvalidArgumentException");

        // Set-Cookie: Max-Age beats past Expires, foreign
        // Domain rejected, host-only without Domain.
        let header = s(
            &mut rt,
            "id=9; Domain=.example.com; Path=/app; \
             Expires=Wed, 01 Jan 2020 00:00:00 GMT; Max-Age=3600; \
             Secure; HttpOnly; SameSite=Lax",
        );
        let fields = dict(&mut rt, &[("Set-Cookie", header)]);
        let origin = url(&mut rt, "https://sub.example.com/app/page");
        let parsed = obj(send_class(
            &mut rt,
            "NSHTTPCookie",
            "cookiesWithResponseHeaderFields:forURL:",
            &[ov(fields), ov(origin)],
        ));
        assert_eq!(count(&rt, parsed), 1);
        let header2 = s(&mut rt, "x=1; Domain=.other.com; Path=/");
        let fields2 = dict(&mut rt, &[("Set-Cookie", header2)]);
        let foreign = obj(send_class(
            &mut rt,
            "NSHTTPCookie",
            "cookiesWithResponseHeaderFields:forURL:",
            &[ov(fields2), ov(origin)],
        ));
        assert_eq!(count(&rt, foreign), 0);
        let header3 = s(&mut rt, "h=1; Path=/");
        let fields3 = dict(&mut rt, &[("set-cookie", header3)]);
        let host_only = obj(send_class(
            &mut rt,
            "NSHTTPCookie",
            "cookiesWithResponseHeaderFields:forURL:",
            &[ov(fields3), ov(origin)],
        ));
        assert_eq!(count(&rt, host_only), 1);

        // Storage matching: subdomain vs host-only, path
        // boundary, secure scheme, port list.
        let storage = rt.alloc_default("NSHTTPCookieStorage").unwrap();
        let wide = cookie(&mut rt, "wide", "1", ".example.com", "/app");
        send(&mut rt, "NSHTTPCookieStorage", "setCookie:", storage, &[ov(wide)]);
        let host = cookie(&mut rt, "host", "2", "example.com", "/");
        send(&mut rt, "NSHTTPCookieStorage", "setCookie:", storage, &[ov(host)]);
        send(&mut rt, "NSHTTPCookieStorage", "setCookie:", storage, &[ov(sid)]);
        let (pn, pv, pd, pp) = (
            s(&mut rt, "porty"),
            s(&mut rt, "1"),
            s(&mut rt, ".example.com"),
            s(&mut rt, "/"),
        );
        let port_num = rt.alloc(FoundationObject::Number(NumberValue::Int(8443)));
        let ports = rt.alloc(FoundationObject::Array(vec![port_num]));
        let port_props = dict(
            &mut rt,
            &[
                ("NSHTTPCookieName", pn),
                ("NSHTTPCookieValue", pv),
                ("NSHTTPCookieDomain", pd),
                ("NSHTTPCookiePath", pp),
                ("NSHTTPCookiePort", ports),
            ],
        );
        let porty = obj(send_class(
            &mut rt,
            "NSHTTPCookie",
            "cookieWithProperties:",
            &[ov(port_props)],
        ));
        send(&mut rt, "NSHTTPCookieStorage", "setCookie:", storage, &[ov(porty)]);
        let sub_url = url(&mut rt, "https://sub.example.com/app/page");
        let sub = obj(send(
            &mut rt,
            "NSHTTPCookieStorage",
            "cookiesForURL:",
            storage,
            &[ov(sub_url)],
        ));
        assert_eq!(names(&mut rt, sub), vec!["wide", "sid"]);
        let boundary_url = url(&mut rt, "https://example.com/apple");
        let boundary = obj(send(
            &mut rt,
            "NSHTTPCookieStorage",
            "cookiesForURL:",
            storage,
            &[ov(boundary_url)],
        ));
        assert_eq!(names(&mut rt, boundary), vec!["host"]);
        let port_url = url(&mut rt, "https://example.com:8443/");
        let ported = obj(send(
            &mut rt,
            "NSHTTPCookieStorage",
            "cookiesForURL:",
            storage,
            &[ov(port_url)],
        ));
        assert!(names(&mut rt, ported).contains(&"porty".to_string()));
        let err = rt
            .send_message(
                "NSHTTPCookieStorage",
                "cookiesForURL:",
                storage,
                &[FoundationValue::Null],
            )
            .unwrap_err();
        assert_eq!(domain(&err), "NSInvalidArgumentException");

        // Replace by identity; expired set deletes; delete
        // by identity through another object.
        let wide2 = cookie(&mut rt, "wide", "new", ".example.com", "/app");
        send(&mut rt, "NSHTTPCookieStorage", "setCookie:", storage, &[ov(wide2)]);
        let all = obj(send(&mut rt, "NSHTTPCookieStorage", "cookies", storage, &[]));
        assert_eq!(count(&rt, all), 4);
        let (en, ev, ed, ep) = (
            s(&mut rt, "wide"),
            s(&mut rt, "gone"),
            s(&mut rt, ".example.com"),
            s(&mut rt, "/app"),
        );
        let past = rt.alloc(FoundationObject::Date(future - 7200.0));
        let expired_props = dict(
            &mut rt,
            &[
                ("NSHTTPCookieName", en),
                ("NSHTTPCookieValue", ev),
                ("NSHTTPCookieDomain", ed),
                ("NSHTTPCookiePath", ep),
                ("NSHTTPCookieExpires", past),
            ],
        );
        let expired = obj(send_class(
            &mut rt,
            "NSHTTPCookie",
            "cookieWithProperties:",
            &[ov(expired_props)],
        ));
        send(&mut rt, "NSHTTPCookieStorage", "setCookie:", storage, &[ov(expired)]);
        let all = obj(send(&mut rt, "NSHTTPCookieStorage", "cookies", storage, &[]));
        assert_eq!(count(&rt, all), 3);
        let host_alias = cookie(&mut rt, "host", "other", "example.com", "/");
        send(
            &mut rt,
            "NSHTTPCookieStorage",
            "deleteCookie:",
            storage,
            &[ov(host_alias)],
        );
        let all = obj(send(&mut rt, "NSHTTPCookieStorage", "cookies", storage, &[]));
        assert_eq!(count(&rt, all), 2);

        // Accept policies and foreign-domain rejection.
        send(
            &mut rt,
            "NSHTTPCookieStorage",
            "setCookieAcceptPolicy:",
            storage,
            &[FoundationValue::Int(1)],
        );
        let never = cookie(&mut rt, "never", "1", "example.com", "/");
        send(&mut rt, "NSHTTPCookieStorage", "setCookie:", storage, &[ov(never)]);
        let all = obj(send(&mut rt, "NSHTTPCookieStorage", "cookies", storage, &[]));
        assert_eq!(count(&rt, all), 2);
        let err = rt
            .send_message(
                "NSHTTPCookieStorage",
                "setCookieAcceptPolicy:",
                storage,
                &[FoundationValue::Int(9)],
            )
            .unwrap_err();
        assert_eq!(domain(&err), "NSInvalidArgumentException");
        send(
            &mut rt,
            "NSHTTPCookieStorage",
            "setCookieAcceptPolicy:",
            storage,
            &[FoundationValue::Int(2)],
        );
        let tp = cookie(&mut rt, "tp", "1", ".tracker.com", "/");
        let tp_list = rt.alloc(FoundationObject::Array(vec![tp]));
        let tp_url = url(&mut rt, "https://ads.tracker.com/");
        let main_url = url(&mut rt, "https://example.com/");
        send(
            &mut rt,
            "NSHTTPCookieStorage",
            "setCookies:forURL:mainDocumentURL:",
            storage,
            &[ov(tp_list), ov(tp_url), ov(main_url)],
        );
        let all = obj(send(&mut rt, "NSHTTPCookieStorage", "cookies", storage, &[]));
        assert_eq!(count(&rt, all), 2);
        let fp = cookie(&mut rt, "fp", "1", ".example.com", "/");
        let fp_list = rt.alloc(FoundationObject::Array(vec![fp]));
        let fp_url = url(&mut rt, "https://sub.example.com/");
        send(
            &mut rt,
            "NSHTTPCookieStorage",
            "setCookies:forURL:mainDocumentURL:",
            storage,
            &[ov(fp_list), ov(fp_url), ov(main_url)],
        );
        let all = obj(send(&mut rt, "NSHTTPCookieStorage", "cookies", storage, &[]));
        assert_eq!(count(&rt, all), 3);
        send(
            &mut rt,
            "NSHTTPCookieStorage",
            "setCookieAcceptPolicy:",
            storage,
            &[FoundationValue::Int(0)],
        );

        // Task cookies: store and get through a session
        // task's request URL; completion block queued.
        let task_url = url(&mut rt, "https://example.com/app");
        let request = rt.alloc(FoundationObject::UrlRequest(
            crate::wave1::UrlRequestState {
                url: Some(task_url),
                ..Default::default()
            },
        ));
        let task = rt.alloc(FoundationObject::UrlSessionTask(
            crate::wave1::UrlSessionTaskState {
                request: Some(request),
                ..Default::default()
            },
        ));
        let tc = cookie(&mut rt, "tasky", "1", ".example.com", "/app");
        let tc_list = rt.alloc(FoundationObject::Array(vec![tc]));
        send(
            &mut rt,
            "NSHTTPCookieStorage",
            "storeCookies:forTask:",
            storage,
            &[ov(tc_list), ov(task)],
        );
        send(
            &mut rt,
            "NSHTTPCookieStorage",
            "getCookiesForTask:completionHandler:",
            storage,
            &[ov(task), FoundationValue::GuestAddr(0x1234)],
        );
        let blocks = rt.take_pending_blocks();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].block, 0x1234);
        assert!(names(&mut rt, blocks[0].objects[0]).contains(&"tasky".to_string()));

        // Request header fields: join and empty.
        let pair = rt.alloc(FoundationObject::Array(vec![sid, wide2]));
        let header_fields = obj(send_class(
            &mut rt,
            "NSHTTPCookie",
            "requestHeaderFieldsWithCookies:",
            &[ov(pair)],
        ));
        let cookie_key = s(&mut rt, "Cookie");
        let joined = obj(send(
            &mut rt,
            "NSDictionary",
            "objectForKey:",
            header_fields,
            &[ov(cookie_key)],
        ));
        assert_eq!(text(&rt, joined), "sid=abc=1; wide=new");
        let empty = rt.alloc(FoundationObject::Array(Vec::new()));
        let empty_fields = obj(send_class(
            &mut rt,
            "NSHTTPCookie",
            "requestHeaderFieldsWithCookies:",
            &[ov(empty)],
        ));
        assert_eq!(
            int(send(&mut rt, "NSDictionary", "count", empty_fields, &[])),
            0
        );

        // Persistence: shared storage keeps non-session
        // cookies across runtimes on the same sandbox,
        // session cookies do not reload, group storages
        // are distinct and stable.
        let shared = obj(send_class(
            &mut rt,
            "NSHTTPCookieStorage",
            "sharedHTTPCookieStorage",
            &[],
        ));
        let shared_again = obj(send_class(
            &mut rt,
            "NSHTTPCookieStorage",
            "sharedHTTPCookieStorage",
            &[],
        ));
        assert_eq!(shared, shared_again);
        let (kn, kv, kd, kp) = (
            s(&mut rt, "kept"),
            s(&mut rt, "1"),
            s(&mut rt, "gate.example.com"),
            s(&mut rt, "/"),
        );
        let kept_expires = rt.alloc(FoundationObject::Date(future + 86400.0));
        let kept_props = dict(
            &mut rt,
            &[
                ("NSHTTPCookieName", kn),
                ("NSHTTPCookieValue", kv),
                ("NSHTTPCookieDomain", kd),
                ("NSHTTPCookiePath", kp),
                ("NSHTTPCookieExpires", kept_expires),
            ],
        );
        let kept = obj(send_class(
            &mut rt,
            "NSHTTPCookie",
            "cookieWithProperties:",
            &[ov(kept_props)],
        ));
        send(&mut rt, "NSHTTPCookieStorage", "setCookie:", shared, &[ov(kept)]);
        let session = cookie(&mut rt, "sess", "1", "gate.example.com", "/");
        send(&mut rt, "NSHTTPCookieStorage", "setCookie:", shared, &[ov(session)]);
        let group_id = s(&mut rt, "group.gate.a");
        let group = obj(send_class(
            &mut rt,
            "NSHTTPCookieStorage",
            "sharedCookieStorageForGroupContainerIdentifier:",
            &[ov(group_id)],
        ));
        assert_ne!(group, shared);
        let err = rt
            .send_class_message(
                "NSHTTPCookieStorage",
                "sharedCookieStorageForGroupContainerIdentifier:",
                &[FoundationValue::Null],
            )
            .unwrap_err();
        assert_eq!(domain(&err), "NSInvalidArgumentException");

        let mut rt2 = FoundationRuntime::new();
        rt2.set_sandbox_root(root.clone());
        let shared2 = obj(send_class(
            &mut rt2,
            "NSHTTPCookieStorage",
            "sharedHTTPCookieStorage",
            &[],
        ));
        let reloaded = obj(send(
            &mut rt2,
            "NSHTTPCookieStorage",
            "cookies",
            shared2,
            &[],
        ));
        let reloaded_names = names(&mut rt2, reloaded);
        assert!(reloaded_names.contains(&"kept".to_string()));
        assert!(!reloaded_names.contains(&"sess".to_string()));

        // removeCookiesSinceDate and nil descriptors.
        let since = rt.alloc(FoundationObject::Date(future - 7200.0));
        send(
            &mut rt,
            "NSHTTPCookieStorage",
            "removeCookiesSinceDate:",
            storage,
            &[ov(since)],
        );
        let all = obj(send(&mut rt, "NSHTTPCookieStorage", "cookies", storage, &[]));
        assert_eq!(count(&rt, all), 0);
        let sorted = obj(send(
            &mut rt,
            "NSHTTPCookieStorage",
            "sortedCookiesUsingDescriptors:",
            storage,
            &[FoundationValue::Null],
        ));
        assert_eq!(count(&rt, sorted), 0);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn net_service_publish_browse_resolve_and_edges() {
        use crate::wave1::NetArg;
        let mut rt = FoundationRuntime::new();
        assert_eq!(foundation_superclass("NSNetService"), Some("NSObject"));
        assert_eq!(
            foundation_superclass("NSNetServiceBrowser"),
            Some("NSObject")
        );
        let ov = FoundationValue::Object;
        let boolean = |v: FoundationValue| matches!(v, FoundationValue::Bool(true));
        let selectors = |rt: &mut FoundationRuntime| -> Vec<String> {
            rt.take_pending_net_events()
                .into_iter()
                .map(|event| event.selector)
                .collect()
        };
        let make_service = |rt: &mut FoundationRuntime,
                            domain: &str,
                            kind: &str,
                            name: &str,
                            port: i64| {
            let service = rt.alloc_default("NSNetService").unwrap();
            let (d, t, n) = (rt.nsstring(domain), rt.nsstring(kind), rt.nsstring(name));
            obj(send(
                rt,
                "NSNetService",
                "initWithDomain:type:name:port:",
                service,
                &[ov(d), ov(t), ov(n), FoundationValue::Int(port)],
            ))
        };
        let schedule = |rt: &mut FoundationRuntime, class: &str, object: ObjectId| {
            let delegate = rt.nsstring("delegate");
            send(rt, class, "setDelegate:", object, &[ov(delegate)]);
            let run_loop = rt.nsstring("runloop");
            let mode = rt.nsstring("kCFRunLoopDefaultMode");
            send(
                rt,
                class,
                "scheduleInRunLoop:forMode:",
                object,
                &[ov(run_loop), ov(mode)],
            );
        };

        // Init normalization: empty domain is local., type
        // lowercased with trailing dot, empty name is the
        // computer name. Nothing resolved yet.
        let service = make_service(&mut rt, "", "_Gate._TCP", "", 8123);
        assert_eq!(rt.class_name_of(service).unwrap(), "NSNetService");
        let domain = obj(send(&mut rt, "NSNetService", "domain", service, &[]));
        assert_eq!(text(&rt, domain), "local.");
        let kind = obj(send(&mut rt, "NSNetService", "type", service, &[]));
        assert_eq!(text(&rt, kind), "_gate._tcp.");
        let name = obj(send(&mut rt, "NSNetService", "name", service, &[]));
        assert_eq!(text(&rt, name), "iphone");
        assert_eq!(
            send(&mut rt, "NSNetService", "port", service, &[]),
            FoundationValue::Int(8123)
        );
        assert_eq!(
            send(&mut rt, "NSNetService", "hostName", service, &[]),
            FoundationValue::Null
        );
        assert_eq!(
            send(&mut rt, "NSNetService", "TXTRecordData", service, &[]),
            FoundationValue::Null
        );
        assert!(rt.object_description(service).contains("_gate._tcp."));

        // TXT dictionary round-trip: sorted keys, NSData
        // and NSString values, a valueless key is NSNull.
        let (k1, v1) = (rt.nsstring("path"), rt.nsstring("/gate"));
        let k2 = rt.nsstring("flag");
        let null = rt.alloc(FoundationObject::Null);
        let dict = rt.nsdictionary(&[(k1, v1), (k2, null)]).unwrap();
        let txt = obj(send_class(
            &mut rt,
            "NSNetService",
            "dataFromTXTRecordDictionary:",
            &[ov(dict)],
        ));
        let bytes = rt.data_value(txt).unwrap();
        assert_eq!(bytes, b"\x04flag\x0apath=/gate".to_vec());
        let back = obj(send_class(
            &mut rt,
            "NSNetService",
            "dictionaryFromTXTRecordData:",
            &[ov(txt)],
        ));
        let entries = rt.nsdictionary_entries(back).unwrap();
        assert_eq!(entries.len(), 2);
        let path_value = entries
            .iter()
            .find(|(k, _)| text(&rt, *k) == "path")
            .map(|(_, v)| rt.data_value(*v).unwrap())
            .unwrap();
        assert_eq!(path_value, b"/gate".to_vec());
        let flag_value = entries
            .iter()
            .find(|(k, _)| text(&rt, *k) == "flag")
            .map(|(_, v)| *v)
            .unwrap();
        assert!(matches!(
            rt.objects.get(&flag_value),
            Some(FoundationObject::Null)
        ));
        // Malformed TXT data answers nil; setting it is NO.
        let bad = rt.alloc(FoundationObject::Data(vec![9, b'a']));
        assert_eq!(
            send_class(
                &mut rt,
                "NSNetService",
                "dictionaryFromTXTRecordData:",
                &[ov(bad)]
            ),
            FoundationValue::Null
        );
        assert!(!boolean(send(
            &mut rt,
            "NSNetService",
            "setTXTRecordData:",
            service,
            &[ov(bad)]
        )));
        assert!(boolean(send(
            &mut rt,
            "NSNetService",
            "setTXTRecordData:",
            service,
            &[ov(txt)]
        )));

        // Unscheduled publish registers silently; a second
        // scheduled publish of the same identity collides.
        send(&mut rt, "NSNetService", "publish", service, &[]);
        assert!(selectors(&mut rt).is_empty());
        let host = obj(send(&mut rt, "NSNetService", "hostName", service, &[]));
        assert_eq!(text(&rt, host), "iphone.local.");
        let addresses = obj(send(&mut rt, "NSNetService", "addresses", service, &[]));
        let items = match rt.objects.get(&addresses) {
            Some(FoundationObject::Array(items)) => items.clone(),
            other => panic!("expected array, got {other:?}"),
        };
        assert_eq!(items.len(), 2);
        let v4 = rt.data_value(items[0]).unwrap();
        assert_eq!(&v4[..8], &[16, 2, 0x1f, 0xbb, 127, 0, 0, 1]);
        let rival = make_service(&mut rt, "local.", "_gate._tcp.", "iphone", 9000);
        schedule(&mut rt, "NSNetService", rival);
        send(&mut rt, "NSNetService", "publish", rival, &[]);
        let events = rt.take_pending_net_events();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].selector, "netServiceWillPublish:");
        assert_eq!(events[1].selector, "netService:didNotPublish:");
        let dict = match &events[1].args[1] {
            NetArg::Object(id) => *id,
            other => panic!("expected error dict, got {other:?}"),
        };
        let code = rt
            .nsdictionary_entries(dict)
            .unwrap()
            .into_iter()
            .find(|(k, _)| text(&rt, *k) == "NSNetServicesErrorCode")
            .map(|(_, v)| rt.nsnumber_int_value(v).unwrap())
            .unwrap();
        assert_eq!(code, -72002);

        // Browser finds the published service, moreComing
        // NO on the last; a second search is an activity
        // error; stop reports didStopSearch.
        let browser = rt.alloc_default("NSNetServiceBrowser").unwrap();
        obj(send(&mut rt, "NSNetServiceBrowser", "init", browser, &[]));
        assert!(!boolean(send(
            &mut rt,
            "NSNetServiceBrowser",
            "includesPeerToPeer",
            browser,
            &[]
        )));
        send(
            &mut rt,
            "NSNetServiceBrowser",
            "setIncludesPeerToPeer:",
            browser,
            &[FoundationValue::Bool(true)],
        );
        assert!(boolean(send(
            &mut rt,
            "NSNetServiceBrowser",
            "includesPeerToPeer",
            browser,
            &[]
        )));
        schedule(&mut rt, "NSNetServiceBrowser", browser);
        let (t, d) = (rt.nsstring("_gate._tcp."), rt.nsstring("local."));
        send(
            &mut rt,
            "NSNetServiceBrowser",
            "searchForServicesOfType:inDomain:",
            browser,
            &[ov(t), ov(d)],
        );
        let events = rt.take_pending_net_events();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].selector, "netServiceBrowserWillSearch:");
        assert_eq!(
            events[1].selector,
            "netServiceBrowser:didFindService:moreComing:"
        );
        assert_eq!(events[1].args[2], NetArg::Int(0));
        let found = match &events[1].args[1] {
            NetArg::Object(id) => *id,
            other => panic!("expected found service, got {other:?}"),
        };
        assert_ne!(found, service);
        assert_eq!(
            send(&mut rt, "NSNetService", "port", found, &[]),
            FoundationValue::Int(8123)
        );
        assert_eq!(
            send(&mut rt, "NSNetService", "hostName", found, &[]),
            FoundationValue::Null
        );
        let (t, d) = (rt.nsstring("_gate._tcp."), rt.nsstring("local."));
        send(
            &mut rt,
            "NSNetServiceBrowser",
            "searchForServicesOfType:inDomain:",
            browser,
            &[ov(t), ov(d)],
        );
        assert_eq!(selectors(&mut rt), vec!["netServiceBrowser:didNotSearch:"]);

        // Resolve the found copy: host, addresses, TXT and
        // port arrive; monitoring reports the TXT record.
        schedule(&mut rt, "NSNetService", found);
        send(
            &mut rt,
            "NSNetService",
            "resolveWithTimeout:",
            found,
            &[FoundationValue::Double(5.0)],
        );
        assert_eq!(
            selectors(&mut rt),
            vec!["netServiceWillResolve:", "netServiceDidResolveAddress:"]
        );
        let host = obj(send(&mut rt, "NSNetService", "hostName", found, &[]));
        assert_eq!(text(&rt, host), "iphone.local.");
        let found_txt = obj(send(&mut rt, "NSNetService", "TXTRecordData", found, &[]));
        assert_eq!(rt.data_value(found_txt).unwrap(), bytes);
        send(&mut rt, "NSNetService", "startMonitoring", found, &[]);
        assert_eq!(
            selectors(&mut rt),
            vec!["netService:didUpdateTXTRecordData:"]
        );
        // A TXT change on the published service reaches
        // the monitor.
        let (k, v) = (rt.nsstring("path"), rt.nsstring("/new"));
        let dict = rt.nsdictionary(&[(k, v)]).unwrap();
        let new_txt = obj(send_class(
            &mut rt,
            "NSNetService",
            "dataFromTXTRecordDictionary:",
            &[ov(dict)],
        ));
        send(
            &mut rt,
            "NSNetService",
            "setTXTRecordData:",
            service,
            &[ov(new_txt)],
        );
        assert_eq!(
            selectors(&mut rt),
            vec!["netService:didUpdateTXTRecordData:"]
        );

        // Stopping the published service removes it from
        // the searching browser; resolving after that is
        // not-found. Browser stop ends the search.
        send(&mut rt, "NSNetService", "stop", service, &[]);
        assert_eq!(
            selectors(&mut rt),
            vec!["netServiceBrowser:didRemoveService:moreComing:"]
        );
        let ghost = make_service(&mut rt, "local.", "_gate._tcp.", "iphone", 0);
        schedule(&mut rt, "NSNetService", ghost);
        send(
            &mut rt,
            "NSNetService",
            "resolveWithTimeout:",
            ghost,
            &[FoundationValue::Double(1.0)],
        );
        assert_eq!(
            selectors(&mut rt),
            vec!["netServiceWillResolve:", "netService:didNotResolve:"]
        );
        send(&mut rt, "NSNetServiceBrowser", "stop", browser, &[]);
        assert_eq!(
            selectors(&mut rt),
            vec!["netServiceBrowserDidStopSearch:"]
        );
        // Domain search finds local. only.
        send(
            &mut rt,
            "NSNetServiceBrowser",
            "searchForBrowsableDomains",
            browser,
            &[],
        );
        assert_eq!(
            selectors(&mut rt),
            vec![
                "netServiceBrowserWillSearch:",
                "netServiceBrowser:didFindDomain:moreComing:"
            ]
        );
        send(&mut rt, "NSNetServiceBrowser", "stop", browser, &[]);
        let _ = selectors(&mut rt);
        // Idle stop is silent.
        send(&mut rt, "NSNetServiceBrowser", "stop", browser, &[]);
        assert!(selectors(&mut rt).is_empty());

        // Nil and wrong-type arguments raise
        // NSInvalidArgumentException; invalid domain, type,
        // name and port raise too.
        let domain = |e: &FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain.clone(),
            other => format!("{other:?}"),
        };
        let fresh = rt.alloc_default("NSNetService").unwrap();
        for (d, t, n, p) in [
            ("bad domain!", "_gate._tcp.", "x", 1),
            ("local.", "gate", "x", 1),
            ("local.", "_gate._sctp.", "x", 1),
            ("local.", "_gate._tcp.", "bad\tname", 1),
            ("local.", "_gate._tcp.", "x", 70000),
            ("local.", "_gate._tcp.", "x", -1),
        ] {
            let (d, t, n) = (rt.nsstring(d), rt.nsstring(t), rt.nsstring(n));
            let err = rt
                .send_message(
                    "NSNetService",
                    "initWithDomain:type:name:port:",
                    fresh,
                    &[ov(d), ov(t), ov(n), FoundationValue::Int(p)],
                )
                .unwrap_err();
            assert_eq!(domain(&err), "NSInvalidArgumentException");
        }
        let number = rt.nsnumber_int(7);
        let (t, n) = (rt.nsstring("_gate._tcp."), rt.nsstring("x"));
        let err = rt
            .send_message(
                "NSNetService",
                "initWithDomain:type:name:",
                fresh,
                &[FoundationValue::Null, ov(t), ov(n)],
            )
            .unwrap_err();
        assert_eq!(domain(&err), "NSInvalidArgumentException");
        let (d, n) = (rt.nsstring("local."), rt.nsstring("x"));
        let err = rt
            .send_message(
                "NSNetService",
                "initWithDomain:type:name:",
                fresh,
                &[ov(d), ov(number), ov(n)],
            )
            .unwrap_err();
        assert_eq!(domain(&err), "NSInvalidArgumentException");
        let err = rt
            .send_message(
                "NSNetService",
                "setTXTRecordData:",
                service,
                &[ov(number)],
            )
            .unwrap_err();
        assert_eq!(domain(&err), "NSInvalidArgumentException");
        let err = rt
            .send_message(
                "NSNetService",
                "resolveWithTimeout:",
                service,
                &[ov(number)],
            )
            .unwrap_err();
        assert_eq!(domain(&err), "NSInvalidArgumentException");
        let err = rt
            .send_class_message(
                "NSNetService",
                "dataFromTXTRecordDictionary:",
                &[FoundationValue::Null],
            )
            .unwrap_err();
        assert_eq!(domain(&err), "NSInvalidArgumentException");
        let (t, d) = (rt.nsstring("bogus"), rt.nsstring("local."));
        let err = rt
            .send_message(
                "NSNetServiceBrowser",
                "searchForServicesOfType:inDomain:",
                browser,
                &[ov(t), ov(d)],
            )
            .unwrap_err();
        assert_eq!(domain(&err), "NSInvalidArgumentException");
    }

    #[test]
    fn ubiquitous_kv_store_local_persistence_and_edges() {
        let root = std::env::temp_dir().join(format!(
            "ios-runtime-kvstore-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let mut rt = FoundationRuntime::new();
        rt.set_sandbox_root(root.clone());
        assert_eq!(
            foundation_superclass("NSUbiquitousKeyValueStore"),
            Some("NSObject")
        );
        let ov = FoundationValue::Object;
        let cls = "NSUbiquitousKeyValueStore";
        let domain = |e: &FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain.clone(),
            other => format!("{other:?}"),
        };
        let key = |rt: &mut FoundationRuntime, name: &str| rt.nsstring(name);

        // defaultStore identity; a plain alloc/init handle
        // shares the same local store.
        let store = obj(send_class(&mut rt, cls, "defaultStore", &[]));
        assert_eq!(obj(send_class(&mut rt, cls, "defaultStore", &[])), store);
        assert_eq!(rt.class_name_of(store).unwrap(), cls);
        let plain = rt.alloc_default(cls).unwrap();
        let plain = obj(send(&mut rt, cls, "init", plain, &[]));
        assert_ne!(plain, store);

        // Typed round-trips through every setter/getter.
        let (v, k) = (rt.nsstring("hello"), key(&mut rt, "greeting"));
        send(&mut rt, cls, "setString:forKey:", store, &[ov(v), ov(k)]);
        let got = obj(send(&mut rt, cls, "stringForKey:", plain, &[ov(k)]));
        assert_eq!(text(&rt, got), "hello");
        let k = key(&mut rt, "flag");
        send(&mut rt, cls, "setBool:forKey:", store, &[FoundationValue::Bool(true), ov(k)]);
        assert_eq!(
            send(&mut rt, cls, "boolForKey:", store, &[ov(k)]),
            FoundationValue::Bool(true)
        );
        let k = key(&mut rt, "count");
        send(&mut rt, cls, "setLongLong:forKey:", store, &[FoundationValue::Int(-42), ov(k)]);
        assert_eq!(
            send(&mut rt, cls, "longLongForKey:", store, &[ov(k)]),
            FoundationValue::Int(-42)
        );
        let k = key(&mut rt, "ratio");
        send(&mut rt, cls, "setDouble:forKey:", store, &[FoundationValue::Double(2.5), ov(k)]);
        assert_eq!(
            send(&mut rt, cls, "doubleForKey:", store, &[ov(k)]),
            FoundationValue::Double(2.5)
        );
        let (a, b) = (rt.nsstring("a"), rt.nsstring("b"));
        let array = rt.nsarray(&[a, b]);
        let k = key(&mut rt, "list");
        send(&mut rt, cls, "setArray:forKey:", store, &[ov(array), ov(k)]);
        let got = obj(send(&mut rt, cls, "arrayForKey:", store, &[ov(k)]));
        assert_eq!(rt.nsarray_count(got).unwrap(), 2);
        let (dk, dv) = (rt.nsstring("inner"), rt.nsstring("x"));
        let dict = rt.nsdictionary(&[(dk, dv)]).unwrap();
        let k = key(&mut rt, "map");
        send(&mut rt, cls, "setDictionary:forKey:", store, &[ov(dict), ov(k)]);
        let got = obj(send(&mut rt, cls, "dictionaryForKey:", store, &[ov(k)]));
        assert_eq!(rt.nsdictionary_count(got).unwrap(), 1);
        let data = rt.nsdata(&[1, 2, 3]);
        let k = key(&mut rt, "blob");
        send(&mut rt, cls, "setData:forKey:", store, &[ov(data), ov(k)]);
        let got = obj(send(&mut rt, cls, "dataForKey:", store, &[ov(k)]));
        assert_eq!(rt.nsdata_bytes(got).unwrap(), vec![1, 2, 3]);
        let number = rt.nsnumber_int(7);
        let k = key(&mut rt, "num");
        send(&mut rt, cls, "setObject:forKey:", store, &[ov(number), ov(k)]);
        assert_eq!(
            int(send(&mut rt, cls, "longLongForKey:", store, &[ov(k)])),
            7
        );

        // Coercion: number answers its string form, strings
        // parse for numeric/bool, exact-type getters nil.
        let got = obj(send(&mut rt, cls, "stringForKey:", store, &[ov(k)]));
        assert_eq!(text(&rt, got), "7");
        let (v, k) = (rt.nsstring("12.5"), key(&mut rt, "textnum"));
        send(&mut rt, cls, "setString:forKey:", store, &[ov(v), ov(k)]);
        assert_eq!(
            send(&mut rt, cls, "doubleForKey:", store, &[ov(k)]),
            FoundationValue::Double(12.5)
        );
        assert_eq!(
            send(&mut rt, cls, "longLongForKey:", store, &[ov(k)]),
            FoundationValue::Int(12)
        );
        let (v, k) = (rt.nsstring("yes"), key(&mut rt, "textbool"));
        send(&mut rt, cls, "setString:forKey:", store, &[ov(v), ov(k)]);
        assert_eq!(
            send(&mut rt, cls, "boolForKey:", store, &[ov(k)]),
            FoundationValue::Bool(true)
        );
        assert_eq!(
            send(&mut rt, cls, "arrayForKey:", store, &[ov(k)]),
            FoundationValue::Null
        );
        assert_eq!(
            send(&mut rt, cls, "dataForKey:", store, &[ov(k)]),
            FoundationValue::Null
        );
        let missing = key(&mut rt, "absent");
        assert_eq!(
            send(&mut rt, cls, "objectForKey:", store, &[ov(missing)]),
            FoundationValue::Null
        );
        assert_eq!(
            send(&mut rt, cls, "boolForKey:", store, &[ov(missing)]),
            FoundationValue::Bool(false)
        );
        assert_eq!(
            send(&mut rt, cls, "longLongForKey:", store, &[ov(missing)]),
            FoundationValue::Int(0)
        );

        // Copies: mutating the original after set, or a
        // returned dictionaryRepresentation, never rewrites
        // the store.
        let mutable = rt.alloc(FoundationObject::MutableArray(vec![a]));
        let k = key(&mut rt, "copied");
        send(&mut rt, cls, "setArray:forKey:", store, &[ov(mutable), ov(k)]);
        if let Some(FoundationObject::MutableArray(items)) =
            rt.objects.get_mut(&mutable)
        {
            items.push(b);
        }
        let got = obj(send(&mut rt, cls, "arrayForKey:", store, &[ov(k)]));
        assert_eq!(rt.nsarray_count(got).unwrap(), 1);
        let rep = obj(send(&mut rt, cls, "dictionaryRepresentation", store, &[]));
        let before = rt.nsdictionary_count(rep).unwrap();
        assert!(before >= 10);
        let got = obj(send(&mut rt, cls, "objectForKey:", store, &[ov(k)]));
        assert_ne!(got, mutable);

        // Nil value removes; removeObjectForKey: removes;
        // removing an absent key is a no-op.
        let k = key(&mut rt, "greeting");
        send(&mut rt, cls, "setString:forKey:", store, &[FoundationValue::Null, ov(k)]);
        assert_eq!(
            send(&mut rt, cls, "objectForKey:", store, &[ov(k)]),
            FoundationValue::Null
        );
        let k = key(&mut rt, "flag");
        send(&mut rt, cls, "removeObjectForKey:", store, &[ov(k)]);
        send(&mut rt, cls, "removeObjectForKey:", store, &[ov(k)]);
        assert_eq!(
            send(&mut rt, cls, "objectForKey:", store, &[ov(k)]),
            FoundationValue::Null
        );

        // Notifications: first synchronize is InitialSync
        // (1) with every key, the second is silent.
        let center = obj(send_class(
            &mut rt,
            "NSNotificationCenter",
            "defaultCenter",
            &[],
        ));
        let note_name =
            rt.nsstring("NSUbiquitousKeyValueStoreDidChangeExternallyNotification");
        send(
            &mut rt,
            "NSNotificationCenter",
            "addObserverForName:object:queue:usingBlock:",
            center,
            &[
                ov(note_name),
                FoundationValue::Null,
                FoundationValue::Null,
                FoundationValue::GuestAddr(7777),
            ],
        );
        let reason_of = |rt: &FoundationRuntime, note: ObjectId| -> i64 {
            let user_info = match rt.objects.get(&note) {
                Some(FoundationObject::Notification { user_info, .. }) => {
                    user_info.unwrap()
                }
                other => panic!("expected notification, got {other:?}"),
            };
            let reason_key =
                rt.nsdictionary_entries(user_info)
                    .unwrap()
                    .into_iter()
                    .find(|(k, _)| {
                        rt.string_value(*k).as_deref()
                            == Some("NSUbiquitousKeyValueStoreChangeReasonKey")
                    })
                    .map(|(_, v)| v)
                    .unwrap();
            rt.nsnumber_int_value(reason_key).unwrap()
        };
        assert_eq!(
            send(&mut rt, cls, "synchronize", store, &[]),
            FoundationValue::Bool(true)
        );
        let pending = rt.take_pending_notifications();
        assert_eq!(pending.len(), 1);
        assert_eq!(reason_of(&rt, pending[0].notification), 1);
        assert_eq!(
            send(&mut rt, cls, "synchronize", store, &[]),
            FoundationValue::Bool(true)
        );
        assert!(rt.take_pending_notifications().is_empty());

        // Quota: an over-long key and an over-size value
        // store nothing, keep the old value, and post
        // QuotaViolationChange (2).
        let long_key = rt.nsstring(&"k".repeat(65));
        let v = rt.nsstring("nope");
        send(&mut rt, cls, "setString:forKey:", store, &[ov(v), ov(long_key)]);
        assert_eq!(
            send(&mut rt, cls, "objectForKey:", store, &[ov(long_key)]),
            FoundationValue::Null
        );
        let pending = rt.take_pending_notifications();
        assert_eq!(pending.len(), 1);
        assert_eq!(reason_of(&rt, pending[0].notification), 2);
        let big = rt.nsdata(&vec![7u8; 1024 * 1024 + 1]);
        let k = key(&mut rt, "blob");
        send(&mut rt, cls, "setData:forKey:", store, &[ov(big), ov(k)]);
        let got = obj(send(&mut rt, cls, "dataForKey:", store, &[ov(k)]));
        assert_eq!(rt.nsdata_bytes(got).unwrap(), vec![1, 2, 3]);
        let pending = rt.take_pending_notifications();
        assert_eq!(pending.len(), 1);
        assert_eq!(reason_of(&rt, pending[0].notification), 2);

        // Local persistence: a fresh runtime on the same
        // sandbox reloads the store. No iCloud involved.
        let mut rt2 = FoundationRuntime::new();
        rt2.set_sandbox_root(root.clone());
        let store2 = obj(send_class(&mut rt2, cls, "defaultStore", &[]));
        let k = rt2.nsstring("count");
        assert_eq!(
            send(&mut rt2, cls, "longLongForKey:", store2, &[ov(k)]),
            FoundationValue::Int(-42)
        );
        let k = rt2.nsstring("map");
        let got = obj(send(&mut rt2, cls, "dictionaryForKey:", store2, &[ov(k)]));
        assert_eq!(rt2.nsdictionary_count(got).unwrap(), 1);

        // Nil and wrong-type arguments raise.
        let k = key(&mut rt, "x");
        let number = rt.nsnumber_int(3);
        for (selector, args) in [
            ("objectForKey:", vec![FoundationValue::Null]),
            ("objectForKey:", vec![ov(number)]),
            ("removeObjectForKey:", vec![FoundationValue::Null]),
            ("setString:forKey:", vec![ov(number), ov(k)]),
            ("setArray:forKey:", vec![ov(number), ov(k)]),
            ("setDictionary:forKey:", vec![ov(number), ov(k)]),
            ("setData:forKey:", vec![ov(number), ov(k)]),
            ("setObject:forKey:", vec![ov(store), ov(k)]),
            ("setBool:forKey:", vec![ov(k), ov(k)]),
            ("setLongLong:forKey:", vec![ov(k), ov(k)]),
            ("setDouble:forKey:", vec![ov(k), ov(k)]),
            ("setString:forKey:", vec![ov(k), FoundationValue::Null]),
        ] {
            let err = rt
                .send_message(cls, selector, store, &args)
                .unwrap_err();
            assert_eq!(domain(&err), "NSInvalidArgumentException", "{selector}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn file_coordinator_single_process_and_edges() {
        let root = std::env::temp_dir().join(format!(
            "ios-runtime-coordinator-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("Documents")).unwrap();
        std::fs::write(root.join("Documents/note.txt"), b"hello").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(
            root.join("Documents/note.txt"),
            root.join("Documents/link.txt"),
        )
        .unwrap();
        let mut rt = FoundationRuntime::new();
        rt.set_sandbox_root(root.clone());
        assert_eq!(
            foundation_superclass("NSFileCoordinator"),
            Some("NSObject")
        );
        assert_eq!(
            foundation_superclass("NSFileAccessIntent"),
            Some("NSObject")
        );
        let ov = FoundationValue::Object;
        let domain = |e: &FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain.clone(),
            other => format!("{other:?}"),
        };
        let code = |e: &FoundationError| match e {
            FoundationError::Cocoa { code, .. } => *code,
            other => panic!("expected cocoa error, got {other:?}"),
        };
        let file_url = |rt: &mut FoundationRuntime, path: &str| {
            let arg = rt.nsstring(path);
            obj(send_class(rt, "NSURL", "fileURLWithPath:", &[ov(arg)]))
        };
        let url_path = |rt: &mut FoundationRuntime, url: ObjectId| {
            let value = send(rt, "NSURL", "path", url, &[]);
            strval(rt, value)
        };
        let note = file_url(&mut rt, "/Documents/note.txt");
        let link = file_url(&mut rt, "/Documents/link.txt");
        let coord = rt.alloc_default("NSFileCoordinator").unwrap();
        let coord = obj(send(&mut rt, "NSFileCoordinator", "init", coord, &[]));
        assert_eq!(rt.class_name_of(coord).unwrap(), "NSFileCoordinator");

        // Presenter registry: add is idempotent, order is
        // registration order, remove drops only that one.
        let presenter_a = rt.external(0xA000, "GatePresenter");
        let presenter_b = rt.external(0xB000, "GatePresenter");
        send_class(
            &mut rt,
            "NSFileCoordinator",
            "addFilePresenter:",
            &[ov(presenter_a)],
        );
        send_class(
            &mut rt,
            "NSFileCoordinator",
            "addFilePresenter:",
            &[ov(presenter_a)],
        );
        send_class(
            &mut rt,
            "NSFileCoordinator",
            "addFilePresenter:",
            &[ov(presenter_b)],
        );
        let presenters = obj(send_class(
            &mut rt,
            "NSFileCoordinator",
            "filePresenters",
            &[],
        ));
        match rt.objects.get(&presenters) {
            Some(FoundationObject::Array(items)) => {
                assert_eq!(*items, vec![presenter_a, presenter_b])
            }
            other => panic!("expected presenter array, got {other:?}"),
        }

        // purposeIdentifier round-trips and clears with nil.
        assert_eq!(
            send(&mut rt, "NSFileCoordinator", "purposeIdentifier", coord, &[]),
            FoundationValue::Null
        );
        let purpose = rt.nsstring("gate-purpose");
        send(
            &mut rt,
            "NSFileCoordinator",
            "setPurposeIdentifier:",
            coord,
            &[ov(purpose)],
        );
        let got = obj(send(
            &mut rt,
            "NSFileCoordinator",
            "purposeIdentifier",
            coord,
            &[],
        ));
        assert_eq!(text(&rt, got), "gate-purpose");
        send(
            &mut rt,
            "NSFileCoordinator",
            "setPurposeIdentifier:",
            coord,
            &[FoundationValue::Null],
        );
        assert_eq!(
            send(&mut rt, "NSFileCoordinator", "purposeIdentifier", coord, &[]),
            FoundationValue::Null
        );

        // Coordinated read queues the accessor with the URL
        // itself and notifies nobody.
        send(
            &mut rt,
            "NSFileCoordinator",
            "coordinateReadingItemAtURL:options:error:byAccessor:",
            coord,
            &[
                ov(note),
                FoundationValue::Int(0),
                FoundationValue::GuestAddr(0),
                FoundationValue::GuestAddr(0x1000),
            ],
        );
        let blocks = rt.take_pending_blocks();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].block, 0x1000);
        assert_eq!(blocks[0].objects, vec![note]);
        assert!(rt.take_pending_presenter_events().is_empty());

        // ResolvesSymbolicLink hands the accessor the target.
        send(
            &mut rt,
            "NSFileCoordinator",
            "coordinateReadingItemAtURL:options:error:byAccessor:",
            coord,
            &[
                ov(link),
                FoundationValue::Int(2),
                FoundationValue::GuestAddr(0),
                FoundationValue::GuestAddr(0x1001),
            ],
        );
        let blocks = rt.take_pending_blocks();
        assert_eq!(url_path(&mut rt, blocks[0].objects[0]), "/Documents/note.txt");

        // ForUploading hands over a snapshot copy whose
        // bytes match, under tmp, never the original.
        send(
            &mut rt,
            "NSFileCoordinator",
            "coordinateReadingItemAtURL:options:error:byAccessor:",
            coord,
            &[
                ov(note),
                FoundationValue::Int(8),
                FoundationValue::GuestAddr(0),
                FoundationValue::GuestAddr(0x1002),
            ],
        );
        let blocks = rt.take_pending_blocks();
        let snapshot = url_path(&mut rt, blocks[0].objects[0]);
        assert!(snapshot.starts_with("/tmp/coordinated-upload-"), "{snapshot}");
        assert!(snapshot.ends_with("/note.txt"), "{snapshot}");
        let host_snapshot = root.join(snapshot.trim_start_matches('/'));
        assert_eq!(std::fs::read(host_snapshot).unwrap(), b"hello");

        // Coordinated write queues the accessor, then a
        // didChange for every presenter except the
        // coordinator's own.
        let own_coord = rt.alloc_default("NSFileCoordinator").unwrap();
        let own_coord = obj(send(
            &mut rt,
            "NSFileCoordinator",
            "initWithFilePresenter:",
            own_coord,
            &[ov(presenter_a)],
        ));
        send(
            &mut rt,
            "NSFileCoordinator",
            "coordinateWritingItemAtURL:options:error:byAccessor:",
            own_coord,
            &[
                ov(note),
                FoundationValue::Int(1),
                FoundationValue::GuestAddr(0),
                FoundationValue::GuestAddr(0x1003),
            ],
        );
        assert_eq!(rt.take_pending_blocks().len(), 1);
        let events = rt.take_pending_presenter_events();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].delegate, presenter_b);
        assert_eq!(events[0].selector, "presentedItemDidChange");

        // Two-item read+write queues both URLs in order.
        let other = file_url(&mut rt, "/Documents/other.txt");
        send(
            &mut rt,
            "NSFileCoordinator",
            "coordinateReadingItemAtURL:options:writingItemAtURL:options:error:byAccessor:",
            coord,
            &[
                ov(note),
                FoundationValue::Int(0),
                ov(other),
                FoundationValue::Int(0),
                FoundationValue::GuestAddr(0),
                FoundationValue::GuestAddr(0x1004),
            ],
        );
        let blocks = rt.take_pending_blocks();
        assert_eq!(blocks[0].objects, vec![note, other]);
        assert_eq!(rt.take_pending_presenter_events().len(), 2);

        // Move notices: willMove is silent, didMove tells
        // presenters the new URL.
        send(
            &mut rt,
            "NSFileCoordinator",
            "itemAtURL:willMoveToURL:",
            coord,
            &[ov(note), ov(other)],
        );
        assert!(rt.take_pending_presenter_events().is_empty());
        send(
            &mut rt,
            "NSFileCoordinator",
            "itemAtURL:didMoveToURL:",
            coord,
            &[ov(note), ov(other)],
        );
        let events = rt.take_pending_presenter_events();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].selector, "presentedItemDidMoveToURL:");

        // Intents carry URL and options; coordinateAccess
        // grants with a nil error and notifies on writing.
        let read_intent = obj(send_class(
            &mut rt,
            "NSFileAccessIntent",
            "readingIntentWithURL:options:",
            &[ov(note), FoundationValue::Int(1)],
        ));
        assert_eq!(rt.class_name_of(read_intent).unwrap(), "NSFileAccessIntent");
        let intent_url = obj(send(
            &mut rt,
            "NSFileAccessIntent",
            "URL",
            read_intent,
            &[],
        ));
        assert_eq!(intent_url, note);
        assert_eq!(
            send(&mut rt, "NSFileAccessIntent", "options", read_intent, &[]),
            FoundationValue::Int(1)
        );
        let write_intent = obj(send_class(
            &mut rt,
            "NSFileAccessIntent",
            "writingIntentWithURL:options:",
            &[ov(other), FoundationValue::Int(2)],
        ));
        let intents = rt.nsarray(&[read_intent, write_intent]);
        let queue = obj(send_class(&mut rt, "NSOperationQueue", "mainQueue", &[]));
        send(
            &mut rt,
            "NSFileCoordinator",
            "coordinateAccessWithIntents:queue:byAccessor:",
            coord,
            &[ov(intents), ov(queue), FoundationValue::GuestAddr(0x1005)],
        );
        let blocks = rt.take_pending_blocks();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].block, 0x1005);
        assert_eq!(rt.class_name_of(blocks[0].objects[0]).unwrap(), "NSNull");
        assert_eq!(rt.take_pending_presenter_events().len(), 2);

        // Cancel fails the next coordination with
        // NSUserCancelledError and queues no accessor;
        // the coordinator then works again.
        send(&mut rt, "NSFileCoordinator", "cancel", coord, &[]);
        let err = rt
            .send_message(
                "NSFileCoordinator",
                "coordinateReadingItemAtURL:options:error:byAccessor:",
                coord,
                &[
                    ov(note),
                    FoundationValue::Int(0),
                    FoundationValue::GuestAddr(0),
                    FoundationValue::GuestAddr(0x1006),
                ],
            )
            .unwrap_err();
        assert_eq!(domain(&err), "NSCocoaErrorDomain");
        assert_eq!(code(&err), 3072);
        assert!(rt.take_pending_blocks().is_empty());
        send(
            &mut rt,
            "NSFileCoordinator",
            "coordinateReadingItemAtURL:options:error:byAccessor:",
            coord,
            &[
                ov(note),
                FoundationValue::Int(0),
                FoundationValue::GuestAddr(0),
                FoundationValue::GuestAddr(0x1007),
            ],
        );
        assert_eq!(rt.take_pending_blocks().len(), 1);

        // Cancelled intent access answers the accessor an
        // NSError instead of granting.
        send(&mut rt, "NSFileCoordinator", "cancel", coord, &[]);
        send(
            &mut rt,
            "NSFileCoordinator",
            "coordinateAccessWithIntents:queue:byAccessor:",
            coord,
            &[ov(intents), ov(queue), FoundationValue::GuestAddr(0x1008)],
        );
        let blocks = rt.take_pending_blocks();
        assert_eq!(rt.class_name_of(blocks[0].objects[0]).unwrap(), "NSError");
        assert!(rt.take_pending_presenter_events().is_empty());

        // Nil and wrong-type arguments raise
        // NSInvalidArgumentException.
        let not_url = rt.nsstring("not a url");
        let web = {
            let arg = rt.nsstring("https://example.com/note.txt");
            obj(send_class(&mut rt, "NSURL", "URLWithString:", &[ov(arg)]))
        };
        for (selector, args) in [
            (
                "coordinateReadingItemAtURL:options:error:byAccessor:",
                vec![
                    FoundationValue::Null,
                    FoundationValue::Int(0),
                    FoundationValue::GuestAddr(0),
                    FoundationValue::GuestAddr(0x2000),
                ],
            ),
            (
                "coordinateReadingItemAtURL:options:error:byAccessor:",
                vec![
                    ov(not_url),
                    FoundationValue::Int(0),
                    FoundationValue::GuestAddr(0),
                    FoundationValue::GuestAddr(0x2000),
                ],
            ),
            (
                "coordinateReadingItemAtURL:options:error:byAccessor:",
                vec![
                    ov(web),
                    FoundationValue::Int(0),
                    FoundationValue::GuestAddr(0),
                    FoundationValue::GuestAddr(0x2000),
                ],
            ),
            (
                "coordinateReadingItemAtURL:options:error:byAccessor:",
                vec![
                    ov(note),
                    FoundationValue::Int(0),
                    FoundationValue::GuestAddr(0),
                    FoundationValue::GuestAddr(0),
                ],
            ),
            (
                "coordinateAccessWithIntents:queue:byAccessor:",
                vec![
                    FoundationValue::Null,
                    ov(queue),
                    FoundationValue::GuestAddr(0x2000),
                ],
            ),
            (
                "coordinateAccessWithIntents:queue:byAccessor:",
                vec![
                    ov(intents),
                    FoundationValue::Null,
                    FoundationValue::GuestAddr(0x2000),
                ],
            ),
            (
                "setPurposeIdentifier:",
                vec![ov(note)],
            ),
        ] {
            let err = rt
                .send_message("NSFileCoordinator", selector, coord, &args)
                .unwrap_err();
            assert_eq!(domain(&err), "NSInvalidArgumentException", "{selector}");
        }
        for (selector, args) in [
            ("addFilePresenter:", vec![FoundationValue::Null]),
            ("removeFilePresenter:", vec![FoundationValue::Null]),
            (
                "readingIntentWithURL:options:",
                vec![FoundationValue::Null, FoundationValue::Int(0)],
            ),
            (
                "writingIntentWithURL:options:",
                vec![ov(web), FoundationValue::Int(0)],
            ),
        ] {
            let class = if selector.contains("Intent") {
                "NSFileAccessIntent"
            } else {
                "NSFileCoordinator"
            };
            let err = rt.send_class_message(class, selector, &args).unwrap_err();
            assert_eq!(domain(&err), "NSInvalidArgumentException", "{selector}");
        }
        assert!(rt.take_pending_blocks().is_empty());

        // Removing a presenter stops its callbacks.
        send_class(
            &mut rt,
            "NSFileCoordinator",
            "removeFilePresenter:",
            &[ov(presenter_b)],
        );
        send(
            &mut rt,
            "NSFileCoordinator",
            "itemAtURL:didMoveToURL:",
            coord,
            &[ov(note), ov(other)],
        );
        let events = rt.take_pending_presenter_events();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].delegate, presenter_a);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn item_provider_single_process_and_edges() {
        let root = std::env::temp_dir().join(format!(
            "ios-runtime-itemprovider-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("Documents")).unwrap();
        std::fs::write(root.join("Documents/note.txt"), b"file bytes").unwrap();
        let mut rt = FoundationRuntime::new();
        rt.set_sandbox_root(root.clone());
        assert_eq!(
            foundation_superclass("NSItemProvider"),
            Some("NSObject")
        );
        let ov = FoundationValue::Object;
        let domain = |e: &FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain.clone(),
            other => format!("{other:?}"),
        };
        let types_of = |rt: &mut FoundationRuntime, provider: ObjectId| -> Vec<String> {
            let array = obj(send(
                rt,
                "NSItemProvider",
                "registeredTypeIdentifiers",
                provider,
                &[],
            ));
            let count = match send(rt, "NSArray", "count", array, &[]) {
                FoundationValue::Int(n) => n,
                other => panic!("count {other:?}"),
            };
            (0..count)
                .map(|i| {
                    let id = obj(send(
                        rt,
                        "NSArray",
                        "objectAtIndex:",
                        array,
                        &[FoundationValue::Int(i)],
                    ));
                    text(rt, id)
                })
                .collect()
        };
        let bool_of = |v: FoundationValue| match v {
            FoundationValue::Bool(b) => b,
            other => panic!("expected bool, got {other:?}"),
        };
        // One pending completion: (value text or None,
        // error domain/code or None).
        let completion = |rt: &mut FoundationRuntime| {
            let blocks = rt.take_pending_blocks();
            assert_eq!(blocks.len(), 1);
            let objects = if blocks[0].ordered.is_empty() {
                blocks[0].objects.clone()
            } else {
                blocks[0]
                    .ordered
                    .iter()
                    .filter_map(|arg| match arg {
                        crate::wave1::PendingBlockArg::Object(id) => Some(*id),
                        crate::wave1::PendingBlockArg::Int(_) => None,
                    })
                    .collect()
            };
            assert_eq!(objects.len(), 2);
            let value = if rt.class_name_of(objects[0]).unwrap() == "NSNull" {
                None
            } else {
                Some(objects[0])
            };
            let error = if rt.class_name_of(objects[1]).unwrap() == "NSNull" {
                None
            } else {
                let d = obj(send(rt, "NSError", "domain", objects[1], &[]));
                let c = match send(rt, "NSError", "code", objects[1], &[]) {
                    FoundationValue::Int(n) => n,
                    other => panic!("code {other:?}"),
                };
                Some((text(rt, d), c))
            };
            (value, error, blocks[0].ordered.clone())
        };

        // A string object registers plain-text; conformance
        // walks up the UTI chain only.
        let hello = rt.nsstring("hello provider");
        let provider = rt.alloc_default("NSItemProvider").unwrap();
        let provider = obj(send(
            &mut rt,
            "NSItemProvider",
            "initWithObject:",
            provider,
            &[ov(hello)],
        ));
        assert_eq!(rt.class_name_of(provider).unwrap(), "NSItemProvider");
        assert_eq!(types_of(&mut rt, provider), vec!["public.plain-text"]);
        for query in ["public.plain-text", "public.text", "public.data"] {
            let q = rt.nsstring(query);
            assert!(bool_of(send(
                &mut rt,
                "NSItemProvider",
                "hasItemConformingToTypeIdentifier:",
                provider,
                &[ov(q)],
            )));
        }
        let image = rt.nsstring("public.image");
        assert!(!bool_of(send(
            &mut rt,
            "NSItemProvider",
            "hasItemConformingToTypeIdentifier:",
            provider,
            &[ov(image)],
        )));
        let string_class = rt.external(0xC001, "NSString");
        let url_class = rt.external(0xC002, "NSURL");
        assert!(bool_of(send(
            &mut rt,
            "NSItemProvider",
            "canLoadObjectOfClass:",
            provider,
            &[ov(string_class)],
        )));
        assert!(!bool_of(send(
            &mut rt,
            "NSItemProvider",
            "canLoadObjectOfClass:",
            provider,
            &[ov(url_class)],
        )));

        // loadData through public.text, loadObject NSString.
        let text_type = rt.nsstring("public.text");
        let progress = send(
            &mut rt,
            "NSItemProvider",
            "loadDataRepresentationForTypeIdentifier:completionHandler:",
            provider,
            &[ov(text_type), FoundationValue::GuestAddr(11)],
        );
        assert_eq!(
            rt.class_name_of(obj(progress)).unwrap(),
            "NSProgress"
        );
        let (value, error, _) = completion(&mut rt);
        assert!(error.is_none());
        assert_eq!(
            rt.data_value(value.unwrap()).unwrap(),
            b"hello provider".to_vec()
        );
        send(
            &mut rt,
            "NSItemProvider",
            "loadObjectOfClass:completionHandler:",
            provider,
            &[ov(string_class), FoundationValue::GuestAddr(12)],
        );
        let (value, error, _) = completion(&mut rt);
        assert!(error.is_none());
        assert_eq!(text(&rt, value.unwrap()), "hello provider");

        // File load is a copy under tmp, openInPlace NO in
        // the ordered middle argument.
        let plain = rt.nsstring("public.plain-text");
        send(
            &mut rt,
            "NSItemProvider",
            "loadFileRepresentationForTypeIdentifier:completionHandler:",
            provider,
            &[ov(plain), FoundationValue::GuestAddr(13)],
        );
        let (value, error, ordered) = completion(&mut rt);
        assert!(error.is_none());
        assert!(matches!(
            ordered[1],
            crate::wave1::PendingBlockArg::Int(0)
        ));
        let copy_url = value.unwrap();
        let copy_path_value = send(&mut rt, "NSURL", "path", copy_url, &[]);
        let copy_path = strval(&rt, copy_path_value);
        assert!(copy_path.contains("itemprovider-"), "{copy_path}");
        assert_eq!(
            std::fs::read(root.join(copy_path.trim_start_matches('/'))).unwrap(),
            b"hello provider".to_vec()
        );

        // A file URL registers open-in-place, suggestedName
        // from the path, type from the extension.
        let note_arg = rt.nsstring("/Documents/note.txt");
        let note_url = obj(send_class(
            &mut rt,
            "NSURL",
            "fileURLWithPath:",
            &[ov(note_arg)],
        ));
        let file_provider = rt.alloc_default("NSItemProvider").unwrap();
        let file_provider = obj(send(
            &mut rt,
            "NSItemProvider",
            "initWithContentsOfURL:",
            file_provider,
            &[ov(note_url)],
        ));
        assert_eq!(types_of(&mut rt, file_provider), vec!["public.plain-text"]);
        let suggested = obj(send(
            &mut rt,
            "NSItemProvider",
            "suggestedName",
            file_provider,
            &[],
        ));
        assert_eq!(text(&rt, suggested), "note.txt");
        let in_place_types = obj(send(
            &mut rt,
            "NSItemProvider",
            "registeredTypeIdentifiersWithFileOptions:",
            file_provider,
            &[FoundationValue::Int(1)],
        ));
        assert!(matches!(
            send(&mut rt, "NSArray", "count", in_place_types, &[]),
            FoundationValue::Int(1)
        ));
        send(
            &mut rt,
            "NSItemProvider",
            "loadInPlaceFileRepresentationForTypeIdentifier:completionHandler:",
            file_provider,
            &[ov(plain), FoundationValue::GuestAddr(14)],
        );
        let (value, error, ordered) = completion(&mut rt);
        assert!(error.is_none());
        assert!(matches!(
            ordered[1],
            crate::wave1::PendingBlockArg::Int(1)
        ));
        let in_place_url = value.unwrap();
        let in_place_value = send(&mut rt, "NSURL", "path", in_place_url, &[]);
        assert_eq!(strval(&rt, in_place_value), "/Documents/note.txt");

        // Block handlers list but cannot load; missing
        // types and previews answer item-unavailable.
        let block_provider = rt.alloc_default("NSItemProvider").unwrap();
        let block_provider = obj(send(
            &mut rt,
            "NSItemProvider",
            "init",
            block_provider,
            &[],
        ));
        let blob = rt.nsstring("com.example.blob");
        send(
            &mut rt,
            "NSItemProvider",
            "registerDataRepresentationForTypeIdentifier:visibility:loadHandler:",
            block_provider,
            &[
                ov(blob),
                FoundationValue::Int(0),
                FoundationValue::GuestAddr(99),
            ],
        );
        assert_eq!(types_of(&mut rt, block_provider), vec!["com.example.blob"]);
        send(
            &mut rt,
            "NSItemProvider",
            "loadDataRepresentationForTypeIdentifier:completionHandler:",
            block_provider,
            &[ov(blob), FoundationValue::GuestAddr(15)],
        );
        let (value, error, _) = completion(&mut rt);
        assert!(value.is_none());
        assert_eq!(
            error.unwrap(),
            ("NSItemProviderErrorDomain".to_string(), -1000)
        );
        send(
            &mut rt,
            "NSItemProvider",
            "loadPreviewImageWithOptions:completionHandler:",
            provider,
            &[FoundationValue::Null, FoundationValue::GuestAddr(16)],
        );
        let (value, error, _) = completion(&mut rt);
        assert!(value.is_none());
        assert_eq!(error.unwrap().1, -1000);

        // Nil and wrong-type arguments raise
        // NSInvalidArgumentException.
        let empty = rt.alloc_default("NSItemProvider").unwrap();
        for (selector, args) in [
            (
                "initWithObject:",
                vec![FoundationValue::Null],
            ),
            (
                "initWithItem:typeIdentifier:",
                vec![ov(hello), FoundationValue::Null],
            ),
            (
                "hasItemConformingToTypeIdentifier:",
                vec![FoundationValue::Null],
            ),
            (
                "loadItemForTypeIdentifier:options:completionHandler:",
                vec![
                    ov(plain),
                    FoundationValue::Null,
                    FoundationValue::GuestAddr(0),
                ],
            ),
            (
                "registerObject:visibility:",
                vec![ov(hello), FoundationValue::Int(9)],
            ),
        ] {
            let err = rt
                .send_message("NSItemProvider", selector, empty, &args)
                .unwrap_err();
            assert_eq!(domain(&err), "NSInvalidArgumentException", "{selector}");
        }
        // A non-writing object raises instead of registering
        // as public.data.
        let number = obj(send_class(
            &mut rt,
            "NSNumber",
            "numberWithInt:",
            &[FoundationValue::Int(3)],
        ));
        let err = rt
            .send_message(
                "NSItemProvider",
                "initWithObject:",
                empty,
                &[ov(number)],
            )
            .unwrap_err();
        assert_eq!(domain(&err), "NSInvalidArgumentException");
        let _ = std::fs::remove_dir_all(&root);
    }


    #[test]
    fn file_provider_manager_domain_registry_and_edges() {
        let mut rt = FoundationRuntime::new();
        assert_eq!(
            foundation_superclass("NSFileProviderManager"),
            Some("NSObject")
        );
        assert_eq!(
            foundation_superclass("NSFileProviderDomain"),
            Some("NSObject")
        );
        let ov = FoundationValue::Object;
        let block = FoundationValue::GuestAddr(4242);
        let domain_of = |e: &FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain.clone(),
            other => format!("{other:?}"),
        };
        let make_domain = |rt: &mut FoundationRuntime, id: &str, name: &str| {
            let domain = rt.alloc_default("NSFileProviderDomain").unwrap();
            let identifier = rt.nsstring(id);
            let display = rt.nsstring(name);
            send(
                rt,
                "NSFileProviderDomain",
                "initWithIdentifier:displayName:",
                domain,
                &[ov(identifier), ov(display)],
            );
            domain
        };
        let alpha = make_domain(&mut rt, "com.example.alpha", "Alpha");
        assert_eq!(rt.class_name_of(alpha).unwrap(), "NSFileProviderDomain");
        let got = obj(send(
            &mut rt,
            "NSFileProviderDomain",
            "identifier",
            alpha,
            &[],
        ));
        assert_eq!(text(&rt, got), "com.example.alpha");
        let got = obj(send(
            &mut rt,
            "NSFileProviderDomain",
            "displayName",
            alpha,
            &[],
        ));
        assert_eq!(text(&rt, got), "Alpha");
        assert!(matches!(
            send(
                &mut rt,
                "NSFileProviderDomain",
                "pathRelativeToDocumentStorage",
                alpha,
                &[]
            ),
            FoundationValue::Null
        ));
        // Equal by identifier, hash agrees, copy is equal.
        let alpha2 = make_domain(&mut rt, "com.example.alpha", "Alpha Again");
        assert!(matches!(
            send(
                &mut rt,
                "NSFileProviderDomain",
                "isEqual:",
                alpha,
                &[ov(alpha2)]
            ),
            FoundationValue::Bool(true)
        ));
        assert_eq!(
            int(send(&mut rt, "NSFileProviderDomain", "hash", alpha, &[])),
            int(send(&mut rt, "NSFileProviderDomain", "hash", alpha2, &[]))
        );
        // Default manager is a singleton with no domain.
        let manager = obj(send_class(
            &mut rt,
            "NSFileProviderManager",
            "defaultManager",
            &[],
        ));
        let again = obj(send_class(
            &mut rt,
            "NSFileProviderManager",
            "defaultManager",
            &[],
        ));
        assert_eq!(manager, again);
        assert!(matches!(
            send(&mut rt, "NSFileProviderManager", "domain", manager, &[]),
            FoundationValue::Null
        ));
        let url = obj(send(
            &mut rt,
            "NSFileProviderManager",
            "documentStorageURL",
            manager,
            &[],
        ));
        let path_value = send(&mut rt, "NSURL", "path", url, &[]);
        let path = strval(&rt, path_value);
        assert_eq!(path, "/tmp/fileprovider/default");
        // Registry: empty, add two, re-add replaces in
        // place, list in order, remove, remove-missing
        // answers noSuchItem -1000.
        send_class(
            &mut rt,
            "NSFileProviderManager",
            "getDomainsWithCompletionHandler:",
            &[block.clone()],
        );
        let blocks = rt.take_pending_blocks();
        assert_eq!(blocks.len(), 1);
        assert_eq!(rt.bridge_array_items(blocks[0].objects[0]).len(), 0);
        for domain in [alpha] {
            send_class(
                &mut rt,
                "NSFileProviderManager",
                "addDomain:completionHandler:",
                &[ov(domain), block.clone()],
            );
            let blocks = rt.take_pending_blocks();
            assert_eq!(blocks.len(), 1);
            assert_eq!(
                rt.class_name_of(blocks[0].objects[0]).unwrap(),
                "NSNull"
            );
        }
        let beta = make_domain(&mut rt, "com.example.beta", "Beta");
        send_class(
            &mut rt,
            "NSFileProviderManager",
            "addDomain:completionHandler:",
            &[ov(beta), block.clone()],
        );
        rt.take_pending_blocks();
        send_class(
            &mut rt,
            "NSFileProviderManager",
            "addDomain:completionHandler:",
            &[ov(alpha2), block.clone()],
        );
        rt.take_pending_blocks();
        send_class(
            &mut rt,
            "NSFileProviderManager",
            "getDomainsWithCompletionHandler:",
            &[block.clone()],
        );
        let blocks = rt.take_pending_blocks();
        let listed = rt.bridge_array_items(blocks[0].objects[0]);
        assert_eq!(listed, vec![alpha2, beta]);
        // Manager for a domain carries it and stores
        // under its identifier.
        let scoped = obj(send_class(
            &mut rt,
            "NSFileProviderManager",
            "managerForDomain:",
            &[ov(beta)],
        ));
        match send(&mut rt, "NSFileProviderManager", "domain", scoped, &[]) {
            FoundationValue::Object(id) => assert_eq!(id, beta),
            other => panic!("domain {other:?}"),
        }
        let url = obj(send(
            &mut rt,
            "NSFileProviderManager",
            "documentStorageURL",
            scoped,
            &[],
        ));
        let path_value = send(&mut rt, "NSURL", "path", url, &[]);
        let path = strval(&rt, path_value);
        assert_eq!(path, "/tmp/fileprovider/com.example.beta");
        // Signaling needs the daemon that is not here:
        // server-unreachable -1003, never fake success.
        let container = rt.nsstring("NSFileProviderRootContainerItemIdentifier");
        send(
            &mut rt,
            "NSFileProviderManager",
            "signalEnumeratorForContainerItemIdentifier:completionHandler:",
            scoped,
            &[ov(container), block.clone()],
        );
        let blocks = rt.take_pending_blocks();
        assert_eq!(blocks.len(), 1);
        let error = blocks[0].objects[0];
        let got = obj(send(&mut rt, "NSError", "domain", error, &[]));
        assert_eq!(text(&rt, got), "NSFileProviderErrorDomain");
        assert_eq!(int(send(&mut rt, "NSError", "code", error, &[])), -1003);
        // Remove beta, then removing it again errors.
        send_class(
            &mut rt,
            "NSFileProviderManager",
            "removeDomain:completionHandler:",
            &[ov(beta), block.clone()],
        );
        let blocks = rt.take_pending_blocks();
        assert_eq!(rt.class_name_of(blocks[0].objects[0]).unwrap(), "NSNull");
        send_class(
            &mut rt,
            "NSFileProviderManager",
            "removeDomain:completionHandler:",
            &[ov(beta), block.clone()],
        );
        let blocks = rt.take_pending_blocks();
        let error = blocks[0].objects[0];
        assert_eq!(int(send(&mut rt, "NSError", "code", error, &[])), -1000);
        // Validation raises NSInvalidArgumentException.
        let bare = rt.alloc_default("NSFileProviderDomain").unwrap();
        let empty = rt.nsstring("");
        let name = rt.nsstring("Name");
        for (class, selector, receiver, args) in [
            (
                "NSFileProviderDomain",
                "initWithIdentifier:displayName:",
                Some(bare),
                vec![FoundationValue::Null, ov(name)],
            ),
            (
                "NSFileProviderDomain",
                "initWithIdentifier:displayName:",
                Some(bare),
                vec![ov(empty), ov(name)],
            ),
            (
                "NSFileProviderDomain",
                "initWithIdentifier:displayName:",
                Some(bare),
                vec![ov(name), FoundationValue::Null],
            ),
            (
                "NSFileProviderManager",
                "managerForDomain:",
                None,
                vec![FoundationValue::Null],
            ),
            (
                "NSFileProviderManager",
                "managerForDomain:",
                None,
                vec![ov(name)],
            ),
            (
                "NSFileProviderManager",
                "addDomain:completionHandler:",
                None,
                vec![ov(alpha), FoundationValue::GuestAddr(0)],
            ),
            (
                "NSFileProviderManager",
                "getDomainsWithCompletionHandler:",
                None,
                vec![FoundationValue::GuestAddr(0)],
            ),
        ] {
            let result = match receiver {
                Some(id) => rt.send_message(class, selector, id, &args),
                None => rt.send_class_message(class, selector, &args),
            };
            let err = result.expect_err("validation must raise");
            assert_eq!(domain_of(&err), "NSInvalidArgumentException", "{selector}");
        }
    }

    #[test]
    fn metadata_item_file_attributes_and_edges() {
        let mut rt = FoundationRuntime::new();
        let root = std::env::temp_dir()
            .join(format!("metadata-item-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("tmp")).unwrap();
        std::fs::write(root.join("tmp/note.txt"), b"hello").unwrap();
        rt.set_sandbox_root(root.clone());
        assert_eq!(
            foundation_superclass("NSMetadataItem"),
            Some("NSObject")
        );
        let ov = FoundationValue::Object;
        let cls = "NSMetadataItem";
        let url = rt.alloc(FoundationObject::Url(crate::parse_url(
            "file:///tmp/note.txt",
        )));
        let item = rt.alloc_default(cls).unwrap();
        send(&mut rt, cls, "initWithURL:", item, &[ov(url)]);
        assert_eq!(rt.class_name_of(item).unwrap(), cls);
        // Filesystem attributes are real, read at access.
        let value = |rt: &mut FoundationRuntime, key: &str| {
            let key = rt.nsstring(key);
            send(rt, cls, "valueForAttribute:", item, &[ov(key)])
        };
        let v = value(&mut rt, "kMDItemPath");
        assert_eq!(strval(&rt, v), "/tmp/note.txt");
        let v = value(&mut rt, "kMDItemFSName");
        assert_eq!(strval(&rt, v), "note.txt");
        let v = value(&mut rt, "kMDItemDisplayName");
        assert_eq!(strval(&rt, v), "note.txt");
        let size = obj(value(&mut rt, "kMDItemFSSize"));
        assert_eq!(int(send(&mut rt, "NSNumber", "longLongValue", size, &[])), 5);
        let v = value(&mut rt, "kMDItemContentType");
        assert_eq!(strval(&rt, v), "public.plain-text");
        let tree = obj(value(&mut rt, "kMDItemContentTypeTree"));
        assert_eq!(int(send(&mut rt, "NSArray", "count", tree, &[])), 4);
        let modified = obj(value(&mut rt, "kMDItemContentModificationDate"));
        assert_eq!(rt.class_name_of(modified).unwrap(), "NSDate");
        // Indexed and unknown attributes answer nil: no
        // Spotlight index here, none faked.
        for key in ["kMDItemAuthors", "kMDItemKeywords", "bogus"] {
            assert!(
                matches!(value(&mut rt, key), FoundationValue::Null),
                "{key}"
            );
        }
        // attributes lists only keys that have values.
        let attrs = obj(send(&mut rt, cls, "attributes", item, &[]));
        let count = int(send(&mut rt, "NSArray", "count", attrs, &[]));
        assert!(count >= 6, "attributes count {count}");
        // valuesForAttributes keeps present keys only.
        let k1 = rt.nsstring("kMDItemFSName");
        let k2 = rt.nsstring("kMDItemAuthors");
        let wanted = rt.alloc(FoundationObject::Array(vec![k1, k2]));
        let values = obj(send(
            &mut rt,
            cls,
            "valuesForAttributes:",
            item,
            &[ov(wanted)],
        ));
        assert_eq!(int(send(&mut rt, "NSDictionary", "count", values, &[])), 1);
        // Equality, hash and copy by path.
        let twin = rt.alloc_default(cls).unwrap();
        send(&mut rt, cls, "initWithUrl:", twin, &[ov(url)]);
        assert!(matches!(
            send(&mut rt, cls, "isEqual:", item, &[ov(twin)]),
            FoundationValue::Bool(true)
        ));
        assert_eq!(
            int(send(&mut rt, cls, "hash", item, &[])),
            int(send(&mut rt, cls, "hash", twin, &[]))
        );
        let copy = obj(send(&mut rt, cls, "copy", item, &[]));
        assert!(matches!(
            send(&mut rt, cls, "isEqual:", item, &[ov(copy)]),
            FoundationValue::Bool(true)
        ));
        // Missing file: path-derived values only.
        let gone_url = rt.alloc(FoundationObject::Url(crate::parse_url(
            "file:///tmp/gone.png",
        )));
        let gone = rt.alloc_default(cls).unwrap();
        send(&mut rt, cls, "initWithURL:", gone, &[ov(gone_url)]);
        let key = rt.nsstring("kMDItemFSSize");
        assert!(matches!(
            send(&mut rt, cls, "valueForAttribute:", gone, &[ov(key)]),
            FoundationValue::Null
        ));
        let key = rt.nsstring("kMDItemContentType");
        let v = send(&mut rt, cls, "valueForAttribute:", gone, &[ov(key)]);
        assert_eq!(strval(&rt, v), "public.png");
        // Plain init: no attributes at all.
        let empty = rt.alloc_default(cls).unwrap();
        send(&mut rt, cls, "init", empty, &[]);
        let attrs = obj(send(&mut rt, cls, "attributes", empty, &[]));
        assert_eq!(int(send(&mut rt, "NSArray", "count", attrs, &[])), 0);
        // Validation raises NSInvalidArgumentException.
        let http = rt.alloc(FoundationObject::Url(crate::parse_url(
            "https://example.com/note.txt",
        )));
        let name = rt.nsstring("note.txt");
        let empty_str = rt.nsstring("");
        let bad_list = rt.alloc(FoundationObject::Array(vec![url]));
        for (selector, args) in [
            ("initWithURL:", vec![FoundationValue::Null]),
            ("initWithURL:", vec![ov(http)]),
            ("initWithURL:", vec![ov(name)]),
            ("valueForAttribute:", vec![FoundationValue::Null]),
            ("valueForAttribute:", vec![ov(empty_str)]),
            ("valueForAttribute:", vec![ov(url)]),
            ("valuesForAttributes:", vec![FoundationValue::Null]),
            ("valuesForAttributes:", vec![ov(name)]),
            ("valuesForAttributes:", vec![ov(bad_list)]),
        ] {
            let err = rt
                .send_message(cls, selector, item, &args)
                .expect_err("validation must raise");
            match err {
                FoundationError::Cocoa { domain, .. } => {
                    assert_eq!(domain, "NSInvalidArgumentException", "{selector}")
                }
                other => panic!("{selector}: {other:?}"),
            }
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn metadata_query_state_empty_results_and_edges() {
        let mut rt = FoundationRuntime::new();
        assert_eq!(
            foundation_superclass("NSMetadataQuery"),
            Some("NSObject")
        );
        let ov = FoundationValue::Object;
        let cls = "NSMetadataQuery";
        let query = rt.alloc_default(cls).unwrap();
        send(&mut rt, cls, "init", query, &[]);
        assert_eq!(rt.class_name_of(query).unwrap(), cls);
        // Defaults: nothing set, not started, interval 1.
        for sel in ["predicate", "delegate", "searchScopes", "operationQueue"] {
            assert!(matches!(send(&mut rt, cls, sel, query, &[]), FoundationValue::Null), "{sel}");
        }
        assert!(matches!(
            send(&mut rt, cls, "notificationBatchingInterval", query, &[]),
            FoundationValue::Double(v) if v == 1.0
        ));
        assert!(matches!(send(&mut rt, cls, "isStarted", query, &[]), FoundationValue::Bool(false)));
        // Property round-trips.
        let predicate = rt.alloc_default("NSPredicate").unwrap();
        send(&mut rt, cls, "setPredicate:", query, &[ov(predicate)]);
        assert_eq!(obj(send(&mut rt, cls, "predicate", query, &[])), predicate);
        let scope = rt.nsstring("NSMetadataQueryUserHomeScope");
        let scopes = rt.alloc(FoundationObject::Array(vec![scope]));
        send(&mut rt, cls, "setSearchScopes:", query, &[ov(scopes)]);
        assert_eq!(obj(send(&mut rt, cls, "searchScopes", query, &[])), scopes);
        send(&mut rt, cls, "setSearchScopes:", query, &[FoundationValue::Null]);
        assert!(matches!(send(&mut rt, cls, "searchScopes", query, &[]), FoundationValue::Null));
        send(&mut rt, cls, "setNotificationBatchingInterval:", query, &[FoundationValue::Double(2.5)]);
        assert!(matches!(
            send(&mut rt, cls, "notificationBatchingInterval", query, &[]),
            FoundationValue::Double(v) if v == 2.5
        ));
        send(&mut rt, cls, "disableUpdates", query, &[]);
        send(&mut rt, cls, "enableUpdates", query, &[]);
        // Start gathers nothing (no Spotlight daemon here,
        // none faked) and finishes at once; second start
        // answers false, stop then restart works.
        assert!(matches!(send(&mut rt, cls, "startQuery", query, &[]), FoundationValue::Bool(true)));
        assert!(matches!(send(&mut rt, cls, "isStarted", query, &[]), FoundationValue::Bool(true)));
        assert!(matches!(send(&mut rt, cls, "isGathering", query, &[]), FoundationValue::Bool(false)));
        assert!(matches!(send(&mut rt, cls, "startQuery", query, &[]), FoundationValue::Bool(false)));
        assert_eq!(int(send(&mut rt, cls, "resultCount", query, &[])), 0);
        let results = obj(send(&mut rt, cls, "results", query, &[]));
        assert_eq!(int(send(&mut rt, "NSArray", "count", results, &[])), 0);
        let lists = obj(send(&mut rt, cls, "valueLists", query, &[]));
        assert_eq!(int(send(&mut rt, "NSDictionary", "count", lists, &[])), 0);
        assert_eq!(
            int(send(&mut rt, cls, "indexOfResult:", query, &[ov(scope)])),
            i64::MAX
        );
        // Enumeration never calls its block: no results.
        send(&mut rt, cls, "enumerateResultsUsingBlock:", query, &[FoundationValue::GuestAddr(4242)]);
        assert!(rt.take_pending_blocks().is_empty());
        send(&mut rt, cls, "stopQuery", query, &[]);
        assert!(matches!(send(&mut rt, cls, "isStopped", query, &[]), FoundationValue::Bool(true)));
        assert!(matches!(send(&mut rt, cls, "startQuery", query, &[]), FoundationValue::Bool(true)));
        // Validation raises NSInvalidArgumentException;
        // result access raises NSRangeException.
        let domain_of = |e: &FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain.clone(),
            other => format!("{other:?}"),
        };
        for (selector, args, want) in [
            ("setPredicate:", vec![ov(scope)], "NSInvalidArgumentException"),
            ("setSearchScopes:", vec![ov(scope)], "NSInvalidArgumentException"),
            ("setOperationQueue:", vec![ov(scope)], "NSInvalidArgumentException"),
            ("setNotificationBatchingInterval:", vec![FoundationValue::Double(-1.0)], "NSInvalidArgumentException"),
            ("enumerateResultsUsingBlock:", vec![FoundationValue::GuestAddr(0)], "NSInvalidArgumentException"),
            ("indexOfResult:", vec![FoundationValue::Null], "NSInvalidArgumentException"),
            ("resultAtIndex:", vec![FoundationValue::Int(0)], "NSRangeException"),
        ] {
            let err = rt.send_message(cls, selector, query, &args)
                .expect_err("validation must raise");
            assert_eq!(domain_of(&err), want, "{selector}");
        }
        let attr = rt.nsstring("kMDItemDisplayName");
        let err = rt.send_message(cls, "valueOfAttribute:forResultAtIndex:", query,
            &[ov(attr), FoundationValue::Int(0)]).expect_err("range must raise");
        assert_eq!(domain_of(&err), "NSRangeException");
    }

    #[test]
    fn file_provider_service_name_connection_unavailable_and_edges() {
        let mut rt = FoundationRuntime::new();
        assert_eq!(
            foundation_superclass("NSFileProviderService"),
            Some("NSObject")
        );
        let ov = FoundationValue::Object;
        let block = FoundationValue::GuestAddr(4242);
        let domain_of = |e: &FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain.clone(),
            other => format!("{other:?}"),
        };
        let make = |rt: &mut FoundationRuntime, name: &str| {
            let svc = rt.alloc_default("NSFileProviderService").unwrap();
            let label = rt.nsstring(name);
            send(
                rt,
                "NSFileProviderService",
                "initWithName:",
                svc,
                &[ov(label)],
            );
            svc
        };
        let svc = make(&mut rt, "com.example.service");
        assert_eq!(rt.class_name_of(svc).unwrap(), "NSFileProviderService");
        let got = obj(send(&mut rt, "NSFileProviderService", "name", svc, &[]));
        assert_eq!(text(&rt, got), "com.example.service");
        // Plain init carries no name.
        let bare = rt.alloc_default("NSFileProviderService").unwrap();
        send(&mut rt, "NSFileProviderService", "init", bare, &[]);
        assert!(matches!(
            send(&mut rt, "NSFileProviderService", "name", bare, &[]),
            FoundationValue::Null
        ));
        // Equal by name, hash agrees, copy is equal.
        let again = make(&mut rt, "com.example.service");
        let other = make(&mut rt, "com.example.other");
        assert!(matches!(
            send(
                &mut rt,
                "NSFileProviderService",
                "isEqual:",
                svc,
                &[ov(again)]
            ),
            FoundationValue::Bool(true)
        ));
        assert!(matches!(
            send(
                &mut rt,
                "NSFileProviderService",
                "isEqual:",
                svc,
                &[ov(other)]
            ),
            FoundationValue::Bool(false)
        ));
        assert_eq!(
            int(send(&mut rt, "NSFileProviderService", "hash", svc, &[])),
            int(send(&mut rt, "NSFileProviderService", "hash", again, &[]))
        );
        let copy = obj(send(&mut rt, "NSFileProviderService", "copy", svc, &[]));
        assert!(matches!(
            send(
                &mut rt,
                "NSFileProviderService",
                "isEqual:",
                svc,
                &[ov(copy)]
            ),
            FoundationValue::Bool(true)
        ));
        // No daemon or extension host here: the connection
        // request answers nil plus server-unreachable
        // -1003, never a fake connection.
        send(
            &mut rt,
            "NSFileProviderService",
            "getFileProviderConnectionWithCompletionHandler:",
            svc,
            &[block.clone()],
        );
        let blocks = rt.take_pending_blocks();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].objects.len(), 2);
        assert_eq!(rt.class_name_of(blocks[0].objects[0]).unwrap(), "NSNull");
        let error = blocks[0].objects[1];
        let got = obj(send(&mut rt, "NSError", "domain", error, &[]));
        assert_eq!(text(&rt, got), "NSFileProviderErrorDomain");
        assert_eq!(int(send(&mut rt, "NSError", "code", error, &[])), -1003);
        // Validation raises NSInvalidArgumentException.
        let empty = rt.nsstring("");
        for (selector, args) in [
            ("initWithName:", vec![FoundationValue::Null]),
            ("initWithName:", vec![ov(empty)]),
            (
                "getFileProviderConnectionWithCompletionHandler:",
                vec![FoundationValue::GuestAddr(0)],
            ),
        ] {
            let err = rt
                .send_message("NSFileProviderService", selector, bare, &args)
                .expect_err("validation must raise");
            assert_eq!(domain_of(&err), "NSInvalidArgumentException", "{selector}");
        }
    }

    #[test]
    fn file_promise_provider_listed_load_unavailable_and_edges() {
        let mut rt = FoundationRuntime::new();
        assert_eq!(
            foundation_superclass("NSFilePromiseProvider"),
            Some("NSItemProvider")
        );
        let ov = FoundationValue::Object;
        let domain = |e: &FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain.clone(),
            other => format!("{other:?}"),
        };
        let delegate = rt.alloc_default("NSObject").unwrap();
        let provider = rt.alloc_default("NSFilePromiseProvider").unwrap();
        assert_eq!(
            rt.class_name_of(provider).unwrap(),
            "NSFilePromiseProvider"
        );
        let file_type = rt.nsstring("public.plain-text");
        send(
            &mut rt,
            "NSFilePromiseProvider",
            "initWithFileType:delegate:",
            provider,
            &[ov(file_type), ov(delegate)],
        );
        let got_type = obj(send(
            &mut rt,
            "NSFilePromiseProvider",
            "fileType",
            provider,
            &[],
        ));
        assert_eq!(text(&rt, got_type), "public.plain-text");
        match send(&mut rt, "NSFilePromiseProvider", "delegate", provider, &[]) {
            FoundationValue::Object(id) => assert_eq!(id, delegate),
            other => panic!("delegate {other:?}"),
        }
        let types = obj(send(
            &mut rt,
            "NSFilePromiseProvider",
            "registeredTypeIdentifiers",
            provider,
            &[],
        ));
        assert_eq!(int(send(&mut rt, "NSArray", "count", types, &[])), 1);
        for (query, want) in [
            ("public.plain-text", true),
            ("public.text", true),
            ("public.data", true),
            ("public.image", false),
        ] {
            let q = rt.nsstring(query);
            match send(
                &mut rt,
                "NSFilePromiseProvider",
                "hasItemConformingToTypeIdentifier:",
                provider,
                &[ov(q)],
            ) {
                FoundationValue::Bool(b) => assert_eq!(b, want, "{query}"),
                other => panic!("hasItem {other:?}"),
            }
        }
        assert!(matches!(
            send(&mut rt, "NSFilePromiseProvider", "userInfo", provider, &[]),
            FoundationValue::Null
        ));
        let info = rt.alloc_default("NSDictionary").unwrap();
        send(
            &mut rt,
            "NSFilePromiseProvider",
            "setUserInfo:",
            provider,
            &[ov(info)],
        );
        match send(&mut rt, "NSFilePromiseProvider", "userInfo", provider, &[]) {
            FoundationValue::Object(id) => assert_eq!(id, info),
            other => panic!("userInfo {other:?}"),
        }
        let err = rt
            .send_message(
                "NSFilePromiseProvider",
                "setUserInfo:",
                provider,
                &[ov(file_type)],
            )
            .unwrap_err();
        assert_eq!(domain(&err), "NSInvalidArgumentException");
        send(
            &mut rt,
            "NSFilePromiseProvider",
            "setUserInfo:",
            provider,
            &[FoundationValue::Null],
        );
        assert!(matches!(
            send(&mut rt, "NSFilePromiseProvider", "userInfo", provider, &[]),
            FoundationValue::Null
        ));
        // Loading the promised type answers
        // item-unavailable: the delegate completion block
        // cannot be minted here, and none is faked.
        let query = rt.nsstring("public.plain-text");
        send(
            &mut rt,
            "NSFilePromiseProvider",
            "loadFileRepresentationForTypeIdentifier:completionHandler:",
            provider,
            &[ov(query), FoundationValue::GuestAddr(4242)],
        );
        let blocks = rt.take_pending_blocks();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].block, 4242);
        let objects: Vec<ObjectId> = blocks[0]
            .ordered
            .iter()
            .filter_map(|arg| match arg {
                crate::wave1::PendingBlockArg::Object(id) => Some(*id),
                crate::wave1::PendingBlockArg::Int(_) => None,
            })
            .collect();
        assert_eq!(objects.len(), 2);
        assert_eq!(rt.class_name_of(objects[0]).unwrap(), "NSNull");
        assert_eq!(rt.class_name_of(objects[1]).unwrap(), "NSError");
        // A normally registered representation still loads,
        // preferred over the promise for the same type.
        let note = rt.nsstring("plain note");
        send(
            &mut rt,
            "NSFilePromiseProvider",
            "registerObject:visibility:",
            provider,
            &[ov(note), FoundationValue::Int(0)],
        );
        let query = rt.nsstring("public.plain-text");
        send(
            &mut rt,
            "NSFilePromiseProvider",
            "loadDataRepresentationForTypeIdentifier:completionHandler:",
            provider,
            &[ov(query), FoundationValue::GuestAddr(4243)],
        );
        let blocks = rt.take_pending_blocks();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].objects.len(), 2);
        assert_eq!(
            rt.class_name_of(blocks[0].objects[0]).unwrap(),
            "NSData"
        );
        send(
            &mut rt,
            "NSFilePromiseProvider",
            "setDelegate:",
            provider,
            &[FoundationValue::Null],
        );
        assert!(matches!(
            send(&mut rt, "NSFilePromiseProvider", "delegate", provider, &[]),
            FoundationValue::GuestAddr(0)
        ));
        let empty = rt.nsstring("");
        for args in [
            vec![FoundationValue::Null, ov(delegate)],
            vec![ov(empty), ov(delegate)],
            vec![ov(file_type), FoundationValue::Null],
            vec![ov(delegate), ov(delegate)],
        ] {
            let fresh = rt.alloc_default("NSFilePromiseProvider").unwrap();
            let err = rt
                .send_message(
                    "NSFilePromiseProvider",
                    "initWithFileType:delegate:",
                    fresh,
                    &args,
                )
                .unwrap_err();
            assert_eq!(domain(&err), "NSInvalidArgumentException");
        }
    }

    #[test]
    fn host_current_resolution_cache_and_edges() {
        let mut rt = FoundationRuntime::new();
        assert_eq!(foundation_superclass("NSHost"), Some("NSObject"));
        let ov = FoundationValue::Object;
        let boolean = |v: FoundationValue| matches!(v, FoundationValue::Bool(true));
        let domain = |e: &FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain.clone(),
            other => format!("{other:?}"),
        };
        let strings = |rt: &FoundationRuntime, array: ObjectId| -> Vec<String> {
            match rt.objects.get(&array) {
                Some(FoundationObject::Array(items)) => items
                    .iter()
                    .map(|id| rt.string_value(*id).unwrap_or_default())
                    .collect(),
                other => panic!("expected array, got {other:?}"),
            }
        };
        let by_name = |rt: &mut FoundationRuntime, name: &str| {
            let arg = rt.nsstring(name);
            send_class(rt, "NSHost", "hostWithName:", &[ov(arg)])
        };
        let by_address = |rt: &mut FoundationRuntime, address: &str| {
            let arg = rt.nsstring(address);
            send_class(rt, "NSHost", "hostWithAddress:", &[ov(arg)])
        };

        // Current host: localhost / iphone on both
        // loopbacks, cache on by default.
        assert!(boolean(send_class(
            &mut rt,
            "NSHost",
            "isHostCacheEnabled",
            &[]
        )));
        let current = obj(send_class(&mut rt, "NSHost", "currentHost", &[]));
        assert_eq!(rt.class_name_of(current).unwrap(), "NSHost");
        let name = obj(send(&mut rt, "NSHost", "name", current, &[]));
        assert_eq!(text(&rt, name), "localhost");
        let names = obj(send(&mut rt, "NSHost", "names", current, &[]));
        assert_eq!(strings(&rt, names), vec!["localhost", "iphone"]);
        let address = obj(send(&mut rt, "NSHost", "address", current, &[]));
        assert_eq!(text(&rt, address), "127.0.0.1");
        let addresses = obj(send(&mut rt, "NSHost", "addresses", current, &[]));
        assert_eq!(strings(&rt, addresses), vec!["127.0.0.1", "::1"]);
        let localized = obj(send(&mut rt, "NSHost", "localizedName", current, &[]));
        assert_eq!(text(&rt, localized), "localhost");
        assert!(rt.object_description(current).contains("localhost"));

        // Cached identity by any name or address; case and
        // a trailing dot do not matter.
        assert_eq!(obj(by_name(&mut rt, "localhost")), current);
        assert_eq!(obj(by_name(&mut rt, "LOCALHOST.")), current);
        assert_eq!(obj(by_name(&mut rt, "iphone")), current);
        assert_eq!(obj(by_name(&mut rt, "127.1")), current);
        assert_eq!(obj(by_address(&mut rt, "127.0.0.1")), current);
        assert_eq!(obj(by_address(&mut rt, "::1")), current);
        assert_eq!(obj(by_address(&mut rt, "127.0.0.2")), current);
        assert!(boolean(send(
            &mut rt,
            "NSHost",
            "isEqualToHost:",
            current,
            &[ov(current)]
        )));

        // Unknown names and invalid addresses answer nil.
        for name in ["gate-unknown.invalid", "bad name!", "", "999.1.1.1", "-bad", "a..b"] {
            assert_eq!(by_name(&mut rt, name), FoundationValue::Null, "{name}");
        }
        for address in ["999.1.1.1", "example.com", "", "1.2.3.4.5", "gg::1"] {
            assert_eq!(
                by_address(&mut rt, address),
                FoundationValue::Null,
                "{address}"
            );
        }

        // A valid address with no local name has no names
        // and a nil localizedName.
        let remote = obj(by_address(&mut rt, "192.0.2.10"));
        assert_eq!(
            send(&mut rt, "NSHost", "name", remote, &[]),
            FoundationValue::Null
        );
        let names = obj(send(&mut rt, "NSHost", "names", remote, &[]));
        assert!(strings(&rt, names).is_empty());
        let address = obj(send(&mut rt, "NSHost", "address", remote, &[]));
        assert_eq!(text(&rt, address), "192.0.2.10");
        assert_eq!(
            send(&mut rt, "NSHost", "localizedName", remote, &[]),
            FoundationValue::Null
        );
        assert!(!boolean(send(
            &mut rt,
            "NSHost",
            "isEqualToHost:",
            remote,
            &[ov(current)]
        )));
        assert!(!boolean(send(
            &mut rt,
            "NSHost",
            "isEqualToHost:",
            remote,
            &[FoundationValue::Null]
        )));

        // Canonical forms: IPv6 compression, dropped zone,
        // octal and hex inet_aton parts.
        let v6 = obj(by_address(&mut rt, "2001:0db8:0:0:0:0:0:1"));
        let address = obj(send(&mut rt, "NSHost", "address", v6, &[]));
        assert_eq!(text(&rt, address), "2001:db8::1");
        let zoned = obj(by_address(&mut rt, "fe80::1%en0"));
        let address = obj(send(&mut rt, "NSHost", "address", zoned, &[]));
        assert_eq!(text(&rt, address), "fe80::1");
        let octal = obj(by_address(&mut rt, "0300.0250.0002.0012"));
        let address = obj(send(&mut rt, "NSHost", "address", octal, &[]));
        assert_eq!(text(&rt, address), "192.168.2.10");
        let hex = obj(by_address(&mut rt, "0xc000020a"));
        assert!(boolean(send(
            &mut rt,
            "NSHost",
            "isEqualToHost:",
            hex,
            &[ov(remote)]
        )));

        // Flush: a fresh instance, still equal with the
        // same hash.
        send_class(&mut rt, "NSHost", "flushHostCache", &[]);
        let after = obj(send_class(&mut rt, "NSHost", "currentHost", &[]));
        assert_ne!(after, current);
        assert!(rt.objects_equal(after, current));
        assert_eq!(rt.object_hash(after), rt.object_hash(current));
        assert_eq!(obj(by_address(&mut rt, "::1")), after);

        // Cache off: fresh instances every lookup. Back
        // on: identity holds again.
        send_class(
            &mut rt,
            "NSHost",
            "setHostCacheEnabled:",
            &[FoundationValue::Bool(false)],
        );
        assert!(!boolean(send_class(
            &mut rt,
            "NSHost",
            "isHostCacheEnabled",
            &[]
        )));
        let one = obj(by_name(&mut rt, "localhost"));
        let two = obj(by_name(&mut rt, "localhost"));
        assert_ne!(one, two);
        assert!(boolean(send(
            &mut rt,
            "NSHost",
            "isEqualToHost:",
            one,
            &[ov(two)]
        )));
        send_class(
            &mut rt,
            "NSHost",
            "setHostCacheEnabled:",
            &[FoundationValue::Bool(true)],
        );
        assert_eq!(
            obj(by_name(&mut rt, "localhost")),
            obj(send_class(&mut rt, "NSHost", "currentHost", &[]))
        );

        // Plain alloc/init is the current host.
        let plain = rt.alloc_default("NSHost").unwrap();
        let plain = obj(send(&mut rt, "NSHost", "init", plain, &[]));
        let name = obj(send(&mut rt, "NSHost", "name", plain, &[]));
        assert_eq!(text(&rt, name), "localhost");

        // Nil and wrong-type arguments raise
        // NSInvalidArgumentException.
        for selector in ["hostWithName:", "hostWithAddress:"] {
            let err = rt
                .send_class_message("NSHost", selector, &[FoundationValue::Null])
                .unwrap_err();
            assert_eq!(domain(&err), "NSInvalidArgumentException", "{selector}");
            let number = rt.nsnumber_int(7);
            let err = rt
                .send_class_message("NSHost", selector, &[ov(number)])
                .unwrap_err();
            assert_eq!(domain(&err), "NSInvalidArgumentException", "{selector}");
        }
        let not_host = rt.nsstring("localhost");
        let err = rt
            .send_message("NSHost", "isEqualToHost:", current, &[ov(not_host)])
            .unwrap_err();
        assert_eq!(domain(&err), "NSInvalidArgumentException");
        let err = rt
            .send_class_message(
                "NSHost",
                "setHostCacheEnabled:",
                &[ov(not_host)],
            )
            .unwrap_err();
        assert_eq!(domain(&err), "NSInvalidArgumentException");
    }

    #[test]
    fn stream_data_file_memory_buffer_bound_and_edges() {
        let mut rt = FoundationRuntime::new();
        let root = std::env::temp_dir().join(format!(
            "ios-runtime-stream-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("docs")).unwrap();
        rt.set_sandbox_root(root.clone());
        assert_eq!(foundation_superclass("NSStream"), Some("NSObject"));
        assert_eq!(foundation_superclass("NSInputStream"), Some("NSStream"));
        assert_eq!(foundation_superclass("NSOutputStream"), Some("NSStream"));
        let domain = |e: &FoundationError| match e {
            FoundationError::Cocoa { domain, code, .. } => (domain.clone(), *code),
            other => (format!("{other:?}"), -1),
        };
        let ov = FoundationValue::Object;
        let boolean = |v: FoundationValue| matches!(v, FoundationValue::Bool(true));
        let status = |rt: &mut FoundationRuntime, class: &str, id: ObjectId| {
            int(send(rt, class, "streamStatus", id, &[]))
        };

        // Data input: not open reads fail, open reads in
        // chunks, EOF ends, getBuffer sees the remainder.
        let data = rt.make_data(b"hello stream".to_vec());
        let input = obj(send_class(
            &mut rt,
            "NSInputStream",
            "inputStreamWithData:",
            &[ov(data)],
        ));
        assert_eq!(rt.class_name_of(input).unwrap(), "NSInputStream");
        assert_eq!(status(&mut rt, "NSInputStream", input), 0);
        assert!(!boolean(send(
            &mut rt,
            "NSInputStream",
            "hasBytesAvailable",
            input,
            &[]
        )));
        assert!(rt.stream_read_bytes(input, 5).is_err());
        assert!(!matches!(
            send(&mut rt, "NSInputStream", "streamError", input, &[]),
            FoundationValue::Null
        ));
        send(&mut rt, "NSInputStream", "open", input, &[]);
        assert_eq!(status(&mut rt, "NSInputStream", input), 2);
        assert!(boolean(send(
            &mut rt,
            "NSInputStream",
            "hasBytesAvailable",
            input,
            &[]
        )));
        assert_eq!(rt.stream_buffer_bytes(input).unwrap(), b"hello stream");
        assert_eq!(rt.stream_read_bytes(input, 5).unwrap(), b"hello");
        assert_eq!(rt.stream_read_bytes(input, 100).unwrap(), b" stream");
        assert_eq!(rt.stream_read_bytes(input, 100).unwrap(), b"");
        assert_eq!(status(&mut rt, "NSInputStream", input), 5);
        assert_eq!(rt.stream_read_bytes(input, 100).unwrap(), b"");
        assert!(rt.stream_buffer_bytes(input).is_none());
        send(&mut rt, "NSInputStream", "close", input, &[]);
        assert_eq!(status(&mut rt, "NSInputStream", input), 6);
        assert!(rt.stream_read_bytes(input, 1).is_err());
        // A closed stream does not reopen.
        send(&mut rt, "NSInputStream", "open", input, &[]);
        assert_eq!(status(&mut rt, "NSInputStream", input), 6);

        // Seek through NSStreamFileCurrentOffsetKey on a
        // data stream reopens the end state.
        let data = rt.make_data(b"abcdef".to_vec());
        let seekable = obj(send_class(
            &mut rt,
            "NSInputStream",
            "inputStreamWithData:",
            &[ov(data)],
        ));
        send(&mut rt, "NSInputStream", "open", seekable, &[]);
        assert_eq!(rt.stream_read_bytes(seekable, 6).unwrap(), b"abcdef");
        assert_eq!(rt.stream_read_bytes(seekable, 6).unwrap(), b"");
        assert_eq!(status(&mut rt, "NSInputStream", seekable), 5);
        let offset_key = rt.nsstring("NSStreamFileCurrentOffsetKey");
        let two = rt.nsnumber_int(2);
        assert!(boolean(send(
            &mut rt,
            "NSInputStream",
            "setProperty:forKey:",
            seekable,
            &[ov(two), ov(offset_key)],
        )));
        assert_eq!(status(&mut rt, "NSInputStream", seekable), 2);
        assert_eq!(rt.stream_read_bytes(seekable, 2).unwrap(), b"cd");
        let negative = rt.nsnumber_int(-1);
        let offset_key = rt.nsstring("NSStreamFileCurrentOffsetKey");
        assert!(!boolean(send(
            &mut rt,
            "NSInputStream",
            "setProperty:forKey:",
            seekable,
            &[ov(negative), ov(offset_key)],
        )));

        // Memory output: writes accumulate, the data key
        // answers a copy, setting it fails, custom
        // properties round-trip and clear with nil.
        let memory = obj(send_class(&mut rt, "NSOutputStream", "outputStreamToMemory", &[]));
        assert!(rt.stream_write_bytes(memory, b"early").is_err());
        send(&mut rt, "NSOutputStream", "open", memory, &[]);
        assert!(boolean(send(
            &mut rt,
            "NSOutputStream",
            "hasSpaceAvailable",
            memory,
            &[]
        )));
        assert_eq!(rt.stream_write_bytes(memory, b"hello ").unwrap(), 6);
        assert_eq!(rt.stream_write_bytes(memory, b"memory").unwrap(), 6);
        let written_key = rt.nsstring("NSStreamDataWrittenToMemoryStreamKey");
        let written = obj(send(
            &mut rt,
            "NSOutputStream",
            "propertyForKey:",
            memory,
            &[ov(written_key)],
        ));
        assert_eq!(rt.data_value(written).unwrap(), b"hello memory");
        let written_key = rt.nsstring("NSStreamDataWrittenToMemoryStreamKey");
        let junk = rt.nsstring("junk");
        assert!(!boolean(send(
            &mut rt,
            "NSOutputStream",
            "setProperty:forKey:",
            memory,
            &[ov(junk), ov(written_key)],
        )));
        let service_key = rt.nsstring("NSStreamNetworkServiceType");
        let service = rt.nsstring("NSStreamNetworkServiceTypeVoIP");
        assert!(boolean(send(
            &mut rt,
            "NSOutputStream",
            "setProperty:forKey:",
            memory,
            &[ov(service), ov(service_key)],
        )));
        let service_key = rt.nsstring("NSStreamNetworkServiceType");
        let got = obj(send(
            &mut rt,
            "NSOutputStream",
            "propertyForKey:",
            memory,
            &[ov(service_key)],
        ));
        assert_eq!(text(&rt, got), "NSStreamNetworkServiceTypeVoIP");
        let service_key = rt.nsstring("NSStreamNetworkServiceType");
        assert!(boolean(send(
            &mut rt,
            "NSOutputStream",
            "setProperty:forKey:",
            memory,
            &[FoundationValue::Null, ov(service_key)],
        )));
        let service_key = rt.nsstring("NSStreamNetworkServiceType");
        assert!(matches!(
            send(&mut rt, "NSOutputStream", "propertyForKey:", memory, &[ov(service_key)]),
            FoundationValue::Null
        ));
        send(&mut rt, "NSOutputStream", "close", memory, &[]);
        assert!(rt.stream_write_bytes(memory, b"late").is_err());
        let written_key = rt.nsstring("NSStreamDataWrittenToMemoryStreamKey");
        let written = obj(send(
            &mut rt,
            "NSOutputStream",
            "propertyForKey:",
            memory,
            &[ov(written_key)],
        ));
        assert_eq!(rt.data_value(written).unwrap(), b"hello memory");

        // Buffer output: short writes at capacity, then
        // no space.
        let buffer = rt.alloc_default("NSOutputStream").unwrap();
        let buffer = obj(send(
            &mut rt,
            "NSOutputStream",
            "initToBuffer:capacity:",
            buffer,
            &[FoundationValue::GuestAddr(0x1000), FoundationValue::Int(5)],
        ));
        send(&mut rt, "NSOutputStream", "open", buffer, &[]);
        assert_eq!(rt.stream_write_bytes(buffer, b"hello!").unwrap(), 5);
        assert_eq!(rt.stream_buffer_info(buffer), Some((0x1000, 5, 5)));
        assert!(!boolean(send(
            &mut rt,
            "NSOutputStream",
            "hasSpaceAvailable",
            buffer,
            &[]
        )));
        assert_eq!(rt.stream_write_bytes(buffer, b"x").unwrap(), 0);
        let err = rt
            .send_class_message(
                "NSOutputStream",
                "outputStreamToBuffer:capacity:",
                &[FoundationValue::GuestAddr(0), FoundationValue::Int(5)],
            )
            .unwrap_err();
        assert_eq!(domain(&err).0, "NSInvalidArgumentException");

        // File output truncates once at open and appends
        // each write; append mode keeps existing bytes;
        // the URL spellings work; file input reads back
        // with offset property and seek.
        std::fs::write(root.join("docs/out.txt"), b"old contents here").unwrap();
        let path = rt.nsstring("/docs/out.txt");
        let file_out = obj(send_class(
            &mut rt,
            "NSOutputStream",
            "outputStreamToFileAtPath:append:",
            &[ov(path), FoundationValue::Bool(false)],
        ));
        send(&mut rt, "NSOutputStream", "open", file_out, &[]);
        assert_eq!(rt.stream_write_bytes(file_out, b"first ").unwrap(), 6);
        assert_eq!(rt.stream_write_bytes(file_out, b"second").unwrap(), 6);
        send(&mut rt, "NSOutputStream", "close", file_out, &[]);
        assert_eq!(
            std::fs::read(root.join("docs/out.txt")).unwrap(),
            b"first second"
        );
        let url = rt.alloc(FoundationObject::Url(crate::parse_url(
            "file:///docs/out.txt",
        )));
        let append_out = obj(send_class(
            &mut rt,
            "NSOutputStream",
            "outputStreamWithURL:append:",
            &[ov(url), FoundationValue::Bool(true)],
        ));
        send(&mut rt, "NSOutputStream", "open", append_out, &[]);
        assert_eq!(rt.stream_write_bytes(append_out, b"!").unwrap(), 1);
        let offset_key = rt.nsstring("NSStreamFileCurrentOffsetKey");
        let offset = obj(send(
            &mut rt,
            "NSOutputStream",
            "propertyForKey:",
            append_out,
            &[ov(offset_key)],
        ));
        assert_eq!(int(send(&mut rt, "NSNumber", "longLongValue", offset, &[])), 13);
        send(&mut rt, "NSOutputStream", "close", append_out, &[]);

        let path = rt.nsstring("/docs/out.txt");
        let file_in = obj(send_class(
            &mut rt,
            "NSInputStream",
            "inputStreamWithFileAtPath:",
            &[ov(path)],
        ));
        send(&mut rt, "NSInputStream", "open", file_in, &[]);
        assert_eq!(rt.stream_read_bytes(file_in, 5).unwrap(), b"first");
        let offset_key = rt.nsstring("NSStreamFileCurrentOffsetKey");
        let offset = obj(send(
            &mut rt,
            "NSInputStream",
            "propertyForKey:",
            file_in,
            &[ov(offset_key)],
        ));
        assert_eq!(int(send(&mut rt, "NSNumber", "longLongValue", offset, &[])), 5);
        let offset_key = rt.nsstring("NSStreamFileCurrentOffsetKey");
        let zero = rt.nsnumber_int(0);
        assert!(boolean(send(
            &mut rt,
            "NSInputStream",
            "setProperty:forKey:",
            file_in,
            &[ov(zero), ov(offset_key)],
        )));
        assert_eq!(rt.stream_read_bytes(file_in, 13).unwrap(), b"first second!");
        send(&mut rt, "NSInputStream", "close", file_in, &[]);

        // Missing file: creation succeeds, open errors
        // with NSCocoaErrorDomain 260 and status Error.
        let path = rt.nsstring("/docs/absent.txt");
        let missing = obj(send_class(
            &mut rt,
            "NSInputStream",
            "inputStreamWithFileAtPath:",
            &[ov(path)],
        ));
        send(&mut rt, "NSInputStream", "open", missing, &[]);
        assert_eq!(status(&mut rt, "NSInputStream", missing), 7);
        let error = obj(send(&mut rt, "NSInputStream", "streamError", missing, &[]));
        let error_domain = obj(send(&mut rt, "NSError", "domain", error, &[]));
        assert_eq!(text(&rt, error_domain), "NSCocoaErrorDomain");
        assert_eq!(int(send(&mut rt, "NSError", "code", error, &[])), 260);
        assert!(rt.stream_read_bytes(missing, 1).is_err());

        // Bound pair: capacity bounds unread bytes, reads
        // free space, closing the output ends the input
        // after the drain.
        let (bound_in, bound_out) = rt.make_bound_streams(4);
        send(&mut rt, "NSInputStream", "open", bound_in, &[]);
        send(&mut rt, "NSOutputStream", "open", bound_out, &[]);
        assert_eq!(rt.stream_read_bytes(bound_in, 4).unwrap(), b"");
        assert_eq!(status(&mut rt, "NSInputStream", bound_in), 2);
        assert_eq!(rt.stream_write_bytes(bound_out, b"abcdef").unwrap(), 4);
        assert!(!boolean(send(
            &mut rt,
            "NSOutputStream",
            "hasSpaceAvailable",
            bound_out,
            &[]
        )));
        assert!(boolean(send(
            &mut rt,
            "NSInputStream",
            "hasBytesAvailable",
            bound_in,
            &[]
        )));
        assert_eq!(rt.stream_read_bytes(bound_in, 2).unwrap(), b"ab");
        assert_eq!(rt.stream_write_bytes(bound_out, b"ef").unwrap(), 2);
        send(&mut rt, "NSOutputStream", "close", bound_out, &[]);
        assert_eq!(rt.stream_read_bytes(bound_in, 10).unwrap(), b"cdef");
        assert_eq!(rt.stream_read_bytes(bound_in, 10).unwrap(), b"");
        assert_eq!(status(&mut rt, "NSInputStream", bound_in), 5);

        // Delegate events queue only for a scheduled
        // stream: open completed, bytes available, end.
        let delegate = rt.alloc_default("NSObject").unwrap();
        let data = rt.make_data(b"xy".to_vec());
        let watched = obj(send_class(
            &mut rt,
            "NSInputStream",
            "inputStreamWithData:",
            &[ov(data)],
        ));
        send(&mut rt, "NSInputStream", "setDelegate:", watched, &[ov(delegate)]);
        let run_loop = rt.alloc_default("NSRunLoop").unwrap();
        let mode = rt.nsstring("kCFRunLoopDefaultMode");
        send(
            &mut rt,
            "NSInputStream",
            "scheduleInRunLoop:forMode:",
            watched,
            &[ov(run_loop), ov(mode)],
        );
        let _ = rt.take_pending_stream_events();
        send(&mut rt, "NSInputStream", "open", watched, &[]);
        let events: Vec<i64> = rt
            .take_pending_stream_events()
            .iter()
            .map(|e| e.event)
            .collect();
        assert_eq!(events, vec![1, 2]);
        assert_eq!(rt.stream_read_bytes(watched, 2).unwrap(), b"xy");
        assert_eq!(rt.stream_read_bytes(watched, 2).unwrap(), b"");
        let events: Vec<i64> = rt
            .take_pending_stream_events()
            .iter()
            .map(|e| e.event)
            .collect();
        assert_eq!(events, vec![16]);
        // Unscheduled: no events.
        let data = rt.make_data(b"z".to_vec());
        let quiet = obj(send_class(
            &mut rt,
            "NSInputStream",
            "inputStreamWithData:",
            &[ov(data)],
        ));
        send(&mut rt, "NSInputStream", "setDelegate:", quiet, &[ov(delegate)]);
        send(&mut rt, "NSInputStream", "open", quiet, &[]);
        assert!(rt.take_pending_stream_events().is_empty());

        // Nil and wrong-type arguments raise; a non-file
        // URL answers nil; plain init keeps direction.
        let err = rt
            .send_class_message(
                "NSInputStream",
                "inputStreamWithData:",
                &[FoundationValue::Null],
            )
            .unwrap_err();
        assert_eq!(domain(&err).0, "NSInvalidArgumentException");
        let not_data = rt.nsstring("nope");
        let err = rt
            .send_class_message("NSInputStream", "inputStreamWithData:", &[ov(not_data)])
            .unwrap_err();
        assert_eq!(domain(&err).0, "NSInvalidArgumentException");
        let err = rt
            .send_class_message(
                "NSOutputStream",
                "outputStreamToFileAtPath:append:",
                &[FoundationValue::Null, FoundationValue::Bool(false)],
            )
            .unwrap_err();
        assert_eq!(domain(&err).0, "NSInvalidArgumentException");
        let http = rt.alloc(FoundationObject::Url(crate::parse_url(
            "https://example.com/file.txt",
        )));
        assert!(matches!(
            send_class(&mut rt, "NSInputStream", "inputStreamWithURL:", &[ov(http)]),
            FoundationValue::Null
        ));
        let plain_in = rt.alloc_default("NSInputStream").unwrap();
        let plain_in = obj(send(&mut rt, "NSInputStream", "init", plain_in, &[]));
        send(&mut rt, "NSInputStream", "open", plain_in, &[]);
        assert_eq!(rt.stream_read_bytes(plain_in, 1).unwrap(), b"");
        assert_eq!(status(&mut rt, "NSInputStream", plain_in), 5);
        let plain_out = rt.alloc_default("NSOutputStream").unwrap();
        let plain_out = obj(send(&mut rt, "NSOutputStream", "init", plain_out, &[]));
        send(&mut rt, "NSOutputStream", "open", plain_out, &[]);
        assert_eq!(rt.stream_write_bytes(plain_out, b"m").unwrap(), 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn file_wrapper_tree_disk_and_serialized_edges() {
        let mut rt = FoundationRuntime::new();
        let root = std::env::temp_dir().join(format!(
            "ios-runtime-fw-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        rt.set_sandbox_root(root.clone());
        assert_eq!(foundation_superclass("NSFileWrapper"), Some("NSObject"));
        let domain = |e: &FoundationError| match e {
            FoundationError::Cocoa { domain, code, .. } => (domain.clone(), *code),
            other => (format!("{other:?}"), -1),
        };
        let alloc = |rt: &mut FoundationRuntime| rt.alloc_default("NSFileWrapper").unwrap();
        let ov = FoundationValue::Object;
        let boolean = |v: FoundationValue| matches!(v, FoundationValue::Bool(true));

        // Regular file: kind, contents, synthesized
        // attributes, nil children and link destination.
        let data = rt.make_data(b"hello wrapper".to_vec());
        let file = alloc(&mut rt);
        let file = obj(send(
            &mut rt,
            "NSFileWrapper",
            "initRegularFileWithContents:",
            file,
            &[ov(data)],
        ));
        assert_eq!(rt.class_name_of(file).unwrap(), "NSFileWrapper");
        assert!(boolean(send(&mut rt, "NSFileWrapper", "isRegularFile", file, &[])));
        assert!(boolean(send(&mut rt, "NSFileWrapper", "regularFile", file, &[])));
        assert!(!boolean(send(&mut rt, "NSFileWrapper", "isDirectory", file, &[])));
        let contents = obj(send(
            &mut rt,
            "NSFileWrapper",
            "regularFileContents",
            file,
            &[],
        ));
        assert_eq!(rt.data_value(contents).unwrap(), b"hello wrapper");
        assert!(matches!(
            send(&mut rt, "NSFileWrapper", "fileWrappers", file, &[]),
            FoundationValue::Null
        ));
        assert!(matches!(
            send(&mut rt, "NSFileWrapper", "symbolicLinkDestination", file, &[]),
            FoundationValue::Null
        ));
        let attrs = obj(send(&mut rt, "NSFileWrapper", "fileAttributes", file, &[]));
        let type_key = rt.nsstring("NSFileType");
        let file_type = obj(send(
            &mut rt,
            "NSDictionary",
            "objectForKey:",
            attrs,
            &[ov(type_key)],
        ));
        assert_eq!(text(&rt, file_type), "NSFileTypeRegular");
        let size_key = rt.nsstring("NSFileSize");
        let size = obj(send(
            &mut rt,
            "NSDictionary",
            "objectForKey:",
            attrs,
            &[ov(size_key)],
        ));
        assert_eq!(
            int(send(&mut rt, "NSNumber", "longLongValue", size, &[])),
            13
        );

        // Directory: add with uniquified keys, key lookup,
        // removal, nested directory, symlink child.
        let dir = alloc(&mut rt);
        let dir = obj(send(&mut rt, "NSFileWrapper", "init", dir, &[]));
        assert!(boolean(send(&mut rt, "NSFileWrapper", "isDirectory", dir, &[])));
        let note = rt.make_data(b"note".to_vec());
        let name = rt.nsstring("note.txt");
        let key = obj(send(
            &mut rt,
            "NSFileWrapper",
            "addRegularFileWithContents:preferredFilename:",
            dir,
            &[ov(note), ov(name)],
        ));
        assert_eq!(text(&rt, key), "note.txt");
        let note2 = rt.make_data(b"second".to_vec());
        let name2 = rt.nsstring("note.txt");
        let key2 = obj(send(
            &mut rt,
            "NSFileWrapper",
            "addRegularFileWithContents:preferredFilename:",
            dir,
            &[ov(note2), ov(name2)],
        ));
        assert_eq!(text(&rt, key2), "note 2.txt");
        let dest = rt.nsstring("/docs/note.txt");
        let link_name = rt.nsstring("link");
        let link_key = obj(send(
            &mut rt,
            "NSFileWrapper",
            "addSymbolicLinkWithDestination:preferredFilename:",
            dir,
            &[ov(dest), ov(link_name)],
        ));
        assert_eq!(text(&rt, link_key), "link");
        let wrappers = obj(send(&mut rt, "NSFileWrapper", "fileWrappers", dir, &[]));
        assert_eq!(
            int(send(&mut rt, "NSDictionary", "count", wrappers, &[])),
            3
        );
        let link_key_id = rt.nsstring("link");
        let link = obj(send(
            &mut rt,
            "NSDictionary",
            "objectForKey:",
            wrappers,
            &[ov(link_key_id)],
        ));
        assert!(boolean(send(
            &mut rt,
            "NSFileWrapper",
            "isSymbolicLink",
            link,
            &[]
        )));
        let link_dest = obj(send(
            &mut rt,
            "NSFileWrapper",
            "symbolicLinkDestination",
            link,
            &[],
        ));
        assert_eq!(text(&rt, link_dest), "/docs/note.txt");
        let link_url = obj(send(
            &mut rt,
            "NSFileWrapper",
            "symbolicLinkDestinationURL",
            link,
            &[],
        ));
        let link_url_text =
            send(&mut rt, "NSURL", "absoluteString", link_url, &[]);
        assert_eq!(strval(&rt, link_url_text), "file:///docs/note.txt");
        let found_key = obj(send(
            &mut rt,
            "NSFileWrapper",
            "keyForFileWrapper:",
            dir,
            &[ov(link)],
        ));
        assert_eq!(text(&rt, found_key), "link");
        // A fresh wrapper is not a child.
        let stray = alloc(&mut rt);
        assert!(matches!(
            send(&mut rt, "NSFileWrapper", "keyForFileWrapper:", dir, &[ov(stray)]),
            FoundationValue::Null
        ));
        // Adding the directory to itself is a cycle.
        let err = rt
            .send_message("NSFileWrapper", "addFileWrapper:", dir, &[ov(dir)])
            .unwrap_err();
        assert_eq!(domain(&err).0, "NSInvalidArgumentException");
        // Adding a child to a regular file raises.
        let err = rt
            .send_message("NSFileWrapper", "addFileWrapper:", file, &[ov(link)])
            .unwrap_err();
        assert_eq!(domain(&err).0, "NSInvalidArgumentException");

        // Names: preferred and filename round-trip, nil
        // clears.
        let preferred = rt.nsstring("bundle.pkg");
        send(
            &mut rt,
            "NSFileWrapper",
            "setPreferredFilename:",
            dir,
            &[ov(preferred)],
        );
        let got = obj(send(
            &mut rt,
            "NSFileWrapper",
            "preferredFilename",
            dir,
            &[],
        ));
        assert_eq!(text(&rt, got), "bundle.pkg");
        send(
            &mut rt,
            "NSFileWrapper",
            "setFilename:",
            dir,
            &[FoundationValue::Null],
        );
        assert!(matches!(
            send(&mut rt, "NSFileWrapper", "filename", dir, &[]),
            FoundationValue::Null
        ));

        // Serialized representation round-trips the tree,
        // names and custom attributes; garbage answers nil.
        let custom_key = rt.nsstring("custom");
        let custom_value = rt.nsstring("kept");
        let custom = rt.alloc(FoundationObject::Dictionary {
            entries: vec![(custom_key, custom_value)],
            mutable: false,
        });
        send(
            &mut rt,
            "NSFileWrapper",
            "setFileAttributes:",
            dir,
            &[ov(custom)],
        );
        let serialized = obj(send(
            &mut rt,
            "NSFileWrapper",
            "serializedRepresentation",
            dir,
            &[],
        ));
        let restored = alloc(&mut rt);
        let restored = obj(send(
            &mut rt,
            "NSFileWrapper",
            "initWithSerializedRepresentation:",
            restored,
            &[ov(serialized)],
        ));
        assert!(boolean(send(
            &mut rt,
            "NSFileWrapper",
            "isDirectory",
            restored,
            &[]
        )));
        let restored_wrappers = obj(send(
            &mut rt,
            "NSFileWrapper",
            "fileWrappers",
            restored,
            &[],
        ));
        assert_eq!(
            int(send(
                &mut rt,
                "NSDictionary",
                "count",
                restored_wrappers,
                &[]
            )),
            3
        );
        let restored_attrs = obj(send(
            &mut rt,
            "NSFileWrapper",
            "fileAttributes",
            restored,
            &[],
        ));
        let custom_key2 = rt.nsstring("custom");
        let kept = obj(send(
            &mut rt,
            "NSDictionary",
            "objectForKey:",
            restored_attrs,
            &[ov(custom_key2)],
        ));
        assert_eq!(text(&rt, kept), "kept");
        let garbage = rt.make_data(b"not a wrapper".to_vec());
        let bad = alloc(&mut rt);
        assert!(matches!(
            send(
                &mut rt,
                "NSFileWrapper",
                "initWithSerializedRepresentation:",
                bad,
                &[ov(garbage)]
            ),
            FoundationValue::Null
        ));

        // Copy is deep: removing a child from the copy
        // leaves the original whole.
        let copied = obj(send(&mut rt, "NSFileWrapper", "copy", dir, &[]));
        assert_ne!(copied, dir);
        let copied_wrappers = obj(send(
            &mut rt,
            "NSFileWrapper",
            "fileWrappers",
            copied,
            &[],
        ));
        let note_key = rt.nsstring("note.txt");
        let copied_note = obj(send(
            &mut rt,
            "NSDictionary",
            "objectForKey:",
            copied_wrappers,
            &[ov(note_key)],
        ));
        send(
            &mut rt,
            "NSFileWrapper",
            "removeFileWrapper:",
            copied,
            &[ov(copied_note)],
        );
        let copied_wrappers = obj(send(
            &mut rt,
            "NSFileWrapper",
            "fileWrappers",
            copied,
            &[],
        ));
        assert_eq!(
            int(send(&mut rt, "NSDictionary", "count", copied_wrappers, &[])),
            2
        );
        let wrappers = obj(send(&mut rt, "NSFileWrapper", "fileWrappers", dir, &[]));
        assert_eq!(
            int(send(&mut rt, "NSDictionary", "count", wrappers, &[])),
            3
        );

        // Disk: write the tree atomically with name
        // updating, read it back, match, then drift.
        let url = rt.alloc(FoundationObject::Url(crate::parse_url(
            "file:///docs/bundle.pkg",
        )));
        assert!(boolean(send(
            &mut rt,
            "NSFileWrapper",
            "writeToURL:options:originalContentsURL:error:",
            dir,
            &[
                ov(url),
                FoundationValue::Int(3),
                FoundationValue::Null,
                FoundationValue::Null,
            ],
        )));
        let filename = obj(send(&mut rt, "NSFileWrapper", "filename", dir, &[]));
        assert_eq!(text(&rt, filename), "bundle.pkg");
        assert_eq!(
            std::fs::read(root.join("docs/bundle.pkg/note.txt")).unwrap(),
            b"note"
        );
        assert_eq!(
            std::fs::read(root.join("docs/bundle.pkg/note 2.txt")).unwrap(),
            b"second"
        );
        assert_eq!(
            std::fs::read_link(root.join("docs/bundle.pkg/link"))
                .unwrap()
                .to_string_lossy(),
            "/docs/note.txt"
        );
        let url2 = rt.alloc(FoundationObject::Url(crate::parse_url(
            "file:///docs/bundle.pkg",
        )));
        assert!(boolean(send(
            &mut rt,
            "NSFileWrapper",
            "matchesContentsOfURL:",
            dir,
            &[ov(url2)],
        )));
        let reread = alloc(&mut rt);
        let url3 = rt.alloc(FoundationObject::Url(crate::parse_url(
            "file:///docs/bundle.pkg",
        )));
        let reread = obj(send(
            &mut rt,
            "NSFileWrapper",
            "initWithURL:options:error:",
            reread,
            &[ov(url3), FoundationValue::Int(0), FoundationValue::Null],
        ));
        assert!(boolean(send(
            &mut rt,
            "NSFileWrapper",
            "isDirectory",
            reread,
            &[]
        )));
        let reread_wrappers = obj(send(
            &mut rt,
            "NSFileWrapper",
            "fileWrappers",
            reread,
            &[],
        ));
        assert_eq!(
            int(send(
                &mut rt,
                "NSDictionary",
                "count",
                reread_wrappers,
                &[]
            )),
            3
        );
        // Drift on disk: matches answers NO and
        // needsToBeUpdatedFromPath: answers YES.
        std::fs::write(root.join("docs/bundle.pkg/note.txt"), b"changed").unwrap();
        let url4 = rt.alloc(FoundationObject::Url(crate::parse_url(
            "file:///docs/bundle.pkg",
        )));
        assert!(!boolean(send(
            &mut rt,
            "NSFileWrapper",
            "matchesContentsOfURL:",
            dir,
            &[ov(url4)],
        )));
        let path = rt.nsstring("/docs/bundle.pkg");
        assert!(boolean(send(
            &mut rt,
            "NSFileWrapper",
            "needsToBeUpdatedFromPath:",
            dir,
            &[ov(path)],
        )));
        let path2 = rt.nsstring("/docs/bundle.pkg");
        assert!(boolean(send(
            &mut rt,
            "NSFileWrapper",
            "updateFromPath:",
            dir,
            &[ov(path2)],
        )));
        let path3 = rt.nsstring("/docs/bundle.pkg");
        assert!(!boolean(send(
            &mut rt,
            "NSFileWrapper",
            "needsToBeUpdatedFromPath:",
            dir,
            &[ov(path3)],
        )));

        // Missing URL: init raises the Cocoa 260 error the
        // bridge writes to the error out-parameter.
        let missing = alloc(&mut rt);
        let missing_url = rt.alloc(FoundationObject::Url(crate::parse_url(
            "file:///docs/absent.pkg",
        )));
        let err = rt
            .send_message(
                "NSFileWrapper",
                "initWithURL:options:error:",
                missing,
                &[
                    ov(missing_url),
                    FoundationValue::Int(0),
                    FoundationValue::Null,
                ],
            )
            .unwrap_err();
        assert_eq!(domain(&err), ("NSCocoaErrorDomain".to_string(), 260));
        // Deprecated path init answers nil instead.
        let missing2 = alloc(&mut rt);
        let missing_path = rt.nsstring("/docs/absent.pkg");
        assert!(matches!(
            send(
                &mut rt,
                "NSFileWrapper",
                "initWithPath:",
                missing2,
                &[ov(missing_path)]
            ),
            FoundationValue::Null
        ));
        // Nil and wrong-type arguments raise.
        let bad2 = alloc(&mut rt);
        let err = rt
            .send_message(
                "NSFileWrapper",
                "initRegularFileWithContents:",
                bad2,
                &[FoundationValue::Null],
            )
            .unwrap_err();
        assert_eq!(domain(&err).0, "NSInvalidArgumentException");
        let bad3 = alloc(&mut rt);
        let not_data = rt.nsstring("text");
        let err = rt
            .send_message(
                "NSFileWrapper",
                "initRegularFileWithContents:",
                bad3,
                &[ov(not_data)],
            )
            .unwrap_err();
        assert_eq!(domain(&err).0, "NSInvalidArgumentException");
        // Description names the kind and filename.
        let description = rt.object_description(dir);
        assert!(description.contains("bundle.pkg"), "{description}");
        assert!(description.contains("directory"), "{description}");
        let _ = std::fs::remove_dir_all(&root);
    }


    #[test]
    fn xml_parser_namespaces_dtd_entities_and_edges() {
        use crate::wave1::XmlEventKind as Kind;
        let mut rt = FoundationRuntime::new();
        let domain = |e: &FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain.clone(),
            other => format!("{other:?}"),
        };
        assert_eq!(foundation_superclass("NSXMLParser"), Some("NSObject"));
        let make = |rt: &mut FoundationRuntime, xml: &str| {
            let data = rt.make_data(xml.as_bytes().to_vec());
            let parser = rt.alloc_default("NSXMLParser").unwrap();
            obj(send(
                rt,
                "NSXMLParser",
                "initWithData:",
                parser,
                &[FoundationValue::Object(data)],
            ))
        };
        let parse = |rt: &mut FoundationRuntime, parser: ObjectId| {
            matches!(
                send(rt, "NSXMLParser", "parse", parser, &[]),
                FoundationValue::Bool(true)
            )
        };
        let kinds = |rt: &mut FoundationRuntime| {
            rt.take_pending_xml_events()
                .into_iter()
                .map(|event| event.kind)
                .collect::<Vec<_>>()
        };

        // Namespaces, prefix mapping, DTD defaults,
        // internal entities, CDATA, comment and PI.
        let parser = make(
            &mut rt,
            "<?xml version=\"1.0\"?>\n\
             <!DOCTYPE root [<!ENTITY greet \"Hello &amp; welcome\">\
             <!ATTLIST p:item kind CDATA \"plain\">\
             <!ATTLIST item kind CDATA \"plain\">]>\n\
             <!--top--><?pi data?>\
             <root xmlns=\"urn:default\" xmlns:p=\"urn:p\">\
             <p:item id=\"7\">&greet;&#65;<![CDATA[<raw>]]></p:item>\
             <item/></root>",
        );
        assert_eq!(rt.class_name_of(parser).unwrap(), "NSXMLParser");
        send(&mut rt, "NSXMLParser", "setShouldProcessNamespaces:", parser, &[FoundationValue::Bool(true)]);
        send(&mut rt, "NSXMLParser", "setShouldReportNamespacePrefixes:", parser, &[FoundationValue::Bool(true)]);
        assert!(parse(&mut rt, parser));
        let events = kinds(&mut rt);
        assert!(matches!(events.first(), Some(Kind::StartDocument)));
        assert!(matches!(events.last(), Some(Kind::EndDocument)));
        assert!(events.iter().any(|e| matches!(
            e,
            Kind::StartMappingPrefix { prefix, uri }
                if prefix == "p" && uri == "urn:p"
        )));
        assert!(events.iter().any(|e| matches!(
            e,
            Kind::StartElement { name, namespace_uri, qualified_name, attributes }
                if name == "item"
                    && namespace_uri.as_deref() == Some("urn:p")
                    && qualified_name.as_deref() == Some("p:item")
                    && attributes.iter().any(|(k, v)| k == "kind" && v == "plain")
                    && attributes.iter().any(|(k, v)| k == "id" && v == "7")
                    && !attributes.iter().any(|(k, _)| k.starts_with("xmlns"))
        )));
        assert!(events.iter().any(|e| matches!(
            e,
            Kind::Characters(text) if text == "Hello & welcome"
        )));
        assert!(events.iter().any(|e| matches!(
            e,
            Kind::CData(bytes) if bytes == b"<raw>"
        )));
        assert!(events.iter().any(|e| matches!(
            e,
            Kind::Comment(text) if text == "top"
        )));
        assert!(events.iter().any(|e| matches!(
            e,
            Kind::ProcessingInstruction { target, data }
                if target == "pi" && data == "data"
        )));
        assert!(matches!(
            send(&mut rt, "NSXMLParser", "parserError", parser, &[]),
            FoundationValue::Null
        ));

        // Without namespace processing: qualified names,
        // nil URI/qualified name, xmlns is an attribute.
        let parser = make(&mut rt, "<p:a xmlns:p=\"urn:p\" x=\"1\">t</p:a>");
        assert!(parse(&mut rt, parser));
        let events = kinds(&mut rt);
        assert!(events.iter().any(|e| matches!(
            e,
            Kind::StartElement { name, namespace_uri, qualified_name, attributes }
                if name == "p:a"
                    && namespace_uri.is_none()
                    && qualified_name.is_none()
                    && attributes.len() == 2
        )));

        // Unbound prefix and duplicate expanded attributes
        // are errors when namespaces are processed.
        let parser = make(&mut rt, "<p:a/>");
        send(&mut rt, "NSXMLParser", "setShouldProcessNamespaces:", parser, &[FoundationValue::Bool(true)]);
        assert!(!parse(&mut rt, parser));
        let _ = kinds(&mut rt);
        let error = obj(send(&mut rt, "NSXMLParser", "parserError", parser, &[]));
        assert_eq!(int(send(&mut rt, "NSError", "code", error, &[])), 31);

        // Ignorable whitespace, declarations, DOCTYPE ids.
        let parser = make(
            &mut rt,
            "<!DOCTYPE root PUBLIC \"-//X//DTD//EN\" \"root.dtd\" [\
             <!ELEMENT root (a)><!ELEMENT a (#PCDATA)>\
             <!NOTATION gif SYSTEM \"viewer\">\
             <!ENTITY logo SYSTEM \"logo.gif\" NDATA gif>]>\
             <root>\n <a>x</a>\n</root>",
        );
        assert!(parse(&mut rt, parser));
        let events = kinds(&mut rt);
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, Kind::IgnorableWhitespace(_)))
                .count(),
            2
        );
        assert!(events.iter().any(|e| matches!(
            e,
            Kind::FoundNotation { name, .. } if name == "gif"
        )));
        assert!(events.iter().any(|e| matches!(
            e,
            Kind::FoundUnparsedEntity { name, notation, .. }
                if name == "logo" && notation == "gif"
        )));
        let public = obj(send(&mut rt, "NSXMLParser", "publicID", parser, &[]));
        assert_eq!(text(&rt, public), "-//X//DTD//EN");
        let system = obj(send(&mut rt, "NSXMLParser", "systemID", parser, &[]));
        assert_eq!(text(&rt, system), "root.dtd");

        // Parameter entities and nested internal entities.
        let parser = make(
            &mut rt,
            "<!DOCTYPE root [<!ENTITY % decl \"<!ENTITY inner 'deep'>\">\
             %decl;<!ENTITY outer \"<b>&inner;</b>\">]>\
             <root>&outer;</root>",
        );
        assert!(parse(&mut rt, parser));
        let events = kinds(&mut rt);
        assert!(events.iter().any(|e| matches!(
            e,
            Kind::StartElement { name, .. } if name == "b"
        )));
        assert!(events.iter().any(|e| matches!(
            e,
            Kind::Characters(text) if text == "deep"
        )));

        // External entity: skipped when resolving is off,
        // a resolve event when a delegate is present.
        let parser = make(
            &mut rt,
            "<!DOCTYPE root [<!ENTITY ext SYSTEM \"ext.xml\">]>\
             <root>&ext;</root>",
        );
        assert!(parse(&mut rt, parser));
        let events = kinds(&mut rt);
        assert!(!events
            .iter()
            .any(|e| matches!(e, Kind::ResolveExternalEntity { .. })));
        let delegate = rt.alloc_default("NSObject").unwrap();
        send(&mut rt, "NSXMLParser", "setDelegate:", parser, &[FoundationValue::Object(delegate)]);
        send(&mut rt, "NSXMLParser", "setShouldResolveExternalEntities:", parser, &[FoundationValue::Bool(true)]);
        assert_eq!(
            int(send(&mut rt, "NSXMLParser", "externalEntityResolvingPolicy", parser, &[])),
            3
        );
        assert!(parse(&mut rt, parser));
        let events = kinds(&mut rt);
        assert!(events.iter().any(|e| matches!(
            e,
            Kind::ResolveExternalEntity { name, system_id }
                if name == "ext" && system_id == "ext.xml"
        )));
        // The bridge helper parses delegate-supplied data
        // and falls back to a load error for nil.
        let fragment = rt.xml_external_entity_events(
            parser,
            "ext",
            "ext.xml",
            Some(b"<sub>deep</sub>".to_vec()),
            1,
            1,
        );
        assert!(fragment.iter().any(|e| matches!(
            &e.kind,
            Kind::Characters(text) if text == "deep"
        )));
        let missing = rt.xml_external_entity_events(parser, "ext", "ext.xml", None, 1, 1);
        assert!(missing.iter().any(|e| matches!(
            &e.kind,
            Kind::Error { code: 1, .. }
        )));

        // Policy and allowed URLs round-trip; wrong types
        // and out-of-range policies raise.
        send(&mut rt, "NSXMLParser", "setExternalEntityResolvingPolicy:", parser, &[FoundationValue::Int(2)]);
        assert!(matches!(
            send(&mut rt, "NSXMLParser", "shouldResolveExternalEntities", parser, &[]),
            FoundationValue::Bool(true)
        ));
        let url_text = rt.nsstring("file:///tmp/ext.xml");
        let url = obj(send_class(&mut rt, "NSURL", "URLWithString:", &[FoundationValue::Object(url_text)]));
        let set = obj(send_class(&mut rt, "NSSet", "setWithObject:", &[FoundationValue::Object(url)]));
        send(&mut rt, "NSXMLParser", "setAllowedExternalEntityURLs:", parser, &[FoundationValue::Object(set)]);
        let allowed = obj(send(&mut rt, "NSXMLParser", "allowedExternalEntityURLs", parser, &[]));
        assert_eq!(int(send(&mut rt, "NSSet", "count", allowed, &[])), 1);
        assert!(matches!(
            send(&mut rt, "NSSet", "containsObject:", allowed, &[FoundationValue::Object(url)]),
            FoundationValue::Bool(true)
        ));
        send(&mut rt, "NSXMLParser", "setAllowedExternalEntityURLs:", parser, &[FoundationValue::Null]);
        assert!(matches!(
            send(&mut rt, "NSXMLParser", "allowedExternalEntityURLs", parser, &[]),
            FoundationValue::Null
        ));
        let e = rt
            .send_message("NSXMLParser", "setExternalEntityResolvingPolicy:", parser, &[FoundationValue::Int(9)])
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        let not_urls = rt.nsstring("nope");
        let e = rt
            .send_message("NSXMLParser", "setAllowedExternalEntityURLs:", parser, &[FoundationValue::Object(not_urls)])
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");

        // Well-formedness errors: mismatch, empty,
        // duplicate attribute, undefined entity, junk.
        for (xml, code) in [
            ("<root><a></root>", 76),
            ("", 4),
            ("<root a=\"1\" a=\"2\"/>", 38),
            ("<root>&nope;</root>", 23),
            ("<root/><extra/>", 5),
            ("text<root/>", 3),
            ("<root><!-- a -- b --></root>", 61),
            ("<root a=\"<\"/>", 34),
        ] {
            let parser = make(&mut rt, xml);
            assert!(!parse(&mut rt, parser), "{xml}");
            let events = kinds(&mut rt);
            assert!(
                events.iter().any(|e| matches!(
                    e,
                    Kind::Error { code: c, .. } if *c == code
                )),
                "{xml} events {events:?}"
            );
            assert!(!events.iter().any(|e| matches!(e, Kind::EndDocument)));
            let error = obj(send(&mut rt, "NSXMLParser", "parserError", parser, &[]));
            assert_eq!(int(send(&mut rt, "NSError", "code", error, &[])), code);
            let domain_id = obj(send(&mut rt, "NSError", "domain", error, &[]));
            assert_eq!(text(&rt, domain_id), "NSXMLParserErrorDomain");
        }

        // Encodings: UTF-16LE BOM, ISO-8859-1 declaration,
        // unsupported encoding.
        let mut utf16 = vec![0xFF, 0xFE];
        for unit in "<root>cafe</root>".encode_utf16() {
            utf16.extend_from_slice(&unit.to_le_bytes());
        }
        let data = rt.make_data(utf16);
        let parser = rt.alloc_default("NSXMLParser").unwrap();
        let parser = obj(send(&mut rt, "NSXMLParser", "initWithData:", parser, &[FoundationValue::Object(data)]));
        assert!(parse(&mut rt, parser));
        let _ = kinds(&mut rt);
        let mut latin1 =
            b"<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><root>caf".to_vec();
        latin1.push(0xE9);
        latin1.extend_from_slice(b"</root>");
        let data = rt.make_data(latin1);
        let parser = rt.alloc_default("NSXMLParser").unwrap();
        let parser = obj(send(&mut rt, "NSXMLParser", "initWithData:", parser, &[FoundationValue::Object(data)]));
        assert!(parse(&mut rt, parser));
        let events = kinds(&mut rt);
        assert!(events.iter().any(|e| matches!(
            e,
            Kind::Characters(text) if text == "caf\u{e9}"
        )));
        let parser = make(
            &mut rt,
            "<?xml version=\"1.0\" encoding=\"Shift_JIS\"?><root/>",
        );
        assert!(!parse(&mut rt, parser));
        let _ = kinds(&mut rt);
        let error = obj(send(&mut rt, "NSXMLParser", "parserError", parser, &[]));
        assert_eq!(int(send(&mut rt, "NSError", "code", error, &[])), 28);

        // Initializers: nil/wrong type raise, unloadable
        // URL is nil, stream reads, plain init has no
        // source, re-init replaces.
        let parser = rt.alloc_default("NSXMLParser").unwrap();
        let e = rt
            .send_message("NSXMLParser", "initWithData:", parser, &[FoundationValue::Null])
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        let not_data = rt.nsstring("nope");
        let e = rt
            .send_message("NSXMLParser", "initWithData:", parser, &[FoundationValue::Object(not_data)])
            .unwrap_err();
        assert_eq!(domain(&e), "NSInvalidArgumentException");
        let url_text = rt.nsstring("file:///no/such/file.xml");
        let url = obj(send_class(&mut rt, "NSURL", "URLWithString:", &[FoundationValue::Object(url_text)]));
        assert!(matches!(
            send(&mut rt, "NSXMLParser", "initWithContentsOfURL:", parser, &[FoundationValue::Object(url)]),
            FoundationValue::Null
        ));
        let stream_data = rt.make_data(b"<root>s</root>".to_vec());
        let stream = obj(send_class(&mut rt, "NSInputStream", "inputStreamWithData:", &[FoundationValue::Object(stream_data)]));
        let parser = obj(send(&mut rt, "NSXMLParser", "initWithStream:", parser, &[FoundationValue::Object(stream)]));
        assert!(parse(&mut rt, parser));
        let _ = kinds(&mut rt);
        let plain = rt.alloc_default("NSXMLParser").unwrap();
        let plain = obj(send(&mut rt, "NSXMLParser", "init", plain, &[]));
        assert!(!parse(&mut rt, plain));
        let _ = kinds(&mut rt);
        let data = rt.make_data(b"<new/>".to_vec());
        let plain = obj(send(&mut rt, "NSXMLParser", "initWithData:", plain, &[FoundationValue::Object(data)]));
        assert!(parse(&mut rt, plain));
        let _ = kinds(&mut rt);
        // Line and column after a multi-line document.
        let parser = make(&mut rt, "<root>\n<a/>\n</root>");
        assert!(parse(&mut rt, parser));
        let events = rt.take_pending_xml_events();
        assert!(events.iter().any(|e| matches!(
            &e.kind,
            Kind::StartElement { name, .. } if name == "a"
        ) && e.line == 2));
        assert_eq!(int(send(&mut rt, "NSXMLParser", "lineNumber", parser, &[])), 3);
    }

    #[test]
    fn wave1_defaults_measurements_xml_network() {
        let mut rt = FoundationRuntime::new();
        let defaults = obj(send_class(&mut rt, "NSUserDefaults", "standardUserDefaults", &[]));
        let key = rt.nsstring("wave1-count");
        let _ = send(&mut rt, "NSUserDefaults", "setInteger:forKey:", defaults, &[FoundationValue::Int(7), FoundationValue::Object(key)]);
        assert_eq!(int(send(&mut rt, "NSUserDefaults", "integerForKey:", defaults, &[FoundationValue::Object(key)])), 7);
        let _ = send(&mut rt, "NSUserDefaults", "removeObjectForKey:", defaults, &[FoundationValue::Object(key)]);
        assert_eq!(int(send(&mut rt, "NSUserDefaults", "integerForKey:", defaults, &[FoundationValue::Object(key)])), 0);
        let meters = obj(send_class(&mut rt, "NSUnitLength", "meters", &[]));
        let kilometers = obj(send_class(&mut rt, "NSUnitLength", "kilometers", &[]));
        let measurement = rt.alloc_default("NSMeasurement").unwrap();
        let measurement = obj(send(
            &mut rt,
            "NSMeasurement",
            "initWithValue:unit:",
            measurement,
            &[FoundationValue::Double(1500.0), FoundationValue::Object(meters)],
        ));
        let converted = obj(send(&mut rt, "NSMeasurement", "measurementByConvertingToUnit:", measurement, &[FoundationValue::Object(kilometers)]));
        match send(&mut rt, "NSMeasurement", "doubleValue", converted, &[]) {
            FoundationValue::Double(v) => assert!((v - 1.5).abs() < 1e-9),
            other => panic!("expected double, got {other:?}"),
        }
        let xml_data = rt.make_data(b"<root a=\"1\"><child>text</child></root>".to_vec());
        let parser = rt.alloc_default("NSXMLParser").unwrap();
        let parser = obj(send(&mut rt, "NSXMLParser", "initWithData:", parser, &[FoundationValue::Object(xml_data)]));
        let parsed = send(&mut rt, "NSXMLParser", "parse", parser, &[]);
        assert!(matches!(parsed, FoundationValue::Bool(true)));
        let events = rt.take_pending_xml_events();
        assert!(events.iter().any(|e| matches!(
            &e.kind,
            crate::wave1::XmlEventKind::StartElement { name, attributes, .. }
                if name == "root" && attributes.iter().any(|(k, v)| k == "a" && v == "1")
        )));
        let session = obj(send_class(&mut rt, "NSURLSession", "sharedSession", &[]));
        let url_text = rt.nsstring("https://example.com/");
        let url = obj(send_class(&mut rt, "NSURL", "URLWithString:", &[FoundationValue::Object(url_text)]));
        let task = obj(send(&mut rt, "NSURLSession", "dataTaskWithURL:", session, &[FoundationValue::Object(url)]));
        assert_eq!(int(send(&mut rt, "NSURLSessionTask", "state", task, &[])), 1);
        let _ = send(&mut rt, "NSURLSessionTask", "resume", task, &[]);
        assert_eq!(int(send(&mut rt, "NSURLSessionTask", "state", task, &[])), 0);
        let info = rt.task_request_info(task).unwrap();
        assert_eq!(info.url, "https://example.com/");
        assert_eq!(info.method, "GET");
    }

    #[test]
    fn wave1_iso8601_formatter_semantics() {
        let mut rt = FoundationRuntime::new();
        // 2023-11-14 22:13:20 UTC.
        let epoch = 1_700_000_000.0;
        let date = rt.nsdate(epoch);
        let fmt = rt.alloc_default("NSISO8601DateFormatter").unwrap();
        let string_from = |rt: &mut FoundationRuntime, fmt: ObjectId, date: ObjectId| {
            let id = obj(send(rt, "NSISO8601DateFormatter", "stringFromDate:", fmt, &[FoundationValue::Object(date)]));
            text(rt, id)
        };
        let parse = |rt: &mut FoundationRuntime, fmt: ObjectId, s: &str| {
            let text_id = rt.nsstring(s);
            send(rt, "NSISO8601DateFormatter", "dateFromString:", fmt, &[FoundationValue::Object(text_id)])
        };
        let zone = |rt: &mut FoundationRuntime, name: &str| {
            let name_id = rt.nsstring(name);
            obj(send_class(rt, "NSTimeZone", "timeZoneWithName:", &[FoundationValue::Object(name_id)]))
        };
        // Defaults: withInternetDateTime options, GMT zone.
        assert_eq!(int(send(&mut rt, "NSISO8601DateFormatter", "formatOptions", fmt, &[])), 955);
        let tz = obj(send(&mut rt, "NSISO8601DateFormatter", "timeZone", fmt, &[]));
        let tz_name = obj(send(&mut rt, "NSTimeZone", "name", tz, &[]));
        assert_eq!(text(&rt, tz_name), "UTC");
        assert_eq!(string_from(&mut rt, fmt, date), "2023-11-14T22:13:20Z");
        // A set zone shifts wall time and prints its offset.
        let kolkata = zone(&mut rt, "Asia/Kolkata");
        let _ = send(&mut rt, "NSISO8601DateFormatter", "setTimeZone:", fmt, &[FoundationValue::Object(kolkata)]);
        assert_eq!(string_from(&mut rt, fmt, date), "2023-11-15T03:43:20+05:30");
        let berlin = zone(&mut rt, "Europe/Berlin");
        let _ = send(&mut rt, "NSISO8601DateFormatter", "setTimeZone:", fmt, &[FoundationValue::Object(berlin)]);
        assert_eq!(string_from(&mut rt, fmt, date), "2023-11-14T23:13:20+01:00");
        let new_york = zone(&mut rt, "America/New_York");
        let _ = send(&mut rt, "NSISO8601DateFormatter", "setTimeZone:", fmt, &[FoundationValue::Object(new_york)]);
        assert_eq!(string_from(&mut rt, fmt, date), "2023-11-14T17:13:20-05:00");
        // Nil zone resets to GMT; nil date/string answer nil.
        let _ = send(&mut rt, "NSISO8601DateFormatter", "setTimeZone:", fmt, &[FoundationValue::Null]);
        assert_eq!(string_from(&mut rt, fmt, date), "2023-11-14T22:13:20Z");
        assert_eq!(send(&mut rt, "NSISO8601DateFormatter", "stringFromDate:", fmt, &[FoundationValue::Null]), FoundationValue::Null);
        assert_eq!(send(&mut rt, "NSISO8601DateFormatter", "dateFromString:", fmt, &[FoundationValue::Null]), FoundationValue::Null);
        // Option shapes: full date, basic, space, empty,
        // fractional rounding, week form.
        let set_options = |rt: &mut FoundationRuntime, fmt: ObjectId, options: i64| {
            let _ = send(rt, "NSISO8601DateFormatter", "setFormatOptions:", fmt, &[FoundationValue::Int(options)]);
        };
        set_options(&mut rt, fmt, 139);
        assert_eq!(string_from(&mut rt, fmt, date), "2023-11-14");
        set_options(&mut rt, fmt, 955 | 64);
        assert_eq!(string_from(&mut rt, fmt, date), "2023-11-14 22:13:20Z");
        set_options(&mut rt, fmt, 0);
        assert_eq!(string_from(&mut rt, fmt, date), "");
        set_options(&mut rt, fmt, 4);
        assert_eq!(string_from(&mut rt, fmt, date), "2023-W46-2");
        set_options(&mut rt, fmt, 955 | 1024);
        let fractional = rt.nsdate(epoch + 0.1234);
        assert_eq!(string_from(&mut rt, fmt, fractional), "2023-11-14T22:13:20.123Z");
        let rounded = rt.nsdate(epoch + 0.9999);
        assert_eq!(string_from(&mut rt, fmt, rounded), "2023-11-14T22:13:21.000Z");
        // Basic form in Kolkata: no separators anywhere.
        let kolkata = zone(&mut rt, "Asia/Kolkata");
        let _ = send(&mut rt, "NSISO8601DateFormatter", "setTimeZone:", fmt, &[FoundationValue::Object(kolkata)]);
        set_options(&mut rt, fmt, 1 | 2 | 8 | 16 | 32);
        assert_eq!(string_from(&mut rt, fmt, date), "20231115T034320+0530");
        // Class one-shot answers a string, not a stub object.
        let kolkata = zone(&mut rt, "Asia/Kolkata");
        let one_shot = send_class(&mut rt, "NSISO8601DateFormatter", "stringFromDate:timeZone:formatOptions:", &[FoundationValue::Object(date), FoundationValue::Object(kolkata), FoundationValue::Int(955)]);
        assert_eq!(text(&rt, obj(one_shot)), "2023-11-15T03:43:20+05:30");
        let one_shot_gmt = send_class(&mut rt, "NSISO8601DateFormatter", "stringFromDate:timeZone:formatOptions:", &[FoundationValue::Object(date), FoundationValue::Null, FoundationValue::Int(139)]);
        assert_eq!(text(&rt, obj(one_shot_gmt)), "2023-11-14");
        // Copy is distinct and independent.
        let copy = rt.copy_object(fmt, false).unwrap();
        assert_ne!(copy, fmt);
        set_options(&mut rt, copy, 139);
        assert_eq!(int(send(&mut rt, "NSISO8601DateFormatter", "formatOptions", fmt, &[])), 1 | 2 | 8 | 16 | 32);
        // Strict parse shapes against formatOptions.
        let fresh = rt.alloc_default("NSISO8601DateFormatter").unwrap();
        let parsed = obj(parse(&mut rt, fresh, "2023-11-14T22:13:20Z"));
        assert_eq!(rt.nsdate_interval(parsed).unwrap(), epoch);
        let parsed = obj(parse(&mut rt, fresh, "2023-11-15T03:43:20+05:30"));
        assert_eq!(rt.nsdate_interval(parsed).unwrap(), epoch);
        let parsed = obj(parse(&mut rt, fresh, "2023-11-15T03:43:20+0530"));
        assert_eq!(rt.nsdate_interval(parsed).unwrap(), epoch);
        // Fractional needs the option; date-only needs no
        // withTime; garbage is nil.
        assert_eq!(parse(&mut rt, fresh, "2023-11-14T22:13:20.123Z"), FoundationValue::Null);
        assert_eq!(parse(&mut rt, fresh, "2023-11-14"), FoundationValue::Null);
        assert_eq!(parse(&mut rt, fresh, "not a date"), FoundationValue::Null);
        set_options(&mut rt, fresh, 955 | 1024);
        let parsed = obj(parse(&mut rt, fresh, "2023-11-14T22:13:20.123Z"));
        assert!((rt.nsdate_interval(parsed).unwrap() - (epoch + 0.123)).abs() < 0.001);
        // Full-date formatter parses date-only at zone
        // midnight and rejects a full date-time.
        set_options(&mut rt, fresh, 139);
        let parsed = obj(parse(&mut rt, fresh, "2023-11-14"));
        assert_eq!(rt.nsdate_interval(parsed).unwrap(), 1_699_920_000.0);
        assert_eq!(parse(&mut rt, fresh, "2023-11-14T22:13:20Z"), FoundationValue::Null);
        let kolkata = zone(&mut rt, "Asia/Kolkata");
        let _ = send(&mut rt, "NSISO8601DateFormatter", "setTimeZone:", fresh, &[FoundationValue::Object(kolkata)]);
        let parsed = obj(parse(&mut rt, fresh, "2023-11-14"));
        assert_eq!(rt.nsdate_interval(parsed).unwrap(), 1_699_920_000.0 - 19_800.0);
        // Zone-less reads as wall time in the formatter zone;
        // a zone suffix is rejected without withTimeZone.
        set_options(&mut rt, fresh, 955 & !32);
        let parsed = obj(parse(&mut rt, fresh, "2023-11-15T03:43:20"));
        assert_eq!(rt.nsdate_interval(parsed).unwrap(), epoch);
        assert_eq!(parse(&mut rt, fresh, "2023-11-14T22:13:20Z"), FoundationValue::Null);
    }

    #[test]
    fn wave1_scanner_charset_semantics() {
        let mut rt = FoundationRuntime::new();
        let make_scanner = |rt: &mut FoundationRuntime, s: &str| {
            let text = rt.nsstring(s);
            obj(send_class(rt, "NSScanner", "scannerWithString:", &[FoundationValue::Object(text)]))
        };
        let scan_int = |rt: &mut FoundationRuntime, scanner: ObjectId, selector: &str| {
            send(rt, "NSScanner", selector, scanner, &[FoundationValue::GuestAddr(0)])
        };
        let location = |rt: &mut FoundationRuntime, scanner: ObjectId| {
            int(send(rt, "NSScanner", "scanLocation", scanner, &[]))
        };
        // Overflow clamps and consumes excess digits.
        let scanner = make_scanner(&mut rt, "99999999999999999999 -99999999999999999999");
        assert_eq!(int(scan_int(&mut rt, scanner, "scanInt:")), i32::MAX as i64);
        assert_eq!(location(&mut rt, scanner), 20);
        assert_eq!(int(scan_int(&mut rt, scanner, "scanLongLong:")), i64::MIN);
        let scanner = make_scanner(&mut rt, "18446744073709551615 18446744073709551616");
        assert_eq!(int(scan_int(&mut rt, scanner, "scanUnsignedLongLong:")), -1);
        assert_eq!(int(scan_int(&mut rt, scanner, "scanUnsignedLongLong:")), -1);
        let scanner = make_scanner(&mut rt, "0xFFFFFFFF 0xFFFFFFFFFFFFFFFFF");
        assert_eq!(int(scan_int(&mut rt, scanner, "scanHexInt:")), i32::MAX as i64);
        assert_eq!(int(scan_int(&mut rt, scanner, "scanHexLongLong:")), -1);
        // Hex float needs 0x and honours the p exponent.
        let scanner = make_scanner(&mut rt, "0x1.8p1 1.8");
        match send(&mut rt, "NSScanner", "scanHexDouble:", scanner, &[FoundationValue::GuestAddr(0)]) {
            FoundationValue::Double(v) => assert_eq!(v, 3.0),
            other => panic!("expected double, got {other:?}"),
        }
        assert_eq!(
            send(&mut rt, "NSScanner", "scanHexDouble:", scanner, &[FoundationValue::GuestAddr(0)]),
            FoundationValue::Null
        );
        // Double overflow is infinity, underflow zero.
        let scanner = make_scanner(&mut rt, "1e999 -1e999 1e-999");
        for want in [f64::INFINITY, f64::NEG_INFINITY, 0.0] {
            match send(&mut rt, "NSScanner", "scanDouble:", scanner, &[FoundationValue::GuestAddr(0)]) {
                FoundationValue::Double(v) => assert_eq!(v, want),
                other => panic!("expected double, got {other:?}"),
            }
        }
        // Nil skip set skips nothing; default skips the full
        // whitespace-and-newline set including vertical tab.
        let scanner = make_scanner(&mut rt, "\u{b}\u{c}42");
        assert_eq!(int(scan_int(&mut rt, scanner, "scanInt:")), 42);
        let scanner = make_scanner(&mut rt, " 42");
        let _ = send(&mut rt, "NSScanner", "setCharactersToBeSkipped:", scanner, &[FoundationValue::Null]);
        assert_eq!(send(&mut rt, "NSScanner", "charactersToBeSkipped", scanner, &[]), FoundationValue::Null);
        assert_eq!(scan_int(&mut rt, scanner, "scanInt:"), FoundationValue::Null);
        assert_eq!(location(&mut rt, scanner), 0);
        // Case-insensitive scanString returns the actual
        // substring; scanLocation counts UTF-16 units.
        let scanner = make_scanner(&mut rt, "caf\u{e9} HELLO \u{1F600}7");
        let needle = rt.nsstring("caf\u{e9}");
        let taken = obj(send(&mut rt, "NSScanner", "scanString:intoString:", scanner, &[FoundationValue::Object(needle), FoundationValue::GuestAddr(0)]));
        assert_eq!(text(&rt, taken), "caf\u{e9}");
        assert_eq!(location(&mut rt, scanner), 4);
        let needle = rt.nsstring("hello");
        let taken = obj(send(&mut rt, "NSScanner", "scanString:intoString:", scanner, &[FoundationValue::Object(needle), FoundationValue::GuestAddr(0)]));
        assert_eq!(text(&rt, taken), "HELLO");
        let digits = obj(send_class(&mut rt, "NSCharacterSet", "decimalDigitCharacterSet", &[]));
        let taken = obj(send(&mut rt, "NSScanner", "scanUpToCharactersFromSet:intoString:", scanner, &[FoundationValue::Object(digits), FoundationValue::GuestAddr(0)]));
        assert_eq!(text(&rt, taken), "\u{1F600}");
        assert_eq!(location(&mut rt, scanner), 13);
        assert_eq!(int(scan_int(&mut rt, scanner, "scanInt:")), 7);
        assert!(matches!(send(&mut rt, "NSScanner", "isAtEnd", scanner, &[]), FoundationValue::Bool(true)));
        // Locale decimal separator.
        let scanner = make_scanner(&mut rt, "1,5 2.5");
        let locale_id = rt.nsstring("de_DE");
        let locale = obj(send_class(&mut rt, "NSLocale", "localeWithLocaleIdentifier:", &[FoundationValue::Object(locale_id)]));
        let separator = obj(send(&mut rt, "NSLocale", "decimalSeparator", locale, &[]));
        assert_eq!(text(&rt, separator), ",");
        let _ = send(&mut rt, "NSScanner", "setLocale:", scanner, &[FoundationValue::Object(locale)]);
        match send(&mut rt, "NSScanner", "scanDouble:", scanner, &[FoundationValue::GuestAddr(0)]) {
            FoundationValue::Double(v) => assert_eq!(v, 1.5),
            other => panic!("expected double, got {other:?}"),
        }
        match send(&mut rt, "NSScanner", "scanDouble:", scanner, &[FoundationValue::GuestAddr(0)]) {
            FoundationValue::Double(v) => assert_eq!(v, 2.0),
            other => panic!("expected double, got {other:?}"),
        }
        // Character sets: predefined membership, inverted,
        // mutable union/intersection, bitmap round-trip with
        // a plane-1 member.
        let member = |rt: &mut FoundationRuntime, set: ObjectId, selector: &str, ch: i64| {
            matches!(send(rt, "NSCharacterSet", selector, set, &[FoundationValue::Int(ch)]), FoundationValue::Bool(true))
        };
        let letters = obj(send_class(&mut rt, "NSCharacterSet", "letterCharacterSet", &[]));
        assert!(member(&mut rt, letters, "characterIsMember:", 'a' as i64));
        assert!(!member(&mut rt, letters, "characterIsMember:", '5' as i64));
        let alphanumeric = obj(send_class(&mut rt, "NSCharacterSet", "alphanumericCharacterSet", &[]));
        assert!(member(&mut rt, alphanumeric, "characterIsMember:", 0x301));
        assert!(!member(&mut rt, letters, "characterIsMember:", 0x301));
        let inverted = obj(send(&mut rt, "NSCharacterSet", "invertedSet", letters, &[]));
        assert!(member(&mut rt, inverted, "characterIsMember:", '5' as i64));
        assert!(!member(&mut rt, inverted, "characterIsMember:", 'a' as i64));
        let abc_text = rt.nsstring("abc");
        let mutable = obj(send_class(&mut rt, "NSMutableCharacterSet", "characterSetWithCharactersInString:", &[FoundationValue::Object(abc_text)]));
        let bcd_text = rt.nsstring("bcd");
        let other = obj(send_class(&mut rt, "NSCharacterSet", "characterSetWithCharactersInString:", &[FoundationValue::Object(bcd_text)]));
        let _ = send(&mut rt, "NSMutableCharacterSet", "formIntersectionWithCharacterSet:", mutable, &[FoundationValue::Object(other)]);
        assert!(member(&mut rt, mutable, "characterIsMember:", 'b' as i64));
        assert!(!member(&mut rt, mutable, "characterIsMember:", 'a' as i64));
        let _ = send(&mut rt, "NSMutableCharacterSet", "formUnionWithCharacterSet:", mutable, &[FoundationValue::Object(other)]);
        assert!(member(&mut rt, mutable, "characterIsMember:", 'd' as i64));
        let emoji_set = obj(send_class(&mut rt, "NSCharacterSet", "characterSetWithRange:", &[FoundationValue::Range { location: 0x1F600, length: 1 }]));
        assert!(member(&mut rt, emoji_set, "longCharacterIsMember:", 0x1F600));
        assert!(matches!(send(&mut rt, "NSCharacterSet", "hasMemberInPlane:", emoji_set, &[FoundationValue::Int(1)]), FoundationValue::Bool(true)));
        let bitmap = obj(send(&mut rt, "NSCharacterSet", "bitmapRepresentation", emoji_set, &[]));
        let bytes = rt.nsdata_bytes(bitmap).unwrap();
        assert_eq!(bytes.len(), 8192 + 1 + 8192);
        assert_eq!(bytes[8192], 1);
        let restored = obj(send_class(&mut rt, "NSCharacterSet", "characterSetWithBitmapRepresentation:", &[FoundationValue::Object(bitmap)]));
        assert!(member(&mut rt, restored, "longCharacterIsMember:", 0x1F600));
        assert!(!member(&mut rt, restored, "longCharacterIsMember:", 0x1F601));
        let query = obj(send_class(&mut rt, "NSCharacterSet", "URLQueryAllowedCharacterSet", &[]));
        assert!(member(&mut rt, query, "characterIsMember:", '?' as i64));
        assert!(!member(&mut rt, query, "characterIsMember:", ' ' as i64));
        let abc_str = rt.nsstring("abc");
        let abc_a = obj(send_class(&mut rt, "NSCharacterSet", "characterSetWithCharactersInString:", &[FoundationValue::Object(abc_str)]));
        let cba_str = rt.nsstring("cba");
        let abc_b = obj(send_class(&mut rt, "NSCharacterSet", "characterSetWithCharactersInString:", &[FoundationValue::Object(cba_str)]));
        assert_eq!(rt.object_hash(abc_a), rt.object_hash(abc_b));
        let missing_path = rt.nsstring("/tmp/gate-scanner-missing.bitmap");
        assert_eq!(
            send_class(&mut rt, "NSCharacterSet", "characterSetWithContentsOfFile:", &[FoundationValue::Object(missing_path)]),
            FoundationValue::Null
        );
        // Widen47: URL allowed sets never contain % (it must
        // itself be percent-encoded); path/query differ on
        // ? and /; host keeps [] for IP literals.
        assert!(!member(&mut rt, query, "characterIsMember:", '%' as i64));
        let path_set = obj(send_class(&mut rt, "NSCharacterSet", "URLPathAllowedCharacterSet", &[]));
        assert!(member(&mut rt, path_set, "characterIsMember:", '/' as i64));
        assert!(!member(&mut rt, path_set, "characterIsMember:", '?' as i64));
        assert!(!member(&mut rt, path_set, "characterIsMember:", '%' as i64));
        let host_set = obj(send_class(&mut rt, "NSCharacterSet", "URLHostAllowedCharacterSet", &[]));
        assert!(member(&mut rt, host_set, "characterIsMember:", '[' as i64));
        assert!(!member(&mut rt, host_set, "characterIsMember:", '/' as i64));
        assert!(!member(&mut rt, host_set, "characterIsMember:", '%' as i64));
        let user_set = obj(send_class(&mut rt, "NSCharacterSet", "URLUserAllowedCharacterSet", &[]));
        assert!(!member(&mut rt, user_set, "characterIsMember:", '@' as i64));
        assert!(!member(&mut rt, user_set, "characterIsMember:", '%' as i64));
        // Immutable copy is self; mutableCopy is distinct and
        // mutable; copying a mutable set is distinct.
        assert_eq!(rt.copy_object(abc_a, false).unwrap(), abc_a);
        let abc_mutable = rt.copy_object(abc_a, true).unwrap();
        assert_ne!(abc_mutable, abc_a);
        let d_text = rt.nsstring("d");
        let _ = send(&mut rt, "NSMutableCharacterSet", "addCharactersInString:", abc_mutable, &[FoundationValue::Object(d_text)]);
        assert!(member(&mut rt, abc_mutable, "characterIsMember:", 'd' as i64));
        assert!(!member(&mut rt, abc_a, "characterIsMember:", 'd' as i64));
        assert_ne!(rt.copy_object(abc_mutable, false).unwrap(), abc_mutable);
        // Nil arguments raise invalid-argument, never a
        // silent empty set.
        assert!(rt.send_class_message("NSCharacterSet", "characterSetWithCharactersInString:", &[FoundationValue::Null]).is_err());
        assert!(rt.send_message("NSCharacterSet", "isSupersetOfSet:", abc_a, &[FoundationValue::Null]).is_err());
        assert!(rt.send_message("NSMutableCharacterSet", "formUnionWithCharacterSet:", abc_mutable, &[FoundationValue::Null]).is_err());
        assert!(rt.send_message("NSMutableCharacterSet", "addCharactersInString:", abc_mutable, &[FoundationValue::Null]).is_err());
        // initWithContentsOfFile: missing file is nil, like
        // the class factory.
        let allocd = rt.alloc_default("NSCharacterSet").unwrap();
        assert_eq!(
            send(&mut rt, "NSCharacterSet", "initWithContentsOfFile:", allocd, &[FoundationValue::Object(missing_path)]),
            FoundationValue::Null
        );
        // Empty set: superset of empty only; inverted is all.
        let empty = rt.alloc_default("NSCharacterSet").unwrap();
        assert!(matches!(send(&mut rt, "NSCharacterSet", "isSupersetOfSet:", abc_a, &[FoundationValue::Object(empty)]), FoundationValue::Bool(true)));
        assert!(matches!(send(&mut rt, "NSCharacterSet", "isSupersetOfSet:", empty, &[FoundationValue::Object(abc_a)]), FoundationValue::Bool(false)));
        // Swift-bridged aliases answer the real sets, not
        // batch stubs.
        let swift_letters = obj(send_class(&mut rt, "NSCharacterSet", "letters", &[]));
        assert!(member(&mut rt, swift_letters, "characterIsMember:", 'a' as i64));
        let swift_query = obj(send_class(&mut rt, "NSCharacterSet", "urlQueryAllowed", &[]));
        assert!(!member(&mut rt, swift_query, "characterIsMember:", '%' as i64));
        let swift_inverted = obj(send(&mut rt, "NSCharacterSet", "inverted", abc_a, &[]));
        assert!(member(&mut rt, swift_inverted, "characterIsMember:", 'd' as i64));
        assert!(matches!(send(&mut rt, "NSCharacterSet", "isSupersetOf:", abc_a, &[FoundationValue::Object(empty)]), FoundationValue::Bool(true)));
        let all = obj(send(&mut rt, "NSCharacterSet", "invertedSet", empty, &[]));
        assert!(member(&mut rt, all, "longCharacterIsMember:", 0x10FFFF));
        assert!(!member(&mut rt, all, "longCharacterIsMember:", 0x110000));
    }

    #[test]
    fn wave1_scanner_value_uuid_progress() {
        let mut rt = FoundationRuntime::new();
        let scan_text = rt.nsstring("  42 rest");
        let scanner = obj(send_class(&mut rt, "NSScanner", "scannerWithString:", &[FoundationValue::Object(scan_text)]));
        let scanned = send(&mut rt, "NSScanner", "scanInt:", scanner, &[FoundationValue::GuestAddr(0)]);
        assert_eq!(int(scanned), 42);
        let value = obj(send_class(
            &mut rt,
            "NSValue",
            "valueWithRange:",
            &[FoundationValue::Range { location: 3, length: 5 }],
        ));
        let range = send(&mut rt, "NSValue", "rangeValue", value, &[]);
        assert!(matches!(range, FoundationValue::Range { location: 3, length: 5 }));
        let uuid = obj(send_class(&mut rt, "NSUUID", "UUID", &[]));
        let uuid_text_id = obj(send(&mut rt, "NSUUID", "UUIDString", uuid, &[]));
        let uuid_text = text(&rt, uuid_text_id);
        assert_eq!(uuid_text.len(), 36);
        let restored = rt.alloc_default("NSUUID").unwrap();
        let uuid_arg = rt.nsstring(&uuid_text);
        let restored = obj(send(&mut rt, "NSUUID", "initWithUUIDString:", restored, &[FoundationValue::Object(uuid_arg)]));
        let restored_text_id = obj(send(&mut rt, "NSUUID", "UUIDString", restored, &[]));
        assert_eq!(text(&rt, restored_text_id), uuid_text);
        let progress = obj(send_class(&mut rt, "NSProgress", "progressWithTotalUnitCount:", &[FoundationValue::Int(10)]));
        let _ = send(&mut rt, "NSProgress", "setCompletedUnitCount:", progress, &[FoundationValue::Int(5)]);
        match send(&mut rt, "NSProgress", "fractionCompleted", progress, &[]) {
            FoundationValue::Double(v) => assert!((v - 0.5).abs() < 1e-9),
            other => panic!("expected double, got {other:?}"),
        }
    }

    /// Selectors implemented by the bridge (guest-memory and
    /// block selectors) rather than Foundation dispatch.
    const BRIDGE_ONLY_SELECTORS: &[&str] = &[
        // NSObject basics (bridge basics()).
        "class", "superclass", "alloc", "new", "init", "dealloc", "retain", "release",
        "autorelease", "retainCount", "copy", "mutableCopy", "description", "hash", "isEqual:",
        "respondsToSelector:", "isKindOfClass:", "isMemberOfClass:", "conformsToProtocol:",
        "isProxy", "zone", "performSelector:", "performSelector:withObject:",
        "performSelector:withObject:withObject:",
        // NSString guest-memory selectors.
        "initWithCharacters:length:", "stringWithCharacters:length:", "initWithUTF8String:",
        "stringWithUTF8String:", "initWithCString:encoding:", "stringWithCString:encoding:",
        "initWithBytes:length:encoding:", "getCharacters:range:", "getCharacters:",
        "getCString:maxLength:encoding:",
        "getBytes:maxLength:usedLength:encoding:options:range:remainingRange:",
        "fileSystemRepresentation", "getFileSystemRepresentation:maxLength:",
        "availableStringEncodings", "getLineStart:end:contentsEnd:forRange:",
        "getParagraphStart:end:contentsEnd:forRange:",
        "completePathIntoString:caseSensitive:matchesIntoArray:filterTypes:",
        // NSData guest-memory selectors.
        "initWithBytes:length:", "dataWithBytes:length:", "initWithBytesNoCopy:length:",
        "dataWithBytesNoCopy:length:", "initWithBytesNoCopy:length:freeWhenDone:",
        "dataWithBytesNoCopy:length:freeWhenDone:", "bytes", "getBytes:length:", "getBytes:range:",
        // Value extraction.
        "getValue:", "getUUIDBytes:", "getIndexes:maxCount:inIndexRange:",
        "getObjects:range:", "getObjects:",
        // Invocation argument memory.
        "setArgument:atIndex:", "getArgument:atIndex:", "getReturnValue:", "setReturnValue:",
        // Stream buffers.
        "read:maxLength:", "write:maxLength:", "getBuffer:length:",
        // Fast enumeration.
        "countByEnumeratingWithState:objects:count:",
        // Block selectors (bridge invokes guest blocks).
        "enumerateObjectsUsingBlock:", "enumerateObjectsWithOptions:usingBlock:",
        "enumerateKeysAndObjectsUsingBlock:", "enumerateKeysAndObjectsWithOptions:usingBlock:",
        "indexOfObjectPassingTest:", "indexOfObjectWithOptions:passingTest:",
        "indexesOfObjectsPassingTest:", "indexesOfObjectsWithOptions:passingTest:",
        "sortedArrayUsingComparator:", "sortedArrayWithOptions:usingComparator:",
        "sortUsingComparator:", "sortWithOptions:usingComparator:",
        "sortedArrayUsingFunction:context:", "sortUsingFunction:context:",
        "keysSortedByValueUsingComparator:", "keysSortedByValueWithOptions:usingComparator:",
        "enumerateIndexesUsingBlock:", "enumerateIndexesInRange:options:usingBlock:",
        "enumerateLinesUsingBlock:", "enumerateSubstringsInRange:options:usingBlock:",
        "enumerateAttributesInRange:options:usingBlock:",
        "enumerateAttribute:inRange:options:usingBlock:", "enumerateByteRangesUsingBlock:",
        "enumerateTagsInRange:scheme:options:usingBlock:",
        "enumerateMatchesInString:options:range:usingBlock:",
        // Wave 1 bridge additions: guest-memory constructors
        // and extraction, block searches and sorts.
        "cStringUsingEncoding:", "initWithBytesNoCopy:length:encoding:freeWhenDone:",
        "initWithCharactersNoCopy:length:freeWhenDone:", "initWithCString:",
        "stringWithCString:", "mutableBytes", "getValue:size:",
        "getObjects:andKeys:", "getObjects:andKeys:count:", "getIndexes:range:",
        "indexOfObject:inSortedRange:options:usingComparator:",
        "sortedArrayUsingFunction:context:hint:",
        "enumerateObjectsAtIndexes:options:usingBlock:",
        "keysOfEntriesPassingTest:", "keysOfEntriesWithOptions:passingTest:",
        "objectsPassingTest:", "objectsWithOptions:passingTest:",
        "sortRange:options:usingComparator:",
        "enumerateIndexesWithOptions:usingBlock:", "enumerateRangesUsingBlock:",
        "enumerateRangesWithOptions:usingBlock:", "indexPassingTest:",
        "indexesPassingTest:", "indexWithOptions:passingTest:",
        "indexesWithOptions:passingTest:", "indexInRange:options:passingTest:",
        "indexesInRange:options:passingTest:",
    ];

    fn parse_dummy_type(chars: &[char], pos: &mut usize) -> String {
        while *pos < chars.len() && "rnNoORV".contains(chars[*pos]) {
            *pos += 1;
        }
        if *pos >= chars.len() {
            return String::new();
        }
        let start = *pos;
        match chars[*pos] {
            '{' | '(' | '[' => {
                let open = chars[*pos];
                let close = match open {
                    '{' => '}',
                    '(' => ')',
                    _ => ']',
                };
                let mut depth = 0i32;
                while *pos < chars.len() {
                    if chars[*pos] == open {
                        depth += 1;
                    } else if chars[*pos] == close {
                        depth -= 1;
                        if depth == 0 {
                            *pos += 1;
                            break;
                        }
                    }
                    *pos += 1;
                }
            }
            '^' => {
                *pos += 1;
                let _ = parse_dummy_type(chars, pos);
            }
            '@' => {
                *pos += 1;
                if *pos < chars.len() && chars[*pos] == '?' {
                    *pos += 1;
                } else if *pos < chars.len() && chars[*pos] == '"' {
                    *pos += 1;
                    while *pos < chars.len() && chars[*pos] != '"' {
                        *pos += 1;
                    }
                    *pos += 1;
                }
            }
            _ => {
                *pos += 1;
            }
        }
        while *pos < chars.len() && chars[*pos].is_ascii_digit() {
            *pos += 1;
        }
        chars[start..*pos].iter().collect()
    }

    fn dummy_args(rt: &mut FoundationRuntime, types: &str) -> Vec<FoundationValue> {
        let chars: Vec<char> = types.chars().collect();
        let mut pos = 0usize;
        let _ = parse_dummy_type(&chars, &mut pos); // return
        let _ = parse_dummy_type(&chars, &mut pos); // self
        let _ = parse_dummy_type(&chars, &mut pos); // _cmd
        let mut args = Vec::new();
        while pos < chars.len() {
            let enc = parse_dummy_type(&chars, &mut pos);
            if enc.is_empty() {
                break;
            }
            args.push(match enc.chars().next() {
                Some('@') if enc == "@?" => FoundationValue::GuestAddr(0),
                Some('@') => FoundationValue::Object(rt.nsnull()),
                Some('#') => FoundationValue::Object(rt.external_object(0, "NSObject")),
                Some(':') => FoundationValue::String("compare:".to_string()),
                Some('c' | 'B') => FoundationValue::Bool(false),
                Some('f' | 'd') => FoundationValue::Double(0.0),
                Some('*') => FoundationValue::Object(rt.nsstring("")),
                Some('^') => FoundationValue::GuestAddr(0),
                Some('{') => {
                    if enc.contains("NSRange") {
                        FoundationValue::Range {
                            location: 0,
                            length: 0,
                        }
                    } else if enc.contains("CGPoint") {
                        FoundationValue::Point(0.0, 0.0)
                    } else if enc.contains("CGSize") {
                        FoundationValue::Size(0.0, 0.0)
                    } else if enc.contains("CGRect") {
                        FoundationValue::Rect(0.0, 0.0, 0.0, 0.0)
                    } else if enc.contains("CGAffineTransform") {
                        FoundationValue::Transform([1.0, 0.0, 0.0, 1.0, 0.0, 0.0])
                    } else if enc.contains("UIEdgeInsets") {
                        FoundationValue::Insets(0.0, 0.0, 0.0, 0.0)
                    } else {
                        FoundationValue::StructBytes(vec![0u8; 64])
                    }
                }
                _ => FoundationValue::Int(0),
            });
        }
        args
    }

    #[test]
    fn wave1_declaration_honesty_audit() {
        let mut rt = FoundationRuntime::new();
        let root = std::env::temp_dir().join(format!("wave1-audit-{}", std::process::id()));
        rt.set_sandbox_root(root);
        let classes: Vec<(String, Vec<(String, String)>)> = rt
            .objc
            .classes
            .iter()
            .map(|c| {
                (
                    c.name.clone(),
                    c.methods
                        .iter()
                        .map(|m| (m.name.clone(), m.types.clone()))
                        .collect(),
                )
            })
            .collect();
        let mut unimplemented: Vec<String> = Vec::new();
        for (class, methods) in &classes {
            for (selector, types) in methods {
                let receiver = rt.alloc_default(class);
                if BRIDGE_ONLY_SELECTORS.contains(&selector.as_str()) {
                    continue;
                }
                let args = dummy_args(&mut rt, types);
                let instance_ok = match receiver {
                    Some(receiver) => !matches!(
                        rt.send_message(class, selector, receiver, &args),
                        Err(FoundationError::NoMethod { .. })
                            | Err(FoundationError::UnknownSelector(_))
                    ),
                    None => false,
                };
                let class_ok = !matches!(
                    rt.send_class_message(class, selector, &args),
                    Err(FoundationError::NoMethod { .. })
                        | Err(FoundationError::UnknownSelector(_))
                );
                if !instance_ok && !class_ok {
                    unimplemented.push(format!("{class} {selector}"));
                }
            }
        }
        assert!(
            unimplemented.is_empty(),
            "declared but unimplemented selectors:\n{}",
            unimplemented.join("\n")
        );
    }
    #[test]
    fn dictionary_key_index_large_mixed_keys() {
        let mut rt = FoundationRuntime::new();
        let dict = rt.nsmutable_dictionary();
        // 5000 entries: alternating string and number keys.
        // Number keys use fresh non-interned objects so the
        // value-equal probe below is a distinct object.
        for i in 0..2500i64 {
            let key = rt.nsstring(&format!("key-{i}"));
            let value = rt.nsnumber_int(i);
            rt.nsmutabledictionary_set_object_for_key(dict, value, key)
                .unwrap();
            let key = rt.alloc(FoundationObject::Number(NumberValue::Int(10_000 + i)));
            let value = rt.nsstring(&format!("value-{i}"));
            rt.nsmutabledictionary_set_object_for_key(dict, value, key)
                .unwrap();
        }
        assert_eq!(rt.nsdictionary_count(dict).unwrap(), 5000);
        assert!(rt.dict_indexes.contains_key(&dict));

        // Value-equal but distinct probe keys hit.
        for i in [0i64, 1, 1234, 2499] {
            let probe = rt.nsstring(&format!("key-{i}"));
            let found = rt
                .nsdictionary_object_for_key(dict, probe)
                .unwrap()
                .unwrap();
            assert_eq!(rt.nsnumber_int_value(found).unwrap(), i);
            let probe = rt.alloc(FoundationObject::Number(NumberValue::Int(10_000 + i)));
            let found = rt
                .nsdictionary_object_for_key(dict, probe)
                .unwrap()
                .unwrap();
            assert_eq!(
                rt.nsstring_value(found).unwrap(),
                format!("value-{i}")
            );
        }
        let missing = rt.nsstring("key-9999");
        assert_eq!(rt.nsdictionary_object_for_key(dict, missing).unwrap(), None);

        // Lookup is not a linear scan: a handful of equality
        // comparisons, not thousands.
        let probe = rt.nsstring("key-2499");
        OBJECTS_EQUAL_CALLS.with(|calls| calls.set(0));
        let found = rt.nsdictionary_object_for_key(dict, probe).unwrap();
        assert!(found.is_some());
        let comparisons = OBJECTS_EQUAL_CALLS.with(|calls| calls.get());
        assert!(
            comparisons <= 4,
            "lookup used {comparisons} equality comparisons"
        );
    }

    #[test]
    fn dictionary_replacement_keeps_count_order_and_key() {
        let mut rt = FoundationRuntime::new();
        let dict = rt.nsmutable_dictionary();
        let mut keys = Vec::new();
        for i in 0..100i64 {
            let key = rt.nsstring(&format!("k{i}"));
            keys.push(key);
            let value = rt.nsnumber_int(i);
            rt.nsmutabledictionary_set_object_for_key(dict, value, key)
                .unwrap();
        }
        // Replace through a value-equal distinct key object.
        let probe = rt.nsstring("k50");
        let replacement = rt.nsnumber_int(5555);
        rt.nsmutabledictionary_set_object_for_key(dict, replacement, probe)
            .unwrap();
        assert_eq!(rt.nsdictionary_count(dict).unwrap(), 100);
        let entries = rt.nsdictionary_entries(dict).unwrap();
        assert_eq!(entries[50].0, keys[50], "original key object kept");
        assert_eq!(entries[50].1, replacement);
        assert_eq!(entries[49].0, keys[49]);
        assert_eq!(entries[51].0, keys[51]);

        // Remove through a value-equal distinct key object.
        let probe = rt.nsstring("k50");
        rt.nsmutabledictionary_remove_object_for_key(dict, probe)
            .unwrap();
        assert_eq!(rt.nsdictionary_count(dict).unwrap(), 99);
        let probe = rt.nsstring("k50");
        assert_eq!(rt.nsdictionary_object_for_key(dict, probe).unwrap(), None);
        // Neighbours still resolve after the removal shift.
        for i in [0i64, 49, 51, 99] {
            let probe = rt.nsstring(&format!("k{i}"));
            let found = rt
                .nsdictionary_object_for_key(dict, probe)
                .unwrap()
                .unwrap();
            assert_eq!(rt.nsnumber_int_value(found).unwrap(), i);
        }
        // Removing a missing key is a no-op.
        let probe = rt.nsstring("k50");
        rt.nsmutabledictionary_remove_object_for_key(dict, probe)
            .unwrap();
        assert_eq!(rt.nsdictionary_count(dict).unwrap(), 99);
    }

    #[test]
    fn dictionary_key_index_value_key_types() {
        let mut rt = FoundationRuntime::new();
        let dict = rt.nsmutable_dictionary();
        // Pad past the index threshold with filler entries.
        for i in 0..64i64 {
            let key = rt.nsstring(&format!("filler-{i}"));
            let value = rt.nsnumber_int(i);
            rt.nsmutabledictionary_set_object_for_key(dict, value, key)
                .unwrap();
        }
        let one = rt.nsnumber_int(1);
        let set = |rt: &mut FoundationRuntime, key: ObjectId| {
            rt.nsmutabledictionary_set_object_for_key(dict, one, key)
                .unwrap();
        };
        // Int(1) stored; Double(1.0), Bool(true) and a
        // decimal 1 are the same key by numbers_equal, so
        // they replace rather than add.
        let count = rt.nsdictionary_count(dict).unwrap();
        let key = rt.alloc(FoundationObject::Number(NumberValue::Int(777)));
        set(&mut rt, key);
        let probe = rt.nsnumber_double(777.0);
        assert_eq!(
            rt.nsdictionary_object_for_key(dict, probe).unwrap(),
            Some(one)
        );
        let probe = rt.alloc(FoundationObject::DecimalNumber(
            crate::values::NSDecimalNumber::new(777, 0),
        ));
        assert_eq!(
            rt.nsdictionary_object_for_key(dict, probe).unwrap(),
            Some(one)
        );
        let key = rt.alloc(FoundationObject::Number(NumberValue::Int(1)));
        set(&mut rt, key);
        let probe = rt.nsnumber_bool(true);
        assert_eq!(
            rt.nsdictionary_object_for_key(dict, probe).unwrap(),
            Some(one)
        );
        let probe = rt.nsnumber_double(1.0);
        assert_eq!(
            rt.nsdictionary_object_for_key(dict, probe).unwrap(),
            Some(one)
        );
        assert_eq!(rt.nsdictionary_count(dict).unwrap(), count + 2);

        // Data, date, URL, UUID and null keys by value.
        let key = rt.nsdata(b"payload");
        set(&mut rt, key);
        let probe = rt.nsdata(b"payload");
        assert_eq!(
            rt.nsdictionary_object_for_key(dict, probe).unwrap(),
            Some(one)
        );
        let probe = rt.nsmutable_data(b"payload");
        assert_eq!(
            rt.nsdictionary_object_for_key(dict, probe).unwrap(),
            Some(one)
        );
        let key = rt.nsdate(1_700_000_000.0);
        set(&mut rt, key);
        let probe = rt.nsdate(1_700_000_000.0);
        assert_eq!(
            rt.nsdictionary_object_for_key(dict, probe).unwrap(),
            Some(one)
        );
        let key = rt.nsurl("https://example.com/path");
        set(&mut rt, key);
        let probe = rt.nsurl("https://example.com/path");
        assert_eq!(
            rt.nsdictionary_object_for_key(dict, probe).unwrap(),
            Some(one)
        );
        let key = rt.alloc(FoundationObject::Uuid(
            "123E4567-E89B-12D3-A456-426614174000".to_string(),
        ));
        set(&mut rt, key);
        let probe = rt.alloc(FoundationObject::Uuid(
            "123E4567-E89B-12D3-A456-426614174000".to_string(),
        ));
        assert_eq!(
            rt.nsdictionary_object_for_key(dict, probe).unwrap(),
            Some(one)
        );
        let key = rt.alloc(FoundationObject::Null);
        set(&mut rt, key);
        let probe = rt.nsnull();
        assert_eq!(
            rt.nsdictionary_object_for_key(dict, probe).unwrap(),
            Some(one)
        );
    }

    #[test]
    fn dictionary_mutable_keys_match_by_current_value() {
        let mut rt = FoundationRuntime::new();
        let dict = rt.nsmutable_dictionary();
        for i in 0..64i64 {
            let key = rt.nsstring(&format!("filler-{i}"));
            let value = rt.nsnumber_int(i);
            rt.nsmutabledictionary_set_object_for_key(dict, value, key)
                .unwrap();
        }
        let value = rt.nsnumber_int(9);
        let mutable_key = rt.nsmutable_string_with("before");
        rt.nsmutabledictionary_set_object_for_key(dict, value, mutable_key)
            .unwrap();
        // An immutable probe with the same value hits, and
        // after the key mutates it matches its new value.
        let probe = rt.nsstring("before");
        assert_eq!(
            rt.nsdictionary_object_for_key(dict, probe).unwrap(),
            Some(value)
        );
        rt.mutable_string_set(mutable_key, "after").unwrap();
        let probe = rt.nsstring("after");
        assert_eq!(
            rt.nsdictionary_object_for_key(dict, probe).unwrap(),
            Some(value)
        );
        let probe = rt.nsstring("before");
        assert_eq!(rt.nsdictionary_object_for_key(dict, probe).unwrap(), None);
        // Removal through the mutated value works.
        let probe = rt.nsstring("after");
        rt.nsmutabledictionary_remove_object_for_key(dict, probe)
            .unwrap();
        assert_eq!(rt.nsdictionary_count(dict).unwrap(), 64);
    }

    #[test]
    fn nsnumber_small_ints_and_bools_are_interned() {
        let mut rt = FoundationRuntime::new();
        for v in [-128i64, -1, 0, 1, 42, 127] {
            assert_eq!(rt.nsnumber_int(v), rt.nsnumber_int(v));
            let (x, y) = (rt.nsnumber_int(v), rt.nsnumber_int(v));
            assert!(rt.objects_equal(x, y));
        }
        assert_eq!(rt.nsnumber_bool(true), rt.nsnumber_bool(true));
        assert_eq!(rt.nsnumber_bool(false), rt.nsnumber_bool(false));
        assert_ne!(rt.nsnumber_bool(true), rt.nsnumber_bool(false));
        // Value semantics unchanged.
        let truth = rt.nsnumber_bool(true);
        assert_eq!(rt.nsnumber_int_value(truth).unwrap(), 1);
        let floor = rt.nsnumber_int(-128);
        assert_eq!(rt.nsnumber_int_value(floor).unwrap(), -128);
        // Outside the interned range: distinct objects, still
        // equal by value and fully usable as keys.
        let a = rt.nsnumber_int(100_000);
        let b = rt.nsnumber_int(100_000);
        assert_ne!(a, b);
        assert!(rt.objects_equal(a, b));
        let dict = rt.nsmutable_dictionary();
        let value = rt.nsstring("big");
        rt.nsmutabledictionary_set_object_for_key(dict, value, a)
            .unwrap();
        assert_eq!(rt.nsdictionary_object_for_key(dict, b).unwrap(), Some(value));
        let a = rt.nsnumber_int(-129);
        let b = rt.nsnumber_int(-129);
        assert_ne!(a, b);
        assert!(rt.objects_equal(a, b));
    }

    #[test]
    fn metadata_group_and_tuple_hold_real_values() {
        let mut rt = FoundationRuntime::new();
        // Plain init: nil attribute/value, zero counts.
        let group = rt.alloc_default("NSMetadataQueryResultGroup").unwrap();
        let v = rt.send_message("NSMetadataQueryResultGroup", "init", group, &[]).unwrap();
        assert_eq!(v.as_object(), Some(group));
        assert!(matches!(rt.send_message("NSMetadataQueryResultGroup", "attribute", group, &[]).unwrap(), FoundationValue::Null));
        assert_eq!(rt.send_message("NSMetadataQueryResultGroup", "resultCount", group, &[]).unwrap(), FoundationValue::Int(0));
        // Value init with two items and one subgroup.
        let item = rt.alloc_default("NSMetadataItem").unwrap();
        let item2 = rt.alloc_default("NSMetadataItem").unwrap();
        let results = rt.alloc(FoundationObject::Array(vec![item, item2]));
        let sub = rt.alloc_default("NSMetadataQueryResultGroup").unwrap();
        let subs = rt.alloc(FoundationObject::Array(vec![sub]));
        let attr = rt.nsstring("kMDItemContentType");
        let val = rt.nsstring("public.plain-text");
        rt.send_message("NSMetadataQueryResultGroup", "initWithAttribute:value:results:subgroups:", group,
            &[FoundationValue::Object(attr), FoundationValue::Object(val), FoundationValue::Object(results), FoundationValue::Object(subs)]).unwrap();
        let got = rt.send_message("NSMetadataQueryResultGroup", "attribute", group, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.nsstring_value(got).unwrap(), "kMDItemContentType");
        assert_eq!(rt.send_message("NSMetadataQueryResultGroup", "resultCount", group, &[]).unwrap(), FoundationValue::Int(2));
        assert_eq!(rt.send_message("NSMetadataQueryResultGroup", "resultAtIndex:", group, &[FoundationValue::Int(1)]).unwrap().as_object(), Some(item2));
        assert!(rt.send_message("NSMetadataQueryResultGroup", "resultAtIndex:", group, &[FoundationValue::Int(2)]).is_err());
        // Wrong-type results raise.
        let bad = rt.alloc_default("NSMetadataQueryResultGroup").unwrap();
        let wrong = rt.alloc(FoundationObject::Array(vec![val]));
        assert!(rt.send_message("NSMetadataQueryResultGroup", "initWithAttribute:value:results:subgroups:", bad,
            &[FoundationValue::Object(attr), FoundationValue::Null, FoundationValue::Object(wrong), FoundationValue::Null]).is_err());
        // Tuple round-trip and negative count.
        let tuple = rt.alloc_default("NSMetadataQueryAttributeValueTuple").unwrap();
        rt.send_message("NSMetadataQueryAttributeValueTuple", "initWithAttribute:value:count:", tuple,
            &[FoundationValue::Object(attr), FoundationValue::Object(val), FoundationValue::Int(7)]).unwrap();
        assert_eq!(rt.send_message("NSMetadataQueryAttributeValueTuple", "count", tuple, &[]).unwrap(), FoundationValue::Int(7));
        assert_eq!(rt.send_message("NSMetadataQueryAttributeValueTuple", "value", tuple, &[]).unwrap().as_object(), Some(val));
        let bad2 = rt.alloc_default("NSMetadataQueryAttributeValueTuple").unwrap();
        assert!(rt.send_message("NSMetadataQueryAttributeValueTuple", "initWithAttribute:value:count:", bad2,
            &[FoundationValue::Object(attr), FoundationValue::Null, FoundationValue::Int(-1)]).is_err());
    }
    #[test]
    fn url_response_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSURLResponse";
        let ov = FoundationValue::Object;
        let url = rt.nsurl("https://example.com/files/report%20final");
        let mime = rt.nsstring("application/pdf");
        let encoding = rt.nsstring("utf-8");
        let response = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "initWithURL:MIMEType:expectedContentLength:textEncodingName:",
            response, &[ov(url), ov(mime), FoundationValue::Int(4096), ov(encoding)]).unwrap();
        assert_eq!(rt.class_name_of(response).unwrap(), cls);
        assert_eq!(rt.send_message(cls, "URL", response, &[]).unwrap(), ov(url));
        let value = rt.send_message(cls, "MIMEType", response, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(value).unwrap(), "application/pdf");
        assert_eq!(rt.send_message(cls, "expectedContentLength", response, &[]).unwrap(),
            FoundationValue::Int(4096));
        let value = rt.send_message(cls, "textEncodingName", response, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(value).unwrap(), "utf-8");
        // Percent-decoded last component, MIME extension
        // appended because it carries none.
        let value = rt.send_message(cls, "suggestedFilename", response, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(value).unwrap(), "report final.pdf");
        // A component with an extension is left alone.
        let url2 = rt.nsurl("https://example.com/a/archive.zip?dl=1");
        let named = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "initWithURL:MIMEType:expectedContentLength:textEncodingName:",
            named, &[ov(url2), FoundationValue::Null, FoundationValue::Int(-1),
            FoundationValue::Null]).unwrap();
        assert_eq!(rt.send_message(cls, "MIMEType", named, &[]).unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "expectedContentLength", named, &[]).unwrap(),
            FoundationValue::Int(-1));
        let value = rt.send_message(cls, "suggestedFilename", named, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(value).unwrap(), "archive.zip");
        // Equality, hash and copy by held values; a twin
        // with a distinct NSURL of the same string matches.
        let twin_url = rt.nsurl("https://example.com/files/report%20final");
        let twin = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "initWithURL:MIMEType:expectedContentLength:textEncodingName:",
            twin, &[ov(twin_url), ov(mime), FoundationValue::Int(4096), ov(encoding)]).unwrap();
        assert_eq!(rt.send_message(cls, "isEqual:", response, &[ov(twin)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:", response, &[ov(named)]).unwrap(),
            FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "isEqual:", response, &[FoundationValue::Null]).unwrap(),
            FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "hash", response, &[]).unwrap(),
            rt.send_message(cls, "hash", twin, &[]).unwrap());
        let copy = rt.send_message(cls, "copy", response, &[]).unwrap().as_object().unwrap();
        assert_ne!(copy, response);
        assert_eq!(rt.send_message(cls, "isEqual:", response, &[ov(copy)]).unwrap(),
            FoundationValue::Bool(true));
        let desc = rt.send_message(cls, "description", response, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc).unwrap().contains("NSURLResponse"));
        assert!(rt.string_value(desc).unwrap().contains("application/pdf"));
        // Plain init: nil URL/MIME/encoding, unknown length.
        let plain = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", plain, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "URL", plain, &[]).unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "MIMEType", plain, &[]).unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "textEncodingName", plain, &[]).unwrap(),
            FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "expectedContentLength", plain, &[]).unwrap(),
            FoundationValue::Int(-1));
        let value = rt.send_message(cls, "suggestedFilename", plain, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(value).unwrap(), "Unknown");
        // Invalid input raises NSInvalidArgumentException.
        let domain_of = |e: FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain,
            other => format!("{other:?}"),
        };
        let empty = rt.nsstring("");
        let number = rt.nsnumber_int(3);
        for args in [
            vec![ov(mime), ov(mime), FoundationValue::Int(1), FoundationValue::Null],
            vec![ov(url), ov(empty), FoundationValue::Int(1), FoundationValue::Null],
            vec![ov(url), ov(number), FoundationValue::Int(1), FoundationValue::Null],
            vec![ov(url), ov(mime), FoundationValue::Int(-2), FoundationValue::Null],
            vec![ov(url), ov(mime), FoundationValue::Int(1), ov(empty)],
            vec![ov(url), ov(mime), FoundationValue::Int(1), ov(number)],
        ] {
            let bad = rt.alloc_default(cls).unwrap();
            let err = rt.send_message(cls,
                "initWithURL:MIMEType:expectedContentLength:textEncodingName:",
                bad, &args).unwrap_err();
            assert_eq!(domain_of(err), "NSInvalidArgumentException");
        }
    }
    #[test]
    fn cached_url_response_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSCachedURLResponse";
        let ov = FoundationValue::Object;
        let url = rt.nsurl("https://example.com/data");
        let mime = rt.nsstring("text/plain");
        let response = rt.alloc_default("NSURLResponse").unwrap();
        rt.send_message("NSURLResponse",
            "initWithURL:MIMEType:expectedContentLength:textEncodingName:",
            response, &[ov(url), ov(mime), FoundationValue::Int(5),
            FoundationValue::Null]).unwrap();
        let data = rt.alloc(FoundationObject::Data(b"hello".to_vec()));
        let info_key = rt.nsstring("X-Gate");
        let info_value = rt.nsstring("widen96");
        let user_info = rt.alloc(FoundationObject::Dictionary {
            entries: vec![(info_key, info_value)],
            mutable: false,
        });
        let cached = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "initWithResponse:data:userInfo:storagePolicy:",
            cached, &[ov(response), ov(data), ov(user_info),
            FoundationValue::Int(1)]).unwrap();
        assert_eq!(rt.class_name_of(cached).unwrap(), cls);
        assert_eq!(rt.send_message(cls, "response", cached, &[]).unwrap(), ov(response));
        assert_eq!(rt.send_message(cls, "data", cached, &[]).unwrap(), ov(data));
        assert_eq!(rt.send_message(cls, "userInfo", cached, &[]).unwrap(), ov(user_info));
        assert_eq!(rt.send_message(cls, "storagePolicy", cached, &[]).unwrap(),
            FoundationValue::Int(1));
        // Copy is distinct and equal with the same hash.
        let copy = rt.send_message(cls, "copy", cached, &[]).unwrap().as_object().unwrap();
        assert_ne!(copy, cached);
        assert_eq!(rt.send_message(cls, "isEqual:", cached, &[ov(copy)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "hash", cached, &[]).unwrap(),
            rt.send_message(cls, "hash", copy, &[]).unwrap());
        let value = rt.send_message(cls, "description", cached, &[])
            .unwrap().as_object().unwrap();
        assert!(rt.string_value(value).unwrap().contains("NSCachedURLResponse"));
        // Two-argument init: nil userInfo, policy allowed.
        let bare = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "initWithResponse:data:", bare,
            &[ov(response), ov(data)]).unwrap();
        assert_eq!(rt.send_message(cls, "userInfo", bare, &[]).unwrap(),
            FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "storagePolicy", bare, &[]).unwrap(),
            FoundationValue::Int(0));
        assert_eq!(rt.send_message(cls, "isEqual:", cached, &[ov(bare)]).unwrap(),
            FoundationValue::Bool(false));
        // Plain init: nil response, data and userInfo.
        let plain = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", plain, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "response", plain, &[]).unwrap(),
            FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "data", plain, &[]).unwrap(),
            FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "userInfo", plain, &[]).unwrap(),
            FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "storagePolicy", plain, &[]).unwrap(),
            FoundationValue::Int(0));
        // Invalid input raises NSInvalidArgumentException.
        let domain_of = |e: FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain,
            other => format!("{other:?}"),
        };
        for args in [
            vec![ov(mime), ov(data), ov(user_info), FoundationValue::Int(0)],
            vec![FoundationValue::Null, ov(data), ov(user_info), FoundationValue::Int(0)],
            vec![ov(response), ov(mime), ov(user_info), FoundationValue::Int(0)],
            vec![ov(response), FoundationValue::Null, ov(user_info), FoundationValue::Int(0)],
            vec![ov(response), ov(data), ov(mime), FoundationValue::Int(0)],
            vec![ov(response), ov(data), ov(user_info), FoundationValue::Int(3)],
            vec![ov(response), ov(data), ov(user_info), FoundationValue::Int(-1)],
        ] {
            let bad = rt.alloc_default(cls).unwrap();
            let err = rt.send_message(cls,
                "initWithResponse:data:userInfo:storagePolicy:", bad, &args).unwrap_err();
            assert_eq!(domain_of(err), "NSInvalidArgumentException");
        }
    }
    #[test]
    fn url_credential_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSURLCredential";
        let ov = FoundationValue::Object;
        let user = rt.nsstring("gate-user");
        let secret = rt.nsstring("gate-secret");
        let cred = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "initWithUser:password:persistence:", cred,
            &[ov(user), ov(secret), FoundationValue::Int(1)]).unwrap();
        assert_eq!(rt.class_name_of(cred).unwrap(), cls);
        let value = rt.send_message(cls, "user", cred, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(value).unwrap(), "gate-user");
        let value = rt.send_message(cls, "password", cred, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(value).unwrap(), "gate-secret");
        assert_eq!(rt.send_message(cls, "hasPassword", cred, &[]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "persistence", cred, &[]).unwrap(),
            FoundationValue::Int(1));
        assert_eq!(rt.send_message(cls, "identity", cred, &[]).unwrap(),
            FoundationValue::Null);
        let certs = rt.send_message(cls, "certificates", cred, &[])
            .unwrap().as_object().unwrap();
        assert_eq!(rt.send_message("NSArray", "count", certs, &[]).unwrap(),
            FoundationValue::Int(0));
        // Copy distinct and equal, same hash; description
        // names the class and never the password.
        let copy = rt.send_message(cls, "copy", cred, &[]).unwrap().as_object().unwrap();
        assert_ne!(copy, cred);
        assert_eq!(rt.send_message(cls, "isEqual:", cred, &[ov(copy)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "hash", cred, &[]).unwrap(),
            rt.send_message(cls, "hash", copy, &[]).unwrap());
        let value = rt.send_message(cls, "description", cred, &[])
            .unwrap().as_object().unwrap();
        let text = rt.string_value(value).unwrap();
        assert!(text.contains("NSURLCredential"));
        assert!(!text.contains("gate-secret"));
        // Factory with nil password: no password held.
        let bare = rt.send_class_message(cls,
            "credentialWithUser:password:persistence:",
            &[ov(user), FoundationValue::Null, FoundationValue::Int(0)])
            .unwrap().as_object().unwrap();
        assert_eq!(rt.send_message(cls, "hasPassword", bare, &[]).unwrap(),
            FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "password", bare, &[]).unwrap(),
            FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "isEqual:", cred, &[ov(bare)]).unwrap(),
            FoundationValue::Bool(false));
        // Empty password is a password.
        let empty = rt.nsstring("");
        let blank = rt.send_class_message(cls,
            "credentialWithUser:password:persistence:",
            &[ov(user), ov(empty), FoundationValue::Int(3)])
            .unwrap().as_object().unwrap();
        assert_eq!(rt.send_message(cls, "hasPassword", blank, &[]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "persistence", blank, &[]).unwrap(),
            FoundationValue::Int(3));
        // Identity form holds certificates, fresh array
        // each call, empty user, no password.
        let cert = rt.nsstring("cert-placeholder");
        let cert_list = rt.alloc(FoundationObject::Array(vec![cert]));
        let ident = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "initWithIdentity:certificates:persistence:", ident,
            &[FoundationValue::Null, ov(cert_list), FoundationValue::Int(2)]).unwrap();
        let certs1 = rt.send_message(cls, "certificates", ident, &[])
            .unwrap().as_object().unwrap();
        let certs2 = rt.send_message(cls, "certificates", ident, &[])
            .unwrap().as_object().unwrap();
        assert_ne!(certs1, certs2);
        assert_eq!(rt.send_message("NSArray", "count", certs1, &[]).unwrap(),
            FoundationValue::Int(1));
        assert_eq!(rt.send_message(cls, "hasPassword", ident, &[]).unwrap(),
            FoundationValue::Bool(false));
        // Plain init and trust form: default credential.
        for selector in ["init", "initWithTrust:"] {
            let plain = rt.alloc_default(cls).unwrap();
            let args: &[FoundationValue] = if selector == "init" {
                &[]
            } else {
                &[FoundationValue::Null]
            };
            rt.send_message(cls, selector, plain, args).unwrap();
            assert_eq!(rt.send_message(cls, "hasPassword", plain, &[]).unwrap(),
                FoundationValue::Bool(false));
            assert_eq!(rt.send_message(cls, "persistence", plain, &[]).unwrap(),
                FoundationValue::Int(0));
        }
        // Invalid input raises NSInvalidArgumentException.
        let domain_of = |e: FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain,
            other => format!("{other:?}"),
        };
        for args in [
            vec![FoundationValue::Null, ov(secret), FoundationValue::Int(0)],
            vec![ov(cert_list), ov(secret), FoundationValue::Int(0)],
            vec![ov(user), ov(cert_list), FoundationValue::Int(0)],
            vec![ov(user), ov(secret), FoundationValue::Int(4)],
            vec![ov(user), ov(secret), FoundationValue::Int(-1)],
        ] {
            let bad = rt.alloc_default(cls).unwrap();
            let err = rt.send_message(cls,
                "initWithUser:password:persistence:", bad, &args).unwrap_err();
            assert_eq!(domain_of(err), "NSInvalidArgumentException");
        }
        let bad = rt.alloc_default(cls).unwrap();
        let err = rt.send_message(cls,
            "initWithIdentity:certificates:persistence:", bad,
            &[FoundationValue::Null, ov(user), FoundationValue::Int(0)])
            .unwrap_err();
        assert_eq!(domain_of(err), "NSInvalidArgumentException");
    }
    #[test]
    fn url_protection_space_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSURLProtectionSpace";
        let ov = FoundationValue::Object;
        let host = rt.nsstring("example.com");
        let https = rt.nsstring("https");
        let realm = rt.nsstring("gate-realm");
        let basic = rt.nsstring("NSURLAuthenticationMethodHTTPBasic");
        let space = rt.alloc_default(cls).unwrap();
        rt.send_message(cls,
            "initWithHost:port:protocol:realm:authenticationMethod:",
            space, &[ov(host), FoundationValue::Int(443), ov(https),
                ov(realm), ov(basic)]).unwrap();
        assert_eq!(rt.class_name_of(space).unwrap(), cls);
        let value = rt.send_message(cls, "host", space, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(value).unwrap(), "example.com");
        assert_eq!(rt.send_message(cls, "port", space, &[]).unwrap(),
            FoundationValue::Int(443));
        let value = rt.send_message(cls, "protocol", space, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(value).unwrap(), "https");
        let value = rt.send_message(cls, "realm", space, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(value).unwrap(), "gate-realm");
        let value = rt.send_message(cls, "authenticationMethod", space, &[])
            .unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(value).unwrap(),
            "NSURLAuthenticationMethodHTTPBasic");
        assert_eq!(rt.send_message(cls, "isProxy", space, &[]).unwrap(),
            FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "proxyType", space, &[]).unwrap(),
            FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "receivesCredentialSecurely", space, &[])
            .unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "serverTrust", space, &[]).unwrap(),
            FoundationValue::Null);
        let names = rt.send_message(cls, "distinguishedNames", space, &[])
            .unwrap().as_object().unwrap();
        assert_eq!(rt.send_message("NSArray", "count", names, &[]).unwrap(),
            FoundationValue::Int(0));
        // Copy distinct and equal, same hash; description
        // names class, host, port and protocol.
        let copy = rt.send_message(cls, "copy", space, &[]).unwrap().as_object().unwrap();
        assert_ne!(copy, space);
        assert_eq!(rt.send_message(cls, "isEqual:", space, &[ov(copy)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "hash", space, &[]).unwrap(),
            rt.send_message(cls, "hash", copy, &[]).unwrap());
        let value = rt.send_message(cls, "description", space, &[])
            .unwrap().as_object().unwrap();
        let text = rt.string_value(value).unwrap();
        assert!(text.contains("NSURLProtectionSpace"));
        assert!(text.contains("example.com"));
        assert!(text.contains("port: 443"));
        // Proxy form: protocol nil, proxyType held,
        // isProxy YES, nil realm is no realm, https
        // proxy receives credentials securely, http
        // direct space does not.
        let proxy = rt.alloc_default(cls).unwrap();
        rt.send_message(cls,
            "initWithProxyHost:port:type:realm:authenticationMethod:",
            proxy, &[ov(host), FoundationValue::Int(8080), ov(https),
                FoundationValue::Null, ov(basic)]).unwrap();
        assert_eq!(rt.send_message(cls, "isProxy", proxy, &[]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "protocol", proxy, &[]).unwrap(),
            FoundationValue::Null);
        let value = rt.send_message(cls, "proxyType", proxy, &[])
            .unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(value).unwrap(), "https");
        assert_eq!(rt.send_message(cls, "realm", proxy, &[]).unwrap(),
            FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "receivesCredentialSecurely", proxy, &[])
            .unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:", space, &[ov(proxy)]).unwrap(),
            FoundationValue::Bool(false));
        let http = rt.nsstring("http");
        let plain_http = rt.alloc_default(cls).unwrap();
        rt.send_message(cls,
            "initWithHost:port:protocol:realm:authenticationMethod:",
            plain_http, &[ov(host), FoundationValue::Int(80), ov(http),
                FoundationValue::Null, ov(basic)]).unwrap();
        assert_eq!(rt.send_message(cls, "receivesCredentialSecurely",
            plain_http, &[]).unwrap(), FoundationValue::Bool(false));
        // Plain init: empty host/protocol/method, port 0,
        // nil realm, not a proxy.
        let plain = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", plain, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "port", plain, &[]).unwrap(),
            FoundationValue::Int(0));
        assert_eq!(rt.send_message(cls, "isProxy", plain, &[]).unwrap(),
            FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "realm", plain, &[]).unwrap(),
            FoundationValue::Null);
        // Invalid input raises NSInvalidArgumentException.
        let domain_of = |e: FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain,
            other => format!("{other:?}"),
        };
        let not_string = rt.alloc(FoundationObject::Array(Vec::new()));
        for args in [
            vec![FoundationValue::Null, FoundationValue::Int(443), ov(https),
                ov(realm), ov(basic)],
            vec![ov(not_string), FoundationValue::Int(443), ov(https),
                ov(realm), ov(basic)],
            vec![ov(host), FoundationValue::Int(-1), ov(https),
                ov(realm), ov(basic)],
            vec![ov(host), FoundationValue::Int(65536), ov(https),
                ov(realm), ov(basic)],
            vec![ov(host), FoundationValue::Int(443), FoundationValue::Null,
                ov(realm), ov(basic)],
            vec![ov(host), FoundationValue::Int(443), ov(https),
                ov(not_string), ov(basic)],
            vec![ov(host), FoundationValue::Int(443), ov(https),
                ov(realm), FoundationValue::Null],
        ] {
            let bad = rt.alloc_default(cls).unwrap();
            let err = rt.send_message(cls,
                "initWithHost:port:protocol:realm:authenticationMethod:",
                bad, &args).unwrap_err();
            assert_eq!(domain_of(err), "NSInvalidArgumentException");
        }
        let bad = rt.alloc_default(cls).unwrap();
        let err = rt.send_message(cls,
            "initWithProxyHost:port:type:realm:authenticationMethod:",
            bad, &[ov(host), FoundationValue::Int(8080),
                ov(not_string), FoundationValue::Null, ov(basic)])
            .unwrap_err();
        assert_eq!(domain_of(err), "NSInvalidArgumentException");
    }
    #[test]
    fn url_cache_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSURLCache";
        let ov = FoundationValue::Object;
        let url = rt.nsurl("https://example.com/data");
        let request = rt.alloc_default("NSURLRequest").unwrap();
        rt.send_message("NSURLRequest", "initWithURL:",
            request, &[ov(url)]).unwrap();
        let mime = rt.nsstring("text/plain");
        let response = rt.alloc_default("NSURLResponse").unwrap();
        rt.send_message("NSURLResponse",
            "initWithURL:MIMEType:expectedContentLength:textEncodingName:",
            response, &[ov(url), ov(mime), FoundationValue::Int(5),
            FoundationValue::Null]).unwrap();
        let data = rt.alloc(FoundationObject::Data(b"hello".to_vec()));
        let cached = rt.alloc_default("NSCachedURLResponse").unwrap();
        rt.send_message("NSCachedURLResponse",
            "initWithResponse:data:", cached,
            &[ov(response), ov(data)]).unwrap();
        let path = rt.nsstring("/tmp/gate-cache");
        let cache = rt.alloc_default(cls).unwrap();
        rt.send_message(cls,
            "initWithMemoryCapacity:diskCapacity:diskPath:",
            cache, &[FoundationValue::Int(1024),
            FoundationValue::Int(4096), ov(path)]).unwrap();
        assert_eq!(rt.class_name_of(cache).unwrap(), cls);
        assert_eq!(rt.send_message(cls, "memoryCapacity",
            cache, &[]).unwrap(), FoundationValue::Int(1024));
        assert_eq!(rt.send_message(cls, "diskCapacity",
            cache, &[]).unwrap(), FoundationValue::Int(4096));
        // Empty at first; store then look up by request.
        assert_eq!(rt.send_message(cls,
            "cachedResponseForRequest:", cache,
            &[ov(request)]).unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "currentMemoryUsage",
            cache, &[]).unwrap(), FoundationValue::Int(0));
        rt.send_message(cls, "storeCachedResponse:forRequest:",
            cache, &[ov(cached), ov(request)]).unwrap();
        assert_eq!(rt.send_message(cls,
            "cachedResponseForRequest:", cache,
            &[ov(request)]).unwrap(), ov(cached));
        assert_eq!(rt.send_message(cls, "currentMemoryUsage",
            cache, &[]).unwrap(), FoundationValue::Int(5));
        assert_eq!(rt.send_message(cls, "currentDiskUsage",
            cache, &[]).unwrap(), FoundationValue::Int(0));
        // Capacity setters hold real values.
        rt.send_message(cls, "setMemoryCapacity:", cache,
            &[FoundationValue::Int(2048)]).unwrap();
        rt.send_message(cls, "setDiskCapacity:", cache,
            &[FoundationValue::Int(8192)]).unwrap();
        assert_eq!(rt.send_message(cls, "memoryCapacity",
            cache, &[]).unwrap(), FoundationValue::Int(2048));
        assert_eq!(rt.send_message(cls, "diskCapacity",
            cache, &[]).unwrap(), FoundationValue::Int(8192));
        // Copy distinct and equal, same hash; description
        // names class, capacities and entry count.
        let copy = rt.send_message(cls, "copy", cache, &[])
            .unwrap().as_object().unwrap();
        assert_ne!(copy, cache);
        assert_eq!(rt.send_message(cls, "isEqual:", cache,
            &[ov(copy)]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "hash", cache, &[]).unwrap(),
            rt.send_message(cls, "hash", copy, &[]).unwrap());
        let value = rt.send_message(cls, "description",
            cache, &[]).unwrap().as_object().unwrap();
        let text = rt.string_value(value).unwrap();
        assert!(text.contains("NSURLCache"));
        assert!(text.contains("entries: 1"));
        // Remove drops the entry; remove-all empties.
        rt.send_message(cls, "removeCachedResponseForRequest:",
            cache, &[ov(request)]).unwrap();
        assert_eq!(rt.send_message(cls,
            "cachedResponseForRequest:", cache,
            &[ov(request)]).unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "isEqual:", cache,
            &[ov(copy)]).unwrap(), FoundationValue::Bool(false));
        rt.send_message(cls, "storeCachedResponse:forRequest:",
            cache, &[ov(cached), ov(request)]).unwrap();
        rt.send_message(cls, "removeAllCachedResponses",
            cache, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "currentMemoryUsage",
            cache, &[]).unwrap(), FoundationValue::Int(0));
        // Plain init: default capacities, no entries.
        let plain = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", plain, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "memoryCapacity",
            plain, &[]).unwrap(),
            FoundationValue::Int(4 * 1024 * 1024));
        assert_eq!(rt.send_message(cls, "diskCapacity",
            plain, &[]).unwrap(),
            FoundationValue::Int(20 * 1024 * 1024));
        assert_eq!(rt.send_message(cls,
            "cachedResponseForRequest:", plain,
            &[ov(request)]).unwrap(), FoundationValue::Null);
        // Nil disk path held as none.
        let bare = rt.alloc_default(cls).unwrap();
        rt.send_message(cls,
            "initWithMemoryCapacity:diskCapacity:diskPath:",
            bare, &[FoundationValue::Int(0),
            FoundationValue::Int(0),
            FoundationValue::Null]).unwrap();
        assert_eq!(rt.send_message(cls, "memoryCapacity",
            bare, &[]).unwrap(), FoundationValue::Int(0));
        // Invalid input raises NSInvalidArgumentException.
        let domain_of = |e: FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain,
            other => format!("{other:?}"),
        };
        let not_typed = rt.alloc(FoundationObject::Array(Vec::new()));
        for (sel, args) in [
            ("initWithMemoryCapacity:diskCapacity:diskPath:",
                vec![FoundationValue::Int(-1),
                FoundationValue::Int(0), FoundationValue::Null]),
            ("initWithMemoryCapacity:diskCapacity:diskPath:",
                vec![FoundationValue::Int(0),
                FoundationValue::Int(-1), FoundationValue::Null]),
            ("initWithMemoryCapacity:diskCapacity:diskPath:",
                vec![FoundationValue::Int(0),
                FoundationValue::Int(0), ov(not_typed)]),
            ("initWithMemoryCapacity:diskCapacity:directoryURL:",
                vec![FoundationValue::Int(0),
                FoundationValue::Int(0), ov(path)]),
            ("setMemoryCapacity:",
                vec![FoundationValue::Int(-1)]),
            ("setDiskCapacity:",
                vec![FoundationValue::Int(-1)]),
            ("cachedResponseForRequest:",
                vec![FoundationValue::Null]),
            ("cachedResponseForRequest:", vec![ov(not_typed)]),
            ("storeCachedResponse:forRequest:",
                vec![FoundationValue::Null, ov(request)]),
            ("storeCachedResponse:forRequest:",
                vec![ov(not_typed), ov(request)]),
            ("storeCachedResponse:forRequest:",
                vec![ov(cached), ov(not_typed)]),
            ("removeCachedResponseForRequest:",
                vec![ov(not_typed)]),
        ] {
            let bad = rt.alloc_default(cls).unwrap();
            let err = rt.send_message(cls, sel, bad, &args)
                .unwrap_err();
            assert_eq!(domain_of(err),
                "NSInvalidArgumentException");
        }
    }
    #[test]
    fn mach_bootstrap_server_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSMachBootstrapServer";
        let ov = FoundationValue::Object;
        // sharedInstance is one shared server.
        let server = rt.send_class_message(cls,
            "sharedInstance", &[]).unwrap()
            .as_object().unwrap();
        let again = rt.send_class_message(cls,
            "sharedInstance", &[]).unwrap()
            .as_object().unwrap();
        assert_eq!(server, again);
        assert!(rt.send_class_message(cls,
            "systemDefaultPortNameServer", &[]).is_err());
        let desc_id = rt.send_message(cls, "description",
            server, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("NSMachBootstrapServer"));
        assert!(desc.contains("registeredNames: 0"));
        // Register, look up, list, remove for real.
        let port = rt.alloc_default("NSMachPort").unwrap();
        rt.send_message("NSMachPort", "init", port, &[])
            .unwrap();
        let name = rt.nsstring("gate.bootstrap");
        assert_eq!(rt.send_message(cls,
            "portForName:", server, &[ov(name)]).unwrap(),
            FoundationValue::Null);
        assert_eq!(rt.send_message(cls,
            "registerPort:name:", server,
            &[ov(port), ov(name)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls,
            "portForName:", server, &[ov(name)]).unwrap(),
            ov(port));
        let names = rt.send_message(cls, "names", server,
            &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.send_message("NSArray", "count",
            names, &[]).unwrap(), FoundationValue::Int(1));
        // Duplicate name refused, old port stays.
        let other = rt.alloc_default("NSMessagePort")
            .unwrap();
        assert_eq!(rt.send_message(cls,
            "registerPort:name:", server,
            &[ov(other), ov(name)]).unwrap(),
            FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls,
            "portForName:", server, &[ov(name)]).unwrap(),
            ov(port));
        // Remote host lookup answers nil.
        let host = rt.nsstring("elsewhere");
        assert_eq!(rt.send_message(cls,
            "portForName:host:", server,
            &[ov(name), ov(host)]).unwrap(),
            FoundationValue::Null);
        assert_eq!(rt.send_message(cls,
            "portForName:host:", server,
            &[ov(name), FoundationValue::Null]).unwrap(),
            ov(port));
        // Remove is real; absent answers false.
        assert_eq!(rt.send_message(cls,
            "removePortForName:", server,
            &[ov(name)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls,
            "removePortForName:", server,
            &[ov(name)]).unwrap(),
            FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls,
            "portForName:", server, &[ov(name)]).unwrap(),
            FoundationValue::Null);
        // Invalid values raise, registry stays.
        let empty = rt.nsstring("");
        let date = rt.alloc_default("NSDate").unwrap();
        assert!(rt.send_message(cls, "registerPort:name:",
            server, &[ov(date), ov(name)]).is_err());
        assert!(rt.send_message(cls, "registerPort:name:",
            server, &[ov(server), ov(name)]).is_err());
        assert!(rt.send_message(cls, "registerPort:name:",
            server, &[ov(port), ov(empty)]).is_err());
        assert!(rt.send_message(cls, "portForName:",
            server, &[FoundationValue::Null]).is_err());
        assert!(rt.send_message(cls, "portForName:host:",
            server, &[ov(name), ov(date)]).is_err());
        assert!(rt.send_message(cls, "removePortForName:",
            server, &[ov(empty)]).is_err());
        let desc_id = rt.send_message(cls, "description",
            server, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc_id).unwrap()
            .contains("registeredNames: 0"));
        // Port selectors do not leak onto it.
        assert!(rt.send_message(cls, "isValid", server,
            &[]).is_err());
        assert!(rt.send_message(cls, "machPort", server,
            &[]).is_err());
        assert!(rt.send_message(cls, "delegate", server,
            &[]).is_err());
        // Identity equality and hash.
        let fresh = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", fresh, &[]).unwrap();
        assert_ne!(fresh, server);
        assert_eq!(rt.send_message(cls, "isEqual:",
            server, &[ov(server)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:",
            server, &[ov(fresh)]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", server,
            &[]).unwrap(),
            rt.send_message(cls, "hash", fresh, &[])
                .unwrap());
    }
    #[test]
    fn socket_port_name_server_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSSocketPortNameServer";
        let ov = FoundationValue::Object;
        // sharedInstance is one shared server;
        // systemDefaultPortNameServer is not a
        // socket-server selector.
        let server = rt.send_class_message(cls,
            "sharedInstance", &[]).unwrap()
            .as_object().unwrap();
        let again = rt.send_class_message(cls,
            "sharedInstance", &[]).unwrap()
            .as_object().unwrap();
        assert_eq!(server, again);
        assert!(rt.send_class_message(cls,
            "systemDefaultPortNameServer", &[])
            .is_err());
        let desc_id = rt.send_message(cls, "description",
            server, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("NSSocketPortNameServer"));
        assert!(desc.contains("registeredNames: 0"));
        assert!(desc.contains(
            "defaultNameServerPortNumber: 0"));
        // Default port number held as a real
        // uint16; out of range raises, old stays.
        assert_eq!(rt.send_message(cls,
            "defaultNameServerPortNumber", server,
            &[]).unwrap(), FoundationValue::Int(0));
        rt.send_message(cls,
            "setDefaultNameServerPortNumber:", server,
            &[FoundationValue::Int(4493)]).unwrap();
        assert_eq!(rt.send_message(cls,
            "defaultNameServerPortNumber", server,
            &[]).unwrap(), FoundationValue::Int(4493));
        assert!(rt.send_message(cls,
            "setDefaultNameServerPortNumber:", server,
            &[FoundationValue::Int(65536)]).is_err());
        assert!(rt.send_message(cls,
            "setDefaultNameServerPortNumber:", server,
            &[FoundationValue::Int(-1)]).is_err());
        assert_eq!(rt.send_message(cls,
            "defaultNameServerPortNumber", server,
            &[]).unwrap(), FoundationValue::Int(4493));
        // Register, look up, list, remove for
        // real, including the port-number forms
        // (number validated, then ignored).
        let port = rt.alloc_default("NSMessagePort")
            .unwrap();
        rt.send_message("NSMessagePort", "init", port, &[])
            .unwrap();
        let name = rt.nsstring("gate.socketport");
        assert_eq!(rt.send_message(cls,
            "portForName:", server, &[ov(name)]).unwrap(),
            FoundationValue::Null);
        assert_eq!(rt.send_message(cls,
            "registerPort:name:nameServerPortNumber:",
            server, &[ov(port), ov(name),
                      FoundationValue::Int(4493)])
            .unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls,
            "portForName:host:nameServerPortNumber:",
            server, &[ov(name), FoundationValue::Null,
                      FoundationValue::Int(0)]).unwrap(),
            ov(port));
        let names = rt.send_message(cls, "names", server,
            &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.send_message("NSArray", "count",
            names, &[]).unwrap(), FoundationValue::Int(1));
        // Duplicate name refused, old port stays.
        let other = rt.alloc_default("NSMachPort").unwrap();
        assert_eq!(rt.send_message(cls,
            "registerPort:name:", server,
            &[ov(other), ov(name)]).unwrap(),
            FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls,
            "portForName:", server, &[ov(name)]).unwrap(),
            ov(port));
        // Its registry is its own: the message
        // and bootstrap servers do not see it.
        let message = rt.send_class_message(
            "NSMessagePortNameServer", "sharedInstance",
            &[]).unwrap().as_object().unwrap();
        assert_ne!(message, server);
        assert_eq!(rt.send_message(
            "NSMessagePortNameServer", "portForName:",
            message, &[ov(name)]).unwrap(),
            FoundationValue::Null);
        // Remote host lookup answers nil.
        let host = rt.nsstring("elsewhere");
        assert_eq!(rt.send_message(cls,
            "portForName:host:", server,
            &[ov(name), ov(host)]).unwrap(),
            FoundationValue::Null);
        assert_eq!(rt.send_message(cls,
            "portForName:host:nameServerPortNumber:",
            server, &[ov(name), ov(host),
                      FoundationValue::Int(4493)])
            .unwrap(), FoundationValue::Null);
        // Socket selectors do not leak onto the
        // message server.
        assert!(rt.send_message(
            "NSMessagePortNameServer",
            "defaultNameServerPortNumber", message,
            &[]).is_err());
        assert!(rt.send_message(
            "NSMessagePortNameServer",
            "portForName:host:nameServerPortNumber:",
            message, &[ov(name), FoundationValue::Null,
                       FoundationValue::Int(0)])
            .is_err());
        // Remove is real; absent answers false.
        assert_eq!(rt.send_message(cls,
            "removePortForName:", server,
            &[ov(name)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls,
            "removePortForName:", server,
            &[ov(name)]).unwrap(),
            FoundationValue::Bool(false));
        // Invalid values raise, registry stays.
        let empty = rt.nsstring("");
        let date = rt.alloc_default("NSDate").unwrap();
        assert!(rt.send_message(cls, "registerPort:name:",
            server, &[ov(date), ov(name)]).is_err());
        assert!(rt.send_message(cls, "registerPort:name:",
            server, &[ov(server), ov(name)]).is_err());
        assert!(rt.send_message(cls,
            "registerPort:name:nameServerPortNumber:",
            server, &[ov(port), ov(name),
                      FoundationValue::Int(70000)])
            .is_err());
        assert!(rt.send_message(cls, "registerPort:name:",
            server, &[ov(port), ov(empty)]).is_err());
        assert!(rt.send_message(cls, "portForName:",
            server, &[FoundationValue::Null]).is_err());
        assert!(rt.send_message(cls, "portForName:host:",
            server, &[ov(name), ov(date)]).is_err());
        assert!(rt.send_message(cls,
            "removePortForName:", server,
            &[ov(empty)]).is_err());
        let desc_id = rt.send_message(cls, "description",
            server, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc_id).unwrap()
            .contains("registeredNames: 0"));
        // Port selectors do not leak onto it.
        assert!(rt.send_message(cls, "isValid", server,
            &[]).is_err());
        assert!(rt.send_message(cls, "machPort", server,
            &[]).is_err());
        assert!(rt.send_message(cls, "delegate", server,
            &[]).is_err());
        // Identity equality and hash.
        let fresh = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", fresh, &[]).unwrap();
        assert_ne!(fresh, server);
        assert_eq!(rt.send_message(cls, "isEqual:",
            server, &[ov(server)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:",
            server, &[ov(fresh)]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", server,
            &[]).unwrap(),
            rt.send_message(cls, "hash", fresh, &[])
                .unwrap());
    }
    #[test]
    fn message_port_name_server_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSMessagePortNameServer";
        let ov = FoundationValue::Object;
        // sharedInstance is one shared server
        // and the system default in-process.
        let server = rt.send_class_message(cls,
            "sharedInstance", &[]).unwrap()
            .as_object().unwrap();
        let again = rt.send_class_message(cls,
            "sharedInstance", &[]).unwrap()
            .as_object().unwrap();
        assert_eq!(server, again);
        let system_default = rt.send_class_message(cls,
            "systemDefaultPortNameServer", &[]).unwrap()
            .as_object().unwrap();
        assert_eq!(server, system_default);
        let desc_id = rt.send_message(cls, "description",
            server, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("NSMessagePortNameServer"));
        assert!(desc.contains("registeredNames: 0"));
        // Register, look up, list, remove for real.
        let port = rt.alloc_default("NSMessagePort")
            .unwrap();
        rt.send_message("NSMessagePort", "init", port, &[])
            .unwrap();
        let name = rt.nsstring("gate.messageport");
        assert_eq!(rt.send_message(cls,
            "portForName:", server, &[ov(name)]).unwrap(),
            FoundationValue::Null);
        assert_eq!(rt.send_message(cls,
            "registerPort:name:", server,
            &[ov(port), ov(name)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls,
            "portForName:", server, &[ov(name)]).unwrap(),
            ov(port));
        let names = rt.send_message(cls, "names", server,
            &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.send_message("NSArray", "count",
            names, &[]).unwrap(), FoundationValue::Int(1));
        // Duplicate name refused, old port stays.
        let other = rt.alloc_default("NSMachPort").unwrap();
        assert_eq!(rt.send_message(cls,
            "registerPort:name:", server,
            &[ov(other), ov(name)]).unwrap(),
            FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls,
            "portForName:", server, &[ov(name)]).unwrap(),
            ov(port));
        // Its registry is its own: the bootstrap
        // server does not see the name.
        let bootstrap = rt.send_class_message(
            "NSMachBootstrapServer", "sharedInstance", &[])
            .unwrap().as_object().unwrap();
        assert_ne!(bootstrap, server);
        assert_eq!(rt.send_message("NSMachBootstrapServer",
            "portForName:", bootstrap, &[ov(name)]).unwrap(),
            FoundationValue::Null);
        // Remote host lookup answers nil.
        let host = rt.nsstring("elsewhere");
        assert_eq!(rt.send_message(cls,
            "portForName:host:", server,
            &[ov(name), ov(host)]).unwrap(),
            FoundationValue::Null);
        assert_eq!(rt.send_message(cls,
            "portForName:host:", server,
            &[ov(name), FoundationValue::Null]).unwrap(),
            ov(port));
        // Remove is real; absent answers false.
        assert_eq!(rt.send_message(cls,
            "removePortForName:", server,
            &[ov(name)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls,
            "removePortForName:", server,
            &[ov(name)]).unwrap(),
            FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls,
            "portForName:", server, &[ov(name)]).unwrap(),
            FoundationValue::Null);
        // Invalid values raise, registry stays.
        let empty = rt.nsstring("");
        let date = rt.alloc_default("NSDate").unwrap();
        assert!(rt.send_message(cls, "registerPort:name:",
            server, &[ov(date), ov(name)]).is_err());
        assert!(rt.send_message(cls, "registerPort:name:",
            server, &[ov(server), ov(name)]).is_err());
        assert!(rt.send_message(cls, "registerPort:name:",
            server, &[ov(bootstrap), ov(name)]).is_err());
        assert!(rt.send_message(cls, "registerPort:name:",
            server, &[ov(port), ov(empty)]).is_err());
        assert!(rt.send_message(cls, "portForName:",
            server, &[FoundationValue::Null]).is_err());
        assert!(rt.send_message(cls, "portForName:host:",
            server, &[ov(name), ov(date)]).is_err());
        assert!(rt.send_message(cls, "removePortForName:",
            server, &[ov(empty)]).is_err());
        let desc_id = rt.send_message(cls, "description",
            server, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc_id).unwrap()
            .contains("registeredNames: 0"));
        // Port selectors do not leak onto it.
        assert!(rt.send_message(cls, "isValid", server,
            &[]).is_err());
        assert!(rt.send_message(cls, "machPort", server,
            &[]).is_err());
        assert!(rt.send_message(cls, "delegate", server,
            &[]).is_err());
        // Identity equality and hash.
        let fresh = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", fresh, &[]).unwrap();
        assert_ne!(fresh, server);
        assert_eq!(rt.send_message(cls, "isEqual:",
            server, &[ov(server)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:",
            server, &[ov(fresh)]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", server,
            &[]).unwrap(),
            rt.send_message(cls, "hash", fresh, &[])
                .unwrap());
    }
    #[test]
    fn socket_port_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSSocketPort";
        let ov = FoundationValue::Object;
        let iv = FoundationValue::Int;
        // Plain init: valid TCP-shaped defaults,
        // no descriptor, no address.
        let port = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", port, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "isValid", port,
            &[]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls,
            "protocolFamily", port, &[]).unwrap(), iv(2));
        assert_eq!(rt.send_message(cls, "socketType",
            port, &[]).unwrap(), iv(1));
        assert_eq!(rt.send_message(cls, "protocol", port,
            &[]).unwrap(), iv(0));
        assert_eq!(rt.send_message(cls, "socket", port,
            &[]).unwrap(), iv(-1));
        assert_eq!(rt.send_message(cls, "address", port,
            &[]).unwrap(), FoundationValue::Null);
        // TCP init holds family/type/protocol and
        // the sockaddr_in bytes for the port.
        rt.send_message(cls, "initWithTCPPort:", port,
            &[iv(8080)]).unwrap();
        assert_eq!(rt.send_message(cls, "protocol", port,
            &[]).unwrap(), iv(6));
        let addr = rt.send_message(cls, "address", port,
            &[]).unwrap().as_object().unwrap();
        let bytes = rt.nsdata_bytes(addr).unwrap();
        assert_eq!(bytes.len(), 16);
        assert_eq!(&bytes[..4], &[16, 2, 31, 144]);
        // Out-of-range port raises, old stays.
        assert!(rt.send_message(cls, "initWithTCPPort:",
            port, &[iv(65536)]).is_err());
        assert!(rt.send_message(cls, "initWithTCPPort:",
            port, &[iv(-1)]).is_err());
        assert_eq!(rt.send_message(cls, "protocol", port,
            &[]).unwrap(), iv(6));
        // Remote TCP init needs a real host.
        let host = rt.nsstring("example.invalid");
        rt.send_message(cls,
            "initRemoteWithTCPPort:host:", port,
            &[iv(443), ov(host)]).unwrap();
        let addr = rt.send_message(cls, "address", port,
            &[]).unwrap().as_object().unwrap();
        assert_eq!(&rt.nsdata_bytes(addr).unwrap()[..4],
            &[16, 2, 1, 187]);
        assert!(rt.send_message(cls,
            "initRemoteWithTCPPort:host:", port,
            &[iv(443), FoundationValue::Null]).is_err());
        let empty = rt.nsstring("");
        assert!(rt.send_message(cls,
            "initRemoteWithTCPPort:host:", port,
            &[iv(443), ov(empty)]).is_err());
        // Family/type/protocol/address held as
        // real values; address bytes are copied.
        let raw = rt.nsdata(&[1, 2, 3, 4]);
        rt.send_message(cls,
            "initWithProtocolFamily:socketType:protocol:address:",
            port, &[iv(1), iv(2), iv(0), ov(raw)])
            .unwrap();
        assert_eq!(rt.send_message(cls,
            "protocolFamily", port, &[]).unwrap(), iv(1));
        assert_eq!(rt.send_message(cls, "socketType",
            port, &[]).unwrap(), iv(2));
        let addr = rt.send_message(cls, "address", port,
            &[]).unwrap().as_object().unwrap();
        assert_ne!(addr, raw);
        assert_eq!(rt.nsdata_bytes(addr).unwrap(),
            vec![1, 2, 3, 4]);
        // Nil address holds none; bad values raise
        // with old values staying.
        rt.send_message(cls,
            "initRemoteWithProtocolFamily:socketType:protocol:address:",
            port, &[iv(2), iv(1), iv(6),
                   FoundationValue::Null]).unwrap();
        assert_eq!(rt.send_message(cls, "address", port,
            &[]).unwrap(), FoundationValue::Null);
        assert!(rt.send_message(cls,
            "initWithProtocolFamily:socketType:protocol:address:",
            port, &[iv(256), iv(1), iv(6),
                   FoundationValue::Null]).is_err());
        assert!(rt.send_message(cls,
            "initWithProtocolFamily:socketType:protocol:address:",
            port, &[iv(2), iv(1), iv(6), ov(host)])
            .is_err());
        assert_eq!(rt.send_message(cls,
            "protocolFamily", port, &[]).unwrap(), iv(2));
        // Socket descriptor held as a value only.
        rt.send_message(cls,
            "initWithProtocolFamily:socketType:protocol:socket:",
            port, &[iv(2), iv(1), iv(6), iv(42)])
            .unwrap();
        assert_eq!(rt.send_message(cls, "socket", port,
            &[]).unwrap(), iv(42));
        assert!(rt.send_message(cls,
            "initWithProtocolFamily:socketType:protocol:socket:",
            port, &[iv(2), iv(1), iv(6), iv(-1)])
            .is_err());
        assert_eq!(rt.send_message(cls, "socket", port,
            &[]).unwrap(), iv(42));
        // Description by held values.
        let desc_id = rt.send_message(cls, "description",
            port, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("NSSocketPort"));
        assert!(desc.contains("protocolFamily: 2"));
        assert!(desc.contains("socket: 42"));
        // Factory holds a fresh valid socket port.
        let other = rt.send_class_message(cls, "port", &[])
            .unwrap().as_object().unwrap();
        assert_ne!(other, port);
        assert_eq!(rt.send_message(cls,
            "protocolFamily", other, &[]).unwrap(), iv(2));
        // Socket selectors do not leak onto other
        // ports; mach and name-server selectors
        // do not leak onto a socket port.
        let mach = rt.alloc_default("NSMachPort").unwrap();
        assert!(rt.send_message("NSMachPort", "socket",
            mach, &[]).is_err());
        assert!(rt.send_message("NSMachPort",
            "initWithTCPPort:", mach, &[iv(80)]).is_err());
        assert!(rt.send_message(cls, "machPort", port,
            &[]).is_err());
        let name = rt.nsstring("gate.socket");
        assert!(rt.send_message(cls, "portForName:", port,
            &[ov(name)]).is_err());
        // Invalidate is real; identity equality.
        rt.send_message(cls, "invalidate", port, &[])
            .unwrap();
        assert_eq!(rt.send_message(cls, "isValid", port,
            &[]).unwrap(), FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "isEqual:", port,
            &[ov(port)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:", port,
            &[ov(other)]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", port, &[])
            .unwrap(),
            rt.send_message(cls, "hash", other, &[])
                .unwrap());
    }
    #[test]
    fn port_coder_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSPortCoder";
        let ov = FoundationValue::Object;
        // Plain init: no ports, no components, no
        // connection, nothing to decode.
        let coder = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", coder, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "connection",
            coder, &[]).unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "decodePortObject",
            coder, &[]).unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "isBycopy", coder,
            &[]).unwrap(), FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "isByref", coder,
            &[]).unwrap(), FoundationValue::Bool(false));
        let desc_id = rt.send_message(cls, "description",
            coder, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("NSPortCoder"));
        assert!(desc.contains("components: 0"));
        assert!(desc.contains("encodedPorts: 0"));
        // Ports and components held as real values.
        let recv = rt.alloc_default("NSPort").unwrap();
        rt.send_message("NSPort", "init", recv, &[])
            .unwrap();
        let send = rt.alloc_default("NSMessagePort")
            .unwrap();
        rt.send_message("NSMessagePort", "init", send,
            &[]).unwrap();
        let data = rt.nsdata(&[1, 2, 3]);
        let comps = rt.nsarray(&[data, recv]);
        rt.send_message(cls,
            "initWithReceivePort:sendPort:components:",
            coder, &[ov(recv), ov(send), ov(comps)])
            .unwrap();
        let desc_id = rt.send_message(cls, "description",
            coder, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("components: 2"));
        // Bad ports or components raise, old stay.
        let number = rt.alloc_default("NSNumber").unwrap();
        assert!(rt.send_message(cls,
            "initWithReceivePort:sendPort:components:",
            coder, &[ov(number), ov(send), ov(comps)])
            .is_err());
        let bad_comps = rt.nsarray(&[number]);
        assert!(rt.send_message(cls,
            "initWithReceivePort:sendPort:components:",
            coder, &[ov(recv), ov(send), ov(bad_comps)])
            .is_err());
        assert!(rt.send_message(cls,
            "initWithReceivePort:sendPort:components:",
            coder, &[ov(recv), ov(send), ov(number)])
            .is_err());
        let desc_id = rt.send_message(cls, "description",
            coder, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc_id).unwrap()
            .contains("components: 2"));
        // encodePortObject holds ports in order;
        // decodePortObject answers them back FIFO.
        rt.send_message(cls, "encodePortObject:", coder,
            &[ov(recv)]).unwrap();
        rt.send_message(cls, "encodePortObject:", coder,
            &[ov(send)]).unwrap();
        assert!(rt.send_message(cls, "encodePortObject:",
            coder, &[ov(number)]).is_err());
        assert!(rt.send_message(cls, "encodePortObject:",
            coder, &[FoundationValue::Null]).is_err());
        assert_eq!(rt.send_message(cls, "decodePortObject",
            coder, &[]).unwrap(), ov(recv));
        assert_eq!(rt.send_message(cls, "decodePortObject",
            coder, &[]).unwrap(), ov(send));
        assert_eq!(rt.send_message(cls, "decodePortObject",
            coder, &[]).unwrap(), FoundationValue::Null);
        // Factory holds a fresh coder; nil ports and
        // nil components hold none.
        let other = rt.send_class_message(cls,
            "portCoderWithReceivePort:sendPort:components:",
            &[FoundationValue::Null,
              FoundationValue::Null,
              FoundationValue::Null])
            .unwrap().as_object().unwrap();
        assert_ne!(other, coder);
        assert_eq!(rt.send_message(cls, "connection",
            other, &[]).unwrap(), FoundationValue::Null);
        assert!(rt.send_class_message(cls,
            "portCoderWithReceivePort:sendPort:components:",
            &[ov(number), FoundationValue::Null,
              FoundationValue::Null]).is_err());
        // dispatch hands the held components off:
        // nothing is sent in-process and the held
        // components and encoded ports clear.
        rt.send_message(cls, "encodePortObject:", coder,
            &[ov(recv)]).unwrap();
        rt.send_message(cls, "dispatch", coder, &[])
            .unwrap();
        assert_eq!(rt.send_message(cls, "decodePortObject",
            coder, &[]).unwrap(), FoundationValue::Null);
        let desc_id = rt.send_message(cls, "description",
            coder, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("components: 0"));
        assert!(desc.contains("encodedPorts: 0"));
        // Coder selectors do not leak onto a port;
        // port selectors do not leak onto a coder.
        assert!(rt.send_message("NSPort",
            "encodePortObject:", recv, &[ov(recv)])
            .is_err());
        assert!(rt.send_message(cls, "isValid", coder,
            &[]).is_err());
        // Identity equality and hash.
        assert_eq!(rt.send_message(cls, "isEqual:", coder,
            &[ov(coder)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:", coder,
            &[ov(other)]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", coder, &[])
            .unwrap(),
            rt.send_message(cls, "hash", other, &[])
                .unwrap());
    }
    #[test]
    fn distant_object_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSDistantObject";
        let ov = FoundationValue::Object;
        // Plain init: no target, no protocol, no
        // connection.
        let proxy = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", proxy, &[]).unwrap();
        assert_eq!(rt.send_message(cls,
            "connectionForProxy", proxy, &[]).unwrap(),
            FoundationValue::Null);
        let desc_id = rt.send_message(cls, "description",
            proxy, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("NSDistantObject"));
        assert!(desc.contains("target: none"));
        assert!(desc.contains("local: false"));
        assert!(desc.contains("protocol: none"));
        // Target init holds the object; nil target,
        // non-nil connection, and non-object values
        // raise with old values staying.
        let target = rt.alloc_default("NSNumber").unwrap();
        let conn = rt.alloc_default("NSNumber").unwrap();
        rt.send_message(cls, "initWithTarget:connection:",
            proxy, &[ov(target), FoundationValue::Null])
            .unwrap();
        assert!(rt.send_message(cls,
            "initWithTarget:connection:", proxy,
            &[FoundationValue::Null,
              FoundationValue::Null]).is_err());
        assert!(rt.send_message(cls,
            "initWithTarget:connection:", proxy,
            &[ov(target), ov(conn)]).is_err());
        assert!(rt.send_message(cls,
            "initWithTarget:connection:", proxy,
            &[FoundationValue::Int(3),
              FoundationValue::Null]).is_err());
        let desc_id = rt.send_message(cls, "description",
            proxy, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("target: held"));
        assert!(desc.contains("local: false"));
        // Local init and factories hold real values.
        let local = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "initWithLocal:connection:",
            local, &[ov(target), FoundationValue::Null])
            .unwrap();
        let desc_id = rt.send_message(cls, "description",
            local, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc_id).unwrap()
            .contains("local: true"));
        let made = rt.send_class_message(cls,
            "proxyWithTarget:connection:",
            &[ov(target), FoundationValue::Null])
            .unwrap().as_object().unwrap();
        assert_ne!(made, proxy);
        assert!(rt.send_class_message(cls,
            "proxyWithLocal:connection:",
            &[FoundationValue::Null,
              FoundationValue::Null]).is_err());
        assert!(rt.send_class_message(cls,
            "proxyWithTarget:connection:",
            &[ov(target), ov(conn)]).is_err());
        // setProtocolForProxy holds and clears;
        // non-object raises with old value staying.
        let proto = rt.alloc_default("NSNumber").unwrap();
        rt.send_message(cls, "setProtocolForProxy:",
            proxy, &[ov(proto)]).unwrap();
        let desc_id = rt.send_message(cls, "description",
            proxy, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc_id).unwrap()
            .contains("protocol: held"));
        assert!(rt.send_message(cls,
            "setProtocolForProxy:", proxy,
            &[FoundationValue::Int(1)]).is_err());
        rt.send_message(cls, "setProtocolForProxy:",
            proxy, &[FoundationValue::Null]).unwrap();
        let desc_id = rt.send_message(cls, "description",
            proxy, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc_id).unwrap()
            .contains("protocol: none"));
        // initWithCoder clears to no target; a
        // non-object coder raises.
        assert!(rt.send_message(cls, "initWithCoder:",
            proxy, &[FoundationValue::Int(1)]).is_err());
        rt.send_message(cls, "initWithCoder:", proxy,
            &[ov(proto)]).unwrap();
        let desc_id = rt.send_message(cls, "description",
            proxy, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc_id).unwrap()
            .contains("target: none"));
        // Proxy selectors do not leak onto a number;
        // number selectors do not leak onto a proxy.
        assert!(rt.send_message("NSNumber",
            "connectionForProxy", target, &[]).is_err());
        assert!(rt.send_message(cls, "intValue", proxy,
            &[]).is_err());
        // Identity equality and hash.
        assert_eq!(rt.send_message(cls, "isEqual:",
            proxy, &[ov(proxy)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:",
            proxy, &[ov(made)]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", proxy,
            &[]).unwrap(),
            rt.send_message(cls, "hash", made, &[])
                .unwrap());
    }
    #[test]
    fn distant_object_request_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSDistantObjectRequest";
        let ov = FoundationValue::Object;
        // Plain init: no connection, no
        // conversation, no invocation, not
        // replied, no exception.
        let req = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", req, &[]).unwrap();
        for sel in ["connection", "conversation",
            "invocation"] {
            assert_eq!(rt.send_message(cls, sel, req,
                &[]).unwrap(), FoundationValue::Null);
        }
        let desc_id = rt.send_message(cls, "description",
            req, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("NSDistantObjectRequest"));
        assert!(desc.contains("connection: none"));
        assert!(desc.contains("conversation: none"));
        assert!(desc.contains("invocation: none"));
        assert!(desc.contains("replied: false"));
        assert!(desc.contains("exception: none"));
        // Reply with an object exception holds
        // it and marks replied; a non-object
        // exception raises with old values
        // staying.
        let exc = rt.alloc_default("NSNumber").unwrap();
        rt.send_message(cls, "replyWithException:", req,
            &[ov(exc)]).unwrap();
        let desc_id = rt.send_message(cls, "description",
            req, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("replied: true"));
        assert!(desc.contains("exception: held"));
        assert!(rt.send_message(cls,
            "replyWithException:", req,
            &[FoundationValue::Int(1)]).is_err());
        let desc_id = rt.send_message(cls, "description",
            req, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("replied: true"));
        assert!(desc.contains("exception: held"));
        // Reply with nil clears the exception
        // and stays replied.
        rt.send_message(cls, "replyWithException:", req,
            &[FoundationValue::Null]).unwrap();
        let desc_id = rt.send_message(cls, "description",
            req, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("replied: true"));
        assert!(desc.contains("exception: none"));
        // Re-init clears the reply state.
        rt.send_message(cls, "init", req, &[]).unwrap();
        let desc_id = rt.send_message(cls, "description",
            req, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("replied: false"));
        // Request selectors do not leak onto a
        // number; number selectors do not leak
        // onto the request.
        assert!(rt.send_message("NSNumber",
            "replyWithException:", exc,
            &[FoundationValue::Null]).is_err());
        assert!(rt.send_message(cls, "intValue", req,
            &[]).is_err());
        // Identity equality and hash.
        let other = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", other, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "isEqual:",
            req, &[ov(req)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:",
            req, &[ov(other)]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", req,
            &[]).unwrap(),
            rt.send_message(cls, "hash", other, &[])
                .unwrap());
    }
    #[test]
    fn markdown_parsing_options_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls =
            "NSAttributedStringMarkdownParsingOptions";
        let ov = FoundationValue::Object;
        // Plain init: Apple defaults, flags
        // off, policy 0, syntax 0, no language.
        let opts = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", opts, &[]).unwrap();
        for sel in ["allowsExtendedAttributes",
            "appliesSourcePositionAttributes"] {
            assert_eq!(rt.send_message(cls, sel, opts,
                &[]).unwrap(),
                FoundationValue::Bool(false));
        }
        for sel in ["failurePolicy",
            "interpretedSyntax"] {
            assert_eq!(rt.send_message(cls, sel, opts,
                &[]).unwrap(),
                FoundationValue::Int(0));
        }
        assert_eq!(rt.send_message(cls, "languageCode",
            opts, &[]).unwrap(),
            FoundationValue::Null);
        let desc_id = rt.send_message(cls, "description",
            opts, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains(
            "NSAttributedStringMarkdownParsingOptions"));
        assert!(desc.contains(
            "allowsExtendedAttributes: false"));
        assert!(desc.contains("failurePolicy: 0"));
        assert!(desc.contains("interpretedSyntax: 0"));
        assert!(desc.contains("languageCode: none"));
        // Setters hold validated real values.
        rt.send_message(cls,
            "setAllowsExtendedAttributes:", opts,
            &[FoundationValue::Bool(true)]).unwrap();
        rt.send_message(cls,
            "setAppliesSourcePositionAttributes:", opts,
            &[FoundationValue::Bool(true)]).unwrap();
        rt.send_message(cls, "setFailurePolicy:", opts,
            &[FoundationValue::Int(1)]).unwrap();
        rt.send_message(cls, "setInterpretedSyntax:",
            opts, &[FoundationValue::Int(2)]).unwrap();
        let lang = rt.nsstring("en");
        rt.send_message(cls, "setLanguageCode:", opts,
            &[ov(lang)]).unwrap();
        assert_eq!(rt.send_message(cls,
            "allowsExtendedAttributes", opts, &[])
            .unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "failurePolicy",
            opts, &[]).unwrap(),
            FoundationValue::Int(1));
        assert_eq!(rt.send_message(cls,
            "interpretedSyntax", opts, &[]).unwrap(),
            FoundationValue::Int(2));
        assert_eq!(rt.send_message(cls, "languageCode",
            opts, &[]).unwrap(), ov(lang));
        // Invalid values raise, old values stay.
        assert!(rt.send_message(cls,
            "setFailurePolicy:", opts,
            &[FoundationValue::Int(2)]).is_err());
        assert!(rt.send_message(cls,
            "setInterpretedSyntax:", opts,
            &[FoundationValue::Int(3)]).is_err());
        assert!(rt.send_message(cls,
            "setAllowsExtendedAttributes:", opts,
            &[ov(lang)]).is_err());
        let num = rt.alloc_default("NSNumber").unwrap();
        assert!(rt.send_message(cls,
            "setLanguageCode:", opts,
            &[ov(num)]).is_err());
        let empty = rt.nsstring("");
        assert!(rt.send_message(cls,
            "setLanguageCode:", opts,
            &[ov(empty)]).is_err());
        assert_eq!(rt.send_message(cls, "failurePolicy",
            opts, &[]).unwrap(),
            FoundationValue::Int(1));
        assert_eq!(rt.send_message(cls, "languageCode",
            opts, &[]).unwrap(), ov(lang));
        // Nil language code clears; re-init
        // restores defaults.
        rt.send_message(cls, "setLanguageCode:", opts,
            &[FoundationValue::Null]).unwrap();
        assert_eq!(rt.send_message(cls, "languageCode",
            opts, &[]).unwrap(),
            FoundationValue::Null);
        rt.send_message(cls, "init", opts, &[]).unwrap();
        assert_eq!(rt.send_message(cls,
            "allowsExtendedAttributes", opts, &[])
            .unwrap(), FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls,
            "interpretedSyntax", opts, &[]).unwrap(),
            FoundationValue::Int(0));
        // Option selectors do not leak onto a
        // number; number selectors do not leak
        // onto the options.
        assert!(rt.send_message("NSNumber",
            "setFailurePolicy:", num,
            &[FoundationValue::Int(1)]).is_err());
        assert!(rt.send_message(cls, "intValue", opts,
            &[]).is_err());
        // Identity equality and hash.
        let other = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", other, &[])
            .unwrap();
        assert_eq!(rt.send_message(cls, "isEqual:",
            opts, &[ov(opts)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:",
            opts, &[ov(other)]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", opts,
            &[]).unwrap(),
            rt.send_message(cls, "hash", other, &[])
                .unwrap());
    }
    #[test]
    fn class_description_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSClassDescription";
        let ov = FoundationValue::Object;
        // Plain init: no described class, no
        // registration, empty key arrays.
        let desc = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", desc, &[]).unwrap();
        for sel in ["attributeKeys",
            "toOneRelationshipKeys",
            "toManyRelationshipKeys"] {
            let keys = rt.send_message(cls, sel, desc,
                &[]).unwrap().as_object().unwrap();
            assert_eq!(rt.nsarray_count(keys).unwrap(), 0);
        }
        let text_id = rt.send_message(cls, "description",
            desc, &[]).unwrap().as_object().unwrap();
        let text = rt.string_value(text_id).unwrap();
        assert!(text.contains("NSClassDescription"));
        assert!(text.contains("described: none"));
        assert!(text.contains("registered: none"));
        assert!(text.contains("attributeKeys: 0"));
        // initWithForClass: holds the described
        // class; inverse key answers nil.
        let described = rt.alloc_default("NSNumber")
            .unwrap();
        rt.send_message(cls, "initWithForClass:", desc,
            &[ov(described)]).unwrap();
        let key = rt.nsstring("owner");
        assert_eq!(rt.send_message(cls,
            "inverseForRelationshipKey:", desc,
            &[ov(key)]).unwrap(),
            FoundationValue::Null);
        // register:for: holds the pair;
        // invalidate clears the registration.
        let other_desc = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", other_desc, &[])
            .unwrap();
        rt.send_message(cls, "register:for:", desc,
            &[ov(other_desc), ov(described)]).unwrap();
        let text_id = rt.send_message(cls, "description",
            desc, &[]).unwrap().as_object().unwrap();
        let text = rt.string_value(text_id).unwrap();
        assert!(text.contains("described: held"));
        assert!(text.contains("registered: held"));
        assert!(text.contains("registeredFor: held"));
        rt.send_message(cls,
            "invalidateClassDescriptionCache", desc, &[])
            .unwrap();
        let text_id = rt.send_message(cls, "description",
            desc, &[]).unwrap().as_object().unwrap();
        let text = rt.string_value(text_id).unwrap();
        assert!(text.contains("described: held"));
        assert!(text.contains("registered: none"));
        // Invalid values raise, old values stay.
        assert!(rt.send_message(cls, "initWithFor:",
            desc, &[FoundationValue::Null]).is_err());
        assert!(rt.send_message(cls,
            "initWithForClass:", desc,
            &[FoundationValue::Int(3)]).is_err());
        assert!(rt.send_message(cls, "register:for:",
            desc,
            &[FoundationValue::Null, ov(described)])
            .is_err());
        assert!(rt.send_message(cls, "register:for:",
            desc,
            &[ov(other_desc), FoundationValue::Null])
            .is_err());
        assert!(rt.send_message(cls,
            "inverseForRelationshipKey:", desc,
            &[ov(described)]).is_err());
        let empty = rt.nsstring("");
        assert!(rt.send_message(cls,
            "inverseForRelationshipKey:", desc,
            &[ov(empty)]).is_err());
        let text_id = rt.send_message(cls, "description",
            desc, &[]).unwrap().as_object().unwrap();
        let text = rt.string_value(text_id).unwrap();
        assert!(text.contains("described: held"));
        assert!(text.contains("registered: none"));
        // initWithFor: also holds; re-init
        // clears described and registration.
        rt.send_message(cls, "initWithFor:", desc,
            &[ov(described)]).unwrap();
        rt.send_message(cls, "init", desc, &[]).unwrap();
        let text_id = rt.send_message(cls, "description",
            desc, &[]).unwrap().as_object().unwrap();
        let text = rt.string_value(text_id).unwrap();
        assert!(text.contains("described: none"));
        // Description selectors do not leak
        // onto a number; number selectors do
        // not leak onto the description.
        assert!(rt.send_message("NSNumber",
            "attributeKeys", described, &[]).is_err());
        assert!(rt.send_message(cls, "intValue", desc,
            &[]).is_err());
        // Identity equality and hash.
        assert_eq!(rt.send_message(cls, "isEqual:",
            desc, &[ov(desc)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:",
            desc, &[ov(other_desc)]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", desc,
            &[]).unwrap(),
            rt.send_message(cls, "hash", other_desc, &[])
                .unwrap());
    }
    #[test]
    fn script_class_description_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSScriptClassDescription";
        let ov = FoundationValue::Object;
        // Plain init: no names, no dictionary.
        let desc = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", desc, &[]).unwrap();
        for sel in ["suiteName", "className",
            "implementationClassName",
            "defaultSubcontainerAttributeKey"] {
            assert_eq!(rt.send_message(cls, sel, desc,
                &[]).unwrap(), FoundationValue::Null);
        }
        assert_eq!(rt.send_message(cls,
            "appleEventCode", desc, &[]).unwrap(),
            FoundationValue::Int(0));
        // Suite dictionary with one attribute,
        // one to-many relationship, one command.
        let k_code = rt.nsstring("AppleEventCode");
        let v_pnam = rt.nsstring("pnam");
        let k_type = rt.nsstring("Type");
        let v_nsstring = rt.nsstring("NSString");
        let k_access = rt.nsstring("Access");
        let v_r = rt.nsstring("r");
        let name_entry = rt.nsdictionary(&[
            (k_code, v_pnam), (k_type, v_nsstring),
            (k_access, v_r),
        ]).unwrap();
        let k_name = rt.nsstring("name");
        let attrs = rt.nsdictionary(&[
            (k_name, name_entry),
        ]).unwrap();
        let v_ckid = rt.nsstring("cKid");
        let k_ordered = rt.nsstring("Ordered");
        let v_yes = rt.nsstring("YES");
        let kids_entry = rt.nsdictionary(&[
            (k_code, v_ckid), (k_ordered, v_yes),
        ]).unwrap();
        let k_kids = rt.nsstring("kids");
        let to_many = rt.nsdictionary(&[
            (k_kids, kids_entry),
        ]).unwrap();
        let k_selector = rt.nsstring("Selector");
        let v_sel = rt.nsstring("handleKids:");
        let cmd_entry = rt.nsdictionary(&[
            (k_selector, v_sel),
        ]).unwrap();
        let k_cmd = rt.nsstring("countKids");
        let commands = rt.nsdictionary(&[
            (k_cmd, cmd_entry),
        ]).unwrap();
        let v_cdoc = rt.nsstring("cDoc");
        let k_attrs = rt.nsstring("Attributes");
        let k_tomany =
            rt.nsstring("ToManyRelationships");
        let k_commands = rt.nsstring("Commands");
        let suite_dict = rt.nsdictionary(&[
            (k_code, v_cdoc), (k_attrs, attrs),
            (k_tomany, to_many),
            (k_commands, commands),
        ]).unwrap();
        let suite = rt.nsstring("MySuite");
        let class = rt.nsstring("document");
        rt.send_message(cls,
            "initWithSuiteName:className:dictionary:",
            desc, &[ov(suite), ov(class),
                ov(suite_dict)]).unwrap();
        let got = rt.send_message(cls, "suiteName",
            desc, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(got).unwrap(),
            "MySuite");
        let got = rt.send_message(cls, "className",
            desc, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(got).unwrap(),
            "document");
        let code = rt.send_message(cls,
            "appleEventCode", desc, &[]).unwrap();
        assert_eq!(code, FoundationValue::Int(
            0x63446f63));
        assert_eq!(rt.send_message(cls,
            "matchesAppleEventCode:", desc,
            &[FoundationValue::Int(0x63446f63)])
            .unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls,
            "matchesAppleEventCode:", desc,
            &[FoundationValue::Int(1)]).unwrap(),
            FoundationValue::Bool(false));
        let keys = rt.send_message(cls,
            "attributeKeys", desc, &[]).unwrap()
            .as_object().unwrap();
        assert_eq!(rt.nsarray_count(keys).unwrap(), 1);
        let keys = rt.send_message(cls,
            "toManyRelationshipKeys", desc, &[])
            .unwrap().as_object().unwrap();
        assert_eq!(rt.nsarray_count(keys).unwrap(), 1);
        let name_key = rt.nsstring("name");
        assert_eq!(rt.send_message(cls,
            "hasPropertyForKey:", desc,
            &[ov(name_key)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls,
            "isReadOnlyKey:", desc,
            &[ov(name_key)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls,
            "hasWritablePropertyForKey:", desc,
            &[ov(name_key)]).unwrap(),
            FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls,
            "appleEventCodeForKey:", desc,
            &[ov(name_key)]).unwrap(),
            FoundationValue::Int(0x706e616d));
        let got = rt.send_message(cls, "typeForKey:",
            desc, &[ov(name_key)]).unwrap()
            .as_object().unwrap();
        assert_eq!(rt.string_value(got).unwrap(),
            "NSString");
        let got = rt.send_message(cls,
            "keyWithAppleEventCode:", desc,
            &[FoundationValue::Int(0x706e616d)])
            .unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(got).unwrap(),
            "name");
        let kids_key = rt.nsstring("kids");
        assert_eq!(rt.send_message(cls,
            "hasOrderedToManyRelationshipForKey:",
            desc, &[ov(kids_key)]).unwrap(),
            FoundationValue::Bool(true));
        let cmd_key = rt.nsstring("countKids");
        assert_eq!(rt.send_message(cls,
            "supportsCommand:", desc,
            &[ov(cmd_key)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls,
            "selectorForCommand:", desc,
            &[ov(cmd_key)]).unwrap(),
            FoundationValue::String(
                "handleKids:".to_string()));
        // Invalid values raise, old values stay.
        assert!(rt.send_message(cls,
            "initWithSuiteName:className:dictionary:",
            desc, &[FoundationValue::Null, ov(class),
                ov(suite_dict)]).is_err());
        assert!(rt.send_message(cls,
            "initWithSuiteName:className:dictionary:",
            desc, &[ov(suite), ov(class),
                FoundationValue::Null]).is_err());
        assert!(rt.send_message(cls,
            "hasPropertyForKey:", desc,
            &[FoundationValue::Null]).is_err());
        assert!(rt.send_message(cls,
            "matchesAppleEventCode:", desc,
            &[ov(name_key)]).is_err());
        let got = rt.send_message(cls, "suiteName",
            desc, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(got).unwrap(),
            "MySuite");
        // initWithFor: holds; re-init clears.
        let described = rt.alloc_default("NSNumber")
            .unwrap();
        rt.send_message(cls, "initWithFor:", desc,
            &[ov(described)]).unwrap();
        rt.send_message(cls, "init", desc, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "suiteName",
            desc, &[]).unwrap(), FoundationValue::Null);
        // Selectors do not leak either way.
        assert!(rt.send_message("NSNumber",
            "suiteName", described, &[]).is_err());
        assert!(rt.send_message(cls, "intValue", desc,
            &[]).is_err());
        // Identity equality and hash.
        let other = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", other, &[])
            .unwrap();
        assert_eq!(rt.send_message(cls, "isEqual:",
            desc, &[ov(desc)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:",
            desc, &[ov(other)]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", desc,
            &[]).unwrap(),
            rt.send_message(cls, "hash", other, &[])
                .unwrap());
    }
    #[test]
    fn script_coercion_handler_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSScriptCoercionHandler";
        let ov = FoundationValue::Object;
        // Shared handler is one singleton;
        // plain init holds no coercers.
        let shared = obj(send_class(&mut rt, cls,
            "sharedCoercionHandler", &[]));
        let shared2 = obj(send_class(&mut rt, cls,
            "shared", &[]));
        assert_eq!(shared, shared2);
        let handler = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", handler, &[])
            .unwrap();
        assert_ne!(handler, shared);
        let desc = rt.send_message(cls, "description",
            handler, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc).unwrap()
            .contains("coercers: 0"));
        // Class stand-ins by class name.
        let c_string = rt.alloc_default("NSString")
            .unwrap();
        let c_number = rt.alloc_default("NSNumber")
            .unwrap();
        let c_url = rt.alloc_default("NSURL").unwrap();
        let c_array = rt.alloc_default("NSArray")
            .unwrap();
        let c_set = rt.alloc_default("NSSet").unwrap();
        let c_date = rt.alloc_default("NSDate").unwrap();
        let coerce = |rt: &mut FoundationRuntime,
                      value: ObjectId,
                      to: ObjectId| {
            rt.send_message(cls, "coerceValue:toClass:",
                handler, &[ov(value), ov(to)]).unwrap()
                .as_object().unwrap()
        };
        // Built-in coercions run for real.
        let text = rt.nsstring("42");
        let num = coerce(&mut rt, text, c_number);
        assert_eq!(rt.nsnumber_int_value(num).unwrap(),
            42);
        let text = rt.nsstring("2.5");
        let num = coerce(&mut rt, text, c_number);
        assert_eq!(rt.nsnumber_double_value(num)
            .unwrap(), 2.5);
        let seven = rt.nsnumber_int(7);
        let rendered = coerce(&mut rt, seven, c_string);
        assert_eq!(rt.string_value(rendered).unwrap(),
            "7");
        let link = rt.nsstring("https://example.com/x");
        let url = coerce(&mut rt, link, c_url);
        assert_eq!(rt.class_name_of(url).unwrap(),
            "NSURL");
        let back = coerce(&mut rt, url, c_string);
        assert_eq!(rt.string_value(back).unwrap(),
            "https://example.com/x");
        let wrapped = coerce(&mut rt, text, c_array);
        assert_eq!(rt.nsarray_count(wrapped).unwrap(), 1);
        let set = coerce(&mut rt, wrapped, c_set);
        assert_eq!(rt.class_name_of(set).unwrap(),
            "NSSet");
        // Identity and unknown coercion return
        // the value itself; nil stays nil.
        assert_eq!(coerce(&mut rt, text, c_string), text);
        assert_eq!(coerce(&mut rt, text, c_date), text);
        assert_eq!(rt.send_message(cls,
            "coerceValue:toClass:", handler,
            &[FoundationValue::Null, ov(c_string)])
            .unwrap(), FoundationValue::Null);
        // Registered host coercer dispatched
        // for real: NSNumberFormatter renders
        // the number even toward NSURL.
        let formatter = rt.alloc_default(
            "NSNumberFormatter").unwrap();
        rt.send_message(cls,
            "registerCoercer:selector:toConvertFromClass:toClass:",
            handler, &[ov(formatter),
                FoundationValue::String(
                    "stringFromNumber:".to_string()),
                ov(c_number), ov(c_url)]).unwrap();
        let rendered = coerce(&mut rt, seven, c_url);
        assert_eq!(rt.string_value(rendered).unwrap(),
            "7");
        // Guest coercer held opaque: value
        // returns unchanged.
        let date = rt.alloc_default("NSDate").unwrap();
        rt.send_message(cls,
            "registerCoercer:selector:toConvertFrom:to:",
            handler, &[FoundationValue::GuestAddr(0x1234),
                FoundationValue::String(
                    "coerceDate:".to_string()),
                ov(c_date), ov(c_string)]).unwrap();
        assert_eq!(coerce(&mut rt, date, c_string), date);
        let desc = rt.send_message(cls, "description",
            handler, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc).unwrap();
        assert!(desc.contains("coercers: 2"));
        assert!(desc.contains(
            "NSNumber->NSURL via stringFromNumber:"));
        // Invalid values raise, old stay.
        assert!(rt.send_message(cls,
            "registerCoercer:selector:toConvertFromClass:toClass:",
            handler, &[FoundationValue::Null,
                FoundationValue::String(
                    "x:".to_string()),
                ov(c_number), ov(c_url)]).is_err());
        assert!(rt.send_message(cls,
            "registerCoercer:selector:toConvertFromClass:toClass:",
            handler, &[ov(formatter),
                FoundationValue::String(String::new()),
                ov(c_number), ov(c_url)]).is_err());
        assert!(rt.send_message(cls,
            "registerCoercer:selector:toConvertFromClass:toClass:",
            handler, &[ov(formatter),
                FoundationValue::String(
                    "x:".to_string()),
                FoundationValue::Null,
                ov(c_url)]).is_err());
        assert!(rt.send_message(cls,
            "coerceValue:toClass:", handler,
            &[ov(seven), FoundationValue::Null])
            .is_err());
        let desc = rt.send_message(cls, "description",
            handler, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc).unwrap()
            .contains("coercers: 2"));
        // Re-init clears registrations.
        rt.send_message(cls, "init", handler, &[])
            .unwrap();
        assert_eq!(coerce(&mut rt, seven, c_url), seven);
        // Selectors do not leak either way.
        assert!(rt.send_message("NSNumber",
            "coerceValue:toClass:", seven,
            &[ov(seven), ov(c_string)]).is_err());
        assert!(rt.send_message(cls, "intValue", handler,
            &[]).is_err());
        // Identity equality and hash.
        let other = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", other, &[])
            .unwrap();
        assert_eq!(rt.send_message(cls, "isEqual:",
            handler, &[ov(handler)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:",
            handler, &[ov(other)]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", handler,
            &[]).unwrap(),
            rt.send_message(cls, "hash", other, &[])
                .unwrap());
    }
    #[test]
    fn script_command_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSScriptCommand";
        let ov = FoundationValue::Object;
        // No command executing: current nil.
        assert_eq!(send_class(&mut rt, cls,
            "currentCommand", &[]),
            FoundationValue::Null);
        // Plain init: nothing held, not
        // well formed, empty evaluations.
        let cmd = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", cmd, &[]).unwrap();
        for sel in ["commandDescription", "appleEvent",
            "arguments", "directParameter",
            "receiversSpecifier", "scriptErrorString",
            "scriptErrorOffendingObjectDescriptor",
            "scriptErrorExpectedTypeDescriptor"] {
            assert_eq!(rt.send_message(cls, sel, cmd,
                &[]).unwrap(), FoundationValue::Null);
        }
        assert_eq!(rt.send_message(cls, "isWellFormed",
            cmd, &[]).unwrap(),
            FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls,
            "scriptErrorNumber", cmd, &[]).unwrap(),
            FoundationValue::Int(0));
        let eval = rt.send_message(cls,
            "evaluatedArguments", cmd, &[]).unwrap()
            .as_object().unwrap();
        assert_eq!(rt.nsdictionary_count(eval).unwrap(),
            0);
        let receivers = rt.send_message(cls,
            "evaluatedReceivers", cmd, &[]).unwrap()
            .as_object().unwrap();
        assert_eq!(rt.nsarray_count(receivers).unwrap(),
            0);
        // Description, arguments, direct
        // parameter and receivers held.
        let desc_obj = rt.alloc_default("NSObject")
            .unwrap();
        rt.send_message(cls,
            "initWithCommandDescription:", cmd,
            &[ov(desc_obj)]).unwrap();
        assert_eq!(rt.send_message(cls, "isWellFormed",
            cmd, &[]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls,
            "commandDescription", cmd, &[]).unwrap(),
            ov(desc_obj));
        let key = rt.nsstring("count");
        let five = rt.nsnumber_int(5);
        let arguments = rt.nsdictionary(&[(key, five)])
            .unwrap();
        rt.send_message(cls, "setArguments:", cmd,
            &[ov(arguments)]).unwrap();
        assert_eq!(rt.send_message(cls, "arguments",
            cmd, &[]).unwrap(), ov(arguments));
        assert_eq!(rt.send_message(cls,
            "evaluatedArguments", cmd, &[]).unwrap(),
            ov(arguments));
        let direct = rt.nsstring("target");
        rt.send_message(cls, "setDirectParameter:", cmd,
            &[ov(direct)]).unwrap();
        assert_eq!(rt.send_message(cls,
            "directParameter", cmd, &[]).unwrap(),
            ov(direct));
        let specifier = rt.alloc_default("NSObject")
            .unwrap();
        rt.send_message(cls, "setReceiversSpecifier:",
            cmd, &[ov(specifier)]).unwrap();
        let receivers = rt.send_message(cls,
            "evaluatedReceivers", cmd, &[]).unwrap()
            .as_object().unwrap();
        assert_eq!(rt.nsarray_count(receivers).unwrap(),
            1);
        // Base command executes to nil;
        // suspend and resume hold state.
        assert_eq!(rt.send_message(cls, "executeCommand",
            cmd, &[]).unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls,
            "performDefaultImplementation", cmd, &[])
            .unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls,
            "suspendExecution", cmd, &[]).unwrap(),
            FoundationValue::Bool(true));
        let result = rt.nsstring("done");
        rt.send_message(cls, "resumeExecutionWithResult:",
            cmd, &[ov(result)]).unwrap();
        let desc = rt.send_message(cls, "description",
            cmd, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc).unwrap();
        assert!(desc.contains("suspended: false"));
        assert!(desc.contains("result: held"));
        // Script error state held.
        rt.send_message(cls, "setScriptErrorNumber:",
            cmd, &[FoundationValue::Int(-1728)])
            .unwrap();
        let message = rt.nsstring("no such object");
        rt.send_message(cls, "setScriptErrorString:",
            cmd, &[ov(message)]).unwrap();
        assert_eq!(rt.send_message(cls,
            "scriptErrorNumber", cmd, &[]).unwrap(),
            FoundationValue::Int(-1728));
        let got = rt.send_message(cls,
            "scriptErrorString", cmd, &[]).unwrap()
            .as_object().unwrap();
        assert_eq!(rt.string_value(got).unwrap(),
            "no such object");
        // Invalid values raise, old stay.
        assert!(rt.send_message(cls,
            "initWithCommandDescription:", cmd,
            &[FoundationValue::Null]).is_err());
        assert!(rt.send_message(cls, "setArguments:",
            cmd, &[FoundationValue::Int(3)]).is_err());
        assert!(rt.send_message(cls,
            "setScriptErrorNumber:", cmd,
            &[ov(message)]).is_err());
        assert!(rt.send_message(cls,
            "setScriptErrorString:", cmd,
            &[ov(five)]).is_err());
        assert_eq!(rt.send_message(cls, "arguments",
            cmd, &[]).unwrap(), ov(arguments));
        assert_eq!(rt.send_message(cls,
            "scriptErrorNumber", cmd, &[]).unwrap(),
            FoundationValue::Int(-1728));
        // Nil clears a setter; re-init
        // clears everything.
        rt.send_message(cls, "setDirectParameter:", cmd,
            &[FoundationValue::Null]).unwrap();
        assert_eq!(rt.send_message(cls,
            "directParameter", cmd, &[]).unwrap(),
            FoundationValue::Null);
        rt.send_message(cls, "init", cmd, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "isWellFormed",
            cmd, &[]).unwrap(),
            FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "arguments",
            cmd, &[]).unwrap(), FoundationValue::Null);
        // Selectors do not leak either way.
        assert!(rt.send_message("NSNumber",
            "executeCommand", five, &[]).is_err());
        assert!(rt.send_message(cls, "intValue", cmd,
            &[]).is_err());
        // Identity equality and hash.
        let other = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", other, &[])
            .unwrap();
        assert_eq!(rt.send_message(cls, "isEqual:",
            cmd, &[ov(cmd)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:",
            cmd, &[ov(other)]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", cmd,
            &[]).unwrap(),
            rt.send_message(cls, "hash", other, &[])
                .unwrap());
    }
    #[test]
    fn protocol_checker_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSProtocolChecker";
        let ov = FoundationValue::Object;
        // Plain init: no target, no protocol.
        let checker = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", checker, &[])
            .unwrap();
        assert_eq!(rt.send_message(cls, "target",
            checker, &[]).unwrap(),
            FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "protocol",
            checker, &[]).unwrap(),
            FoundationValue::Null);
        let desc_id = rt.send_message(cls, "description",
            checker, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("NSProtocolChecker"));
        assert!(desc.contains("target: none"));
        assert!(desc.contains("protocol: none"));
        // Target init holds both values; nil or
        // non-object values raise with old
        // values staying.
        let target = rt.alloc_default("NSNumber").unwrap();
        let proto = rt.alloc_default("NSNumber").unwrap();
        rt.send_message(cls, "initWithTarget:protocol:",
            checker, &[ov(target), ov(proto)]).unwrap();
        assert_eq!(rt.send_message(cls, "target",
            checker, &[]).unwrap(), ov(target));
        assert_eq!(rt.send_message(cls, "protocol",
            checker, &[]).unwrap(), ov(proto));
        assert!(rt.send_message(cls,
            "initWithTarget:protocol:", checker,
            &[FoundationValue::Null, ov(proto)])
            .is_err());
        assert!(rt.send_message(cls,
            "initWithTarget:protocol:", checker,
            &[ov(target), FoundationValue::Null])
            .is_err());
        assert!(rt.send_message(cls,
            "initWithTarget:protocol:", checker,
            &[FoundationValue::Int(1), ov(proto)])
            .is_err());
        assert!(rt.send_message(cls,
            "initWithTarget:protocol:", checker,
            &[ov(target), FoundationValue::Int(1)])
            .is_err());
        assert_eq!(rt.send_message(cls, "target",
            checker, &[]).unwrap(), ov(target));
        assert_eq!(rt.send_message(cls, "protocol",
            checker, &[]).unwrap(), ov(proto));
        let desc_id = rt.send_message(cls, "description",
            checker, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("target: held"));
        assert!(desc.contains("protocol: held"));
        // Factory holds its values; bad values
        // raise.
        let made = rt.send_class_message(cls,
            "protocolCheckerWithTarget:protocol:",
            &[ov(proto), ov(target)])
            .unwrap().as_object().unwrap();
        assert_ne!(made, checker);
        assert_eq!(rt.send_message(cls, "target",
            made, &[]).unwrap(), ov(proto));
        assert_eq!(rt.send_message(cls, "protocol",
            made, &[]).unwrap(), ov(target));
        assert!(rt.send_class_message(cls,
            "protocolCheckerWithTarget:protocol:",
            &[FoundationValue::Null, ov(proto)])
            .is_err());
        // Re-init clears both values.
        rt.send_message(cls, "init", checker, &[])
            .unwrap();
        assert_eq!(rt.send_message(cls, "target",
            checker, &[]).unwrap(),
            FoundationValue::Null);
        // Checker selectors do not leak onto a
        // number; number selectors do not leak
        // onto the checker.
        assert!(rt.send_message("NSNumber", "target",
            target, &[]).is_err());
        assert!(rt.send_message(cls, "intValue",
            checker, &[]).is_err());
        // Identity equality and hash.
        assert_eq!(rt.send_message(cls, "isEqual:",
            checker, &[ov(checker)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:",
            checker, &[ov(made)]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", checker,
            &[]).unwrap(),
            rt.send_message(cls, "hash", made, &[])
                .unwrap());
    }
    #[test]
    fn connection_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSConnection";
        let ov = FoundationValue::Object;
        // Plain init: no ports, no root object,
        // no delegate, default mode, zero
        // timeouts, valid.
        let conn = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", conn, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "receivePort",
            conn, &[]).unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "sendPort",
            conn, &[]).unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "rootObject",
            conn, &[]).unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "delegate",
            conn, &[]).unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "isValid",
            conn, &[]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "requestTimeout",
            conn, &[]).unwrap(),
            FoundationValue::Double(0.0));
        assert_eq!(rt.send_message(cls, "replyTimeout",
            conn, &[]).unwrap(),
            FoundationValue::Double(0.0));
        let modes = rt.send_message(cls, "requestModes",
            conn, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.nsarray_count(modes).unwrap(), 1);
        let first = rt.nsarray_object_at(modes, 0)
            .unwrap();
        assert_eq!(rt.string_value(first).unwrap(),
            "NSDefaultRunLoopMode");
        let desc_id = rt.send_message(cls, "description",
            conn, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("NSConnection"));
        assert!(desc.contains("receivePort: none"));
        assert!(desc.contains("valid: true"));
        // Port init holds validated ports; bad
        // ports raise with old values staying.
        let recv = rt.alloc_default("NSPort").unwrap();
        rt.send_message("NSPort", "init", recv, &[])
            .unwrap();
        let send = rt.alloc_default("NSMessagePort")
            .unwrap();
        rt.send_message("NSMessagePort", "init", send,
            &[]).unwrap();
        let number = rt.alloc_default("NSNumber")
            .unwrap();
        rt.send_message(cls,
            "initWithReceivePort:sendPort:", conn,
            &[ov(recv), ov(send)]).unwrap();
        assert_eq!(rt.send_message(cls, "receivePort",
            conn, &[]).unwrap(), ov(recv));
        assert_eq!(rt.send_message(cls, "sendPort",
            conn, &[]).unwrap(), ov(send));
        assert!(rt.send_message(cls,
            "initWithReceivePort:sendPort:", conn,
            &[ov(number), ov(send)]).is_err());
        assert_eq!(rt.send_message(cls, "receivePort",
            conn, &[]).unwrap(), ov(recv));
        // Factory holds its ports; bad port raises.
        let made = rt.send_class_message(cls,
            "connectionWithReceivePort:sendPort:",
            &[ov(send), ov(recv)])
            .unwrap().as_object().unwrap();
        assert_ne!(made, conn);
        assert_eq!(rt.send_message(cls, "receivePort",
            made, &[]).unwrap(), ov(send));
        assert!(rt.send_class_message(cls,
            "connectionWithReceivePort:sendPort:",
            &[ov(number), ov(recv)]).is_err());
        // Root object and delegate hold and clear;
        // non-object raises.
        rt.send_message(cls, "setRootObject:", conn,
            &[ov(number)]).unwrap();
        assert_eq!(rt.send_message(cls, "rootObject",
            conn, &[]).unwrap(), ov(number));
        assert!(rt.send_message(cls, "setRootObject:",
            conn, &[FoundationValue::Int(1)]).is_err());
        rt.send_message(cls, "setDelegate:", conn,
            &[ov(recv)]).unwrap();
        assert_eq!(rt.send_message(cls, "delegate",
            conn, &[]).unwrap(), ov(recv));
        rt.send_message(cls, "setRootObject:", conn,
            &[FoundationValue::Null]).unwrap();
        assert_eq!(rt.send_message(cls, "rootObject",
            conn, &[]).unwrap(), FoundationValue::Null);
        // Timeouts hold; negative or non-number
        // raises with old value staying.
        rt.send_message(cls, "setRequestTimeout:", conn,
            &[FoundationValue::Double(2.5)]).unwrap();
        assert_eq!(rt.send_message(cls, "requestTimeout",
            conn, &[]).unwrap(),
            FoundationValue::Double(2.5));
        assert!(rt.send_message(cls,
            "setRequestTimeout:", conn,
            &[FoundationValue::Double(-1.0)]).is_err());
        assert!(rt.send_message(cls, "setReplyTimeout:",
            conn, &[ov(number)]).is_err());
        assert_eq!(rt.send_message(cls, "requestTimeout",
            conn, &[]).unwrap(),
            FoundationValue::Double(2.5));
        rt.send_message(cls, "setReplyTimeout:", conn,
            &[FoundationValue::Int(3)]).unwrap();
        assert_eq!(rt.send_message(cls, "replyTimeout",
            conn, &[]).unwrap(),
            FoundationValue::Double(3.0));
        // Request modes add without duplicates
        // and remove; bad modes raise.
        let mode = rt.nsstring("NSConnectionReplyMode");
        rt.send_message(cls, "addRequestMode:", conn,
            &[ov(mode)]).unwrap();
        rt.send_message(cls, "addRequestMode:", conn,
            &[ov(mode)]).unwrap();
        let modes = rt.send_message(cls, "requestModes",
            conn, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.nsarray_count(modes).unwrap(), 2);
        assert!(rt.send_message(cls, "addRequestMode:",
            conn, &[ov(number)]).is_err());
        let empty = rt.nsstring("");
        assert!(rt.send_message(cls, "addRequestMode:",
            conn, &[ov(empty)]).is_err());
        rt.send_message(cls, "removeRequestMode:", conn,
            &[ov(mode)]).unwrap();
        let modes = rt.send_message(cls, "requestModes",
            conn, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.nsarray_count(modes).unwrap(), 1);
        // Invalidate is real; re-init restores.
        rt.send_message(cls, "invalidate", conn, &[])
            .unwrap();
        assert_eq!(rt.send_message(cls, "isValid",
            conn, &[]).unwrap(),
            FoundationValue::Bool(false));
        rt.send_message(cls, "init", conn, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "isValid",
            conn, &[]).unwrap(),
            FoundationValue::Bool(true));
        // Connection selectors do not leak onto a
        // port; port selectors do not leak onto
        // a connection.
        assert!(rt.send_message("NSPort", "rootObject",
            recv, &[]).is_err());
        assert!(rt.send_message(cls,
            "scheduleInRunLoop:forMode:", conn,
            &[ov(recv), ov(mode)]).is_err());
        // Identity equality and hash.
        assert_eq!(rt.send_message(cls, "isEqual:",
            conn, &[ov(conn)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:",
            conn, &[ov(made)]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", conn,
            &[]).unwrap(),
            rt.send_message(cls, "hash", made, &[])
                .unwrap());
    }
    #[test]
    fn distributed_lock_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSDistributedLock";
        let ov = FoundationValue::Object;
        // Plain init: no path, no lock, no date;
        // lock operations raise.
        let lock = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", lock, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "lockDate", lock,
            &[]).unwrap(), FoundationValue::Null);
        assert!(rt.send_message(cls, "tryLock", lock,
            &[]).is_err());
        assert!(rt.send_message(cls, "unlock", lock,
            &[]).is_err());
        assert!(rt.send_message(cls, "breakLock", lock,
            &[]).is_err());
        let desc_id = rt.send_message(cls, "description",
            lock, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("NSDistributedLock"));
        assert!(desc.contains("path: none"));
        assert!(desc.contains("locked: false"));
        // Path init holds the path unlocked; bad
        // paths raise with old values staying.
        let path = rt.nsstring("/tmp/gate.distlock");
        rt.send_message(cls, "initWithPath:", lock,
            &[ov(path)]).unwrap();
        assert!(rt.send_message(cls, "initWithPath:",
            lock, &[FoundationValue::Null]).is_err());
        let empty = rt.nsstring("");
        assert!(rt.send_message(cls, "initWithPath:",
            lock, &[ov(empty)]).is_err());
        let number = rt.alloc_default("NSNumber").unwrap();
        assert!(rt.send_message(cls, "initWithPath:",
            lock, &[ov(number)]).is_err());
        // tryLock holds for real with a date; a
        // second lock at the same path contends.
        assert_eq!(rt.send_message(cls, "tryLock", lock,
            &[]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "tryLock", lock,
            &[]).unwrap(), FoundationValue::Bool(false));
        let date = rt.send_message(cls, "lockDate", lock,
            &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.class_name_of(date).unwrap(), "NSDate");
        let other = rt.send_class_message(cls,
            "lockWithPath:", &[ov(path)])
            .unwrap().as_object().unwrap();
        assert_ne!(other, lock);
        assert_eq!(rt.send_message(cls, "tryLock", other,
            &[]).unwrap(), FoundationValue::Bool(false));
        let other_date = rt.send_message(cls, "lockDate",
            other, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.class_name_of(other_date).unwrap(),
            "NSDate");
        // A different path does not contend.
        let path2 = rt.nsstring("/tmp/gate.distlock2");
        let free = rt.send_class_message(cls,
            "lockWithPath:", &[ov(path2)])
            .unwrap().as_object().unwrap();
        assert_eq!(rt.send_message(cls, "tryLock", free,
            &[]).unwrap(), FoundationValue::Bool(true));
        assert!(rt.send_class_message(cls, "lockWithPath:",
            &[FoundationValue::Null]).is_err());
        assert!(rt.send_class_message(cls, "lockWithPath:",
            &[ov(empty)]).is_err());
        // unlock releases; the contender then wins.
        rt.send_message(cls, "unlock", lock, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "lockDate", lock,
            &[]).unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "tryLock", other,
            &[]).unwrap(), FoundationValue::Bool(true));
        // breakLock breaks every hold at the path.
        rt.send_message(cls, "breakLock", lock, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "lockDate", other,
            &[]).unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "tryLock", lock,
            &[]).unwrap(), FoundationValue::Bool(true));
        // Lock selectors do not leak onto a port;
        // port selectors do not leak onto a lock.
        let port = rt.alloc_default("NSPort").unwrap();
        assert!(rt.send_message("NSPort", "tryLock", port,
            &[]).is_err());
        assert!(rt.send_message(cls, "isValid", lock,
            &[]).is_err());
        // Identity equality and hash.
        assert_eq!(rt.send_message(cls, "isEqual:", lock,
            &[ov(lock)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:", lock,
            &[ov(other)]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", lock, &[])
            .unwrap(),
            rt.send_message(cls, "hash", other, &[])
                .unwrap());
    }
    #[test]
    fn message_port_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSMessagePort";
        let ov = FoundationValue::Object;
        // Plain init: valid, no delegate, no modes.
        let port = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", port, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "isValid", port,
            &[]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "delegate", port,
            &[]).unwrap(), FoundationValue::GuestAddr(0));
        assert_eq!(rt.send_message(cls,
            "reservedSpaceLength", port, &[]).unwrap(),
            FoundationValue::Int(0));
        let desc_id = rt.send_message(cls, "description",
            port, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("NSMessagePort"));
        assert!(desc.contains("valid: true"));
        assert!(desc.contains("scheduledModes: 0"));
        // Factory holds a fresh valid port.
        let other = rt.send_class_message(cls, "port", &[])
            .unwrap().as_object().unwrap();
        assert_ne!(other, port);
        assert_eq!(rt.send_message(cls, "isValid", other,
            &[]).unwrap(), FoundationValue::Bool(true));
        // Delegate is a real held value, nil clears.
        rt.send_message(cls, "setDelegate:", port,
            &[FoundationValue::GuestAddr(0x42)]).unwrap();
        assert_eq!(rt.send_message(cls, "delegate", port,
            &[]).unwrap(), FoundationValue::GuestAddr(0x42));
        rt.send_message(cls, "setDelegate:", port,
            &[FoundationValue::Null]).unwrap();
        assert_eq!(rt.send_message(cls, "delegate", port,
            &[]).unwrap(), FoundationValue::GuestAddr(0));
        // Scheduled modes are real and deduplicated.
        let run_loop = rt.alloc_default("NSRunLoop").unwrap();
        let mode = rt.nsstring("NSDefaultRunLoopMode");
        for _ in 0..2 {
            rt.send_message(cls,
                "scheduleInRunLoop:forMode:", port,
                &[ov(run_loop), ov(mode)]).unwrap();
        }
        let desc_id = rt.send_message(cls, "description",
            port, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc_id).unwrap()
            .contains("scheduledModes: 1"));
        rt.send_message(cls, "removeFromRunLoop:forMode:",
            port, &[ov(run_loop), ov(mode)]).unwrap();
        let desc_id = rt.send_message(cls, "description",
            port, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc_id).unwrap()
            .contains("scheduledModes: 0"));
        // No transport: a valid send delivers nothing.
        let date = rt.alloc_default("NSDate").unwrap();
        let components = rt.alloc_default("NSArray").unwrap();
        assert_eq!(rt.send_message(cls,
            "sendBeforeDate:msgid:components:from:reserved:",
            port, &[ov(date), FoundationValue::Int(7),
                    ov(components), ov(other),
                    FoundationValue::Int(0)]).unwrap(),
            FoundationValue::Bool(false));
        // Invalidate is real and idempotent.
        rt.send_message(cls, "invalidate", port, &[])
            .unwrap();
        rt.send_message(cls, "invalidate", port, &[])
            .unwrap();
        assert_eq!(rt.send_message(cls, "isValid", port,
            &[]).unwrap(), FoundationValue::Bool(false));
        // Invalid values raise, old values stay.
        let empty = rt.nsstring("");
        assert!(rt.send_message(cls,
            "scheduleInRunLoop:forMode:", port,
            &[FoundationValue::Null, ov(mode)]).is_err());
        assert!(rt.send_message(cls,
            "scheduleInRunLoop:forMode:", port,
            &[ov(date), ov(mode)]).is_err());
        assert!(rt.send_message(cls,
            "scheduleInRunLoop:forMode:", port,
            &[ov(run_loop), ov(empty)]).is_err());
        assert!(rt.send_message(cls,
            "sendBeforeDate:msgid:components:from:reserved:",
            port, &[FoundationValue::Null,
                    FoundationValue::Int(7),
                    ov(components), ov(other),
                    FoundationValue::Int(0)]).is_err());
        assert!(rt.send_message(cls,
            "sendBeforeDate:msgid:components:from:reserved:",
            port, &[ov(date), FoundationValue::Int(7),
                    ov(date), ov(other),
                    FoundationValue::Int(0)]).is_err());
        assert!(rt.send_message(cls,
            "sendBeforeDate:msgid:components:from:reserved:",
            port, &[ov(date), FoundationValue::Int(7),
                    ov(components), ov(date),
                    FoundationValue::Int(0)]).is_err());
        assert!(rt.send_message(cls,
            "sendBeforeDate:msgid:components:from:reserved:",
            port, &[ov(date), FoundationValue::Int(7),
                    ov(components), ov(other),
                    FoundationValue::Int(-1)]).is_err());
        // Mach and name-server selectors are not
        // NSMessagePort selectors.
        assert!(rt.send_message(cls, "machPort", port,
            &[]).is_err());
        let name = rt.nsstring("gate");
        assert!(rt.send_message(cls, "portForName:", port,
            &[ov(name)]).is_err());
        assert!(rt.send_message(cls, "registerPort:name:",
            port, &[ov(other), ov(name)]).is_err());
        assert!(rt.send_message(cls, "names", port,
            &[]).is_err());
        // Identity equality and hash.
        assert_eq!(rt.send_message(cls, "isEqual:", port,
            &[ov(port)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:", port,
            &[ov(other)]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", port, &[])
            .unwrap(),
            rt.send_message(cls, "hash", other, &[])
                .unwrap());
    }
    #[test]
    fn mach_port_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSMachPort";
        let ov = FoundationValue::Object;
        // Plain init: valid, no mach name held.
        let port = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", port, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "isValid", port,
            &[]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "machPort", port,
            &[]).unwrap(), FoundationValue::Int(0));
        assert_eq!(rt.send_message(cls,
            "reservedSpaceLength", port, &[]).unwrap(),
            FoundationValue::Int(0));
        let desc_id = rt.send_message(cls, "description",
            port, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("NSMachPort"));
        assert!(desc.contains("machPort: 0"));
        // initWithMachPort holds the real name.
        rt.send_message(cls, "initWithMachPort:", port,
            &[FoundationValue::Int(12345)]).unwrap();
        assert_eq!(rt.send_message(cls, "machPort", port,
            &[]).unwrap(), FoundationValue::Int(12345));
        assert_eq!(rt.send_message(cls, "isValid", port,
            &[]).unwrap(), FoundationValue::Bool(true));
        // Factory with options holds name too.
        let made = rt.send_class_message(cls,
            "portWithMachPort:options:",
            &[FoundationValue::Int(777),
              FoundationValue::Int(3)])
            .unwrap().as_object().unwrap();
        assert_ne!(made, port);
        assert_eq!(rt.send_message(cls, "machPort", made,
            &[]).unwrap(), FoundationValue::Int(777));
        // Null name holds invalid; invalidate
        // is idempotent and keeps the name.
        let null_port = rt.send_class_message(cls,
            "portWithMachPort:",
            &[FoundationValue::Int(0)])
            .unwrap().as_object().unwrap();
        assert_eq!(rt.send_message(cls, "isValid",
            null_port, &[]).unwrap(),
            FoundationValue::Bool(false));
        rt.send_message(cls, "invalidate", made, &[])
            .unwrap();
        rt.send_message(cls, "invalidate", made, &[])
            .unwrap();
        assert_eq!(rt.send_message(cls, "isValid", made,
            &[]).unwrap(), FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "machPort", made,
            &[]).unwrap(), FoundationValue::Int(777));
        // Invalid values raise, old values stay.
        let date = rt.alloc_default("NSDate").unwrap();
        assert!(rt.send_message(cls, "initWithMachPort:",
            port, &[FoundationValue::Int(-1)]).is_err());
        assert!(rt.send_message(cls, "initWithMachPort:",
            port, &[FoundationValue::Int(4294967296)])
            .is_err());
        assert!(rt.send_message(cls,
            "initWithMachPort:options:", port,
            &[FoundationValue::Int(9),
              FoundationValue::Int(4)]).is_err());
        assert!(rt.send_message(cls, "initWithMachPort:",
            port, &[ov(date)]).is_err());
        assert!(rt.send_class_message(cls,
            "portWithMachPort:",
            &[FoundationValue::Null]).is_err());
        assert_eq!(rt.send_message(cls, "machPort", port,
            &[]).unwrap(), FoundationValue::Int(12345));
        assert_eq!(rt.send_message(cls, "isValid", port,
            &[]).unwrap(), FoundationValue::Bool(true));
        // Identity equality and hash.
        assert_eq!(rt.send_message(cls, "isEqual:", port,
            &[ov(port)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:", port,
            &[ov(made)]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", port, &[])
            .unwrap(),
            rt.send_message(cls, "hash", made, &[])
                .unwrap());
    }
    #[test]
    fn file_version_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSFileVersion";
        let ov = FoundationValue::Object;
        // Plain init: no item, unresolved, idle.
        let version = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", version, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "URL", version, &[])
            .unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "isResolved", version,
            &[]).unwrap(), FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "isDiscardable",
            version, &[]).unwrap(),
            FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "isConflict", version,
            &[]).unwrap(), FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "persistentIdentifier",
            version, &[]).unwrap(), FoundationValue::Null);
        let desc_id = rt.send_message(cls, "description",
            version, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("NSFileVersion"));
        assert!(desc.contains("url: none"));
        assert!(desc.contains("removed: false"));
        // Current version holds the real item URL.
        let url = rt.nsurl("file:///tmp/doc.txt");
        let current = rt.send_class_message(cls,
            "currentVersionOfItemAtURL:", &[ov(url)])
            .unwrap().as_object().unwrap();
        assert_ne!(current, version);
        assert_eq!(rt.send_message(cls, "URL", current, &[])
            .unwrap(), ov(url));
        assert_eq!(rt.send_message(cls, "isResolved", current,
            &[]).unwrap(), FoundationValue::Bool(true));
        let name_id = rt.send_message(cls, "localizedName",
            current, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(name_id).unwrap(),
            "doc.txt");
        // Resolved and discardable are real values.
        rt.send_message(cls, "setResolved:", current,
            &[FoundationValue::Bool(false)]).unwrap();
        rt.send_message(cls, "setDiscardable:", current,
            &[FoundationValue::Bool(true)]).unwrap();
        assert_eq!(rt.send_message(cls, "isResolved", current,
            &[]).unwrap(), FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "isDiscardable",
            current, &[]).unwrap(),
            FoundationValue::Bool(true));
        // No version store: other versions empty,
        // persistent lookup nil, remove-other true.
        let others = rt.send_class_message(cls,
            "otherVersionsOfItemAtURL:", &[ov(url)])
            .unwrap().as_object().unwrap();
        assert!(matches!(rt.objects.get(&others),
            Some(FoundationObject::Array(items))
                if items.is_empty()));
        let pid = rt.nsstring("pid-1");
        assert_eq!(rt.send_class_message(cls,
            "versionOfItemAtURL:forPersistentIdentifier:",
            &[ov(url), ov(pid)]).unwrap(),
            FoundationValue::Null);
        assert_eq!(rt.send_class_message(cls,
            "removeOtherVersionsOfItemAtURL:error:",
            &[ov(url), FoundationValue::Null]).unwrap(),
            FoundationValue::Bool(true));
        // Remove marks removed, idempotent.
        assert_eq!(rt.send_message(cls,
            "removeAndReturnError:", current,
            &[FoundationValue::Null]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls,
            "removeAndReturnError:", current,
            &[FoundationValue::Null]).unwrap(),
            FoundationValue::Bool(true));
        let desc_id = rt.send_message(cls, "description",
            current, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc_id).unwrap()
            .contains("removed: true"));
        // Invalid values raise, old values stay.
        let date = rt.alloc_default("NSDate").unwrap();
        let web = rt.nsurl("https://example.com/doc.txt");
        assert!(rt.send_class_message(cls,
            "currentVersionOfItemAtURL:",
            &[FoundationValue::Null]).is_err());
        assert!(rt.send_class_message(cls,
            "currentVersionOfItemAtURL:", &[ov(date)])
            .is_err());
        assert!(rt.send_class_message(cls,
            "otherVersionsOfItemAtURL:", &[ov(web)])
            .is_err());
        assert!(rt.send_class_message(cls,
            "versionOfItemAtURL:forPersistentIdentifier:",
            &[ov(url), FoundationValue::Null]).is_err());
        assert!(rt.send_message(cls, "setResolved:", current,
            &[ov(date)]).is_err());
        assert!(rt.send_message(cls, "setDiscardable:",
            current, &[]).is_err());
        assert!(rt.send_message(cls,
            "replaceItemAtURL:options:error:", current,
            &[FoundationValue::Null,
              FoundationValue::Int(0),
              FoundationValue::Null]).is_err());
        assert!(rt.send_message(cls,
            "replaceItemAtURL:options:error:", current,
            &[ov(url), FoundationValue::Int(7),
              FoundationValue::Null]).is_err());
        assert_eq!(rt.send_message(cls, "isDiscardable",
            current, &[]).unwrap(),
            FoundationValue::Bool(true));
        // Identity equality and hash.
        assert_eq!(rt.send_message(cls, "isEqual:", version,
            &[ov(version)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:", version,
            &[ov(current)]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", version, &[])
            .unwrap(),
            rt.send_message(cls, "hash", current, &[])
                .unwrap());
    }
    #[test]
    fn bundle_resource_request_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSBundleResourceRequest";
        let ov = FoundationValue::Object;
        // Plain init: no tags, priority 0.5, idle.
        let req = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", req, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "loadingPriority",
            req, &[]).unwrap(),
            FoundationValue::Double(0.5));
        let tags_id = rt.send_message(cls, "tags", req, &[])
            .unwrap().as_object().unwrap();
        assert!(matches!(rt.objects.get(&tags_id),
            Some(FoundationObject::Set(items))
                if items.is_empty()));
        let desc_id = rt.send_message(cls, "description",
            req, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("NSBundleResourceRequest"));
        assert!(desc.contains("tags: []"));
        assert!(desc.contains("accessing: false"));
        assert!(desc.contains("bundle: none"));
        // Tags init holds real deduplicated tags.
        let level = rt.nsstring("level1");
        let level_again = rt.nsstring("level1");
        let music = rt.nsstring("music");
        let tag_set = rt.alloc(FoundationObject::Set(
            vec![level, level_again, music]));
        let other = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "initWithTags:", other,
            &[ov(tag_set)]).unwrap();
        let desc_id = rt.send_message(cls, "description",
            other, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc_id).unwrap()
            .contains("tags: [level1, music]"));
        // Bundle init holds the real bundle.
        let bundle = rt.alloc_default("NSBundle").unwrap();
        rt.send_message(cls, "initWithTags:bundle:", other,
            &[ov(tag_set), ov(bundle)]).unwrap();
        assert_eq!(rt.send_message(cls, "bundle", other, &[])
            .unwrap(), ov(bundle));
        // Priority is a real held value.
        rt.send_message(cls, "setLoadingPriority:", other,
            &[FoundationValue::Double(0.9)]).unwrap();
        assert_eq!(rt.send_message(cls, "loadingPriority",
            other, &[]).unwrap(),
            FoundationValue::Double(0.9));
        // Accessing state moves and ends.
        rt.send_message(cls,
            "beginAccessingResourcesWithCompletionHandler:",
            other, &[FoundationValue::Null]).unwrap();
        let desc_id = rt.send_message(cls, "description",
            other, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc_id).unwrap()
            .contains("accessing: true"));
        let progress = rt.send_message(cls, "progress",
            other, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.send_message(cls, "progress", other,
            &[]).unwrap(), ov(progress));
        rt.send_message(cls, "endAccessingResources", other,
            &[]).unwrap();
        let desc_id = rt.send_message(cls, "description",
            other, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc_id).unwrap()
            .contains("accessing: false"));
        // Invalid values raise, old values stay.
        let empty = rt.nsstring("");
        let bad_set = rt.alloc(FoundationObject::Set(
            vec![empty]));
        let date = rt.alloc_default("NSDate").unwrap();
        assert!(rt.send_message(cls, "initWithTags:", other,
            &[FoundationValue::Null]).is_err());
        assert!(rt.send_message(cls, "initWithTags:", other,
            &[ov(date)]).is_err());
        assert!(rt.send_message(cls, "initWithTags:", other,
            &[ov(bad_set)]).is_err());
        assert!(rt.send_message(cls, "initWithTags:bundle:",
            other, &[ov(tag_set), ov(date)]).is_err());
        assert!(rt.send_message(cls, "setLoadingPriority:",
            other, &[FoundationValue::Double(1.5)]).is_err());
        assert!(rt.send_message(cls, "setLoadingPriority:",
            other, &[FoundationValue::Double(f64::NAN)])
            .is_err());
        assert_eq!(rt.send_message(cls, "loadingPriority",
            other, &[]).unwrap(),
            FoundationValue::Double(0.9));
        assert_eq!(rt.send_message(cls, "bundle", other, &[])
            .unwrap(), ov(bundle));
        // Identity equality and hash.
        assert_eq!(rt.send_message(cls, "isEqual:", req,
            &[ov(req)]).unwrap(),
            FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:", req,
            &[ov(other)]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", req, &[])
            .unwrap(),
            rt.send_message(cls, "hash", other, &[]).unwrap());
    }
    #[test]
    fn port_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSPort";
        let ov = FoundationValue::Object;
        // Plain init: valid, no delegate, no modes.
        let port = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", port, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "isValid", port, &[])
            .unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "delegate", port, &[])
            .unwrap(), FoundationValue::GuestAddr(0));
        assert_eq!(rt.send_message(cls,
            "reservedSpaceLength", port, &[]).unwrap(),
            FoundationValue::Int(0));
        let desc_id = rt.send_message(cls, "description",
            port, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("NSPort"));
        assert!(desc.contains("valid: true"));
        assert!(desc.contains("scheduledModes: 0"));
        // Factory holds a fresh valid port.
        let other = rt.send_class_message(cls, "port", &[])
            .unwrap().as_object().unwrap();
        assert_ne!(other, port);
        assert_eq!(rt.send_message(cls, "isValid", other, &[])
            .unwrap(), FoundationValue::Bool(true));
        // Delegate is a real held value, nil clears.
        rt.send_message(cls, "setDelegate:", port,
            &[FoundationValue::GuestAddr(0x42)]).unwrap();
        assert_eq!(rt.send_message(cls, "delegate", port, &[])
            .unwrap(), FoundationValue::GuestAddr(0x42));
        rt.send_message(cls, "setDelegate:", port,
            &[FoundationValue::Null]).unwrap();
        assert_eq!(rt.send_message(cls, "delegate", port, &[])
            .unwrap(), FoundationValue::GuestAddr(0));
        // Scheduled modes are real and deduplicated.
        let run_loop = rt.alloc_default("NSRunLoop").unwrap();
        let mode = rt.nsstring("NSDefaultRunLoopMode");
        for _ in 0..2 {
            rt.send_message(cls, "scheduleInRunLoop:forMode:",
                port, &[ov(run_loop), ov(mode)]).unwrap();
        }
        let desc_id = rt.send_message(cls, "description",
            port, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc_id).unwrap()
            .contains("scheduledModes: 1"));
        rt.send_message(cls, "removeFromRunLoop:forMode:",
            port, &[ov(run_loop), ov(mode)]).unwrap();
        let desc_id = rt.send_message(cls, "description",
            port, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc_id).unwrap()
            .contains("scheduledModes: 0"));
        // No transport: a valid send delivers nothing.
        let date = rt.alloc_default("NSDate").unwrap();
        let components = rt.alloc_default("NSArray").unwrap();
        assert_eq!(rt.send_message(cls,
            "sendBeforeDate:msgid:components:from:reserved:",
            port, &[ov(date), FoundationValue::Int(7),
                    ov(components), ov(other),
                    FoundationValue::Int(0)]).unwrap(),
            FoundationValue::Bool(false));
        // Invalidate is real and idempotent.
        rt.send_message(cls, "invalidate", port, &[]).unwrap();
        rt.send_message(cls, "invalidate", port, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "isValid", port, &[])
            .unwrap(), FoundationValue::Bool(false));
        // Invalid values raise, old values stay.
        let empty = rt.nsstring("");
        assert!(rt.send_message(cls,
            "scheduleInRunLoop:forMode:", port,
            &[FoundationValue::Null, ov(mode)]).is_err());
        assert!(rt.send_message(cls,
            "scheduleInRunLoop:forMode:", port,
            &[ov(date), ov(mode)]).is_err());
        assert!(rt.send_message(cls,
            "scheduleInRunLoop:forMode:", port,
            &[ov(run_loop), ov(date)]).is_err());
        assert!(rt.send_message(cls,
            "scheduleInRunLoop:forMode:", port,
            &[ov(run_loop), ov(empty)]).is_err());
        assert!(rt.send_message(cls,
            "sendBeforeDate:msgid:components:from:reserved:",
            port, &[FoundationValue::Null,
                    FoundationValue::Int(7),
                    FoundationValue::Null,
                    FoundationValue::Null,
                    FoundationValue::Int(0)]).is_err());
        assert!(rt.send_message(cls,
            "sendBeforeDate:msgid:components:from:reserved:",
            port, &[ov(date), FoundationValue::Int(7),
                    ov(date), FoundationValue::Null,
                    FoundationValue::Int(0)]).is_err());
        assert!(rt.send_message(cls,
            "sendBeforeDate:msgid:components:from:reserved:",
            port, &[ov(date), FoundationValue::Int(7),
                    FoundationValue::Null, ov(date),
                    FoundationValue::Int(0)]).is_err());
        assert!(rt.send_message(cls,
            "sendBeforeDate:msgid:components:from:reserved:",
            port, &[ov(date), FoundationValue::Int(7),
                    FoundationValue::Null,
                    FoundationValue::Null,
                    FoundationValue::Int(-1)]).is_err());
        let desc_id = rt.send_message(cls, "description",
            port, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc_id).unwrap()
            .contains("scheduledModes: 0"));
        // Identity equality and hash.
        assert_eq!(rt.send_message(cls, "isEqual:", port,
            &[ov(port)]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:", port,
            &[ov(other)]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", port, &[])
            .unwrap(),
            rt.send_message(cls, "hash", other, &[]).unwrap());
    }
    #[test]
    fn url_download_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSURLDownload";
        let ov = FoundationValue::Object;
        // Plain init: no request, resume data or
        // destination; deletes file upon failure.
        let dl = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", dl, &[]).unwrap();
        for selector in ["request", "resumeData"] {
            assert_eq!(rt.send_message(cls, selector, dl, &[])
                .unwrap(), FoundationValue::Null, "{selector}");
        }
        assert_eq!(rt.send_message(cls,
            "deletesFileUponFailure", dl, &[]).unwrap(),
            FoundationValue::Bool(true));
        let url_text = rt.nsstring("https://example.com/f.zip");
        let url = rt.send_class_message("NSURL",
            "URLWithString:", &[ov(url_text)])
            .unwrap().as_object().unwrap();
        let request = rt.send_class_message("NSURLRequest",
            "requestWithURL:", &[ov(url)])
            .unwrap().as_object().unwrap();
        // No decoded resume in-process.
        let mime = rt.nsstring("application/gzip");
        assert_eq!(rt.send_class_message(cls,
            "canResumeDownloadDecodedWithEncodingMIMEType:",
            &[ov(mime)]).unwrap(), FoundationValue::Bool(false));
        // Request init holds the request.
        rt.send_message(cls, "initWithRequest:delegate:", dl,
            &[ov(request), FoundationValue::GuestAddr(0x42)])
            .unwrap();
        assert_eq!(rt.send_message(cls, "request", dl, &[])
            .unwrap(), ov(request));
        assert_eq!(rt.send_message(cls, "resumeData", dl, &[])
            .unwrap(), FoundationValue::Null);
        // Destination and flags are real values.
        let dest = rt.nsstring("/tmp/f.zip");
        rt.send_message(cls, "setDestination:allowOverwrite:",
            dl, &[ov(dest), FoundationValue::Bool(true)])
            .unwrap();
        rt.send_message(cls, "setDeletesFileUponFailure:", dl,
            &[FoundationValue::Bool(false)]).unwrap();
        assert_eq!(rt.send_message(cls,
            "deletesFileUponFailure", dl, &[]).unwrap(),
            FoundationValue::Bool(false));
        let desc_id = rt.send_message(cls, "description", dl,
            &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("NSURLDownload"));
        assert!(desc.contains("destination: /tmp/f.zip"));
        assert!(desc.contains("allowOverwrite: true"));
        // Resume init holds data and path, no request.
        let data = rt.nsdata(b"resume");
        let other = rt.alloc_default(cls).unwrap();
        rt.send_message(cls,
            "initWithResumeData:delegate:path:", other,
            &[ov(data), FoundationValue::GuestAddr(0), ov(dest)])
            .unwrap();
        assert_eq!(rt.send_message(cls, "resumeData", other,
            &[]).unwrap(), ov(data));
        assert_eq!(rt.send_message(cls, "request", other, &[])
            .unwrap(), FoundationValue::Null);
        rt.send_message(cls, "cancel", other, &[]).unwrap();
        let desc_id = rt.send_message(cls, "description",
            other, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc_id).unwrap()
            .contains("cancelled: true"));
        // Invalid values raise, old values stay.
        assert!(rt.send_class_message(cls,
            "canResumeDownloadDecodedWithEncodingMIMEType:",
            &[ov(url)]).is_err());
        assert!(rt.send_class_message(cls,
            "canResumeDownloadDecodedWithEncodingMIMEType:",
            &[FoundationValue::Null]).is_err());
        assert!(rt.send_message(cls,
            "initWithRequest:delegate:", dl,
            &[ov(url), FoundationValue::GuestAddr(0)]).is_err());
        assert!(rt.send_message(cls,
            "initWithResumeData:delegate:path:", dl,
            &[ov(url), FoundationValue::GuestAddr(0),
              ov(dest)]).is_err());
        let empty = rt.nsstring("");
        assert!(rt.send_message(cls,
            "initWithResumeData:delegate:path:", dl,
            &[ov(data), FoundationValue::GuestAddr(0),
              ov(empty)]).is_err());
        assert!(rt.send_message(cls,
            "setDestination:allowOverwrite:", dl,
            &[FoundationValue::Null,
              FoundationValue::Bool(true)]).is_err());
        assert!(rt.send_message(cls,
            "setDestination:allowOverwrite:", dl,
            &[ov(empty), FoundationValue::Bool(true)]).is_err());
        assert_eq!(rt.send_message(cls, "request", dl, &[])
            .unwrap(), ov(request));
        // Identity equality and hash.
        assert_eq!(rt.send_message(cls, "isEqual:", dl,
            &[ov(dl)]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:", dl,
            &[ov(other)]).unwrap(), FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", dl, &[]).unwrap(),
            rt.send_message(cls, "hash", other, &[]).unwrap());
    }
    #[test]
    fn url_connection_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSURLConnection";
        let ov = FoundationValue::Object;
        // Plain init: no request, not started.
        let conn = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", conn, &[]).unwrap();
        for selector in ["originalRequest", "currentRequest"] {
            assert_eq!(rt.send_message(cls, selector, conn, &[])
                .unwrap(), FoundationValue::Null, "{selector}");
        }
        let url_text = rt.nsstring("https://example.com/");
        let url = rt.send_class_message("NSURL",
            "URLWithString:", &[ov(url_text)])
            .unwrap().as_object().unwrap();
        let request = rt.send_class_message("NSURLRequest",
            "requestWithURL:", &[ov(url)])
            .unwrap().as_object().unwrap();
        // canHandleRequest by scheme.
        assert_eq!(rt.send_class_message(cls,
            "canHandleRequest:", &[ov(request)]).unwrap(),
            FoundationValue::Bool(true));
        let file_text = rt.nsstring("file:///tmp/x");
        let file_url = rt.send_class_message("NSURL",
            "URLWithString:", &[ov(file_text)])
            .unwrap().as_object().unwrap();
        let file_req = rt.send_class_message("NSURLRequest",
            "requestWithURL:", &[ov(file_url)])
            .unwrap().as_object().unwrap();
        assert_eq!(rt.send_class_message(cls,
            "canHandleRequest:", &[ov(file_req)]).unwrap(),
            FoundationValue::Bool(false));
        // Init holds request and delegate, started
        // only when asked; factory starts.
        rt.send_message(cls,
            "initWithRequest:delegate:startImmediately:", conn,
            &[ov(request), FoundationValue::GuestAddr(0x42),
              FoundationValue::Bool(false)]).unwrap();
        assert_eq!(rt.send_message(cls, "originalRequest",
            conn, &[]).unwrap(), ov(request));
        assert_eq!(rt.send_message(cls, "currentRequest",
            conn, &[]).unwrap(), ov(request));
        let made = rt.send_class_message(cls,
            "connectionWithRequest:delegate:",
            &[ov(request), FoundationValue::GuestAddr(0)])
            .unwrap().as_object().unwrap();
        let desc_id = rt.send_message(cls, "description",
            made, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc_id).unwrap()
            .contains("started: true"));
        // Start, cancel, modes, delegate queue.
        rt.send_message(cls, "start", conn, &[]).unwrap();
        let mode = rt.nsstring("NSDefaultRunLoopMode");
        let loop_id = rt.alloc_default("NSRunLoop").unwrap();
        rt.send_message(cls, "scheduleInRunLoop:forMode:",
            conn, &[ov(loop_id), ov(mode)]).unwrap();
        rt.send_message(cls, "scheduleInRunLoop:forMode:",
            conn, &[ov(loop_id), ov(mode)]).unwrap();
        let queue = rt.alloc_default("NSOperationQueue").unwrap();
        rt.send_message(cls, "setDelegateQueue:", conn,
            &[ov(queue)]).unwrap();
        rt.send_message(cls, "setDelegateQueue:", conn,
            &[FoundationValue::Null]).unwrap();
        rt.send_message(cls, "unscheduleFromRunLoop:forMode:",
            conn, &[ov(loop_id), ov(mode)]).unwrap();
        rt.send_message(cls, "cancel", conn, &[]).unwrap();
        let desc_id = rt.send_message(cls, "description",
            conn, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("NSURLConnection"));
        assert!(desc.contains("cancelled: true"));
        assert!(desc.contains("modes: 0"));
        // Synchronous send loads nothing: no data.
        assert_eq!(rt.send_class_message(cls,
            "sendSynchronousRequest:returningResponse:error:",
            &[ov(request), FoundationValue::Null,
              FoundationValue::Null]).unwrap(),
            FoundationValue::Null);
        rt.send_class_message(cls,
            "sendAsynchronousRequest:queue:completionHandler:",
            &[ov(request), ov(queue),
              FoundationValue::GuestAddr(0)]).unwrap();
        // Invalid values raise, old values stay.
        for (selector, arg) in [
            ("canHandleRequest:", ov(url)),
            ("canHandleRequest:", FoundationValue::Null),
            ("connectionWithRequest:delegate:", ov(url)),
        ] {
            assert!(rt.send_class_message(cls, selector,
                &[arg, FoundationValue::GuestAddr(0)]).is_err(),
                "{selector} must raise");
        }
        assert!(rt.send_message(cls,
            "initWithRequest:delegate:", conn,
            &[ov(url), FoundationValue::GuestAddr(0)]).is_err());
        assert!(rt.send_message(cls, "setDelegateQueue:",
            conn, &[ov(url)]).is_err());
        assert!(rt.send_message(cls,
            "scheduleInRunLoop:forMode:", conn,
            &[FoundationValue::Null, ov(mode)]).is_err());
        assert!(rt.send_message(cls,
            "scheduleInRunLoop:forMode:", conn,
            &[ov(loop_id), ov(url)]).is_err());
        assert!(rt.send_class_message(cls,
            "sendAsynchronousRequest:queue:completionHandler:",
            &[ov(request), FoundationValue::Null,
              FoundationValue::GuestAddr(0)]).is_err());
        assert_eq!(rt.send_message(cls, "originalRequest",
            conn, &[]).unwrap(), ov(request));
        // Identity equality and hash.
        assert_eq!(rt.send_message(cls, "isEqual:", conn,
            &[ov(conn)]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:", conn,
            &[ov(made)]).unwrap(), FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", conn, &[])
            .unwrap(),
            rt.send_message(cls, "hash", made, &[]).unwrap());
    }
    #[test]
    fn url_protocol_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSURLProtocol";
        let ov = FoundationValue::Object;
        // Plain init holds no request, cached
        // response, client or task.
        let proto = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", proto, &[]).unwrap();
        for selector in ["request", "cachedResponse", "task"] {
            assert_eq!(rt.send_message(cls, selector, proto, &[])
                .unwrap(), FoundationValue::Null, "{selector}");
        }
        // Request, cached response and client held.
        let url_text = rt.nsstring("https://example.com/");
        let url = rt.send_class_message("NSURL",
            "URLWithString:", &[ov(url_text)])
            .unwrap().as_object().unwrap();
        let request = rt.send_class_message("NSURLRequest",
            "requestWithURL:", &[ov(url)])
            .unwrap().as_object().unwrap();
        let cached = rt.alloc_default("NSCachedURLResponse").unwrap();
        rt.send_message(cls,
            "initWithRequest:cachedResponse:client:", proto,
            &[ov(request), ov(cached),
              FoundationValue::GuestAddr(0x1234)]).unwrap();
        assert_eq!(rt.send_message(cls, "request", proto, &[])
            .unwrap(), ov(request));
        assert_eq!(rt.send_message(cls, "cachedResponse", proto, &[])
            .unwrap(), ov(cached));
        assert_eq!(rt.send_message(cls, "client", proto, &[])
            .unwrap(), FoundationValue::GuestAddr(0x1234));
        // Base class claims nothing; canonical is
        // the request; cache equivalence by URL.
        assert_eq!(rt.send_class_message(cls,
            "canInitWithRequest:", &[ov(request)]).unwrap(),
            FoundationValue::Bool(false));
        assert_eq!(rt.send_class_message(cls,
            "canonicalRequestForRequest:", &[ov(request)]).unwrap(),
            ov(request));
        assert_eq!(rt.send_class_message(cls,
            "requestIsCacheEquivalent:toRequest:",
            &[ov(request), ov(request)]).unwrap(),
            FoundationValue::Bool(true));
        // Properties are real per request and key.
        let key = rt.nsstring("gate-108");
        let value = rt.nsstring("held");
        assert_eq!(rt.send_class_message(cls,
            "propertyForKey:inRequest:", &[ov(key), ov(request)])
            .unwrap(), FoundationValue::Null);
        rt.send_class_message(cls,
            "setProperty:forKey:inRequest:",
            &[ov(value), ov(key), ov(request)]).unwrap();
        assert_eq!(rt.send_class_message(cls,
            "propertyForKey:inRequest:", &[ov(key), ov(request)])
            .unwrap(), ov(value));
        rt.send_class_message(cls,
            "removePropertyForKey:inRequest:",
            &[ov(key), ov(request)]).unwrap();
        assert_eq!(rt.send_class_message(cls,
            "propertyForKey:inRequest:", &[ov(key), ov(request)])
            .unwrap(), FoundationValue::Null);
        // Task init holds task and its request.
        let task = rt.alloc_default("NSURLSessionDataTask").unwrap();
        let other = rt.alloc_default(cls).unwrap();
        rt.send_message(cls,
            "initWithTask:cachedResponse:client:", other,
            &[ov(task), FoundationValue::Null,
              FoundationValue::GuestAddr(0)]).unwrap();
        assert_eq!(rt.send_message(cls, "task", other, &[])
            .unwrap(), ov(task));
        assert_eq!(rt.send_message(cls, "cachedResponse", other, &[])
            .unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_class_message(cls,
            "canInitWithTask:", &[ov(task)]).unwrap(),
            FoundationValue::Bool(false));
        // Invalid values raise, nothing stored, old
        // values stay.
        for (selector, arg) in [
            ("canInitWithRequest:", ov(url)),
            ("canInitWithRequest:", FoundationValue::Null),
            ("canonicalRequestForRequest:", ov(url)),
            ("canInitWithTask:", ov(request)),
        ] {
            assert!(rt.send_class_message(cls, selector, &[arg])
                .is_err(), "{selector} must raise");
        }
        assert!(rt.send_class_message(cls,
            "setProperty:forKey:inRequest:",
            &[FoundationValue::Null, ov(key), ov(request)]).is_err());
        assert!(rt.send_class_message(cls,
            "setProperty:forKey:inRequest:",
            &[ov(value), ov(url), ov(request)]).is_err());
        assert!(rt.send_class_message(cls,
            "propertyForKey:inRequest:",
            &[ov(key), ov(url)]).is_err());
        assert!(rt.send_message(cls,
            "initWithRequest:cachedResponse:client:", proto,
            &[ov(url), ov(cached),
              FoundationValue::GuestAddr(0)]).is_err());
        assert!(rt.send_message(cls,
            "initWithRequest:cachedResponse:client:", proto,
            &[ov(request), ov(url),
              FoundationValue::GuestAddr(0)]).is_err());
        assert_eq!(rt.send_message(cls, "request", proto, &[])
            .unwrap(), ov(request));
        // Identity equality and hash; description
        // names the class and held values.
        assert_eq!(rt.send_message(cls, "isEqual:", proto,
            &[ov(proto)]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:", proto,
            &[ov(other)]).unwrap(), FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", proto, &[])
            .unwrap(),
            rt.send_message(cls, "hash", other, &[]).unwrap());
        let desc_id = rt.send_message(cls, "description", proto, &[])
            .unwrap().as_object().unwrap();
        let desc = rt.string_value(desc_id).unwrap();
        assert!(desc.contains("NSURLProtocol"));
        assert!(desc.contains("request: set"));
    }
    #[test]
    fn url_session_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSURLSession";
        let ov = FoundationValue::Object;
        // Plain init: default configuration, the
        // same object each call, no description.
        let session = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", session, &[]).unwrap();
        let config = rt.send_message(cls, "configuration",
            session, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.send_message(cls, "configuration",
            session, &[]).unwrap(), ov(config));
        assert_eq!(rt.send_message(cls, "sessionDescription",
            session, &[]).unwrap(), FoundationValue::Null);
        // Description setter holds; nil clears.
        let label = rt.nsstring("gate-107");
        rt.send_message(cls, "setSessionDescription:",
            session, &[ov(label)]).unwrap();
        let held = rt.send_message(cls, "sessionDescription",
            session, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(held).unwrap(), "gate-107");
        // Shared session is one object; a session
        // with a configuration holds that object.
        let shared = rt.send_class_message(cls,
            "sharedSession", &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.send_class_message(cls,
            "sharedSession", &[]).unwrap(), ov(shared));
        let made = rt.send_class_message(cls,
            "sessionWithConfiguration:", &[ov(config)])
            .unwrap().as_object().unwrap();
        assert_eq!(rt.send_message(cls, "configuration",
            made, &[]).unwrap(), ov(config));
        // Task factories record tasks with requests.
        let url_text = rt.nsstring("https://example.com/");
        let url = rt.send_class_message("NSURL",
            "URLWithString:", &[ov(url_text)])
            .unwrap().as_object().unwrap();
        let task = rt.send_message(cls, "dataTaskWithURL:",
            session, &[ov(url)]).unwrap().as_object().unwrap();
        assert!(rt.send_message("NSURLSessionTask",
            "originalRequest", task, &[])
            .unwrap().as_object().is_some());
        let stream = rt.send_message(cls,
            "streamTaskWithHostName:port:", session,
            &[ov(label), FoundationValue::Int(443)])
            .unwrap().as_object().unwrap();
        assert_ne!(task, stream);
        // Invalid values raise, nothing coerced,
        // no task recorded for the failures.
        let not_url = rt.alloc_default("NSURLRequest").unwrap();
        for (selector, arg) in [
            ("setSessionDescription:", ov(not_url)),
            ("dataTaskWithURL:", ov(not_url)),
            ("dataTaskWithURL:", FoundationValue::Null),
            ("dataTaskWithRequest:", ov(url)),
            ("downloadTaskWithResumeData:", ov(url)),
            ("webSocketTaskWithURL:", FoundationValue::Null),
        ] {
            assert!(rt.send_message(cls, selector, session,
                &[arg]).is_err(), "{selector} must raise");
        }
        assert!(rt.send_message(cls,
            "streamTaskWithHostName:port:", session,
            &[ov(label), FoundationValue::Int(65536)]).is_err());
        assert!(rt.send_message(cls,
            "streamTaskWithHostName:port:", session,
            &[ov(not_url), FoundationValue::Int(443)]).is_err());
        assert!(rt.send_message(cls,
            "webSocketTaskWithURL:protocols:", session,
            &[ov(url), ov(not_url)]).is_err());
        assert!(rt.send_class_message(cls,
            "sessionWithConfiguration:", &[ov(url)]).is_err());
        // Failed description setter held the old value.
        let held = rt.send_message(cls, "sessionDescription",
            session, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(held).unwrap(), "gate-107");
        rt.send_message(cls, "setSessionDescription:",
            session, &[FoundationValue::Null]).unwrap();
        assert_eq!(rt.send_message(cls, "sessionDescription",
            session, &[]).unwrap(), FoundationValue::Null);
        // Identity equality and hash; description
        // names the class and the task count.
        assert_eq!(rt.send_message(cls, "isEqual:", session,
            &[ov(session)]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:", session,
            &[ov(shared)]).unwrap(), FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "isEqual:", session,
            &[FoundationValue::Null]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", session, &[])
            .unwrap(),
            rt.send_message(cls, "hash", shared, &[]).unwrap());
        let value = rt.send_message(cls, "description",
            session, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(value).unwrap();
        assert!(desc.contains("NSURLSession"));
        assert!(desc.contains("tasks: 2"));
    }
    #[test]
    fn session_task_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSURLSessionTask";
        let ov = FoundationValue::Object;
        // Plain init: suspended, no request, response
        // or error, zero counts, unknown expected,
        // priority 0.5, no description or begin date.
        let task = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", task, &[]).unwrap();
        for selector in ["originalRequest", "currentRequest",
            "response", "error", "taskDescription",
            "earliestBeginDate"] {
            assert_eq!(rt.send_message(cls, selector, task, &[])
                .unwrap(), FoundationValue::Null, "{selector}");
        }
        assert_eq!(rt.send_message(cls, "taskIdentifier",
            task, &[]).unwrap(), FoundationValue::Int(0));
        assert_eq!(rt.send_message(cls, "state", task, &[])
            .unwrap(), FoundationValue::Int(1));
        assert_eq!(rt.send_message(cls, "countOfBytesSent",
            task, &[]).unwrap(), FoundationValue::Int(0));
        assert_eq!(rt.send_message(cls, "countOfBytesReceived",
            task, &[]).unwrap(), FoundationValue::Int(0));
        assert_eq!(rt.send_message(cls,
            "countOfBytesExpectedToSend", task, &[]).unwrap(),
            FoundationValue::Int(-1));
        assert_eq!(rt.send_message(cls,
            "countOfBytesExpectedToReceive", task, &[]).unwrap(),
            FoundationValue::Int(-1));
        assert_eq!(rt.send_message(cls, "priority", task, &[])
            .unwrap(), FoundationValue::Double(0.5));
        assert!(rt.send_message(cls, "progress", task, &[])
            .unwrap().as_object().is_some());
        // Setters hold real values; nil clears.
        let label = rt.nsstring("gate-106");
        rt.send_message(cls, "setTaskDescription:", task,
            &[ov(label)]).unwrap();
        let held = rt.send_message(cls, "taskDescription",
            task, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(held).unwrap(), "gate-106");
        rt.send_message(cls, "setPriority:", task,
            &[FoundationValue::Double(0.25)]).unwrap();
        assert_eq!(rt.send_message(cls, "priority", task, &[])
            .unwrap(), FoundationValue::Double(0.25));
        let date = rt.nsdate(1700000000.0);
        rt.send_message(cls, "setEarliestBeginDate:", task,
            &[ov(date)]).unwrap();
        assert!(rt.send_message(cls, "earliestBeginDate",
            task, &[]).unwrap().as_object().is_some());
        rt.send_message(cls, "setTaskDescription:", task,
            &[FoundationValue::Null]).unwrap();
        rt.send_message(cls, "setEarliestBeginDate:", task,
            &[FoundationValue::Null]).unwrap();
        assert_eq!(rt.send_message(cls, "taskDescription",
            task, &[]).unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "earliestBeginDate",
            task, &[]).unwrap(), FoundationValue::Null);
        // Resume and suspend move state; cancel
        // completes with an error.
        rt.send_message(cls, "resume", task, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "state", task, &[])
            .unwrap(), FoundationValue::Int(0));
        rt.send_message(cls, "suspend", task, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "state", task, &[])
            .unwrap(), FoundationValue::Int(1));
        // Invalid values raise, nothing coerced.
        let not_string = rt.alloc_default("NSURLRequest").unwrap();
        for (selector, arg) in [
            ("setTaskDescription:", ov(not_string)),
            ("setPriority:", FoundationValue::Double(-0.1)),
            ("setPriority:", FoundationValue::Double(1.1)),
            ("setPriority:", FoundationValue::Double(f64::NAN)),
            ("setEarliestBeginDate:", ov(not_string)),
            ("setMaximumMessageSize:", FoundationValue::Int(-1)),
        ] {
            assert!(rt.send_message(cls, selector, task,
                &[arg]).is_err(), "{selector} must raise");
        }
        assert!(rt.send_message(cls,
            "cancelWithCloseCode:reason:", task,
            &[FoundationValue::Int(999),
              FoundationValue::Null]).is_err());
        assert!(rt.send_message(cls,
            "cancelWithCloseCode:reason:", task,
            &[FoundationValue::Int(1000),
              ov(not_string)]).is_err());
        assert!(rt.send_message(cls,
            "sendMessage:completionHandler:", task,
            &[ov(not_string),
              FoundationValue::GuestAddr(0)]).is_err());
        assert!(rt.send_message(cls,
            "sendMessage:completionHandler:", task,
            &[FoundationValue::Null,
              FoundationValue::GuestAddr(0)]).is_err());
        // Failed setters held nothing new.
        assert_eq!(rt.send_message(cls, "priority", task, &[])
            .unwrap(), FoundationValue::Double(0.25));
        assert_eq!(rt.send_message(cls, "state", task, &[])
            .unwrap(), FoundationValue::Int(1));
        // Identity equality and hash; description
        // names the concrete class and identifier.
        let other = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", other, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "isEqual:", task,
            &[ov(task)]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:", task,
            &[ov(other)]).unwrap(), FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "isEqual:", task,
            &[FoundationValue::Null]).unwrap(),
            FoundationValue::Bool(false));
        assert_ne!(rt.send_message(cls, "hash", task, &[])
            .unwrap(),
            rt.send_message(cls, "hash", other, &[]).unwrap());
        let value = rt.send_message(cls, "description",
            task, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(value).unwrap();
        assert!(desc.contains("NSURLSessionDataTask"));
        assert!(desc.contains("taskIdentifier: 0"));
        assert!(desc.contains("state: 1"));
        // Cancel completes the task with an error.
        rt.send_message(cls, "cancel", task, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "state", task, &[])
            .unwrap(), FoundationValue::Int(3));
        assert!(rt.send_message(cls, "error", task, &[])
            .unwrap().as_object().is_some());
    }
    #[test]
    fn session_configuration_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSURLSessionConfiguration";
        let ov = FoundationValue::Object;
        // Default factory holds the default values.
        let config = rt.send_class_message(cls,
            "defaultSessionConfiguration", &[])
            .unwrap().as_object().unwrap();
        assert_eq!(rt.class_name_of(config).unwrap(), cls);
        assert_eq!(rt.send_message(cls, "identifier",
            config, &[]).unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "allowsCellularAccess",
            config, &[]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "waitsForConnectivity",
            config, &[]).unwrap(), FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "timeoutIntervalForRequest",
            config, &[]).unwrap(), FoundationValue::Double(60.0));
        assert_eq!(rt.send_message(cls, "timeoutIntervalForResource",
            config, &[]).unwrap(), FoundationValue::Double(604800.0));
        assert_eq!(rt.send_message(cls, "HTTPMaximumConnectionsPerHost",
            config, &[]).unwrap(), FoundationValue::Int(6));
        assert_eq!(rt.send_message(cls, "TLSMinimumSupportedProtocolVersion",
            config, &[]).unwrap(), FoundationValue::Int(771));
        assert_eq!(rt.send_message(cls, "TLSMaximumSupportedProtocolVersion",
            config, &[]).unwrap(), FoundationValue::Int(772));
        // Setters hold real values.
        rt.send_message(cls, "setAllowsCellularAccess:", config,
            &[FoundationValue::Bool(false)]).unwrap();
        rt.send_message(cls, "setWaitsForConnectivity:", config,
            &[FoundationValue::Bool(true)]).unwrap();
        rt.send_message(cls, "setTimeoutIntervalForRequest:", config,
            &[FoundationValue::Double(15.0)]).unwrap();
        rt.send_message(cls, "setTimeoutIntervalForResource:", config,
            &[FoundationValue::Double(120.0)]).unwrap();
        rt.send_message(cls, "setHTTPMaximumConnectionsPerHost:", config,
            &[FoundationValue::Int(2)]).unwrap();
        rt.send_message(cls, "setHTTPCookieAcceptPolicy:", config,
            &[FoundationValue::Int(1)]).unwrap();
        rt.send_message(cls, "setRequestCachePolicy:", config,
            &[FoundationValue::Int(2)]).unwrap();
        rt.send_message(cls, "setNetworkServiceType:", config,
            &[FoundationValue::Int(3)]).unwrap();
        rt.send_message(cls, "setMultipathServiceType:", config,
            &[FoundationValue::Int(1)]).unwrap();
        rt.send_message(cls, "setTLSMinimumSupportedProtocolVersion:",
            config, &[FoundationValue::Int(772)]).unwrap();
        let container = rt.nsstring("group.example");
        rt.send_message(cls, "setSharedContainerIdentifier:", config,
            &[ov(container)]).unwrap();
        let header_name = rt.nsstring("X-Gate");
        let header_value = rt.nsstring("on");
        let headers = rt.alloc(FoundationObject::Dictionary {
            entries: vec![(header_name, header_value)],
            mutable: false,
        });
        rt.send_message(cls, "setHTTPAdditionalHeaders:", config,
            &[ov(headers)]).unwrap();
        let proxy = rt.alloc(FoundationObject::Dictionary {
            entries: Vec::new(),
            mutable: false,
        });
        rt.send_message(cls, "setConnectionProxyDictionary:", config,
            &[ov(proxy)]).unwrap();
        let classes = rt.alloc(FoundationObject::Array(Vec::new()));
        rt.send_message(cls, "setProtocolClasses:", config,
            &[ov(classes)]).unwrap();
        assert_eq!(rt.send_message(cls, "allowsCellularAccess",
            config, &[]).unwrap(), FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "timeoutIntervalForRequest",
            config, &[]).unwrap(), FoundationValue::Double(15.0));
        assert_eq!(rt.send_message(cls, "HTTPMaximumConnectionsPerHost",
            config, &[]).unwrap(), FoundationValue::Int(2));
        assert_eq!(rt.send_message(cls, "HTTPCookieAcceptPolicy",
            config, &[]).unwrap(), FoundationValue::Int(1));
        assert_eq!(rt.send_message(cls, "requestCachePolicy",
            config, &[]).unwrap(), FoundationValue::Int(2));
        assert_eq!(rt.send_message(cls, "networkServiceType",
            config, &[]).unwrap(), FoundationValue::Int(3));
        assert_eq!(rt.send_message(cls, "multipathServiceType",
            config, &[]).unwrap(), FoundationValue::Int(1));
        let held = rt.send_message(cls, "sharedContainerIdentifier",
            config, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(held).unwrap(), "group.example");
        assert_eq!(rt.send_message(cls, "connectionProxyDictionary",
            config, &[]).unwrap(), ov(proxy));
        // Nil clears headers, proxy and protocol classes.
        rt.send_message(cls, "setHTTPAdditionalHeaders:", config,
            &[FoundationValue::Null]).unwrap();
        rt.send_message(cls, "setConnectionProxyDictionary:", config,
            &[FoundationValue::Null]).unwrap();
        rt.send_message(cls, "setProtocolClasses:", config,
            &[FoundationValue::Null]).unwrap();
        assert_eq!(rt.send_message(cls, "connectionProxyDictionary",
            config, &[]).unwrap(), FoundationValue::Null);
        // Background factory holds the identifier;
        // ephemeral holds its own storages.
        let ident = rt.nsstring("gate.background");
        let background = rt.send_class_message(cls,
            "backgroundSessionConfigurationWithIdentifier:",
            &[ov(ident)]).unwrap().as_object().unwrap();
        let held = rt.send_message(cls, "identifier",
            background, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(held).unwrap(), "gate.background");
        let ephemeral = rt.send_class_message(cls,
            "ephemeralSessionConfiguration", &[])
            .unwrap().as_object().unwrap();
        for selector in ["HTTPCookieStorage", "URLCache",
            "URLCredentialStorage"] {
            assert!(rt.send_message(cls, selector,
                ephemeral, &[]).unwrap().as_object().is_some());
        }
        // Invalid values raise, nothing coerced.
        let not_string = rt.alloc_default("NSURLRequest").unwrap();
        for (selector, arg) in [
            ("setTimeoutIntervalForRequest:",
                FoundationValue::Double(-1.0)),
            ("setTimeoutIntervalForResource:",
                FoundationValue::Double(f64::NAN)),
            ("setHTTPMaximumConnectionsPerHost:",
                FoundationValue::Int(-1)),
            ("setHTTPCookieAcceptPolicy:", FoundationValue::Int(3)),
            ("setRequestCachePolicy:", FoundationValue::Int(6)),
            ("setNetworkServiceType:", FoundationValue::Int(9)),
            ("setMultipathServiceType:", FoundationValue::Int(4)),
            ("setTLSMinimumSupportedProtocolVersion:",
                FoundationValue::Int(768)),
            ("setTLSMaximumSupportedProtocolVersion:",
                FoundationValue::Int(773)),
            ("setSharedContainerIdentifier:", ov(not_string)),
            ("setHTTPAdditionalHeaders:", ov(not_string)),
            ("setConnectionProxyDictionary:", ov(not_string)),
            ("setProtocolClasses:", ov(not_string)),
            ("setURLCache:", ov(not_string)),
            ("setHTTPCookieStorage:", ov(not_string)),
            ("setURLCredentialStorage:", ov(not_string)),
        ] {
            assert!(rt.send_message(cls, selector, config,
                &[arg]).is_err(), "{selector} must raise");
        }
        assert!(rt.send_class_message(cls,
            "backgroundSessionConfigurationWithIdentifier:",
            &[FoundationValue::Null]).is_err());
        assert!(rt.send_class_message(cls,
            "backgroundSessionConfigurationWithIdentifier:",
            &[ov(not_string)]).is_err());
        // Copy distinct and equal, same hash;
        // description names class and identifier.
        let copy = rt.send_message(cls, "copy", background, &[])
            .unwrap().as_object().unwrap();
        assert_ne!(copy, background);
        assert_eq!(rt.send_message(cls, "isEqual:", background,
            &[ov(copy)]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "hash", background, &[])
            .unwrap(),
            rt.send_message(cls, "hash", copy, &[]).unwrap());
        assert_eq!(rt.send_message(cls, "isEqual:", background,
            &[FoundationValue::Null]).unwrap(),
            FoundationValue::Bool(false));
        let value = rt.send_message(cls, "description",
            background, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(value).unwrap();
        assert!(desc.contains("NSURLSessionConfiguration"));
        assert!(desc.contains("identifier: gate.background"));
        // Plain init holds the default configuration,
        // equal to a fresh default, same hash.
        let plain = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", plain, &[]).unwrap();
        let fresh = rt.send_class_message(cls,
            "defaultSessionConfiguration", &[])
            .unwrap().as_object().unwrap();
        assert_eq!(rt.send_message(cls, "isEqual:", plain,
            &[ov(fresh)]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "hash", plain, &[])
            .unwrap(),
            rt.send_message(cls, "hash", fresh, &[]).unwrap());
        assert_eq!(rt.send_message(cls, "isEqual:", plain,
            &[ov(background)]).unwrap(),
            FoundationValue::Bool(false));
    }
    #[test]
    fn transaction_metrics_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSURLSessionTaskTransactionMetrics";
        let ov = FoundationValue::Object;
        // Recorded values held: request, response,
        // protocol, phase dates, fetch type, flags,
        // byte counts.
        let request = rt.alloc_default("NSURLRequest").unwrap();
        let response = rt.alloc_default("NSURLResponse").unwrap();
        let metrics = rt.alloc(FoundationObject::TransactionMetrics(
            crate::wave1::TransactionMetricsState {
                request: Some(request),
                response: Some(response),
                protocol_name: Some("h2".to_string()),
                fetch_start: Some(1000.0),
                domain_lookup_start: Some(1000.1),
                domain_lookup_end: Some(1000.2),
                connect_start: Some(1000.3),
                connect_end: Some(1000.4),
                secure_start: Some(1000.5),
                secure_end: Some(1000.6),
                request_start: Some(1000.7),
                request_end: Some(1000.8),
                response_start: Some(1000.9),
                response_end: Some(1001.0),
                resource_fetch_type: 1,
                is_proxy: false,
                is_reused: true,
                is_multipath: false,
                is_cellular: true,
                is_expensive: false,
                is_constrained: false,
                request_header_bytes_sent: 100,
                request_body_bytes_sent: 200,
                request_body_bytes_before_encoding: 300,
                response_header_bytes_received: 400,
                response_body_bytes_received: 500,
                response_body_bytes_after_decoding: 600,
            },
        ));
        assert_eq!(rt.class_name_of(metrics).unwrap(), cls);
        assert_eq!(rt.send_message(cls, "request", metrics,
            &[]).unwrap(), ov(request));
        assert_eq!(rt.send_message(cls, "response", metrics,
            &[]).unwrap(), ov(response));
        let proto = rt.send_message(cls, "networkProtocolName",
            metrics, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(proto).unwrap(), "h2");
        for (selector, want) in [
            ("fetchStartDate", 1000.0),
            ("domainLookupStartDate", 1000.1),
            ("domainLookupEndDate", 1000.2),
            ("connectStartDate", 1000.3),
            ("connectEndDate", 1000.4),
            ("secureConnectionStartDate", 1000.5),
            ("secureConnectionEndDate", 1000.6),
            ("requestStartDate", 1000.7),
            ("requestEndDate", 1000.8),
            ("responseStartDate", 1000.9),
            ("responseEndDate", 1001.0),
        ] {
            let date = rt.send_message(cls, selector, metrics,
                &[]).unwrap().as_object().unwrap();
            assert_eq!(rt.date_value(date).unwrap(), want);
        }
        // Phase dates are fresh objects each call.
        let d1 = rt.send_message(cls, "fetchStartDate",
            metrics, &[]).unwrap().as_object().unwrap();
        let d2 = rt.send_message(cls, "fetchStartDate",
            metrics, &[]).unwrap().as_object().unwrap();
        assert_ne!(d1, d2);
        assert_eq!(rt.send_message(cls, "resourceFetchType",
            metrics, &[]).unwrap(), FoundationValue::Int(1));
        for (selector, want) in [
            ("isProxyConnection", false),
            ("isReusedConnection", true),
            ("isMultipath", false),
            ("isCellular", true),
            ("isExpensive", false),
            ("isConstrained", false),
        ] {
            assert_eq!(rt.send_message(cls, selector, metrics,
                &[]).unwrap(), FoundationValue::Bool(want));
        }
        for (selector, want) in [
            ("requestHeaderBytesSent", 100),
            ("requestBodyBytesSent", 200),
            ("requestBodyBytesBeforeEncoding", 300),
            ("responseHeaderBytesReceived", 400),
            ("responseBodyBytesReceived", 500),
            ("responseBodyBytesAfterDecoding", 600),
        ] {
            assert_eq!(rt.send_message(cls, selector, metrics,
                &[]).unwrap(), FoundationValue::Int(want));
        }
        // Copy distinct and equal, same hash;
        // description names class, protocol, type.
        let copy = rt.send_message(cls, "copy", metrics, &[])
            .unwrap().as_object().unwrap();
        assert_ne!(copy, metrics);
        assert_eq!(rt.send_message(cls, "isEqual:", metrics,
            &[ov(copy)]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "hash", metrics, &[])
            .unwrap(),
            rt.send_message(cls, "hash", copy, &[]).unwrap());
        assert_eq!(rt.send_message(cls, "isEqual:", metrics,
            &[FoundationValue::Null]).unwrap(),
            FoundationValue::Bool(false));
        let value = rt.send_message(cls, "description",
            metrics, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(value).unwrap();
        assert!(desc.contains("NSURLSessionTaskTransactionMetrics"));
        assert!(desc.contains("protocol: h2"));
        assert!(desc.contains("fetchType: 1"));
        // Plain init: no request/response/protocol,
        // no phase dates, type 0, flags false, zero
        // byte counts; not equal to recorded.
        let plain = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", plain, &[]).unwrap();
        for selector in ["request", "response",
            "networkProtocolName", "fetchStartDate",
            "responseEndDate"] {
            assert_eq!(rt.send_message(cls, selector, plain,
                &[]).unwrap(), FoundationValue::Null);
        }
        assert_eq!(rt.send_message(cls, "resourceFetchType",
            plain, &[]).unwrap(), FoundationValue::Int(0));
        assert_eq!(rt.send_message(cls, "isCellular", plain,
            &[]).unwrap(), FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "requestBodyBytesSent",
            plain, &[]).unwrap(), FoundationValue::Int(0));
        assert_eq!(rt.send_message(cls, "isEqual:", metrics,
            &[ov(plain)]).unwrap(), FoundationValue::Bool(false));
        let plain2 = rt.alloc_default(cls).unwrap();
        assert_eq!(rt.send_message(cls, "isEqual:", plain,
            &[ov(plain2)]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "hash", plain, &[])
            .unwrap(),
            rt.send_message(cls, "hash", plain2, &[]).unwrap());
    }
    #[test]
    fn task_metrics_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSURLSessionTaskMetrics";
        let ov = FoundationValue::Object;
        // Recorded values held: interval start and
        // duration, redirect count, transactions.
        let tx = rt.alloc_default(
            "NSURLSessionTaskTransactionMetrics").unwrap();
        let metrics = rt.alloc(FoundationObject::TaskMetrics(
            crate::wave1::TaskMetricsState {
                task_interval_start: 1000.0,
                task_interval_duration: 2.5,
                redirect_count: 2,
                transactions: vec![tx],
            },
        ));
        assert_eq!(rt.class_name_of(metrics).unwrap(), cls);
        let interval = rt.send_message(cls, "taskInterval",
            metrics, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.class_name_of(interval).unwrap(),
            "NSDateInterval");
        let start = rt.send_message("NSDateInterval",
            "startDate", interval, &[]).unwrap()
            .as_object().unwrap();
        assert_eq!(rt.date_value(start).unwrap(), 1000.0);
        assert_eq!(rt.send_message("NSDateInterval",
            "duration", interval, &[]).unwrap(),
            FoundationValue::Double(2.5));
        // Interval is a fresh object each call.
        let interval2 = rt.send_message(cls, "taskInterval",
            metrics, &[]).unwrap().as_object().unwrap();
        assert_ne!(interval, interval2);
        assert_eq!(rt.send_message(cls, "redirectCount",
            metrics, &[]).unwrap(), FoundationValue::Int(2));
        let txs = rt.send_message(cls, "transactionMetrics",
            metrics, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.send_message("NSArray", "count", txs,
            &[]).unwrap(), FoundationValue::Int(1));
        assert_eq!(rt.send_message("NSArray",
            "objectAtIndex:", txs,
            &[FoundationValue::Int(0)]).unwrap(), ov(tx));
        // Copy distinct and equal, same hash; description
        // names class, redirects and transaction count.
        let copy = rt.send_message(cls, "copy", metrics, &[])
            .unwrap().as_object().unwrap();
        assert_ne!(copy, metrics);
        assert_eq!(rt.send_message(cls, "isEqual:", metrics,
            &[ov(copy)]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "hash", metrics, &[])
            .unwrap(),
            rt.send_message(cls, "hash", copy, &[]).unwrap());
        assert_eq!(rt.send_message(cls, "isEqual:", metrics,
            &[FoundationValue::Null]).unwrap(),
            FoundationValue::Bool(false));
        let value = rt.send_message(cls, "description",
            metrics, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(value).unwrap();
        assert!(desc.contains("NSURLSessionTaskMetrics"));
        assert!(desc.contains("redirectCount: 2"));
        assert!(desc.contains("transactions: 1"));
        // Plain init: zero interval, zero redirects,
        // no transactions; not equal to recorded.
        let plain = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", plain, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "redirectCount",
            plain, &[]).unwrap(), FoundationValue::Int(0));
        let plain_interval = rt.send_message(cls,
            "taskInterval", plain, &[]).unwrap()
            .as_object().unwrap();
        assert_eq!(rt.send_message("NSDateInterval",
            "duration", plain_interval, &[]).unwrap(),
            FoundationValue::Double(0.0));
        let plain_txs = rt.send_message(cls,
            "transactionMetrics", plain, &[]).unwrap()
            .as_object().unwrap();
        assert_eq!(rt.send_message("NSArray", "count",
            plain_txs, &[]).unwrap(), FoundationValue::Int(0));
        assert_eq!(rt.send_message(cls, "isEqual:", metrics,
            &[ov(plain)]).unwrap(), FoundationValue::Bool(false));
        let plain2 = rt.alloc_default(cls).unwrap();
        assert_eq!(rt.send_message(cls, "isEqual:", plain,
            &[ov(plain2)]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "hash", plain, &[])
            .unwrap(),
            rt.send_message(cls, "hash", plain2, &[]).unwrap());
    }
    #[test]
    fn websocket_message_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSURLSessionWebSocketMessage";
        let ov = FoundationValue::Object;
        // Data message: type 0, data held, string nil.
        let data = rt.alloc(FoundationObject::Data(b"hello".to_vec()));
        let msg = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "initWithData:", msg,
            &[ov(data)]).unwrap();
        assert_eq!(rt.class_name_of(msg).unwrap(), cls);
        assert_eq!(rt.send_message(cls, "type", msg, &[])
            .unwrap(), FoundationValue::Int(0));
        assert_eq!(rt.send_message(cls, "data", msg, &[])
            .unwrap(), ov(data));
        assert_eq!(rt.send_message(cls, "string", msg, &[])
            .unwrap(), FoundationValue::Null);
        // String message: type 1, string held, data nil.
        let text = rt.nsstring("gate-102");
        let smsg = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "initWithString:", smsg,
            &[ov(text)]).unwrap();
        assert_eq!(rt.send_message(cls, "type", smsg, &[])
            .unwrap(), FoundationValue::Int(1));
        assert_eq!(rt.send_message(cls, "data", smsg, &[])
            .unwrap(), FoundationValue::Null);
        let held = rt.send_message(cls, "string", smsg, &[])
            .unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(held).unwrap(), "gate-102");
        assert_eq!(rt.send_message(cls, "isEqual:", msg,
            &[ov(smsg)]).unwrap(), FoundationValue::Bool(false));
        // Copy distinct and equal, same hash; description
        // names class and type.
        let copy = rt.send_message(cls, "copy", smsg, &[])
            .unwrap().as_object().unwrap();
        assert_ne!(copy, smsg);
        assert_eq!(rt.send_message(cls, "isEqual:", smsg,
            &[ov(copy)]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "hash", smsg, &[])
            .unwrap(),
            rt.send_message(cls, "hash", copy, &[]).unwrap());
        assert_eq!(rt.send_message(cls, "isEqual:", smsg,
            &[FoundationValue::Null]).unwrap(),
            FoundationValue::Bool(false));
        let value = rt.send_message(cls, "description",
            smsg, &[]).unwrap().as_object().unwrap();
        let desc = rt.string_value(value).unwrap();
        assert!(desc.contains("NSURLSessionWebSocketMessage"));
        assert!(desc.contains("type: 1"));
        // Same bytes in a fresh NSData are equal.
        let data2 = rt.alloc(FoundationObject::Data(b"hello".to_vec()));
        let msg2 = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "initWithData:", msg2,
            &[ov(data2)]).unwrap();
        assert_eq!(rt.send_message(cls, "isEqual:", msg,
            &[ov(msg2)]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "hash", msg, &[])
            .unwrap(),
            rt.send_message(cls, "hash", msg2, &[]).unwrap());
        // Plain init: data type, no payload.
        let plain = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", plain, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "type", plain, &[])
            .unwrap(), FoundationValue::Int(0));
        assert_eq!(rt.send_message(cls, "data", plain, &[])
            .unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "string", plain, &[])
            .unwrap(), FoundationValue::Null);
        // Invalid input raises NSInvalidArgumentException.
        let domain_of = |e: FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain,
            other => format!("{other:?}"),
        };
        let not_typed = rt.alloc(FoundationObject::Array(Vec::new()));
        for (sel, args) in [
            ("initWithData:", vec![FoundationValue::Null]),
            ("initWithData:", vec![ov(not_typed)]),
            ("initWithData:", vec![ov(text)]),
            ("initWithString:", vec![FoundationValue::Null]),
            ("initWithString:", vec![ov(not_typed)]),
            ("initWithString:", vec![ov(data)]),
        ] {
            let bad = rt.alloc_default(cls).unwrap();
            let err = rt.send_message(cls, sel, bad, &args)
                .unwrap_err();
            assert_eq!(domain_of(err),
                "NSInvalidArgumentException");
        }
    }
    #[test]
    fn url_credential_storage_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSURLCredentialStorage";
        let ov = FoundationValue::Object;
        let host = rt.nsstring("example.com");
        let https = rt.nsstring("https");
        let basic = rt.nsstring("NSURLAuthenticationMethodHTTPBasic");
        let space = rt.alloc_default("NSURLProtectionSpace").unwrap();
        rt.send_message("NSURLProtectionSpace",
            "initWithHost:port:protocol:realm:authenticationMethod:",
            space, &[ov(host), FoundationValue::Int(443), ov(https),
                FoundationValue::Null, ov(basic)]).unwrap();
        let user = rt.nsstring("gate-user");
        let cred = rt.alloc_default("NSURLCredential").unwrap();
        rt.send_message("NSURLCredential",
            "initWithUser:password:persistence:", cred,
            &[ov(user), FoundationValue::Null,
                FoundationValue::Int(1)]).unwrap();
        let storage = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", storage, &[]).unwrap();
        assert_eq!(rt.class_name_of(storage).unwrap(), cls);
        // Empty at first: no credentials, no default,
        // empty allCredentials.
        let empty = rt.send_message(cls,
            "credentialsForProtectionSpace:", storage,
            &[ov(space)]).unwrap().as_object().unwrap();
        assert_eq!(rt.send_message("NSDictionary", "count",
            empty, &[]).unwrap(), FoundationValue::Int(0));
        assert_eq!(rt.send_message(cls,
            "defaultCredentialForProtectionSpace:", storage,
            &[ov(space)]).unwrap(), FoundationValue::Null);
        // Set credential and default; held by user key.
        rt.send_message(cls, "setCredential:forProtectionSpace:",
            storage, &[ov(cred), ov(space)]).unwrap();
        rt.send_message(cls,
            "setDefaultCredential:forProtectionSpace:",
            storage, &[ov(cred), ov(space)]).unwrap();
        let held = rt.send_message(cls,
            "credentialsForProtectionSpace:", storage,
            &[ov(space)]).unwrap().as_object().unwrap();
        assert_eq!(rt.send_message("NSDictionary", "count",
            held, &[]).unwrap(), FoundationValue::Int(1));
        let key = rt.nsstring("gate-user");
        assert_eq!(rt.send_message("NSDictionary",
            "objectForKey:", held, &[ov(key)]).unwrap(),
            ov(cred));
        assert_eq!(rt.send_message(cls,
            "defaultCredentialForProtectionSpace:", storage,
            &[ov(space)]).unwrap(), ov(cred));
        let all = rt.send_message(cls, "allCredentials",
            storage, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.send_message("NSDictionary", "count",
            all, &[]).unwrap(), FoundationValue::Int(1));
        // Copy distinct and equal, same hash; description
        // names class and counts.
        let copy = rt.send_message(cls, "copy", storage, &[])
            .unwrap().as_object().unwrap();
        assert_ne!(copy, storage);
        assert_eq!(rt.send_message(cls, "isEqual:", storage,
            &[ov(copy)]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "hash", storage, &[])
            .unwrap(),
            rt.send_message(cls, "hash", copy, &[]).unwrap());
        let value = rt.send_message(cls, "description",
            storage, &[]).unwrap().as_object().unwrap();
        let text = rt.string_value(value).unwrap();
        assert!(text.contains("NSURLCredentialStorage"));
        assert!(text.contains("credentials: 1"));
        // Nil default clears; remove drops the credential.
        rt.send_message(cls,
            "setDefaultCredential:forProtectionSpace:",
            storage, &[FoundationValue::Null, ov(space)])
            .unwrap();
        assert_eq!(rt.send_message(cls,
            "defaultCredentialForProtectionSpace:", storage,
            &[ov(space)]).unwrap(), FoundationValue::Null);
        rt.send_message(cls,
            "removeCredential:forProtectionSpace:options:",
            storage, &[ov(cred), ov(space),
                FoundationValue::Null]).unwrap();
        let after = rt.send_message(cls,
            "credentialsForProtectionSpace:", storage,
            &[ov(space)]).unwrap().as_object().unwrap();
        assert_eq!(rt.send_message("NSDictionary", "count",
            after, &[]).unwrap(), FoundationValue::Int(0));
        assert_eq!(rt.send_message(cls, "isEqual:", storage,
            &[ov(copy)]).unwrap(), FoundationValue::Bool(false));
        // Invalid input raises NSInvalidArgumentException.
        let domain_of = |e: FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain,
            other => format!("{other:?}"),
        };
        let not_typed = rt.alloc(FoundationObject::Array(Vec::new()));
        for (sel, args) in [
            ("credentialsForProtectionSpace:",
                vec![FoundationValue::Null]),
            ("credentialsForProtectionSpace:",
                vec![ov(not_typed)]),
            ("setCredential:forProtectionSpace:",
                vec![FoundationValue::Null, ov(space)]),
            ("setCredential:forProtectionSpace:",
                vec![ov(not_typed), ov(space)]),
            ("setCredential:forProtectionSpace:",
                vec![ov(cred), ov(not_typed)]),
            ("removeCredential:forProtectionSpace:options:",
                vec![ov(cred), ov(space), ov(not_typed)]),
            ("defaultCredentialForProtectionSpace:",
                vec![ov(not_typed)]),
            ("setDefaultCredential:forProtectionSpace:",
                vec![ov(not_typed), ov(space)]),
        ] {
            let err = rt.send_message(cls, sel, storage, &args)
                .unwrap_err();
            assert_eq!(domain_of(err),
                "NSInvalidArgumentException");
        }
    }
    #[test]
    fn url_authentication_challenge_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSURLAuthenticationChallenge";
        let ov = FoundationValue::Object;
        let sel = "initWithProtectionSpace:proposedCredential:previousFailureCount:failureResponse:error:sender:";
        let host = rt.nsstring("example.com");
        let https = rt.nsstring("https");
        let basic = rt.nsstring("NSURLAuthenticationMethodHTTPBasic");
        let space = rt.alloc_default("NSURLProtectionSpace").unwrap();
        rt.send_message("NSURLProtectionSpace",
            "initWithHost:port:protocol:realm:authenticationMethod:",
            space, &[ov(host), FoundationValue::Int(443), ov(https),
                FoundationValue::Null, ov(basic)]).unwrap();
        let user = rt.nsstring("gate-user");
        let cred = rt.alloc_default("NSURLCredential").unwrap();
        rt.send_message("NSURLCredential",
            "initWithUser:password:persistence:", cred,
            &[ov(user), FoundationValue::Null,
                FoundationValue::Int(1)]).unwrap();
        let response = rt.alloc_default("NSHTTPURLResponse").unwrap();
        let error = rt.alloc_default("NSError").unwrap();
        let challenge = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, sel, challenge,
            &[ov(space), ov(cred), FoundationValue::Int(2),
                ov(response), ov(error), FoundationValue::Null]).unwrap();
        assert_eq!(rt.class_name_of(challenge).unwrap(), cls);
        assert_eq!(rt.send_message(cls, "protectionSpace", challenge, &[])
            .unwrap(), ov(space));
        assert_eq!(rt.send_message(cls, "proposedCredential", challenge, &[])
            .unwrap(), ov(cred));
        assert_eq!(rt.send_message(cls, "previousFailureCount", challenge, &[])
            .unwrap(), FoundationValue::Int(2));
        assert_eq!(rt.send_message(cls, "failureResponse", challenge, &[])
            .unwrap(), ov(response));
        assert_eq!(rt.send_message(cls, "error", challenge, &[])
            .unwrap(), ov(error));
        let sender = rt.send_message(cls, "sender", challenge, &[])
            .unwrap().as_object().unwrap();
        assert_ne!(sender, challenge);
        // Copy distinct and equal, same hash; description
        // names class and failure count.
        let copy = rt.send_message(cls, "copy", challenge, &[])
            .unwrap().as_object().unwrap();
        assert_ne!(copy, challenge);
        assert_eq!(rt.send_message(cls, "isEqual:", challenge, &[ov(copy)])
            .unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "hash", challenge, &[]).unwrap(),
            rt.send_message(cls, "hash", copy, &[]).unwrap());
        let value = rt.send_message(cls, "description", challenge, &[])
            .unwrap().as_object().unwrap();
        let text = rt.string_value(value).unwrap();
        assert!(text.contains("NSURLAuthenticationChallenge"));
        assert!(text.contains("previousFailureCount: 2"));
        // Nil proposed credential, response and error
        // held as none; zero failures.
        let bare = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, sel, bare,
            &[ov(space), FoundationValue::Null, FoundationValue::Int(0),
                FoundationValue::Null, FoundationValue::Null,
                FoundationValue::Null]).unwrap();
        assert_eq!(rt.send_message(cls, "proposedCredential", bare, &[])
            .unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "failureResponse", bare, &[])
            .unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "error", bare, &[]).unwrap(),
            FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "isEqual:", challenge, &[ov(bare)])
            .unwrap(), FoundationValue::Bool(false));
        // Plain init: no space, credential, response or
        // error, zero failures.
        let plain = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", plain, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "protectionSpace", plain, &[])
            .unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "previousFailureCount", plain, &[])
            .unwrap(), FoundationValue::Int(0));
        // Invalid input raises NSInvalidArgumentException.
        let domain_of = |e: FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain,
            other => format!("{other:?}"),
        };
        let not_typed = rt.alloc(FoundationObject::Array(Vec::new()));
        for args in [
            vec![FoundationValue::Null, ov(cred), FoundationValue::Int(0),
                FoundationValue::Null, FoundationValue::Null,
                FoundationValue::Null],
            vec![ov(not_typed), ov(cred), FoundationValue::Int(0),
                FoundationValue::Null, FoundationValue::Null,
                FoundationValue::Null],
            vec![ov(space), ov(not_typed), FoundationValue::Int(0),
                FoundationValue::Null, FoundationValue::Null,
                FoundationValue::Null],
            vec![ov(space), ov(cred), FoundationValue::Int(-1),
                FoundationValue::Null, FoundationValue::Null,
                FoundationValue::Null],
            vec![ov(space), ov(cred), FoundationValue::Int(0),
                ov(not_typed), FoundationValue::Null,
                FoundationValue::Null],
            vec![ov(space), ov(cred), FoundationValue::Int(0),
                FoundationValue::Null, ov(not_typed),
                FoundationValue::Null],
        ] {
            let bad = rt.alloc_default(cls).unwrap();
            let err = rt.send_message(cls, sel, bad, &args).unwrap_err();
            assert_eq!(domain_of(err), "NSInvalidArgumentException");
        }
    }
    #[test]
    fn http_url_response_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSHTTPURLResponse";
        let ov = FoundationValue::Object;
        let url = rt.nsurl("https://example.com/files/report%20final");
        let version = rt.nsstring("HTTP/1.1");
        let header = |rt: &mut FoundationRuntime, pairs: &[(&str, &str)]| {
            let entries = pairs
                .iter()
                .map(|(k, v)| (rt.nsstring(k), rt.nsstring(v)))
                .collect();
            rt.alloc(FoundationObject::Dictionary { entries, mutable: false })
        };
        let fields = header(&mut rt, &[
            ("Content-Type", "application/pdf; charset=utf-8"),
            ("Content-Length", "4096"),
            ("X-Gate", "widen95"),
        ]);
        let response = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "initWithURL:statusCode:HTTPVersion:headerFields:",
            response, &[ov(url), FoundationValue::Int(200), ov(version), ov(fields)]).unwrap();
        assert_eq!(rt.class_name_of(response).unwrap(), cls);
        assert_eq!(rt.send_message(cls, "URL", response, &[]).unwrap(), ov(url));
        assert_eq!(rt.send_message(cls, "statusCode", response, &[]).unwrap(),
            FoundationValue::Int(200));
        // MIME type, encoding and length derive from the
        // Content-Type and Content-Length headers.
        let value = rt.send_message(cls, "MIMEType", response, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(value).unwrap(), "application/pdf");
        let value = rt.send_message(cls, "textEncodingName", response, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(value).unwrap(), "utf-8");
        assert_eq!(rt.send_message(cls, "expectedContentLength", response, &[]).unwrap(),
            FoundationValue::Int(4096));
        let value = rt.send_message(cls, "suggestedFilename", response, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(value).unwrap(), "report final.pdf");
        // Header lookup is case-insensitive, nil when absent.
        let key = rt.nsstring("x-gate");
        let value = rt.send_message(cls, "valueForHTTPHeaderField:", response, &[ov(key)])
            .unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(value).unwrap(), "widen95");
        let missing_key = rt.nsstring("X-Absent");
        assert_eq!(rt.send_message(cls, "valueForHTTPHeaderField:", response, &[ov(missing_key)])
            .unwrap(), FoundationValue::Null);
        // allHeaderFields is a fresh dictionary each call.
        let all1 = rt.send_message(cls, "allHeaderFields", response, &[]).unwrap().as_object().unwrap();
        let all2 = rt.send_message(cls, "allHeaderFields", response, &[]).unwrap().as_object().unwrap();
        assert_ne!(all1, all2);
        let gate_key = rt.nsstring("X-Gate");
        let value = rt.send_message("NSDictionary", "objectForKey:", all1, &[ov(gate_key)])
            .unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(value).unwrap(), "widen95");
        // Localized status text, unknown code included.
        for (code, want) in [(200, "OK"), (404, "Not Found"), (599, "Unknown")] {
            let value = rt.send_class_message(cls, "localizedStringForStatusCode:",
                &[FoundationValue::Int(code)]).unwrap().as_object().unwrap();
            assert_eq!(rt.string_value(value).unwrap(), want);
        }
        // No headers: nil MIME/encoding, unknown length,
        // empty header dictionary; bad Content-Length too.
        let bare_fields = header(&mut rt, &[("Content-Length", "soon")]);
        let bare = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "initWithURL:statusCode:HTTPVersion:headerFields:",
            bare, &[ov(url), FoundationValue::Int(404), FoundationValue::Null,
            ov(bare_fields)]).unwrap();
        assert_eq!(rt.send_message(cls, "MIMEType", bare, &[]).unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "textEncodingName", bare, &[]).unwrap(),
            FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "expectedContentLength", bare, &[]).unwrap(),
            FoundationValue::Int(-1));
        assert_eq!(rt.send_message(cls, "isEqual:", response, &[ov(bare)]).unwrap(),
            FoundationValue::Bool(false));
        // Invalid input raises NSInvalidArgumentException.
        let domain_of = |e: FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain,
            other => format!("{other:?}"),
        };
        let number = rt.nsnumber_int(3);
        let gate_name = rt.nsstring("X-Gate");
        let bad_value = rt.alloc(FoundationObject::Dictionary {
            entries: vec![(gate_name, number)],
            mutable: false,
        });
        let gate_value = rt.nsstring("widen95");
        let bad_name = rt.alloc(FoundationObject::Dictionary {
            entries: vec![(number, gate_value)],
            mutable: false,
        });
        for args in [
            vec![ov(version), FoundationValue::Int(200), ov(version), ov(fields)],
            vec![ov(url), FoundationValue::Int(200), ov(number), ov(fields)],
            vec![ov(url), FoundationValue::Int(200), ov(version), ov(version)],
            vec![ov(url), FoundationValue::Int(200), ov(version), ov(bad_value)],
            vec![ov(url), FoundationValue::Int(200), ov(version), ov(bad_name)],
        ] {
            let bad = rt.alloc_default(cls).unwrap();
            let err = rt.send_message(cls,
                "initWithURL:statusCode:HTTPVersion:headerFields:", bad, &args).unwrap_err();
            assert_eq!(domain_of(err), "NSInvalidArgumentException");
        }
        let err = rt.send_message(cls, "valueForHTTPHeaderField:", response,
            &[FoundationValue::Null]).unwrap_err();
        assert_eq!(domain_of(err), "NSInvalidArgumentException");
        let err = rt.send_message(cls, "valueForHTTPHeaderField:", response,
            &[ov(number)]).unwrap_err();
        assert_eq!(domain_of(err), "NSInvalidArgumentException");
    }
    #[test]
    fn process_info_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSProcessInfo";
        let mut env = std::collections::HashMap::new();
        env.insert("USER".to_string(), "gateuser".to_string());
        env.insert("GATE_KEY".to_string(), "gate-value".to_string());
        rt.set_process_info(
            vec!["/var/containers/GateProcessApp".to_string(), "--gate".to_string()],
            env,
        );
        // Singleton identity; plain init is distinct but
        // shares the same process state.
        let info = rt.send_class_message(cls, "processInfo", &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.send_class_message(cls, "processInfo", &[]).unwrap(), FoundationValue::Object(info));
        let plain = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", plain, &[]).unwrap();
        assert_ne!(plain, info);
        assert_eq!(rt.send_message(cls, "isEqual:", info, &[FoundationValue::Object(info)]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:", info, &[FoundationValue::Object(plain)]).unwrap(), FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "hash", info, &[]).unwrap(), FoundationValue::Int(info.0 as i64));
        let desc = rt.send_message(cls, "description", info, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc).unwrap().contains("NSProcessInfo"));
        // Held process name: argv[0] basename, then the
        // setProcessName: override, seen through plain too.
        let name = rt.send_message(cls, "processName", info, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(name).unwrap(), "GateProcessApp");
        let renamed = rt.nsstring("RenamedGate");
        rt.send_message(cls, "setProcessName:", info, &[FoundationValue::Object(renamed)]).unwrap();
        let name = rt.send_message(cls, "processName", plain, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(name).unwrap(), "RenamedGate");
        // Arguments and environment are fresh copies.
        let args1 = rt.send_message(cls, "arguments", info, &[]).unwrap().as_object().unwrap();
        let args2 = rt.send_message(cls, "arguments", info, &[]).unwrap().as_object().unwrap();
        assert_ne!(args1, args2);
        assert_eq!(rt.send_message("NSArray", "count", args1, &[]).unwrap(), FoundationValue::Int(2));
        let first = rt.send_message("NSArray", "objectAtIndex:", args1, &[FoundationValue::Int(1)]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(first).unwrap(), "--gate");
        let environment = rt.send_message(cls, "environment", info, &[]).unwrap().as_object().unwrap();
        let key = rt.nsstring("GATE_KEY");
        let value = rt.send_message("NSDictionary", "objectForKey:", environment, &[FoundationValue::Object(key)]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(value).unwrap(), "gate-value");
        let user = rt.send_message(cls, "userName", info, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(user).unwrap(), "gateuser");
        // Identity and host readings.
        let pid = rt.send_message(cls, "processIdentifier", info, &[]).unwrap();
        assert_eq!(pid, FoundationValue::Int(std::process::id() as i64));
        let host = rt.send_message(cls, "hostName", info, &[]).unwrap().as_object().unwrap();
        assert!(!rt.string_value(host).unwrap().is_empty());
        match rt.send_message(cls, "systemUptime", info, &[]).unwrap() {
            FoundationValue::Double(v) => assert!(v > 0.0),
            other => panic!("systemUptime must be double, got {other:?}"),
        }
        match rt.send_message(cls, "physicalMemory", info, &[]).unwrap() {
            FoundationValue::Int(v) => assert!(v > 0),
            other => panic!("physicalMemory must be int, got {other:?}"),
        }
        match rt.send_message(cls, "processorCount", info, &[]).unwrap() {
            FoundationValue::Int(v) => assert!(v >= 1),
            other => panic!("processorCount must be int, got {other:?}"),
        }
        assert_eq!(rt.send_message(cls, "activeProcessorCount", info, &[]).unwrap(),
            rt.send_message(cls, "processorCount", info, &[]).unwrap());
        // Guest OS version, held at 18.0.0.
        let version_string = rt.send_message(cls, "operatingSystemVersionString", info, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(version_string).unwrap().contains("18.0"));
        let struct_bytes = |major: i64, minor: i64, patch: i64| {
            let mut bytes = Vec::new();
            for v in [major, minor, patch] { bytes.extend_from_slice(&v.to_le_bytes()); }
            FoundationValue::StructBytes(bytes)
        };
        assert_eq!(rt.send_message(cls, "operatingSystemVersion", info, &[]).unwrap(), struct_bytes(18, 0, 0));
        for (version, want) in [((17, 9, 9), true), ((18, 0, 0), true), ((18, 0, 1), false), ((19, 0, 0), false)] {
            assert_eq!(rt.send_message(cls, "isOperatingSystemAtLeastVersion:", info,
                &[struct_bytes(version.0, version.1, version.2)]).unwrap(), FoundationValue::Bool(want));
        }
        assert_eq!(rt.send_message(cls, "operatingSystem", info, &[]).unwrap(), FoundationValue::Int(5));
        let os_name = rt.send_message(cls, "operatingSystemName", info, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(os_name).unwrap(), "NSMACHOperatingSystem");
        assert_eq!(rt.send_message(cls, "isMacCatalystApp", info, &[]).unwrap(), FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "isiOSAppOnMac", info, &[]).unwrap(), FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "thermalState", info, &[]).unwrap(), FoundationValue::Int(0));
        assert_eq!(rt.send_message(cls, "isLowPowerModeEnabled", info, &[]).unwrap(), FoundationValue::Bool(false));
        // globallyUniqueString differs per call.
        let unique1 = rt.send_message(cls, "globallyUniqueString", info, &[]).unwrap().as_object().unwrap();
        let unique2 = rt.send_message(cls, "globallyUniqueString", info, &[]).unwrap().as_object().unwrap();
        assert_ne!(rt.string_value(unique1).unwrap(), rt.string_value(unique2).unwrap());
        // Activity tokens are live until ended exactly once.
        let reason = rt.nsstring("gate activity");
        let token = rt.send_message(cls, "beginActivityWithOptions:reason:", info,
            &[FoundationValue::Int(0x00FFFFFF), FoundationValue::Object(reason)]).unwrap().as_object().unwrap();
        let token2 = rt.send_message(cls, "beginActivityWithOptions:reason:", info,
            &[FoundationValue::Int(1), FoundationValue::Object(reason)]).unwrap().as_object().unwrap();
        assert_ne!(token, token2);
        rt.send_message(cls, "endActivity:", info, &[FoundationValue::Object(token)]).unwrap();
        rt.send_message(cls, "endActivity:", info, &[FoundationValue::Object(token2)]).unwrap();
        // Termination holds and the support flag round-trip.
        rt.send_message(cls, "disableSuddenTermination", info, &[]).unwrap();
        rt.send_message(cls, "enableSuddenTermination", info, &[]).unwrap();
        rt.send_message(cls, "disableAutomaticTermination:", info, &[FoundationValue::Object(reason)]).unwrap();
        rt.send_message(cls, "enableAutomaticTermination:", info, &[FoundationValue::Object(reason)]).unwrap();
        assert_eq!(rt.send_message(cls, "automaticTerminationSupportEnabled", info, &[]).unwrap(), FoundationValue::Bool(false));
        rt.send_message(cls, "setAutomaticTerminationSupportEnabled:", info, &[FoundationValue::Bool(true)]).unwrap();
        assert_eq!(rt.send_message(cls, "automaticTerminationSupportEnabled", plain, &[]).unwrap(), FoundationValue::Bool(true));
        // Invalid input raises NSInvalidArgumentException.
        let domain_of = |e: FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain,
            other => format!("{other:?}"),
        };
        let empty = rt.nsstring("");
        let number = rt.nsnumber_int(3);
        for (selector, args) in [
            ("setProcessName:", vec![FoundationValue::Null]),
            ("setProcessName:", vec![FoundationValue::Object(empty)]),
            ("setProcessName:", vec![FoundationValue::Object(number)]),
            ("beginActivityWithOptions:reason:", vec![FoundationValue::Int(1), FoundationValue::Null]),
            ("beginActivityWithOptions:reason:", vec![FoundationValue::Int(1), FoundationValue::Object(empty)]),
            ("endActivity:", vec![FoundationValue::Null]),
            ("endActivity:", vec![FoundationValue::Object(reason)]),
            ("endActivity:", vec![FoundationValue::Object(token)]),
            ("performActivityWithOptions:reason:usingBlock:", vec![FoundationValue::Int(1), FoundationValue::Object(reason), FoundationValue::Int(0)]),
            ("performExpiringActivityWithReason:usingBlock:", vec![FoundationValue::Object(reason), FoundationValue::Int(0)]),
            ("disableAutomaticTermination:", vec![FoundationValue::Null]),
            ("enableAutomaticTermination:", vec![FoundationValue::Object(empty)]),
            ("isOperatingSystemAtLeastVersion:", vec![FoundationValue::Null]),
            ("isOperatingSystemAtLeastVersion:", vec![struct_bytes(-1, 0, 0)]),
        ] {
            let err = rt.send_message(cls, selector, info, &args).unwrap_err();
            assert_eq!(domain_of(err), "NSInvalidArgumentException", "{selector}");
        }
    }
    #[test]
    fn assertion_handler_current_and_failure() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSAssertionHandler";
        // currentHandler is stable and held in the current
        // thread's threadDictionary under the handler key.
        let current = rt.send_class_message(cls, "currentHandler", &[]).unwrap().as_object().unwrap();
        let again = rt.send_class_message(cls, "currentHandler", &[]).unwrap().as_object().unwrap();
        assert_eq!(current, again);
        let thread = rt.send_class_message("NSThread", "currentThread", &[]).unwrap().as_object().unwrap();
        let dict = rt.send_message("NSThread", "threadDictionary", thread, &[]).unwrap().as_object().unwrap();
        let key = rt.nsstring("NSAssertionHandler");
        let held = rt.send_message("NSDictionary", "objectForKey:", dict, &[FoundationValue::Object(key)]).unwrap();
        assert_eq!(held, FoundationValue::Object(current));
        // A guest-installed custom handler is returned as-is.
        let custom = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", custom, &[]).unwrap();
        assert_ne!(custom, current);
        rt.send_message("NSMutableDictionary", "setObject:forKey:", dict, &[FoundationValue::Object(custom), FoundationValue::Object(key)]).unwrap();
        assert_eq!(rt.send_class_message(cls, "currentHandler", &[]).unwrap(), FoundationValue::Object(custom));
        // Removing it makes the next call create a fresh one.
        rt.send_message("NSMutableDictionary", "removeObjectForKey:", dict, &[FoundationValue::Object(key)]).unwrap();
        let fresh = rt.send_class_message(cls, "currentHandler", &[]).unwrap().as_object().unwrap();
        assert_ne!(fresh, custom);
        assert_eq!(rt.send_class_message(cls, "currentHandler", &[]).unwrap(), FoundationValue::Object(fresh));
        // Identity equality/hash and description.
        assert_eq!(rt.send_message(cls, "isEqual:", fresh, &[FoundationValue::Object(fresh)]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:", fresh, &[FoundationValue::Object(custom)]).unwrap(), FoundationValue::Bool(false));
        assert_eq!(rt.send_message(cls, "hash", fresh, &[]).unwrap(), FoundationValue::Int(fresh.0 as i64));
        let desc = rt.send_message(cls, "description", fresh, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc).unwrap().contains("NSAssertionHandler"));
        // Method failure: composed reason, format expanded.
        let file = rt.nsstring("/tmp/Gate.m");
        let fmt = rt.nsstring("bad row %d for %@");
        let what = rt.nsstring("index");
        let object = rt.nsstring("receiver");
        match rt.send_message(cls, "handleFailureInMethod:object:file:lineNumber:description:", fresh, &[FoundationValue::String("runTapped:".to_string()), FoundationValue::Object(object), FoundationValue::Object(file), FoundationValue::Int(42), FoundationValue::Object(fmt), FoundationValue::Int(7), FoundationValue::Object(what)]) {
            Err(FoundationError::Cocoa { domain, description, .. }) => {
                assert_eq!(domain, "NSInternalInconsistencyException");
                assert_eq!(description, "*** Assertion failure in -[NSString runTapped:], /tmp/Gate.m:42: bad row 7 for index");
            }
            other => panic!("handleFailureInMethod must err, got {other:?}"),
        }
        // Function failure: literal description, no extras.
        let function = rt.nsstring("gateCheck");
        let plain = rt.nsstring("plain failure");
        match rt.send_message(cls, "handleFailureInFunction:file:lineNumber:description:", fresh, &[FoundationValue::Object(function), FoundationValue::Object(file), FoundationValue::Int(9), FoundationValue::Object(plain)]) {
            Err(FoundationError::Cocoa { domain, description, .. }) => {
                assert_eq!(domain, "NSInternalInconsistencyException");
                assert_eq!(description, "*** Assertion failure in gateCheck(), /tmp/Gate.m:9: plain failure");
            }
            other => panic!("handleFailureInFunction must err, got {other:?}"),
        }
        // Invalid input raises NSInvalidArgumentException.
        let domain_of = |e: FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain,
            other => format!("{other:?}"),
        };
        let number = rt.nsnumber_int(3);
        for args in [
            vec![FoundationValue::String(String::new()), FoundationValue::Object(object), FoundationValue::Object(file), FoundationValue::Int(1), FoundationValue::Object(plain)],
            vec![FoundationValue::String("run".to_string()), FoundationValue::Object(object), FoundationValue::Null, FoundationValue::Int(1), FoundationValue::Object(plain)],
            vec![FoundationValue::String("run".to_string()), FoundationValue::Object(object), FoundationValue::Object(file), FoundationValue::Int(-1), FoundationValue::Object(plain)],
            vec![FoundationValue::String("run".to_string()), FoundationValue::Object(object), FoundationValue::Object(file), FoundationValue::Int(1), FoundationValue::Null],
            vec![FoundationValue::String("run".to_string()), FoundationValue::Object(object), FoundationValue::Object(number), FoundationValue::Int(1), FoundationValue::Object(plain)],
        ] {
            let err = rt.send_message(cls, "handleFailureInMethod:object:file:lineNumber:description:", fresh, &args).unwrap_err();
            assert_eq!(domain_of(err), "NSInvalidArgumentException");
        }
        let err = rt.send_message(cls, "handleFailureInFunction:file:lineNumber:description:", fresh, &[FoundationValue::Null, FoundationValue::Object(file), FoundationValue::Int(1), FoundationValue::Object(plain)]).unwrap_err();
        assert_eq!(domain_of(err), "NSInvalidArgumentException");
    }
    #[test]
    fn exception_holds_real_values_and_raises() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSException";
        let key = rt.nsstring("index");
        let value = rt.nsnumber_int(7);
        let info = rt.nsdictionary(&[(key, value)]).unwrap();
        let name = rt.nsstring("NSRangeException");
        let reason = rt.nsstring("index 7 out of bounds");
        let exc = rt.send_class_message(cls, "exceptionWithName:reason:userInfo:", &[FoundationValue::Object(name), FoundationValue::Object(reason), FoundationValue::Object(info)]).unwrap().as_object().unwrap();
        let got_name = rt.send_message(cls, "name", exc, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(got_name).unwrap(), "NSRangeException");
        let got_reason = rt.send_message(cls, "reason", exc, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(got_reason).unwrap(), "index 7 out of bounds");
        assert_eq!(rt.send_message(cls, "userInfo", exc, &[]).unwrap(), FoundationValue::Object(info));
        // No guest stack is captured: empty, not fabricated.
        for sel in ["callStackReturnAddresses", "callStackSymbols"] {
            let stack = rt.send_message(cls, sel, exc, &[]).unwrap().as_object().unwrap();
            assert_eq!(rt.send_message("NSArray", "count", stack, &[]).unwrap(), FoundationValue::Int(0));
        }
        // Copy/equality/hash by held values.
        let copy = rt.send_message(cls, "copy", exc, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.send_message(cls, "isEqual:", exc, &[FoundationValue::Object(copy)]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "hash", exc, &[]).unwrap(), rt.send_message(cls, "hash", copy, &[]).unwrap());
        let desc = rt.send_message(cls, "description", exc, &[]).unwrap().as_object().unwrap();
        assert!(rt.string_value(desc).unwrap().contains("NSRangeException"));
        // raise: Cocoa error named by the exception.
        match rt.send_message(cls, "raise", exc, &[]) {
            Err(FoundationError::Cocoa { domain, description, .. }) => {
                assert_eq!(domain, "NSRangeException");
                assert_eq!(description, "index 7 out of bounds");
            }
            other => panic!("raise must err, got {other:?}"),
        }
        // Class raise:format: expands expanded values.
        let fmt = rt.nsstring("bad index %d for %@");
        let what = rt.nsstring("row");
        match rt.send_class_message(cls, "raise:format:", &[FoundationValue::Object(name), FoundationValue::Object(fmt), FoundationValue::Int(3), FoundationValue::Object(what)]) {
            Err(FoundationError::Cocoa { domain, description, .. }) => {
                assert_eq!(domain, "NSRangeException");
                assert_eq!(description, "bad index 3 for row");
            }
            other => panic!("raise:format: must err, got {other:?}"),
        }
        // Plain init: empty name, nil reason and userInfo.
        let plain = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", plain, &[]).unwrap();
        let plain_name = rt.send_message(cls, "name", plain, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(plain_name).unwrap(), "");
        assert_eq!(rt.send_message(cls, "reason", plain, &[]).unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "userInfo", plain, &[]).unwrap(), FoundationValue::Null);
        assert_eq!(rt.send_message(cls, "isEqual:", plain, &[FoundationValue::Object(exc)]).unwrap(), FoundationValue::Bool(false));
        // initWithName: on a plain instance holds values.
        rt.send_message(cls, "initWithName:reason:userInfo:", plain, &[FoundationValue::Object(name), FoundationValue::Null, FoundationValue::Null]).unwrap();
        assert_eq!(rt.send_message(cls, "reason", plain, &[]).unwrap(), FoundationValue::Null);
        // Invalid input raises NSInvalidArgumentException.
        let domain_of = |e: FoundationError| match e {
            FoundationError::Cocoa { domain, .. } => domain,
            other => format!("{other:?}"),
        };
        for args in [
            vec![FoundationValue::Null, FoundationValue::Null, FoundationValue::Null],
            vec![FoundationValue::Object(rt.nsstring("")), FoundationValue::Null, FoundationValue::Null],
            vec![FoundationValue::Object(value), FoundationValue::Null, FoundationValue::Null],
            vec![FoundationValue::Object(name), FoundationValue::Object(value), FoundationValue::Null],
            vec![FoundationValue::Object(name), FoundationValue::Null, FoundationValue::Object(value)],
        ] {
            let err = rt.send_class_message(cls, "exceptionWithName:reason:userInfo:", &args).unwrap_err();
            assert_eq!(domain_of(err), "NSInvalidArgumentException");
        }
        assert!(rt.send_message(cls, "initWithCoder:", plain, &[FoundationValue::Null]).is_err());
        assert!(rt.send_class_message(cls, "raise:format:", &[FoundationValue::Null, FoundationValue::Object(fmt)]).is_err());
    }
    #[test]
    fn decimal_number_handler_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSDecimalNumberHandler";
        let factory = "decimalNumberHandlerWithRoundingMode:scale:raiseOnExactness:raiseOnOverflow:raiseOnUnderflow:raiseOnDivideByZero:";
        let init = "initWithRoundingMode:scale:raiseOnExactness:raiseOnOverflow:raiseOnUnderflow:raiseOnDivideByZero:";
        // Default and plain init: plain, NSDecimalNoScale.
        let stock = rt.send_class_message(cls, "defaultDecimalNumberHandler", &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.send_message(cls, "roundingMode", stock, &[]).unwrap(), FoundationValue::Int(0));
        assert_eq!(rt.send_message(cls, "scale", stock, &[]).unwrap(), FoundationValue::Int(32767));
        let plain = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", plain, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "isEqual:", plain, &[FoundationValue::Object(stock)]).unwrap(), FoundationValue::Bool(true));
        // Bankers scale 0 rounds 2.5 to 2 through real
        // NSDecimalNumber arithmetic.
        let bankers = rt.send_class_message(cls, factory, &[FoundationValue::Int(3), FoundationValue::Int(0), FoundationValue::Bool(false), FoundationValue::Bool(true), FoundationValue::Bool(true), FoundationValue::Bool(true)]).unwrap().as_object().unwrap();
        assert_eq!(rt.send_message(cls, "roundingMode", bankers, &[]).unwrap(), FoundationValue::Int(3));
        assert_eq!(rt.send_message(cls, "scale", bankers, &[]).unwrap(), FoundationValue::Int(0));
        let text = rt.nsstring("2.5");
        let num = rt.send_class_message("NSDecimalNumber", "decimalNumberWithString:", &[FoundationValue::Object(text)]).unwrap().as_object().unwrap();
        let rounded = rt.send_message("NSDecimalNumber", "decimalNumberByRoundingAccordingToBehavior:", num, &[FoundationValue::Object(bankers)]).unwrap().as_object().unwrap();
        let rendered = rt.send_message("NSDecimalNumber", "stringValue", rounded, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(rendered).unwrap(), "2");
        // Copy/equality/hash by held values, flags included.
        let copy = rt.send_message(cls, "copy", bankers, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.send_message(cls, "isEqual:", bankers, &[FoundationValue::Object(copy)]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "hash", bankers, &[]).unwrap(), rt.send_message(cls, "hash", copy, &[]).unwrap());
        assert_eq!(rt.send_message(cls, "isEqual:", bankers, &[FoundationValue::Object(stock)]).unwrap(), FoundationValue::Bool(false));
        // exceptionDuringOperation: honours raise flags.
        let lax = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, init, lax, &[FoundationValue::Int(0), FoundationValue::Int(2), FoundationValue::Bool(false), FoundationValue::Bool(false), FoundationValue::Bool(false), FoundationValue::Bool(false)]).unwrap();
        let exc = "exceptionDuringOperation:error:leftOperand:rightOperand:";
        let answered = rt.send_message(cls, exc, lax, &[FoundationValue::Null, FoundationValue::Int(4), FoundationValue::Object(num), FoundationValue::Object(num)]).unwrap();
        assert_eq!(answered.as_object(), Some(num));
        assert!(rt.send_message(cls, exc, stock, &[FoundationValue::Null, FoundationValue::Int(4), FoundationValue::Object(num), FoundationValue::Object(num)]).is_err());
        assert!(rt.send_message(cls, exc, lax, &[FoundationValue::Null, FoundationValue::Int(9), FoundationValue::Object(num), FoundationValue::Object(num)]).is_err());
        // Unknown mode and out-of-range scale raise.
        assert!(rt.send_class_message(cls, factory, &[FoundationValue::Int(4), FoundationValue::Int(0), FoundationValue::Bool(false), FoundationValue::Bool(true), FoundationValue::Bool(true), FoundationValue::Bool(true)]).is_err());
        assert!(rt.send_class_message(cls, factory, &[FoundationValue::Int(0), FoundationValue::Int(40000), FoundationValue::Bool(false), FoundationValue::Bool(true), FoundationValue::Bool(true), FoundationValue::Bool(true)]).is_err());
    }
    #[test]
    fn markdown_source_position_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let cls = "NSAttributedStringMarkdownSourcePosition";
        let pos = rt.alloc_default(cls).unwrap();
        let v = rt.send_message(cls, "initWithStartLine:startColumn:endLine:endColumn:", pos, &[FoundationValue::Int(2), FoundationValue::Int(1), FoundationValue::Int(3), FoundationValue::Int(1)]).unwrap();
        assert_eq!(v.as_object(), Some(pos));
        assert_eq!(rt.send_message(cls, "startLine", pos, &[]).unwrap(), FoundationValue::Int(2));
        assert_eq!(rt.send_message(cls, "startColumn", pos, &[]).unwrap(), FoundationValue::Int(1));
        assert_eq!(rt.send_message(cls, "endLine", pos, &[]).unwrap(), FoundationValue::Int(3));
        assert_eq!(rt.send_message(cls, "endColumn", pos, &[]).unwrap(), FoundationValue::Int(1));
        // "ab\ncdef\ngh": line 2 col 1 to line 3 col 1
        // is offset 3 length 5 ("cdef\n").
        let text = rt.nsstring("ab\ncdef\ngh");
        assert_eq!(rt.send_message(cls, "rangeInString:", pos, &[FoundationValue::Object(text)]).unwrap(), FoundationValue::Range { location: 3, length: 5 });
        // Same-line span and copy/equality by values.
        let one = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "initWithStartLine:startColumn:endLine:endColumn:", one, &[FoundationValue::Int(1), FoundationValue::Int(2), FoundationValue::Int(1), FoundationValue::Int(3)]).unwrap();
        assert_eq!(rt.send_message(cls, "rangeInString:", one, &[FoundationValue::Object(text)]).unwrap(), FoundationValue::Range { location: 1, length: 1 });
        let copy = rt.send_message(cls, "copy", pos, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.send_message(cls, "isEqual:", pos, &[FoundationValue::Object(copy)]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message(cls, "isEqual:", pos, &[FoundationValue::Object(one)]).unwrap(), FoundationValue::Bool(false));
        // Outside the string: NSNotFound, zero length.
        let far = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "initWithStartLine:startColumn:endLine:endColumn:", far, &[FoundationValue::Int(9), FoundationValue::Int(1), FoundationValue::Int(9), FoundationValue::Int(2)]).unwrap();
        assert_eq!(rt.send_message(cls, "rangeInString:", far, &[FoundationValue::Object(text)]).unwrap(), FoundationValue::Range { location: i64::MAX as u64, length: 0 });
        // Plain init is zeroes, outside any string.
        let plain = rt.alloc_default(cls).unwrap();
        rt.send_message(cls, "init", plain, &[]).unwrap();
        assert_eq!(rt.send_message(cls, "startLine", plain, &[]).unwrap(), FoundationValue::Int(0));
        assert_eq!(rt.send_message(cls, "rangeInString:", plain, &[FoundationValue::Object(text)]).unwrap(), FoundationValue::Range { location: i64::MAX as u64, length: 0 });
        // Invalid input raises.
        assert!(rt.send_message(cls, "initWithStartLine:startColumn:endLine:endColumn:", pos, &[FoundationValue::Int(-1), FoundationValue::Int(1), FoundationValue::Int(1), FoundationValue::Int(1)]).is_err());
        assert!(rt.send_message(cls, "initWithStartLine:startColumn:endLine:endColumn:", pos, &[FoundationValue::Int(2), FoundationValue::Int(1), FoundationValue::Int(1), FoundationValue::Int(1)]).is_err());
        assert!(rt.send_message(cls, "rangeInString:", pos, &[FoundationValue::Null]).is_err());
        let not_string = rt.alloc_default("NSDate").unwrap();
        assert!(rt.send_message(cls, "rangeInString:", pos, &[FoundationValue::Object(not_string)]).is_err());
    }
    #[test]
    fn background_activity_scheduler_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let sched = rt.alloc_default("NSBackgroundActivityScheduler").unwrap();
        let ident = rt.nsstring("com.example.gate.activity");
        let v = rt.send_message("NSBackgroundActivityScheduler", "initWithIdentifier:", sched, &[FoundationValue::Object(ident)]).unwrap();
        assert_eq!(v.as_object(), Some(sched));
        let got = rt.send_message("NSBackgroundActivityScheduler", "identifier", sched, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.string_value(got).as_deref(), Some("com.example.gate.activity"));
        // Defaults: no repeat, zero interval/tolerance,
        // background QoS (9), nothing pending to defer.
        assert_eq!(rt.send_message("NSBackgroundActivityScheduler", "repeats", sched, &[]).unwrap(), FoundationValue::Bool(false));
        assert_eq!(rt.send_message("NSBackgroundActivityScheduler", "interval", sched, &[]).unwrap(), FoundationValue::Double(0.0));
        assert_eq!(rt.send_message("NSBackgroundActivityScheduler", "tolerance", sched, &[]).unwrap(), FoundationValue::Double(0.0));
        assert_eq!(rt.send_message("NSBackgroundActivityScheduler", "qualityOfService", sched, &[]).unwrap(), FoundationValue::Int(9));
        assert_eq!(rt.send_message("NSBackgroundActivityScheduler", "shouldDefer", sched, &[]).unwrap(), FoundationValue::Bool(false));
        assert_eq!(rt.send_message("NSBackgroundActivityScheduler", "finished", sched, &[]).unwrap(), FoundationValue::Int(0));
        assert_eq!(rt.send_message("NSBackgroundActivityScheduler", "deferred", sched, &[]).unwrap(), FoundationValue::Int(1));
        // Round-trip setters.
        rt.send_message("NSBackgroundActivityScheduler", "setRepeats:", sched, &[FoundationValue::Bool(true)]).unwrap();
        rt.send_message("NSBackgroundActivityScheduler", "setInterval:", sched, &[FoundationValue::Double(3600.0)]).unwrap();
        rt.send_message("NSBackgroundActivityScheduler", "setTolerance:", sched, &[FoundationValue::Double(600.0)]).unwrap();
        rt.send_message("NSBackgroundActivityScheduler", "setQualityOfService:", sched, &[FoundationValue::Int(17)]).unwrap();
        assert_eq!(rt.send_message("NSBackgroundActivityScheduler", "repeats", sched, &[]).unwrap(), FoundationValue::Bool(true));
        assert_eq!(rt.send_message("NSBackgroundActivityScheduler", "interval", sched, &[]).unwrap(), FoundationValue::Double(3600.0));
        assert_eq!(rt.send_message("NSBackgroundActivityScheduler", "tolerance", sched, &[]).unwrap(), FoundationValue::Double(600.0));
        assert_eq!(rt.send_message("NSBackgroundActivityScheduler", "qualityOfService", sched, &[]).unwrap(), FoundationValue::Int(17));
        // Invalid values raise.
        assert!(rt.send_message("NSBackgroundActivityScheduler", "setInterval:", sched, &[FoundationValue::Double(-1.0)]).is_err());
        assert!(rt.send_message("NSBackgroundActivityScheduler", "setTolerance:", sched, &[FoundationValue::Double(f64::NAN)]).is_err());
        assert!(rt.send_message("NSBackgroundActivityScheduler", "setQualityOfService:", sched, &[FoundationValue::Int(42)]).is_err());
        assert!(rt.send_message("NSBackgroundActivityScheduler", "initWithIdentifier:", sched, &[FoundationValue::Null]).is_err());
        let empty = rt.nsstring("");
        assert!(rt.send_message("NSBackgroundActivityScheduler", "initWithIdentifier:", sched, &[FoundationValue::Object(empty)]).is_err());
        // Schedule records the block; no daemon grants it,
        // so it is never invoked and shouldDefer is true
        // while pending. Invalidate drops it.
        rt.send_message("NSBackgroundActivityScheduler", "scheduleWithBlock:", sched, &[FoundationValue::GuestAddr(0x1234)]).unwrap();
        assert!(rt.take_pending_blocks().is_empty());
        assert_eq!(rt.send_message("NSBackgroundActivityScheduler", "shouldDefer", sched, &[]).unwrap(), FoundationValue::Bool(true));
        assert!(rt.send_message("NSBackgroundActivityScheduler", "schedule:", sched, &[FoundationValue::GuestAddr(0)]).is_err());
        rt.send_message("NSBackgroundActivityScheduler", "invalidate", sched, &[]).unwrap();
        assert_eq!(rt.send_message("NSBackgroundActivityScheduler", "shouldDefer", sched, &[]).unwrap(), FoundationValue::Bool(false));
        rt.send_message("NSBackgroundActivityScheduler", "invalidate", sched, &[]).unwrap();
        // Plain init has no identifier and cannot schedule.
        let plain = rt.alloc_default("NSBackgroundActivityScheduler").unwrap();
        rt.send_message("NSBackgroundActivityScheduler", "init", plain, &[]).unwrap();
        assert!(matches!(rt.send_message("NSBackgroundActivityScheduler", "identifier", plain, &[]).unwrap(), FoundationValue::Null));
        assert!(rt.send_message("NSBackgroundActivityScheduler", "schedule:", plain, &[FoundationValue::GuestAddr(0x1234)]).is_err());
    }
    #[test]
    fn extension_item_holds_real_values() {
        let mut rt = FoundationRuntime::new();
        let item = rt.alloc_default("NSExtensionItem").unwrap();
        let v = rt.send_message("NSExtensionItem", "init", item, &[]).unwrap();
        assert_eq!(v.as_object(), Some(item));
        for sel in ["attributedTitle", "attributedContentText", "attachments", "userInfo"] {
            assert!(matches!(rt.send_message("NSExtensionItem", sel, item, &[]).unwrap(), FoundationValue::Null), "{sel}");
        }
        assert_eq!(rt.send_class_message("NSExtensionItem", "supportsSecureCoding", &[]).unwrap(), FoundationValue::Bool(true));
        let title_text = rt.nsstring("Gate Title");
        let title = rt.send_class_message("NSAttributedString", "attributedStringWithString:", &[FoundationValue::Object(title_text)]).unwrap().as_object().unwrap();
        rt.send_message("NSExtensionItem", "setAttributedTitle:", item, &[FoundationValue::Object(title)]).unwrap();
        assert_eq!(rt.send_message("NSExtensionItem", "attributedTitle", item, &[]).unwrap().as_object(), Some(title));
        // Plain string is not an attributed string.
        assert!(rt.send_message("NSExtensionItem", "setAttributedContentText:", item, &[FoundationValue::Object(title_text)]).is_err());
        let provider = rt.alloc_default("NSItemProvider").unwrap();
        let attachments = rt.alloc(FoundationObject::Array(vec![provider]));
        rt.send_message("NSExtensionItem", "setAttachments:", item, &[FoundationValue::Object(attachments)]).unwrap();
        assert_eq!(rt.send_message("NSExtensionItem", "attachments", item, &[]).unwrap().as_object(), Some(attachments));
        let bad_attachments = rt.alloc(FoundationObject::Array(vec![title_text]));
        assert!(rt.send_message("NSExtensionItem", "setAttachments:", item, &[FoundationValue::Object(bad_attachments)]).is_err());
        let key = rt.nsstring("source");
        let val = rt.nsstring("gate");
        let info = rt.nsdictionary(&[(key, val)]).unwrap();
        rt.send_message("NSExtensionItem", "setUserInfo:", item, &[FoundationValue::Object(info)]).unwrap();
        assert_eq!(rt.send_message("NSExtensionItem", "userInfo", item, &[]).unwrap().as_object(), Some(info));
        assert!(rt.send_message("NSExtensionItem", "setUserInfo:", item, &[FoundationValue::Object(attachments)]).is_err());
        // Copy carries the held values; nil clears.
        let copy = rt.send_message("NSExtensionItem", "copy", item, &[]).unwrap().as_object().unwrap();
        assert_eq!(rt.send_message("NSExtensionItem", "isEqual:", item, &[FoundationValue::Object(copy)]).unwrap(), FoundationValue::Bool(true));
        rt.send_message("NSExtensionItem", "setAttributedTitle:", item, &[FoundationValue::Null]).unwrap();
        assert!(matches!(rt.send_message("NSExtensionItem", "attributedTitle", item, &[]).unwrap(), FoundationValue::Null));
        // Coder must be a real NSCoder.
        assert!(rt.send_message("NSExtensionItem", "initWithCoder:", item, &[FoundationValue::Null]).is_err());
        assert!(rt.send_message("NSExtensionItem", "initWithCoder:", item, &[FoundationValue::Object(title_text)]).is_err());
    }
    #[test]
    fn notification_queue_posts_coalesces_and_dequeues() {
        let mut rt = FoundationRuntime::new();
        let center = rt
            .send_class_message("NSNotificationCenter", "defaultCenter", &[])
            .unwrap()
            .as_object()
            .unwrap();
        let queue = rt
            .send_class_message("NSNotificationQueue", "defaultQueue", &[])
            .unwrap()
            .as_object()
            .unwrap();
        let queue2 = rt
            .send_class_message("NSNotificationQueue", "defaultQueue", &[])
            .unwrap()
            .as_object()
            .unwrap();
        assert_eq!(queue, queue2);
        // Block observer on the default center; deliveries
        // land in pending_notifications.
        let any = rt.nsstring("GateQueueNote");
        rt.send_message(
            "NSNotificationCenter",
            "addObserverForName:object:queue:usingBlock:",
            center,
            &[
                FoundationValue::Object(any),
                FoundationValue::Null,
                FoundationValue::Null,
                FoundationValue::GuestAddr(4242),
            ],
        )
        .unwrap();
        let note = |rt: &mut FoundationRuntime, name: &str| {
            let n = rt.nsstring(name);
            rt.send_class_message(
                "NSNotification",
                "notificationWithName:object:",
                &[FoundationValue::Object(n), FoundationValue::Null],
            )
            .unwrap()
            .as_object()
            .unwrap()
        };
        // ASAP waits for the run-loop pass; coalescing on
        // name+sender (two-arg form) keeps only the last.
        let first = note(&mut rt, "GateQueueNote");
        let second = note(&mut rt, "GateQueueNote");
        for n in [first, second] {
            rt.send_message(
                "NSNotificationQueue",
                "enqueueNotification:postingStyle:",
                queue,
                &[FoundationValue::Object(n), FoundationValue::Int(2)],
            )
            .unwrap();
        }
        assert!(rt.take_pending_notifications().is_empty());
        assert!(rt.run_due_work(1.0e9, true));
        let pending = rt.take_pending_notifications();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].notification, second);
        // PostNow posts at once.
        let now = note(&mut rt, "GateQueueNote");
        rt.send_message(
            "NSNotificationQueue",
            "enqueueNotification:postingStyle:",
            queue,
            &[FoundationValue::Object(now), FoundationValue::Int(3)],
        )
        .unwrap();
        let pending = rt.take_pending_notifications();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].notification, now);
        // Dequeue by name drops the queued idle entry.
        let idle = note(&mut rt, "GateQueueNote");
        rt.send_message(
            "NSNotificationQueue",
            "enqueueNotification:postingStyle:coalesceMask:forModes:",
            queue,
            &[
                FoundationValue::Object(idle),
                FoundationValue::Int(1),
                FoundationValue::Int(0),
                FoundationValue::Null,
            ],
        )
        .unwrap();
        rt.send_message(
            "NSNotificationQueue",
            "dequeueNotificationsMatching:coalesceMask:",
            queue,
            &[FoundationValue::Object(idle), FoundationValue::Int(1)],
        )
        .unwrap();
        rt.run_due_work(1.0e9, true);
        assert!(rt.take_pending_notifications().is_empty());
        // A custom-mode entry waits for that mode.
        let custom = note(&mut rt, "GateQueueNote");
        let mode = rt.nsstring("GateQueueMode");
        let modes = rt.alloc(FoundationObject::Array(vec![mode]));
        rt.send_message(
            "NSNotificationQueue",
            "enqueueNotification:postingStyle:coalesceMask:forModes:",
            queue,
            &[
                FoundationValue::Object(custom),
                FoundationValue::Int(2),
                FoundationValue::Int(0),
                FoundationValue::Object(modes),
            ],
        )
        .unwrap();
        rt.run_due_work(1.0e9, true);
        assert!(rt.take_pending_notifications().is_empty());
        let run_loop = rt
            .send_class_message("NSRunLoop", "mainRunLoop", &[])
            .unwrap()
            .as_object()
            .unwrap();
        let mode = rt.nsstring("GateQueueMode");
        let date = rt.alloc(FoundationObject::Date(1.0e9));
        rt.send_message(
            "NSRunLoop",
            "runMode:beforeDate:",
            run_loop,
            &[FoundationValue::Object(mode), FoundationValue::Object(date)],
        )
        .unwrap();
        let pending = rt.take_pending_notifications();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].notification, custom);
        // Edges raise.
        assert!(rt
            .send_message(
                "NSNotificationQueue",
                "enqueueNotification:postingStyle:",
                queue,
                &[FoundationValue::Null, FoundationValue::Int(2)],
            )
            .is_err());
        assert!(rt
            .send_message(
                "NSNotificationQueue",
                "enqueueNotification:postingStyle:",
                queue,
                &[FoundationValue::Object(now), FoundationValue::Int(9)],
            )
            .is_err());
        let bare = rt.alloc_default("NSNotificationQueue").unwrap();
        assert!(rt
            .send_message(
                "NSNotificationQueue",
                "initWithNotificationCenter:",
                bare,
                &[FoundationValue::Null],
            )
            .is_err());
    }
}
