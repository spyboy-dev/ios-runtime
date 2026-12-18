package dev.spyboy.iosruntime;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;

import org.junit.Test;

public class FrameGateTest {

    @Test
    public void staleStagedFrameNeverRevertsDirectFrame() {
        // Touch sequence: down stages a pre-tap frame, up
        // renders and shows the post-tap frame directly,
        // then vsync must not swap the staged frame over it.
        FrameGate gate = new FrameGate();
        long staged = gate.nextGeneration();
        gate.stage(staged);
        long direct = gate.nextGeneration();
        assertTrue(gate.showDirect(direct));
        assertEquals(-1, gate.takePending());
    }

    @Test
    public void newerStagedFrameSwapsIn() {
        FrameGate gate = new FrameGate();
        assertTrue(gate.showDirect(gate.nextGeneration()));
        long staged = gate.nextGeneration();
        gate.stage(staged);
        assertEquals(staged, gate.takePending());
        assertEquals(-1, gate.takePending());
    }

    @Test
    public void olderDirectFrameDoesNotShow() {
        FrameGate gate = new FrameGate();
        long first = gate.nextGeneration();
        long second = gate.nextGeneration();
        assertTrue(gate.showDirect(second));
        assertFalse(gate.showDirect(first));
    }

    @Test
    public void stagedFrameAfterDirectSurvivesDirectShow() {
        // A frame staged after the direct render is newer
        // state; showing the direct frame must not drop it.
        FrameGate gate = new FrameGate();
        long direct = gate.nextGeneration();
        long staged = gate.nextGeneration();
        gate.stage(staged);
        assertTrue(gate.showDirect(direct));
        assertEquals(staged, gate.takePending());
    }
}
