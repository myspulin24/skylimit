import { useEffect, useLayoutEffect, useRef, useState, type RefObject } from "react";
import { getSnapshot, onSnapshot } from "./api";
import type { Snapshot } from "./types";

export interface SnapshotState {
  snapshot: Snapshot | null;
  /** Date.now() when the snapshot arrived; makes "updated ago" tick locally. */
  receivedAt: number;
  error: string | null;
}

/** Latest snapshot: initial `get_snapshot` plus every `snapshot` event. */
export function useSnapshot(): SnapshotState {
  const [state, setState] = useState<SnapshotState>({ snapshot: null, receivedAt: Date.now(), error: null });

  useEffect(() => {
    let alive = true;
    const accept = (snapshot: Snapshot) => {
      if (!alive) return;
      setState((prev) =>
        // The initial fetch can resolve after a newer event; keep the newer one.
        prev.snapshot && prev.snapshot.generatedAt > snapshot.generatedAt
          ? prev
          : { snapshot, receivedAt: Date.now(), error: null },
      );
    };
    const unsubscribe = onSnapshot(accept);
    getSnapshot().then(accept, (err: unknown) => {
      if (alive) setState((prev) => ({ ...prev, error: String(err) }));
    });
    return () => {
      alive = false;
      unsubscribe();
    };
  }, []);

  return state;
}

/** Wall clock that re-renders every `intervalMs`; skips ticks while the page is hidden. */
/** Width of an element in CSS pixels, kept current while the window
 *  resizes. Charts draw their viewBox at this width, so a wide window gets
 *  wider bars at the same text size instead of a taller, scaled-up picture.
 *  `fallback` stands in until the first measurement (and in tests). */
export function useWidth<T extends Element>(fallback: number): [RefObject<T | null>, number] {
  const ref = useRef<T | null>(null);
  const [width, setWidth] = useState(fallback);
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    const measure = () => {
      const w = Math.round(el.getBoundingClientRect().width);
      if (w > 0) setWidth(w);
    };
    measure();
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);
  return [ref, width];
}

export function useNow(intervalMs: number): number {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const tick = () => {
      if (!document.hidden) setNow(Date.now());
    };
    const id = window.setInterval(tick, intervalMs);
    document.addEventListener("visibilitychange", tick);
    return () => {
      window.clearInterval(id);
      document.removeEventListener("visibilitychange", tick);
    };
  }, [intervalMs]);
  return now;
}

/**
 * Pauses every CSS animation while the window is not visible (minimised,
 * hidden widget, covered tab). The class lives on <html>, see base.css.
 */
export function installAnimationPause(doc: Document = document): () => void {
  const sync = () => doc.documentElement.classList.toggle("anim-paused", doc.hidden);
  sync();
  doc.addEventListener("visibilitychange", sync);
  return () => doc.removeEventListener("visibilitychange", sync);
}

/** How often the mascots move, whatever the refresh rate of the monitor. */
export const MASCOT_FPS = 30;
/** Longest step at once, so a stalled timer or a sleeping PC makes no jump. */
const MAX_STEP_MS = 250;

/**
 * Caps the mascots at `MASCOT_FPS`. Left to the browser, their endless
 * animations redraw the widget on every refresh of the monitor: 240 times a
 * second at 240 Hz, which costs CPU and pushes megabytes a second between the
 * WebView processes.
 *
 * `anim-capped` on <html> holds the mascots' animations paused (character.css)
 * and one timer moves their time on by the time that really passed, so the
 * moods keep their pace. Nothing moves while the window is hidden. Transitions
 * and the other animations are short and stay with the browser; a browser
 * without the Web Animations API keeps the mascots uncapped.
 */
export function installMascotFrameCap(doc: Document = document): () => void {
  if (typeof doc.getAnimations !== "function") return () => {};
  let timer: number | undefined;
  let last = 0;

  const step = () => {
    const now = performance.now();
    const elapsed = Math.min(now - last, MAX_STEP_MS);
    last = now;
    for (const animation of doc.getAnimations()) {
      // Only CSS animations are held; a CSS transition has no animationName.
      if (!("animationName" in animation)) continue;
      const target = (animation.effect as KeyframeEffect | null)?.target;
      if (target?.closest(".mascot")) animation.currentTime = Number(animation.currentTime ?? 0) + elapsed;
    }
  };
  const sync = () => {
    window.clearInterval(timer);
    if (doc.hidden) return;
    last = performance.now();
    timer = window.setInterval(step, 1000 / MASCOT_FPS);
  };

  doc.documentElement.classList.add("anim-capped");
  sync();
  doc.addEventListener("visibilitychange", sync);
  return () => {
    window.clearInterval(timer);
    doc.removeEventListener("visibilitychange", sync);
    doc.documentElement.classList.remove("anim-capped");
  };
}
