package dev.spyboy.iosruntime;

import android.content.Context;
import android.database.ContentObserver;
import android.media.AudioAttributes;
import android.media.AudioDeviceCallback;
import android.media.AudioDeviceInfo;
import android.media.AudioFormat;
import android.media.AudioManager;
import android.media.AudioTimestamp;
import android.media.AudioTrack;
import android.os.Handler;
import android.os.Looper;
import android.provider.Settings;

import java.nio.ByteBuffer;
import java.nio.ByteOrder;

/**
 * Plays mixed guest audio. A writer thread pulls 44.1 kHz
 * stereo PCM16 from the bridge (nativePullAudio) and writes
 * it to a stream-mode AudioTrack; the track's clock paces
 * playback, and ring shortfalls arrive as silence from the
 * bridge. Start and stop follow the guest session lifecycle:
 * start after a successful IPA load, stop before shutdown.
 *
 * The track primes on demand (first non-silent PCM) and
 * stops when idle: short silence gaps are bridged, then
 * {@link AudioStreamPolicy} drains already-written frames
 * before pausing instead of flushing audible audio, and
 * audible PCM mid-drain appends to the running track.
 * Split PCM frames are retained across pulls. The
 * presentation delay estimate feeds haptic alignment
 * ({@link HapticAligner}).
 *
 * Session volume syncs two ways with Android's STREAM_MUSIC
 * volume through VolumeSync: the guest AVAudioSession volume
 * sets the system stream volume (the single application
 * point; track gain stays 1.0), and Android media-volume
 * changes set the guest session back. This class is the only
 * audio sink owner, so it is the only reporter. The current
 * guest volume applies at start and reapplies on route
 * change. When no AudioManager is available the legacy
 * track-gain path applies the guest volume instead.
 */
public class AudioOutput {
    private static final int SAMPLE_RATE = 44100;
    private static final int CHANNELS = 2;
    private static final int BYTES_PER_FRAME = 4;
    /** 50 ms of audio per pull. */
    private static final int PULL_FRAMES = SAMPLE_RATE / 20;
    /** Silent pulls bridged before draining: 500 ms. */
    private static final int IDLE_WINDOW_PULLS = 10;
    /** Drain polls before stopping anyway (~2 s at pull cadence). */
    private static final int MAX_DRAIN_POLLS = 40;
    /** Session stop drains at most this much queued audio. */
    private static final long STOP_DRAIN_CAP_MILLIS = 300;

    private final RuntimeBridge bridge;
    private final Context context;
    private final VolumeSync sync = new VolumeSync();
    private AudioTrack track;
    private Thread writer;
    private volatile boolean running;
    // Written by start/stopVolumeSync, read by the writer
    // thread and volume callbacks: volatile so a stop
    // nulling it is seen promptly; readers snapshot it
    // into a local before use (see maxStep/applyStep).
    private volatile AudioManager audioManager;
    private final AudioStreamPolicy policy =
            new AudioStreamPolicy(IDLE_WINDOW_PULLS, MAX_DRAIN_POLLS);
    private final AudioStreamPolicy.FrameRetainer retainer =
            new AudioStreamPolicy.FrameRetainer(BYTES_PER_FRAME);
    /** Bytes written since the last flush; writer-owned. */
    private volatile long bytesWritten;
    private volatile boolean trackPlaying;
    private ContentObserver volumeObserver;
    private AudioDeviceCallback deviceCallback;

    public AudioOutput(RuntimeBridge bridge, Context context) {
        this.bridge = bridge;
        this.context = context;
    }

    public synchronized void start() {
        if (running) {
            return;
        }
        int minBuffer = AudioTrack.getMinBufferSize(
                SAMPLE_RATE,
                AudioFormat.CHANNEL_OUT_STEREO,
                AudioFormat.ENCODING_PCM_16BIT);
        int bufferBytes = Math.max(minBuffer, PULL_FRAMES * BYTES_PER_FRAME * 2);
        track = new AudioTrack.Builder()
                .setAudioAttributes(new AudioAttributes.Builder()
                        .setUsage(AudioAttributes.USAGE_MEDIA)
                        .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                        .build())
                .setAudioFormat(new AudioFormat.Builder()
                        .setSampleRate(SAMPLE_RATE)
                        .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                        .setChannelMask(AudioFormat.CHANNEL_OUT_STEREO)
                        .build())
                .setBufferSizeInBytes(bufferBytes)
                .setTransferMode(AudioTrack.MODE_STREAM)
                .build();
        if (track.getState() != AudioTrack.STATE_INITIALIZED) {
            track.release();
            track = null;
            return;
        }
        policy.reset();
        retainer.reset();
        bytesWritten = 0;
        trackPlaying = false;
        running = true;
        // No play() here: the track primes on the first
        // non-silent pull, so a silent guest holds no
        // playing stream.
        startVolumeSync();
        writer = new Thread(this::writeLoop, "iosruntime-audio");
        writer.start();
    }

    public synchronized void stop() {
        running = false;
        stopVolumeSync();
        if (writer != null) {
            try {
                writer.join(500);
            } catch (InterruptedException ignored) {
                Thread.currentThread().interrupt();
            }
            writer = null;
        }
        if (track != null) {
            drainBeforeStop();
            track.pause();
            track.flush();
            track.release();
            track = null;
        }
        trackPlaying = false;
        bytesWritten = 0;
        policy.reset();
        retainer.reset();
    }

    /**
     * Wires the two-way volume sync: initial application of
     * the current guest volume, a settings observer for host
     * media-volume changes, and a device callback that
     * reapplies the guest volume on route change.
     */
    private void startVolumeSync() {
        if (context == null) {
            return;
        }
        Context app = context.getApplicationContext();
        audioManager = (AudioManager) app.getSystemService(Context.AUDIO_SERVICE);
        if (audioManager == null) {
            return;
        }
        // System stream volume is the single application
        // point; the track itself stays at unity gain.
        track.setVolume(1.0f);
        applyStep(audioManager, sync.initialStep(bridge.nativeAudioVolumeMilli(), maxStep(audioManager)));

        Handler handler = new Handler(Looper.getMainLooper());
        volumeObserver = new ContentObserver(handler) {
            @Override
            public void onChange(boolean selfChange) {
                onHostVolumeChanged();
            }
        };
        app.getContentResolver().registerContentObserver(
                Settings.System.CONTENT_URI, true, volumeObserver);

        deviceCallback = new AudioDeviceCallback() {
            @Override
            public void onAudioDevicesAdded(AudioDeviceInfo[] addedDevices) {
                reapplyGuestVolume();
            }

            @Override
            public void onAudioDevicesRemoved(AudioDeviceInfo[] removedDevices) {
                reapplyGuestVolume();
            }
        };
        audioManager.registerAudioDeviceCallback(deviceCallback, handler);
    }

    private void stopVolumeSync() {
        if (context != null && volumeObserver != null) {
            context.getApplicationContext().getContentResolver()
                    .unregisterContentObserver(volumeObserver);
        }
        volumeObserver = null;
        if (audioManager != null && deviceCallback != null) {
            audioManager.unregisterAudioDeviceCallback(deviceCallback);
        }
        deviceCallback = null;
        audioManager = null;
    }

    /** Android's media volume moved: push it to the guest session. */
    private void onHostVolumeChanged() {
        AudioManager am = audioManager;
        if (!running || am == null) {
            return;
        }
        int step = am.getStreamVolume(AudioManager.STREAM_MUSIC);
        int milli = sync.onHostStep(step, maxStep(am));
        if (milli >= 0) {
            bridge.nativeSetHostVolumeMilli(milli);
        }
    }

    /** Output route changed: the guest volume applies again. */
    private void reapplyGuestVolume() {
        AudioManager am = audioManager;
        if (!running || am == null) {
            return;
        }
        applyStep(am, sync.reapplyStep(bridge.nativeAudioVolumeMilli(), maxStep(am)));
    }

    // Both take the caller's snapshot: stopVolumeSync nulls
    // the field while the writer thread is mid-iteration,
    // and re-reading it here NPE'd the audio thread
    // (v0.241.0 tester FATAL at maxStep from writeLoop).
    private int maxStep(AudioManager am) {
        return am.getStreamMaxVolume(AudioManager.STREAM_MUSIC);
    }

    private void applyStep(AudioManager am, int step) {
        // No FLAG_SHOW_UI: the volume HUD is the guest's.
        am.setStreamVolume(AudioManager.STREAM_MUSIC, step, 0);
    }

    /**
     * Estimated delay until the newest written frame is
     * heard, for haptic alignment; -1 when the track is
     * stopped or no clock reading is usable. Presentation
     * timestamp first, playback head as fallback.
     */
    public long presentationDelayMillis() {
        AudioTrack current = track;
        if (current == null || !trackPlaying) {
            return -1;
        }
        AudioTimestamp timestamp = new AudioTimestamp();
        if (current.getTimestamp(timestamp)) {
            long delay = HapticAligner.delayFromTimestampMillis(
                    timestamp.framePosition, timestamp.nanoTime,
                    framesWritten(), SAMPLE_RATE, System.nanoTime());
            if (delay >= 0) {
                return delay;
            }
        }
        return HapticAligner.delayFromHeadMillis(
                framesWritten(), playbackHeadFrames(current), SAMPLE_RATE);
    }

    private long framesWritten() {
        return bytesWritten / BYTES_PER_FRAME;
    }

    private long playbackHeadFrames(AudioTrack current) {
        return current.getPlaybackHeadPosition() & 0xffffffffL;
    }

    /**
     * Lets short queued audio play out before the session
     * stop pauses the track, bounded so teardown cannot
     * hang on a long queue or a stuck head.
     */
    private void drainBeforeStop() {
        if (!trackPlaying) {
            return;
        }
        long pending = framesWritten() - playbackHeadFrames(track);
        long waitMillis = AudioStreamPolicy.drainWaitMillis(
                pending, SAMPLE_RATE, STOP_DRAIN_CAP_MILLIS);
        long deadline = System.nanoTime() + waitMillis * 1_000_000L;
        while (System.nanoTime() < deadline
                && playbackHeadFrames(track) < framesWritten()) {
            sleepQuietly(10);
        }
    }

    private void writeLoop() {
        ByteBuffer buffer = ByteBuffer.allocateDirect(PULL_FRAMES * BYTES_PER_FRAME);
        buffer.order(ByteOrder.LITTLE_ENDIAN);
        byte[] pulled = new byte[PULL_FRAMES * BYTES_PER_FRAME];
        byte[] aligned = new byte[pulled.length + BYTES_PER_FRAME];
        int lastVolumeMilli = -1;
        while (running) {
            int volumeMilli = bridge.nativeAudioVolumeMilli();
            AudioManager am = audioManager;
            if (am != null) {
                int step = sync.onGuestMilli(
                        volumeMilli,
                        am.getStreamVolume(AudioManager.STREAM_MUSIC),
                        maxStep(am));
                if (step >= 0) {
                    applyStep(am, step);
                }
            } else if (volumeMilli != lastVolumeMilli) {
                // No system sync: legacy track-gain path.
                lastVolumeMilli = volumeMilli;
                track.setVolume(volumeMilli / 1000.0f);
            }
            buffer.clear();
            int bytes = bridge.nativePullAudio(buffer);
            if (bytes <= 0) {
                // Shortfall with no bytes at all counts as a
                // silent pull for the idle window.
                onSilentPull();
                // Pull-period cadence, so byte-less shortfalls
                // count toward the idle window at pull rate.
                sleepQuietly(50);
                continue;
            }
            bytes = Math.min(bytes, pulled.length);
            buffer.position(0);
            buffer.get(pulled, 0, bytes);
            int alignedBytes = retainer.align(pulled, bytes, aligned);
            boolean audible = !AudioStreamPolicy.isSilent(aligned, alignedBytes)
                    || (alignedBytes == 0
                            && !AudioStreamPolicy.isSilent(pulled, bytes));
            switch (policy.onPull(audible)) {
                case PRIME_AND_WRITE:
                    track.play();
                    trackPlaying = true;
                    writeAligned(aligned, alignedBytes);
                    break;
                case WRITE:
                case WRITE_SILENCE:
                    writeAligned(aligned, alignedBytes);
                    break;
                case BEGIN_DRAIN:
                case KEEP_DRAINING:
                    pollDrain();
                    break;
                case DROP_SILENCE:
                    // Nothing written, so nothing paces the
                    // loop; wait one pull period.
                    sleepQuietly(50);
                    break;
                default:
                    break;
            }
        }
    }

    /** A byte-less shortfall pull, fed through the policy. */
    private void onSilentPull() {
        AudioStreamPolicy.Action action = policy.onPull(false);
        if (action == AudioStreamPolicy.Action.BEGIN_DRAIN
                || action == AudioStreamPolicy.Action.KEEP_DRAINING) {
            pollDrain();
        }
    }

    /**
     * One drain poll: pause only once the playback head has
     * played everything written (or the drain bound hits).
     * The post-drain flush clears residual silence and
     * resets the head, matching the written counter reset.
     */
    private void pollDrain() {
        sleepQuietly(10);
        if (policy.onDrainProgress(framesWritten(), playbackHeadFrames(track))
                == AudioStreamPolicy.Action.STOP_TRACK) {
            track.pause();
            track.flush();
            trackPlaying = false;
            bytesWritten = 0;
        }
    }

    private void writeAligned(byte[] aligned, int alignedBytes) {
        int offset = 0;
        while (running && offset < alignedBytes) {
            int written = track.write(aligned, offset, alignedBytes - offset);
            if (written <= 0) {
                sleepQuietly(5);
                return;
            }
            offset += written;
            bytesWritten += written;
        }
    }

    private void sleepQuietly(long millis) {
        try {
            Thread.sleep(millis);
        } catch (InterruptedException ignored) {
            Thread.currentThread().interrupt();
        }
    }
}
