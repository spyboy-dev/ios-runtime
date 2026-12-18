package dev.spyboy.iosruntime;

/**
 * Orders guest frames by render generation so a staged
 * frame can never revert the screen to an older state.
 *
 * The frame loop stages pacer frames for the next vsync
 * swap, while touch-up and launch show their frame
 * directly. A frame staged before that direct render
 * (touch-down present, frame-loop poll) is older than
 * the direct frame; swapping it in afterwards reverts
 * the screen and nothing re-presents, because the pacer
 * commit was already consumed. Generations are assigned
 * on the worker in render order; the vsync swap only
 * takes a pending frame newer than the newest shown.
 */
final class FrameGate {
    private long nextGeneration;
    private long pendingGeneration;
    private long shownGeneration;
    private boolean hasPending;

    synchronized long nextGeneration() {
        return ++nextGeneration;
    }

    synchronized void stage(long generation) {
        pendingGeneration = generation;
        hasPending = true;
    }

    /** Whether a directly rendered frame may show. */
    synchronized boolean showDirect(long generation) {
        if (generation <= shownGeneration) {
            return false;
        }
        shownGeneration = generation;
        if (hasPending && pendingGeneration < generation) {
            hasPending = false;
        }
        return true;
    }

    synchronized boolean hasPending() {
        return hasPending;
    }

    /**
     * Takes the staged frame for the vsync swap. Returns
     * its generation, or -1 when nothing is staged or the
     * staged frame is not newer than the frame on screen.
     */
    synchronized long takePending() {
        if (!hasPending) {
            return -1;
        }
        hasPending = false;
        if (pendingGeneration <= shownGeneration) {
            return -1;
        }
        shownGeneration = pendingGeneration;
        return pendingGeneration;
    }
}
