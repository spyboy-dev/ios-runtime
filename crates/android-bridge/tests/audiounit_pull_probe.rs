//! Round 85 probe: AudioUnit pull core over the real
//! `audio_out` ring, plus the no-drop-under-contention
//! property of the PCM push path.
//!
//! The silence class this guards: PCM pushes that
//! `try_lock` a lock shared with frame compositing silently
//! drop samples under contention. Our push path takes
//! `audio_out`'s own mutex with a blocking lock (there is
//! no `try_lock` in the crate), so concurrent producers
//! queue instead of dropping. This probe hammers the ring
//! from many producer threads at once and asserts every
//! frame landed: pushed == produced, dropped == 0.
//!
//! One test function: the ring is a process-global, and
//! this binary owns it.

use android_bridge::audio_out::{self, AudioSpan};
use android_bridge::audiounit_pull::{
    AudioBufferDesc, GuestMem, PullError, PullUnit, RenderCallback,
    PROPERTY_MAXIMUM_FRAMES_PER_SLICE, SCOPE_GLOBAL,
};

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

struct Constant;
impl RenderCallback for Constant {
    fn render(
        &mut self,
        mem: &mut dyn GuestMem,
        _flags: &mut u32,
        _bus: u32,
        frames: u32,
        buffers: &[AudioBufferDesc],
    ) -> i32 {
        let bytes: Vec<u8> = (0..frames).flat_map(|_| 0.25f32.to_le_bytes()).collect();
        for buffer in buffers {
            mem.write(buffer.data, &bytes).unwrap();
        }
        0
    }
}

#[test]
fn pull_render_reaches_ring_and_pushes_never_drop_under_contention() {
    audio_out::reset();

    // --- Pull render into the real ring ---
    let list: u64 = 0x100;
    let frames = 441u32;
    let mut mem = FakeMem(vec![0xAA; 0x4000]);
    mem.write(list, &2u32.to_le_bytes()).unwrap();
    for (i, data) in [0x400u64, 0x1000].iter().enumerate() {
        let desc = list + 8 + i as u64 * 16;
        mem.write(desc, &1u32.to_le_bytes()).unwrap();
        mem.write(desc + 4, &(frames * 4).to_le_bytes()).unwrap();
        mem.write(desc + 8, &data.to_le_bytes()).unwrap();
    }
    let mut unit = PullUnit::new(85);
    unit.set_host_callback(Some(Box::new(Constant)));
    // MaximumFramesPerSlice reports 4096 through guest memory.
    let mut size = 4u32;
    assert_eq!(
        unit.get_property(
            &mut mem,
            PROPERTY_MAXIMUM_FRAMES_PER_SLICE,
            SCOPE_GLOBAL,
            0,
            0x2000,
            &mut size
        ),
        0
    );
    assert_eq!(
        u32::from_le_bytes(mem.read(0x2000, 4).unwrap()[..4].try_into().unwrap()),
        4096
    );
    let mut flags = 0;
    let outcome = unit.render(&mut mem, &mut flags, 0, frames, list).unwrap();
    assert!(outcome.callback_invoked && outcome.pushed_to_ring);
    assert_eq!(outcome.frames_written, frames);
    let stats = audio_out::stats();
    assert_eq!(stats.frames_pushed, frames as u64);
    assert_eq!(stats.dropped_frames, 0);
    let mut out = vec![0i16; frames as usize * 2];
    audio_out::pull_pcm(&mut out);
    // 0.25 full scale in both channels, whole slice.
    assert!(
        out.iter().all(|s| *s == 8192),
        "ring slice is the callback's"
    );

    // --- No drop under contention ---
    // 8 producers x 100 ticks x 100 mono frames at the
    // output rate = 80,000 frames, under the 88,200-frame
    // ring, pushed concurrently with no consumer. A
    // try_lock-drop path would lose frames here; the
    // blocking own-mutex path queues and lands every one.
    audio_out::reset();
    let producers: Vec<_> = (0..8u64)
        .map(|p| {
            std::thread::spawn(move || {
                for _ in 0..100 {
                    audio_out::mix_tick(&[AudioSpan {
                        player: 100 + p,
                        samples: vec![1000; 100],
                        channels: 1,
                        rate: audio_out::OUTPUT_RATE,
                    }]);
                }
            })
        })
        .collect();
    for producer in producers {
        producer.join().unwrap();
    }
    let stats = audio_out::stats();
    assert_eq!(stats.frames_pushed, 80_000);
    assert_eq!(stats.dropped_frames, 0);
    assert_eq!(stats.buffered_frames, 80_000);
    // And a concurrent consumer drains exactly what was
    // produced while producers refill: totals conserve.
    // Drain half first so the refill can never hit the
    // ring-full policy regardless of thread scheduling;
    // this phase proves lock contention drops nothing, not
    // ring capacity.
    let mut pre = vec![0i16; 40_000 * 2];
    assert_eq!(audio_out::pull_pcm(&mut pre), 40_000);
    let consumer = std::thread::spawn(|| {
        let mut drained = 0usize;
        let mut out = vec![0i16; 735 * 2];
        for _ in 0..40 {
            drained += audio_out::pull_pcm(&mut out);
        }
        drained
    });
    let producers: Vec<_> = (0..4u64)
        .map(|p| {
            std::thread::spawn(move || {
                for _ in 0..50 {
                    audio_out::mix_tick(&[AudioSpan {
                        player: 200 + p,
                        samples: vec![500; 100],
                        channels: 1,
                        rate: audio_out::OUTPUT_RATE,
                    }]);
                }
            })
        })
        .collect();
    for producer in producers {
        producer.join().unwrap();
    }
    let drained = consumer.join().unwrap();
    assert_eq!(drained, 40 * 735);
    let stats = audio_out::stats();
    assert_eq!(stats.frames_pushed, 80_000 + 20_000);
    assert_eq!(stats.frames_pulled, 40_000 + drained as u64);
    assert_eq!(stats.dropped_frames, 0);
    audio_out::reset();
}
