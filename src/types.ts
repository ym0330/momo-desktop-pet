export type Pose = "idle" | "work";

export interface Bubble {
  id: number;
  x: number;
  y: number;
  r: number;
}

/** Everything MomoPet.vue needs to draw one frame. */
export interface PetState {
  pose: Pose;
  sleeping: boolean;
  eating: boolean;
  /** Being petted (cursor rubbing its head). */
  happy: boolean;
  /** ^ ^ eyes (while eating or happy). */
  happyEyes: boolean;
  /** Work pose: is the left hand on the keyboard (true) or on the mouse (false)? */
  bothHandsOnKeyboard: boolean;
  tapLeft: boolean;
  tapRight: boolean;
  /** Index of the key currently lit up, -1 for none. */
  activeKey: number;
  mouseOffset: { x: number; y: number };
  mouseClicking: boolean;
  /** Pupil offset in SVG units, follows the cursor. */
  eye: { x: number; y: number };
  /** Seconds per gill wiggle; smaller = faster. */
  gillDuration: number;
  bubbles: Bubble[];
}

/** Input events after conversion to window-local CSS pixels. */
export type PetEvent =
  | { kind: "key" }
  | { kind: "click"; button: string }
  | { kind: "move"; x: number; y: number; inside: boolean };
