# Tako-win 现状（STATUS）

> 一眼看「现在到哪了」。缝什么、按什么顺序缝在 [`ROADMAP.md`](./ROADMAP.md)；验收三档在 [`ACCEPTANCE.md`](./ACCEPTANCE.md)；流水账在 [`PROGRESS.md`](./PROGRESS.md)（**还是 Mac 时代的记录，尚未迁过来**）。
> 本文件只回答三件事：版本是多少、每个模块真到哪一步、还差什么才算「能用」。
> 最后核对：2026-12-21 15:46 CST（同一个 12:50 的事实，外加三轮：墨圈窗口两端都会自己报——`ink::last_shown()` 说「上屏了没、落在哪」，`ink::last_gone()` 说「收了没、挂了多久」；那块窗只归最新一次 `point`，旧的定时器撤不掉新圈、晚到的页面重载也扶不起已经收掉的圈；这一轮再收一处：那 900 ms 从圈**真的上屏**那一刻起算，而不是从「请求发出」起算，日志里「挂了多久」也改成用窗口自己的时刻减出来。肉眼那一眼仍等真机截屏）。
> 0.4.x 的验收也搬回来了：托盘「试一下手」（`selfcheck.rs`）不经模型，自己找记事本、圈正文、点一下、填一行，再在气泡里报哪一步过、哪一步没过。

## 一句话

版本 **0.4.0**，手长出来了：`click` / `fill` 进了 main（`reach.rs`），先 `PostMessage`（目标不必在前台、不动真指针），不行才 `SendInput`，主人一动就让位。**对 checkout 的编译与测试已经全绿：121 passed / 0 failed（run `50753426153`，`TEST_EXIT=0 / EXIT=0`）**；真机也过了：12-21 12:47 在空白记事本上「圈画了、点中了、16 个字填进去了」，正文用 UIA 读回核过，磁盘文件仍是 0 字节——按 ACCEPTANCE 的口径这就叫「能用」，不是「一半」。0.5 的两条已落地：`say` 窗口与气泡定位（`say.rs::place`）、逐字浮现与停留时长（`say.html` + `say.rs::hold_ms_for`），以及新手提示只出现一次（`hints.rs` + `hints.json`）。0.5.x 第一条也开了头：场景里的颜色都收进 `goo-1-core.js` 的 `PALETTE`，`window.tako.palette()` 换一个 token，下一帧就换色；Rust 侧也补上了命令（`palette_set`）和落盘（`palette.json`），换过的颜色重启回来还在；`axes` 与第一件配饰（头顶蝴蝶结）也进了页面，`window.tako.dress()` 换得动，不戴时一帧不差，换过的配饰也存得下来（`dress_set` + `dress.json`），重启回来还戴着。0.5.x 第 4 条三个懒散动作全了：指针两分钟没碰，它自己睡着，碰一下就醒；闲着四十秒，它从右腰偷偷伸出一只手再收回（`nap.rs` 的 `stir()` + `goo-2-body.js::drawStretchArm`）；闲着九十秒，它从脚边喷一小摊墨、停一会儿再吸回去（`squirt()` + `drawInkSpill`）。语音、记录器 loop 仍是空的。0.4.x 第 2 条也推进了一段：`point` 的墨圈不再由 `hands.rs` 里那段 GDI 代码直接在服务大脑的线程上画（那条路上还要 `sleep` 900 ms），改名搬进自己的窗（`ink.rs` + `assets/ink.html`：无边框、透明、置顶、不进任务栏、click-through），自检日志里从这一轮起能看到它自己报的 `visible` 与窗口**实际**落点/尺寸（`ink::last_shown()`，读的是 `is_visible` / `outer_position` / `inner_size`，不是算出来的期望值），但**肉眼那一眼还没截过屏**。（归位那一轮把窗口的归属定清楚了：`serial` 决定谁能撤，截止时间决定还该不该画；这一轮把「多久」也挪回窗口自己身上：900 ms 从圈真的上屏那一刻起算，不是从 `show` 返回那一刻起算。）

## 版本

| 项 | 值 | 说明 |
|---|---|---|
| `VERSION` | **0.4.0** | 12-19 bump，对应的就是 `reach.rs`（`b37a438`） |
| `CHANGELOG.md` | 最后一条 0.3.20 / 2026-12-13 | **0.4.0 的条目还没有**；42,613 B，超过单文件写入上限，走 `patch/` 通道 |

## 分支

只剩 `main`。PR #1 已 squash 合并（`2712b0f`），PR #2 已关闭（head 与 #1 同源，三个文件都比 main 旧），`ci/freefall`、`ci/check-goo` 已删。

## 12-19 到 12-20 做了什么

1. **PR #1 合并**（`2712b0f`，squash 10 个 commit）：`agent.rs` 进 main。
2. **揪出一条会丢代码的链**：`check.yml` 一直在编译固定 tarball（`SRC_SHA 1c6e1703…`），仓库比它少约 1000 行——`hands.rs` 34,280 vs 42,894，`win_capture.rs` 在仓库里根本不存在。
3. **把字节捞回仓库**（`bd834d7`）：`rescue.yml` 从 tarball 解出 10 个文件提交，然后失效。
4. **拆掉 tarball**（`1d82089`）：`check.yml` 改为直接编译 checkout。留着比它遮住的漏洞更糟——仓库一旦往前走，CI 会把旧字节写回来。
5. **首次对真实代码验证**（run `50467756005`）：36 passed / `TEST_EXIT=0`。
6. **关 PR #2、删两个废分支**。
7. **读 Coopanion**（AGPL-3.0，v0.2.28，1704 文件）：与 Tako 最同构的同类，Electron 桌宠，CUA 3,933 行跑在独立子进程，**纯视觉无 UIA**。结论：只借设计，不借代码。缝合清单见 `ROADMAP.md`。
8. **手接上了**（`1fbf7f1` + `6dd3f63`）：新增 `reach.rs` 18.5 KB；`hands.rs` 加 `"click" | "fill"` 分发与 `locate()`（走查窗口树但不画环，不动已跑通的 `point_within`）；`main.rs` 加 `mod reach;`。
9. **编译红了两轮，都修了**：
   - run `50513660155`：`ScreenToClient` 不在 `WindowsAndMessaging`，在 `Graphics::Gdi`。
   - run `50514607020`：它返回 `BOOL` 不是 `Result`，`.is_err()` 改成 `.0 == 0`。
10. **建了一条常驻的补丁通道**：`patch/*.patch` 推上去，`patch-apply.yml` 应用、提交、删 patch，然后**显式 `gh workflow run check.yml`**——`GITHUB_TOKEN` 的 push 不会被重放成触发器，不 dispatch 就没人编译它。
11. **编译全绿**（run `50515130784`）：**40 passed / 0 failed**。
12. **心跳第一次跑，校正了三处文档漂移**：`ACCEPTANCE.md` 写着 `point`「屏幕上不画圈」、`step` / `fill`「没有」，`STATUS.md` 跟着复述了一遍。但 main 里的代码不是这样：`hands.rs::show_marker` 一直在画圈（`UpdateLayeredWindow`），`hands.rs:545` 早已把 `"click" | "fill"` 分发给 `reach.rs`。三处改成「代码在、未真机」。
13. **把「真机验收为什么不能远程代跑」查清了**：命令只有一条路进得来——brain 的 `Hands.native()` 把命令放进 `outbox`，tauri 侧长轮询 `/native/next` 取走、执行、回 `/native/result`（`hands.rs:87` 的 `serve` 就是这个循环）。`?t=` 那个 token 在进程里生成，外部脚本拿不到，所以 `click` / `fill` / 墨圈只能由一次真实对话触发，没有旁路可以替跑。顺手把 `tauri.conf.json` 的 `version` 从 `0.3.20` 对齐到 `0.4.0`，跟 `VERSION` 一致——之前这两个数一直不是一回事。
14. **0.5 开工：气泡的窗口与定位**（`say`，第三个窗口）。`tauri.conf.json` 加 `say` 窗：320×92、透明、无边框、置顶、不进任务栏、`focus:false`、`visible:false`；`main.rs` 给它套上和章鱼同一件外衣（`no_activate`：`WS_EX_NOACTIVATE | WS_EX_LAYERED`），并注册 `say_text` 命令；新增 `say.rs` 与 `assets/say.html`。有正确答案的那一半是 `place()`：默认在章鱼正上方居中，上方放不下就翻到下方，都不行就贴屏幕上沿，左右夹进当前屏幕——`Rect` 自带原点，所以第二块屏（x=1920）不会被夹回第一块。**5 条单测覆盖这四种情形 + 第二屏原点；CI 全绿：run `50587239003`，45 passed（本轮新增 5 条）。** 到点自动收起（`HOLD_MS = 3000`，是隐藏不是淡出）；逐字浮现、新手提示去重都还没写；窗口跑起来长什么样**未真机**。

15. **气泡开始说话：逐字浮现 + 停留时长跟着句子走**。`say.html` 不再一次性写满——55 ms 一个字，标点（`，。！？；：、…—,.!?;:`）后再停 180 ms 半拍；新句子会取消还没写完的旧句子，不排队。`say.rs` 的 `HOLD_MS = 3000` 换成了 `hold_ms_for(text)`：按同一套逐字/标点节奏算出写完要多久，再多给 1600 ms 收尾，下限 3 s、上限 12 s——原来固定 3 s 会把长句「写一半就被收走」。**4 条新单测（下限、覆盖写完时间、标点加成、上限）+ 老 5 条，共 9 条在本机用 rustc 直接跑过**；另用 node 把 `say.html` 的脚本在假计时器里跑了一遍，逐句核对「写完耗时 ≤ 停留时长」（实测余量 1.6–3.0 s），并验证换句会取消旧句。**CI 全绿：run `50592258589`，49 passed（45 + 4）。** 气泡的观感仍**未真机**——这台机器起不了 Tauri 窗口。

16. **新手提示只说一次**（`hints.rs`，新文件）。已说过的 id 存在 app 数据目录的 `hints.json`——一个 JSON 数组，最旧在前，截到最近 64 条——不用 `localStorage`：WebView2 的数据目录被清，存储跟着一起走，同一个人就会被重新当成第一次。`say_once()` **先起气泡、再落盘**：先落盘的话，一次没显示出来的提示就永久没了；反过来最坏只是多听一遍。挂载点是 `goo::start` 的末尾，不是 shell 的 `setup`：那是第一个「桌面上已经有身体、可以贴着说话」的时刻，等 1.5 s 让章鱼先画出来，气泡才量得准位置。**7 条单测**（新 id、重复 id、两个 id 的次序、截断后最旧的可以再说、写入读回、坏文件当没说过、空数组）在本机用 cargo 跑过；**另用 stub 的 `tauri` + 真文件系统跑了 2 条端到端**：第一次说并写出 `["hello"]`，第二次一声不响；`say` 窗不在时既不说也不写。**CI 全绿：run `50597627851`，56 passed（49 + 7）。** 不过这句「第一次见面」**还没人在真机上听过**。

17. **打扮轴第一步：颜色不再写死在绘制里**。场景一共 6 个颜色 token（`ink` / `gloss` / `shadow` / `eyeWhite` / `recDot` / `cover`），全部收进 `goo-1-core.js` 的 `PALETTE`；`goo-4-face.js` 那 14 处 `#ffffff` / `rgba(255,255,255,…)` 改成 `COVER` 与 `withAlpha(COVER, α)`——脸上那些细节是画在身体上的，身体变浅色时它们得跟着变深，这就是它单独成 token 的理由。入口是 `window.tako.palette()`：不带参数读当前颜色（返回副本，改返回值不影响真实配色），带一个子集就换（`{ ink: "#1b2430", cover: "#d8e4ef" }`）；未知 key、非字符串、空串一律忽略——一次手滑不能把章鱼画成「undefined」或者干脆画没。`withAlpha` 只吃 `#rrggbb`，别的（自带 alpha 的颜色、颜色名）原样返回，不猜。**本机验证分两半**：①把原版五个脚本和改后五个脚本放进同一个假 canvas 沙箱，跑同一串状态（12 个状态 × 3 帧，共 789 次 `fillStyle`/`strokeStyle` 赋值），两次序列**逐字节相同**——默认配色下渲染没有任何变化；②换 `ink` + `cover` 后下一帧的赋值里旧颜色消失、新颜色出现，坏输入被挡住。**CI 全绿：run `50603102628`，56 passed / `EXIT=0`**（JS 不在 cargo test 覆盖里，这部分的证据就是上面那 789 次对照）。还差的：Rust 侧没有命令去调 `palette()`，配色不落盘（重启回默认），`axes` 结构、配饰都还没建——所以这条在 ACCEPTANCE 里只能算「一半」的下半截。

18. **懒散动作第一小块：自己睡着、一碰就醒**。章鱼那扇窗对整条命都是 click-through（`set_ignore_cursor_events(true)`），页面收不到鼠标，所以「有人在摸它」只有一个可信来源：指针落在身体矩形里——`goo.rs::mouse_loop` 每 30 ms 本来就在读这个值。睡着这件事因此放在 Rust，时钟单独抽成新文件 `nap.rs`（4,077 B）：`Drowse` 记 `last_touch`，`touch()` 返回 `Woke`（睡着时被摸）或 `Quiet`，`poll()` 过了 `NAP_AFTER = 120 s` 返回 `FellAsleep`；只有这两个转折会 `eval` 一次 `window.tako.set('sleeping' | 'idle')`——睡着的 30 ms 不会反复重发同一条，页面也不会被自己的状态刷屏。**5 条单测**（119 s 还醒着、正好 120 s 睡下、摸一下把阈值推后、睡着被摸立刻醒并重新计时、睡着后反复轮询不再报）在本机 cargo 跑过。**CI 全绿：run `50608738874`，61 passed（56 + 5）/ `TEST_EXIT=0`、`EXIT=0`**。还差的：真机上没人见过它睡，120 s 是拍的、可能偏长也可能偏短；偷伸触手、喷墨都还没写。

19. **懒散动作第二小块：闲着时偷伸触手**。睡着那条线用的是同一个时钟和多出来的一个问题：`Drowse` 记下 `last_stir`，`stir()` 只在「醒着、且离上次被摸和上次伸都已过 `STIR_AFTER = 40 s`」时回一次 `true`，然后就再也不会在同一档静默里重复；被摸一下会把两个时钟一起推后——正在被摸的身体没理由伸懒腰。**Rust 每伸一次只 `eval` 一句** `window.tako.stretch()`，1.5 秒的手势全在页面里：`goo-5-main.js` 起一个半正弦包络（伸出→短暂停→收回），`stretching` 状态只管脸（软眼、小笑、呼吸浅一点），手臂由 `goo-2-body.js::drawStretchArm` 按包络的 0..1 直接缩放长度和粗细——它跟 `working` 那根「顶到窗边」的触手是两套几何，最远只到像素 147，整条都在 180 画布里。入口只认 `idle`/`glance`：说话、干活、睡着时不插队，重复调用也只会有一个手势。**本机自证**：五个脚本进同一个 vm 沙箱（假 canvas 记录每次 `fillStyle`/`strokeStyle`/路径），16 个既有状态各跑 2.2 s 共 **25,077 次绘制逐字节相同**；起手后包络、出画检查、退回 `idle`、收尾后与干净身体的偏差 **0.001 px**，睡着/说话/重复调用三种拒绝情形均成立。**CI 全绿：run `50614686218`，64 passed（61 + 3）/ `TEST_EXIT=0`、`EXIT=0`**。还差的：真机上没人见过它伸，40 s 与 1.5 s 都是拍的；喷墨还没有。

20. **懒散动作第三小块：喷一小摊墨**。还是同一个时钟、再多问一句：`Drowse` 记 `last_ink`，`squirt()` 只在「醒着、且离上次被摸和上次喷都已过 `INK_AFTER = 90 s`」时回一次 `true`——比伸懒腰（40 s）稀疏，两个手势同一节奏会变成抽动而不是动物。**Rust 每次只 `eval` 一句** `window.tako.ink()`，它原来是个空壳，这次真接上了。页面用 2.6 秒的包络：0.35 秒裂开、停到 2.2 秒、再吸回去；`goo-2-body.js::drawInkSpill` 按包络 0..1 把整摊墨从脚边那只脚往外推——两片叠着的墨块、两点溅出去的小滴、一道湿光，最远到像素 151，整摊都在 180 画布里，画在腿后面所以脚踩上去是脚在墨上面。`inking` 状态只管脸（眯眼、抿嘴、身体往下压一点）。入口只认 `idle`/`glance`：睡着、说话、干活、正在伸懒腰都拒绝，重复调用只会有一摊。**本机自证**：同一套 vm 沙箱，17 个既有状态各跑 2.2 s 共 **197,680 次绘制逐字节相同**（新增的 `inking` 不在其中，它本来就是新的）；起手后最宽那一帧正好 5 个椭圆、坐标与 alpha 全在界内、2.6 秒内吸干净、脸退回 `idle`；4.1 秒后与没喷过墨的身体最大偏差 **0.001 px**（腿的弹簧尾巴）；睡着/说话/干活/正在伸懒腰/重复调用/`reduceMotion` 六种拒绝都成立。**CI 全绿：run `50620428375`，67 passed（64 + 3）/ `TEST_EXIT=0`、`EXIT=0`**。还差的：真机上没人见过它喷墨，90 s 与 2.6 s 都是拍的；墨用的是身体那个 `INK`，换浅色皮肤时会跟着变浅，这一条也没在真机上看过好不好看。

21. **打扮轴第二截：颜色存下来**。页面能换色，但记不住——WebView2 的数据夹一清，`localStorage` 就跟着走。新文件 `palette.rs` 把这件事接在应用自己的数据目录里：`palette.json` 是一个 token → 颜色的对象，只有页面认得的六个（`ink` / `gloss` / `shadow` / `eyeWhite` / `recDot` / `cover`）能进，别的 key、非字符串、空白、带控制字符的值一律丢掉而不是补默认值——半份补丁只改它点名的 token，剩下的皮肤原样留着。读坏了（空文件、`null`、截断的 JSON、数组、数字）都当「还没选过颜色」，回页面自带的默认色，宁可丢一次皮肤，也不让一份没人能去掉的皮肤赖在那儿。`#[tauri::command] palette_set` 先让页面重画、再落盘：写进文件但没画出来的皮肤，会在下次启动时给主人一个他从没见过的样子；反过来只亏一次旧颜色。还原挂在 shell 的页面加载钩子上——`on_page_load` 原来只认 `panel`，现在按 `(窗口名, 阶段)` 分派，`goo` 的 `Finished` 一到就把存着的颜色 `eval` 进去；更早告诉页面的话，它自己的脚本还没跑，第一帧会先用默认色画一遍再跳。**本机自证**：9 条纯函数单测（未知 token 丢弃、非颜色值丢弃、合并只动点名的、写读往返含中文与引号、五种坏文件、空皮肤仍是 `{}`、空皮肤不发 eval、eval 里带齐每个 token）全过；另用 stub 的 `tauri`（假 `AppHandle` 记 eval、真临时目录）跑通四条端到端：改一个颜色 → 文件里只有它 → 重开读到它；第二次补丁不冲掉第一次；空补丁不写文件但仍按现状重画；全新安装没有可还原的东西。**CI 全绿：run `50626302790`，76 passed（67 + 9）/ `TEST_EXIT=0`、`EXIT=0`**。还差的：面板里没有选颜色的地方，现在只能从 JS 调。（更正：这句原来还写着「`goo-4-face.js` 十四个白色字面量没并进 palette」——那是错的，第 17 条就已经把它们换成了 `COVER` / `withAlpha(COVER, α)`，全量 `grep` 现在只剩 `goo-1-core.js` 里的默认值。）

22. **打扮轴第三截：`axes` 结构与头顶蝴蝶结**。颜色之外，第二样能换的是「穿什么」：`goo-1-core.js` 加了 `AXES`（轴 → 允许值表）与 `DRESS`（当前值），默认 `accessory: "none"`——没打扮过的章鱼与上一版逐像素一样。入口 `window.tako.dress()`：带子集换（`{ accessory: "bowTie" }`），不带读，返回**副本**（外面改返回值摘不掉它身上的东西）；未知轴、未知值、非字符串、空白、带空格的 `" bowTie "` 一律忽略，跟 `palette()` 一个脾气。位置是算的不是摆的：不放脖子——`nibble` 那张嘴鼓到 `y+0.72R`，下巴以下全在它嘴里；头顶是空的——巩膜最高 `y-0.39R`、蝴蝶结最低 `y-0.61R`，中间让出 9.46 pt。画在**湿光与脸之前**：高光仍读作同一层皮肤，脸永远压在配饰上面。**本机自证**（同一套 vm 沙箱）：不戴时 18 个状态 × 2.22 s 共 **1,332 帧 / 208,162 次绘制逐字节相同**；戴上后每帧正好多 21 次调用、是一段连续的 run，run 后面的调用与不戴时逐一相同（整体后移 21），插入点随腿、记录点、墨的多少在 75–95 之间浮动；几何：结在 `y=56.32`、两翼 26.40 pt、左右镜像且水平居中，`grabbed` / `happy` / `inking` / `puddle` / `dizzy` 五种拉伸形态里每个点都还在身体椭圆内，18 个状态全程不出 180 画布；六种坏输入（未知轴、未知值、数字、空串、带空格、`null`）全被挡住，返回的副本改了不影响本体。**CI 全绿：run `50632962731`，76 passed / `TEST_EXIT=0`、`EXIT=0`**（JS 不在 cargo test 覆盖内，证据就是上面那串沙箱对照）。还差的：配饰**不落盘**（重启回到 `none`），面板里也没有选配饰的地方——下一步给它一个和 `palette.json` 一样的家。（落盘已在第 23 条补上。）

23. **打扮轴第四截：配饰存下来**。页面能穿，但记不住——跟颜色一样，WebView2 的数据夹一清就回到 `none`。新文件 `dress.rs` 把这件事接在应用自己的数据目录里：`dress.json` 是「轴 → 值」的对象，只有 `AXES` 里列过的轴、且值在那条轴的允许表里才留得下。页面会拒绝的值在这里就先丢掉，否则它会先被存进去、下次还原时又被 `applyDress` 悄悄扔掉，文件里白留一条永远不生效的记录。严格相等也顺手挡掉 `" bowTie "`：一个空格不是另一种戴法，是手误。读坏了（空文件、`null`、截断的 JSON、数组、数字、没列过的轴或值）都当「什么也没穿」，宁可丢一次打扮，也不让一件没人能脱下来的衣服赖在那儿。`#[tauri::command] dress_set` 先让页面穿上、再落盘，理由和 `palette_set` 一样：写了没穿的衣服会让下次启动给主人一个他从没见过的样子。还原挂在同一个页面加载钩子上，`goo` 的 `Finished` 一到先还原颜色再还原配饰；**只写着 `none` 的文件不 `eval`**——那正是页面自己画的样子，省一次没有意义的 repaint。**本机自证**：10 条单测（列过的值留下、未知轴丢掉、页面会拒的值丢掉、带空格丢掉、补丁不动没点名的轴、写读往返、七种坏文件、空打扮仍是 `{}`、空打扮与只有 `none` 都不发 eval、eval 里写明轴和值）全过——在 stub 掉 `tauri::command` 属性、`AppHandle` 换成假实现的本地副本上跑 `cargo test`；另用真临时目录跑通「穿上 → 文件里有 → 重开读到 → 脱下 → 文件在但不再发 eval → 文件删了读成没穿」。**CI 全绿：run `50638697138`，86 passed（76 + 10）/ `TEST_EXIT=0`、`EXIT=0`**。还差的：面板里没有选配饰的地方，现在只能从 JS 调 `dress()`；真机上一次都没见过那朵蝴蝶结。

24. **0.4.x 第 2 条：`point` 的墨圈搬进自己的窗**（`ink.rs` + `assets/ink.html`，新文件）。原来是 `hands.rs::show_marker` 里一段 Win32：`RegisterClass` + `WS_EX_LAYERED` 叠窗、逐像素算圆角轮廓、`UpdateLayeredWindow`，然后**在这条收命令的线程上 `sleep(900 ms)`**——`point` 因此答得慢，而「after 帧」是在 `point_within` 返回之后才拍的，圈那时已经毁了，那 900 ms 一点画面都没换到。现在窗口是 `tauri.conf.json` 的第四个窗（`ink`，`transparent` / `decorations:false` / `alwaysOnTop` / `skipTaskbar` / `focus:false` / `visible:false`），`main.rs` 四处接线（`mod ink;`、`setup` 里 `ink::attach`、`no_activate` 也套它一层、`on_page_load` 的 `ink`/`Finished` 补画），`hands.rs::show_marker` 只剩 7 行委托。位置与尺寸照旧算：元素 rect 四边各留 `PAD = 6`、圆角 `= min(w,h) × 0.18` 夹在 6～14、描边 2.5、`HOLD_MS = 900` 后自己隐藏（`hide` 走自己的线程等，不再堵命令循环）。`ink.html` 收物理像素，按 `devicePixelRatio` 换算成 CSS 尺寸画；`roundRect` 不在的老 WebView2 退回 `rect`，仍是同一圈墨（`#0E0E0F`）。**本机自证**：①5 条单测（四边都盖住元素、零高/4 px 不给圈而 5 px 给、圆角有界、任意尺寸下半径不越界且窗口恒等于元素 + 2×PAD、第二屏 x=2400 不被拉回）在 stub 掉 `tauri` 的本地副本上 `cargo test` 全过；②`ink.html` 的脚本在 node 假 canvas 里跑了 4 条：150% 屏下 `setTransform(1.5)`、留白与半径按 DPR 换算、无 `roundRect` 时退回 `rect`、超尺寸半径被夹在窗内、加载时不画而 `resize` 会重画最后一圈。**CI 全绿：run `50645983118`，91 passed（86 + 5）/ `TEST_EXIT=0`、`EXIT=0`**；同一次 push 的 `shell.yml` 也过了，预览包换成这一版（`Tako-win-x64.zip` 15,289,878 B）。还差的：**真机上一次都没看见过这个圈**——它落在目标上、900 ms 后自己消失，都要等一次真实对话才能算数。

25. **0.4.x 第 1 条的前置：托盘「试一下手」，让验收不经过模型**。`point` / `click` / `fill` 原来只有一条路：主人说一句话 → 模型决定动手 → `Hands.native()` 入队 → Rust 的 `/native/next` 长轮询取走。面板里的模型服务一不通（上次截图里那行红字校验），手就永远验不了——而这不是手的问题。新文件 `selfcheck.rs` 把这条链掐掉：托盘菜单多一项「试一下手」，`hands::ask_self_check` 起一个自己的线程（自己的 `CoInitializeEx`、自己的 `Steps`；`/native/next` 那条线程正卡在 20 秒长轮询里，不该由它来应一次菜单点击），然后找记事本（先按标题「记事本」，再按 `notepad`；都没有就自己起一个，等 4 秒）、用 UIA 找正文（新 `hands::locate_document`：`Edit`/`Document` 里**面积最大**的那个——`Find` 框和状态栏也是小控件，圈错东西比不圈更糟）、`ink::show` 圈它、`reach::run` 点它、`reach::run` 填一行。走的就是大脑那条命令**同一个** `reach::run` 和 `ink::show`：换一条私有路径去验，验的就不是真正的那条。三处不越红线：`clear: false`（只追加，绝不 Ctrl+A 清掉主人没存的东西）、不按任何发送键、不自己抢前台（`SendInput` 那条路仍要「已前台 + 主人静默」，`reach.rs` 原样把关）。结果用气泡说，`verdict()` 是纯函数：三处失败各自点名第几步加原因（`needsFront` 翻成人话「记事本得在前台」），成功说填了几个字，主人中途接手说「你接手了」而不是假装成功。**本机自证**：①`cargo check --target x86_64-pc-windows-msvc --bin tako-shell --tests` 在 vm 上过（依赖全在本地 registry，`icons/icon.ico` 由 `docs/assets/icon.png` 现造，`llvm-rc` 用壳脚本顶掉——只做类型检查，不链接）；②`selfcheck.rs` 的 4 条单测在带真 `serde_json` 的桩 crate 上 `cargo test` 全过；③`hands.rs` 新增的 `widest` 单测（Find 框 / 零面积 / 正文 / 状态栏四选一挑正文，空列表返回 `None`）。**CI 结果见本轮回复的 run 号。** 还差的：真机上一次都没按过——按下去之后圈落在记事本正文上、字真的出现在里面，仍要等你那一眼。

## 模块到哪了

### 外观（`goo.rs`，31,026 B）

| 项 | 证据 |
|---|---|
| 几何按规格 | 离线 IoU idle 0.9913 / puddle 0.9786 |
| 拖拽中让开 follow | `f744c75` |
| 真机观感 | 只到 12-17 的 `pkg-r19` |

### 手（`hands.rs` 44,183 B + `reach.rs` 18,553 B + `ink.rs` 7,690 B + `selfcheck.rs` 12,200 B）

| 动作 | 状态 |
|---|---|
| `point` / `look` / `windows` / `resolve` / `bringForward` | 有；`point` 的墨圈在 `ink.rs` + `assets/ink.html` 里画（独立透明窗：无边框 / 置顶 / 不进任务栏 / click-through，`set_ignore_cursor_events(true)`，900 ms 后自己隐藏），`hands.rs::show_marker` 只剩委托，**未真机** |
| `click` | 有（`reach.rs`）：`PostMessage` 打客户区坐标 → 不必前台、不动真指针；退 `SendInput` 时要求「已前台 + 主人静默 900 ms」，否则返回 `needsFront` |
| `fill` | 有，但**真机上还没投进 Win11 记事本**：逐 UTF-16 单元发 `WM_CHAR` 给顶层窗，WinUI3 的记事本收下就丢，正文一个字没进（12-21 真机实测，点确实点中了，光标停在正文里）。现在 `reach.rs` 投完就用 `document_text` 读回、按字数比：正文没长就不算填进去（`grewBy` / `verified`），并接着走真键鼠那条，答案是 `needsFront` + `postDropped`，写明是「被这个窗口丢了」而不是「手不肯动」；真键鼠打完也读回一次（短等几拍让窗口消化 `SendInput`），答案带 `verified` 与「那行字在里面 / 这个窗口没吃进去」 |
| 礼让 | `GetLastInputInfo` tick + 光标位移 > 2 px，**排除自己发的输入**（`own_age > age + 40`），100 ms 轮询，等不到就放弃 |
| 每步前后帧 | 接上了 |
| 自检入口 | `tako-shell.exe --self-check`：与托盘「试一下手」同一条路，不必有人去点托盘；判词进 stderr，也能自己跑（12-21 加）。填之前最多等 6 秒让记事本回到前台（`reach::wait_front`）——按托盘这一步本身就会把前台拿走，不等就必然撞 `needsFront` |
| **未验** | `PostMessage` 对 Electron / 微信是否 no-op；`SendInput` 的 DPI / 多屏；中文输入法开着时标点会不会被吞 |

### freefall（`agent.rs`，18,486 B）

- 只起客户端：`--mode background --private <App> --text <话>`。不传 `drive`（上游拒绝）、不传 `--max-width`（只有 Linux 客户端有）
- stdout 每行映射到页面已有状态名；退出码决定停在哪张脸
- 会话期间对 goo / panel 打 `WDA_EXCLUDEFROMCAPTURE`，结束恢复
- 6 个单测
- **未验**：真跑一次、`--fake`、`SetWindowDisplayAffinity` 实效

### 记录器（`recorder/`，11 个文件）

| 文件 | 字节 | 到什么程度 |
|---|---|---|
| `capture.rs` | 11,559 | BMP 写出、crop、帧结构，有测试 |
| `win_capture.rs` | 10,204 | GDI 抓帧，从 tarball 抢救回来 |
| `runner.rs` | 24,313 | `StepRecorder` / `Recorder` / `Args`；`tick()` 仍是 `TODO(wire)` |
| `store.rs` | 11,919 | `Ring` 有测试；`SqliteStore` 是空壳（没有 rusqlite） |
| `policy.rs` | 10,374 | 黑名单优先、默认关闭且暂停，有测试 |
| 其余五个 | — | 结构与纯逻辑，未接线 |

### 语音

**一行没写。** WASAPI → PCM16 → 13 字节头 → `input.audio.end` 整条链是空的。按 `ROADMAP.md` 第 5 条，会塞进 Python sidecar 而不是 Rust。

### brain

Python sidecar 与网关在 12-17 之前已通（面板回复截图在 `pkg-r19`）。这轮没动。

## 还差什么才算「能用」

按 [`ACCEPTANCE.md`](./ACCEPTANCE.md) 的三档，现在「手」全部停在**一半**：

- `click` / `fill`：**真机过了**（12-21 12:47，托盘「试一下手」在空白记事本上跑通三步；正文读到 16 个字「Tako 到 Windows 了」，磁盘文件仍 0 字节，它没代按保存）。托盘那一格不经模型，跑完气泡会说哪一步过、哪一步没过
- `point`：圈画得出来（`ink.rs` + `assets/ink.html` 的独立透明窗），但没人在真机上亲眼见过一次
- 章鱼「会说话」：`say` 窗、气泡定位（`say.rs::place`）、逐字浮现与停留时长（`say.html` + `say.rs::hold_ms_for`）、新手提示只出现一次（`hints.rs`）都有了；但一次都没在真机上见过，那句「第一次见面」也还没人听过
- 章鱼「懒散」：三件都接上了，也都只在假时钟和假画布里走过，真机上一件都还没亲眼见过——睡相画得出来（`STATES.sleeping` + `drawSleepZ`），`nap.rs` 量着「指针多久没碰过身体」，两分钟就睡、一碰就醒；闲着四十秒从右腰伸一只手、1.5 秒收回（`stir()` + `drawStretchArm`）；闲着九十秒从脚边喷一小摊墨、2.6 秒吸回去（`squirt()` + `drawInkSpill`）
- 章鱼「装扮」：六个颜色 token 已全部走 `PALETTE`，`window.tako.palette()` 换得动（本机 789 次绘制赋值对照证明默认配色一字未变），`palette_set` 命令 + `palette.json` 落盘，换过的颜色重启还在（stub 的 `AppHandle` + 真临时目录验过）；`axes` 与第一件配饰（头顶蝴蝶结）也进了页面，`window.tako.dress()` 换得动，不戴时 1,332 帧逐字节不变；但面板里既没有选颜色的地方也没有选配饰的地方，配饰同样落盘（`dress_set` + `dress.json`，重启还戴着）——离「用户能换装」还差一个界面

## 下一步

- `point` 墨圈的肉眼那一眼：0.4.x 第 ① 条（`click` / `fill`）已在真机上过了，剩下第 ② 条。此前它只能报「调用排队了」；从这一轮起会自己报一次真身——`ink::last_shown()` 记下窗口 `visible` 与**实际**落点/尺寸（`outer_position` / `inner_size` 读回），自检在 `show` 之后停 120 ms 打一行 `Tako self-check: 墨圈 <w>x<h> @ (<x>, <y>) visible=<true|false>`。这一轮补上后半句：收窗那一下也会自己报——`hide()` 之后读回 `is_visible`，并记下从 `show` 到 `hide` 的真实毫秒，自检在判词之前再打一行 `Tako self-check: 墨圈已收 visible=<true|false> 停了 <n> ms`。「看得见」和「自己消失」各有一行自报。这一轮又收掉一个会让那一眼看起来「坏了」的缺口：窗口原来只认「有人要画」，谁都能撤、谁都能再扶起来——第二次 `point` 落在第一次的 900 ms 里，第一个定时器会把刚画出来的圈提前撤掉；页面若在停留期之后才加载完，`repaint` 会把圈重新扶上屏，而那时已经没有定时器管它了（一直挂着）。现在 `Marks { serial, until }`：`begin` 给新圈发序号并记截止时间，`hide` 只撤最新的那一个，`repaint` 只在截止时间之前才画，撤完把截止时间清掉。这一轮补的是同一个缺口的另一半：那 900 ms 原先从 `show` 返回那一刻开始数，而 `paint` 是排到 UI 线程去的队列——主线程正忙着跑这次自检时，圈可能只露了几百毫秒，日志却照样写「900」。现在 `Shot` 带着自己的 `serial` 和上屏时刻，`hide` 线程先等这一道画真的落地（最多等到 `HOLD_MS + 400 ms`），再只睡剩下的那一段；`Gone` 另记一个 `held_ms`，是拿窗口自己的时刻减出来的「真挂了多少」。自检两行因此变成 `墨圈 <w>x<h> @ (<x>, <y>) visible=<…> 上屏 <n> ms 前` 与 `墨圈已收 visible=<…> 在屏上挂了 <n> ms（从请求算 <m> ms）`。下一步：真机上跑一次，对着这两行 + 一张截图确认，不用录像计时。

见 [`ROADMAP.md`](./ROADMAP.md)。`0.4.x` 的代码已经齐了，卡在没上过真机；`0.5` 的 1、2 两条代码都已落地（`say` 窗 + `place()` + 逐字浮现 + 提示去重）；`0.5.x` 第 3 条**打扮轴**的第一步也落了（颜色收进 `PALETTE` + `window.tako.palette()`），但要让「换装」真的到人手里，还缺 Rust 那条命令和落盘——先不急着补。第 4 条**懒散动作**的前半截也落了：`nap.rs` 量着「指针多久没碰过身体」，`NAP_AFTER = 120 s` 一到它就自己睡、再一碰就醒（真机上要这么长还是更短，等一次亲眼看，改一个数的事）。第 4 条的三个懒散动作全落了（睡、伸、喷墨）；第 3 条**打扮轴**的第二截也落了：`palette_set` 命令 + `palette.json` 落盘 + 页面加载完就还原，换过的颜色重启还在。配饰的家已经落好（`dress.rs` + `dress.json`，重启还戴着）。下一小步是这一轴剩下的最后一截：面板里选颜色 / 选配饰的界面（面板 UI 在 Python sidecar 里，`assets/index.html` 只是占位）——界面一有，「换装」才算到人手里。

真机验收一次跑完三件事就算过，判据只有三条：让它对记事本做「找按钮 → 点 → 填一行字」——① 墨圈落在目标上，约 900 ms 后自己消失；② 记事本里确实出现那行字，且它没有代按发送；③ 中途一动鼠标，它立刻停手并说清差哪一步。三条都中，`click` / `fill` / `point` 才从「一半」升到「能用」；中不了就照失败的那一条回去改，不靠 CI 绿抬分数。

## 验收口径

**CI 绿**和**`get_file_contents` 能看到文件**必须同时满足。只信 CI 绿，会被 tarball 那类链路骗过去。任何「从外部 URL 拿文件覆盖仓库」的通道（tarball、sync-goo）都属于这一类，用之前先问：它会不会把仓库拉回去。

## 12-21 补记：补丁落了，没人构建它

预览包停在 12-20 15:50 那次构建上。原因不是 shell 编不过——这次改动 `check.yml` 是绿的（96 passed）。真正的原因是搬运方式：`patch/*.patch` 落地的提交带的是 `GITHUB_TOKEN`，GitHub 不会把它当成触发事件，`check.yml` 是 `patch-apply.yml` 里显式 `gh workflow run` 请出来的，而 `shell.yml` 没有这一句。于是壳的改动从补丁落地后一次都没被编成 zip，能双击的那份永远比 main 旧；真机验收拿到的要么是旧包，要么得自己在 Windows 上编。现在 `patch-apply.yml` 在补丁动了 `shell/`、`windows/`、`Sources/brain/` 时，也把 `shell.yml` 请一次。
同一轮还补了一处：托盘「试一下手」加了单次守卫（`selfcheck.rs` 的 `BUSY`），连点两下不会开两条线程去抢同一个记事本，第二下只说「上一次还在走」。12-20 17:56 UTC 核过当时的包：15,306,039 B，`tako-shell.exe` 里 `试一下手`、`上一次还在走`、`Tako 到 Windows 了` 三串都在，能双击的那份终于等于 main。

## 12-21 补记之二：自检能自己跑了，也让 `fill` 的假成功现了形

托盘那一格从来只有人的手能按到，于是「手到底成不成」这件事一直悬在「等一眼」上。现在 `tako-shell.exe --self-check` 走的是同一条路（`selfcheck::run` → `reach::run` → `ink::show`），判词用 `eprintln!` 落进 stderr，脚本也能读。

第一次在真机上跑出来的东西，比预期值钱：

1. **刚开的记事本会说「没有能打字的地方」。** 自检自己拉起 `notepad.exe`，窗口出来了、正文控件还在长，`resolve` 只等窗口不看控件，于是 4 秒的等待实际等了个空壳。现在 `find_ready()` 等的是「窗口在、打字区在」，同一台机器上不再复现。
2. **`fill` 是假成功。** 点是真的（光标停在正文里，行 2、列 34），字一个没进。`reach.rs` 的 `post_text` 只能答「投递了、`verified: false`」，而自检只看了 `ok`，于是打出「16 个字填进去了」—— 记事本状态栏还是 2,576 个字符。现在自检用 UIA 的 TextPattern 读回正文，前后长度一比：`手卡在第 3 步：圈画了、点中了，字投递出去但正文里没有（这个窗口不吃后台投递）`。判词改了，测试也跟着改了（`a_fill_that_was_posted_but_never_landed_is_not_a_working_hand`）。

真机这一轮的结论按 `ACCEPTANCE.md` 记：`click` 与 `point` 已经过（圈落在正文上、点落下去了），`fill` 仍是「一半」—— 而且现在它自己会说「一半」，不再冒充「能用」。

重建后的包（12-21 03:19 CST，15,294,124 B）里 `Tako self-check:` 与「字投递出去但正文里没有」都在。本轮补丁落地后 `shell.yml` 又重建了一次：**15,293,863 B / 12-21 03:49 CST**，解出的 `tako-shell.exe` 9,509,376 B 里按字节能搜到「字符已投递」×2、「后台投递被这个窗口丢了」×1，能双击的那份当时是 `1ef51aa`。**补记之四落地后 `shell.yml` 又建了一次：15,316,870 B / 12-21 04:45 CST**，解出的 `tako-shell.exe` 9,571,840 B 里能搜到「真键鼠打完了」「这个窗口没吃进去」，能双击的那份当时是 `920929a7`。**补记之五落地后 `shell.yml` 再建一次：15,314,889 B / 12-21 05:48 CST**，`tako-shell.exe` 里搜得到「这几秒里记事本没到前台」，能双击的那份现在等于 `8565de4f`。

## 12-21 补记之三：`fill` 自己认不认账

上一轮把「投递当成功」的问题堵在自检那一层：自检读回正文，投递没落地就说没落地。但 `reach.rs` 仍然会对外答 `{"ok":true,"method":"postMessage"}`，也就是说任何走大脑那条路的调用方，拿到的还是一句「填好了」。这一轮把这条账挪回 `fill` 自己身上：

- 投递前后各读一次正文（`document_text`），只比字数、按字算不按字节算（`grew_by`）。正文长了才算填进去，答案带上 `verified: true` 与 `grewBy`（比投递前多了几个字）。
- 正文没长——也就是 Win11 记事本那种「收下就丢」——不再返回成功，而是接着走真键鼠那条：`real_click` + `real_text`。它仍要「已前台 + 主人静默」，所以现在拿到的多半是 `needsFront`；但这条答案上加一个 `postDropped: true`，错误文案说清「后台投递被这个窗口丢了（Win11 记事本不吃 WM_CHAR）」。
- 为什么要这么改：真键鼠那条路以前**根本到不了**——投递一返回成功就结束了，记事本在前台也不会真打字。现在这条路通了：把记事本点到前台、再按一次「试一下手」，走的就是 `SendInput`，打完自检照样读回核实。
- 读不出正文的窗口（没有 TextPattern）仍旧原样返回投递结果：没有可比的东西，就不假装核实过。

单测两条：`a_document_that_did_not_grow_did_not_take_the_text`（正文没长 = 没填进去；中文按字算，16 个字符不是 48 字节）、`a_dropped_post_says_why_the_real_keys_are_asked_for`（被丢时答案带 `postDropped` 且说清 `WM_CHAR`；没被丢时答案不动）。

仍是「一半」：这一轮改的是账目，不是那一眼。记事本在前台按一次，字真出现在正文里，`fill` 才升到「能用」。

## 12-21 补记之四：真键鼠那条也读回

补记之三只给 `postMessage` 那条路配了读回，真键鼠那条（Win11 记事本上真正干活的那条）发完就答 `{"ok":true,"method":"sendInput"}`——「键发出去了」和「字在正文里」仍是两句话。这一轮把同一把尺子量到这条路上：

- `real_text` 之前先取一份正文，打完之后再取一份：长了个头才算进去，答案带 `verified: true`；没长就是 `verified: false`，文案写明「真键鼠打完了，正文和打之前一样——这个窗口没吃进去」。
- `SendInput` 只是把按键排进队列，窗口是之后才处理的，第一读可能抢在字前面。所以读回做四拍短等（每拍 60 ms），读到就停；命中的情况一拍都不花。
- `clear: true` 不能按「变长」判：它先 Ctrl+A 删掉旧文，正文可能反而变短。那条路改判「尾巴里有没有这一行」（`took` 的 `clear` 分支），顺带忽略 `\r`，不让记事本自己的换行算成没打进去。
- 读不出正文的窗口（没有 TextPattern）仍旧原样返回：没有可比的东西，就不假装核实过。

单测两条：`a_cleared_document_is_judged_by_its_tail_not_its_length`（清空后变短也算进去；caret 停在中间、正文变长也算）、`a_real_typing_that_did_not_land_says_so`（没落地时 `verified: false` 且说明「没吃进去」）。

仍是「一半」：这一轮把真键鼠那条的账也记清了，真机那一眼还是没过——记事本在前台按一次，看到 `verified: true` 或那句「没吃进去」，才知道这条到底通没通。

## 12-21 补记之五：按托盘那一下，前台是拿走的

真机那一眼一直没跑成，除了没有一台在线 Windows，还有一处会在真机上必然撞上的：自检的动作顺序是「找记事本 → 圈正文 → 点 → 填」，而**「填」的真键鼠那条只对已在前台的窗口动手**——偏偏启动这次自检的那一下（点托盘「试一下手」）就是把前台从记事本拿走的动作。也就是说按得再准，填那一步都会立刻答 `needsFront: not_front`，验收永远差最后一步。这一轮把这段补上：

- `reach::wait_front(win, limit_ms)`：纯粹等，100 ms 看一次 `GetForegroundWindow`，等到给的时间用完为止，**不替任何人把窗口切到前台**（红线没动：手不自己抢前台）。
- 自检在点完、填之前插一段：最多等 6 秒（`FRONT_WAIT_MS`）。等到了就照常填；等不到才说话，且说的是下一步怎么办：「手卡在第 3 步：圈画了、点中了，但这几秒里记事本没到前台（真键鼠只对已在前台的窗口动手）。点一下记事本，再按一次「试一下手」」。
- 6 秒这个数是配着「圈还在的时候把记事本点回去」的节奏定的：圈 900 ms 就收，人看到圈之后去点记事本，两三秒足够；按错了也不至于让气泡干等。
- 装在自检里而不是 `fill` 里：`fill` 也会被大脑那条命令叫到，让它自己干等 6 秒会把命令队列堵住；自检本来就在自己那条线程上，等得起。

这一处只能靠编译和 CI 验（Win32 的前台状态在 Linux 上没有），真机上的顺序是：按「试一下手」→ 看圈落在正文上 → 点一下记事本 → 它接着填一行，气泡报 `verified` 或「没吃进去」。

## 12-21 补记之六：字进没进去，只留一个判据

- 自检原有两套判据：`reach::fill` 自己读回正文、按**字符**比、给出 `verified`；`selfcheck` 又按**字节长度**比一次，`fill` 的 `verified` 看都不看。两边只要有一边没读到正文（UIA 偶发返回空），就会一头说「填进去了」、一头在气泡里说「字投递出去但正文里没有」——而人只看气泡。
- 现在 `selfcheck::landed(fill, before, after)`：`fill` 给了 `verified` 就用它（字是它打的，读回也该由它来说）；`fill` 读不到正文（没有 `verified`）才用自检自己那次读，且同样按字符比。
- 判词跟着改：第 3 步没成时，若 `fill` 留了 `note`（「后台投递被这个窗口丢了（Win11 记事本不吃 WM_CHAR）」或「真键鼠打完了，正文和打之前一样——这个窗口没吃进去」），气泡照它说；只有 `fill` 什么都没说时，才回到原来那句「字投递出去但正文里没有（这个窗口不吃后台投递）」。真键鼠那条根本没走投递，说它「不吃后台投递」是错的。
- 三条单测：`verified:true` 而自检读不到时仍判「过得去」；真键鼠失败时气泡用 `fill` 的原话、且不出现「不吃后台投递」；`fill` 没给 `verified` 时退回自检自己的读回（长了一行算过，没长和读不到都算没过）。
- CI：run `50691112758`，**106 passed / 0 failed**，`TEST_EXIT=0 / EXIT=0`；同一次 push 的 `shell.yml` 重建了预览包 —— **15,310,527 B / 12-21 06:55 CST**，`tako-shell.exe` 9,536,512 B 里按 UTF-8 搜「字没进去（」命中 1。能双击的那份现在等于 `28fae6cc`。
- 记账：17 号补丁第一版是我照着 `Read` 出来的 diff 重敲的，hunk 头与实际增删行数对不上，`patch-apply` 的 `git apply` 直接拒收；第二版把推前那份字节原样抄过去才做到推回 `IDENTICAL`。按字节算的东西只能复制、不能复述。

## 12-21 补记之七：别人的字，不碰

- 原来的风险写在这里：自检「优先用已开的记事本」，而手上开着的那份通常是自己的文件（这台机上是 `_说明.txt`，2,576 字）。`clear: false` 只保证不清空，挡不住追加——追加一行，文档就脏了，之后顺手一存，那行字就进了人家的文件。项目红线是「不碰用户本地数据」，这不是产品口味问题。
- 现在 `walk()` 在点完之后、填之前看一眼现状：`typed_before` 非空就到此为止，只留圈和点（这两步本来就验过，且不改任何数据），气泡说：「手停在第 3 步之前：圈画了、点中了，但这个记事本里已经有 N 个字，那是你自己的东西，就不往里填了——开一个空白记事本，再按一次「试一下手」」。
- 读不出正文（`None`）不算这一档：那是「不知道」，硬当成「有字」会让 UIA 偶发读空时连空白记事本也不填，验收就永远差一步；这种情况照旧填，由 `fill` 自己的读回说话。
- 一条单测：`a_document_that_already_has_words_is_not_typed_into`（带字数、带「就不往里填了」、带「空白记事本」，且不出现「手过得去」）。
- CI：run `50696641190`，**107 passed / 0 failed**，`TEST_EXIT=0 / EXIT=0`。07:57 CST 查预览包仍是 06:55 那份（15,310,527 B），`shell.yml` 这次还没重建完，下次心跳先核。

## 12-21 补记之八：空白记事本，自己挑、自己开

- 上一处留了个不显眼的死结：`resolve` 同名多窗口取屏幕**面积最大**的那个，而手上的文件通常比新开的记事本大。所以「开一个空白记事本，再按一次」在真机上是一句走不出去的话——再按一次还是选中原来那份，还是同一条气泡。验收卡在这里，看起来却像手不行。
- 现在自检不再借 `resolve` 挑一个，而是自己 `enumerate` 出屏幕上所有记事本（`hands::enumerate` 由私有改为 `pub(crate)`），只留正文区已经建好的（`locate_document` 通过），读一遍各自的正文字，再按「空的 → 读不出的 → 有你自己的字的」排序，同类取面积最大的。
- 排序落在纯函数 `pick(candidates, may_hold_words)` 上：`may_hold_words = false` 时带字的文档根本不进候选。所以只有你的文件开着时，它挑不出目标，就**自己开一个**空白记事本（`notepad.exe`，不落盘），再等 4 秒；开不出来才退回「面积最大的那个」，那种情况它一个字都不填，只用气泡说清里面有什么。
- 读不出正文（`None`）排在带字的前面、空的后面：那还是「不知道」，而把「不知道」排在「明知是你的字」前面，最坏是填进一个读不出字的空窗，不会是你的文件。
- 四条单测：空白赢过带字的；读不出的排在带字的前面；全是带字时不给目标（但退回时仍指出那个窗口）；两个空白取大的。
- CI：run `50703073781`，**111 passed / 0 failed**，`TEST_EXIT=0 / EXIT=0`。

## 12-21 补记之九：清单得能对上仓库的字节

- `.ci/last-check.txt` 开头那段 `src/... : SHA256` 是「这次 CI 到底编了哪份字节」的唯一凭据，心跳每轮也靠它判断 CI 状态。这一轮把它两个毛病都修了（只改 `.github/workflows/check.yml`，单文件 5.8 KB，不进 `patch/`）。
- 毛病一：名单是手写的——`agent.rs`、`hands.rs`、`main.rs`、`goo.rs` 加 `recorder/` 四个。而这几天真正在改的 `selfcheck.rs`、`reach.rs`、`ink.rs` 一个都不在里面，一颗绿心说不清自己编了哪份「手」。
- 毛病二：哈希算的是 CRLF 之后的字节。同一个 `hands.rs`，仓库里是 `A67C88D5…`，清单印的是 `E52AFAC8…`（Windows checkout 把行尾换了），所以没有一行能拿仓库里的文件复核。
- 现在名单改成走目录（`Get-ChildItem -Recurse -Filter '*.rs'`，25 个 `.rs` 全在，顺序按全路径排），哈希前把 CRLF 折回 LF。做法是把字节按 Latin1 一对一映射成字符串再折行尾，不经过编码转换，任何字节都不会被改写。
- 验的办法就是这条改动自己的产出：新的 `last-check` 里 `src/selfcheck.rs`、`src/reach.rs`、`src/ink.rs`、`src/hands.rs` 四行，与本地对 raw 文件算出的 SHA256 逐个相同（`1E7271B4…` / `43477B52…` / `CFCC6D45…` / `A67C88D5…`）。
- 也就是说从这一轮起，「CI 提到了哪个文件」不再靠记性：读 `.ci/last-check.txt`，拿仓库字节算一遍哈希就能对上。
- CI：run `50708925120`，**111 passed / 0 failed**，`TEST_EXIT=0 / EXIT=0`。

## 12-21 补记之十：接手不是完成

验收第 ③ 条要的是「中途一动鼠标，它立刻停手并说清差哪一步」。这条的代码一直在（`Gate` 同时看鼠标位移和 `GetLastInputInfo`，`real_text` 每 4 个字查一次 `taken_over`），错的是账目：

- `real_text` 被接手时返回 `ok: true` + `stoppedBy: "user"` + `chars` / `rest`。`fill` 看到 `ok` 就照旧往下走 `wait_took` → `landed`，而正文确实因为那几个字长了，于是标成 `verified: true`。半行被记成「填进去了」，气泡还说「手过得去……你接手了」——和「投递当成功」是同一类的抬分。
- 这一轮把「接手」单独成一档：`fill` 看到 `stoppedBy` 就不再套读回（`verified` 不出现，`chars` / `rest` 原样留着，说清打了多少、还剩多少）；`selfcheck` 的 `verdict` 把这一档提到 `!landed` 之前，判词换成「手停下了：圈画了、点中了，打了 N 个字以后你接手了，剩下的 M 个字没再打——这一行没写完」，原来那句「手过得去……你接手了」删掉。
- 单测两条：`a_fill_the_owner_cut_short_is_not_a_finished_fill`（reach：带 `stoppedBy` 的答案走这条路，打完的、失败的都不走）、改写的 `a_check_the_owner_took_over_says_so_instead_of_claiming_success`（还断言气泡里不再出现「手过得去」，并报出「剩下的 12 个字」）。
- 顺手核了 `point` 那条链：`hands::cmd_point` → `point_within` → `show_marker` → `ink::show`；`tauri.conf.json` 的 `ink` 窗口 `transparent` / `decorations: false` / `alwaysOnTop` / `skipTaskbar` / `focus: false` 都在，`paint` 里 `set_ignore_cursor_events(true)`，`on_page_load` 的 `PageLoadEvent::Finished` 接 `ink::repaint`。墨圈缺的仍旧只有真机那一眼，不是接线。
- CI：run `50716242468`，**112 passed / 0 failed**，`TEST_EXIT=0 / EXIT=0`（比上一轮多一条）。清单里 `src/reach.rs` = `B4FDC3CA…`、`src/selfcheck.rs` = `B0D3A6D2…`，与本地对 raw 文件算的逐位相同。
- `shell/` 动了，`patch-apply.yml` 请了 `shell.yml`：新预览包 15,321,338 B / 12-21 10:46:37 CST，解出的 `tako-shell.exe` 9,603,072 B 里「手停下了」「这一行没写完」各 ×1，能双击的那份现在等于 `1340797e`。



## 12-21 补记之十一：等不及就不等了，那条路本来不用等——16 个字真进去了

`patch/26` 之后，真机第二次跑到第 3 步，判词是「这几秒里记事本没到前台」。查下去，不是 `fill` 失败——`fill` 根本没被调用：`selfcheck.rs` 在它之前先 `wait_front(6000)`，等不到前台就 `return`。而 `patch/27` 加的 UIA 值模式通路恰恰不需要前台（记事本编辑区 `RichEditD2DPT` 支持 `ValuePattern`，`SetValue` 在后台有效；本机用 UIAutomationClient 单验过：写入后 `Current.Value` 与 `TextPattern` 同时变，磁盘文件不变）。两件事叠在一起，等于给唯一一条不问主人注意力的路砌了道墙。

`patch/28` 把门改成礼：`wait_front` 还等，但不再因超时提前返回；`fill` 试完投递、试完值模式，最后才轮到真键鼠，而真键鼠那条自己判 `is_front` 并说 `needsFront`。只碰 `selfcheck.rs`，删 7 行、加 5 行。

- 补丁 1,481 B：`1f8aad86`（推）→ `26b9d32d`（apply）→ CI run `50727456768`，**113 passed / 0 failed / `TEST_EXIT=0` / `EXIT=0`**。线上 `selfcheck.rs` 24,362 B、sha256 `501ffeb2…`，与本地补丁应用后的字节逐位相同。
- `shell/` 动了，`patch-apply.yml` 请了 `shell.yml`，新包 12:24:42 CST 重建完：15,328,452 B（比 `patch/27` 那份少 222 B）。`github.com` 直连仍不稳（多次 `http=000`），这份是从签名后的 release-assets 地址断点续传下来的；解出的 `tako-shell.exe` 9,612,288 B 里「但这几秒里记事本没到前台」**0 次**、「手过得去」1 次，确认拿到的是新包而不是旧的。
- **真机第三次跑，判词变了：**

  ```
  Tako self-check: 记事本 hwnd=14618110 app=Notepad title="tako-selfcheck.txt - Notepad" 899x1080
  Tako self-check: 手过得去：圈画了、点中了、16 个字填进去了。记事本里该多一行“Tako 到 Windows 了”
  ```

- 自己又核了一遍，不只信它自报：UIA 的 `TextPattern` 和 `ValuePattern` 都读到 16 字符「Tako 到 Windows 了」；`%TEMP%\tako-selfcheck.txt` 仍是 **0 B、时间戳 11:59:23 没变**——它没有代按保存，那行字还在主人手里。主人原来那 5 个标签全在，全「未修改」。
- **0.4.x 第 ① 条按 ACCEPTANCE 从「一半」升到「能用」：记事本上点得中、填得进。** 走的是 UIA 值模式（`hands.rs::set_document_value`），不是坐标视觉，也不是前台真键鼠。
- 顺手记一条副作用：`--self-check` 跑完，`tako-shell.exe` 不自己退，还把 `brain\Tako.exe` 一起拉着驻留（这一轮收尾时手工结束了 pid 38692 / 21092）。这是自检的收尾没做，不是手的事，下一轮单独看。

## 12-21 补记之十二：让它自己说「我在屏幕上」，不必等那一眼

第 ② 条一直卡在同一件事上：`ink::show` 返回 `true` 只说明窗口找得到、`eval` 排上了主线程；那块透明窗到底有没有上屏、落在哪，代码里没人问过。所以「没见过墨圈」这件事，从日志里区分不出是「画了但被别的窗口盖住」「落在屏幕外」，还是「压根没 `show`」。

`ink.rs` 加了 `Shot { visible, x, y, w, h }` 与 `last_shown()`：`paint` 在 `window.show()` 之后立刻读 `is_visible()` / `outer_position()` / `inner_size()`，存进 `SHOWN`。自检在 `ink::show` 之后停 120 ms（给主线程的画一次机会），再取这个值打一行：

```
Tako self-check: 墨圈 <w>x<h> @ (<x>, <y>) visible=<true|false>
```

数字是窗口**自己**报的，不是 `ring_for` 算出来的期望值——两者不一致就说明 `set_size` / `set_position` 没生效，这一行当场看得见。

- 补丁 2,944 B：`723ef55a`（推）→ `4532deb3`（apply，补丁在 main 上 404）→ CI run `50732766269`，**113 passed / 0 failed / `TEST_EXIT=0` / `EXIT=0`**。线上 `ink.rs` 8,941 B / sha256 `a4ddae27…`、`selfcheck.rs` 24,850 B / `f13080da…`，与本地补丁应用后的字节逐位相同。
- 这一行不是「肉眼那一眼」的替代：截图仍是判据。它只把「猜为什么没看见」这一步省掉。

## 12-21 补记之十三：收窗那一下也得自己说

- 第 ② 条一直卡在同一件事：墨圈承诺「约 900 ms 后自己消失」，可代码里没人问过它到底走没走。上一轮让它在开场自报（`Shot` / `last_shown()`），这一轮把收尾那半截补上。
- `ink.rs` 加 `Gone { visible, after_ms }` 与 `static GONE`；`hide()` 改成 `hide(app, after_ms)`：先 `window.hide()`，再读回 `is_visible()` 存进 `GONE`。读不回来算「还在」——那才是用户会碰到的那一侧，圈卡在按钮上不走。
- 计时用 `Instant`：起线程时记 `began`，醒来后 `began.elapsed()` 才是它真正停的毫秒，不是被要求的 900。`sleep` 会超时，句子该引用窗口，不该引用请求。
- `show()` 里把 `GONE` 清空：开了新的圈，「上一个的结局」就不再是答案。
- `selfcheck.rs` 在判词之前再打一行 `Tako self-check: 墨圈已收 visible=<true|false> 停了 <n> ms`。放在判词前是故意的：那一行让「圈还挂着」在判词里露出来，而不是被一句「手过得去」盖过去。
- 补丁 4,231 B（`patch/32-ink-gone-self-report.patch`）：`f8277015`（推，线上字节 sha256 `bd617136…` 与本地逐位相同）→ `f5acc4c6`（apply，补丁在 main 上 404）→ CI run `50736867228`，**113 passed / 0 failed / `TEST_EXIT=0` / `EXIT=0`**。线上 `ink.rs` 10,416 B / sha256 `34b4713f…`、`selfcheck.rs` 25,323 B / `c494f353…`，与本地应用后逐位相同。
- 这一步不替代截图：它把「看得见」和「自己消失」都变成日志里能被反驳的句子，真机那一次跑完，两条一起看。

- 这一步仍在 0.4.x 第 ② 条的代码侧，不替代截图；它保证真机上看到的那一下就是「最新要的那一下」，且 900 ms 之后确实没有人再把它扶起来。

## 12-21 补记之十四：圈是谁的，得说清楚

- 墨圈现在两头都会说话，但它没说过「这一块窗现在归谁」。`show` 每次都能排一次画，`hide` 的定时器各自跑各自的：第二次 `point` 落在第一次停留期里，第一次的定时器到点就把**刚画出来**的那个圈撤了，自报还会说「收了 visible=false 停了 900 ms」——报告是准的，撤的却是别人的圈。
- 更难受的是另一头：`repaint` 在页面加载完时把 `LAST` 里的圈再画一遍，而 `repaint` 从不排 `hide`。这份保护本来是为了「第一次 `point` 排在页面就绪之前，窗口空着」，但只要页面是在停留期**之后**才加载完，圈就被重新扶上屏、再没有人管它——一个永远挂在桌面上的墨圈，click-through 所以点不掉，也没有一处日志会说它不该在。
- 两件事是同一个问题：窗口没有主人。`ink.rs` 加了 `Marks { serial, until }`——`begin()` 给新圈发序号、记下截止时间并返回序号；`is_newest()` 判这个序号还是不是当前那个；`still_up(now)` 判最新的圈是否还在停留期内；`finished(serial)` 在最新那个收掉之后把截止时间清空。`hide` 先问 `is_newest`，不是最新就直接返回（让新圈自己收尾）；`repaint` 先问 `still_up`，过了停留期就什么都不画。
- 四条测试钉的是这套判断，而不是 `AppHandle`：没开过圈时 `still_up` 为假；停留期内为真、第 `HOLD_MS` 毫秒起为假；第二个圈拿到新序号后第一个不再是最新；旧的 `finished` 清不掉新的截止时间。
- 补丁 7,084 B（`patch/34-ink-mark-serial.patch`）：`33f71cc6`（推，线上字节 sha256 `412c54b7…` 与本地逐位相同）→ `7e10dbb8`（apply，补丁在 main 上 404）→ CI run `50744728243`，**117 passed / 0 failed / `TEST_EXIT=0` / `EXIT=0`**（113 + 这 4 条）。线上 `ink.rs` 15,238 B / sha256 `80e3d703…`，与本地应用后逐位相同。

## 12-21 补记之十五：900 ms 从哪一刻算起

- 圈会报「收了」，也会报「停了多久」，但那个「多久」数的是隐藏线程自己 `sleep` 的时长——也就是「我等了多久」，不是「它挂了多久」。两份数字不一样的时候，日志会站在错的那一边。
- 不一样是真会发生的：`show()` 把 `paint` 排进 UI 线程就返回了，隐藏线程立刻从 `Instant::now()` 开始睡 900 ms。主线程如果正在做这次自检（找记事本、读 UIA、跑 `fill`），`paint` 就可能晚几十到几百毫秒才轮到，圈实际只露了剩下的那一段，而日志照样写 900。第 ② 条的判词是「约 900 ms 后自己消失」，一条永远不会小于 900 的自报，等于没在判。
- 改法是把它挪回窗口身上：`Shot` 多带两样东西——`serial`（这一眼的答案属于哪个圈）和 `at`（窗口回答的那一刻）。`paint` 上屏后把 `at` 交给 `Marks::up_since`，最新那个圈的截止时间因此被重设成 `at + 900 ms`；隐藏线程先等这一道画落地（`wait_for_shot`，最多等到 `HOLD_MS + SHOW_WAIT_MS`），拿到 `at` 就只睡 `rest_of_hold` 算出来的剩余；收窗时 `held_for` 用同一个 `at` 减出「真挂了多少」，写进 `Gone::held_ms`。自检那两行跟着改口径：第一行带上「上屏 n ms 前」，第二行优先报「在屏上挂了 n ms（从请求算 m ms）」，读不回来才退回「上屏没读回来」。
- 顺带堵住同一条路上的另一个坑：`paint` 是先排队、后执行，如果它排到时这个圈已经被收掉（`finished`），画上去就再没有定时器管它——和上一轮 `repaint` 那个「永远挂着的圈」是同一个结果、另一条路。`Marks::is_open(serial)` 在开窗之前问一次：圈已经收了就什么都不画。
- 五条测试钉的都是纯判断，不碰 `AppHandle`：上屏前没有任何圈；停留期内为真、到点变假；第二个圈拿到新序号后第一个不再最新；旧圈清不掉新截止时间；收了之后不再接受晚到的画。另有两条算时间：`up_since` 把截止时间挪到上屏之后 900 ms，`rest_of_hold` 只返回剩下的那一段（已过点返回 0，没上屏也返回 0）。
- 补丁 12,416 B（`patch/36-ink-hold-from-the-window.patch`）：`e0f08763`（推，线上字节 sha256 `32fd757c…` 与本地逐位相同）→ `eb0360f6`（apply，补丁在 main 上 404）→ CI run `50753426153`，**121 passed / 0 failed / `TEST_EXIT=0` / `EXIT=0`**（113 + 8 条新测试）。线上 `ink.rs` 22,435 B / sha256 `630a171a…`、`selfcheck.rs` 26,118 B / sha256 `52bcbe02…`，与本地应用后逐位相同。
- 这一步仍不替代截图：它做的是让「900 ms」这句话在真机上能被证伪——如果那一眼看起来短，日志里的 `held_ms` 会跟着短，而不是继续报 900。
