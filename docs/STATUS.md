# Tako-win 现状（STATUS）

> 一眼看「现在到哪了」。缝什么、按什么顺序缝在 [`ROADMAP.md`](./ROADMAP.md)；验收三档在 [`ACCEPTANCE.md`](./ACCEPTANCE.md)；流水账在 [`PROGRESS.md`](./PROGRESS.md)（**还是 Mac 时代的记录，尚未迁过来**）。
> 本文件只回答三件事：版本是多少、每个模块真到哪一步、还差什么才算「能用」。
> 最后核对：2026-12-20 14:45 CST。

## 一句话

版本 **0.4.0**，手长出来了：`click` / `fill` 进了 main（`reach.rs`），先 `PostMessage`（目标不必在前台、不动真指针），不行才 `SendInput`，主人一动就让位。**对 checkout 的编译与测试已经全绿：49 passed / 0 failed（run `50592258589`，`TEST_EXIT=0 / EXIT=0`）**。但它一次真机都没跑过——按 ACCEPTANCE 的口径，这叫「一半」，不叫「能用」。0.5 的前两小块已开工：`say` 窗口与气泡定位（`say.rs::place`），以及逐字浮现与停留时长（`say.html` + `say.rs::hold_ms_for`）。语音、记录器 loop 仍是空的。

## 怎么走到这里的

1. **窗口能立起来了**：Tauri v2 + 两个窗口（面板 365×700、章鱼 180×180），Python brain 作为 sidecar 起在随机端口。
2. **章鱼会呼吸、会躲、会贴边**（`goo.rs`）：6 态状态机、`WM_NCHITTEST` 拖动热区、贴边吸附、全屏应用不吸。
3. **brain 会答话**（`agent.rs` + `bridge.rs`）：OpenAI 兼容网关，走本机 127.0.0.1，不把 key 写进仓库。
4. **第一次真机跑起来**（`31a6f5c` 起）：章鱼浮在桌面上、面板能开、能对话。截图在 `docs/` 之外，未入库。
5. **首次对真实代码验证**（run `50467756005`）：36 passed / `TEST_EXIT=0`。
6. **`bridge.rs` 成形**：前端 `invoke` → 命令层 → brain HTTP，失败有回头路。
7. **`hands.rs` 成型**（44.8 KB）：17 个工具、`/native/next` 长轮询、礼让闸门、墨圈 `show_marker`。
8. **手接上了**（`1fbf7f1` + `6dd3f63`）：新增 `reach.rs` 18.5 KB；`hands.rs` 加 `"click" | "fill"` 分发与 `locate()`（走查窗口树但不画环，不动已跑通的 `point_within`）；`main.rs` 加 `mod reach;`。
9. **编译红过三轮，修的是 Win32 调用签名**：
   - run `50513660155`：`ScreenToClient` 不在 `WindowsAndMessaging`，在 `Graphics::Gdi`。
   - run `50514607020`：它返回 `BOOL` 不是 `Result`，改成 `.0 == 0` 判错。
   - 同轮：`SetForegroundWindow` / `GetForegroundWindow` 的路径也一并改到 `Graphics::Gdi`。
10. **`point` 的墨圈写完了**：`CreateWindowExW` + `WS_EX_LAYERED|TRANSPARENT|NOACTIVATE|TOOLWINDOW`，`UpdateLayeredWindow` 画圆角轮廓（`STROKE = 2.5`、`PAD = 6`、`INK = (0x0E,0x0E,0x0F)`），900 ms 自毁。
11. **编译全绿**（run `50515130784`）：**40 passed / 0 failed**。
12. **心跳第一次跑，校正了三处文档漂移**：`ACCEPTANCE.md` 写着 `point`「屏幕上不画圈」、`step` / `fill`「没有」，`STATUS.md` 跟着复述了一遍。但 main 里的代码不是这样：`hands.rs::show_marker` 一直在画圈（`UpdateLayeredWindow`），`hands.rs:545` 早已把 `"click" | "fill"` 分发给 `reach.rs`。三处改成「代码在、未真机」。
13. **把「真机验收为什么不能远程代跑」查清了**：命令只有一条路进得来——brain 的 `Hands.native()` 把命令放进 `outbox`，tauri 侧长轮询 `/native/next` 取走、执行、回 `/native/result`（`hands.rs:87` 的 `serve` 就是这个循环）。`?t=` 那个 token 在进程里生成，外部脚本拿不到，所以 `click` / `fill` / 墨圈只能由一次真实对话触发，没有旁路可以替跑。顺手把 `tauri.conf.json` 的 `version` 从 `0.3.20` 对齐到 `0.4.0`，跟 `VERSION` 一致——之前这两个数一直不是一回事。
14. **0.5 开工：气泡的窗口与定位**（`say`，第三个窗口）。`tauri.conf.json` 加 `say` 窗：320×92、透明、无边框、置顶、不进任务栏、`focus:false`、`visible:false`；`main.rs` 给它套上和章鱼同一件外衣（`no_activate`：`WS_EX_NOACTIVATE | WS_EX_LAYERED`），并注册 `say_text` 命令；新增 `say.rs` 与 `assets/say.html`。有正确答案的那一半是 `place()`：默认在章鱼正上方居中，上方放不下就翻到下方，都不行就贴屏幕上沿，左右夹进当前屏幕——`Rect` 自带原点，所以第二块屏（x=1920）不会被夹回第一块。**5 条单测覆盖这四种情形 + 第二屏原点；CI 全绿：run `50587239003`，45 passed（本轮新增 5 条）。** 到点自动收起（`HOLD_MS = 3000`，是隐藏不是淡出）；逐字浮现、新手提示去重都还没写；窗口跑起来长什么样**未真机**。

15. **气泡开始说话：逐字浮现 + 停留时长跟着句子走**。`say.html` 不再一次性写满——55 ms 一个字，标点（`，。！？；：、…—,.!?;:`）后再停 180 ms 半拍；新句子会取消还没写完的旧句子，不排队。`say.rs` 的 `HOLD_MS = 3000` 换成了 `hold_ms_for(text)`：按同一套逐字/标点节奏算出写完要多久，再多给 1600 ms 收尾，下限 3 s、上限 12 s——原来固定 3 s 会把长句「写一半就被收走」。**4 条新单测（下限、覆盖写完时间、标点加成、上限）+ 老 5 条，共 9 条在本机用 rustc 直接跑过**；另用 node 把 `say.html` 的脚本在假计时器里跑了一遍，逐句核对「写完耗时 ≤ 停留时长」（实测余量 1.6–3.0 s），并验证换句会取消旧句。**CI 全绿：run `50592258589`，49 passed（45 + 4）。** 气泡的观感仍**未真机**——这台机器起不了 Tauri 窗口。

## 模块到哪了

### 外观（`goo.rs`，31,026 B）

| 项 | 证据 |
|---|---|
| 框 | 180×180 透明窗，画布画章鱼 |
| 吸附 | 贴屏幕边、贴窗口边，`WM_NCHITTEST` 拖动热区 |
| 全屏应用 | 默认不吸 |
| 状态机 | 6 态：idle / walk / sit / sleep / drag / talk |

### 手（`hands.rs` 44.8 KB + `reach.rs` 18.5 KB）

| 工具 | 状态 |
|---|---|
| `look` / `windows` / `resolve` / `bringForward` | 有；`look` 走 UIA + OCR 双路 |
| `point` / `look` / `windows` / `resolve` / `bringForward` | 有；`point` 的墨圈也已实现（`show_marker`：`UpdateLayeredWindow` 圆角轮廓 + click-through + 900 ms 自毁），**未真机** |
| `click` / `fill` | 有（`reach.rs`）：`PostMessage` 优先，失败退 `SendInput`（要求前台 + 主人静默 900 ms） |
| `step` | 有（`hands.rs`） |
| 礼让 | `Gate`：主人一动就停手，17 个工具都过闸 |
| 只填不发 | 是 |

### 说话（`say.rs` + `assets/say.html`）

| 项 | 证据 |
|---|---|
| 窗口 | `say` 窗 320×92，透明无边框置顶不进任务栏，`WS_EX_NOACTIVATE` |
| 定位 | `place()`：上 / 下 / 贴边 / 夹屏，5 条单测 |
| 逐字 | `say.html`：55 ms/字，标点后停 180 ms |
| 停留 | `hold_ms_for()`：写完耗时 + 1600 ms，3–12 s，4 条单测 |
| 观感 | **未真机** |

### 语音 / 记录器

一行没写。`recorder/runner.rs::tick()` 还是 `TODO(wire)`。

## 还差什么才算「能用」

按 [`ACCEPTANCE.md`](./ACCEPTANCE.md) 的三档，现在「手」全部停在**一半**：

- `click` / `fill`：代码绿了，但没在任何真窗口上跑过
- `point`：圈画得出来（`hands.rs::show_marker`），但没人在真机上亲眼见过一次
- 章鱼「会说话」：`say` 窗、气泡定位（`say.rs::place`）、逐字浮现与停留时长（`say.html` + `say.rs::hold_ms_for`）都有了；但一次都没在真机上见过，新手提示也一句没说过

## 下一步

见 [`ROADMAP.md`](./ROADMAP.md)。`0.4.x` 的代码已经齐了，卡在没上过真机；`0.5` 已经开了头（`say` 窗 + `place()` + 逐字浮现），下一小步是**新手提示只出现一次**（`hints.json` 记已说过的 id，不走 localStorage——webview 的存储会被清）。

真机验收一次跑完三件事就算过，判据只有三条：让它对记事本做「找按钮 → 点 → 填一行字」——① 墨圈落在目标上，约 900 ms 后自己消失；② 记事本里确实出现那行字，且它没有代按发送；③ 中途一动鼠标，它立刻停手并说清差哪一步。三条都中，`click` / `fill` / `point` 才从「一半」升到「能用」；中不了就照失败的那一条回去改，不靠 CI 绿抬分数。
