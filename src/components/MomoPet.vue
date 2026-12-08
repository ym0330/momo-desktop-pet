<script setup lang="ts">
import { computed } from "vue";
import type { PetState } from "../types";
import { KEY_H, boardEdge, boardTop, keys } from "../keyboard";

const props = defineProps<{ state: PetState }>();

// ---- Bindings --------------------------------------------------------------------
const s = computed(() => props.state);
const eyeTransform = computed(() => `translate(${s.value.eye.x.toFixed(2)} ${s.value.eye.y.toFixed(2)})`);
const mouseTransform = computed(
  () => `translate(${s.value.mouseOffset.x.toFixed(2)} ${s.value.mouseOffset.y.toFixed(2)})`,
);
const rootClass = computed(() => ({
  work: s.value.pose === "work",
  sleeping: s.value.sleeping,
  eating: s.value.eating,
  happy: s.value.happy,
}));
</script>

<template>
  <svg
    class="momo"
    :class="rootClass"
    viewBox="0 0 400 400"
    :style="{ '--gill-dur': `${s.gillDuration}s` }"
    stroke="#4A2B3A"
    stroke-linejoin="round"
    stroke-linecap="round"
  >
    <ellipse class="no-hit" cx="200" cy="362" rx="110" ry="11" fill="#4A2B3A" opacity="0.12" stroke="none" />

    <!-- Everything inside data-hit blocks clicks; the rest of the window lets them through. -->
    <g data-hit>
      <g class="tail">
        <path d="M268 292 C326 296 368 258 374 206 C352 236 318 254 282 258 Z" fill="#FFB3C9" stroke-width="5" />
        <path d="M300 270 C330 262 352 240 362 220" fill="none" stroke="#FF8FB1" stroke-width="3" />
      </g>

      <g class="feet">
        <ellipse cx="142" cy="346" rx="24" ry="13" fill="#FFB3C9" stroke-width="5" />
        <ellipse cx="258" cy="346" rx="24" ry="13" fill="#FFB3C9" stroke-width="5" />
        <path d="M132 340 v8 M142 339 v9 M152 340 v8 M248 340 v8 M258 339 v9 M268 340 v8" stroke-width="2.5" />
      </g>

      <g class="body">
        <ellipse cx="200" cy="282" rx="94" ry="72" fill="#FFC2D4" stroke-width="5" />
        <ellipse cx="200" cy="298" rx="58" ry="46" fill="#FFE8EF" stroke="none" />
        <path d="M176 262 q24 -6 48 0 M172 282 q28 -6 56 0" fill="none" stroke="#FFC2D4" stroke-width="3" />
      </g>

      <g class="upper">
        <g class="gill gill-l">
          <path d="M98 122 C72 88 38 90 42 112 C46 132 76 134 98 142 Z" fill="#FF8FB1" stroke-width="5" />
          <path d="M88 160 C52 150 30 168 42 186 C54 200 82 186 94 176 Z" fill="#FF8FB1" stroke-width="5" />
          <path d="M98 198 C70 214 60 240 78 246 C96 252 108 228 112 212 Z" fill="#FF8FB1" stroke-width="5" />
          <path d="M90 128 C74 112 58 108 52 112 M82 170 C64 168 52 174 48 180 M100 212 C88 224 82 236 80 240" fill="none" stroke="#FF6E9C" stroke-width="3" />
        </g>
        <g class="gill gill-r">
          <path d="M302 122 C328 88 362 90 358 112 C354 132 324 134 302 142 Z" fill="#FF8FB1" stroke-width="5" />
          <path d="M312 160 C348 150 370 168 358 186 C346 200 318 186 306 176 Z" fill="#FF8FB1" stroke-width="5" />
          <path d="M302 198 C330 214 340 240 322 246 C304 252 292 228 288 212 Z" fill="#FF8FB1" stroke-width="5" />
          <path d="M310 128 C326 112 342 108 348 112 M318 170 C336 168 348 174 352 180 M300 212 C312 224 318 236 320 240" fill="none" stroke="#FF6E9C" stroke-width="3" />
        </g>

        <g class="head" data-head>
          <ellipse cx="200" cy="170" rx="118" ry="94" fill="#FFC2D4" stroke-width="5" />
          <circle cx="168" cy="102" r="5" fill="#FFA6C2" stroke="none" />
          <circle cx="186" cy="92" r="3.5" fill="#FFA6C2" stroke="none" />
          <circle cx="226" cy="96" r="5" fill="#FFA6C2" stroke="none" />
          <circle cx="244" cy="108" r="3" fill="#FFA6C2" stroke="none" />
          <path d="M118 128 Q132 104 158 94" fill="none" stroke="#FFFFFF" stroke-width="7" opacity="0.65" />
        </g>

        <ellipse class="cheek" cx="124" cy="206" rx="17" ry="10" fill="#FF8FAA" stroke="none" />
        <ellipse class="cheek" cx="276" cy="206" rx="17" ry="10" fill="#FF8FAA" stroke="none" />

        <!-- Eyes: sleeping (closed), happy (^ ^), or open and following the cursor -->
        <g v-if="s.sleeping" fill="none" stroke="#2B1B24" stroke-width="6">
          <path d="M136 176 Q154 192 172 176" />
          <path d="M228 176 Q246 192 264 176" />
        </g>
        <g v-else-if="s.happyEyes" fill="none" stroke="#2B1B24" stroke-width="6">
          <path d="M136 182 Q154 160 172 182" />
          <path d="M228 182 Q246 160 264 182" />
        </g>
        <template v-else>
          <g class="blink">
            <g :transform="eyeTransform" stroke="none">
              <circle cx="154" cy="176" r="21" fill="#2B1B24" />
              <circle cx="161" cy="167" r="8" fill="#FFFFFF" />
              <circle cx="147" cy="186" r="3.5" fill="#FFFFFF" />
            </g>
          </g>
          <g class="blink">
            <g :transform="eyeTransform" stroke="none">
              <circle cx="246" cy="176" r="21" fill="#2B1B24" />
              <circle cx="253" cy="167" r="8" fill="#FFFFFF" />
              <circle cx="239" cy="186" r="3.5" fill="#FFFFFF" />
            </g>
          </g>
        </template>

        <ellipse v-if="s.sleeping" cx="200" cy="212" rx="5" ry="4" fill="#8E2E4C" stroke-width="3" />
        <g v-else class="mouth">
          <path d="M184 202 Q200 230 216 202 Q200 208 184 202 Z" fill="#8E2E4C" stroke-width="4" />
          <path d="M190 214 Q200 226 210 214 Q200 209 190 214 Z" fill="#FF7E9C" stroke="none" />
        </g>
      </g>

      <!-- Idle pose: hugging a strawberry -->
      <template v-if="s.pose === 'idle'">
        <g class="food">
          <path d="M200 322 C178 306 176 284 190 278 C196 276 200 280 200 284 C200 280 204 276 210 278 C224 284 222 306 200 322 Z" fill="#FF5A6E" stroke-width="4.5" />
          <path d="M190 276 L196 268 L200 274 L204 268 L210 276" fill="#6CC56C" stroke-width="3.5" />
          <g fill="#FFE07A" stroke="none">
            <circle cx="192" cy="292" r="1.8" /><circle cx="206" cy="290" r="1.8" /><circle cx="200" cy="302" r="1.8" />
            <circle cx="194" cy="308" r="1.6" /><circle cx="207" cy="304" r="1.6" />
          </g>
        </g>
        <g class="paw">
          <path d="M114 254 C98 262 95 286 110 297 C128 310 152 312 172 308 C181 306 182 286 173 284 C154 282 136 274 126 254 Z" fill="#FFC2D4" stroke-width="4.5" />
          <path d="M162 300 q6 -2 10 -9" fill="none" stroke="#FF9FBB" stroke-width="2.5" />
          <ellipse cx="179" cy="287" rx="5.5" ry="4.5" fill="#FFC2D4" stroke-width="3.2" />
          <ellipse cx="181" cy="297" rx="5.5" ry="4.5" fill="#FFC2D4" stroke-width="3.2" />
          <ellipse cx="177" cy="306" rx="5" ry="4" fill="#FFC2D4" stroke-width="3.2" />
        </g>
        <g class="paw">
          <path d="M286 254 C302 262 305 286 290 297 C272 310 248 312 228 308 C219 306 218 286 227 284 C246 282 264 274 274 254 Z" fill="#FFC2D4" stroke-width="4.5" />
          <path d="M238 300 q-6 -2 -10 -9" fill="none" stroke="#FF9FBB" stroke-width="2.5" />
          <ellipse cx="221" cy="287" rx="5.5" ry="4.5" fill="#FFC2D4" stroke-width="3.2" />
          <ellipse cx="219" cy="297" rx="5.5" ry="4.5" fill="#FFC2D4" stroke-width="3.2" />
          <ellipse cx="223" cy="306" rx="5" ry="4" fill="#FFC2D4" stroke-width="3.2" />
        </g>
      </template>

      <!-- Work pose: keyboard + mouse, both facing Momo -->
      <template v-else>
        <path d="M84 300 L150 300 L154 350 L78 350 Z" fill="#FFE3EC" stroke-width="4" />

        <g class="keyboard">
          <path :d="boardTop" fill="#EEF1F7" stroke-width="4.5" />
          <path :d="boardEdge" fill="#C9D0DE" stroke-width="4.5" />
          <rect
            v-for="(key, i) in keys"
            :key="i"
            :x="key.x"
            :y="key.y"
            :width="key.w"
            :height="KEY_H"
            rx="2"
            :fill="i === s.activeKey ? '#FF8FB1' : '#FFFFFF'"
            stroke-width="1.8"
          />
        </g>

        <g :transform="mouseTransform">
          <g class="mouse">
            <ellipse cx="117" cy="322" rx="20" ry="27" fill="#FFFFFF" stroke-width="4.5" />
            <path d="M97 326 Q117 334 137 326" fill="none" stroke-width="3" />
            <path d="M117 330 L117 349" stroke-width="3" />
            <path v-if="s.mouseClicking" d="M98 330 Q100 346 116 349 L116 331 Q104 331 98 330 Z" fill="#FF8FB1" stroke="none" />
            <rect x="113.5" y="333" width="7" height="10" rx="3.5" fill="#FF8FB1" stroke-width="2.5" />
          </g>
          <g v-if="!s.bothHandsOnKeyboard" class="paw">
            <path d="M114 254 C98 262 94 284 100 298 C106 310 116 316 128 314 C138 312 140 299 132 295 C124 290 128 272 128 254 Z" fill="#FFC2D4" stroke-width="4.5" />
            <ellipse cx="111" cy="316" rx="5" ry="4.5" fill="#FFC2D4" stroke-width="3.2" />
            <ellipse cx="120" cy="319" rx="5" ry="4.5" fill="#FFC2D4" stroke-width="3.2" />
            <ellipse cx="129" cy="317" rx="5" ry="4.5" fill="#FFC2D4" stroke-width="3.2" />
          </g>
        </g>

        <g v-if="s.bothHandsOnKeyboard" class="paw tap" :class="{ down: s.tapLeft }">
          <path d="M114 254 C98 262 96 286 106 298 C118 310 136 316 150 314 C160 313 160 299 152 296 C140 292 132 274 126 254 Z" fill="#FFC2D4" stroke-width="4.5" />
          <ellipse cx="157" cy="315" rx="5" ry="4.5" fill="#FFC2D4" stroke-width="3.2" />
          <ellipse cx="149" cy="318" rx="5" ry="4.5" fill="#FFC2D4" stroke-width="3.2" />
          <ellipse cx="141" cy="316" rx="5" ry="4.5" fill="#FFC2D4" stroke-width="3.2" />
        </g>
        <g class="paw tap" :class="{ down: s.tapRight }">
          <path d="M286 254 C302 262 304 286 294 298 C282 310 264 316 250 314 C240 313 240 299 248 296 C260 292 268 274 274 254 Z" fill="#FFC2D4" stroke-width="4.5" />
          <ellipse cx="243" cy="315" rx="5" ry="4.5" fill="#FFC2D4" stroke-width="3.2" />
          <ellipse cx="251" cy="318" rx="5" ry="4.5" fill="#FFC2D4" stroke-width="3.2" />
          <ellipse cx="259" cy="316" rx="5" ry="4.5" fill="#FFC2D4" stroke-width="3.2" />
        </g>
      </template>
    </g>

    <!-- Effects (never block clicks) -->
    <g class="no-hit" fill="#FFFFFF" fill-opacity="0.75" stroke="#FF8FB1" stroke-width="3">
      <circle v-for="b in s.bubbles" :key="b.id" class="bubble" :cx="b.x" :cy="b.y" :r="b.r" />
    </g>

    <g v-if="s.happy || s.eating" class="no-hit hearts" fill="#FF6E9C" stroke="#4A2B3A" stroke-width="3">
      <path class="heart h1" d="M304 84 C290 72 290 60 300 60 C304 60 304 64 304 66 C304 64 304 60 308 60 C318 60 318 72 304 84 Z" />
      <path class="heart h2" d="M330 112 C320 103 320 95 327 95 C330 95 330 98 330 99 C330 98 330 95 333 95 C340 95 340 103 330 112 Z" />
    </g>

    <g v-if="s.sleeping" class="no-hit zzz" fill="#8E7BAA" stroke="none" font-family="system-ui, sans-serif" font-weight="700">
      <text class="z z1" x="300" y="92" font-size="22">z</text>
      <text class="z z2" x="320" y="66" font-size="30">z</text>
      <text class="z z3" x="346" y="36" font-size="38">Z</text>
    </g>
  </svg>
</template>

<style scoped>
.momo {
  display: block;
  width: 100%;
  height: 100%;
  overflow: visible;
}
.momo * {
  transform-box: fill-box;
}
.no-hit {
  pointer-events: none;
}

/* Idle life: breathing, blinking, gills, tail */
.upper {
  animation: breathe 3.2s ease-in-out infinite;
}
.body {
  transform-origin: 50% 100%;
  animation: squish 3.2s ease-in-out infinite;
}
.gill-l {
  transform-origin: 100% 60%;
  animation: wiggle-l var(--gill-dur) ease-in-out infinite;
}
.gill-r {
  transform-origin: 0% 60%;
  animation: wiggle-r var(--gill-dur) ease-in-out infinite;
}
.blink {
  transform-origin: 50% 50%;
  animation: blink 4.5s infinite;
}
.tail {
  transform-origin: 0% 80%;
  animation: sway 2.8s ease-in-out infinite;
}
.cheek {
  opacity: 0.8;
  transform-origin: 50% 50%;
  transition: opacity 0.3s, transform 0.3s;
}

/* Work pose */
.tap {
  transition: transform 60ms ease-out;
}
.tap.down {
  transform: translateY(4px);
}

/* Eating: strawberry goes to the mouth, chew chew, puffy cheeks, then a new strawberry */
.eating .food {
  transform-origin: 50% 50%;
  animation: eat-food 2.4s ease-in-out forwards;
}
.eating .paw {
  animation: lift-paws 2.4s ease-in-out;
}
.eating .mouth {
  transform-origin: 50% 0%;
  animation: chew 2.4s linear;
}
.eating .cheek {
  animation: puff 2.4s ease-in-out;
}

/* Petting: gills flutter and cheeks glow */
.happy .gill-l {
  animation: flutter-l 0.35s ease-in-out infinite;
}
.happy .gill-r {
  animation: flutter-r 0.35s ease-in-out infinite;
}
.happy .cheek {
  opacity: 1;
  transform: scale(1.15);
}

.heart {
  transform-origin: 50% 100%;
  animation: heart 1.2s ease-out infinite;
}
.h2 {
  animation-delay: 0.4s;
}

/* Sleeping: slow breathing, droopy gills, Zzz */
.sleeping .upper {
  animation-duration: 5.5s;
}
.sleeping .gill-l {
  animation: none;
  transform: rotate(10deg);
}
.sleeping .gill-r {
  animation: none;
  transform: rotate(-10deg);
}
.z {
  animation: zzz 3s ease-in-out infinite;
  opacity: 0;
}
.z2 {
  animation-delay: 0.6s;
}
.z3 {
  animation-delay: 1.2s;
}

.bubble {
  transform-origin: 50% 50%;
  animation: rise 1.6s ease-out forwards;
}

@keyframes breathe {
  0%, 100% { transform: translateY(0); }
  50% { transform: translateY(-4px); }
}
@keyframes squish {
  0%, 100% { transform: scale(1, 1); }
  50% { transform: scale(1.02, 0.98); }
}
@keyframes wiggle-l {
  0%, 100% { transform: rotate(0deg); }
  50% { transform: rotate(-7deg); }
}
@keyframes wiggle-r {
  0%, 100% { transform: rotate(0deg); }
  50% { transform: rotate(7deg); }
}
@keyframes flutter-l {
  0%, 100% { transform: rotate(-4deg); }
  50% { transform: rotate(-14deg); }
}
@keyframes flutter-r {
  0%, 100% { transform: rotate(4deg); }
  50% { transform: rotate(14deg); }
}
@keyframes blink {
  0%, 92%, 100% { transform: scaleY(1); }
  95% { transform: scaleY(0.1); }
}
@keyframes sway {
  0%, 100% { transform: rotate(0deg); }
  50% { transform: rotate(6deg); }
}
@keyframes eat-food {
  0% { transform: translate(0, 0) scale(1); opacity: 1; }
  28% { transform: translate(0, -78px) scale(0.85); }
  44% { transform: translate(0, -80px) scale(0.45); }
  58% { transform: translate(0, -80px) scale(0); opacity: 1; }
  59% { transform: translate(0, 0) scale(0); opacity: 0; }
  85% { transform: translate(0, 0) scale(0); opacity: 0; }
  100% { transform: translate(0, 0) scale(1); opacity: 1; }
}
@keyframes lift-paws {
  0%, 100% { transform: translateY(0); }
  22%, 55% { transform: translateY(-14px); }
}
@keyframes chew {
  0%, 30%, 42%, 54%, 66%, 100% { transform: scaleY(1); }
  36%, 48%, 60% { transform: scaleY(0.35); }
}
@keyframes puff {
  0%, 35%, 100% { transform: scale(1); }
  55%, 80% { transform: scale(1.45); }
}
@keyframes heart {
  0% { transform: translateY(6px) scale(0.3); opacity: 0; }
  30% { transform: translateY(0) scale(1); opacity: 1; }
  100% { transform: translateY(-18px) scale(0.9); opacity: 0; }
}
@keyframes zzz {
  0% { transform: translate(-6px, 8px); opacity: 0; }
  30% { opacity: 1; }
  100% { transform: translate(6px, -10px); opacity: 0; }
}
@keyframes rise {
  0% { transform: translateY(16px) scale(0.3); opacity: 0; }
  25% { opacity: 1; }
  100% { transform: translateY(-40px) scale(1); opacity: 0; }
}

@media (prefers-reduced-motion: reduce) {
  .upper, .body, .gill, .blink, .tail, .heart, .z, .bubble {
    animation: none !important;
  }
}
</style>
