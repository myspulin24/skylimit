import { render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { Character } from "./Character";
import { MASCOT_FPS, installAnimationPause, installMascotFrameCap } from "./hooks";
import characterCss from "./styles/character.css?raw";
import type { Mood } from "./types";

const MOODS: [Mood, string][] = [
  ["calm", "klid"],
  ["focus", "soustředění"],
  ["sweat", "pot"],
  ["panic", "panika"],
  ["celebrate", "oslava"],
  ["dozing", "dřímání"],
  ["sleep", "spánek"],
  ["confused", "zmatek"],
];

describe("Character", () => {
  it.each(MOODS)("Sunnie %s gets mood class and Czech label (%s)", (mood, label) => {
    render(<Character provider="claude" mood={mood} />);
    const svg = screen.getByRole("img", { name: `Sunnie: ${label}` });
    expect(svg).toHaveClass("mascot", "mascot-claude", `mood-${mood}`);
  });

  it.each(MOODS)("Dropie %s gets mood class and Czech label (%s)", (mood, label) => {
    render(<Character provider="codex" mood={mood} />);
    const svg = screen.getByRole("img", { name: `Dropie: ${label}` });
    expect(svg).toHaveClass("mascot", "mascot-codex", `mood-${mood}`);
  });

  it("uses no inline style attributes (CSP forbids them)", () => {
    const { container } = render(<Character provider="codex" mood="celebrate" />);
    expect(container.querySelector("[style]")).toBeNull();
  });

  it("gives two mascots of the same kind distinct gradient ids", () => {
    const { container } = render(
      <>
        <Character provider="claude" mood="calm" />
        <Character provider="claude" mood="sleep" />
      </>,
    );
    const ids = [...container.querySelectorAll("radialGradient")].map((g) => g.id);
    expect(new Set(ids).size).toBe(2);
  });
});

let hidden = false;
Object.defineProperty(document, "hidden", { configurable: true, get: () => hidden });

function setHidden(value: boolean) {
  hidden = value;
  document.dispatchEvent(new Event("visibilitychange"));
}

afterEach(() => {
  hidden = false;
});

describe("animation pause", () => {
  afterEach(() => {
    document.documentElement.classList.remove("anim-paused");
  });

  it("adds anim-paused to <html> while the document is hidden", () => {
    const off = installAnimationPause();
    expect(document.documentElement).not.toHaveClass("anim-paused");
    setHidden(true);
    expect(document.documentElement).toHaveClass("anim-paused");
    setHidden(false);
    expect(document.documentElement).not.toHaveClass("anim-paused");
    off();
  });
});

describe("mascot frame cap", () => {
  /** jsdom has no Web Animations: a stand-in that counts how often it is moved. */
  class FakeAnimation {
    steps = 0;
    effect: { target: Element };
    #time: number | null = 0;
    constructor(target: Element) {
      this.effect = { target };
    }
    get currentTime() {
      return this.#time;
    }
    set currentTime(value: number | null) {
      this.steps += 1;
      this.#time = value;
    }
  }
  class FakeCssAnimation extends FakeAnimation {
    animationName = "breathe";
  }

  let running: FakeAnimation[] = [];
  let off = () => {};
  const mascotPart = () => render(<Character provider="claude" mood="calm" />).container.querySelector(".body")!;

  beforeEach(() => {
    vi.useFakeTimers();
    Object.defineProperty(document, "getAnimations", { configurable: true, value: () => running });
  });

  afterEach(() => {
    off();
    off = () => {};
    running = [];
    Reflect.deleteProperty(document, "getAnimations");
    vi.useRealTimers();
  });

  it("moves the mascots 30 times a second at their real pace", () => {
    const breathe = new FakeCssAnimation(mascotPart());
    running = [breathe];
    off = installMascotFrameCap();
    vi.advanceTimersByTime(10_000);
    expect(MASCOT_FPS).toBe(30);
    expect(breathe.steps / 10).toBeGreaterThan(28);
    expect(breathe.steps / 10).toBeLessThan(31);
    expect(breathe.currentTime).toBeGreaterThan(9_900);
    expect(breathe.currentTime).toBeLessThanOrEqual(10_000);
  });

  it("picks up the animations of a new mood", () => {
    const part = mascotPart();
    off = installMascotFrameCap();
    vi.advanceTimersByTime(1000);
    const jump = new FakeCssAnimation(part);
    running = [jump];
    vi.advanceTimersByTime(1000);
    expect(jump.currentTime).toBeGreaterThan(900);
    expect(jump.currentTime).toBeLessThan(1100);
  });

  it("leaves transitions and animations outside the mascots to the browser", () => {
    const transition = new FakeAnimation(mascotPart());
    const spinner = new FakeCssAnimation(document.body);
    running = [transition, spinner];
    off = installMascotFrameCap();
    vi.advanceTimersByTime(1000);
    expect(transition.steps).toBe(0);
    expect(spinner.steps).toBe(0);
  });

  it("stops while the window is hidden and carries on where it was", () => {
    const breathe = new FakeCssAnimation(mascotPart());
    running = [breathe];
    off = installMascotFrameCap();
    vi.advanceTimersByTime(1000);
    const { steps, currentTime } = breathe;

    setHidden(true);
    vi.advanceTimersByTime(60_000);
    expect(breathe.steps).toBe(steps);
    expect(vi.getTimerCount()).toBe(0);

    setHidden(false);
    vi.advanceTimersByTime(100);
    expect(breathe.steps).toBeGreaterThan(steps);
    expect(breathe.currentTime! - currentTime!).toBeLessThanOrEqual(100);
  });

  it("does not jump ahead after the timer stalled", () => {
    const breathe = new FakeCssAnimation(mascotPart());
    running = [breathe];
    off = installMascotFrameCap();
    const now = vi.spyOn(performance, "now").mockReturnValue(performance.now() + 3_600_000);
    vi.advanceTimersToNextTimer();
    now.mockRestore();
    expect(breathe.steps).toBe(1);
    expect(breathe.currentTime).toBe(250);
  });

  it("holds the animations by the class that character.css pauses", () => {
    off = installMascotFrameCap();
    expect(document.documentElement).toHaveClass("anim-capped");
    expect(characterCss).toMatch(/html\.anim-capped \.mascot \* \{\s*animation-play-state: paused !important;/);
    off();
    expect(document.documentElement).not.toHaveClass("anim-capped");
    expect(vi.getTimerCount()).toBe(0);
  });

  it("keeps the mascots uncapped without the Web Animations API", () => {
    Reflect.deleteProperty(document, "getAnimations");
    off = installMascotFrameCap();
    expect(document.documentElement).not.toHaveClass("anim-capped");
    expect(vi.getTimerCount()).toBe(0);
  });
});
