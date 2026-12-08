<script setup lang="ts">
import { onBeforeUnmount, onMounted, reactive } from "vue";
import MomoPet from "./components/MomoPet.vue";
import { isTauri, usePetInput } from "./composables/usePetInput";
import { useClickThrough } from "./composables/useClickThrough";
import { keys } from "./keyboard";
import type { PetEvent, PetState } from "./types";

// ---- Tuning ----------------------------------------------------------------------
const WORK_AFTER_KEY_MS = 3000; // stay at the keyboard this long after the last key
const WORK_AFTER_MOUSE_MS = 1500; // ...or after the last mouse activity
const MOUSE_HAND_MS = 1200; // left hand goes back to the mouse when it was used recently
const SLEEP_AFTER_MS = 60_000; // fall asleep after a minute of no input
const EAT_MS = 2400;
const HAPPY_MS = 1800;
const PET_DISTANCE = 450; // px of head rubbing (within PET_WINDOW_MS) to make Momo happy
const PET_WINDOW_MS = 1200;

const state = reactive<PetState>({
  pose: "idle",
  sleeping: false,
  eating: false,
  happy: false,
  happyEyes: false,
  bothHandsOnKeyboard: true,
  tapLeft: false,
  tapRight: false,
  activeKey: -1,
  mouseOffset: { x: 0, y: 0 },
  mouseClicking: false,
  eye: { x: 0, y: 0 },
  gillDuration: 2.4,
  bubbles: [],
});

const now = () => performance.now();
let lastKeyAt = -Infinity;
let lastMouseAt = -Infinity;
let lastInputAt = now();
const keyTimes: number[] = [];
let cursor: { x: number; y: number } | null = null;
/** Is the cursor over Momo's own window? Mouse use there is you playing with Momo, not working. */
let cursorOnMomo = false;
let lastCursor: { x: number; y: number } | null = null;
const mouseVelocity = { x: 0, y: 0 };
let tapNextLeft = true;
let bubbleId = 0;
const timers = new Set<number>();

function later(ms: number, fn: () => void) {
  const id = window.setTimeout(() => {
    timers.delete(id);
    fn();
  }, ms);
  timers.add(id);
}

// ---- Reacting to input -----------------------------------------------------------
const clickThrough = useClickThrough();

function onInput(event: PetEvent) {
  const t = now();
  lastInputAt = t;
  if (state.sleeping) state.sleeping = false;

  if (event.kind === "key") {
    lastKeyAt = t;
    keyTimes.push(t);
    typeOneKey();
  } else if (event.kind === "click") {
    if (cursorOnMomo) return;
    lastMouseAt = t;
    state.mouseClicking = true;
    later(140, () => (state.mouseClicking = false));
  } else {
    cursor = { x: event.x, y: event.y };
    cursorOnMomo = isTauri && event.inside;
    if (lastCursor && !cursorOnMomo) {
      const dx = event.x - lastCursor.x;
      const dy = event.y - lastCursor.y;
      if (Math.hypot(dx, dy) > 2) {
        lastMouseAt = t;
        mouseVelocity.x += dx;
        mouseVelocity.y += dy;
      }
    }
    lastCursor = cursor;
    clickThrough.update(event.x, event.y, event.inside);
  }
}

usePetInput(onInput);

function typingRate() {
  const t = now();
  while (keyTimes.length && t - keyTimes[0] > 2000) keyTimes.shift();
  return keyTimes.length / 2; // keys per second
}

function typeOneKey() {
  const useLeft = state.bothHandsOnKeyboard && tapNextLeft;
  tapNextLeft = !tapNextLeft;
  if (useLeft) {
    state.tapLeft = true;
    later(90, () => (state.tapLeft = false));
  } else {
    state.tapRight = true;
    later(90, () => (state.tapRight = false));
  }

  state.activeKey = Math.floor(Math.random() * keys.length);
  const lit = state.activeKey;
  later(120, () => {
    if (state.activeKey === lit) state.activeKey = -1;
  });

  // Typing fast? Momo gets excited and blows bubbles.
  if (typingRate() >= 5 && state.bubbles.length < 6 && Math.random() < 0.5) {
    const bubble = { id: bubbleId++, x: 312 + Math.random() * 50, y: 70 + Math.random() * 40, r: 4 + Math.random() * 6 };
    state.bubbles.push(bubble);
    later(1600, () => {
      state.bubbles = state.bubbles.filter((b) => b.id !== bubble.id);
    });
  }
}

// ---- Feeding (click) and petting (rub the head) ---------------------------------
function feed() {
  if (state.eating) return;
  lastInputAt = now();
  state.sleeping = false;
  state.eating = true;
  later(900, () => (state.happyEyes = true));
  later(EAT_MS - 300, () => (state.happyEyes = false));
  later(EAT_MS, () => (state.eating = false));
}

function makeHappy() {
  if (state.happy) return;
  state.happy = true;
  state.happyEyes = true;
  later(HAPPY_MS, () => {
    state.happy = false;
    if (!state.eating) state.happyEyes = false;
  });
}

// Pointer handling on the pet itself: a click feeds Momo, a drag moves the window.
let pressStart: { x: number; y: number } | null = null;
let dragging = false;
let rubDistance = 0;
let rubStartedAt = 0;

function onPointerDown(e: PointerEvent) {
  if (e.button !== 0) return;
  pressStart = { x: e.screenX, y: e.screenY };
  dragging = false;
}

async function onPointerMove(e: PointerEvent) {
  if (pressStart && e.buttons & 1 && !dragging) {
    if (Math.hypot(e.screenX - pressStart.x, e.screenY - pressStart.y) > 4) {
      dragging = true;
      pressStart = null;
      if (isTauri) {
        const { getCurrentWindow } = await import("@tauri-apps/api/window");
        await getCurrentWindow().startDragging();
      }
    }
    return;
  }

  // Rubbing the head without pressing a button = petting.
  if (!e.buttons && (e.target as Element | null)?.closest("[data-head]")) {
    const t = now();
    if (t - rubStartedAt > PET_WINDOW_MS) {
      rubStartedAt = t;
      rubDistance = 0;
    }
    rubDistance += Math.abs(e.movementX) + Math.abs(e.movementY);
    if (rubDistance > PET_DISTANCE) {
      rubDistance = 0;
      makeHappy();
    }
  }
}

function onPointerUp(e: PointerEvent) {
  const wasClick = pressStart && !dragging;
  pressStart = null;
  dragging = false;
  if (wasClick && (e.target as Element | null)?.closest("[data-hit]")) feed();
}

// ---- Animation loop --------------------------------------------------------------
let frame = 0;
const EYE_MAX = 7; // SVG units

function tick() {
  const t = now();

  // Pose
  const working = t - lastKeyAt < WORK_AFTER_KEY_MS || t - lastMouseAt < WORK_AFTER_MOUSE_MS;
  state.pose = working && !state.eating ? "work" : "idle";
  state.bothHandsOnKeyboard = t - lastMouseAt > MOUSE_HAND_MS;
  if (!state.sleeping && !state.eating && !state.happy && t - lastInputAt > SLEEP_AFTER_MS) state.sleeping = true;

  // Gills wiggle faster the faster you type
  const rate = typingRate();
  const targetDuration = state.pose === "work" ? Math.max(0.25, 0.9 - rate * 0.065) : 2.4;
  state.gillDuration += (targetDuration - state.gillDuration) * 0.1;

  // The mouse in Momo's hand follows your real mouse a little
  mouseVelocity.x *= 0.8;
  mouseVelocity.y *= 0.8;
  const clamp = (v: number, m: number) => Math.max(-m, Math.min(m, v));
  state.mouseOffset.x = clamp(mouseVelocity.x * 0.12, 8);
  state.mouseOffset.y = clamp(mouseVelocity.y * 0.12, 6);

  // Eyes look at the cursor
  const svg = document.querySelector("svg.momo");
  if (cursor && svg) {
    const box = svg.getBoundingClientRect();
    const eyesX = box.left + (200 / 400) * box.width;
    const eyesY = box.top + (176 / 400) * box.height;
    const dx = cursor.x - eyesX;
    const dy = cursor.y - eyesY;
    const dist = Math.hypot(dx, dy) || 1;
    const reach = Math.min(1, dist / 160) * EYE_MAX;
    state.eye.x += ((dx / dist) * reach - state.eye.x) * 0.25;
    state.eye.y += ((dy / dist) * reach - state.eye.y) * 0.25;
  }

  frame = requestAnimationFrame(tick);
}

// Browser preview helpers: ?demo=work | eat | happy | sleep
function applyDemo() {
  if (isTauri) return;
  const demo = new URLSearchParams(location.search).get("demo");
  if (demo === "work") {
    lastKeyAt = Infinity;
    lastMouseAt = Infinity; // keep one hand on the mouse for the screenshot
  }
  if (demo === "eat") feed();
  if (demo === "happy") makeHappy();
  if (demo === "sleep") lastInputAt = -Infinity;
}

onMounted(() => {
  applyDemo();
  frame = requestAnimationFrame(tick);
});

onBeforeUnmount(() => {
  cancelAnimationFrame(frame);
  timers.forEach((id) => clearTimeout(id));
});
</script>

<template>
  <main
    class="stage"
    @pointerdown="onPointerDown"
    @pointermove="onPointerMove"
    @pointerup="onPointerUp"
    @contextmenu.prevent
  >
    <MomoPet :state="state" />
  </main>
</template>

<style scoped>
.stage {
  width: 100%;
  height: 100%;
  cursor: grab;
}
.stage:active {
  cursor: grabbing;
}
</style>
