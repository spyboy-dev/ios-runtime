//! AudioFile / ExtAudioFile read core (AudioToolbox).
//!
//! Pure core only: open a sound file from bytes or a path, report
//! its format, read interleaved i16 frames with position
//! tracking, seek. Decoding goes through the same container
//! paths as system sounds (WAV/AIFF/AIFC/CAF; lpcm, ima4, G.711),
//! so the format report names the codec actually found.
//!
//! Not wired in this slice: guest dispatch for
//! `AudioFileOpenURL`/`ExtAudioFileOpenURL` and friends (the
//! bridge calls this core later), `AudioConverter`, writing, and
//! non-i16 client formats or sample-rate conversion — the client
//! format is fixed interleaved i16 at the file's own rate and
//! channel count.

use crate::audio_codecs::AudioCodec;
use crate::system_sounds::{decode_sound_bytes_detailed, DecodedAudio, SystemSoundError};
use std::fmt;
use std::path::Path;

#[derive(Debug, PartialEq)]
pub enum AudioFileError {
    /// Container/codec decode refused or failed.
    Decode(SystemSoundError),
    /// Seek target past the last frame.
    SeekPastEnd {
        frame: u64,
        frames: u64,
    },
    Io(String),
}

impl fmt::Display for AudioFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decode(e) => write!(f, "audio file decode error: {e}"),
            Self::SeekPastEnd { frame, frames } => {
                write!(f, "seek to frame {frame} past end ({frames} frames)")
            }
            Self::Io(m) => write!(f, "audio file io error: {m}"),
        }
    }
}

impl std::error::Error for AudioFileError {}

impl From<SystemSoundError> for AudioFileError {
    fn from(e: SystemSoundError) -> Self {
        Self::Decode(e)
    }
}

type Result<T> = std::result::Result<T, AudioFileError>;

/// What `AudioFileGetProperty(kAudioFilePropertyDataFormat)` and
/// the frame-count property answer from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioFileFormat {
    pub sample_rate: u32,
    pub channels: u16,
    /// Total frames in the file.
    pub frames: u64,
    pub codec: AudioCodec,
}

impl AudioFileFormat {
    pub fn duration(&self) -> f64 {
        if self.sample_rate == 0 {
            0.0
        } else {
            self.frames as f64 / self.sample_rate as f64
        }
    }
}

/// An opened audio file: decoded interleaved i16 plus a read
/// position in frames.
#[derive(Debug, Clone)]
pub struct AudioFile {
    audio: DecodedAudio,
    codec: AudioCodec,
    position_frames: usize,
}

impl AudioFile {
    /// AudioFileOpen over in-memory file bytes.
    pub fn open_bytes(bytes: &[u8]) -> Result<Self> {
        let decoded = decode_sound_bytes_detailed(bytes)?;
        Ok(Self {
            audio: decoded.audio,
            codec: decoded.codec,
            position_frames: 0,
        })
    }

    /// AudioFileOpenURL over a file path.
    pub fn open_path(path: &Path) -> Result<Self> {
        let bytes = std::fs::read(path).map_err(|e| AudioFileError::Io(e.to_string()))?;
        Self::open_bytes(&bytes)
    }

    pub fn format(&self) -> AudioFileFormat {
        AudioFileFormat {
            sample_rate: self.audio.sample_rate,
            channels: self.audio.channels,
            frames: self.audio.frames() as u64,
            codec: self.codec,
        }
    }

    /// Current read position, in frames (ExtAudioFileTell).
    pub fn tell_frame(&self) -> u64 {
        self.position_frames as u64
    }

    pub fn remaining_frames(&self) -> u64 {
        (self.audio.frames() - self.position_frames) as u64
    }

    /// ExtAudioFileSeek: move the read position. Seeking to the
    /// exact end is legal (reads then return zero frames); past
    /// it is a typed refusal and the position does not move.
    pub fn seek_frame(&mut self, frame: u64) -> Result<()> {
        let frames = self.audio.frames() as u64;
        if frame > frames {
            return Err(AudioFileError::SeekPastEnd { frame, frames });
        }
        self.position_frames = frame as usize;
        Ok(())
    }

    pub fn rewind(&mut self) {
        self.position_frames = 0;
    }

    /// Read up to `max_frames` interleaved i16 frames, advancing
    /// the position by what was read. Fewer at end of file, zero
    /// when already there.
    pub fn read_frames(&mut self, max_frames: usize) -> &[i16] {
        let channels = self.audio.channels as usize;
        let start = self.position_frames;
        let count = max_frames.min(self.audio.frames() - start);
        self.position_frames += count;
        &self.audio.samples[start * channels..(start + count) * channels]
    }

    /// ExtAudioFileRead shape: fill `out` (interleaved i16) and
    /// return frames read. A trailing partial frame in `out` is
    /// left untouched.
    pub fn read_frames_into(&mut self, out: &mut [i16]) -> usize {
        let channels = self.audio.channels as usize;
        let want = out.len() / channels;
        let start = self.position_frames;
        let count = want.min(self.audio.frames() - start);
        out[..count * channels]
            .copy_from_slice(&self.audio.samples[start * channels..(start + count) * channels]);
        self.position_frames += count;
        count
    }
}

/// ExtAudioFile: an `AudioFile` read through a fixed client
/// format — interleaved i16 at the file's rate/channels (the
/// only client format this core serves; see module docs).
#[derive(Debug, Clone)]
pub struct ExtAudioFile {
    file: AudioFile,
}

impl ExtAudioFile {
    pub fn open_bytes(bytes: &[u8]) -> Result<Self> {
        Ok(Self {
            file: AudioFile::open_bytes(bytes)?,
        })
    }

    pub fn open_path(path: &Path) -> Result<Self> {
        Ok(Self {
            file: AudioFile::open_path(path)?,
        })
    }

    /// kExtAudioFileProperty_FileDataFormat.
    pub fn file_format(&self) -> AudioFileFormat {
        self.file.format()
    }

    /// kExtAudioFileProperty_ClientDataFormat as served here:
    /// lpcm i16 interleaved, file rate and channels.
    pub fn client_format(&self) -> AudioFileFormat {
        AudioFileFormat {
            codec: AudioCodec::Lpcm,
            ..self.file.format()
        }
    }

    pub fn tell_frame(&self) -> u64 {
        self.file.tell_frame()
    }

    pub fn remaining_frames(&self) -> u64 {
        self.file.remaining_frames()
    }

    pub fn seek_frame(&mut self, frame: u64) -> Result<()> {
        self.file.seek_frame(frame)
    }

    pub fn read_frames(&mut self, max_frames: usize) -> &[i16] {
        self.file.read_frames(max_frames)
    }

    pub fn read_frames_into(&mut self, out: &mut [i16]) -> usize {
        self.file.read_frames_into(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio_codecs::{encode_g711_sample, encode_ima4};

    /// CAF ima4 fixture: mono sine, 4 packets, pakt trimming the
    /// valid count to 200 of 256 packet frames.
    fn caf_ima4_bytes() -> (Vec<u8>, Vec<i16>) {
        let input: Vec<i16> = (0..256)
            .map(|n| (12_000.0 * (2.0 * std::f64::consts::PI * n as f64 / 32.0).sin()) as i16)
            .collect();
        let payload = encode_ima4(&input, 1);
        let mut desc = Vec::new();
        desc.extend_from_slice(&22050f64.to_be_bytes());
        desc.extend_from_slice(b"ima4");
        desc.extend_from_slice(&0u32.to_be_bytes()); // flags
        desc.extend_from_slice(&34u32.to_be_bytes()); // bytes per packet
        desc.extend_from_slice(&64u32.to_be_bytes()); // frames per packet
        desc.extend_from_slice(&1u32.to_be_bytes()); // channels
        desc.extend_from_slice(&0u32.to_be_bytes()); // bits per channel
        let mut pakt = Vec::new();
        pakt.extend_from_slice(&4i64.to_be_bytes()); // packets
        pakt.extend_from_slice(&200i64.to_be_bytes()); // valid frames
        pakt.extend_from_slice(&0i32.to_be_bytes()); // priming
        pakt.extend_from_slice(&0i32.to_be_bytes()); // remainder
        let mut data = Vec::new();
        data.extend_from_slice(&0u32.to_be_bytes());
        data.extend_from_slice(&payload);
        let mut b = Vec::new();
        b.extend_from_slice(b"caff");
        b.extend_from_slice(&1u16.to_be_bytes());
        b.extend_from_slice(&0u16.to_be_bytes());
        for (id, chunk) in [(b"desc", &desc), (b"pakt", &pakt), (b"data", &data)] {
            b.extend_from_slice(id);
            b.extend_from_slice(&(chunk.len() as i64).to_be_bytes());
            b.extend_from_slice(chunk);
        }
        (b, input)
    }

    #[test]
    fn audio_file_reports_ima4_format_and_reads_with_position() {
        let (bytes, input) = caf_ima4_bytes();
        let mut file = AudioFile::open_bytes(&bytes).unwrap();
        let format = file.format();
        assert_eq!(format.sample_rate, 22050);
        assert_eq!(format.channels, 1);
        assert_eq!(format.codec, AudioCodec::Ima4);
        assert_eq!(format.frames, 200); // pakt trims 256 packet frames
        assert!((format.duration() - 200.0 / 22050.0).abs() < 1e-12);

        assert_eq!(file.tell_frame(), 0);
        let first = file.read_frames(64).to_vec();
        assert_eq!(first.len(), 64);
        assert_eq!(file.tell_frame(), 64);
        assert_eq!(file.remaining_frames(), 136);
        let max_err = input[..64]
            .iter()
            .zip(&first)
            .map(|(a, b)| (*a as i32 - *b as i32).abs())
            .max()
            .unwrap();
        assert!(max_err < 1_000, "max_err {max_err}");

        // Read past the end: short read, then zero.
        let rest = file.read_frames(1_000).to_vec();
        assert_eq!(rest.len(), 136);
        assert_eq!(file.read_frames(10).len(), 0);
        assert_eq!(file.remaining_frames(), 0);

        // Seek back and re-read the same frames.
        file.seek_frame(64).unwrap();
        assert_eq!(file.read_frames(136), rest.as_slice());
        // Seek to exact end is legal; past it refuses in place.
        file.seek_frame(200).unwrap();
        assert_eq!(file.read_frames(1).len(), 0);
        assert!(matches!(
            file.seek_frame(201),
            Err(AudioFileError::SeekPastEnd {
                frame: 201,
                frames: 200
            })
        ));
        assert_eq!(file.tell_frame(), 200);
        file.rewind();
        assert_eq!(file.tell_frame(), 0);
    }

    #[test]
    fn ext_audio_file_client_format_is_i16_and_read_into_fills() {
        let (bytes, _) = caf_ima4_bytes();
        let mut file = ExtAudioFile::open_bytes(&bytes).unwrap();
        assert_eq!(file.file_format().codec, AudioCodec::Ima4);
        let client = file.client_format();
        assert_eq!(client.codec, AudioCodec::Lpcm);
        assert_eq!(client.sample_rate, 22050);
        assert_eq!(client.channels, 1);
        assert_eq!(client.frames, 200);

        let mut out = [0i16; 50];
        assert_eq!(file.read_frames_into(&mut out), 50);
        assert_eq!(file.tell_frame(), 50);
        assert!(out.iter().any(|&s| s != 0));
        // Short final fill reports the real count.
        let mut big = vec![0i16; 1_000];
        assert_eq!(file.read_frames_into(&mut big), 150);
        assert_eq!(file.read_frames_into(&mut big), 0);
    }

    #[test]
    fn audio_file_open_refusals_are_typed() {
        assert!(matches!(
            AudioFile::open_bytes(b"ID3\x03\x00not audio"),
            Err(AudioFileError::Decode(SystemSoundError::UnsupportedFormat(
                _
            )))
        ));
        let missing = std::env::temp_dir().join("ios-runtime-no-such-audio-file.caf");
        assert!(matches!(
            AudioFile::open_path(&missing),
            Err(AudioFileError::Io(_))
        ));
    }

    #[test]
    fn audio_file_reads_g711_wav_with_codec_report() {
        // WAVE tag 7 (mu-law), mono 8000 Hz, known samples.
        let input: Vec<i16> = vec![0, 8, -8, 32_124, -32_124, 1_000, -1_000, 0];
        let encoded: Vec<u8> = input
            .iter()
            .map(|&s| encode_g711_sample(s, AudioCodec::MuLaw))
            .collect();
        let mut b = Vec::new();
        b.extend_from_slice(b"RIFF");
        b.extend_from_slice(&(36 + encoded.len() as u32).to_le_bytes());
        b.extend_from_slice(b"WAVEfmt ");
        b.extend_from_slice(&16u32.to_le_bytes());
        b.extend_from_slice(&7u16.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&8000u32.to_le_bytes());
        b.extend_from_slice(&8000u32.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&8u16.to_le_bytes());
        b.extend_from_slice(b"data");
        b.extend_from_slice(&(encoded.len() as u32).to_le_bytes());
        b.extend_from_slice(&encoded);

        let mut file = AudioFile::open_bytes(&b).unwrap();
        let format = file.format();
        assert_eq!(format.codec, AudioCodec::MuLaw);
        assert_eq!(format.sample_rate, 8000);
        assert_eq!(format.frames, 8);
        // Table values come back exact; 1000 lands on its step.
        let read = file.read_frames(8).to_vec();
        assert_eq!(&read[..5], &input[..5]);
        assert!((read[5] as i32 - 1_000).abs() <= 64);
        assert!((read[6] as i32 + 1_000).abs() <= 64);
        assert_eq!(read[7], 0);
    }
}
