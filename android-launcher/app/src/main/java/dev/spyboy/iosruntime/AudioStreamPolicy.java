package dev.spyboy.iosruntime;

/**
 * Idle-stop / drain / prime decisions for the guest audio
 * stream, plus split-frame retention and silence detection.
 * Pure state machine with no Android dependencies so the
 * transitions are JVM-testable; {@link AudioOutput} owns the
 * AudioTrack calls.
 *
 * The track is primed on demand: it stays paused until the
 * first non-silent PCM, so a silent guest holds no playing
 * stream. Short silence gaps are bridged with written
 * silence (the track clock keeps pacing); after a bounded
 * idle window the stream drains instead of flushing: no new
 * silence is written, already-written frames play out, and
 * only then does the track pause. Audible PCM arriving
 * mid-drain appends to the still-running track — no restart,
 * no flush of queued audio.
 */
public final class AudioStreamPolicy {

    public enum State {
        /** Track paused; silence is dropped, not written. */
        STOPPED,
        /** Track playing; audible PCM and bridged silence write. */
        PLAYING,
        /** Idle window elapsed; written frames play out. */
        DRAINING
    }

    public enum Action {
        /** Drop this pull; track stays stopped. */
        DROP_SILENCE,
        /** Start the track, then write this pull. */
        PRIME_AND_WRITE,
        /** Write this pull to the running track. */
        WRITE,
        /** Write this silent pull to bridge a short gap. */
        WRITE_SILENCE,
        /** Write nothing; let written frames play out. */
        BEGIN_DRAIN,
        /** Still draining; write nothing. */
        KEEP_DRAINING,
        /** Drain finished; pause the track now. */
        STOP_TRACK
    }

    private final int idleWindowPulls;
    private final int maxDrainPulls;
    private State state = State.STOPPED;
    private int idlePulls;
    private int drainPulls;

    /**
     * @param idleWindowPulls consecutive silent/shortfall
     *        pulls bridged before draining starts (at least 1)
     * @param maxDrainPulls bound on drain polls before the
     *        track stops anyway, so a stuck playback head
     *        cannot hold the stream open (at least 1)
     */
    public AudioStreamPolicy(int idleWindowPulls, int maxDrainPulls) {
        this.idleWindowPulls = Math.max(1, idleWindowPulls);
        this.maxDrainPulls = Math.max(1, maxDrainPulls);
    }

    public State state() {
        return state;
    }

    /** One writer pull arrived; {@code audible} is non-silence. */
    public Action onPull(boolean audible) {
        switch (state) {
            case STOPPED:
                if (!audible) {
                    return Action.DROP_SILENCE;
                }
                state = State.PLAYING;
                idlePulls = 0;
                return Action.PRIME_AND_WRITE;
            case PLAYING:
                if (audible) {
                    idlePulls = 0;
                    return Action.WRITE;
                }
                idlePulls++;
                if (idlePulls < idleWindowPulls) {
                    return Action.WRITE_SILENCE;
                }
                state = State.DRAINING;
                drainPulls = 0;
                return Action.BEGIN_DRAIN;
            case DRAINING:
            default:
                if (audible) {
                    // Append to the running track; queued
                    // frames are never flushed on restart.
                    state = State.PLAYING;
                    idlePulls = 0;
                    return Action.WRITE;
                }
                return Action.KEEP_DRAINING;
        }
    }

    /**
     * Drain progress poll: frames written to the track since
     * the last flush vs the playback head position on the
     * same counter. Returns STOP_TRACK once the head has
     * played everything written, or when the drain bound
     * elapses; KEEP_DRAINING otherwise. Only meaningful in
     * DRAINING; other states return KEEP_DRAINING unchanged.
     */
    public Action onDrainProgress(long framesWritten, long framesPlayed) {
        if (state != State.DRAINING) {
            return Action.KEEP_DRAINING;
        }
        drainPulls++;
        if (framesPlayed >= framesWritten || drainPulls >= maxDrainPulls) {
            state = State.STOPPED;
            idlePulls = 0;
            drainPulls = 0;
            return Action.STOP_TRACK;
        }
        return Action.KEEP_DRAINING;
    }

    /** Session teardown: back to stopped, counters cleared. */
    public void reset() {
        state = State.STOPPED;
        idlePulls = 0;
        drainPulls = 0;
    }

    /**
     * Bounded wait for already-written audio to play out
     * before a session stop pauses the track: the pending
     * duration, capped so teardown never hangs on a long
     * queue. Zero when nothing is pending.
     */
    public static long drainWaitMillis(long pendingFrames, int sampleRate,
            long capMillis) {
        if (pendingFrames <= 0 || sampleRate <= 0 || capMillis <= 0) {
            return 0;
        }
        long pendingMillis = pendingFrames * 1000L / sampleRate;
        return Math.min(pendingMillis, capMillis);
    }

    /** True when every PCM16 sample in {@code data[0..length)} is zero. */
    public static boolean isSilent(byte[] data, int length) {
        int limit = Math.min(length, data == null ? 0 : data.length);
        for (int i = 0; i < limit; i++) {
            if (data[i] != 0) {
                return false;
            }
        }
        return true;
    }

    /**
     * Retains a partial PCM frame split across pull/write
     * boundaries: the tail bytes that do not complete a
     * frame are held and prepended to the next chunk, so no
     * partial frame is dropped or written misaligned.
     */
    public static final class FrameRetainer {
        private final int bytesPerFrame;
        private final byte[] retained;
        private int retainedLength;

        public FrameRetainer(int bytesPerFrame) {
            this.bytesPerFrame = Math.max(1, bytesPerFrame);
            this.retained = new byte[this.bytesPerFrame - 1];
        }

        public int pendingBytes() {
            return retainedLength;
        }

        public void reset() {
            retainedLength = 0;
        }

        /**
         * Aligns {@code in[0..length)} into {@code out},
         * which must hold {@code length + bytesPerFrame}
         * bytes. Returns the frame-aligned byte count
         * written to {@code out}; the incomplete tail is
         * retained for the next call.
         */
        public int align(byte[] in, int length, byte[] out) {
            int total = retainedLength + length;
            int aligned = total - (total % bytesPerFrame);
            int fromRetained = Math.min(retainedLength, aligned);
            System.arraycopy(retained, 0, out, 0, fromRetained);
            int fromInput = aligned - fromRetained;
            if (fromInput > 0) {
                System.arraycopy(in, 0, out, fromRetained, fromInput);
            }
            int tail = total - aligned;
            if (tail > 0) {
                // Tail is the last `tail` bytes of retained+in.
                int tailFromInput = Math.min(tail, length);
                int tailFromRetained = tail - tailFromInput;
                byte[] next = new byte[retained.length];
                if (tailFromRetained > 0) {
                    System.arraycopy(retained,
                            retainedLength - tailFromRetained,
                            next, 0, tailFromRetained);
                }
                if (tailFromInput > 0) {
                    System.arraycopy(in, length - tailFromInput,
                            next, tailFromRetained, tailFromInput);
                }
                System.arraycopy(next, 0, retained, 0, tail);
            }
            retainedLength = tail;
            return aligned;
        }
    }
}
