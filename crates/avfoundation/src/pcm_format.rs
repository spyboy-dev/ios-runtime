//! Guest PCM format conversion: the formats a guest declares in
//! an AudioUnit StreamFormat or AudioQueueNewOutput
//! AudioStreamBasicDescription, converted to the interleaved
//! i16 the output path consumes.
//!
//! Supported guest formats: f32, s16, and s32 samples, mono or
//! stereo, interleaved (one plane) or deinterleaved (one plane
//! per channel, the common AudioUnit render shape), little
//! endian, packed. Anything else is a typed refusal, never a
//! guess: big-endian, non-packed, other bit depths, more than
//! two channels, and non-`lpcm` format ids do not convert.
//!
//! Conversion scales to i16 full scale with clipping (f32
//! beyond ±1.0 and s32 extremes saturate; NaN reads as
//! silence), preserves the channel count, and resamples to a
//! target rate by linear interpolation. Linear is the stated
//! quality: it matches the ring resampler in android-bridge's
//! audio_out, and no anti-alias filter is claimed. Callers
//! feeding tick-sized buffers use [`PcmConverter`], which
//! carries the fractional resample phase across buffers so
//! consecutive spans neither drift nor click at the seam;
//! [`convert_pcm`] is the one-shot form.

use std::fmt;

/// Sample encoding of a guest PCM buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleFormat {
    /// 32-bit float, nominal range -1.0..=1.0.
    F32,
    /// 16-bit signed integer.
    S16,
    /// 32-bit signed integer.
    S32,
}

impl SampleFormat {
    pub fn bytes_per_sample(self) -> usize {
        match self {
            Self::F32 | Self::S32 => 4,
            Self::S16 => 2,
        }
    }
}

/// A guest-declared PCM format. Construct through
/// [`PcmFormat::new`] or [`PcmFormat::from_asbd_fields`] so
/// unsupported shapes are refused at declaration time, not
/// mid-stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PcmFormat {
    pub sample: SampleFormat,
    /// 1 (mono) or 2 (stereo).
    pub channels: u16,
    /// True: one plane, samples alternate by channel.
    /// False: one plane per channel.
    pub interleaved: bool,
    pub sample_rate: u32,
}

/// Why a format or buffer does not convert. Every variant is
/// a refusal the caller can surface; nothing falls back to a
/// guessed interpretation of the bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PcmError {
    UnsupportedChannels(u16),
    InvalidSampleRate(u32),
    InvalidTargetRate(u32),
    /// AudioStreamBasicDescription format id was not `lpcm`.
    UnsupportedFormatId(u32),
    /// Bit depth / float combination with no conversion:
    /// carries (bits_per_channel, is_float).
    UnsupportedSampleFormat {
        bits: u32,
        is_float: bool,
    },
    BigEndian,
    NonPacked,
    /// Plane count does not match the declared layout:
    /// carries (expected, actual).
    PlaneCount {
        expected: usize,
        actual: usize,
    },
    /// A plane's byte length is not a whole number of frames
    /// (interleaved) or samples (deinterleaved), or the
    /// deinterleaved planes disagree on frame count.
    TruncatedPlane {
        plane: usize,
        bytes: usize,
    },
    UnequalPlanes {
        plane: usize,
        frames: usize,
        expected: usize,
    },
}

impl fmt::Display for PcmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedChannels(c) => {
                write!(f, "unsupported PCM channel count {c} (mono/stereo only)")
            }
            Self::InvalidSampleRate(r) => write!(f, "invalid PCM sample rate {r}"),
            Self::InvalidTargetRate(r) => write!(f, "invalid target sample rate {r}"),
            Self::UnsupportedFormatId(id) => {
                write!(f, "unsupported audio format id {id:#010x} (lpcm only)")
            }
            Self::UnsupportedSampleFormat { bits, is_float } => write!(
                f,
                "unsupported PCM sample format: {bits}-bit {}",
                if *is_float { "float" } else { "integer" }
            ),
            Self::BigEndian => write!(f, "big-endian PCM is not converted"),
            Self::NonPacked => write!(f, "non-packed PCM is not converted"),
            Self::PlaneCount { expected, actual } => {
                write!(f, "PCM plane count {actual}, expected {expected}")
            }
            Self::TruncatedPlane { plane, bytes } => {
                write!(f, "PCM plane {plane} has {bytes} bytes, not whole frames")
            }
            Self::UnequalPlanes {
                plane,
                frames,
                expected,
            } => write!(
                f,
                "PCM plane {plane} has {frames} frames, expected {expected}"
            ),
        }
    }
}

impl std::error::Error for PcmError {}

/// `kAudioFormatLinearPCM` ('lpcm').
pub const FORMAT_ID_LPCM: u32 = 0x6c70_636d;
// AudioFormatFlags bits (CoreAudioTypes).
const FLAG_IS_FLOAT: u32 = 1 << 0;
const FLAG_IS_BIG_ENDIAN: u32 = 1 << 1;
const FLAG_IS_SIGNED_INTEGER: u32 = 1 << 2;
const FLAG_IS_PACKED: u32 = 1 << 3;
const FLAG_IS_NON_INTERLEAVED: u32 = 1 << 5;

impl PcmFormat {
    pub fn new(
        sample: SampleFormat,
        channels: u16,
        interleaved: bool,
        sample_rate: u32,
    ) -> Result<Self, PcmError> {
        if !(1..=2).contains(&channels) {
            return Err(PcmError::UnsupportedChannels(channels));
        }
        if sample_rate == 0 {
            return Err(PcmError::InvalidSampleRate(sample_rate));
        }
        Ok(Self {
            sample,
            channels,
            interleaved,
            sample_rate,
        })
    }

    /// Map the fields of an AudioStreamBasicDescription (as
    /// declared to AudioUnit StreamFormat or
    /// AudioQueueNewOutput) onto a convertible format.
    /// `format_flags` is `mFormatFlags`; `bits_per_channel`
    /// is `mBitsPerChannel`.
    pub fn from_asbd_fields(
        format_id: u32,
        format_flags: u32,
        bits_per_channel: u32,
        channels: u16,
        sample_rate: u32,
    ) -> Result<Self, PcmError> {
        if format_id != FORMAT_ID_LPCM {
            return Err(PcmError::UnsupportedFormatId(format_id));
        }
        if format_flags & FLAG_IS_BIG_ENDIAN != 0 {
            return Err(PcmError::BigEndian);
        }
        if format_flags & FLAG_IS_PACKED == 0 {
            return Err(PcmError::NonPacked);
        }
        let is_float = format_flags & FLAG_IS_FLOAT != 0;
        let sample = match (bits_per_channel, is_float) {
            (32, true) => SampleFormat::F32,
            (16, false) if format_flags & FLAG_IS_SIGNED_INTEGER != 0 => SampleFormat::S16,
            (32, false) if format_flags & FLAG_IS_SIGNED_INTEGER != 0 => SampleFormat::S32,
            _ => {
                return Err(PcmError::UnsupportedSampleFormat {
                    bits: bits_per_channel,
                    is_float,
                })
            }
        };
        Self::new(
            sample,
            channels,
            format_flags & FLAG_IS_NON_INTERLEAVED == 0,
            sample_rate,
        )
    }

    /// Planes a buffer in this format must supply.
    pub fn plane_count(&self) -> usize {
        if self.interleaved {
            1
        } else {
            self.channels as usize
        }
    }

    fn frames_in(&self, planes: &[&[u8]]) -> Result<usize, PcmError> {
        let expected = self.plane_count();
        if planes.len() != expected {
            return Err(PcmError::PlaneCount {
                expected,
                actual: planes.len(),
            });
        }
        let bps = self.sample.bytes_per_sample();
        let mut frames = None;
        for (i, plane) in planes.iter().enumerate() {
            let unit = if self.interleaved {
                bps * self.channels as usize
            } else {
                bps
            };
            if plane.len() % unit != 0 {
                return Err(PcmError::TruncatedPlane {
                    plane: i,
                    bytes: plane.len(),
                });
            }
            let n = plane.len() / unit;
            match frames {
                None => frames = Some(n),
                Some(f) if f != n => {
                    return Err(PcmError::UnequalPlanes {
                        plane: i,
                        frames: n,
                        expected: f,
                    })
                }
                _ => {}
            }
        }
        Ok(frames.unwrap_or(0))
    }

    /// One sample scaled to i16 range (not yet rounded or
    /// clipped), read from the plane layout.
    fn sample_f32(&self, planes: &[&[u8]], frame: usize, channel: usize) -> f32 {
        let bps = self.sample.bytes_per_sample();
        let (plane, index) = if self.interleaved {
            (planes[0], frame * self.channels as usize + channel)
        } else {
            (planes[channel], frame)
        };
        let bytes = &plane[index * bps..(index + 1) * bps];
        match self.sample {
            SampleFormat::F32 => {
                let v = f32::from_le_bytes(bytes.try_into().unwrap());
                if v.is_nan() {
                    0.0
                } else {
                    v.clamp(-1.0, 1.0) * i16::MAX as f32
                }
            }
            SampleFormat::S16 => i16::from_le_bytes(bytes.try_into().unwrap()) as f32,
            SampleFormat::S32 => {
                // Full-scale divide: i32::MAX lands just under
                // 32768 and clips to i16::MAX on rounding;
                // i32::MIN is exactly -32768.
                i32::from_le_bytes(bytes.try_into().unwrap()) as f32 / 65536.0
            }
        }
    }
}

/// Stateful converter for a stream of guest buffers in one
/// format: carries the fractional resample phase across
/// buffers. Reset the phase (new converter) when the guest
/// restarts its stream or changes format.
pub struct PcmConverter {
    format: PcmFormat,
    target_rate: u32,
    /// Position of the next output frame within the next
    /// input buffer, in input frames. Negative after a
    /// buffer whose tail the resampler has not reached yet.
    phase: f64,
}

impl PcmConverter {
    pub fn new(format: PcmFormat, target_rate: u32) -> Result<Self, PcmError> {
        if target_rate == 0 {
            return Err(PcmError::InvalidTargetRate(target_rate));
        }
        Ok(Self {
            format,
            target_rate,
            phase: 0.0,
        })
    }

    pub fn format(&self) -> PcmFormat {
        self.format
    }

    pub fn target_rate(&self) -> u32 {
        self.target_rate
    }

    /// Convert one guest buffer to interleaved i16 at the
    /// target rate, channel count preserved. An empty buffer
    /// converts to an empty output and leaves the phase
    /// untouched.
    pub fn convert(&mut self, planes: &[&[u8]]) -> Result<Vec<i16>, PcmError> {
        let in_frames = self.format.frames_in(planes)?;
        if in_frames == 0 {
            return Ok(Vec::new());
        }
        let channels = self.format.channels as usize;
        let step = self.format.sample_rate as f64 / self.target_rate as f64;
        let mut pos = self.phase;
        let mut out = Vec::new();
        // Epsilon: at exact rate ratios (480 frames at
        // 48 kHz -> 441 at 44.1 kHz) float accumulation can
        // land a hair under the end and emit one frame too
        // many per buffer, which the phase carry would then
        // compound into drift.
        while pos < in_frames as f64 - 1e-9 {
            // pos may be negative on the first frame after a
            // seam; that frame is the previous buffer's tail,
            // already emitted there, so clamp to this
            // buffer's first frame rather than extrapolating.
            let clamped = pos.max(0.0);
            let base = clamped.floor() as usize;
            let frac = (clamped - base as f64) as f32;
            let next = (base + 1).min(in_frames - 1);
            for ch in 0..channels {
                let a = self.format.sample_f32(planes, base, ch);
                let b = self.format.sample_f32(planes, next, ch);
                out.push((a + (b - a) * frac).round().clamp(-32768.0, 32767.0) as i16);
            }
            pos += step;
        }
        self.phase = pos - in_frames as f64;
        Ok(out)
    }
}

/// One-shot conversion of a single guest buffer to
/// interleaved i16 at `target_rate`. Streaming callers use
/// [`PcmConverter`] so the resample phase carries.
pub fn convert_pcm(
    format: &PcmFormat,
    planes: &[&[u8]],
    target_rate: u32,
) -> Result<Vec<i16>, PcmError> {
    PcmConverter::new(*format, target_rate)?.convert(planes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f32_bytes(samples: &[f32]) -> Vec<u8> {
        samples.iter().flat_map(|s| s.to_le_bytes()).collect()
    }
    fn s16_bytes(samples: &[i16]) -> Vec<u8> {
        samples.iter().flat_map(|s| s.to_le_bytes()).collect()
    }
    fn s32_bytes(samples: &[i32]) -> Vec<u8> {
        samples.iter().flat_map(|s| s.to_le_bytes()).collect()
    }

    #[test]
    fn f32_stereo_deinterleaved_constant_interleaves_exactly() {
        // The common AudioUnit render shape: one f32 plane
        // per channel. Left constant 0.5, right constant
        // -0.25, same rate in and out: no resample movement.
        let fmt = PcmFormat::new(SampleFormat::F32, 2, false, 44100).unwrap();
        let left = f32_bytes(&[0.5; 8]);
        let right = f32_bytes(&[-0.25; 8]);
        let out = convert_pcm(&fmt, &[&left, &right], 44100).unwrap();
        assert_eq!(out.len(), 16);
        for frame in out.chunks_exact(2) {
            assert_eq!(frame[0], 16384); // 0.5 * 32767 rounds to 16384
            assert_eq!(frame[1], -8192); // -0.25 * 32767 rounds to -8192
        }
    }

    #[test]
    fn f32_stereo_deinterleaved_sine_keeps_channels_apart() {
        let fmt = PcmFormat::new(SampleFormat::F32, 2, false, 44100).unwrap();
        let left: Vec<f32> = (0..441)
            .map(|n| (2.0 * std::f64::consts::PI * 440.0 * n as f64 / 44100.0).sin() as f32 * 0.8)
            .collect();
        let right = vec![0.0f32; 441];
        let (lb, rb) = (f32_bytes(&left), f32_bytes(&right));
        let out = convert_pcm(&fmt, &[&lb, &rb], 44100).unwrap();
        assert_eq!(out.len(), 882);
        assert!(
            out.iter().skip(1).step_by(2).all(|&s| s == 0),
            "right channel silent"
        );
        let peak = out.iter().step_by(2).map(|s| s.abs()).max().unwrap();
        assert!(peak > 25000 && peak <= 26214, "left peak {peak}");
    }

    #[test]
    fn s32_mono_scales_and_clips() {
        let fmt = PcmFormat::new(SampleFormat::S32, 1, true, 48000).unwrap();
        let input = s32_bytes(&[0, 1 << 30, -(1 << 30), i32::MAX, i32::MIN]);
        let out = convert_pcm(&fmt, &[&input], 48000).unwrap();
        assert_eq!(out, vec![0, 16384, -16384, 32767, -32768]);
    }

    #[test]
    fn f32_clips_beyond_full_scale_and_nan_is_silence() {
        let fmt = PcmFormat::new(SampleFormat::F32, 1, true, 44100).unwrap();
        let input = f32_bytes(&[1.0, -1.0, 2.5, -7.0, f32::INFINITY, f32::NAN]);
        let out = convert_pcm(&fmt, &[&input], 44100).unwrap();
        assert_eq!(out, vec![32767, -32767, 32767, -32767, 32767, 0]);
    }

    #[test]
    fn s16_interleaved_stereo_is_identity_at_same_rate() {
        let fmt = PcmFormat::new(SampleFormat::S16, 2, true, 44100).unwrap();
        let samples = [100, -100, 32767, -32768, 0, 12345];
        let input = s16_bytes(&samples);
        assert_eq!(convert_pcm(&fmt, &[&input], 44100).unwrap(), samples);
    }

    #[test]
    fn rate_conversion_frame_counts() {
        // 48 kHz -> 44.1 kHz ring rate: 4800 frames in,
        // exactly 4410 out; constant signal stays constant.
        let fmt = PcmFormat::new(SampleFormat::S16, 1, true, 48000).unwrap();
        let input = s16_bytes(&[1000; 4800]);
        let out = convert_pcm(&fmt, &[&input], 44100).unwrap();
        assert_eq!(out.len(), 4410);
        assert!(out.iter().all(|&s| s == 1000));

        // Upsample 22050 -> 44100 doubles the frame count and
        // linear interpolation lands halfway between steps.
        let fmt = PcmFormat::new(SampleFormat::S16, 1, true, 22050).unwrap();
        let input = s16_bytes(&[0, 1000, 2000, 3000]);
        let out = convert_pcm(&fmt, &[&input], 44100).unwrap();
        assert_eq!(out, vec![0, 500, 1000, 1500, 2000, 2500, 3000, 3000]);
    }

    #[test]
    fn converter_phase_carries_across_buffers() {
        // Ten tick buffers of 480 frames at 48 kHz must
        // produce the same total as one 4800-frame buffer:
        // 4410 frames, no per-buffer rounding drift.
        let fmt = PcmFormat::new(SampleFormat::S16, 1, true, 48000).unwrap();
        let tick = s16_bytes(&[1000; 480]);
        let mut conv = PcmConverter::new(fmt, 44100).unwrap();
        let mut total = 0;
        for _ in 0..10 {
            total += conv.convert(&[&tick]).unwrap().len();
        }
        assert_eq!(total, 4410);
        // Empty buffer is a no-op, phase untouched.
        assert!(conv.convert(&[&[]]).unwrap().is_empty());
    }

    #[test]
    fn refusals_are_typed() {
        assert_eq!(
            PcmFormat::new(SampleFormat::F32, 3, true, 44100),
            Err(PcmError::UnsupportedChannels(3))
        );
        assert_eq!(
            PcmFormat::new(SampleFormat::F32, 0, true, 44100),
            Err(PcmError::UnsupportedChannels(0))
        );
        assert_eq!(
            PcmFormat::new(SampleFormat::F32, 2, true, 0),
            Err(PcmError::InvalidSampleRate(0))
        );
        let fmt = PcmFormat::new(SampleFormat::F32, 2, false, 44100).unwrap();
        let plane = f32_bytes(&[0.0; 4]);
        // Deinterleaved stereo needs two planes.
        assert_eq!(
            convert_pcm(&fmt, &[&plane], 44100),
            Err(PcmError::PlaneCount {
                expected: 2,
                actual: 1
            })
        );
        // Planes disagreeing on frame count.
        let short = f32_bytes(&[0.0; 3]);
        assert_eq!(
            convert_pcm(&fmt, &[&plane, &short], 44100),
            Err(PcmError::UnequalPlanes {
                plane: 1,
                frames: 3,
                expected: 4
            })
        );
        // Truncated plane: 6 bytes is not whole f32 samples.
        assert_eq!(
            convert_pcm(&fmt, &[&plane, &[0u8; 6]], 44100),
            Err(PcmError::TruncatedPlane { plane: 1, bytes: 6 })
        );
        assert_eq!(
            convert_pcm(&fmt, &[&plane, &plane], 0),
            Err(PcmError::InvalidTargetRate(0))
        );
    }

    #[test]
    fn asbd_fields_map_and_refuse() {
        // AudioUnit canonical: lpcm, float+packed+non-interleaved,
        // 32-bit, stereo, 44.1 kHz.
        let flags = FLAG_IS_FLOAT | FLAG_IS_PACKED | FLAG_IS_NON_INTERLEAVED;
        let fmt = PcmFormat::from_asbd_fields(FORMAT_ID_LPCM, flags, 32, 2, 44100).unwrap();
        assert_eq!(
            fmt,
            PcmFormat::new(SampleFormat::F32, 2, false, 44100).unwrap()
        );
        // AudioQueue typical: signed packed interleaved s16.
        let flags = FLAG_IS_SIGNED_INTEGER | FLAG_IS_PACKED;
        let fmt = PcmFormat::from_asbd_fields(FORMAT_ID_LPCM, flags, 16, 2, 48000).unwrap();
        assert_eq!(
            fmt,
            PcmFormat::new(SampleFormat::S16, 2, true, 48000).unwrap()
        );
        // Refusals: compressed id, big-endian, non-packed,
        // 24-bit, unsigned, float64.
        assert_eq!(
            PcmFormat::from_asbd_fields(0x6161_6320, flags, 16, 2, 44100),
            Err(PcmError::UnsupportedFormatId(0x6161_6320))
        );
        assert_eq!(
            PcmFormat::from_asbd_fields(FORMAT_ID_LPCM, flags | FLAG_IS_BIG_ENDIAN, 16, 2, 44100),
            Err(PcmError::BigEndian)
        );
        assert_eq!(
            PcmFormat::from_asbd_fields(FORMAT_ID_LPCM, FLAG_IS_SIGNED_INTEGER, 16, 2, 44100),
            Err(PcmError::NonPacked)
        );
        assert_eq!(
            PcmFormat::from_asbd_fields(FORMAT_ID_LPCM, flags, 24, 2, 44100),
            Err(PcmError::UnsupportedSampleFormat {
                bits: 24,
                is_float: false
            })
        );
        assert_eq!(
            PcmFormat::from_asbd_fields(FORMAT_ID_LPCM, FLAG_IS_PACKED, 16, 2, 44100),
            Err(PcmError::UnsupportedSampleFormat {
                bits: 16,
                is_float: false
            })
        );
        assert_eq!(
            PcmFormat::from_asbd_fields(
                FORMAT_ID_LPCM,
                FLAG_IS_FLOAT | FLAG_IS_PACKED,
                64,
                2,
                44100
            ),
            Err(PcmError::UnsupportedSampleFormat {
                bits: 64,
                is_float: true
            })
        );
    }
}
