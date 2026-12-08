# 桃桃 Momo 🌸 — 陪你打字的六角恐龙桌面宠物

[English](README.md) · **简体中文**

一只粉红色的六角恐龙住在你的桌面上：你打字它也打字，你动滑鼠它也动滑鼠，点它会吃草莓，摸摸头会害羞，太久没理它就会睡着。

![Momo 的六种状态](docs/states.png)

## 功能

| | |
|---|---|
| ⌨️ **跟着你打字** | 在任何程序里打字，桃桃都会跟着敲键盘，按到的键会亮起来。打越快外鳃抖越快，打得飞快时还会吐泡泡。 |
| 🖱️ **跟着你用滑鼠** | 你移动滑鼠时，它会把一只手放回滑鼠上，跟着你的方向移动；你点击时它也同步按一下。 |
| 👀 **眼睛跟着游标** | 不管游标在屏幕的哪里，桃桃都会看着它。 |
| 🍓 **点它会吃草莓** | 草莓送进嘴里、嚼嚼嚼、脸颊鼓起来，然后变出一颗新的。 |
| 💕 **摸摸头** | 游标在它头上来回摸几下，外鳃会开心地扇动、冒出爱心。 |
| 😴 **会睡觉** | 一分钟没有任何操作就会睡着，一有动静就醒来。 |
| 🪟 **不挡你做事** | 窗口透明、永远在最上层；只有桃桃身体本身能点到，旁边的空白处可以直接点到下面的程序。 |
| 🧲 **随意拖动** | 按住桃桃拖到任何地方，下次打开还在同一个位置。 |
| 🔔 **系统托盘** | 显示/隐藏、大小（小/中/大）、滑鼠穿透、开机自动启动、语言（English / 简体中文）、退出。 |

托盘菜单预设为英文，系统语言是中文时会自动显示中文，也可以在 **Language / 语言** 里随时切换。

## 🔒 隐私

桃桃需要监听全局键盘和滑鼠才能跟着你动，所以这里说清楚它做了什么、没做什么：

- **只知道「有按键」，不知道「按了哪个键」**：Rust 那一侧收到按键时，只传一个 `key` 事件给画面，按键内容在一开始就被丢掉了（见 [`src-tauri/src/input.rs`](src-tauri/src/input.rs)）。
- **不记录、不存档、不联网**：所有输入只在内存里用来驱动动画，程序没有任何网络请求。
- 程序码完全开源，欢迎检查。

## 下载

到 [Releases](../../releases) 下载最新版本，支持 Windows 10 / 11：

- `Momo_x.x.x_x64-setup.exe`：安装版（有开始菜单捷径，可开机自动启动）
- `Momo-portable.exe`：免安装，双击直接启动

因为 exe 没有数字签名，Windows 可能会出现"已保护你的电脑"，点 **更多信息 → 仍要运行** 即可。

## 自己编译

**需要：**
- [Node.js](https://nodejs.org/) 18 以上
- [Rust](https://www.rust-lang.org/tools/install)（安装时选默认的 MSVC 工具链）
- Microsoft C++ Build Tools 和 WebView2（Windows 11 自带 WebView2），详见 [Tauri 环境准备](https://v2.tauri.app/start/prerequisites/)

```bash
npm install

npm run tauri:dev     # 开发模式，改程序码会自动刷新
npm run tauri:build   # 打包 Windows 安装档 → src-tauri/target/release/bundle/nsis/
npm run dev           # 只在浏览器里预览动画（不需要 Rust）
```

浏览器预览时可以在网址后加 `?demo=work`、`?demo=eat`、`?demo=happy`、`?demo=sleep` 直接看某个状态。

推上 GitHub 后，[GitHub Actions](.github/workflows/build.yml) 会在 Windows 机器上自动编译安装版和免安装版（Actions → 最新一次 → Artifacts）；推一个 `v0.1.0` 这样的 tag 会自动建立 Release 草稿。

## 项目结构

```
src/
  App.vue                     状态机：打字 / 滑鼠 / 吃东西 / 摸头 / 睡觉，以及拖动和点击判断
  components/MomoPet.vue      桃桃本体（SVG）和所有 CSS 动画
  composables/usePetInput.ts  接收全局键盘滑鼠事件（浏览器预览时改用网页事件）
  composables/useClickThrough.ts  只有桃桃身上能点，空白处滑鼠穿透
  keyboard.ts                 小键盘的透视几何
src-tauri/
  src/input.rs                全局键盘滑鼠监听（rdev），不传按键内容
  src/tray.rs                 系统托盘菜单
  src/i18n.rs                 托盘菜单文字（English / 简体中文）
  src/lib.rs                  插件：单一实例、开机自启、记住窗口位置
docs/
  momo-idle.svg, momo-typing.svg  原始角色设计稿
```

## 自订

- **调整反应**：`src/App.vue` 最上面的常数，例如几秒后睡觉 `SLEEP_AFTER_MS`、摸头的灵敏度 `PET_DISTANCE`。
- **换造型或配色**：角色全部在 `src/components/MomoPet.vue` 里，每个部位都是独立的 `<g>`（`gill-l`、`head`、`cheek`、`mouth`、`food`、`paw` …），可以直接改颜色或换成你自己画的 SVG。

## 接下来想做

- [ ] 更多待机彩蛋：吐泡泡、在水里漂浮、伸懒腰
- [ ] 打字统计：今天陪你打了多少字
- [ ] 换装：帽子、围巾、节日造型
- [ ] 更多语言

## 授权

[MIT](LICENSE) © 2026 Tey Yoong Ming

桃桃 Momo 的角色设计是本项目原创，和程序码一样以 MIT 授权释出。
