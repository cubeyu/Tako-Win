# Tako-win 缝合路线（ROADMAP）

> 从 Coopanion 这类同类身上学到的东西，按什么顺序缝进 Tako。
> 方向不在这里定义——在 [`ACCEPTANCE.md`](./ACCEPTANCE.md)（三档验收）和 [`STATUS.md`](./STATUS.md)（现在到哪）。
> 本文件只做一件事：把「要缝的东西」和「ACCEPTANCE 里已经写着的空缺」对齐，排出顺序。

## 一、方向（三条判断，后面每条都要过）

Tako 是**粘在窗口边上的桌宠**，价值在两条腿：

1. **它是活的**——有形态、有表情、会说话、认得主人。
2. **它有手**——看得见窗口、点得动、填得进、圈得出来。

架构红线（这轮已确认，不为缝合改动）：Tauri v2（180×180 透明章鱼窗 + 365×700 面板）、Python sidecar 当大脑、freefall 进程级集成、UIA 优先于坐标、**只填不发**。

一条缝合该不该做，问三句：

- 它让「活的」更活，还是让「手」更能干？两者都不沾的不做。
- 它会不会把我们推回 Electron 或纯视觉？会就不做。
- 现在做，会不会挡住「手」？会就往后排。

## 二、缝合清单：每条都对着 ACCEPTANCE 里已有的空缺

| # | 缝什么 | 学自 | 填的是哪个空缺（ACCEPTANCE 原文） | 腿 | 成本 |
|---|---|---|---|---|---|
| 1 | **就地说话的气泡**：章鱼旁边浮一句，逐字浮现，标点处停 | `web/hints.js`、`speech/*` 的 `SpeechUnit` | 小章鱼「气泡待办」= 没有；「双击说一句话」= 一半（走面板，不是就地） | 活的 | 低 |
| 2 | **新手提示**：首次见到说一句，第二次不再说 | 同上 + `hints.js` | 同上 | 活的 | 低 |
| 3 | **打扮轴**：配色 / 配饰，`axes` 结构 | `web/coo/figure.json` 的 `axes` | 小章鱼「装扮」= 没有 | 活的 | 低-中 |
| 4 | **懒散动作**：打瞌睡、偷伸触手、喷墨 | `web/kit/body.js` 的动作集 | 小章鱼「打瞌睡、偷伸触手、喷墨」= 没有 | 活的 | 中 |
| 5 | **语音输入**：本地 sherpa-onnx（SenseVoiceSmall），流式部分结果 | `asr/sherpa.ts`、`segmenter.ts`、`mic.js` | 手「`listenStart`/`listenStop` 听这个窗口的声音」= 没有 | 活的 + 手 | 中 |
| 6 | **墨圈**：`point` 真的在屏幕上画出来 | —（我们自己欠的） | 手「`point`：屏幕上不画圈」= 一半 —— **12-22 22:40 跑测机上画出来了**（run `51084903553`，两帧截图，`ACCEPTANCE` 已升「能用」） | 手 | 低 |
| 7 | **`click`/`fill` 真机验收** | 我们已写（`reach.rs`） | 手「`step` / `fill`」= 没有 —— **12-22 22:40 跑测机上点中、16 个字填进、再往后面接一遍都过**；`step` 升「能用」，`fill` 仍一半（主人那台中文输入法多出 6 个字符） | 手 | 低（验收入口已备：托盘「试一下手」`selfcheck.rs`，不经模型） |
| 8 | **IME 判定 + 剪贴板第三通路** | `asr` 的 `imeHoldsPunctuation`、`openClipboard` | 中文输入框填字（目前会吞标点） | 手 | 中 |
| 9 | **皮肤包**：`axes` 升级成「目录 + `figure.json` + 沙箱」 | `packs.ts`、`pack-import.ts`、`figure-frame.html` | 长远：让别人给 Tako 做皮肤 | 活的 | 高 |
| 10 | **能力插件格式**（只定格式，不做市场） | `console/.../extensions` 的字段 | 长远：加工具不改 Rust | 手 | 中 |
| 11 | **扩展市场** | 同上 + 官方索引 | — | — | 很高 |

**第 11 条 v1 之前不做。** 市场要服务端索引、审核、下载、兼容矩阵；在「手」还不能用时做市场，是把精力花在卖货上而不是把货做出来。

## 三、顺序

| 版本 | 内容 | 出门条件 |
|---|---|---|
| **0.4.x** | 7 → 6 | 记事本上点得中、填得进；`point` 的圈肉眼可见 |
| **0.5** | 1 → 2 | 章鱼旁边能浮出一句完整的话，新手第二次打开不再提示 |
| **0.5.x** | 3 → 4 | 换配色生效；打瞌睡/伸触手在闲着时自己出现 |
| **0.6** | 5 → 8 | 对着它说话，气泡里出字；往中文输入框填字不乱序 |
| **0.7+** | 9 → 10 | 一个外部目录能被当成皮肤加载 |
| v1 之后 | 11 | — |

**为什么 7 排在 1 前面**：`reach.rs` 已经绿了（40 passed），只差真机；12-21 又把「怎么验」这件事从模型手里拿回来——托盘「试一下手」自己找记事本、圈正文、点、填，面板里的模型服务通不通都不再挡着验收（`selfcheck.rs`，STATUS 第 25 条）；而 ACCEPTANCE 写着「`step` 和 `fill` 补上，能点能填才算成立」——这是产品成立的门槛，气泡是锦上添花。

**为什么 1 排在 3、4 前面**：气泡是一次性投入、可复用（语音转写、操作反馈、新手提示都要它），而打扮和动作各是一次性内容。先把「说话的通道」建好，后面所有内容都往这个通道里说。

**为什么 8 排在 5 后面**：`fill` 现在的问题只在 `SendInput` 这条路上暴露，而 `PostMessage` 能不能吃进常用应用，要等 7 真机验完才知道。顺序反了会白做。

## 四、落地要点（已经想清楚的部分）

### 1/2 气泡：要新开一个窗口

章鱼窗是 **180×180、纯 canvas、无留白**，气泡装不进去，也不该把章鱼窗撑大——窗口尺寸直接参与吸附几何。

方案：第三个窗口 `say`，透明、无边框、`WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`、置顶，贴在章鱼上方或侧面，随章鱼移动。内容是一个 `<div>`，逐字浮现由 JS 定时器驱动。

- 位置：章鱼窗坐标 + 偏移，跟随逻辑复用现有的吸附跟随
- 生命周期：说完 3 秒淡出；鼠标移上去暂停淡出
- 首启判定：`hints.json` 存已说过的 id，不走 localStorage（webview 存储会被清）

### 5 语音：塞进 Python sidecar，不塞进 Rust

我们已经有一个跑着的 Python sidecar，`pip install sherpa-onnx` 就能跑 SenseVoiceSmall（中文强、模型约 230 MB）。链路：

```
WASAPI 采集 → PCM16 16k 单声道 → sidecar 解码
   → partial（每 N ms 一次）→ WebSocket → Rust → say 窗口气泡
   → final → 写进面板输入框（只填不发）
```

采集放 sidecar 更省事：Python 的 `sounddevice` 比 Rust 绑 WASAPI 快得多。

### 3 打扮：颜色参数化 → `axes` 与配饰

`PALETTE` 六个 token（`ink` / `gloss` / `shadow` / `eyeWhite` / `recDot` / `cover`）+ `window.tako.palette()` + `palette_set` 命令 + `palette.json` 落盘：换一个 token，下一帧就换色，重启还在。第二样是「穿什么」：`AXES`（轴 → 允许值表）/ `DRESS`（当前值）+ `window.tako.dress()` + 第一件配饰（头顶蝴蝶结），默认 `none`，不戴时渲染与上一版逐字节相同；配饰和颜色一样落盘（`dress_set` + `dress.json`），重启回来还戴着。还缺两样：面板里选颜色 / 选配饰的界面（现在只能从 JS 调）、更多配饰。

### 8 IME：判定只加在 `SendInput` 那条路上

`PostMessage(WM_CHAR)` 直接投递，不经过键盘队列和 IME，中文反而能进。**唯一会吞标点的是 `real_text` 的 `SendInput` 路径**，`GetGUIThreadInfo` + `ImmGetDefaultIMEWnd` + `IMC_GETOPENSTATUS` 只挂在那里。这条要写进代码注释，否则以后会有人把判定提到最前面，白白多一次系统调用。

### 0.4.x 的见证：CI 的 Windows 桌面能当半只眼（12-22 量过）

`.github/workflows/eyes.yml` 在 `windows-latest` 上问了一遍「这台跑测机有没有桌面」，五跑之后六项全 yes：`Server 2025 Datacenter`、1024×768 的屏、记事本 `visible True`、截图 2406/3072 个采样点亮着（图读回看过：任务栏、浏览器、记事本都在）、`PostMessageW` 的 `WM_CHAR` 把 `Tako 到 Windows` 打进正文并读回一致、`WM_LBUTTONDOWN` 把光标挪到了（补的 `Z` 落在第 1 位）。结论：跑测机能看、能点、能填字，`check.yml` 那台机器可以当 0.4.x 的**部分**见证。

它不能单独当「能用」的证人：验的是消息投递这条路，不是 `tako-shell --self-check` 跑通。要把它变成真见证，先补下面这处缺口。

**缺口（有据）**：这台机器上的记事本是经典 Win32 记事本，正文控件在 UIA 里报 `ControlType.Pane` + class `Edit`；而 `hands.rs::is_text_area` 只认 `ControlType.Edit` / `ControlType.Document`——`locate_document` / `document_text` / `set_document_value` 全走它，于是这类窗口今天会被判成「这个窗口里没有能打字的地方」。**11:53 已还**（见 `STATUS.md` 补记之三十五）：判据改成 `text_area_role(role, class)`，「class 是 `Edit` 的 `Pane`」也算正文，`class` 只在 `Pane` 那层多读一次；单测 `a_pane_that_is_a_win32_edit_is_a_page_too` 只碰纯函数，不碰桌面。**12-22 12:38 在 VIBEBOOK 上按了一次**（见 `STATUS.md` 补记之三十六）：墨圈上屏 96 ms、在屏 900 ms；记事本点中了、16 个字填进去了，但 UIA 读回 22 个字（前面多出 `wa'j'a`）——所以跑测机仍不能单独当「能用」的证人，`ACCEPTANCE` 三档一个字没动。跑测机上按一次 `--self-check` 这条路 12-22 22:40 走通了（run `51084903553`：圈画在正文上、点中、16 个字填进、再接一遍、两次逐字读回），`ACCEPTANCE` 的 `point` / `step` 据此升「能用」；`fill` 仍挂在那 6 个字符上，那是第 8 条（IME）的活。

## 五、文档同步 TODO

- ~~`ACCEPTANCE.md` 第三节「手」表：`step` / `fill` 从「没有」改成「一半（代码绿，未真机）」，`point` 那行写清墨圈已实现~~ —— **12-20 已改**。原来那句「屏幕上不画圈」本身就是错的：`hands.rs::show_marker` 一直在画。**墨圈后来搬进 `ink.rs` + `assets/ink.html` 的独立透明窗**（12-20，第 24 条），文档跟着改成新位置。
- `ACCEPTANCE.md` 第二节「小章鱼」「活着」那行：补「气泡待办、装扮仍没有」的当前状态。
  —— **12-22 改了**：没重写那一行（整行一千字，重发一遍的风险大于收益），改为在第二节表后加一句校正：气泡已能在真机上说话（49 次逐字上报），那一刻的画面还没截过；面板里的选色 / 选配饰界面仍没有。
- ~~`CHANGELOG.md` 缺 0.4.0 条目（走 `patch/`）~~ —— **12-22 已补**（`patch/59`）：文件第 5 行就是 `## 0.4.0 2026-12-22（未发布，先记）`，只记 0.4.x 的东西。
- `PROGRESS.md` 整体是 Mac 时代的内容，尚未迁到 Windows。
- `shell/README.md` 的「There is still no hands」与末尾「What it is not yet」三条（有标题栏 / 没有托盘 / `hands.py` 只答 `noHands`）都过时了。**故意搁着**：`patch-apply.yml` 见补丁碰了 `shell/**` 就去 `gh workflow run shell.yml`，而那个工作流在 main 上会重写公开发布页、`--clobber` 重传 zip——改一行 README 等于发一次预览。等主人点头，或等下一轮本来就要动 `shell/**` 时捎带。

## 六、明确不做

| 不做 | 为什么 |
|---|---|
| Electron | Tauri 的体积和内存优势是这条产品线的立足点 |
| 纯视觉（弃 UIA） | 我们有元素树，退回去等于自断一条腿 |
| 在线扩展市场（v1 前） | 手还不能用时做市场，是做货架不是做货 |
| 皮肤的透明 origin 沙箱（现在） | 现在只加载自己的皮肤，没有不可信代码；等真做第三方包再加 |
| 语音输出（TTS） | 气泡逐字浮现已经足够「像在说话」，TTS 是另一条成本线 |
