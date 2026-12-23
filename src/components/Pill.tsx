import { useEffect, useRef } from "react";
import { listen } from "@tauri-apps/api/event";

const WEIGHTS = [0.62, 1, 0.82, 0.55];

export default function Pill() {
  const barRefs = useRef<Array<HTMLSpanElement | null>>([]);

  useEffect(() => {
    let target = 0;
    let smooth = 0;
    let cancelled = false;
    let unlisten: (() => void) | null = null;

    listen<number>("dictation-level", (event) => {
      target = typeof event.payload === "number" ? event.payload : 0;
    })
      .then((fn) => {
        if (cancelled) fn();
        else unlisten = fn;
      })
      .catch(() => {});

    let frame = 0;
    const start = performance.now();

    const tick = (now: number) => {
      target *= 0.93;
      smooth += (target - smooth) * 0.32;
      const t = (now - start) / 1000;
      barRefs.current.forEach((bar, index) => {
        if (!bar) return;
        const wave = 0.74 + 0.26 * Math.sin(t * (8.5 + index * 1.6) + index * 1.4);
        const idle = 0.12 + 0.04 * Math.sin(t * 2.4 + index * 0.9);
        const level = Math.max(smooth, idle);
        const height = 5 + level * 19 * WEIGHTS[index] * wave;
        bar.style.height = `${Math.max(4, Math.min(24, height)).toFixed(2)}px`;
      });
      frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);

    return () => {
      cancelled = true;
      cancelAnimationFrame(frame);
      unlisten?.();
    };
  }, []);

  return (
    <div className="pill" aria-hidden="true">
      <div className="pill-capsule">
        {WEIGHTS.map((_, index) => (
          <span
            key={index}
            className="pill-bar"
            ref={(element) => {
              barRefs.current[index] = element;
            }}
          />
        ))}
      </div>
    </div>
  );
}
