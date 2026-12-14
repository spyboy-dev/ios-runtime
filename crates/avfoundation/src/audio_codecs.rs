//! Compressed-codec decoders for the container paths in
//! `system_sounds`: Apple IMA4 (IMA ADPCM) and G.711 A-law/mu-law.
//!
//! Behavior reference (research round 86 oracle, semantics only):
//! `.caf`/`.aifc` files from classic iOS apps carry `ima4` — 64
//! samples per channel in a 34-byte packet: a big-endian header
//! word holding the predictor (top 9 bits) and step index (low 7
//! bits), then 32 bytes of ADPCM nibbles, low nibble first.
//! Packets for all channels of one 64-frame block sit side by
//! side. G.711 is one byte per sample in every container.
//!
//! Everything here is bounds-checked: a truncated packet, a step
//! index past the table, or a zero channel count is a typed
//! `SystemSoundError`, never a panic or a partial decode.

use crate::system_sounds::SystemSoundError;

type Result<T> = std::result::Result<T, SystemSoundError>;

/// The codec a decoded file carried, for AudioFile format reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioCodec {
    /// Plain PCM (integer or float) in any container.
    Lpcm,
    /// Apple IMA ADPCM (`ima4` in CAF/AIFC).
    Ima4,
    /// G.711 A-law (CAF/AIFC `alaw`, WAVE tag 6).
    ALaw,
    /// G.711 mu-law (CAF/AIFC `ulaw`, WAVE tag 7).
    MuLaw,
}

impl AudioCodec {
    /// The fourcc AudioToolbox reports for this codec.
    pub fn fourcc(&self) -> &'static [u8; 4] {
        match self {
            Self::Lpcm => b"lpcm",
            Self::Ima4 => b"ima4",
            Self::ALaw => b"alaw",
            Self::MuLaw => b"ulaw",
        }
    }

    /// Bits per channel in the encoded form (0 for IMA4 packets,
    /// matching what CAF `desc` chunks carry for it).
    pub fn encoded_bits_per_channel(&self) -> u32 {
        match self {
            Self::Lpcm => 16,
            Self::Ima4 => 0,
            Self::ALaw | Self::MuLaw => 8,
        }
    }
}

/// Frames one IMA4 packet block holds, per channel.
pub const IMA4_FRAMES_PER_PACKET: usize = 64;
/// Encoded bytes one IMA4 packet holds, per channel.
pub const IMA4_BYTES_PER_PACKET: usize = 34;

/// IMA ADPCM step-size table (89 entries, index 0..=88).
const IMA_STEP_TABLE: [i32; 89] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66,
    73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449,
    494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272,
    2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493,
    10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
];

/// Step-index adjustment per nibble magnitude (low 3 bits).
const IMA_INDEX_TABLE: [i32; 8] = [-1, -1, -1, -1, 2, 4, 6, 8];

/// Decode one ADPCM nibble against running predictor/index state.
fn ima_decode_nibble(predictor: &mut i32, index: &mut i32, nibble: u8) -> i16 {
    let step = IMA_STEP_TABLE[*index as usize];
    let mut diff = step >> 3;
    if nibble & 0b0100 != 0 {
        diff += step;
    }
    if nibble & 0b0010 != 0 {
        diff += step >> 1;
    }
    if nibble & 0b0001 != 0 {
        diff += step >> 2;
    }
    if nibble & 0b1000 != 0 {
        *predictor -= diff;
    } else {
        *predictor += diff;
    }
    *predictor = (*predictor).clamp(i16::MIN as i32, i16::MAX as i32);
    *index = (*index + IMA_INDEX_TABLE[(nibble & 0b0111) as usize]).clamp(0, 88);
    *predictor as i16
}

/// Decode an IMA4 payload (CAF `data` body or AIFC `SSND` body)
/// to interleaved i16. The payload must hold whole 64-frame
/// packet blocks: `channels * 34` bytes each. A partial block or
/// an out-of-range step index is a typed refusal.
pub fn decode_ima4(data: &[u8], channels: u16) -> Result<Vec<i16>> {
    if channels == 0 {
        return Err(SystemSoundError::InvalidChannels(channels));
    }
    let channels = channels as usize;
    let block_bytes = IMA4_BYTES_PER_PACKET * channels;
    if data.len() % block_bytes != 0 {
        return Err(SystemSoundError::Truncated(format!(
            "ima4 payload of {} bytes is not a whole number of {block_bytes}-byte packet blocks",
            data.len()
        )));
    }
    let blocks = data.len() / block_bytes;
    let mut out = vec![0i16; blocks * IMA4_FRAMES_PER_PACKET * channels];
    for block in 0..blocks {
        for channel in 0..channels {
            let packet = &data[(block * channels + channel) * IMA4_BYTES_PER_PACKET..]
                [..IMA4_BYTES_PER_PACKET];
            let header = u16::from_be_bytes([packet[0], packet[1]]);
            let index = (header & 0x007F) as i32;
            if index > 88 {
                return Err(SystemSoundError::InvalidData(format!(
                    "ima4 packet step index {index} past table end 88"
                )));
            }
            // Predictor occupies the header's top 9 bits; the low
            // 7 bits are the index, so the predictor's low 7 bits
            // read as zero.
            let mut predictor = (header & 0xFF80) as i16 as i32;
            let mut index = index;
            let frame_base = block * IMA4_FRAMES_PER_PACKET;
            for i in 0..IMA4_FRAMES_PER_PACKET {
                let byte = packet[2 + i / 2];
                let nibble = if i % 2 == 0 { byte & 0x0F } else { byte >> 4 };
                out[(frame_base + i) * channels + channel] =
                    ima_decode_nibble(&mut predictor, &mut index, nibble);
            }
        }
    }
    Ok(out)
}

/// Decode one G.711 A-law byte to i16 (exact ITU table semantics).
pub fn decode_alaw_sample(byte: u8) -> i16 {
    let v = byte ^ 0x55;
    let sign = v & 0x80 != 0;
    let exponent = (v >> 4) & 0x07;
    let mantissa = (v & 0x0F) as i32;
    let magnitude = if exponent == 0 {
        (mantissa << 4) + 8
    } else {
        ((mantissa << 4) + 0x108) << (exponent - 1)
    };
    if sign {
        magnitude as i16
    } else {
        -(magnitude as i16)
    }
}

/// Decode one G.711 mu-law byte to i16 (exact ITU table semantics).
pub fn decode_ulaw_sample(byte: u8) -> i16 {
    let v = !byte;
    let sign = v & 0x80 != 0;
    let exponent = ((v >> 4) & 0x07) as i32;
    let mantissa = (v & 0x0F) as i32;
    let magnitude = (((mantissa << 3) + 0x84) << exponent) - 0x84;
    if sign {
        -(magnitude as i16)
    } else {
        magnitude as i16
    }
}

/// Decode a G.711 payload (one byte per sample, interleaved) to
/// i16. A trailing partial frame is dropped, matching the packed
/// PCM paths.
pub fn decode_g711(data: &[u8], channels: u16, codec: AudioCodec) -> Result<Vec<i16>> {
    if channels == 0 {
        return Err(SystemSoundError::InvalidChannels(channels));
    }
    let frames = data.len() / channels as usize;
    let mut out = Vec::with_capacity(frames * channels as usize);
    for &byte in &data[..frames * channels as usize] {
        out.push(match codec {
            AudioCodec::ALaw => decode_alaw_sample(byte),
            AudioCodec::MuLaw => decode_ulaw_sample(byte),
            other => {
                return Err(SystemSoundError::UnsupportedCodec(format!(
                    "g711 decode asked for '{}'",
                    String::from_utf8_lossy(other.fourcc())
                )))
            }
        });
    }
    Ok(out)
}

// ---------------------------------------------------------------------
// Test-only encoders: fixtures are built in-test, nothing committed.
// ---------------------------------------------------------------------

/// Encode exactly 64 samples as one IMA4 packet, choosing each
/// nibble greedily against the decoder state so the round trip
/// tracks the input within ADPCM quantization error.
#[cfg(test)]
pub(crate) fn encode_ima4_packet(samples: &[i16]) -> [u8; IMA4_BYTES_PER_PACKET] {
    assert_eq!(samples.len(), IMA4_FRAMES_PER_PACKET);
    // Header predictor carries only the top 9 bits of the first
    // sample; the decoder starts from there. The header step
    // index is the encoder's choice (real encoders carry it over
    // from the previous packet); pick the starting index whose
    // greedy encode tracks this packet best.
    let header_predictor = (samples[0] as u16) & 0xFF80;
    let mut best: Option<(i64, [u8; IMA4_BYTES_PER_PACKET])> = None;
    for start_index in 0..=88i32 {
        let mut predictor = header_predictor as i16 as i32;
        let mut index = start_index;
        let mut packet = [0u8; IMA4_BYTES_PER_PACKET];
        packet[0..2].copy_from_slice(&(header_predictor | start_index as u16).to_be_bytes());
        let mut total_err: i64 = 0;
        for (i, &target) in samples.iter().enumerate() {
            let mut best_nibble = 0u8;
            let mut best_err = i32::MAX;
            let mut best_state = (predictor, index);
            for nibble in 0..16u8 {
                let (mut p, mut ix) = (predictor, index);
                let decoded = ima_decode_nibble(&mut p, &mut ix, nibble) as i32;
                let err = (decoded - target as i32).abs();
                if err < best_err {
                    best_err = err;
                    best_nibble = nibble;
                    best_state = (p, ix);
                }
            }
            (predictor, index) = best_state;
            total_err += best_err as i64;
            if i % 2 == 0 {
                packet[2 + i / 2] |= best_nibble;
            } else {
                packet[2 + i / 2] |= best_nibble << 4;
            }
        }
        if best.as_ref().map_or(true, |(err, _)| total_err < *err) {
            best = Some((total_err, packet));
        }
    }
    best.unwrap().1
}

/// Encode interleaved samples as an IMA4 payload: whole 64-frame
/// blocks, one packet per channel per block. Input frames must be
/// a multiple of 64.
#[cfg(test)]
pub(crate) fn encode_ima4(samples: &[i16], channels: usize) -> Vec<u8> {
    let frames = samples.len() / channels;
    assert_eq!(frames % IMA4_FRAMES_PER_PACKET, 0);
    let mut out = Vec::new();
    for block in 0..frames / IMA4_FRAMES_PER_PACKET {
        for channel in 0..channels {
            let mono: Vec<i16> = (0..IMA4_FRAMES_PER_PACKET)
                .map(|i| samples[(block * IMA4_FRAMES_PER_PACKET + i) * channels + channel])
                .collect();
            out.extend_from_slice(&encode_ima4_packet(&mono));
        }
    }
    out
}

/// Encode one i16 sample as the nearest G.711 byte (brute force
/// over the decode table; test fixtures only).
#[cfg(test)]
pub(crate) fn encode_g711_sample(sample: i16, codec: AudioCodec) -> u8 {
    let mut best = 0u8;
    let mut best_err = i32::MAX;
    for byte in 0..=255u8 {
        let decoded = match codec {
            AudioCodec::ALaw => decode_alaw_sample(byte),
            _ => decode_ulaw_sample(byte),
        } as i32;
        let err = (decoded - sample as i32).abs();
        if err < best_err {
            best_err = err;
            best = byte;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(frames: usize, amplitude: f64) -> Vec<i16> {
        (0..frames)
            .map(|n| {
                (amplitude * (2.0 * std::f64::consts::PI * n as f64 / 32.0).sin()).round() as i16
            })
            .collect()
    }

    #[test]
    fn ima4_round_trip_tracks_sine_within_adpcm_tolerance() {
        let input = sine(64 * 8, 20_000.0);
        let payload = encode_ima4(&input, 1);
        assert_eq!(payload.len(), 8 * IMA4_BYTES_PER_PACKET);
        let decoded = decode_ima4(&payload, 1).unwrap();
        assert_eq!(decoded.len(), input.len());
        let max_err = input
            .iter()
            .zip(&decoded)
            .map(|(a, b)| (*a as i32 - *b as i32).abs())
            .max()
            .unwrap();
        // 4-bit ADPCM on a smooth 20k-amplitude sine: quantization
        // error stays well under 5% of amplitude.
        assert!(max_err < 1_000, "max_err {max_err}");
        let peak = decoded.iter().map(|s| s.unsigned_abs()).max().unwrap();
        assert!(peak > 18_000, "peak {peak}");
    }

    #[test]
    fn ima4_stereo_packets_deinterleave_per_channel() {
        // Left: silence. Right: constant 16384 (header predictor,
        // zero nibbles hold it: step 7, diff 7>>3 = 0).
        let mut payload = Vec::new();
        payload.extend_from_slice(&encode_ima4_packet(&[0; 64]));
        let mut right = [0u8; IMA4_BYTES_PER_PACKET];
        right[0..2].copy_from_slice(&0x4000u16.to_be_bytes());
        payload.extend_from_slice(&right);
        let decoded = decode_ima4(&payload, 2).unwrap();
        assert_eq!(decoded.len(), 128);
        for frame in 0..64 {
            assert_eq!(decoded[frame * 2], 0, "left frame {frame}");
            assert_eq!(decoded[frame * 2 + 1], 16_384, "right frame {frame}");
        }
    }

    #[test]
    fn ima4_header_predictor_and_first_nibbles_are_exact() {
        // Predictor 0, index 88 (step 32767), nibble 7 (positive,
        // full step): diff = 4095 + 32767 + 16383 + 8191 = 61436,
        // clamped to i16 max. Next nibble 15 pulls back down.
        let mut packet = [0u8; IMA4_BYTES_PER_PACKET];
        packet[0..2].copy_from_slice(&88u16.to_be_bytes());
        packet[2] = 0xF7; // low nibble 7 first, then 15
        let decoded = decode_ima4(&packet, 1).unwrap();
        assert_eq!(decoded[0], i16::MAX);
        assert!(decoded[1] < decoded[0]);
    }

    #[test]
    fn ima4_malformed_payloads_are_typed_refusals() {
        // Partial packet block.
        assert!(matches!(
            decode_ima4(&[0u8; 20], 1),
            Err(SystemSoundError::Truncated(_))
        ));
        // Stereo payload missing the second channel's packet.
        assert!(matches!(
            decode_ima4(&[0u8; IMA4_BYTES_PER_PACKET], 2),
            Err(SystemSoundError::Truncated(_))
        ));
        // Step index past the table.
        let mut packet = [0u8; IMA4_BYTES_PER_PACKET];
        packet[0..2].copy_from_slice(&89u16.to_be_bytes());
        assert!(matches!(
            decode_ima4(&packet, 1),
            Err(SystemSoundError::InvalidData(_))
        ));
        // Zero channels.
        assert!(matches!(
            decode_ima4(&[0u8; IMA4_BYTES_PER_PACKET], 0),
            Err(SystemSoundError::InvalidChannels(0))
        ));
        // Empty payload decodes empty (container layer refuses
        // zero frames as EmptyAudio).
        assert_eq!(decode_ima4(&[], 1).unwrap().len(), 0);
    }

    #[test]
    fn g711_known_vectors_decode_exactly() {
        // Mu-law landmarks: silence codes, full scale both signs.
        assert_eq!(decode_ulaw_sample(0xFF), 0);
        assert_eq!(decode_ulaw_sample(0x7F), 0);
        assert_eq!(decode_ulaw_sample(0x80), 32_124);
        assert_eq!(decode_ulaw_sample(0x00), -32_124);
        assert_eq!(decode_ulaw_sample(0xFE), 8);
        assert_eq!(decode_ulaw_sample(0x7E), -8);
        // A-law landmarks.
        assert_eq!(decode_alaw_sample(0xD5), 8);
        assert_eq!(decode_alaw_sample(0x55), -8);
        assert_eq!(decode_alaw_sample(0xAA), 32_256);
        assert_eq!(decode_alaw_sample(0x2A), -32_256);
    }

    #[test]
    fn g711_round_trip_is_exact_on_table_values_and_close_elsewhere() {
        for codec in [AudioCodec::ALaw, AudioCodec::MuLaw] {
            // Every table value re-encodes and decodes exactly.
            for byte in 0..=255u8 {
                let value = match codec {
                    AudioCodec::ALaw => decode_alaw_sample(byte),
                    _ => decode_ulaw_sample(byte),
                };
                let reencoded = encode_g711_sample(value, codec);
                let back = match codec {
                    AudioCodec::ALaw => decode_alaw_sample(reencoded),
                    _ => decode_ulaw_sample(reencoded),
                };
                assert_eq!(back, value, "{codec:?} byte {byte:#04x}");
            }
            // A sine round-trips within one quantization step
            // (largest step near full scale is ~1024).
            let input = sine(512, 24_000.0);
            let encoded: Vec<u8> = input
                .iter()
                .map(|&s| encode_g711_sample(s, codec))
                .collect();
            let decoded = decode_g711(&encoded, 1, codec).unwrap();
            let max_err = input
                .iter()
                .zip(&decoded)
                .map(|(a, b)| (*a as i32 - *b as i32).abs())
                .max()
                .unwrap();
            assert!(max_err <= 512, "{codec:?} max_err {max_err}");
        }
    }

    #[test]
    fn g711_partial_frame_drops_and_bad_codec_refuses() {
        let decoded = decode_g711(&[0xFF, 0x80, 0x00], 2, AudioCodec::MuLaw).unwrap();
        assert_eq!(decoded, vec![0, 32_124]);
        assert!(matches!(
            decode_g711(&[0xFF], 1, AudioCodec::Ima4),
            Err(SystemSoundError::UnsupportedCodec(_))
        ));
        assert!(matches!(
            decode_g711(&[0xFF], 0, AudioCodec::ALaw),
            Err(SystemSoundError::InvalidChannels(0))
        ));
    }
}
