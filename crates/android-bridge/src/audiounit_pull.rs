//! AudioUnit pull-render core: the `AudioUnitRender` shape
//! pull-topology engines (FMOD/Wwise-style) drive, over the
//! existing `audio_out` ring.
//!
//! Semantics (round 85 oracle, behavior only): a pull engine
//! registers a render callback, then repeatedly asks the unit
//! to render a slice into an `AudioBufferList` it owns. The
//! unit silence-fills the buffers first, the registered
//! callback writes over the silence, and whatever the
//! callback leaves behind is the slice. A no-op render mutes
//! these engines outright, and a buffer the callback only
//! partly fills must read as silence past the written part,
//! never as stale guest memory. Two adjacent traps from the
//! same class: `MaximumFramesPerSlice` must report a real
//! value (4096; engines read 0 as broken hardware), and
//! AVAudioSession `error:` setters must clear the `NSError**`
//! out-param on success, because engines that do not pre-nil
//! it read stack garbage as failure and disable audio.
//!
//! Scope: this is the core guest dispatch will call. Guest
//! `AudioUnit*` symbol dispatch does not exist yet, so a
//! callback registered from guest memory (proc + refCon) is
//! recorded but not yet invoked — invoking it needs the
//! guest-call machinery the dispatch slice owns. A host
//! callback seam ([`RenderCallback`]) is what probes drive,
//! and what the dispatch slice will adapt guest calls onto.
//! Rendered slices with a callback land in the `audio_out`
//! ring as ordinary guest PCM spans; a render with no
//! callback produces silence in the guest buffers and pushes
//! nothing, so an idle unit never occupies the ring.
//!
//! Locking: PCM pushes go through `audio_out`'s own mutex
//! with a blocking lock, never `try_lock`, and that mutex is
//! not shared with frame compositing. Samples are never
//! dropped to lock contention; the only drop path is the
//! ring-full oldest-frame policy inside `audio_out`.

use std::fmt;

use avfoundation::{PcmFormat, SampleFormat};
use objc_runtime::direct::BridgeCore;

use crate::audio_out::AudioSpan;

/// `kAudioUnitProperty_StreamFormat`.
pub const PROPERTY_STREAM_FORMAT: u32 = 8;
/// `kAudioUnitProperty_MaximumFramesPerSlice`.
pub const PROPERTY_MAXIMUM_FRAMES_PER_SLICE: u32 = 14;
/// `kAudioUnitProperty_SetRenderCallback`.
pub const PROPERTY_SET_RENDER_CALLBACK: u32 = 23;

/// `kAudioUnitScope_Global`.
pub const SCOPE_GLOBAL: u32 = 0;
/// `kAudioUnitScope_Input`.
pub const SCOPE_INPUT: u32 = 1;
/// `kAudioUnitScope_Output`.
pub const SCOPE_OUTPUT: u32 = 2;

/// Default (and floor) maximum frames per render slice.
/// 4096 is the value iOS itself raises the I/O slice to when
/// the screen locks; reporting it from the start means an
/// engine never sizes its buffers for a smaller slice than
/// the unit will accept, and never sees the 0 it would read
/// as broken hardware.
pub const MAX_FRAMES_PER_SLICE: u32 = 4096;

// CoreAudio `kAudioUnitErr_*` OSStatus values.
pub const ERR_INVALID_PROPERTY: i32 = -10879;
pub const ERR_INVALID_ELEMENT: i32 = -10877;
pub const ERR_TOO_MANY_FRAMES: i32 = -10874;
pub const ERR_FORMAT_NOT_SUPPORTED: i32 = -10868;
pub const ERR_INVALID_SCOPE: i32 = -10866;
pub const ERR_PROPERTY_NOT_WRITABLE: i32 = -10865;
pub const ERR_INVALID_PROPERTY_VALUE: i32 = -10851;

/// `AudioStreamBasicDescription` size in guest memory.
const ASBD_SIZE: usize = 40;
/// `AURenderCallbackStruct` size: inputProc + inputProcRefCon.
const CALLBACK_STRUCT_SIZE: usize = 16;
/// `AudioBufferList` header: mNumberBuffers + padding to the
/// first `AudioBuffer` (64-bit layout).
const BUFFER_LIST_HEADER: u64 = 8;
/// One `AudioBuffer`: mNumberChannels, mDataByteSize, mData.
const BUFFER_DESC_SIZE: u64 = 16;

/// Why a pull operation refused. Every variant is a refusal
/// the caller can surface as an OSStatus; nothing falls back
/// to a guessed interpretation of guest memory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PullError {
    /// Guest memory at `addr` could not be read or written.
    MemFault { addr: u64 },
    /// Render asked for more frames than the unit accepts
    /// per slice (`MaximumFramesPerSlice`).
    TooManyFrames { frames: u32, max: u32 },
    /// The buffer list's shape disagrees with the unit's
    /// stream format (buffer count or per-buffer channels).
    BufferShape { expected: String, actual: String },
    /// A buffer is smaller than the requested slice, or its
    /// data pointer is null while frames were requested.
    BufferTooSmall {
        buffer: usize,
        needed: usize,
        capacity: usize,
    },
    /// The rendered PCM did not convert (format/plane shape).
    Pcm(avfoundation::PcmError),
}

impl PullError {
    /// The OSStatus guest dispatch should return for this.
    pub fn os_status(&self) -> i32 {
        match self {
            PullError::TooManyFrames { .. } => ERR_TOO_MANY_FRAMES,
            PullError::BufferShape { .. } | PullError::BufferTooSmall { .. } => {
                ERR_INVALID_PROPERTY_VALUE
            }
            PullError::Pcm(_) => ERR_FORMAT_NOT_SUPPORTED,
            PullError::MemFault { .. } => ERR_INVALID_PROPERTY_VALUE,
        }
    }
}

impl fmt::Display for PullError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PullError::MemFault { addr } => {
                write!(f, "guest memory fault at {addr:#x}")
            }
            PullError::TooManyFrames { frames, max } => {
                write!(
                    f,
                    "render of {frames} frames exceeds maximum {max} per slice"
                )
            }
            PullError::BufferShape { expected, actual } => {
                write!(f, "audio buffer list shape {actual}, expected {expected}")
            }
            PullError::BufferTooSmall {
                buffer,
                needed,
                capacity,
            } => write!(
                f,
                "audio buffer {buffer} holds {capacity} bytes, slice needs {needed}"
            ),
            PullError::Pcm(e) => write!(f, "rendered PCM does not convert: {e}"),
        }
    }
}

impl std::error::Error for PullError {}

/// Guest memory the pull core reads and writes through.
/// `BridgeCore` is the production implementation; probes
/// drive a flat fake so bounds refusals are testable without
/// a guest image.
pub trait GuestMem {
    fn read(&self, addr: u64, len: usize) -> Result<Vec<u8>, PullError>;
    fn write(&mut self, addr: u64, bytes: &[u8]) -> Result<(), PullError>;
}

impl GuestMem for BridgeCore {
    fn read(&self, addr: u64, len: usize) -> Result<Vec<u8>, PullError> {
        self.read_bytes(addr, len)
            .map_err(|_| PullError::MemFault { addr })
    }

    fn write(&mut self, addr: u64, bytes: &[u8]) -> Result<(), PullError> {
        self.write_bytes(addr, bytes)
            .map_err(|_| PullError::MemFault { addr })
    }
}

fn read_u32(mem: &dyn GuestMem, addr: u64) -> Result<u32, PullError> {
    let b = mem.read(addr, 4)?;
    Ok(u32::from_le_bytes(b[..4].try_into().unwrap()))
}

fn read_u64(mem: &dyn GuestMem, addr: u64) -> Result<u64, PullError> {
    let b = mem.read(addr, 8)?;
    Ok(u64::from_le_bytes(b[..8].try_into().unwrap()))
}

/// One parsed `AudioBuffer` descriptor from a guest
/// `AudioBufferList`, already validated against the slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioBufferDesc {
    pub channels: u32,
    pub data_byte_size: u32,
    pub data: u64,
    /// Bytes this slice occupies in the buffer (the silence
    /// fill and the callback's writing room).
    pub slice_bytes: usize,
}

/// A render callback registered from guest memory
/// (`AURenderCallbackStruct`). Recorded now; invoked by the
/// guest dispatch slice, which owns calling guest code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuestRenderCallback {
    pub proc: u64,
    pub ref_con: u64,
}

/// Host-side render callback seam. The core silence-fills
/// the buffers before invoking it; the callback writes the
/// slice over the silence through guest memory and returns
/// an OSStatus (0 = noErr). A nonzero status means the slice
/// is not pushed to the ring.
pub trait RenderCallback {
    fn render(
        &mut self,
        mem: &mut dyn GuestMem,
        action_flags: &mut u32,
        bus: u32,
        frames: u32,
        buffers: &[AudioBufferDesc],
    ) -> i32;
}

/// What one render did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderOutcome {
    /// Frames written into the guest buffers (the requested
    /// slice; silence counts, it is real output).
    pub frames_written: u32,
    /// A host callback ran and produced the slice.
    pub callback_invoked: bool,
    /// The callback's OSStatus, 0 when none ran or it
    /// succeeded.
    pub callback_status: i32,
    /// The slice was pushed to the output ring. Only true
    /// when a callback produced it successfully.
    pub pushed_to_ring: bool,
}

/// One pull-render unit: stream format, slice ceiling, and
/// the registered render callback.
pub struct PullUnit {
    id: u64,
    format: PcmFormat,
    max_frames_per_slice: u32,
    guest_callback: Option<GuestRenderCallback>,
    host_callback: Option<Box<dyn RenderCallback>>,
    render_calls: u64,
    frames_rendered: u64,
    last_error: i32,
}

impl PullUnit {
    /// A unit in the RemoteIO default shape: f32
    /// deinterleaved stereo at the output rate, until the
    /// guest sets `StreamFormat`.
    pub fn new(id: u64) -> Self {
        PullUnit {
            id,
            format: PcmFormat::new(SampleFormat::F32, 2, false, crate::audio_out::OUTPUT_RATE)
                .expect("default pull format is supported"),
            max_frames_per_slice: MAX_FRAMES_PER_SLICE,
            guest_callback: None,
            host_callback: None,
            render_calls: 0,
            frames_rendered: 0,
            last_error: 0,
        }
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn format(&self) -> PcmFormat {
        self.format
    }

    pub fn max_frames_per_slice(&self) -> u32 {
        self.max_frames_per_slice
    }

    pub fn guest_callback(&self) -> Option<GuestRenderCallback> {
        self.guest_callback
    }

    pub fn render_calls(&self) -> u64 {
        self.render_calls
    }

    pub fn frames_rendered(&self) -> u64 {
        self.frames_rendered
    }

    pub fn last_error(&self) -> i32 {
        self.last_error
    }

    /// Register (or clear, with `None`) the host callback
    /// seam. Guest dispatch will install an adapter that
    /// calls the guest proc; probes install writers directly.
    pub fn set_host_callback(&mut self, callback: Option<Box<dyn RenderCallback>>) {
        self.host_callback = callback;
    }

    /// `AudioUnitGetProperty`: write the property value into
    /// guest memory at `out`, with `io_size` carrying the
    /// caller's buffer size in and the value size out.
    /// Returns an OSStatus.
    pub fn get_property(
        &mut self,
        mem: &mut dyn GuestMem,
        property: u32,
        scope: u32,
        element: u32,
        out: u64,
        io_size: &mut u32,
    ) -> i32 {
        let status = self.get_property_inner(mem, property, scope, element, out, io_size);
        if status != 0 {
            self.last_error = status;
        }
        status
    }

    fn get_property_inner(
        &self,
        mem: &mut dyn GuestMem,
        property: u32,
        scope: u32,
        element: u32,
        out: u64,
        io_size: &mut u32,
    ) -> i32 {
        match property {
            PROPERTY_MAXIMUM_FRAMES_PER_SLICE => {
                if scope != SCOPE_GLOBAL {
                    return ERR_INVALID_SCOPE;
                }
                if element != 0 {
                    return ERR_INVALID_ELEMENT;
                }
                if *io_size < 4 {
                    return ERR_INVALID_PROPERTY_VALUE;
                }
                if mem
                    .write(out, &self.max_frames_per_slice.to_le_bytes())
                    .is_err()
                {
                    return ERR_INVALID_PROPERTY_VALUE;
                }
                *io_size = 4;
                0
            }
            PROPERTY_STREAM_FORMAT => {
                if scope != SCOPE_INPUT && scope != SCOPE_OUTPUT {
                    return ERR_INVALID_SCOPE;
                }
                if *io_size < ASBD_SIZE as u32 {
                    return ERR_INVALID_PROPERTY_VALUE;
                }
                if mem.write(out, &self.format_asbd()).is_err() {
                    return ERR_INVALID_PROPERTY_VALUE;
                }
                *io_size = ASBD_SIZE as u32;
                0
            }
            PROPERTY_SET_RENDER_CALLBACK => ERR_PROPERTY_NOT_WRITABLE,
            _ => ERR_INVALID_PROPERTY,
        }
    }

    /// `AudioUnitSetProperty`: read the property value from
    /// guest memory at `data`. Returns an OSStatus.
    pub fn set_property(
        &mut self,
        mem: &dyn GuestMem,
        property: u32,
        scope: u32,
        element: u32,
        data: u64,
        size: u32,
    ) -> i32 {
        let status = self.set_property_inner(mem, property, scope, element, data, size);
        if status != 0 {
            self.last_error = status;
        }
        status
    }

    fn set_property_inner(
        &mut self,
        mem: &dyn GuestMem,
        property: u32,
        scope: u32,
        element: u32,
        data: u64,
        size: u32,
    ) -> i32 {
        match property {
            PROPERTY_MAXIMUM_FRAMES_PER_SLICE => {
                if scope != SCOPE_GLOBAL {
                    return ERR_INVALID_SCOPE;
                }
                if element != 0 {
                    return ERR_INVALID_ELEMENT;
                }
                if size < 4 {
                    return ERR_INVALID_PROPERTY_VALUE;
                }
                let Ok(value) = read_u32(mem, data) else {
                    return ERR_INVALID_PROPERTY_VALUE;
                };
                // Never store 0: a later get would report the
                // broken-hardware value this property exists
                // to avoid.
                if value == 0 {
                    return ERR_INVALID_PROPERTY_VALUE;
                }
                self.max_frames_per_slice = value;
                0
            }
            PROPERTY_STREAM_FORMAT => {
                if scope != SCOPE_INPUT && scope != SCOPE_OUTPUT {
                    return ERR_INVALID_SCOPE;
                }
                if size < ASBD_SIZE as u32 {
                    return ERR_INVALID_PROPERTY_VALUE;
                }
                let Ok(bytes) = mem.read(data, ASBD_SIZE) else {
                    return ERR_INVALID_PROPERTY_VALUE;
                };
                match parse_asbd(&bytes) {
                    Ok(format) => {
                        self.format = format;
                        0
                    }
                    Err(_) => ERR_FORMAT_NOT_SUPPORTED,
                }
            }
            PROPERTY_SET_RENDER_CALLBACK => {
                if scope != SCOPE_INPUT {
                    return ERR_INVALID_SCOPE;
                }
                if size < CALLBACK_STRUCT_SIZE as u32 {
                    return ERR_INVALID_PROPERTY_VALUE;
                }
                let (Ok(proc), Ok(ref_con)) = (read_u64(mem, data), read_u64(mem, data + 8)) else {
                    return ERR_INVALID_PROPERTY_VALUE;
                };
                self.guest_callback = if proc == 0 {
                    None
                } else {
                    Some(GuestRenderCallback { proc, ref_con })
                };
                0
            }
            _ => ERR_INVALID_PROPERTY,
        }
    }

    fn format_asbd(&self) -> [u8; ASBD_SIZE] {
        let mut out = [0u8; ASBD_SIZE];
        let bytes_per_sample = self.format.sample.bytes_per_sample() as u32;
        let channels = self.format.channels as u32;
        let bytes_per_frame = if self.format.interleaved {
            bytes_per_sample * channels
        } else {
            bytes_per_sample
        };
        // AudioFormatFlags: float=1, signed-integer=4,
        // packed=8, non-interleaved=32.
        let mut flags = 8u32;
        if self.format.sample == SampleFormat::F32 {
            flags |= 1;
        } else {
            flags |= 4;
        }
        if !self.format.interleaved {
            flags |= 32;
        }
        out[0..8].copy_from_slice(&(self.format.sample_rate as f64).to_le_bytes());
        out[8..12].copy_from_slice(&avfoundation::pcm_format::FORMAT_ID_LPCM.to_le_bytes());
        out[12..16].copy_from_slice(&flags.to_le_bytes());
        out[16..20].copy_from_slice(&bytes_per_frame.to_le_bytes());
        out[20..24].copy_from_slice(&1u32.to_le_bytes());
        out[24..28].copy_from_slice(&bytes_per_frame.to_le_bytes());
        out[28..32].copy_from_slice(&channels.to_le_bytes());
        out[32..36].copy_from_slice(&(bytes_per_sample * 8).to_le_bytes());
        out
    }

    /// Parse and validate the guest `AudioBufferList` at
    /// `addr` for a slice of `frames` in this unit's format.
    /// Every descriptor is checked (count, channels, capacity,
    /// non-null data) and both ends of each buffer are probed
    /// readable before anything is written, so a malformed
    /// list is refused whole instead of half-silenced.
    fn parse_buffer_list(
        &self,
        mem: &dyn GuestMem,
        addr: u64,
        frames: u32,
    ) -> Result<Vec<AudioBufferDesc>, PullError> {
        let count = read_u32(mem, addr)?;
        let channels = self.format.channels as u32;
        let (expected_buffers, expected_channels) = if self.format.interleaved {
            (1, channels)
        } else {
            (channels, 1)
        };
        if count != expected_buffers {
            return Err(PullError::BufferShape {
                expected: format!("{expected_buffers} buffer(s)"),
                actual: format!("{count} buffer(s)"),
            });
        }
        let bytes_per_sample = self.format.sample.bytes_per_sample();
        let slice_bytes = frames as usize * bytes_per_sample * expected_channels as usize;
        let mut buffers = Vec::with_capacity(count as usize);
        for i in 0..count {
            let desc = addr + BUFFER_LIST_HEADER + i as u64 * BUFFER_DESC_SIZE;
            let buf_channels = read_u32(mem, desc)?;
            let data_byte_size = read_u32(mem, desc + 4)?;
            let data = read_u64(mem, desc + 8)?;
            if buf_channels != expected_channels {
                return Err(PullError::BufferShape {
                    expected: format!("buffer {i} with {expected_channels} channel(s)"),
                    actual: format!("buffer {i} with {buf_channels} channel(s)"),
                });
            }
            if (data_byte_size as usize) < slice_bytes || (frames > 0 && data == 0) {
                return Err(PullError::BufferTooSmall {
                    buffer: i as usize,
                    needed: slice_bytes,
                    capacity: data_byte_size as usize,
                });
            }
            if frames > 0 {
                // Probe both ends: a buffer that runs off the
                // guest mapping refuses here, before the
                // silence fill writes anything.
                mem.read(data, 1)?;
                mem.read(data + slice_bytes as u64 - 1, 1)
                    .map_err(|_| PullError::MemFault { addr: data })?;
            }
            buffers.push(AudioBufferDesc {
                channels: buf_channels,
                data_byte_size,
                data,
                slice_bytes,
            });
        }
        Ok(buffers)
    }

    /// `AudioUnitRender`: silence-fill the guest buffer list,
    /// invoke the registered callback over the silence, and
    /// push a successfully produced slice to the output ring.
    pub fn render(
        &mut self,
        mem: &mut dyn GuestMem,
        action_flags: &mut u32,
        bus: u32,
        frames: u32,
        buffer_list: u64,
    ) -> Result<RenderOutcome, PullError> {
        self.render_with_sink(mem, action_flags, bus, frames, buffer_list, &mut |span| {
            crate::audio_out::mix_tick(&[span]);
        })
    }

    /// [`PullUnit::render`] with the ring push routed to
    /// `sink`, so probes can capture the span instead of
    /// sharing the global ring.
    pub fn render_with_sink(
        &mut self,
        mem: &mut dyn GuestMem,
        action_flags: &mut u32,
        bus: u32,
        frames: u32,
        buffer_list: u64,
        sink: &mut dyn FnMut(AudioSpan),
    ) -> Result<RenderOutcome, PullError> {
        if frames > self.max_frames_per_slice {
            let err = PullError::TooManyFrames {
                frames,
                max: self.max_frames_per_slice,
            };
            self.last_error = err.os_status();
            return Err(err);
        }
        let buffers = self.parse_buffer_list(mem, buffer_list, frames)?;
        // Silence first: whatever the callback does not write
        // is silence, never stale guest memory.
        for buffer in &buffers {
            if buffer.slice_bytes > 0 {
                mem.write(buffer.data, &vec![0u8; buffer.slice_bytes])?;
            }
        }
        self.render_calls += 1;
        self.frames_rendered += frames as u64;
        let mut outcome = RenderOutcome {
            frames_written: frames,
            callback_invoked: false,
            callback_status: 0,
            pushed_to_ring: false,
        };
        let Some(callback) = self.host_callback.as_mut() else {
            return Ok(outcome);
        };
        outcome.callback_invoked = true;
        outcome.callback_status = callback.render(mem, action_flags, bus, frames, &buffers);
        if outcome.callback_status != 0 {
            self.last_error = outcome.callback_status;
            return Ok(outcome);
        }
        // Read the produced slice back and hand it to the
        // ring as an ordinary guest PCM span in the unit's
        // declared format.
        let mut planes: Vec<Vec<u8>> = Vec::with_capacity(buffers.len());
        for buffer in &buffers {
            planes.push(mem.read(buffer.data, buffer.slice_bytes)?);
        }
        let plane_refs: Vec<&[u8]> = planes.iter().map(|p| p.as_slice()).collect();
        let span =
            AudioSpan::from_pcm(self.id, self.format, &plane_refs).map_err(PullError::Pcm)?;
        sink(span);
        outcome.pushed_to_ring = true;
        Ok(outcome)
    }
}

fn parse_asbd(bytes: &[u8]) -> Result<PcmFormat, avfoundation::PcmError> {
    let rate = f64::from_le_bytes(bytes[0..8].try_into().unwrap());
    let format_id = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
    let flags = u32::from_le_bytes(bytes[12..16].try_into().unwrap());
    let channels = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
    let bits = u32::from_le_bytes(bytes[32..36].try_into().unwrap());
    if !(rate > 0.0) || rate > u32::MAX as f64 {
        return Err(avfoundation::PcmError::InvalidSampleRate(0));
    }
    if channels > u16::MAX as u32 {
        return Err(avfoundation::PcmError::UnsupportedChannels(u16::MAX));
    }
    PcmFormat::from_asbd_fields(format_id, flags, bits, channels as u16, rate.round() as u32)
}

/// Clear an `NSError**` out-param on a successful
/// AVAudioSession `error:` setter. Engines that do not
/// pre-nil the pointer read whatever was on the stack as an
/// error and disable audio, so success must write nil
/// explicitly. A null out-param pointer is accepted (the
/// caller asked for no error). Returns whether a write
/// happened. The guest AVFoundation dylib's setters do the
/// same write guest-side; this is the host seam for any
/// future HLE session dispatch.
pub fn clear_error_out(mem: &mut dyn GuestMem, error_ptr: u64) -> Result<bool, PullError> {
    if error_ptr == 0 {
        return Ok(false);
    }
    mem.write(error_ptr, &0u64.to_le_bytes())?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Flat fake guest memory: addresses are offsets into a
    /// byte vec; anything past the end faults.
    struct FakeMem(Vec<u8>);

    impl GuestMem for FakeMem {
        fn read(&self, addr: u64, len: usize) -> Result<Vec<u8>, PullError> {
            let start = addr as usize;
            let end = start.checked_add(len).ok_or(PullError::MemFault { addr })?;
            self.0
                .get(start..end)
                .map(|s| s.to_vec())
                .ok_or(PullError::MemFault { addr })
        }

        fn write(&mut self, addr: u64, bytes: &[u8]) -> Result<(), PullError> {
            let start = addr as usize;
            let end = start
                .checked_add(bytes.len())
                .ok_or(PullError::MemFault { addr })?;
            if end > self.0.len() {
                return Err(PullError::MemFault { addr });
            }
            self.0[start..end].copy_from_slice(bytes);
            Ok(())
        }
    }

    const LIST: u64 = 0x100;
    const LEFT: u64 = 0x400;
    const RIGHT: u64 = 0x800;

    /// Deinterleaved stereo f32 list, buffers pre-filled with
    /// garbage so silence is observable.
    fn stereo_list(frames: u32) -> FakeMem {
        let mut mem = FakeMem(vec![0xAA; 0x2000]);
        let bytes = frames * 4;
        mem.write(LIST, &2u32.to_le_bytes()).unwrap();
        for (i, data) in [LEFT, RIGHT].iter().enumerate() {
            let desc = LIST + BUFFER_LIST_HEADER + i as u64 * BUFFER_DESC_SIZE;
            mem.write(desc, &1u32.to_le_bytes()).unwrap();
            mem.write(desc + 4, &bytes.to_le_bytes()).unwrap();
            mem.write(desc + 8, &data.to_le_bytes()).unwrap();
        }
        mem
    }

    struct FillHalf;
    impl RenderCallback for FillHalf {
        fn render(
            &mut self,
            mem: &mut dyn GuestMem,
            _flags: &mut u32,
            _bus: u32,
            frames: u32,
            buffers: &[AudioBufferDesc],
        ) -> i32 {
            // Write 0.5f32 into the first half of each buffer
            // only; the rest must stay silence.
            let half = (frames / 2) as usize;
            let bytes: Vec<u8> = (0..half).flat_map(|_| 0.5f32.to_le_bytes()).collect();
            for buffer in buffers {
                mem.write(buffer.data, &bytes).unwrap();
            }
            0
        }
    }

    #[test]
    fn render_without_callback_silence_fills_and_pushes_nothing() {
        let mut unit = PullUnit::new(1);
        let mut mem = stereo_list(64);
        let mut flags = 0;
        let mut pushed = 0;
        let outcome = unit
            .render_with_sink(&mut mem, &mut flags, 0, 64, LIST, &mut |_| pushed += 1)
            .unwrap();
        assert_eq!(outcome.frames_written, 64);
        assert!(!outcome.callback_invoked);
        assert!(!outcome.pushed_to_ring);
        assert_eq!(pushed, 0);
        assert!(mem.read(LEFT, 256).unwrap().iter().all(|b| *b == 0));
        assert!(mem.read(RIGHT, 256).unwrap().iter().all(|b| *b == 0));
        // Past the slice the guest's bytes are untouched.
        assert_eq!(mem.read(LEFT + 256, 1).unwrap(), vec![0xAA]);
    }

    #[test]
    fn render_callback_writes_over_silence_and_slice_reaches_sink() {
        let mut unit = PullUnit::new(9);
        unit.set_host_callback(Some(Box::new(FillHalf)));
        let mut mem = stereo_list(64);
        let mut flags = 0;
        let mut spans: Vec<AudioSpan> = Vec::new();
        let outcome = unit
            .render_with_sink(&mut mem, &mut flags, 0, 64, LIST, &mut |span| {
                spans.push(span)
            })
            .unwrap();
        assert!(outcome.callback_invoked);
        assert_eq!(outcome.callback_status, 0);
        assert!(outcome.pushed_to_ring);
        // Guest buffers: first half 0.5, second half silence.
        let left = mem.read(LEFT, 256).unwrap();
        assert_eq!(&left[0..4], &0.5f32.to_le_bytes());
        assert!(left[128..].iter().all(|b| *b == 0));
        // Sink span: interleaved i16 at the unit rate, 0.5
        // full scale in both channels for the written half.
        assert_eq!(spans.len(), 1);
        let span = &spans[0];
        assert_eq!(span.player, 9);
        assert_eq!(span.channels, 2);
        assert_eq!(span.rate, crate::audio_out::OUTPUT_RATE);
        assert_eq!(span.samples.len(), 128);
        assert_eq!(span.samples[0], 16384);
        assert_eq!(span.samples[1], 16384);
        assert_eq!(span.samples[64], 0);
        assert_eq!(unit.frames_rendered(), 64);
    }

    #[test]
    fn render_refuses_out_of_bounds_lists_without_writing() {
        let mut unit = PullUnit::new(1);
        let mut flags = 0;
        // Buffer too small for the slice.
        let mut mem = stereo_list(16);
        let err = unit
            .render_with_sink(&mut mem, &mut flags, 0, 64, LIST, &mut |_| {})
            .unwrap_err();
        assert!(matches!(err, PullError::BufferTooSmall { buffer: 0, .. }));
        assert_eq!(mem.read(LEFT, 1).unwrap(), vec![0xAA], "nothing written");
        // Wrong buffer count for deinterleaved stereo.
        let mut mem = stereo_list(64);
        mem.write(LIST, &1u32.to_le_bytes()).unwrap();
        let err = unit
            .render_with_sink(&mut mem, &mut flags, 0, 64, LIST, &mut |_| {})
            .unwrap_err();
        assert!(matches!(err, PullError::BufferShape { .. }));
        // Null data pointer with frames requested.
        let mut mem = stereo_list(64);
        mem.write(LIST + BUFFER_LIST_HEADER + 8, &0u64.to_le_bytes())
            .unwrap();
        let err = unit
            .render_with_sink(&mut mem, &mut flags, 0, 64, LIST, &mut |_| {})
            .unwrap_err();
        assert!(matches!(err, PullError::BufferTooSmall { .. }));
        // Buffer running off the end of guest memory.
        let mut mem = stereo_list(64);
        let desc = LIST + BUFFER_LIST_HEADER + BUFFER_DESC_SIZE;
        mem.write(desc + 8, &0x1F80u64.to_le_bytes()).unwrap();
        let err = unit
            .render_with_sink(&mut mem, &mut flags, 0, 64, LIST, &mut |_| {})
            .unwrap_err();
        assert!(matches!(err, PullError::MemFault { .. }));
        assert_eq!(mem.read(LEFT, 1).unwrap(), vec![0xAA], "nothing written");
        // List itself unmapped.
        let err = unit
            .render_with_sink(&mut mem, &mut flags, 0, 64, 0x9000, &mut |_| {})
            .unwrap_err();
        assert!(matches!(err, PullError::MemFault { .. }));
        // Slice above the ceiling.
        let err = unit
            .render_with_sink(
                &mut mem,
                &mut flags,
                0,
                MAX_FRAMES_PER_SLICE + 1,
                LIST,
                &mut |_| {},
            )
            .unwrap_err();
        assert_eq!(
            err,
            PullError::TooManyFrames {
                frames: MAX_FRAMES_PER_SLICE + 1,
                max: MAX_FRAMES_PER_SLICE
            }
        );
        assert_eq!(err.os_status(), ERR_TOO_MANY_FRAMES);
        assert_eq!(unit.render_calls(), 0, "refusals are not renders");
    }

    #[test]
    fn maximum_frames_per_slice_reports_4096_and_never_zero() {
        let mut unit = PullUnit::new(1);
        let mut mem = FakeMem(vec![0; 0x100]);
        let mut size = 4u32;
        let status = unit.get_property(
            &mut mem,
            PROPERTY_MAXIMUM_FRAMES_PER_SLICE,
            SCOPE_GLOBAL,
            0,
            0x40,
            &mut size,
        );
        assert_eq!(status, 0);
        assert_eq!(size, 4);
        assert_eq!(read_u32(&mem, 0x40).unwrap(), 4096);
        // Setting 0 is refused; the reported value stays real.
        mem.write(0x50, &0u32.to_le_bytes()).unwrap();
        assert_eq!(
            unit.set_property(
                &mem,
                PROPERTY_MAXIMUM_FRAMES_PER_SLICE,
                SCOPE_GLOBAL,
                0,
                0x50,
                4
            ),
            ERR_INVALID_PROPERTY_VALUE
        );
        assert_eq!(unit.max_frames_per_slice(), 4096);
        // A real set sticks and bounds render.
        mem.write(0x50, &512u32.to_le_bytes()).unwrap();
        assert_eq!(
            unit.set_property(
                &mem,
                PROPERTY_MAXIMUM_FRAMES_PER_SLICE,
                SCOPE_GLOBAL,
                0,
                0x50,
                4
            ),
            0
        );
        assert_eq!(unit.max_frames_per_slice(), 512);
        // Wrong scope / unknown property refuse by status.
        let mut size = 4u32;
        assert_eq!(
            unit.get_property(
                &mut mem,
                PROPERTY_MAXIMUM_FRAMES_PER_SLICE,
                SCOPE_OUTPUT,
                0,
                0x40,
                &mut size
            ),
            ERR_INVALID_SCOPE
        );
        assert_eq!(
            unit.get_property(&mut mem, 9999, SCOPE_GLOBAL, 0, 0x40, &mut size),
            ERR_INVALID_PROPERTY
        );
    }

    #[test]
    fn stream_format_and_render_callback_properties_round_trip() {
        let mut unit = PullUnit::new(1);
        let mut mem = FakeMem(vec![0; 0x200]);
        // Default format reads back as f32 deinterleaved stereo.
        let mut size = ASBD_SIZE as u32;
        assert_eq!(
            unit.get_property(
                &mut mem,
                PROPERTY_STREAM_FORMAT,
                SCOPE_OUTPUT,
                0,
                0x40,
                &mut size
            ),
            0
        );
        let parsed = parse_asbd(&mem.read(0x40, ASBD_SIZE).unwrap()).unwrap();
        assert_eq!(parsed, unit.format());
        // Guest registers a render callback; proc 0 clears it.
        mem.write(0x80, &0xDEAD_0000u64.to_le_bytes()).unwrap();
        mem.write(0x88, &0xBEEFu64.to_le_bytes()).unwrap();
        assert_eq!(
            unit.set_property(&mem, PROPERTY_SET_RENDER_CALLBACK, SCOPE_INPUT, 0, 0x80, 16),
            0
        );
        assert_eq!(
            unit.guest_callback(),
            Some(GuestRenderCallback {
                proc: 0xDEAD_0000,
                ref_con: 0xBEEF
            })
        );
        mem.write(0x80, &0u64.to_le_bytes()).unwrap();
        assert_eq!(
            unit.set_property(&mem, PROPERTY_SET_RENDER_CALLBACK, SCOPE_INPUT, 0, 0x80, 16),
            0
        );
        assert_eq!(unit.guest_callback(), None);
    }

    #[test]
    fn clear_error_out_nils_the_out_param() {
        // Stack garbage in the out-param: success must
        // overwrite it with nil, not leave it for the engine
        // to read as failure.
        let mut mem = FakeMem(vec![0xAA; 0x100]);
        assert!(clear_error_out(&mut mem, 0x40).unwrap());
        assert_eq!(read_u64(&mem, 0x40).unwrap(), 0);
        // Null out-param pointer: accepted, nothing written.
        assert!(!clear_error_out(&mut mem, 0).unwrap());
        // Unmapped out-param faults typed, never panics.
        assert!(matches!(
            clear_error_out(&mut mem, 0x9000),
            Err(PullError::MemFault { .. })
        ));
    }
}
