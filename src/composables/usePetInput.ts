import { onBeforeUnmount, onMounted } from "vue";
import type { PetEvent } from "../types";

/** True when running inside the Tauri app, false in a normal browser tab (npm run dev). */
export const isTauri = "__TAURI_INTERNALS__" in window;

type RawInput =
  | { kind: "key" }
  | { kind: "click"; button: string }
  | { kind: "move"; x: number; y: number };

/**
 * Delivers keyboard / mouse activity to `handler`.
 *
 * - In the desktop app, events come from the Rust global listener, so Momo reacts
 *   to typing in any program. Mouse positions arrive in physical screen pixels and
 *   are converted to this window's CSS pixels here.
 * - In a browser tab, it falls back to DOM events on the page, which is handy for
 *   working on animations with `npm run dev`.
 */
export function usePetInput(handler: (event: PetEvent) => void) {
  const cleanups: Array<() => void> = [];

  onMounted(async () => {
    if (isTauri) {
      const { listen } = await import("@tauri-apps/api/event");
      const { getCurrentWindow } = await import("@tauri-apps/api/window");
      const win = getCurrentWindow();

      let position = await win.outerPosition();
      let scale = await win.scaleFactor();
      cleanups.push(await win.onMoved(({ payload }) => (position = payload)));
      cleanups.push(await win.onScaleChanged(({ payload }) => (scale = payload.scaleFactor)));

      cleanups.push(
        await listen<RawInput>("pet-input", ({ payload }) => {
          if (payload.kind !== "move") {
            handler(payload);
            return;
          }
          const x = (payload.x - position.x) / scale;
          const y = (payload.y - position.y) / scale;
          const inside = x >= 0 && y >= 0 && x <= window.innerWidth && y <= window.innerHeight;
          handler({ kind: "move", x, y, inside });
        }),
      );
      return;
    }

    document.body.classList.add("browser-preview");
    const onKey = () => handler({ kind: "key" });
    const onDown = (e: MouseEvent) =>
      handler({ kind: "click", button: ["left", "middle", "right"][e.button] ?? "other" });
    const onMove = (e: MouseEvent) => handler({ kind: "move", x: e.clientX, y: e.clientY, inside: true });
    window.addEventListener("keydown", onKey);
    window.addEventListener("mousedown", onDown);
    window.addEventListener("mousemove", onMove);
    cleanups.push(() => {
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("mousedown", onDown);
      window.removeEventListener("mousemove", onMove);
    });
  });

  onBeforeUnmount(() => cleanups.forEach((cleanup) => cleanup()));
}
