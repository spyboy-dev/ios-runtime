package dev.spyboy.iosruntime;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertTrue;

import org.junit.Test;

/**
 * Probe gate for the full-bleed guest frame: coverRect fills
 * both axes (no letterbox band), crops the overflow axis
 * symmetrically, and touch mapping through the cover rect
 * round-trips, so taps land where the pixels are.
 */
public class GuestFrameTransformTest {

    @Test
    public void coverFillsBothAxesOnTallPanel() {
        // 1080x2400 panel, 1170x2532 guest canvas (390x844 at 3x).
        float[] rect = GuestFrameTransform.coverRect(1080, 2400, 1170, 2532);
        assertTrue(rect[0] <= 0f);
        assertTrue(rect[1] <= 0f);
        assertTrue(rect[0] + rect[2] >= 1080f);
        assertTrue(rect[1] + rect[3] >= 2400f);
        // Aspect preserved.
        assertEquals(1170f / 2532f, rect[2] / rect[3], 0.001f);
    }

    @Test
    public void coverExactAspectIsIdentity() {
        float[] rect = GuestFrameTransform.coverRect(780, 1688, 780, 1688);
        assertEquals(0f, rect[0], 0.001f);
        assertEquals(0f, rect[1], 0.001f);
        assertEquals(780f, rect[2], 0.001f);
        assertEquals(1688f, rect[3], 0.001f);
    }

    @Test
    public void touchRoundTripsThroughCoverRect() {
        float[] rect = GuestFrameTransform.coverRect(1080, 2400, 1170, 2532);
        int[] guest = {0, 0, 1170, 2532};
        float[] square = GuestFrameTransform.screenToSquare(
                540f, 764f, rect, 1170, 2532, guest);
        float[] back = GuestFrameTransform.squareToScreen(
                square[0], square[1], rect, 1170, 2532, guest);
        assertEquals(540f, back[0], 1.5f);
        assertEquals(764f, back[1], 1.5f);
    }
}
