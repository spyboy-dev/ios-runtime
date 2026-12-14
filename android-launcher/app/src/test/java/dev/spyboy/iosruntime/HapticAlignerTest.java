package dev.spyboy.iosruntime;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertTrue;

import java.util.Arrays;
import java.util.Collections;

import org.junit.Test;

/**
 * Probe gate for haptic/audio alignment: delay estimates
 * from playback head and presentation timestamp, ordered
 * edge firing, first-delay retention through a sustain,
 * and cancellation on close.
 */
public class HapticAlignerTest {

    @Test
    public void delayFromHeadIsPendingDuration() {
        // 4410 frames pending at 44.1 kHz = 100 ms.
        assertEquals(100, HapticAligner.delayFromHeadMillis(8820, 4410, 44100));
        assertEquals(0, HapticAligner.delayFromHeadMillis(4410, 4410, 44100));
        assertEquals(0, HapticAligner.delayFromHeadMillis(4410, 8820, 44100));
        assertEquals(-1, HapticAligner.delayFromHeadMillis(4410, 0, 0));
        assertEquals(-1, HapticAligner.delayFromHeadMillis(-1, 0, 44100));
    }

    @Test
    public void delayFromHeadClampsToBound() {
        assertEquals(HapticAligner.MAX_DELAY_MILLIS,
                HapticAligner.delayFromHeadMillis(441000, 0, 44100));
    }

    @Test
    public void delayFromTimestampProjectsNewestFrame() {
        // Frame 44100 heard at t=10s; newest written frame
        // 48510 is 4410 frames (100 ms) later; now is 10.05s,
        // so the newest audio is heard in 50 ms.
        long presentationNanos = 10_000_000_000L;
        long nowNanos = 10_050_000_000L;
        assertEquals(50, HapticAligner.delayFromTimestampMillis(
                44100, presentationNanos, 48510, 44100, nowNanos));
        // Already-heard newest frame clamps to zero.
        assertEquals(0, HapticAligner.delayFromTimestampMillis(
                44100, presentationNanos, 44100, 44100, nowNanos));
    }

    @Test
    public void delayFromTimestampRejectsUnusableInput() {
        assertEquals(-1, HapticAligner.delayFromTimestampMillis(
                -1, 10_000_000_000L, 100, 44100, 0));
        assertEquals(-1, HapticAligner.delayFromTimestampMillis(
                100, 0, 100, 44100, 0));
        // Written behind the presentation frame: inconsistent.
        assertEquals(-1, HapticAligner.delayFromTimestampMillis(
                200, 10_000_000_000L, 100, 44100, 0));
    }

    @Test
    public void edgeFiresAfterDelayNotBefore() {
        HapticAligner<String> aligner = new HapticAligner<>();
        aligner.enqueue("tap", 1000, 100, false);
        assertTrue(aligner.pollDue(1099).isEmpty());
        assertEquals(Collections.singletonList("tap"), aligner.pollDue(1100));
        assertEquals(0, aligner.size());
    }

    @Test
    public void noEstimateFiresImmediately() {
        HapticAligner<String> aligner = new HapticAligner<>();
        aligner.enqueue("tap", 1000, -1, false);
        assertEquals(Collections.singletonList("tap"), aligner.pollDue(1000));
    }

    @Test
    public void edgesKeepOrderWhenEstimateShrinks() {
        HapticAligner<String> aligner = new HapticAligner<>();
        aligner.enqueue("first", 1000, 200, false);
        // Smaller later estimate must not overtake the first.
        aligner.enqueue("second", 1010, 10, false);
        assertTrue(aligner.pollDue(1150).isEmpty());
        assertEquals(Arrays.asList("first", "second"), aligner.pollDue(1200));
    }

    @Test
    public void sustainRetainsFirstEffectiveDelay() {
        HapticAligner<String> aligner = new HapticAligner<>();
        aligner.enqueue("sustain-1", 1000, 100, true);
        // Estimate grows mid-sustain; retained delay wins,
        // so this edge fires at 1050+100, not 1050+240.
        aligner.enqueue("sustain-2", 1050, 240, true);
        assertEquals(Collections.singletonList("sustain-1"),
                aligner.pollDue(1100));
        assertEquals(Collections.singletonList("sustain-2"),
                aligner.pollDue(1150));
    }

    @Test
    public void nonSustainedEdgeReleasesSustainDelay() {
        HapticAligner<String> aligner = new HapticAligner<>();
        aligner.enqueue("sustain-1", 1000, 100, true);
        aligner.enqueue("tap", 1000, 0, false);
        aligner.enqueue("sustain-2", 1000, 200, true);
        // sustain-2 uses its own 200 ms, not the retained 100.
        assertEquals(Arrays.asList("sustain-1", "tap"), aligner.pollDue(1100));
        assertTrue(aligner.pollDue(1199).isEmpty());
        assertEquals(Collections.singletonList("sustain-2"),
                aligner.pollDue(1200));
    }

    @Test
    public void cancelAllDropsQueuedEdges() {
        HapticAligner<String> aligner = new HapticAligner<>();
        aligner.enqueue("a", 1000, 100, true);
        aligner.enqueue("b", 1000, 100, true);
        aligner.cancelAll();
        assertEquals(0, aligner.size());
        assertTrue(aligner.pollDue(5000).isEmpty());
        // A later edge is unaffected by the cancelled sustain.
        aligner.enqueue("c", 2000, 50, true);
        assertTrue(aligner.pollDue(2049).isEmpty());
        assertEquals(Collections.singletonList("c"), aligner.pollDue(2050));
    }

    @Test
    public void queueIsBoundedOldestFirst() {
        HapticAligner<Integer> aligner = new HapticAligner<>();
        for (int i = 0; i < HapticAligner.MAX_QUEUED + 5; i++) {
            aligner.enqueue(i, 1000, 100, false);
        }
        assertEquals(HapticAligner.MAX_QUEUED, aligner.size());
        assertEquals(Integer.valueOf(5), aligner.pollDue(1100).get(0));
    }
}
