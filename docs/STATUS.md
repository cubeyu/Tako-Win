# Tako-win 现状（STATUS）

> 一眼看「现在到哪了」。流水账在 [`PROGRESS.md`](./PROGRESS.md)（**那还是 Mac 时代的记录，尚未迁过来**），规格在 [`ARCHITECTURE.md`](./ARCHITECTURE.md)、[`TIMELINE.md`](./TIMELINE.md)、[`FREEFALL.md`](./FREEFALL.md)。
> 本文件只回答三件事：版本是多少、每个模块真到哪一步、下一步做什么。**每次有实质改动就更新，不攒。**
> 最后核对：2026-12-20 01:05 CST。

## 一句话

版本 **0.4.0**，手长出来了：`click` / `fill` 已进 main（`reach.rs`），先 `PostMessage`（目标不必在前台、不动真指针），不行才 `SendInput`，且主人一动就让位。上一轮对仓库的编译红在 `ScreenToClient` 的模块路径，已用 patch 改掉。仍缺的是：语音一行没写、记录器的 loop 没转、这批新代码一次真机都没跑过。

## 版本

| 项 | 值 | 说明 |
|---|---|---|
| `VERSION` | **0.4.0** | 12-19 bump，对应的就是 `reach.rs`（`b37a438`） |
| `CHANGELOG.md` | 最后一条 0.3.20 / 2026-12-13 | **0.4.0 的条目还没有**；文件 42,613 B，超过单文件写入上限，得走 `patch/` 通道 |

版本号与 CHANGELOG 现在对不上，出包前必须补。

## 分支

只剩 `main`。`ci/freefall`（已 squash 成 `2712b0f`）和 `ci/check-goo`（`f744c75`）已删；PR #1 已合并，PR #2 已关闭——它的 head 与 PR #1 同源，三个文件都比 main 旧，合它等于把 tarball 那条链装回去。

## 12-19 到 12-20 做了什么

1. **PR #1 合并**（`2712b0f`，squash 10 个 commit）：`agent.rs` 进 main。
2. **揪出一条会丢代码的链**。`.ci/last-check.txt` 里印着 `recorder/win_capture.rs : 5D4823A6…`，仓库里却没有这个文件。核实后：`check.yml` 一直在编译一个固定 tarball（`SRC_SHA 1c6e1703…`），仓库比它少约 1000 行：

   | 文件 | 仓库 | tarball |
   |---|---|---|
   | `hands.rs` | 34,280 | 42,894 |
   | `recorder/runner.rs` | 11,904 | 24,313 |
   | `recorder/capture.rs` | 7,324 | 11,559 |
   | `recorder/win_capture.rs` | 不存在 | 10,204 |
   | `agent.rs` | 16,681 | 18,486 |

   tarball 是那些字节的唯一副本，CDN 链接一断就全没了。
3. **把字节捞回仓库**（`bd834d7`）：`.github/workflows/rescue.yml` 从 tarball 解出 10 个文件写进仓库并提交，然后失效。`scripts/fetch-freefall.py` 没被覆盖——**仓库版 13,663 B 比 tarball 的 13,388 B 新**。
4. **拆掉 tarball 步骤**（`1d82089`）：`check.yml` 改为直接编译 checkout。留着比它遮住的漏洞更糟——仓库一旦往前走，CI 会把旧字节写回来。
5. **首次对仓库真实代码验证**：run `50467756005`，日志头写 `source: the checkout, no tarball`，**36 passed / TEST_EXIT=0 / EXIT=0**。
6. **关掉 PR #2，删两个废分支**。
7. **读 Coopanion**（`Pal-AI-Lab/Coopanion`，AGPL-3.0，v0.2.28，1704 文件）：和 Tako 最同构的同类——Electron 桌宠，能看屏、能点、能敲，CUA 3,933 行跑在独立子进程。**纯视觉，全仓没有 UIA/AX**。它没提过 freefall / Sharkode / opensky / Deepfall，是独立演化的第五支。结论：只借设计，不借代码。
8. **手接上了**（`1fbf7f1` + `6dd3f63`）：新增 `reach.rs` 18.5 KB；`hands.rs` 加 `"click" | "fill"` 分发和 `locate()`（走查窗口树但不画环，不动已经跑通的 `point_within`）；`main.rs` 加 `mod reach;`。
9. **首次编译红，已修**：run `50513660155`，`src/reach.rs:43`——`ScreenToClient` 不在 `Win32::UI::WindowsAndMessaging`，它在 `Win32::Graphics::Gdi`（`075905b`）。
10. **建了一条常驻的补丁通道**：`patch/*.patch` 推上去，`patch-apply.yml` 应用、提交、删掉 patch。两个理由：`hands.rs` 43 KB 和 `CHANGELOG.md` 42 KB 都超过单文件写入上限；bot 用 `GITHUB_TOKEN` 推的 commit 不会触发新的 workflow（防递归），所以应用完得再推一次真实改动才会重新编译。

## 模块到哪了

### 外观（`goo.rs`，31,026 B）

| 项 | 证据 |
|---|---|
| 几何按规格 | 离线 IoU idle 0.9913 / puddle 0.9786 |
| 拖拽中让开 follow | `f744c75` |
| 真机观感 | 只到 12-17 的 `pkg-r19` |

### 手（`hands.rs` 42,894 B + `reach.rs` 18,520 B）

| 动作 | 状态 |
|---|---|
| `point` / `look` / `windows` / `resolve` / `bringForward` | 有 |
| `click` | **有**（`reach.rs`）：`PostMessage` 打客户区坐标 → 目标不必在前台、不动真指针；退 `SendInput` 时要求「已在前台 + 主人静默 900 ms」，否则返回 `needsFront` |
| `fill` | **有**：逐 UTF-16 单元发 `WM_CHAR`，每 4 字看一次主人是否接手，接手就停并回报 `stoppedBy: "user"` 与剩余文字；`clear` 用 Ctrl+A + Delete |
| 礼让 | 双信号：`GetLastInputInfo` 的 tick + 光标位移 > 2 px，**排除自己发的输入**（`own_age > age + 40` 才算主人动的）；100 ms 轮询，等不到就放弃不执行 |
| 给 freefall 让位（`agent::busy()`） | 有，单测 `the_flag_is_what_hands_reads` |
| 每步抓前后帧（`StepRecorder`） | 接上了 |
| **未验** | `PostMessage` 对 Electron / 微信这类窗口是不是 no-op；`SendInput` 的 DPI / 多屏坐标；900 ms 会不会打断正在打字的人 |

### freefall（`agent.rs`，18,486 B）

- 只起客户端：argv = `--mode background --private <App> --text <话>`。不传 `drive`（上游拒绝），不传 `--max-width`（只有 Linux 客户端有，Windows 传会 exit 2）
- stdout 每行映射到页面**已有**的状态名；退出码决定停在哪张脸
- 会话期间对 goo / panel 打 `WDA_EXCLUDEFROMCAPTURE`，结束后恢复
- 6 个单测
- **未验**：真跑一次、`--fake`、`SetWindowDisplayAffinity` 的实际效果

### 记录器（`recorder/`，11 个文件）

| 文件 | 字节 | 到什么程度 |
|---|---|---|
| `capture.rs` | 11,559 | BMP 写出、crop、帧结构，有测试 |
| `win_capture.rs` | 10,204 | GDI 抓帧，**从 tarball 抢救回来** |
| `runner.rs` | 24,313 | `StepRecorder` / `Recorder` / `Args`；`tick()` 仍是 `TODO(wire)` |
| `store.rs` | 11,919 | `Ring` 有测试；`SqliteStore` 仍是空壳（仓库里没有 rusqlite） |
| `policy.rs` | 10,374 | 黑名单优先、默认关闭且暂停，有测试 |
| `event.rs` / `api.rs` / `text.rs` / `phash.rs` / `device.rs` | — | 结构与纯逻辑，均未接线 |

### 语音

**一行没写。** WASAPI → PCM16 → 13 字节头 → `input.audio.end` 整条链是空的。

### brain

Python sidecar 与网关在 12-17 之前已通（面板回复截图在 `pkg-r19`）。这轮没动。

## 未验（要真机）

- 观感：章鱼、面板、`1.2pt` 半透明描边
- 吸附手感：拖到窗口边吸不吸得住
- **`click` / `fill` 一次都没在真窗口上跑过**
- freefall 真跑：起客户端、起 brain、`capture_exclusion` 实效
- GDI 出真帧；`PrintWindow` 对不吃 `PW_RENDERFULLCONTENT` 的窗口是什么样

## 下一步

1. **真机验 `click` / `fill`**：先在记事本（纯 Win32，`PostMessage` 必定生效）验通路，再试 Electron（豆包工作 / VS Code），看 `PostMessage` 是否 no-op、退化到 `SendInput` 后 900 ms 够不够
2. 接 `runner.rs::tick()`，把全天候 loop 转起来
3. 暴露判定：照 Sharkode `Window.swift` 三条——穿透窗口跳层、用目标应用自己的 AX root、只接受 2 秒内新出现的窗口。礼让已做一半，暴露还没做
4. 语音链（WASAPI）
5. 补 `CHANGELOG.md` 的 0.4.0 条目（走 `patch/`）
6. 删 `sync-goo.yml`——它和 tarball 同类（从外部 URL 取 zip、`unzip -o` 覆盖整棵树），`patch/` 通道已经能替代它

## 验收口径

**CI 绿**和**`get_file_contents` 能看到文件**必须同时满足。只信 CI 绿，会被 tarball 那类链路骗过去。任何「从外部 URL 拿文件覆盖仓库」的通道（tarball、sync-goo）都属于这一类，用之前先问：它会不会把仓库拉回去。
