package dev.spyboy.iosruntime;

import static org.junit.Assert.assertArrayEquals;
import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;

import org.junit.Test;

/**
 * Probe gate for the audio idle-stop core: prime on first
 * audible PCM, bridge short silence, drain (never flush)
 * after the idle window, append mid-drain, stop only once
 * written frames have played, and retain split PCM frames
 * across pull boundaries.
 */
public class AudioStreamPolicyTest {

    @Test
    public void silenceWhileStoppedIsDroppedNotWritten() {
        AudioStreamPolicy policy = new AudioStreamPolicy(3, 10);
        assertEquals(AudioStreamPolicy.Action.DROP_SILENCE, policy.onPull(false));
        assertEquals(AudioStreamPolicy.Action.DROP_SILENCE, policy.onPull(false));
        assertEquals(AudioStreamPolicy.State.STOPPED, policy.state());
    }

    @Test
    public void firstAudiblePullPrimesThenWrites() {
        AudioStreamPolicy policy = new AudioStreamPolicy(3, 10);
        assertEquals(AudioStreamPolicy.Action.PRIME_AND_WRITE, policy.onPull(true));
        assertEquals(AudioStreamPolicy.State.PLAYING, policy.state());
        assertEquals(AudioStreamPolicy.Action.WRITE, policy.onPull(true));
    }

    @Test
    public void shortSilenceBridgesThenIdleWindowDrains() {
        AudioStreamPolicy policy = new AudioStreamPolicy(3, 10);
        policy.onPull(true);
        assertEquals(AudioStreamPolicy.Action.WRITE_SILENCE, policy.onPull(false));
        assertEquals(AudioStreamPolicy.Action.WRITE_SILENCE, policy.onPull(false));
        assertEquals(AudioStreamPolicy.Action.BEGIN_DRAIN, policy.onPull(false));
        assertEquals(AudioStreamPolicy.State.DRAINING, policy.state());
        assertEquals(AudioStreamPolicy.Action.KEEP_DRAINING, policy.onPull(false));
    }

    @Test
    public void audiblePullResetsIdleWindow() {
        AudioStreamPolicy policy = new AudioStreamPolicy(2, 10);
        policy.onPull(true);
        assertEquals(AudioStreamPolicy.Action.WRITE_SILENCE, policy.onPull(false));
        assertEquals(AudioStreamPolicy.Action.WRITE, policy.onPull(true));
        assertEquals(AudioStreamPolicy.Action.WRITE_SILENCE, policy.onPull(false));
        assertEquals(AudioStreamPolicy.Action.BEGIN_DRAIN, policy.onPull(false));
    }

    @Test
    public void drainStopsOnlyAfterWrittenFramesPlay() {
        AudioStreamPolicy policy = new AudioStreamPolicy(1, 10);
        policy.onPull(true);
        assertEquals(AudioStreamPolicy.Action.BEGIN_DRAIN, policy.onPull(false));
        assertEquals(AudioStreamPolicy.Action.KEEP_DRAINING,
                policy.onDrainProgress(4410, 2205));
        assertEquals(AudioStreamPolicy.Action.KEEP_DRAINING,
                policy.onDrainProgress(4410, 4409));
        assertEquals(AudioStreamPolicy.Action.STOP_TRACK,
                policy.onDrainProgress(4410, 4410));
        assertEquals(AudioStreamPolicy.State.STOPPED, policy.state());
        // Next audible pull primes again from stopped.
        assertEquals(AudioStreamPolicy.Action.PRIME_AND_WRITE, policy.onPull(true));
    }

    @Test
    public void audibleDuringDrainAppendsWithoutRestart() {
        AudioStreamPolicy policy = new AudioStreamPolicy(1, 10);
        policy.onPull(true);
        policy.onPull(false);
        assertEquals(AudioStreamPolicy.State.DRAINING, policy.state());
        // WRITE, not PRIME_AND_WRITE: the running track is
        // appended to, queued audio is not flushed.
        assertEquals(AudioStreamPolicy.Action.WRITE, policy.onPull(true));
        assertEquals(AudioStreamPolicy.State.PLAYING, policy.state());
    }

    @Test
    public void stuckPlaybackHeadStopsAtDrainBound() {
        AudioStreamPolicy policy = new AudioStreamPolicy(1, 3);
        policy.onPull(true);
        policy.onPull(false);
        assertEquals(AudioStreamPolicy.Action.KEEP_DRAINING,
                policy.onDrainProgress(4410, 0));
        assertEquals(AudioStreamPolicy.Action.KEEP_DRAINING,
                policy.onDrainProgress(4410, 0));
        assertEquals(AudioStreamPolicy.Action.STOP_TRACK,
                policy.onDrainProgress(4410, 0));
    }

    @Test
    public void drainProgressOutsideDrainIsNoOp() {
        AudioStreamPolicy policy = new AudioStreamPolicy(1, 3);
        assertEquals(AudioStreamPolicy.Action.KEEP_DRAINING,
                policy.onDrainProgress(0, 0));
        policy.onPull(true);
        assertEquals(AudioStreamPolicy.Action.KEEP_DRAINING,
                policy.onDrainProgress(100, 100));
        assertEquals(AudioStreamPolicy.State.PLAYING, policy.state());
    }

    @Test
    public void drainWaitIsPendingDurationCapped() {
        assertEquals(100, AudioStreamPolicy.drainWaitMillis(4410, 44100, 750));
        assertEquals(750, AudioStreamPolicy.drainWaitMillis(441000, 44100, 750));
        assertEquals(0, AudioStreamPolicy.drainWaitMillis(0, 44100, 750));
        assertEquals(0, AudioStreamPolicy.drainWaitMillis(-5, 44100, 750));
        assertEquals(0, AudioStreamPolicy.drainWaitMillis(4410, 0, 750));
    }

    @Test
    public void silenceDetection() {
        assertTrue(AudioStreamPolicy.isSilent(new byte[8], 8));
        assertTrue(AudioStreamPolicy.isSilent(new byte[0], 0));
        assertFalse(AudioStreamPolicy.isSilent(new byte[]{0, 0, 1, 0}, 4));
        // Bytes past the pulled length do not count.
        assertTrue(AudioStreamPolicy.isSilent(new byte[]{0, 0, 1, 0}, 2));
    }

    @Test
    public void splitFrameIsRetainedAcrossPulls() {
        AudioStreamPolicy.FrameRetainer retainer =
                new AudioStreamPolicy.FrameRetainer(4);
        byte[] out = new byte[16];
        // 6 bytes: one whole frame out, 2 retained.
        int aligned = retainer.align(new byte[]{1, 2, 3, 4, 5, 6}, 6, out);
        assertEquals(4, aligned);
        assertArrayEquals(new byte[]{1, 2, 3, 4},
                java.util.Arrays.copyOf(out, aligned));
        assertEquals(2, retainer.pendingBytes());
        // Next pull completes the retained frame first.
        aligned = retainer.align(new byte[]{7, 8, 9, 10, 11, 12}, 6, out);
        assertEquals(8, aligned);
        assertArrayEquals(new byte[]{5, 6, 7, 8, 9, 10, 11, 12},
                java.util.Arrays.copyOf(out, aligned));
        assertEquals(0, retainer.pendingBytes());
    }

    @Test
    public void subFramePullsAccumulateUntilWhole() {
        AudioStreamPolicy.FrameRetainer retainer =
                new AudioStreamPolicy.FrameRetainer(4);
        byte[] out = new byte[8];
        assertEquals(0, retainer.align(new byte[]{1}, 1, out));
        assertEquals(0, retainer.align(new byte[]{2, 3}, 2, out));
        assertEquals(3, retainer.pendingBytes());
        int aligned = retainer.align(new byte[]{4, 5}, 2, out);
        assertEquals(4, aligned);
        assertArrayEquals(new byte[]{1, 2, 3, 4},
                java.util.Arrays.copyOf(out, aligned));
        assertEquals(1, retainer.pendingBytes());
        retainer.reset();
        assertEquals(0, retainer.pendingBytes());
    }
}
