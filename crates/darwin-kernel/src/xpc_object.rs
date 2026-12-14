//! Typed XPC object model core.
//!
//! `xpc.rs` routes named messages with opaque payloads; this
//! module is the object layer real XPC messages are made of:
//! typed values (null, bool, numbers, date, data, string,
//! UUID, fd, shmem, endpoint, array, dictionary, connection)
//! under one uniform retain/release lifecycle, with type
//! tokens, type-checked accessors, reply dictionaries that
//! only a dictionary can create, error dictionaries, and
//! measure-then-fill pack accounting. Semantics follow the
//! oracle note `docs/reference/freebsd-libxpc.md`; no code
//! was copied from any libxpc implementation.
//!
//! Limits, stated plainly: this is a core, not a guest C
//! surface — nothing here is wired to guest dispatch yet.
//! The pack encoding is ours and deterministic; it is NOT
//! Apple's wire format and packed bytes do not exchange
//! with real XPC peers. fd/shmem/endpoint/connection values
//! are tokens (numbers and names), not live kernel objects:
//! storing an fd here does not dup it and packing one does
//! not pass it. Error dictionaries are fresh objects per
//! call, not the shared globals real libxpc compares by
//! pointer; compare `error_kind()` instead.
//!
//! Ownership: creation starts at refcount 1. `retain`
//! returns another handle to the same object at +1;
//! `release` drops one count, and at zero the object is
//! dead — every later operation through any handle is a
//! typed `Released` refusal, never a panic. There is no
//! `Clone`: handles multiply only through `retain`, so the
//! count is always the truth. Containers retain what is
//! stored in them and release it on removal/replacement;
//! getters return a retained handle the caller releases
//! (real `xpc_dictionary_get_value` borrows; retaining is
//! the safe core semantic and is documented here rather
//! than mimicking the borrow).

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

/// The type of an XPC object. One variant per real
/// `xpc_type_t` kind this core models.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XpcType {
    Null,
    Bool,
    Int64,
    UInt64,
    Double,
    Date,
    Data,
    String,
    Uuid,
    Fd,
    Shmem,
    Endpoint,
    Array,
    Dictionary,
    Connection,
}

impl XpcType {
    /// Short name, as in `xpc_type_get_name` style output.
    pub fn name(self) -> &'static str {
        match self {
            XpcType::Null => "null",
            XpcType::Bool => "bool",
            XpcType::Int64 => "int64",
            XpcType::UInt64 => "uint64",
            XpcType::Double => "double",
            XpcType::Date => "date",
            XpcType::Data => "data",
            XpcType::String => "string",
            XpcType::Uuid => "uuid",
            XpcType::Fd => "fd",
            XpcType::Shmem => "shmem",
            XpcType::Endpoint => "endpoint",
            XpcType::Array => "array",
            XpcType::Dictionary => "dictionary",
            XpcType::Connection => "connection",
        }
    }

    /// Tag byte in our pack encoding. Ours, not Apple's.
    fn tag(self) -> u8 {
        match self {
            XpcType::Null => 0,
            XpcType::Bool => 1,
            XpcType::Int64 => 2,
            XpcType::UInt64 => 3,
            XpcType::Double => 4,
            XpcType::Date => 5,
            XpcType::Data => 6,
            XpcType::String => 7,
            XpcType::Uuid => 8,
            XpcType::Fd => 9,
            XpcType::Shmem => 10,
            XpcType::Endpoint => 11,
            XpcType::Array => 12,
            XpcType::Dictionary => 13,
            XpcType::Connection => 14,
        }
    }
}

/// A type token: identity is the point. Every object of a
/// type reports the same `&'static` token from `get_type`,
/// so tokens compare by pointer, like `xpc_type_t`.
#[derive(Debug)]
pub struct XpcTypeToken {
    kind: XpcType,
}

impl XpcTypeToken {
    pub fn kind(&self) -> XpcType {
        self.kind
    }

    pub fn name(&self) -> &'static str {
        self.kind.name()
    }
}

macro_rules! type_tokens {
    ($($konst:ident => $kind:expr),+ $(,)?) => {
        $(pub static $konst: XpcTypeToken = XpcTypeToken { kind: $kind };)+
    };
}

type_tokens! {
    XPC_TYPE_NULL => XpcType::Null,
    XPC_TYPE_BOOL => XpcType::Bool,
    XPC_TYPE_INT64 => XpcType::Int64,
    XPC_TYPE_UINT64 => XpcType::UInt64,
    XPC_TYPE_DOUBLE => XpcType::Double,
    XPC_TYPE_DATE => XpcType::Date,
    XPC_TYPE_DATA => XpcType::Data,
    XPC_TYPE_STRING => XpcType::String,
    XPC_TYPE_UUID => XpcType::Uuid,
    XPC_TYPE_FD => XpcType::Fd,
    XPC_TYPE_SHMEM => XpcType::Shmem,
    XPC_TYPE_ENDPOINT => XpcType::Endpoint,
    XPC_TYPE_ARRAY => XpcType::Array,
    XPC_TYPE_DICTIONARY => XpcType::Dictionary,
    XPC_TYPE_CONNECTION => XpcType::Connection,
}

fn token_for(kind: XpcType) -> &'static XpcTypeToken {
    match kind {
        XpcType::Null => &XPC_TYPE_NULL,
        XpcType::Bool => &XPC_TYPE_BOOL,
        XpcType::Int64 => &XPC_TYPE_INT64,
        XpcType::UInt64 => &XPC_TYPE_UINT64,
        XpcType::Double => &XPC_TYPE_DOUBLE,
        XpcType::Date => &XPC_TYPE_DATE,
        XpcType::Data => &XPC_TYPE_DATA,
        XpcType::String => &XPC_TYPE_STRING,
        XpcType::Uuid => &XPC_TYPE_UUID,
        XpcType::Fd => &XPC_TYPE_FD,
        XpcType::Shmem => &XPC_TYPE_SHMEM,
        XpcType::Endpoint => &XPC_TYPE_ENDPOINT,
        XpcType::Array => &XPC_TYPE_ARRAY,
        XpcType::Dictionary => &XPC_TYPE_DICTIONARY,
        XpcType::Connection => &XPC_TYPE_CONNECTION,
    }
}

/// Which error an error dictionary carries: the three
/// `XPC_ERROR_*` globals, as a kind instead of a pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XpcErrorKind {
    ConnectionInterrupted,
    ConnectionInvalid,
    TerminationImminent,
}

impl XpcErrorKind {
    pub fn description(self) -> &'static str {
        match self {
            XpcErrorKind::ConnectionInterrupted => "Connection interrupted",
            XpcErrorKind::ConnectionInvalid => "Connection invalid",
            XpcErrorKind::TerminationImminent => "Termination imminent",
        }
    }
}

/// Dictionary key carrying an error dictionary's human
/// description, as in real libxpc.
pub const XPC_ERROR_KEY_DESCRIPTION: &str = "XPCErrorDescription";

/// Typed refusals from the object core. Wrong type, dead
/// object, and short pack buffer are answers, not panics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum XpcObjectError {
    /// Refcount reached zero; the object is dead.
    Released,
    /// Accessor or operation applied to the wrong type.
    WrongType { expected: XpcType, actual: XpcType },
    /// `create_reply` on a non-dictionary.
    NotDictionary(XpcType),
    /// Pack buffer smaller than the measured size.
    BufferTooSmall { needed: usize, provided: usize },
    /// Container nesting past the pack depth limit (a
    /// self-referential container reaches this, not a
    /// stack overflow).
    TooDeep,
    /// Encoded size overflowed.
    TooLarge,
}

impl fmt::Display for XpcObjectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Released => write!(f, "xpc object used after release"),
            Self::WrongType { expected, actual } => write!(
                f,
                "xpc object is {}, not {}",
                actual.name(),
                expected.name()
            ),
            Self::NotDictionary(actual) => {
                write!(f, "xpc reply needs a dictionary, got {}", actual.name())
            }
            Self::BufferTooSmall { needed, provided } => {
                write!(f, "xpc pack needs {needed} bytes, buffer has {provided}")
            }
            Self::TooDeep => write!(f, "xpc object nested too deep to pack"),
            Self::TooLarge => write!(f, "xpc object too large to pack"),
        }
    }
}

impl std::error::Error for XpcObjectError {}

pub type XpcObjectResult<T> = Result<T, XpcObjectError>;

enum XpcValue {
    Null,
    Bool(bool),
    Int64(i64),
    UInt64(u64),
    Double(f64),
    /// Nanoseconds since the Unix epoch, as in
    /// `xpc_date_create`.
    Date(i64),
    Data(Vec<u8>),
    String(String),
    Uuid([u8; 16]),
    /// Token only: a guest fd number, not a dup'd host fd.
    Fd(i32),
    /// Token only: shared-memory id and byte size.
    Shmem {
        id: u64,
        size: u64,
    },
    /// Token only: a Mach port number naming an endpoint.
    Endpoint(u32),
    Array(Vec<XpcObject>),
    /// Insertion-ordered; setting an existing key replaces
    /// in place, so pack output is deterministic.
    Dictionary(Vec<(String, XpcObject)>),
    /// Token only: the service name a connection targets.
    Connection(String),
}

impl XpcValue {
    fn kind(&self) -> XpcType {
        match self {
            XpcValue::Null => XpcType::Null,
            XpcValue::Bool(_) => XpcType::Bool,
            XpcValue::Int64(_) => XpcType::Int64,
            XpcValue::UInt64(_) => XpcType::UInt64,
            XpcValue::Double(_) => XpcType::Double,
            XpcValue::Date(_) => XpcType::Date,
            XpcValue::Data(_) => XpcType::Data,
            XpcValue::String(_) => XpcType::String,
            XpcValue::Uuid(_) => XpcType::Uuid,
            XpcValue::Fd(_) => XpcType::Fd,
            XpcValue::Shmem { .. } => XpcType::Shmem,
            XpcValue::Endpoint(_) => XpcType::Endpoint,
            XpcValue::Array(_) => XpcType::Array,
            XpcValue::Dictionary(_) => XpcType::Dictionary,
            XpcValue::Connection(_) => XpcType::Connection,
        }
    }
}

struct XpcInner {
    value: XpcValue,
    refcount: u32,
    /// Set when this dictionary was made by `create_reply`.
    is_reply: bool,
    /// Set when this dictionary is an error dictionary.
    error_kind: Option<XpcErrorKind>,
}

/// One handle to an XPC object. Handles multiply only
/// through `retain`; see the module docs for ownership.
pub struct XpcObject {
    inner: Rc<RefCell<XpcInner>>,
}

impl fmt::Debug for XpcObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let inner = self.inner.borrow();
        write!(
            f,
            "XpcObject({}, refcount {})",
            inner.value.kind().name(),
            inner.refcount
        )
    }
}

impl XpcObject {
    fn from_value(value: XpcValue) -> Self {
        Self {
            inner: Rc::new(RefCell::new(XpcInner {
                value,
                refcount: 1,
                is_reply: false,
                error_kind: None,
            })),
        }
    }

    /// Another handle to the same inner without touching
    /// the refcount. Internal snapshot use only (pack and
    /// getters), where the caller retains properly once no
    /// borrow is held; never exposed, so the count stays
    /// the truth outside this module.
    fn handle_clone(&self) -> Self {
        Self {
            inner: Rc::clone(&self.inner),
        }
    }

    pub fn null() -> Self {
        Self::from_value(XpcValue::Null)
    }

    pub fn bool(value: bool) -> Self {
        Self::from_value(XpcValue::Bool(value))
    }

    pub fn int64(value: i64) -> Self {
        Self::from_value(XpcValue::Int64(value))
    }

    pub fn uint64(value: u64) -> Self {
        Self::from_value(XpcValue::UInt64(value))
    }

    pub fn double(value: f64) -> Self {
        Self::from_value(XpcValue::Double(value))
    }

    /// Nanoseconds since the Unix epoch.
    pub fn date(nanoseconds_since_epoch: i64) -> Self {
        Self::from_value(XpcValue::Date(nanoseconds_since_epoch))
    }

    pub fn data(bytes: Vec<u8>) -> Self {
        Self::from_value(XpcValue::Data(bytes))
    }

    pub fn string(value: impl Into<String>) -> Self {
        Self::from_value(XpcValue::String(value.into()))
    }

    pub fn uuid(bytes: [u8; 16]) -> Self {
        Self::from_value(XpcValue::Uuid(bytes))
    }

    /// An fd object carrying a guest fd number. Token only:
    /// nothing is dup'd, nothing is passed.
    pub fn fd(fd: i32) -> Self {
        Self::from_value(XpcValue::Fd(fd))
    }

    /// A shmem object naming a region by id and size.
    /// Token only: no region is mapped.
    pub fn shmem(id: u64, size: u64) -> Self {
        Self::from_value(XpcValue::Shmem { id, size })
    }

    /// An endpoint object naming a Mach port. Token only.
    pub fn endpoint(port: u32) -> Self {
        Self::from_value(XpcValue::Endpoint(port))
    }

    pub fn array() -> Self {
        Self::from_value(XpcValue::Array(Vec::new()))
    }

    pub fn dictionary() -> Self {
        Self::from_value(XpcValue::Dictionary(Vec::new()))
    }

    /// A connection object naming its service. Token only:
    /// sending still goes through `xpc::XpcConnection`.
    pub fn connection(service: impl Into<String>) -> Self {
        Self::from_value(XpcValue::Connection(service.into()))
    }

    /// An error dictionary: a dictionary carrying the
    /// description under `XPC_ERROR_KEY_DESCRIPTION` and
    /// its kind for `error_kind()` comparison.
    pub fn error_dictionary(kind: XpcErrorKind) -> Self {
        let object = Self::dictionary();
        {
            let mut inner = object.inner.borrow_mut();
            inner.error_kind = Some(kind);
        }
        let description = Self::string(kind.description());
        object
            .dict_set(XPC_ERROR_KEY_DESCRIPTION, &description)
            .expect("fresh dictionary accepts a value");
        let _ = description.release();
        object
    }

    fn live(&self) -> XpcObjectResult<std::cell::Ref<'_, XpcInner>> {
        let inner = self.inner.borrow();
        if inner.refcount == 0 {
            Err(XpcObjectError::Released)
        } else {
            Ok(inner)
        }
    }

    fn live_mut(&self) -> XpcObjectResult<std::cell::RefMut<'_, XpcInner>> {
        let inner = self.inner.borrow_mut();
        if inner.refcount == 0 {
            Err(XpcObjectError::Released)
        } else {
            Ok(inner)
        }
    }

    /// Current refcount. Inspection, not use: readable even
    /// at zero, so tests and teardown can observe death.
    pub fn refcount(&self) -> u32 {
        self.inner.borrow().refcount
    }

    pub fn is_released(&self) -> bool {
        self.refcount() == 0
    }

    /// +1: another handle to the same object. Refused once
    /// the object is dead — retain does not resurrect.
    pub fn retain(&self) -> XpcObjectResult<Self> {
        let mut inner = self.live_mut()?;
        inner.refcount = inner
            .refcount
            .checked_add(1)
            .ok_or(XpcObjectError::TooLarge)?;
        Ok(Self {
            inner: Rc::clone(&self.inner),
        })
    }

    /// -1, returning the remaining count. Releasing a dead
    /// object is a typed refusal, not a double free.
    pub fn release(&self) -> XpcObjectResult<u32> {
        let mut inner = self.live_mut()?;
        inner.refcount -= 1;
        Ok(inner.refcount)
    }

    /// The object's type token, identical by pointer for
    /// every object of the type.
    pub fn get_type(&self) -> XpcObjectResult<&'static XpcTypeToken> {
        Ok(token_for(self.live()?.value.kind()))
    }

    pub fn kind(&self) -> XpcObjectResult<XpcType> {
        Ok(self.live()?.value.kind())
    }

    fn wrong<T>(&self, expected: XpcType) -> XpcObjectResult<T> {
        Err(XpcObjectError::WrongType {
            expected,
            actual: self.live()?.value.kind(),
        })
    }

    pub fn as_bool(&self) -> XpcObjectResult<bool> {
        match &self.live()?.value {
            XpcValue::Bool(v) => Ok(*v),
            _ => self.wrong(XpcType::Bool),
        }
    }

    pub fn as_int64(&self) -> XpcObjectResult<i64> {
        match &self.live()?.value {
            XpcValue::Int64(v) => Ok(*v),
            _ => self.wrong(XpcType::Int64),
        }
    }

    pub fn as_uint64(&self) -> XpcObjectResult<u64> {
        match &self.live()?.value {
            XpcValue::UInt64(v) => Ok(*v),
            _ => self.wrong(XpcType::UInt64),
        }
    }

    pub fn as_double(&self) -> XpcObjectResult<f64> {
        match &self.live()?.value {
            XpcValue::Double(v) => Ok(*v),
            _ => self.wrong(XpcType::Double),
        }
    }

    /// Nanoseconds since the Unix epoch.
    pub fn as_date(&self) -> XpcObjectResult<i64> {
        match &self.live()?.value {
            XpcValue::Date(v) => Ok(*v),
            _ => self.wrong(XpcType::Date),
        }
    }

    pub fn as_data(&self) -> XpcObjectResult<Vec<u8>> {
        match &self.live()?.value {
            XpcValue::Data(v) => Ok(v.clone()),
            _ => self.wrong(XpcType::Data),
        }
    }

    pub fn as_string(&self) -> XpcObjectResult<String> {
        match &self.live()?.value {
            XpcValue::String(v) => Ok(v.clone()),
            _ => self.wrong(XpcType::String),
        }
    }

    pub fn as_uuid(&self) -> XpcObjectResult<[u8; 16]> {
        match &self.live()?.value {
            XpcValue::Uuid(v) => Ok(*v),
            _ => self.wrong(XpcType::Uuid),
        }
    }

    pub fn as_fd(&self) -> XpcObjectResult<i32> {
        match &self.live()?.value {
            XpcValue::Fd(v) => Ok(*v),
            _ => self.wrong(XpcType::Fd),
        }
    }

    /// (id, size) of a shmem token.
    pub fn as_shmem(&self) -> XpcObjectResult<(u64, u64)> {
        match &self.live()?.value {
            XpcValue::Shmem { id, size } => Ok((*id, *size)),
            _ => self.wrong(XpcType::Shmem),
        }
    }

    pub fn as_endpoint(&self) -> XpcObjectResult<u32> {
        match &self.live()?.value {
            XpcValue::Endpoint(v) => Ok(*v),
            _ => self.wrong(XpcType::Endpoint),
        }
    }

    /// Service name of a connection token.
    pub fn as_connection(&self) -> XpcObjectResult<String> {
        match &self.live()?.value {
            XpcValue::Connection(v) => Ok(v.clone()),
            _ => self.wrong(XpcType::Connection),
        }
    }

    /// Whether this dictionary came from `create_reply`.
    pub fn is_reply(&self) -> XpcObjectResult<bool> {
        Ok(self.live()?.is_reply)
    }

    /// The error kind, if this is an error dictionary.
    pub fn error_kind(&self) -> XpcObjectResult<Option<XpcErrorKind>> {
        Ok(self.live()?.error_kind)
    }

    /// Create a reply dictionary for this message. Only a
    /// dictionary can be replied to; anything else is a
    /// typed refusal, as in `xpc_dictionary_create_reply`.
    pub fn create_reply(&self) -> XpcObjectResult<Self> {
        let actual = self.kind()?;
        if actual != XpcType::Dictionary {
            return Err(XpcObjectError::NotDictionary(actual));
        }
        let reply = Self::dictionary();
        reply.inner.borrow_mut().is_reply = true;
        Ok(reply)
    }

    /// Store `value` under `key`, retaining it. Replacing
    /// an existing key releases the old value's container
    /// retain. The caller keeps its own handle either way.
    pub fn dict_set(&self, key: &str, value: &XpcObject) -> XpcObjectResult<()> {
        let retained = value.retain()?;
        let replaced = {
            let mut inner = self.live_mut()?;
            match &mut inner.value {
                XpcValue::Dictionary(entries) => {
                    if let Some(slot) = entries.iter_mut().find(|(k, _)| k == key) {
                        Some(std::mem::replace(&mut slot.1, retained))
                    } else {
                        entries.push((key.to_string(), retained));
                        None
                    }
                }
                _ => {
                    let actual = inner.value.kind();
                    drop(inner);
                    let _ = retained.release();
                    return Err(XpcObjectError::WrongType {
                        expected: XpcType::Dictionary,
                        actual,
                    });
                }
            }
        };
        if let Some(old) = replaced {
            let _ = old.release();
        }
        Ok(())
    }

    /// The value under `key`, retained for the caller, or
    /// `None` when absent. Absence is not an error.
    pub fn dict_get(&self, key: &str) -> XpcObjectResult<Option<XpcObject>> {
        let inner = self.live()?;
        match &inner.value {
            XpcValue::Dictionary(entries) => match entries.iter().find(|(k, _)| k == key) {
                // Snapshot, then retain after the borrow
                // drops: the value may be this dictionary.
                Some((_, value)) => {
                    let held = value.handle_clone();
                    drop(inner);
                    Ok(Some(held.retain()?))
                }
                None => Ok(None),
            },
            _ => {
                let actual = inner.value.kind();
                drop(inner);
                Err(XpcObjectError::WrongType {
                    expected: XpcType::Dictionary,
                    actual,
                })
            }
        }
    }

    /// Remove `key`, releasing the container's retain.
    /// Returns whether the key was present.
    pub fn dict_remove(&self, key: &str) -> XpcObjectResult<bool> {
        let removed = {
            let mut inner = self.live_mut()?;
            match &mut inner.value {
                XpcValue::Dictionary(entries) => entries
                    .iter()
                    .position(|(k, _)| k == key)
                    .map(|pos| entries.remove(pos).1),
                _ => {
                    let actual = inner.value.kind();
                    drop(inner);
                    return Err(XpcObjectError::WrongType {
                        expected: XpcType::Dictionary,
                        actual,
                    });
                }
            }
        };
        match removed {
            Some(value) => {
                let _ = value.release();
                Ok(true)
            }
            None => Ok(false),
        }
    }

    pub fn dict_count(&self) -> XpcObjectResult<usize> {
        match &self.live()?.value {
            XpcValue::Dictionary(entries) => Ok(entries.len()),
            _ => self.wrong(XpcType::Dictionary),
        }
    }

    /// Keys in insertion order.
    pub fn dict_keys(&self) -> XpcObjectResult<Vec<String>> {
        match &self.live()?.value {
            XpcValue::Dictionary(entries) => Ok(entries.iter().map(|(k, _)| k.clone()).collect()),
            _ => self.wrong(XpcType::Dictionary),
        }
    }

    // Typed dictionary getters: absent key is `None`, a
    // present key of the wrong type is a typed refusal.
    // (Real `xpc_dictionary_get_int64` returns 0 for both;
    // telling them apart is the point of the core.)

    pub fn dict_get_bool(&self, key: &str) -> XpcObjectResult<Option<bool>> {
        match self.dict_get(key)? {
            Some(value) => {
                let out = value.as_bool();
                let _ = value.release();
                out.map(Some)
            }
            None => Ok(None),
        }
    }

    pub fn dict_get_int64(&self, key: &str) -> XpcObjectResult<Option<i64>> {
        match self.dict_get(key)? {
            Some(value) => {
                let out = value.as_int64();
                let _ = value.release();
                out.map(Some)
            }
            None => Ok(None),
        }
    }

    pub fn dict_get_uint64(&self, key: &str) -> XpcObjectResult<Option<u64>> {
        match self.dict_get(key)? {
            Some(value) => {
                let out = value.as_uint64();
                let _ = value.release();
                out.map(Some)
            }
            None => Ok(None),
        }
    }

    pub fn dict_get_double(&self, key: &str) -> XpcObjectResult<Option<f64>> {
        match self.dict_get(key)? {
            Some(value) => {
                let out = value.as_double();
                let _ = value.release();
                out.map(Some)
            }
            None => Ok(None),
        }
    }

    pub fn dict_get_string(&self, key: &str) -> XpcObjectResult<Option<String>> {
        match self.dict_get(key)? {
            Some(value) => {
                let out = value.as_string();
                let _ = value.release();
                out.map(Some)
            }
            None => Ok(None),
        }
    }

    pub fn dict_get_data(&self, key: &str) -> XpcObjectResult<Option<Vec<u8>>> {
        match self.dict_get(key)? {
            Some(value) => {
                let out = value.as_data();
                let _ = value.release();
                out.map(Some)
            }
            None => Ok(None),
        }
    }

    /// Append `value`, retaining it.
    pub fn array_append(&self, value: &XpcObject) -> XpcObjectResult<()> {
        let retained = value.retain()?;
        let mut inner = self.live_mut()?;
        match &mut inner.value {
            XpcValue::Array(items) => {
                items.push(retained);
                Ok(())
            }
            _ => {
                let actual = inner.value.kind();
                drop(inner);
                let _ = retained.release();
                Err(XpcObjectError::WrongType {
                    expected: XpcType::Array,
                    actual,
                })
            }
        }
    }

    /// The item at `index`, retained for the caller, or
    /// `None` out of range.
    pub fn array_get(&self, index: usize) -> XpcObjectResult<Option<XpcObject>> {
        let inner = self.live()?;
        match &inner.value {
            XpcValue::Array(items) => match items.get(index) {
                Some(value) => {
                    let held = value.handle_clone();
                    drop(inner);
                    Ok(Some(held.retain()?))
                }
                None => Ok(None),
            },
            _ => {
                let actual = inner.value.kind();
                drop(inner);
                Err(XpcObjectError::WrongType {
                    expected: XpcType::Array,
                    actual,
                })
            }
        }
    }

    pub fn array_count(&self) -> XpcObjectResult<usize> {
        match &self.live()?.value {
            XpcValue::Array(items) => Ok(items.len()),
            _ => self.wrong(XpcType::Array),
        }
    }

    /// Exact encoded size: the measure half of
    /// measure-then-fill. Same code path as `pack_into`,
    /// so the two cannot disagree.
    pub fn pack_size(&self) -> XpcObjectResult<usize> {
        let mut sink = PackSink::Measure(0);
        self.pack(&mut sink, 0)?;
        match sink {
            PackSink::Measure(n) => Ok(n),
            PackSink::Fill { .. } => unreachable!(),
        }
    }

    /// Fill `buffer` with the encoding, returning bytes
    /// written — exactly `pack_size()`. A short buffer is
    /// refused whole: nothing is written. Bytes past the
    /// encoding are left untouched.
    pub fn pack_into(&self, buffer: &mut [u8]) -> XpcObjectResult<usize> {
        let needed = self.pack_size()?;
        if buffer.len() < needed {
            return Err(XpcObjectError::BufferTooSmall {
                needed,
                provided: buffer.len(),
            });
        }
        let mut sink = PackSink::Fill { buffer, pos: 0 };
        self.pack(&mut sink, 0)?;
        match sink {
            PackSink::Fill { pos, .. } => Ok(pos),
            PackSink::Measure(_) => unreachable!(),
        }
    }

    /// Convenience: measure, allocate exactly, fill.
    pub fn pack_to_vec(&self) -> XpcObjectResult<Vec<u8>> {
        let mut buffer = vec![0u8; self.pack_size()?];
        let written = self.pack_into(&mut buffer)?;
        debug_assert_eq!(written, buffer.len());
        Ok(buffer)
    }

    fn pack(&self, sink: &mut PackSink<'_>, depth: usize) -> XpcObjectResult<()> {
        const MAX_DEPTH: usize = 64;
        if depth > MAX_DEPTH {
            return Err(XpcObjectError::TooDeep);
        }
        // Snapshot scalar payloads and child handles under
        // the borrow, then recurse borrow-free: a container
        // may (pathologically) contain itself.
        enum Step {
            Bytes(Vec<u8>),
            Array(Vec<XpcObject>),
            Dictionary(Vec<(String, XpcObject)>),
        }
        let step = {
            let inner = self.live()?;
            sink.write(&[inner.value.kind().tag()])?;
            match &inner.value {
                XpcValue::Null => Step::Bytes(Vec::new()),
                XpcValue::Bool(v) => Step::Bytes(vec![u8::from(*v)]),
                XpcValue::Int64(v) | XpcValue::Date(v) => Step::Bytes(v.to_le_bytes().to_vec()),
                XpcValue::UInt64(v) => Step::Bytes(v.to_le_bytes().to_vec()),
                XpcValue::Double(v) => Step::Bytes(v.to_bits().to_le_bytes().to_vec()),
                XpcValue::Data(v) => Step::Bytes(length_prefixed(v)?),
                XpcValue::String(v) | XpcValue::Connection(v) => {
                    Step::Bytes(length_prefixed(v.as_bytes())?)
                }
                XpcValue::Uuid(v) => Step::Bytes(v.to_vec()),
                XpcValue::Fd(v) => Step::Bytes(v.to_le_bytes().to_vec()),
                XpcValue::Shmem { id, size } => {
                    let mut bytes = id.to_le_bytes().to_vec();
                    bytes.extend_from_slice(&size.to_le_bytes());
                    Step::Bytes(bytes)
                }
                XpcValue::Endpoint(v) => Step::Bytes(v.to_le_bytes().to_vec()),
                // Snapshot child handles without retaining:
                // packing mutates nothing, liveness is
                // re-checked at each recursion, and a child
                // may be this very container.
                XpcValue::Array(items) => {
                    Step::Array(items.iter().map(|item| item.handle_clone()).collect())
                }
                XpcValue::Dictionary(entries) => Step::Dictionary(
                    entries
                        .iter()
                        .map(|(key, value)| (key.clone(), value.handle_clone()))
                        .collect(),
                ),
            }
        };
        match step {
            Step::Bytes(bytes) => sink.write(&bytes),
            Step::Array(items) => {
                sink.write(&count_bytes(items.len())?)?;
                for item in &items {
                    item.pack(sink, depth + 1)?;
                }
                Ok(())
            }
            Step::Dictionary(entries) => {
                sink.write(&count_bytes(entries.len())?)?;
                for (key, value) in &entries {
                    sink.write(&length_prefixed(key.as_bytes())?)?;
                    value.pack(sink, depth + 1)?;
                }
                Ok(())
            }
        }
    }
}

fn length_prefixed(bytes: &[u8]) -> XpcObjectResult<Vec<u8>> {
    let len = u32::try_from(bytes.len()).map_err(|_| XpcObjectError::TooLarge)?;
    let mut out = len.to_le_bytes().to_vec();
    out.extend_from_slice(bytes);
    Ok(out)
}

fn count_bytes(count: usize) -> XpcObjectResult<[u8; 4]> {
    u32::try_from(count)
        .map(u32::to_le_bytes)
        .map_err(|_| XpcObjectError::TooLarge)
}

/// One writer for both pack passes: measuring counts what
/// filling writes, byte for byte.
enum PackSink<'a> {
    Measure(usize),
    Fill { buffer: &'a mut [u8], pos: usize },
}

impl PackSink<'_> {
    fn write(&mut self, bytes: &[u8]) -> XpcObjectResult<()> {
        match self {
            PackSink::Measure(n) => {
                *n = n.checked_add(bytes.len()).ok_or(XpcObjectError::TooLarge)?;
                Ok(())
            }
            PackSink::Fill { buffer, pos } => {
                let end = pos
                    .checked_add(bytes.len())
                    .ok_or(XpcObjectError::TooLarge)?;
                // pack_into measured first and refused a
                // short buffer, so this cannot overrun; the
                // check keeps that a refusal, not a panic,
                // if the object mutated between passes.
                if end > buffer.len() {
                    return Err(XpcObjectError::BufferTooSmall {
                        needed: end,
                        provided: buffer.len(),
                    });
                }
                buffer[*pos..end].copy_from_slice(bytes);
                *pos = end;
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_xpc_object_type_tokens_are_identical_by_pointer() {
        // Probe gate (verify/xpc-object-model): get_type
        // returns the one static token per type, so identity
        // is pointer equality, and kinds/names agree.
        let a = XpcObject::dictionary();
        let b = XpcObject::dictionary();
        assert!(std::ptr::eq(a.get_type().unwrap(), b.get_type().unwrap()));
        assert!(std::ptr::eq(a.get_type().unwrap(), &XPC_TYPE_DICTIONARY));
        assert_eq!(a.get_type().unwrap().kind(), XpcType::Dictionary);
        assert_eq!(a.get_type().unwrap().name(), "dictionary");
        let s = XpcObject::string("x");
        assert!(!std::ptr::eq(s.get_type().unwrap(), a.get_type().unwrap()));
        assert!(std::ptr::eq(s.get_type().unwrap(), &XPC_TYPE_STRING));
        for (object, token) in [
            (XpcObject::null(), &XPC_TYPE_NULL),
            (XpcObject::bool(true), &XPC_TYPE_BOOL),
            (XpcObject::int64(-1), &XPC_TYPE_INT64),
            (XpcObject::uint64(1), &XPC_TYPE_UINT64),
            (XpcObject::double(1.5), &XPC_TYPE_DOUBLE),
            (XpcObject::date(0), &XPC_TYPE_DATE),
            (XpcObject::data(vec![1]), &XPC_TYPE_DATA),
            (XpcObject::uuid([0; 16]), &XPC_TYPE_UUID),
            (XpcObject::fd(3), &XPC_TYPE_FD),
            (XpcObject::shmem(1, 4096), &XPC_TYPE_SHMEM),
            (XpcObject::endpoint(0x2000), &XPC_TYPE_ENDPOINT),
            (XpcObject::array(), &XPC_TYPE_ARRAY),
            (
                XpcObject::connection("com.spyboy.echo"),
                &XPC_TYPE_CONNECTION,
            ),
        ] {
            assert!(std::ptr::eq(object.get_type().unwrap(), token));
            assert_eq!(object.kind().unwrap(), token.kind());
        }
    }

    #[test]
    fn probe_xpc_object_retain_release_and_use_after_release() {
        let object = XpcObject::int64(42);
        assert_eq!(object.refcount(), 1);
        let held = object.retain().unwrap();
        assert_eq!(object.refcount(), 2);
        assert_eq!(held.as_int64().unwrap(), 42);
        assert_eq!(held.release().unwrap(), 1);
        assert_eq!(object.as_int64().unwrap(), 42);
        assert_eq!(object.release().unwrap(), 0);
        assert!(object.is_released());
        // Every use of the dead object is a typed refusal,
        // through either handle, and retain cannot revive it.
        assert_eq!(object.as_int64(), Err(XpcObjectError::Released));
        assert_eq!(held.as_int64(), Err(XpcObjectError::Released));
        assert!(matches!(object.get_type(), Err(XpcObjectError::Released)));
        assert!(matches!(object.retain(), Err(XpcObjectError::Released)));
        assert_eq!(object.release(), Err(XpcObjectError::Released));
        assert_eq!(object.pack_size(), Err(XpcObjectError::Released));
    }

    #[test]
    fn probe_xpc_object_dictionary_and_array_round_trip() {
        let dict = XpcObject::dictionary();
        let count = XpcObject::int64(7);
        dict.dict_set("count", &count).unwrap();
        assert_eq!(count.refcount(), 2, "container retains");
        let name = XpcObject::string("spyboy");
        dict.dict_set("name", &name).unwrap();
        let blob = XpcObject::data(vec![9, 8, 7]);
        dict.dict_set("blob", &blob).unwrap();
        assert_eq!(dict.dict_count().unwrap(), 3);
        assert_eq!(dict.dict_keys().unwrap(), vec!["count", "name", "blob"]);
        assert_eq!(dict.dict_get_int64("count").unwrap(), Some(7));
        assert_eq!(
            dict.dict_get_string("name").unwrap(),
            Some("spyboy".to_string())
        );
        assert_eq!(dict.dict_get_data("blob").unwrap(), Some(vec![9, 8, 7]));
        assert_eq!(dict.dict_get_int64("missing").unwrap(), None);
        let got = dict.dict_get("count").unwrap().unwrap();
        assert_eq!(got.refcount(), 3, "getter retains for the caller");
        got.release().unwrap();
        // Replacement releases the old container retain and
        // keeps insertion position.
        let newer = XpcObject::int64(8);
        dict.dict_set("count", &newer).unwrap();
        assert_eq!(count.refcount(), 1);
        assert_eq!(dict.dict_get_int64("count").unwrap(), Some(8));
        assert_eq!(dict.dict_keys().unwrap(), vec!["count", "name", "blob"]);
        assert!(dict.dict_remove("name").unwrap());
        assert_eq!(name.refcount(), 1);
        assert!(!dict.dict_remove("name").unwrap());
        assert_eq!(dict.dict_count().unwrap(), 2);

        let array = XpcObject::array();
        let first = XpcObject::uint64(1);
        array.array_append(&first).unwrap();
        array.array_append(&XpcObject::bool(true)).unwrap();
        array.array_append(&dict).unwrap();
        assert_eq!(array.array_count().unwrap(), 3);
        assert_eq!(first.refcount(), 2);
        let item = array.array_get(0).unwrap().unwrap();
        assert_eq!(item.as_uint64().unwrap(), 1);
        item.release().unwrap();
        let nested = array.array_get(2).unwrap().unwrap();
        assert_eq!(nested.dict_get_int64("count").unwrap(), Some(8));
        nested.release().unwrap();
        assert!(array.array_get(3).unwrap().is_none());
    }

    #[test]
    fn probe_xpc_object_wrong_type_access_is_typed_refusal() {
        let text = XpcObject::string("not a number");
        assert_eq!(
            text.as_int64(),
            Err(XpcObjectError::WrongType {
                expected: XpcType::Int64,
                actual: XpcType::String,
            })
        );
        assert!(matches!(
            text.dict_count(),
            Err(XpcObjectError::WrongType { .. })
        ));
        assert!(matches!(
            text.array_count(),
            Err(XpcObjectError::WrongType { .. })
        ));
        let dict = XpcObject::dictionary();
        dict.dict_set("n", &text).unwrap();
        // Present-but-wrong-type is a refusal; absent is None.
        assert!(matches!(
            dict.dict_get_int64("n"),
            Err(XpcObjectError::WrongType { .. })
        ));
        assert_eq!(dict.dict_get_int64("absent").unwrap(), None);
        // Container ops on non-containers refuse and do not
        // leak the retain they took.
        let value = XpcObject::int64(1);
        assert!(matches!(
            text.dict_set("k", &value),
            Err(XpcObjectError::WrongType { .. })
        ));
        assert_eq!(value.refcount(), 1);
        assert!(matches!(
            text.array_append(&value),
            Err(XpcObjectError::WrongType { .. })
        ));
        assert_eq!(value.refcount(), 1);
        // Scalar accessors for the token types round-trip.
        assert_eq!(XpcObject::fd(5).as_fd().unwrap(), 5);
        assert_eq!(XpcObject::shmem(9, 8192).as_shmem().unwrap(), (9, 8192));
        assert_eq!(XpcObject::endpoint(0x2001).as_endpoint().unwrap(), 0x2001);
        assert_eq!(
            XpcObject::connection("com.spyboy.echo")
                .as_connection()
                .unwrap(),
            "com.spyboy.echo"
        );
        assert_eq!(XpcObject::date(-5).as_date().unwrap(), -5);
        assert_eq!(XpcObject::uuid([3; 16]).as_uuid().unwrap(), [3; 16]);
        assert_eq!(XpcObject::double(2.5).as_double().unwrap(), 2.5);
        assert!(XpcObject::bool(true).as_bool().unwrap());
    }

    #[test]
    fn probe_xpc_object_reply_only_from_dictionary() {
        let dict = XpcObject::dictionary();
        dict.dict_set("op", &XpcObject::string("ping")).unwrap();
        let reply = dict.create_reply().unwrap();
        assert_eq!(reply.kind().unwrap(), XpcType::Dictionary);
        assert!(reply.is_reply().unwrap());
        assert!(!dict.is_reply().unwrap());
        reply.dict_set("result", &XpcObject::int64(42)).unwrap();
        assert_eq!(reply.dict_get_int64("result").unwrap(), Some(42));
        for not_dict in [
            XpcObject::int64(1),
            XpcObject::array(),
            XpcObject::string("x"),
            XpcObject::null(),
            XpcObject::connection("com.spyboy.echo"),
        ] {
            let actual = not_dict.kind().unwrap();
            assert_eq!(
                not_dict.create_reply().unwrap_err(),
                XpcObjectError::NotDictionary(actual)
            );
        }
    }

    #[test]
    fn probe_xpc_object_error_dictionary_shape() {
        for kind in [
            XpcErrorKind::ConnectionInterrupted,
            XpcErrorKind::ConnectionInvalid,
            XpcErrorKind::TerminationImminent,
        ] {
            let error = XpcObject::error_dictionary(kind);
            assert_eq!(error.kind().unwrap(), XpcType::Dictionary);
            assert_eq!(error.error_kind().unwrap(), Some(kind));
            assert_eq!(
                error.dict_get_string(XPC_ERROR_KEY_DESCRIPTION).unwrap(),
                Some(kind.description().to_string())
            );
        }
        let plain = XpcObject::dictionary();
        assert_eq!(plain.error_kind().unwrap(), None);
    }

    #[test]
    fn probe_xpc_object_pack_measure_equals_fill() {
        // Measure-then-fill: the measured size is exactly
        // what filling writes, for scalars and nested
        // containers alike, and packing is deterministic.
        let dict = XpcObject::dictionary();
        dict.dict_set("count", &XpcObject::int64(-7)).unwrap();
        dict.dict_set("name", &XpcObject::string("spyboy")).unwrap();
        dict.dict_set("blob", &XpcObject::data(vec![1, 2, 3]))
            .unwrap();
        dict.dict_set("when", &XpcObject::date(123_456_789))
            .unwrap();
        dict.dict_set("fd", &XpcObject::fd(4)).unwrap();
        dict.dict_set("shmem", &XpcObject::shmem(2, 4096)).unwrap();
        dict.dict_set("endpoint", &XpcObject::endpoint(0x2000))
            .unwrap();
        dict.dict_set("uuid", &XpcObject::uuid([7; 16])).unwrap();
        dict.dict_set("ratio", &XpcObject::double(0.5)).unwrap();
        dict.dict_set("flag", &XpcObject::bool(true)).unwrap();
        dict.dict_set("nothing", &XpcObject::null()).unwrap();
        let array = XpcObject::array();
        array.array_append(&XpcObject::uint64(9)).unwrap();
        array
            .array_append(&XpcObject::connection("com.spyboy.echo"))
            .unwrap();
        dict.dict_set("items", &array).unwrap();

        let measured = dict.pack_size().unwrap();
        let mut exact = vec![0u8; measured];
        let written = dict.pack_into(&mut exact).unwrap();
        assert_eq!(written, measured);
        assert_eq!(dict.pack_to_vec().unwrap(), exact);
        assert_eq!(dict.pack_size().unwrap(), measured, "deterministic");
        // Room to spare: writes the same prefix, leaves the
        // rest untouched.
        let mut roomy = vec![0xEEu8; measured + 4];
        assert_eq!(dict.pack_into(&mut roomy).unwrap(), measured);
        assert_eq!(&roomy[..measured], exact.as_slice());
        assert_eq!(&roomy[measured..], &[0xEE; 4]);
        // Packing does not disturb refcounts.
        assert_eq!(dict.refcount(), 1);
        assert_eq!(array.refcount(), 2);
        // Scalar sizes are exact too.
        assert_eq!(XpcObject::null().pack_size().unwrap(), 1);
        assert_eq!(XpcObject::int64(0).pack_size().unwrap(), 9);
        assert_eq!(XpcObject::string("abc").pack_size().unwrap(), 1 + 4 + 3);
    }

    #[test]
    fn probe_xpc_object_pack_short_buffer_refused_whole() {
        let dict = XpcObject::dictionary();
        dict.dict_set("count", &XpcObject::int64(7)).unwrap();
        let needed = dict.pack_size().unwrap();
        let mut short = vec![0xAAu8; needed - 1];
        assert_eq!(
            dict.pack_into(&mut short),
            Err(XpcObjectError::BufferTooSmall {
                needed,
                provided: needed - 1,
            })
        );
        assert!(
            short.iter().all(|b| *b == 0xAA),
            "short buffer is refused before any write"
        );
        let mut empty: [u8; 0] = [];
        assert!(matches!(
            dict.pack_into(&mut empty),
            Err(XpcObjectError::BufferTooSmall { .. })
        ));
    }

    #[test]
    fn probe_xpc_object_pack_self_reference_is_too_deep_not_overflow() {
        let dict = XpcObject::dictionary();
        dict.dict_set("self", &dict).unwrap();
        assert_eq!(dict.pack_size(), Err(XpcObjectError::TooDeep));
        // The failed pack leaves refcounts as they were:
        // creation + the container's own retain.
        assert_eq!(dict.refcount(), 2);
    }
}
