//! Synchronous XPC pipe wire core: header shape, graph-marker
//! discipline, receive shape, bounded check-in retry.
//!
//! Oracle: LiveSimBooter (MIT/APSL, semantics only, no code
//! copied; see docs/reference/livesimbooter.md). Facts adopted:
//! `xpc_pipe_receive` takes three arguments (port, message
//! out-pointer, flags) with no separate reply-port argument,
//! and simulator vs native libxpc report the same wire
//! version 5 with different graph markers (simulator
//! `0x7870633f`, native iOS `0x40585043`). Version equality
//! alone does not prove wire compatibility.
//!
//! Marker choice, documented: the strict parse refuses a
//! simulator marker with a typed error. Translation exists
//! only as the explicitly named `parse_header_translating`,
//! which reports that it translated. A simulator marker is
//! never silently accepted as native.
//!
//! Standalone core: no dependency on the round-81 xpc_object
//! model, which is not on main. Payload bytes are opaque
//! here; object-graph decoding belongs to that layer.

use std::collections::VecDeque;
use std::fmt;

/// Wire version both simulator and native libxpc report.
pub const XPC_WIRE_VERSION: u32 = 5;
/// Graph marker in native iOS libxpc frames.
pub const NATIVE_GRAPH_MARKER: u32 = 0x4058_5043;
/// Graph marker in simulator libxpc frames.
pub const SIMULATOR_GRAPH_MARKER: u32 = 0x7870_633f;
/// Header size: version u32 LE, marker u32 LE, body length
/// u32 LE.
pub const PIPE_HEADER_LEN: usize = 12;
/// Mach port name 0 is MACH_PORT_NULL: never a receive port.
pub const MACH_PORT_NULL: u32 = 0;
/// No receive flags are defined by the oracle use (flags 0).
/// Any nonzero bit is refused, not ignored.
pub const PIPE_RECEIVE_KNOWN_FLAGS: u32 = 0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum XpcPipeError {
    /// Frame shorter than the fixed header.
    TruncatedHeader { got: usize },
    /// Wire version other than the one this core speaks.
    UnknownWireVersion { version: u32 },
    /// Graph marker neither native nor simulator.
    UnknownGraphMarker { marker: u32 },
    /// Simulator marker seen by the strict native parse.
    SimulatorGraphMarker { marker: u32 },
    /// Body length in the header disagrees with the frame.
    BodyLengthMismatch { declared: u32, actual: usize },
    /// Receive on MACH_PORT_NULL.
    NullPort,
    /// Receive flags with bits this core does not define.
    UnknownReceiveFlags { flags: u32 },
    /// Check-in retry budget spent.
    CheckInRetriesExhausted { max_attempts: u32 },
    /// A retry budget of zero attempts is not a budget.
    ZeroRetryBudget,
}

impl fmt::Display for XpcPipeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TruncatedHeader { got } => {
                write!(
                    f,
                    "xpc pipe frame truncated: {got} bytes, header needs {PIPE_HEADER_LEN}"
                )
            }
            Self::UnknownWireVersion { version } => {
                write!(
                    f,
                    "unknown xpc wire version {version}, this core speaks {XPC_WIRE_VERSION}"
                )
            }
            Self::UnknownGraphMarker { marker } => {
                write!(f, "unknown xpc graph marker {marker:#010x}")
            }
            Self::SimulatorGraphMarker { marker } => write!(
                f,
                "simulator xpc graph marker {marker:#010x} refused by native parse \
                 (native is {NATIVE_GRAPH_MARKER:#010x}); translate explicitly"
            ),
            Self::BodyLengthMismatch { declared, actual } => {
                write!(
                    f,
                    "xpc pipe body length declared {declared}, frame carries {actual}"
                )
            }
            Self::NullPort => write!(f, "xpc_pipe_receive on MACH_PORT_NULL"),
            Self::UnknownReceiveFlags { flags } => {
                write!(f, "unknown xpc_pipe_receive flags {flags:#010x}")
            }
            Self::CheckInRetriesExhausted { max_attempts } => {
                write!(
                    f,
                    "xpc check-in retries exhausted after {max_attempts} attempts"
                )
            }
            Self::ZeroRetryBudget => write!(f, "xpc check-in retry budget must be at least 1"),
        }
    }
}

impl std::error::Error for XpcPipeError {}

/// Which libxpc dialect a graph marker names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphMarkerKind {
    Native,
    Simulator,
}

pub fn classify_marker(marker: u32) -> Result<GraphMarkerKind, XpcPipeError> {
    match marker {
        NATIVE_GRAPH_MARKER => Ok(GraphMarkerKind::Native),
        SIMULATOR_GRAPH_MARKER => Ok(GraphMarkerKind::Simulator),
        other => Err(XpcPipeError::UnknownGraphMarker { marker: other }),
    }
}

/// One pipe frame header. Encoding always writes version 5
/// and the native marker: this runtime speaks native iOS
/// wire, never simulator wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PipeHeader {
    pub version: u32,
    pub marker: u32,
    pub body_len: u32,
}

impl PipeHeader {
    pub fn native(body_len: u32) -> Self {
        Self {
            version: XPC_WIRE_VERSION,
            marker: NATIVE_GRAPH_MARKER,
            body_len,
        }
    }

    pub fn encode(&self) -> [u8; PIPE_HEADER_LEN] {
        let mut out = [0u8; PIPE_HEADER_LEN];
        out[0..4].copy_from_slice(&self.version.to_le_bytes());
        out[4..8].copy_from_slice(&self.marker.to_le_bytes());
        out[8..12].copy_from_slice(&self.body_len.to_le_bytes());
        out
    }
}

/// Frame a body with a native header.
pub fn encode_frame(body: &[u8]) -> Vec<u8> {
    let mut out = PipeHeader::native(body.len() as u32).encode().to_vec();
    out.extend_from_slice(body);
    out
}

fn read_header(frame: &[u8]) -> Result<PipeHeader, XpcPipeError> {
    if frame.len() < PIPE_HEADER_LEN {
        return Err(XpcPipeError::TruncatedHeader { got: frame.len() });
    }
    let word = |at: usize| u32::from_le_bytes(frame[at..at + 4].try_into().unwrap());
    let header = PipeHeader {
        version: word(0),
        marker: word(4),
        body_len: word(8),
    };
    if header.version != XPC_WIRE_VERSION {
        return Err(XpcPipeError::UnknownWireVersion {
            version: header.version,
        });
    }
    let actual = frame.len() - PIPE_HEADER_LEN;
    if header.body_len as usize != actual {
        return Err(XpcPipeError::BodyLengthMismatch {
            declared: header.body_len,
            actual,
        });
    }
    Ok(header)
}

/// Strict native parse: simulator and unknown markers are
/// refused typed, naming the marker value.
pub fn parse_header(frame: &[u8]) -> Result<PipeHeader, XpcPipeError> {
    let header = read_header(frame)?;
    match classify_marker(header.marker)? {
        GraphMarkerKind::Native => Ok(header),
        GraphMarkerKind::Simulator => Err(XpcPipeError::SimulatorGraphMarker {
            marker: header.marker,
        }),
    }
}

/// Outcome of the explicit translation parse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TranslatedHeader {
    /// Header normalized to the native marker.
    pub header: PipeHeader,
    /// True when the frame carried the simulator marker and
    /// was rewritten. Callers can log or count translations;
    /// nothing is silently accepted as native.
    pub translated_from_simulator: bool,
}

/// Explicit simulator-to-native translation parse. Unknown
/// markers and versions are still refused typed.
pub fn parse_header_translating(frame: &[u8]) -> Result<TranslatedHeader, XpcPipeError> {
    let header = read_header(frame)?;
    match classify_marker(header.marker)? {
        GraphMarkerKind::Native => Ok(TranslatedHeader {
            header,
            translated_from_simulator: false,
        }),
        GraphMarkerKind::Simulator => Ok(TranslatedHeader {
            header: PipeHeader {
                marker: NATIVE_GRAPH_MARKER,
                ..header
            },
            translated_from_simulator: true,
        }),
    }
}

/// The `xpc_pipe_receive` argument shape: port, message
/// out-pointer, flags. There is no reply-port argument; a
/// reply travels as its own pipe routine. The message
/// out-pointer is the return value of `pipe_receive`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PipeReceive {
    pub port: u32,
    pub flags: u32,
}

impl PipeReceive {
    pub fn validate(&self) -> Result<(), XpcPipeError> {
        if self.port == MACH_PORT_NULL {
            return Err(XpcPipeError::NullPort);
        }
        if self.flags & !PIPE_RECEIVE_KNOWN_FLAGS != 0 {
            return Err(XpcPipeError::UnknownReceiveFlags { flags: self.flags });
        }
        Ok(())
    }
}

/// Receive one framed message from a port queue. Validates
/// the receive shape first, then the frame header under the
/// strict native parse. `Ok(None)` is an empty queue, not an
/// error. A refused frame stays queued: the caller decides
/// whether to translate it explicitly or drop the port.
pub fn pipe_receive(
    queue: &mut VecDeque<Vec<u8>>,
    request: PipeReceive,
) -> Result<Option<(PipeHeader, Vec<u8>)>, XpcPipeError> {
    request.validate()?;
    let Some(frame) = queue.front() else {
        return Ok(None);
    };
    let header = parse_header(frame)?;
    let frame = queue.pop_front().unwrap();
    Ok(Some((header, frame[PIPE_HEADER_LEN..].to_vec())))
}

/// Bounded check-in retry counter. The broker shape retries
/// check-in while a launch reply is pending; the bound is
/// what keeps a dead peer from spinning the guest forever.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckInRetry {
    max_attempts: u32,
    attempts: u32,
}

impl CheckInRetry {
    pub fn new(max_attempts: u32) -> Result<Self, XpcPipeError> {
        if max_attempts == 0 {
            return Err(XpcPipeError::ZeroRetryBudget);
        }
        Ok(Self {
            max_attempts,
            attempts: 0,
        })
    }

    /// Spend one attempt. Returns the 1-based attempt number,
    /// or typed exhaustion once the budget is spent. Failed
    /// attempts past the bound do not wrap or reset.
    pub fn try_attempt(&mut self) -> Result<u32, XpcPipeError> {
        if self.attempts >= self.max_attempts {
            return Err(XpcPipeError::CheckInRetriesExhausted {
                max_attempts: self.max_attempts,
            });
        }
        self.attempts += 1;
        Ok(self.attempts)
    }

    pub fn remaining(&self) -> u32 {
        self.max_attempts - self.attempts
    }

    pub fn exhausted(&self) -> bool {
        self.remaining() == 0
    }

    /// A successful check-in (or a fresh launch) restores the
    /// full budget.
    pub fn reset(&mut self) {
        self.attempts = 0;
    }
}
