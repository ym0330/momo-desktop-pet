import { onBeforeUnmount, onMounted } from "vue";
import { isTauri } from "./usePetInput";

/**
 * The window is a transparent square, but only Momo itself should block clicks.
 *
 * Whenever the cursor moves, we check whether it is over one of Momo's shapes
 * (elements inside `[data-hit]`). If not, the window ignores the mouse so clicks
 * fall through to whatever is underneath. The tray option "Click-through" makes the whole
 * pet click-through.
 */
export function useClickThrough() {
  let ignoring = false;
  let alwaysThrough = false;
  let setIgnore: ((ignore: boolean) => Promise<void>) | null = null;
  const cleanups: Array<() => void> = [];

  onMounted(async () => {
    if (!isTauri) return;
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    const { listen } = await import("@tauri-apps/api/event");
    const win = getCurrentWindow();
    setIgnore = (ignore) => win.setIgnoreCursorEvents(ignore);

    cleanups.push(
      await listen<boolean>("click-through", ({ payload }) => {
        alwaysThrough = payload;
        apply(payload);
      }),
    );
  });

  onBeforeUnmount(() => cleanups.forEach((cleanup) => cleanup()));

  function apply(ignore: boolean) {
    if (!setIgnore || ignore === ignoring) return;
    ignoring = ignore;
    setIgnore(ignore).catch(() => (ignoring = !ignore));
  }

  /** Call with the cursor position in window CSS pixels. */
  function update(x: number, y: number, inside: boolean) {
    if (alwaysThrough) return apply(true);
    if (!inside) return apply(true);
    const element = document.elementFromPoint(x, y);
    apply(!element?.closest("[data-hit]"));
  }

  return { update };
}
