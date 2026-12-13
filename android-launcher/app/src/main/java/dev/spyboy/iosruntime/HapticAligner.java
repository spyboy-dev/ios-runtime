package dev.spyboy.iosruntime;

import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.List;

/**
 * Aligns haptic edges with audio presentation. The output
 * delay is estimated from the track's presentation
 * timestamp / playback head against frames written; a
 * haptic intent tied to audio is held for that estimate so
 * the motor edge lands when the matching audio is heard,
 * not when it was queued. Edges fire in enqueue order even
 * if the estimate shrinks, a sustain keeps the first
 * effective delay for its later edges, and closing the
 * session cancels everything still queued. Pure logic with
 * no Android dependencies; {@link HapticPlayer} owns the
 * Vibrator calls and {@link AudioOutput} reads the track
 * clock.
 */
public final class HapticAligner<T> {

    /** Delays beyond this are estimate error, not latency. */
    public static final long MAX_DELAY_MILLIS = 250;
    /** Bound on queued edges; oldest drop first. */
    public static final int MAX_QUEUED = 64;

    private static final class Edge<T> {
        final T item;
        final long fireAtMillis;

        Edge(T item, long fireAtMillis) {
            this.item = item;
            this.fireAtMillis = fireAtMillis;
        }
    }

    private final ArrayDeque<Edge<T>> queue = new ArrayDeque<>();
    private long lastFireAtMillis = Long.MIN_VALUE;
    private long sustainDelayMillis = -1;

    /**
     * Output delay from the playback head: frames written
     * but not yet played, at the stream rate. Clamped to
     * [0, {@link #MAX_DELAY_MILLIS}]; -1 when the inputs
     * cannot describe a running stream.
     */
    public static long delayFromHeadMillis(long framesWritten,
            long framesPlayed, int sampleRate) {
        if (sampleRate <= 0 || framesWritten < 0 || framesPlayed < 0) {
            return -1;
        }
        long pending = framesWritten - framesPlayed;
        if (pending <= 0) {
            return 0;
        }
        return clampDelay(pending * 1000L / sampleRate);
    }

    /**
     * Output delay from a presentation timestamp: the frame
     * at {@code presentationFrame} is heard at
     * {@code presentationNanos}; the newest written frame
     * is heard one stream-duration later per frame between
     * them. Returns that instant minus {@code nowNanos},
     * clamped; -1 when the timestamp is not usable.
     */
    public static long delayFromTimestampMillis(long presentationFrame,
            long presentationNanos, long framesWritten, int sampleRate,
            long nowNanos) {
        if (sampleRate <= 0 || presentationFrame < 0
                || presentationNanos <= 0 || framesWritten < 0) {
            return -1;
        }
        long framesAhead = framesWritten - presentationFrame;
        if (framesAhead < 0) {
            return -1;
        }
        long newestHeardNanos = presentationNanos
                + framesAhead * 1_000_000_000L / sampleRate;
        long delayMillis = (newestHeardNanos - nowNanos) / 1_000_000L;
        return clampDelay(delayMillis);
    }

    private static long clampDelay(long delayMillis) {
        return Math.max(0, Math.min(MAX_DELAY_MILLIS, delayMillis));
    }

    /**
     * Queues one edge to fire {@code delayMillis} after
     * {@code nowMillis}. A negative delay (no estimate)
     * fires immediately. Fire times never move backwards
     * across the queue, so edges keep enqueue order even
     * when a later estimate is smaller. While
     * {@code sustained} edges arrive, the first effective
     * delay is retained for the rest of the sustain; a
     * non-sustained edge or {@link #endSustain()} releases
     * it.
     */
    public void enqueue(T item, long nowMillis, long delayMillis,
            boolean sustained) {
        long effectiveDelay;
        if (sustained) {
            if (sustainDelayMillis < 0) {
                sustainDelayMillis = clampDelay(Math.max(0, delayMillis));
            }
            effectiveDelay = sustainDelayMillis;
        } else {
            sustainDelayMillis = -1;
            effectiveDelay = clampDelay(Math.max(0, delayMillis));
        }
        long fireAt = Math.max(nowMillis + effectiveDelay, lastFireAtMillis);
        lastFireAtMillis = fireAt;
        while (queue.size() >= MAX_QUEUED) {
            queue.pollFirst();
        }
        queue.addLast(new Edge<>(item, fireAt));
    }

    /** Ends a sustain; the next sustained edge re-estimates. */
    public void endSustain() {
        sustainDelayMillis = -1;
    }

    /** Removes and returns every edge due at {@code nowMillis}, in order. */
    public List<T> pollDue(long nowMillis) {
        List<T> due = new ArrayList<>();
        while (!queue.isEmpty() && queue.peekFirst().fireAtMillis <= nowMillis) {
            due.add(queue.pollFirst().item);
        }
        if (queue.isEmpty()) {
            lastFireAtMillis = Long.MIN_VALUE;
        }
        return due;
    }

    /** Session/panel close: nothing queued may fire after. */
    public void cancelAll() {
        queue.clear();
        lastFireAtMillis = Long.MIN_VALUE;
        sustainDelayMillis = -1;
    }

    public int size() {
        return queue.size();
    }
}
