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
    public void contentFitKeepsEdgeButtonOnScreen() {
        // Calculator on a 1080x2400 panel: guest window fills
        // the 1170x2532 canvas, right button column ends at
        // canvas x=1155 (385pt at 3x). Cover-cropping put that
        // edge at screen x=1095, off the right edge; the
        // content-fit rect must keep it inside the view.
        int[] guest = {0, 0, 1170, 2532};
        float[] rect = GuestFrameTransform.contentFitRect(1080, 2400, guest);
        assertTrue(rect[0] >= 0f);
        assertTrue(rect[1] >= 0f);
        assertTrue(rect[0] + rect[2] <= 1080f);
        assertTrue(rect[1] + rect[3] <= 2400f);
        float edgeScreenX = rect[0] + 1155f / 1170f * rect[2];
        assertTrue(edgeScreenX < 1080f);
        // Aspect preserved.
        assertEquals(1170f / 2532f, rect[2] / rect[3], 0.001f);
    }

    @Test
    public void contentFitWideGuestNotCropped() {
        // Wide guest window letterboxed in the canvas: the
        // content band spans the full canvas width. Fitting
        // the band keeps its left and right edges on screen.
        int[] guest = {0, 995, 1170, 1536};
        float[] rect = GuestFrameTransform.contentFitRect(1080, 2400, guest);
        assertEquals(0f, rect[0], 0.001f);
        assertEquals(1080f, rect[2], 0.001f);
        assertTrue(rect[1] > 0f);
        assertTrue(rect[1] + rect[3] < 2400f);
    }

    @Test
    public void touchRoundTripsThroughContentFitRect() {
        int[] guest = {0, 0, 1170, 2532};
        float[] rect = GuestFrameTransform.contentFitRect(1080, 2400, guest);
        float[] square = GuestFrameTransform.screenToSquareInRect(
                540f, 764f, rect, guest);
        float[] back = GuestFrameTransform.squareToScreenInRect(
                square[0], square[1], rect, guest);
        assertEquals(540f, back[0], 1.5f);
        assertEquals(764f, back[1], 1.5f);
        // Wide guest round-trip too.
        int[] wide = {0, 995, 1170, 1536};
        float[] wideRect = GuestFrameTransform.contentFitRect(1080, 2400, wide);
        float[] wideSquare = GuestFrameTransform.screenToSquareInRect(
                900f, 1200f, wideRect, wide);
        float[] wideBack = GuestFrameTransform.squareToScreenInRect(
                wideSquare[0], wideSquare[1], wideRect, wide);
        assertEquals(900f, wideBack[0], 1.5f);
        assertEquals(1200f, wideBack[1], 1.5f);
    }

    @Test
    public void dominantColorPicksEdgeMajority() {
        // White guest edge with one dark sample (a status
        // glyph on the sampled row) still fills white.
        int[] samples = {0xFFFFFFFF, 0xFFFFFFFF, 0xFF000000,
                0xFFFFFFFF, 0x00FFFFFF};
        assertEquals(0xFFFFFFFF, GuestFrameTransform.dominantColor(samples));
        assertEquals(0xFF000000,
                GuestFrameTransform.dominantColor(new int[0]));
    }

    @Test
    public void contentFitLeavesBandForEdgeFill() {
        // 390x844 guest on 1080x2400: fit keeps every pixel
        // and leaves a top/bottom band the runner paints with
        // the guest edge color instead of black.
        int[] guest = {0, 0, 1170, 2532};
        float[] rect = GuestFrameTransform.contentFitRect(1080, 2400, guest);
        assertEquals(0f, rect[0], 0.001f);
        assertEquals(1080f, rect[2], 0.001f);
        assertTrue(rect[1] > 20f && rect[1] < 45f);
        assertTrue(rect[1] + rect[3] < 2400f);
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
