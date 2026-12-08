# Momo 🌸 — an axolotl desktop pet that types along with you

**English** · [简体中文](README.zh-CN.md)

Momo is a little pink axolotl that lives on your desktop. When you type, Momo types. When you use the mouse, Momo uses its mouse. Click it to feed it a strawberry, rub its head to make it blush, and leave it alone for a while and it falls asleep.

Built with **Tauri v2**, **Rust** and **Vue 3**. For Windows 10 / 11.

![Momo's six states](docs/states.png)

## Features

| | |
|---|---|
| ⌨️ **Types with you** | Type in any app and Momo taps along on its little keyboard, lighting up keys. The faster you type, the faster its gills wiggle, and really fast typing makes it blow bubbles. |
| 🖱️ **Mouses with you** | Move your mouse and Momo puts a hand back on its own mouse and follows your direction; click and it clicks too. |
| 👀 **Watches your cursor** | Its eyes follow the cursor anywhere on screen. |
| 🍓 **Click to feed** | The strawberry goes into its mouth, chomp chomp, puffy cheeks, then a new strawberry appears. |
| 💕 **Head pats** | Rub the cursor back and forth over its head: gills flutter and hearts pop out. |
| 😴 **Naps** | After a minute without any input it falls asleep, and wakes up as soon as you're back. |
| 🪟 **Stays out of your way** | Transparent and always on top. Only Momo's body catches clicks; the empty space around it lets clicks through to the app underneath. |
| 🧲 **Drag anywhere** | Hold and drag Momo anywhere. It remembers where it was next time. |
| 🔔 **Tray menu** | Show / hide, size (S / M / L), click-through, start with Windows, language (English / 简体中文), quit. |

The tray menu uses English by default and switches to Chinese automatically on a Chinese system. You can change it any time under **Language / 语言**.

## 🔒 Privacy

Momo listens to global keyboard and mouse input so it can react to what you do. Here is exactly what it does and does not do:

- **It knows *that* a key was pressed, never *which* key.** The Rust listener throws the key code away immediately and only forwards a plain `key` event (see [`src-tauri/src/input.rs`](src-tauri/src/input.rs)).
- **Nothing is logged, saved or sent anywhere.** Input only drives the animation, in memory. The app makes no network requests.
- It's all open source, so you can check for yourself.

## Download

Grab the latest build from [Releases](../../releases):

- `Momo_x.x.x_x64-setup.exe` — installer (Start menu shortcut, can start with Windows)
- `Momo-portable.exe` — no install, just double-click

Windows may show a blue "Windows protected your PC" screen because the exe isn't code-signed. Click **More info → Run anyway**.

## Build it yourself

**Requirements**
- [Node.js](https://nodejs.org/) 18+
- [Rust](https://www.rust-lang.org/tools/install) (the default MSVC toolchain)
- Microsoft C++ Build Tools and WebView2 (built into Windows 11). See [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```bash
npm install

npm run tauri:dev     # run the app with hot reload
npm run tauri:build   # build the Windows installer → src-tauri/target/release/bundle/nsis/
npm run dev           # preview the animations in a browser (no Rust needed)
```

In the browser preview, add `?demo=work`, `?demo=eat`, `?demo=happy` or `?demo=sleep` to the URL to jump to a state.

No local setup? Push to GitHub and the [GitHub Actions workflow](.github/workflows/build.yml) builds the Windows installer and portable exe for you (Actions → latest run → Artifacts). Pushing a tag like `v0.1.0` also drafts a Release.

## Project structure

```
src/
  App.vue                         State machine: typing / mouse / eating / petting / sleeping, drag vs click
  components/MomoPet.vue          Momo itself (SVG) and all CSS animations
  composables/usePetInput.ts      Receives global keyboard & mouse events (DOM events in browser preview)
  composables/useClickThrough.ts  Only Momo's body is clickable; empty space passes clicks through
  keyboard.ts                     Perspective geometry of the little keyboard
src-tauri/
  src/input.rs                    Global keyboard & mouse listener (rdev), never forwards key codes
  src/tray.rs                     Tray menu
  src/i18n.rs                     Tray menu text (English / 简体中文)
  src/lib.rs                      Plugins: single instance, autostart, remember window position
docs/
  momo-idle.svg, momo-typing.svg  Original character artwork
```

## Customising

- **Behaviour**: the constants at the top of `src/App.vue`, e.g. `SLEEP_AFTER_MS` (time before napping) or `PET_DISTANCE` (head-pat sensitivity).
- **Look**: the whole character is in `src/components/MomoPet.vue`. Every part is its own `<g>` (`gill-l`, `head`, `cheek`, `mouth`, `food`, `paw` …), so you can recolour it or swap in your own SVG.
- **Translations**: add a language in `src-tauri/src/i18n.rs`.

## Roadmap

- [ ] More idle animations: blowing bubbles, floating, stretching
- [ ] Typing stats: how many keys Momo typed with you today
- [ ] Outfits: hats, scarves, seasonal looks
- [ ] More languages

## License

[MIT](LICENSE) © 2026 Tey Yoong Ming

The Momo character is original to this project and released under the same MIT license as the code.
