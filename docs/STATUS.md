# Tako-win 现状（STATUS）

> 一眼看「现在到哪了」。缝什么、按什么顺序缝在 [`ROADMAP.md`](./ROADMAP.md)；验收三档在 [`ACCEPTANCE.md`](./ACCEPTANCE.md)；流水账在 [`PROGRESS.md`](./PROGRESS.md)（**还是 Mac 时代的记录，尚未迁过来**）。
> 本文件只回答三件事：版本是多少、每个模块真到哪一步、还差什么才算「能用」。
> 03:35 这一轮没有代码改动（环境只有云主机，`cargo test` 跑不了），只把 77 ms 的候选拿旧数字筛了一遍、记了补记之二十七；下面那行 02:55 仍是最后一次代码核对。
> 05:49 补：`CHANGELOG.md` 的 0.4.0 条目补上了（见补记之二十八），这一轮仍未动代码——环境只有云主机，没有 Windows 桌面，`cargo test` 跑不了；CI 是本轮开头按 `1353df3e` 读的，`137 passed`（run `50883743816`）。下面那行 02:55 仍是最后一次真机核对。
> 07:12 这一轮有代码改动（见补记之二十九）：气泡不再吃点击（`say` 窗补 `set_ignore_cursor_events(true)`，与 `goo`/`ink` 一致），收不收从「睡够就收」改成「有人指着就等、手一抬再留 700 ms」（`say::next_wait` / `say::over_card`，每 120 ms 看一眼指针）。Linux 上 `cargo check --tests --target x86_64-pc-windows-msvc` 0 error（`llvm-rc` 用只写占位文件的脚本顶住，仅做类型检查）；单测要 Windows 才跑得起来，CI 是裁判。下面那行 02:55 仍是最后一次真机核对。
> 07:01 这一轮有代码改动（见补记之三十）：只开一份——`alone.rs` 用本会话命名互斥体（`Local\top.techisle.tako.shell`）占名，第二份壳看到名字已被占就自己退，不起第二个托盘、不起第二份大脑；`Cargo.toml` 为此打开 `Win32_Security`（`CreateMutexW` 挂在它后面，不新增 crate）。三条 `alone::tests` 在 `windows-latest` 上真跑过（`145 passed`，run `50920054886`）。下面那行 02:55 仍是最后一次真机核对。
> 08:05 这一轮有代码改动（见补记之三十一）：只开一份的「第二下双击」不再等两只手——`alone.rs` 多了 `--alone-probe`，自检用 `current_exe()` 起一个自己的子进程，看它退出码是 `3`（看见名字被占、自己退了）还是 `0`（也拿到了名字，会多一个托盘、多一份大脑），八秒不退按「没问成」算；`main()` 一进门先读这个参数再 `claim()`。`147 passed`（run `50929147950`；文档那次 run `50931110762`）。下面那行 02:55 仍是最后一次真机核对。
> 08:43 这一轮有代码改动（见补记之三十二）：只开一份那条命令的答案不再含糊——`alone.rs` 给「互斥体没做成」单独一个退出码 `4`（`PROBE_UNSURE`），不再折进 `0` 去赖「第二份也拿到了名字」；自检那头的 `ask_alone()` 把「起不来 / 等不到 / 八秒没退」三件分别带回来，起不来时连系统给的原因一起写进气泡。`149 passed`（apply 提交 `9663dbbb`，run `50937726990`）。下面那行 02:55 仍是最后一次真机核对。
> 09:40 这一轮没有代码改动（见补记之三十三）：只把四份文档里「指着已经还掉的账」的句子改对——`STATUS` 版本表还写着「0.4.0 的条目还没有」（05:49 就补了）、`ROADMAP` 五、还点名「`CHANGELOG.md` 缺 0.4.0 条目」、`ACCEPTANCE` 六、还写着 `shell.yml` 的发布说明是旧的那句（实际两条 `gh release` 早已走 `--notes-file`）、而 `RELEASE-WINDOWS.md` 自己还写着「点一下、往输入框里填字…都还没有」——那句话每次构建都会变成发布页上的字。CI 本轮开工按 `79019115` 读：`149 passed`（run `50938307651`，`TEST_EXIT=0 / EXIT=0`）。下面那行 02:55 仍是最后一次真机核对。
> 10:57 这一轮有代码改动，但不在 `shell/`：新增 `.github/workflows/eyes.yml`，只为问一句「CI 那台 Windows 到底有没有桌面」（见补记之三十四）。五跑之后六项全 yes：`Microsoft Windows Server 2025 Datacenter`、`1024x768` 的屏、记事本 `visible True`、截图 `2406 / 3072` 个采样点亮着（图已读回看过，是真桌面不是黑屏）、`WM_CHAR` 发的 `Tako 到 Windows` 读回逐字相同、`WM_LBUTTONDOWN` 之后补的 `Z` 落在第 1 位（光标真动了）。顺带撞出一处真缺口：经典记事本的正文在 UIA 里是 `ControlType.Pane` + class `Edit`，而 `hands.rs::is_text_area` 只认 `Edit` / `Document`——这类窗口今天会被判成「这个窗口里没有能打字的地方」，改动留到下一轮。`check.yml` 本轮开工按 `734360b3` 读：`149 passed`（run `50956040101`，`TEST_EXIT=0 / EXIT=0`）。
> 11:53 这一轮有代码改动（见补记之三十五）：`hands.rs::is_text_area` 认下「`Pane` + class `Edit`」——三十四在 CI 跑测机上量到的那类经典记事本正文，不再被判成「这个窗口里没有能打字的地方」。判据抽成 `text_area_role(role, class)`，`class` 只在 `Pane` 那层多读一次；配一条不碰桌面的单测（七个断言）。Linux 上 `cargo check --tests --target x86_64-pc-windows-msvc` 0 error，断言要 Windows 才真跑。另：VIBEBOOK（Windows 桌面）这一轮进了环境列表，真机那一步的入口第一次打开。下一行是 14:46 这一轮；再下一行才是 12:38 那次真机自检的读数。
> 14:46 这一轮有代码改动（见补记之三十七）：不跑真机，只在 `reach.rs::fill` 里加记录——三条路（`post_text` → UIA `set_value` → 真键 `real_text`）每读一次正文就留一个字数，接成 `readBack` 一条链挂到答案上，每条提前返回的分支都带上。只记字数不记内容，读不到记 `?` 不记 `0`。`selfcheck.rs` 加一行 stderr 把这条链打到日志里。新增 4 条单测，老 150 条不动。下一轮的 `--self-check` 日志就能指出 `wa'j'a` 那 6 个字落在哪一段。
> 15:39 这一轮没有代码改动，只在 CI 跑测机上问了一句「值模式写进去的到底是什么」（见补记之三十八）：新增 `.github/workflows/eyes-value.yml`，用 UI Automation 的 `ValuePattern` 往经典记事本里写一行再读回。跑测机上的正文控件（`ControlType.Pane` + class `Edit`，`hwnd 66076`）报 `Unsupported Pattern.`——这条「不打扰主人」的路在经典记事本上走不通。推它的提交是 `c127d5c`，探针自己回写的 `.ci/eyes-value.txt` 在 `041aaf3`。
> 16:40 这一轮没有代码改动，只在 CI 跑测机上问了第二句「窗口消息能不能把这一行写进去、还不抢前台」（见补记之三十九）：新增 `.github/workflows/eyes-text.yml`，开两个记事本，第二个占前台，往第一个的 `Edit`（`hwnd 66072`）发 `WM_SETTEXT`。读数是 `WM_SETTEXT returned 1`、`after: 'Tako 到 Windows' (14 chars)`、码点逐位对得上（`84,97,107,111,32,21040,…`）、第二个记事本一个字符没动、第二次写 `abc` 把整段替换（`verdict: exact yes | replace yes | target in foreground no`）；但标题仍是 `Untitled - Notepad`，文档没被标脏。推它的提交是 `1a40c6e2`，探针回写的 `.ci/eyes-text.txt` 在 `3291050`。
> 17:52 这一轮有代码改动（见补记之四十）：`WM_SETTEXT` 接成 `set_value` 的兜底——`reach.rs::fill` 多了第三条路 `set_message_text`：取正文元素的原生 `hwnd`（`hands.rs::text_area_hwnd`，靠 UIA 找元素，不认 class 名）发一条 `WM_SETTEXT`，紧跟一条 `EM_SETMODIFY`，再用同一处 `document_text` 读回核对。只在空文档或调用方说了 `clear` 时动手（`may_replace` 管），与值模式同一条规矩。发送用 `SendMessageTimeoutW` + `SMTO_ABORTIFHUNG`、上限一秒：窗口不泵消息时不能把壳一起拖住。答案多了 `dirty`——写完读窗口标题，`*` 开头才算应用认了这次改动，不认就在 `note` 里写明「关窗不会提示保存」。新增 1 条单测（三档答案），老 154 条不动。Linux 上 `cargo check --tests --target x86_64-pc-windows-msvc` 0 error；CI run `51026316218`、`155 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。
> 20:08 这一轮没有代码改动（见补记之四十一）：新增 `.github/workflows/selfcheck.yml`，让 `windows-latest` 的跑测机自己把 release 壳建出来、跑 `tako-shell.exe --self-check`、在墨圈还挂着的那一帧抓两张屏，再把自检的 stderr 与截图写回仓库。七跑才通（`b95fc25`→…→`14ab4e4`），两个真原因各咬掉一跑：这个 job 的 `git push` 一直被拒而同 token 的探针 job 推得动（台账见 `gitprobe.yml`），于是改走 `gh api` 的 contents 接口；接口又因为把 20 万字节的截图 base64 成 27 万字符塞进 `-f`，撞上 Windows 命令行的 32 KB 上限而报「exit code 1、没有一句话」，改走 `--input -` 才落。run `51051978592` Success（6m 02s）。读数在 `.ci/selfcheck.txt`：墨圈 `764x449 @ (158, 201) visible=true`、上屏 111 ms、挂 900 ms 后 `visible=false`，截图 `.ci/selfcheck-ring.png` 与 `.ci/selfcheck.png` 都在仓库里；手卡在第 3 步——圈画了、点中了、字没进去。卡的原因是这台跑测机的记事本**不给读正文**（`填之前正文读不到（这个窗口不给读）`，`读回链=before=? → post=?`），所以「填得进」这半截跑测机答不了，仍要主人那台。`check.yml` 本轮开工按 `c6e01337` 读：`155 passed / 0 failed`（run `51026923131`）。
> 20:38 这一轮有代码改动（见补记之四十二）：`hands::document_text` 在 UIA 文本模式缺席时改问控件自己的 `WM_GETTEXT`（`WM_GETTEXTLENGTH` 取长、`SendMessageTimeoutW` 一秒上限）。上一轮跑测机上 `读回链=before=? → post=?`、「这个窗口不给读」的原因就此消掉：同一台跑测机、同一个记事本，这一轮读成 `填之前正文 0 个字：（空）`、`fill 路数=uia 读回链=before=0 → post=0 → valueIn=0 → value=16`、`填之后正文 16 个字`（码点逐位对上 `Tako 到 Windows 了`），气泡说的是**「手过得去：圈画了、点中了、16 个字填进去了」**——0.4.x ① 在 CI 跑测机上第一次三档全过。`check.yml`：`155 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`（run `51057986126`）；`selfcheck.yml`：Success（run `51057986270`，2m 33s），第二张圈也一并回传。apply 提交 `3ec89cdb`、`hands.rs` `885381BC…`。
> 22:44 这一轮只改文档（见补记之四十五）：自检的开关做便宜了（`selfcheck-ask.yml` 2,142 B + 一行 `selfcheck-ask.txt`），跑测机上按了一次——`再填一次 … keysIn=16 → keys=32 说明=真键鼠打完，正文已读回核实`，上一轮修掉的「主人接手了」没再出现；`point` / `step` 升「能用」，`fill` 仍一半。
> 23:45 这一轮有代码改动（见补记之四十六）：`fill` 的读回从「正文长了就算填进去了」改成「多出来的必须是这句话」——12-22 12:38 那 22 个字之所以被当成一次成功的填充，就是因为 `took()` 只看 `after > before`。现在按字数与这句话逐字对齐：正好的算填进去了，少了的说「少 N 个」，多出来的说「多 N 个——别的字符也进去了」，读不回来就说读不回来；一条都没进去才往下走别的路（已经落进去半句话时不再整句重打，免得留三份）。新增 2 条单测，把 16 与 22 那组真实读数钉成断言。
> 00:51 这一轮有代码改动（见补记之四十七）：`fill` 在字进去之前先读一眼目标窗口的输入法——`reach.rs` 多了 `Ime` 三档（`无` / `英文` / `转换中`）与 `ime_state`（窗口线程的布局 + 窗口自己的输入上下文），只读、不改任何一条填字路线；这条读数接在读回链末尾（`… → 输入法=无`），也写进答案的 `ime` 键。跑测机自检读数是「无」——那台是英语布局，复现不了 12:38 的 6 个字。
> 01:46 这一轮有代码改动（见补记之四十八）：`fill` 在三条后台路都没把正文挪动之后、按真键之前，先看一眼上一轮读到的输入法——`转换中` 就**停手**，不再按。理由是 `SendInput` 到窗口是按键，中文档输入法先把它当自己的输入，12:38 多出来的 6 个字符就是这条路上的样子；这条唯一的代价是那台机器上「多六个字」变成「一个字没打，并说清为什么」。`英文` / `无`（含读数没取到）仍照原样往下按真键。答案多了 `stoppedBy: "ime"`（与主人的 `"user"` 分开），`verified: false`、`note` 写「输入法在转换中，先把输入法切到英文再让我填」；读回链末尾多一截 `停手=输入法在转换中`。
> 02:57 这一轮有代码改动（见补记之四十九）：自检自己开的那份记事本，跑完自己关——`notepad()` 现在把 `spawn()` 的句柄留下（`Picked { win, started }`），`再填一次` 那行之后留 900 ms 给 CI 截图，再 `kill` + `wait`，写一行「自己开的那个已关（…）」；主人自己开的那个一个字节不碰。`selfcheck.yml` 里「字填进去了」那张图的时机也挪了：看见 `再填一次` 就拍（`$doneShot`），不再等日志收尾——否则记事本一关，照片里只剩桌面。单测 163 → 165。
> 03:50 这一轮有代码改动（见补记之五十）：自检的读数落盘——托盘按一次没有控制台（`windows_subsystem = "windows"`，stderr 无处可去），以前那些读数只活在一句话的气泡里、八秒后就没了；现在每一行同时进 stderr 与 `%LOCALAPPDATA%\Tako\selfcheck.log`，每次跑先写一行 `=== 2026-12-22 19:49:24 ===`（`GetLocalTime`），气泡末尾多一句「读数写在 …」。单测 165 → 168。
> 04:52 这一轮有代码改动（见补记之五十一）：`fill` 的「无」说清是哪一种无——`ime_state` 现在把布局号与窗口给回的东西一起带出来（`ImeRead { ime, detail }`），读回链末尾从 `输入法=无` 变成 `输入法=无(布局=0x0409，不是远东布局)`，答案多 `imeDetail` 键；三种「无」（英语布局 / 中文布局窗口不给输入上下文 / 上下文在手却读不出状态）各有各的句子，日志里不会读成同一句话。行为一字未改：`keys_are_the_imes_input` 仍只认 `转换中`。单测 168 → 169。
> 05:52 这一轮有代码改动（见补记之五十二）：输入法在转换中、`fill` 停手时，气泡原来报「手卡在第 3 步：字没进去（…）」——九十个字的长句塞进 320×92 的窗口，那句「先把输入法切到英文」排在最后。现在 `stoppedBy: "ime"` 在 `verdict` 里有自己的一句话：「手停在输入法上：圈画了、点中了，这个窗口的输入法在转换中，真键没敢按——把输入法切到英文，再按一次「试一下手」」（55 字）；长理由仍留在日志里，第一次 `fill` 那行也补上 `说明=`。单测 169 → 170。
> 06:57 这一轮有代码改动（见补记之五十三）：墨圈的「不挡手」以前只是 `set_ignore_cursor_events` 设的那个样式，桌面从没被问过。自检现在在圈还挂着的那 120 ms 里问一句「圈心那个点落在谁家的窗口上」——`WindowFromPoint` 会跳过带 `WS_EX_TRANSPARENT` 的窗，所以答出自己就是圈把点吃了。跑测机读数：`墨圈不挡手 过了：圈心那个点是别人家的窗（圈心 (540, 425) 落在 pid=Some(10148)，自己是 4220）`。单测 170 → 171。
> 07:52 这一轮有代码改动（见补记之五十四）：`fill` 的读数以前只在自检里留——可 12-22 12:38 那 6 个字符不是自检按的，是模型让它往一个开着中文输入法的记事本里填的，那一遍一个字都没留下。现在 `fill` 自己判断这一遍落没落定：`verified: true` 的不记，其余（停手、少 N 个、多 N 个、一条路都没走通）记一行 `fill 没落定 路数=… 停手=… 说明=… 读回链=…`，行首带本地时间，写进同一个 `%LOCALAPPDATA%\Tako\selfcheck.log`。主人不必再按自检——下次真让 Tako 填一次，那行就在。落盘只加了 `selfcheck::keep`（复用 `log_line` 与 `now_text`），不复制路径与追加逻辑；新增 2 条单测，其中一条把 12:38 那个「多 6 个字符」的形状钉成断言。`173 passed`（run `51201498857`）。下一行是 06:57 那一轮。
> 08:52 这一轮有代码改动（见补记之五十五）：12:38 那一遍的病根不在填字前的那道守卫，而在气泡——`fill` 明明把这句话填进去了（16 个字，外加 6 个别的），`verdict` 只看 `verified`，对着已经落进去的一行报「手卡在第 3 步：字没进去（字符投递了，正文比这句话多 6 个字符——别的字符也进去了）」。现在「多出几个」是答案里的一个数（`off_by` / `landed` 在 `Over(n)` 时挂 `extra: n`），气泡多一档：「手进去了，没落干净：点中了、字也在里面，正文还多出 6 个别的字——多半是输入法带的，切到英文再按一次「试一下手」」（57 字，与输入法那句同一个尺寸）。`fill` 的判据一条没改，`verified` 仍是 `false`。`174 passed`（run `51211437442`）。
> 09:52 这一轮有代码改动（见补记之五十六）：读数以前只在文件里，主人得先去 `%LOCALAPPDATA%` 捞出来再贴过来——而这道工序本身就是最后那一里地。现在按完「试一下手」，这一跑写的那一段（从它自己的 `=== 时间 ===` 到文件末尾）会以 `CF_UNICODETEXT` 放进剪贴板，再读回来数一遍字数；气泡末尾从「读数写在 …」变成「读数已复制到剪贴板（804 字），粘给我就行」，剪贴板没拿到就退回原来那句。跑测机上真跑过：`读数已复制到剪贴板（804 字）`（`.ci/selfcheck.txt`，提交 `579854f`）。`176 passed`（run `51221179914`）。
> 10:52 这一轮有代码改动（见补记之五十七）：填字的第一条后台路以前把 `WM_CHAR` 发给了窗口的框——框里没有能接字的控件，那条路从来读回 0，每一遍都白走一趟。现在发给输入区自己那个控件（`hands::text_area_hwnd`，UIA 找元素、不认 class 名；窗口没有单独的输入区才退回窗口框），并把「投到了哪里」写进说明。跑测机上第一次走通：`fill 路数=postMessage 读回链=before=0 → post=16`、第二遍 `before=16 → post=32`、`说明=字符已投递，正文读回核实`——真键与值模式一步没跑，这条不经过键盘队列、也不经过输入法，12:38 那 6 个字符的形状在这条路上不存在。`177 passed`（run `51230766105`）。
> 11:52 这一轮有代码改动（见补记之五十八）：posted 字符只能落在光标处、删不掉旧字，而工具那条路 `clear` 缺省为清空——页面里已有字时它把新行接在旧行后面，`landed_chars` 只数增长量，16 接 16 正好等于这句话，于是读成「整句落地」。现在这条路先问 `may_append`：说了清空而页面里已经有字就不投（读回链多一截 `post=跳过(正文里已有字)`），交给会整篇重写的值模式、窗口消息或真键。自检第二遍本来就是 `clear: false`，所以跑测机读数照旧 `before=16 → post=32`——那遍要的就是接上去。`178 passed`（run `51240548766`）。
> 12:56 这一轮有代码改动（见补记之五十九）：自检在第二遍（`clear: false`，接上去）之后加了第三遍 `clear: true`——页面 32 个字时让它说清空，正好把上一轮那道 `may_append` 守卫放到桌面上来答。跑测机读回 `before=32 → post=跳过(正文里已有字) → valueIn=32 → value=16`：投递被跳过，值模式整篇重写，最后正文 16 个字，不是 32。`178 passed`（run `51250948687`）。
> 13:52 这一轮有代码与工作流改动（见补记之六十）：自检收尾截图（done-shot）的触发从「再填一次」挪到第三遍 `第三遍(说清空)`——上一轮截图还落在第三遍之前的 32 字帧，这一轮让画面也落在收尾的 16 字上。跑测机新截图里记事本只剩一行「Tako 到 Windows 了」（16 字），与日志读回链 `value=16` 对上。
> 最后核对：2026-12-25 06:42 CST（`point` / `step` 取自跑测机，不是主人那台；`fill` 仍一半——这一轮只给 ontology_journal 的字段过滤补 Python 单测，未动任何产品代码与填字判据）：开工按 `b8532b40` 读 `178 passed`（run `51672421670`）；改后 check run `51680001069`（提交 `721e547c`）`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。改动只在 `tests/test_ontology_journal.py`（新文件）：为 `journal_fields`（RESERVED 七键与 `sources` 剔除；其余字段保留；`home` 非空字符串去空白收成单元素列表，空白串成空列表，缺省不加，非 str 原样保留；不回写原字典）补 8 条单测，行为与现有实现逐一对齐。本地 `test_ontology_journal.py` 8 OK；相邻 `test_ontology` / `test_entrust_revisions` / `test_ledger` / `test_records` 83 passed / 2 subtests 复跑全绿；纯函数基线 799 passed / 11 skipped / 82 subtests。`test_guards` 仍是缺 macOS `sandbox-exec` 与符号链接/权限位 Linux 差异，基线 6 failed 同数，未当回归修。`windows.yml` 的 Python 裁判与打包结论本轮仍未读到（仓库内无其产物、无 runs 接口），未核实。`VERSION` 没动；`ACCEPTANCE.md` 三档一字未改。
> 上一轮核对（2026-12-23 12:56 CST（`point` / `step` 取自跑测机，不是主人那台；`fill` 仍一半——这一轮只给自检加了第三遍，把上一轮那道守卫在跑测机上跑出读数）：开工按 `da69ddd` 读 `178 passed`（run `51241447092`）；改后 check run `51250172438`（apply 提交 `091735c`）`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`selfcheck-ask.txt` 换一行派发跑测机自检（读数写回 `34a469d`，`.ci/selfcheck.txt` 21,753 B）：第三遍 `第三遍(说清空) ok=true 路数=uia 读回链=before=32 → post=跳过(正文里已有字) → valueIn=32 → value=16 → 输入法=无(布局=0x0409，不是远东布局) 之后正文 16 个字`；前两遍照旧 `before=0 → post=16`、`before=16 → post=32`；`墨圈不挡手`、`读数已复制到剪贴板（910 字）`、`ring-shot: yes done-line: yes failure: none`。改的只有 `shell/src-tauri/src/selfcheck.rs`（patch `124`，1,774 B，按 commit 读回逐字节相同，落地后 67,234 B）。`VERSION` 没动；`ACCEPTANCE.md` 三档一字未改。）
> 上一轮核对（2026-12-23 11:52 CST（`point` / `step` 取自跑测机，不是主人那台；`fill` 仍一半——这一轮只让「说了清空」的那次填字不再把新行接在旧行后面）：开工按 `6a584d3` 读 `177 passed`（run `51232370509`）；改后 check run `51240548766`（apply 提交 `bbee94c`）`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`，新单测 `reach::tests::posted_characters_do_not_land_on_a_page_that_is_already_written ... ok`。`selfcheck-ask.txt` 换一行派发跑测机自检（读数写回 `718fd54`，`.ci/selfcheck.txt` 21,107 B）：`fill 路数=postMessage 读回链=before=0 → post=16`、`再填一次 ok=true 路数=postMessage … before=16 → post=32`（这一遍问的是 `clear: false`，接在后面本来就是它要的）、`墨圈不挡手`、`读数已复制到剪贴板（754 字）`、`ring-shot: yes done-line: yes failure: none`；这道守卫跑测机答不了——自检从不清主人已写的正文。改的只有 `shell/src-tauri/src/reach.rs`（patch `121`，2,876 B，按 commit 读回逐字节相同，落地后 69,512 B）。`VERSION` 没动；`ACCEPTANCE.md` 三档一字未改。）
> 上一轮核对（2026-12-23 10:52 CST（`point` / `step` 取自跑测机，不是主人那台；`fill` 仍一半——这一轮只是让「posted 字符」这条后台路真的到达输入区）：开工按 `875b036` 读 `176 passed`（run `51222920231`）；改后 check run `51230766105`（apply 提交 `7aef00c`）`177 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`，新单测 `reach::tests::a_posted_line_never_calls_itself_landed ... ok`。`selfcheck-ask.txt` 换一行派发跑测机自检（读数写回 `e4967c9`，`.ci/selfcheck.txt` 21,112 B）：`fill 路数=postMessage 读回链=before=0 → post=16 → 输入法=无(布局=0x0409，不是远东布局)`、`再填一次 ok=true 路数=postMessage … before=16 → post=32`、`墨圈不挡手 过了：…pid=Some(6096)，自己是 9756`、`读数已复制到剪贴板（757 字），粘给我就行`、`ring-shot: yes done-line: yes failure: none`。改的只有 `shell/src-tauri/src/reach.rs`（patch `118`，2,567 B，按 commit 读回逐字节相同，落地后 67,272 B）。`VERSION` 没动；`ACCEPTANCE.md` 三档一字未改。
> 上一轮核对（2026-12-23 09:52 CST（`point` / `step` 取自跑测机，不是主人那台；`fill` 仍一半——这一轮只是把读数交出这台机器的那一步做成一按键）：开工按 `26da895` 读 `174 passed`（run `51212290552`）；改后 check run `51221179914`（apply 提交 `ae46ae3`）`176 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`，两条新单测在断言表里（`selfcheck::tests::the_reading_handed_over_is_the_last_block_in_the_file ... ok`、`selfcheck::tests::a_copied_reading_says_paste_it_and_a_missed_one_says_where_it_is ... ok`）。`selfcheck-ask.txt` 换一行派发跑测机自检（读数写回 `579854f`）：`读数已复制到剪贴板（804 字），粘给我就行`、`墨圈不挡手 过了：…pid=Some(8804)，自己是 7144`、`fill 路数=uia … value=16`、`ring-shot: yes done-line: yes failure: none`。改的只有 `shell/src-tauri/src/selfcheck.rs`（patch `116`，6,610 B，按 commit 读回逐字节相同，落地后 65,846 B）。`VERSION` 没动；`ACCEPTANCE.md` 三档一字未改。
> 上一轮核对（2026-12-23 08:52 CST（`point` / `step` 取自跑测机，不是主人那台；`fill` 仍一半——这一轮只让气泡把「多出几个」说成一个数，不再对已经落进去的一行说「字没进去」）：开工按 `7cbbcac` 读 `173 passed`（run `51202198444`）；改后 check run `51211437442`（apply 提交 `abaed3f`）`174 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`，新单测 `a_fill_that_landed_with_other_words_says_the_line_is_in_there ... ok`，老的 `a_line_that_landed_off_by_a_few_characters_says_how_many ... ok` 补了两条 `extra` 断言后仍绿。改的只有 `reach.rs` 与 `selfcheck.rs`（patch `114`，4,325 B，按 commit 读回逐字节相同，落地后 `reach.rs` 66,014 B、`selfcheck.rs` 60,154 B）。`VERSION` 没动；`ACCEPTANCE.md` 一个字没动（三档不变：这一次改的正是那半句里描述的那件事，判词不必动）。
> 上一轮核对（2026-12-23 07:52 CST（`point` / `step` 取自跑测机，不是主人那台；`fill` 仍一半——这一轮只让「没落定」的那一次自己留一行）：开工按 `33964065` 读 `171 passed`（run `51193760144`）；改后 check run `51201498857`（apply 提交 `9afaa42`）`173 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`，两条新单测在断言表里（`a_fill_that_settled_leaves_nothing_in_the_log ... ok`、`an_unsettled_fill_leaves_its_route_and_its_chain_in_the_log ... ok`）；`fill` 的读数此后不再只来自自检。改的只有 `reach.rs` 与 `selfcheck.rs`（patch `112`，3,930 B，按 commit 读回逐字节相同，落地后 `reach.rs` 64,743 B、`selfcheck.rs` 58,352 B）。`VERSION` 没动；`ACCEPTANCE.md` 只在 `fill` 那行补了这一句，三档一字未改。
> 上一轮核对（2026-12-23 06:57 CST（`point` / `step` 取自跑测机，不是主人那台；`fill` 仍一半——这一轮只问「墨圈挡不挡手」）：开工按 `534f575` 读 `170 passed`（run `51177843202`）；改后 check run `51191893508`（apply 提交 `2aa7529`）`171 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`，新单测 `selfcheck::tests::a_ring_that_keeps_the_point_to_itself_is_not_click_through ... ok`；`selfcheck-ask.txt` 换一行派发跑测机自检 run `51192657002`（读数写回 `f02a573`，`.ci/selfcheck.txt` 20,666 B）：圈 `764x449 @ (158, 201) visible=true`、`墨圈不挡手 过了：…圈心 (540, 425) 落在 pid=Some(10148)，自己是 4220`、两遍 `fill` 的读回链末尾仍是 `输入法=无(布局=0x0409，不是远东布局)`、`ring-shot: yes done-line: yes failure: none`。`VERSION` 没动；`ACCEPTANCE.md` 只在 `point` 那行补了这句读数，三档一字未改。
> 上一轮核对（2026-12-23 05:52 CST（`point` / `step` 取自跑测机，不是主人那台；`fill` 仍一半——这一轮只改它停手时气泡怎么说）：开工按 `b5f5f2e` 读 `169 passed`（run `51166945888`）；改后 check run `51176864557`（apply 提交 `02f5d84`）`170 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`，新单测 `selfcheck::tests::a_fill_stopped_at_the_input_method_says_which_switch_to_flip ... ok`。`VERSION` 没动，`ACCEPTANCE.md` 三档一字未改。
> 上一轮核对（2026-12-23 04:52 CST（`point` / `step` 取自跑测机，不是主人那台；`fill` 仍一半——这一轮只是让它那句「无」说清是哪一种无）：开工按 `436f4e2` 读 `168 passed`（run `51154943284`）；改后 check run `51164786557`（apply 提交 `16039617`）`169 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`，新单测 `reach::tests::a_flat_no_says_which_desk_it_was ... ok`；`selfcheck-ask.txt` 换一行派发跑测机自检 run `51165299542`（读数写回 `a0b1b26`）：两条 `fill` 的读回链末尾都是 `输入法=无(布局=0x0409，不是远东布局)`，`ring-shot: yes done-line: yes failure: none`。`VERSION` 没动，`ACCEPTANCE.md` 三档一字未改。
> 上一轮核对（2026-12-23 03:50 CST（`point` / `step` 取自跑测机，不是主人那台；`fill` 仍一半——这一轮只是让那行读数留得下来）：开工按 `28385dc` 读 `165 passed`（run `51141906584`）；改后 check run `51152595778`（apply 提交 `6f6befb`）`168 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`，三条新单测在断言表里；`selfcheck-ask.txt` 换一行派发跑测机自检 run `51153198670`（读数写回 `b04c57b`）：日志第一行是 `=== 2026-12-22 19:49:24 ===`、气泡 102 字、末尾是「读数写在 %LOCALAPPDATA%\Tako\selfcheck.log」、`ring-shot: yes done-line: yes failure: none`；那次提交的 check run `51153150865` 同样 `168 passed`。`VERSION` 没动，`ACCEPTANCE.md` 三档一字未改。
> 上一轮核对（2026-12-23 02:57 CST（`point` / `step` 取自跑测机，不是主人那台；`fill` 仍一半——这一轮只是让自检跑完把自己开的记事本收走）：开工按 `fd95ffcb` 读 `163 passed`（run `51127316885`）；改后 check run `51140261691`（apply 提交 `f90413e`）`165 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`，两条新单测在断言表里（`a_notepad_this_check_did_not_open_is_left_alone ... ok`、`the_notepad_this_check_started_is_stopped_and_waited_for ... ok`）；`selfcheck.yml` 直写提交 `f37b2c61`，跑测机自检 run `51141013729`（读数写回 `b482c45`）：`done line at 12.4 s — shooting`、`记事本 自己开的那个已关（exit code: 1）`、`墨圈已收 900 ms（从请求算 905 ms）`、`ring-shot: yes done-line: yes failure: none`，新的 `.ci/selfcheck.png` 里仍是那两遍 32 个字。`VERSION` 没动，`ACCEPTANCE.md` 三档一字未改。
> 上一轮核对（2026-12-23 01:46 CST（`point` / `step` 取自跑测机，不是主人那台；`fill` 仍一半——这一轮只是不让它往中文档输入法里按真键）：开工按 `7d7e963` 读 `161 passed`（run `51115198098`）；改后 check run `51126294933`（apply 提交 `e3712f36`）`163 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`，新增两条单测在断言表里（`only_a_composing_input_method_stops_the_keys ... ok`、`a_fill_that_stopped_at_the_input_method_is_not_a_fill ... ok`）。`VERSION` 没动，`ACCEPTANCE.md` 三档一字未改。
> 上一轮核对（2026-12-23 00:51 CST（`point` / `step` 取自跑测机，不是主人那台；`fill` 仍一半——这一轮让填字能说出「输入法在干什么」）：开工按 `da04977` 读 `159 passed`；改后 check run `51113355686`（apply 提交 `16e0a0e`）`161 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`；跑测机自检 run `51114143783`（提交 `3f5fc9e`）读回链末尾多了 `输入法=无`，气泡仍是「手过得去」。`VERSION` 没动，`ACCEPTANCE.md` 三档一字未改。
> 上一轮核对（2026-12-22 23:52 CST（`point` / `step` 取自跑测机，不是主人那台；`fill` 仍一半——这一轮只是让它的答案不再谎报）：开工按 `64485d11` 读 `157 passed`；改后 check run `51101215728`（apply 提交 `4b5eb899`）`159 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`，新增的两条单测在断言表里（`a_document_that_grew_more_than_the_line_is_not_a_fill ... ok`）。`VERSION` 没动，`ACCEPTANCE.md` 三档一字未改。
> 上一轮核对（2026-12-22 22:44 CST（`point` / `step` 取自跑测机，不是主人那台；`fill` 仍一半）：自检 run `51084903553`、check run `51084802439`、`157 passed / 0 failed`；`ACCEPTANCE.md` 三行与 `ROADMAP.md` 第 6、7 条已同步，`VERSION` 没动。
> 上一轮核对（2026-12-22 21:05 CST（不碰主人的桌面；跑测机自跑 `--self-check`，见补记之四十三）：第二遍 `fill` 的答案终于进了日志——同一句话填第二遍时 `fill` 换了一条路（`sendInput` 真的按键，不是第一遍的 `uia`），而它在第 4 个字上停手，理由是「主人接手了」，可跑测机上没有人：这是 `reach.rs` 里「最后输入」把自家按键当成主人之手的误报。0.4.x ①「填得进」的凭证不变（第一遍 `uia` 16 字逐位对上），②墨圈 `visible=true`、在屏 900 ms。CI run `51062141431`（`155 passed`）、`51062141739`（selfcheck，Success）；`selfcheck.yml` 13,434 B。
> 上一轮核对（2026-12-22 20:38 CST（不碰主人的桌面；跑测机自己建壳、自己跑 `--self-check`，见补记之四十二）：`fill` 在跑测机上真的把 16 个字写进了记事本并读回核对，`point` 的墨圈 `visible=true` 且有截屏——0.4.x ①②在 CI 这台上都过了；主人那台 12:38 的 22 字仍差一次复现。CI run `51057986126`（`155 passed`）、`51057986270`（selfcheck，Success）；`hands.rs` `885381BC…`、`selfcheck.yml` `b44cbd56…`。
> 上一轮核对（2026-12-22 20:08 CST；不碰主人的桌面；把 `--self-check` 搬到 CI 跑测机上跑，见补记之四十一）：墨圈在真 Windows 桌面上 `visible=true` 且截屏已入库，`point` 的代码侧与 `tauri.conf.json` 早满足；`fill` 的读回在这台跑测机上不可用，`click` 落在记事本正文上过了，字是否真进去只有主人那台读得回来。CI run `51051978592`（selfcheck，Success）、`51026923131`（check，`155 passed`）；`selfcheck.yml` `c178fa2b…`。
> 上一轮核对（2026-12-22 17:52 CST；不碰主人的桌面，只在跑测机和 CI 上过单测，见补记之四十）：`fill` 的第三条路 `WM_SETTEXT` 已经接上，值模式抛 `Unsupported Pattern.` 之后能落到它；真写进去没有仍是真机那一次说了算，`dirty` 只为让那一刻少一个变量。CI run `51026316218`、`155 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`；apply 提交 `98ac05a`、`reach.rs` `4E8332B1…`、`hands.rs` `9CCD349A…`。
> 上一轮核对（16:40 CST，不碰主人的桌面，只在跑测机上量了窗口消息，见补记之三十九）：`WM_SETTEXT` 往经典记事本的 `Edit` 里写，逐字相同、窗口在后台也照写，代价是整段替换且不把文档标脏；`ValuePattern` 那条仍不可用（补记之三十八）。CI 本轮开工按 `de5d7c05` 读：`154 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`（run `51002920691`）。
> 上一轮核对（15:39 CST，不碰主人的桌面，只在跑测机上量了一次值模式，见补记之三十八）：`ValuePattern` 在经典记事本（`Pane` + class `Edit`）上不被支持，`reach.rs::set_value` 在那类窗口上必然落到下一路；若主人那台记事本的正文也是同一个 class，12:38 多出的 6 个字就只可能来自 `post_text` 或上一轮残留，而这一点仍要真机那行 `读回链` 定案。CI 本轮开工按 `c1ab00e` 读：`154 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`（run `50993711922`）。
> 上一轮核对（14:46 CST，不碰真机，只补 `fill` 的读回，见补记之三十七）：`fill` 的答案多了 `readBack`，形如 `before=0 → post=16 → valueIn=6 → keysIn=6 → keys=22`，按三条路实际跑的顺序接起来，只记字数；`selfcheck` 的 stderr 多一行 `fill 路数=… 读回链=…`。CI run `50992953071`、**154 passed**（150 + 4）、`TEST_EXIT=0 / EXIT=0`；apply 提交 `d432d43`，`reach.rs` `9EAC8496…`、`selfcheck.rs` `B3198D3A…`。真机上最后一次跑仍是 12:38 那次，6 个字来源未查明。
> 上一轮核对（12:38 CST，真机第一次跑在主人自己的桌面上，见补记之三十六）：墨圈 `893x923 @ (779,189) visible=true`、上屏 96 ms、在屏 900 ms（从请求算 924 ms）；记事本 `hwnd=1641016` 里「圈画了、点中了」，但 UIA 读回 22 个字，比 `LINE` 多出 `wa'j'a` 六个字符，来源未查明；气泡 `480x138 @ (2080,889)`、上屏 98 ms、63 字、停 6145 ms、在屏 6074 ms；章鱼 `270x270 @ (2272,1035)`、屏 `2560x1440`、缝 8 px、中心偏 -87 px。按 `ACCEPTANCE` 口径：0.4.x 第 2 条（墨圈）拿到了「能用」的证据；第 1 条（点得中、填得进）还差那 6 个字。当轮 CI `50966234632`、150 passed、`TEST_EXIT=0 / EXIT=0`。
> 上一轮核对（02:55 CST，`say.html` 口径）：2026-12-22 02:55 CST（逐字浮现的「字一个个出来」这一轮由页面自己报数：`say.html` 每写一个字就调一次 `say_progress { shown, ms }`（`ms` 取 `performance.now() - began`），`say.rs` 的 `Drawn` 只认当前 serial 的报告，记下第 1 / 第 2 / 最后一个字的时刻与通报次数；`--self-check` 真机读到 `气泡页面自己报 49 次：第 1 字 @ 0 ms，第 2 字 @ 69 ms，第 49 字 @ 3697 ms；壳算写 3415 ms`。49 次通报说明字是真的一字一字出来的（一次跳到头只会有 1 次、`second_ms` 为 `None`）；但同一行数也量出新问题：实测约 77 ms 一个字，比两边写着的 55 ms 慢。本机与 CI 都是 `137 passed`（run `50873845542`）。见补记之二十六）。
> 0.4.x 的验收也搬回来了：托盘「试一下手」（`selfcheck.rs`）不经模型，自己找记事本、圈正文、点一下、填一行，再在气泡里报哪一步过、哪一步没过。
> 真机两遍（2026-12-21 22:05 CST）：两遍都是 16 个字、都走到「手过得去」——第一遍在现开的空白文件上填进去，第二遍认出上一轮自己留下的那 16 个字、清掉再填。补记之十九那个挡路的 `d` 没再出现；那一晚它的现场是「记事本标题带 `*`、填之前正文读到 1 个字符 13（CR）」的脏标签页，这一轮从 0 字节的干净文件起跑，见补记之二十一。

## 一句话

版本 **0.4.0**，手长出来了：`click` / `fill` 进了 main（`reach.rs`），先 `PostMessage`（目标不必在前台、不动真指针），不行才 `SendInput`，主人一动就让位。**对 checkout 的编译与测试已经全绿：129 passed / 0 failed（run `50805309573`，`TEST_EXIT=0 / EXIT=0`）**；真机也过了：12-21 12:47 在空白记事本上「圈画了、点中了、16 个字填进去了」，正文用 UIA 读回核过，磁盘文件仍是 0 字节——按 ACCEPTANCE 的口径这就叫「能用」，不是「一半」。0.5 的两条已落地：`say` 窗口与气泡定位（`say.rs::place`）、逐字浮现与停留时长（`say.html` + `say.rs::hold_ms_for`），以及新手提示只出现一次（`hints.rs` + `hints.json`）。0.5.x 第一条也开了头：场景里的颜色都收进 `goo-1-core.js` 的 `PALETTE`，`window.tako.palette()` 换一个 token，下一帧就换色；Rust 侧也补上了命令（`palette_set`）和落盘（`palette.json`），换过的颜色重启回来还在；`axes` 与第一件配饰（头顶蝴蝶结）也进了页面，`window.tako.dress()` 换得动，不戴时一帧不差，换过的配饰也存得下来（`dress_set` + `dress.json`），重启回来还戴着。0.5.x 第 4 条三个懒散动作全了：指针两分钟没碰，它自己睡着，碰一下就醒；闲着四十秒，它从右腰偷偷伸出一只手再收回（`nap.rs` 的 `stir()` + `goo-2-body.js::drawStretchArm`）；闲着九十秒，它从脚边喷一小摊墨、停一会儿再吸回去（`squirt()` + `drawInkSpill`）。语音、记录器 loop 仍是空的。0.4.x 第 2 条也推进了一段：`point` 的墨圈不再由 `hands.rs` 里那段 GDI 代码直接在服务大脑的线程上画（那条路上还要 `sleep` 900 ms），改名搬进自己的窗（`ink.rs` + `assets/ink.html`：无边框、透明、置顶、不进任务栏、click-through），自检日志里从这一轮起能看到它自己报的 `visible` 与窗口**实际**落点/尺寸（`ink::last_shown()`，读的是 `is_visible` / `outer_position` / `inner_size`，不是算出来的期望值），但**肉眼那一眼还没截过屏**——12-21 补上了：圈在真机上屏、约 900 ms 自己收（补记之十六）。（归位那一轮把窗口的归属定清楚了：`serial` 决定谁能撤，截止时间决定还该不该画；这一轮把「多久」也挪回窗口自己身上：900 ms 从圈真的上屏那一刻起算，不是从 `show` 返回那一刻起算。）

## 版本

| 项 | 值 | 说明 |
|---|---|---|
| `VERSION` | **0.4.0** | 12-19 bump，对应的就是 `reach.rs`（`b37a438`） |
| `CHANGELOG.md` | 最后一条 **0.4.0 / 2026-12-22（未发布，先记）** | 12-22 已补上 0.4.0 的条目（补记之二十八，`patch/59`）；43,687 B，仍超过单文件写入上限，下次改仍走 `patch/` 通道 |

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

Python sidecar 与网关在 12-17 之前已通（面板回复截图在 `pkg-r19`）。这一轮动了大脑侧 `Sources/brain/provider.py`：缺 curl 与网络错误分流（见补记之六十一）。

## 还差什么才算「能用」

按 [`ACCEPTANCE.md`](./ACCEPTANCE.md) 的三档，现在「手」全部停在**一半**：

- `click` / `fill`：**真机过了**（12-21 12:47，托盘「试一下手」在空白记事本上跑通三步；正文读到 16 个字「Tako 到 Windows 了」，磁盘文件仍 0 字节，它没代按保存）。托盘那一格不经模型，跑完气泡会说哪一步过、哪一步没过
- `point`：圈画得出来（`ink.rs` + `assets/ink.html` 的独立透明窗），也在真机上见过两次（补记之十六、二十一：`893x923 @ (779, 189)`，900 ms 自己收）
- 章鱼「会说话」：`say` 窗、气泡定位（`say.rs::place`）、逐字浮现与停留时长（`say.html` + `say.rs::hold_ms_for`）、新手提示只出现一次（`hints.rs`）都有了；气泡在真机上自己报上屏（补记之二十二）也报得出它贴在哪（补记之二十三：章鱼 `270x270 @ (2272, 1035)`，缝 8 px 正好，中心偏 -87 px 是屏右缘夹出来的），写速有一处出处（补记之二十五）、逐字推进由页面自己报数（补记之二十六：49 次、第 49 字 @ 3697 ms，实测约 77 ms 一个字），但那一刻的画面仍没截过；那句「第一次见面」这一轮能在日志里看见「说了」还是「不吭声」了（补记之二十四），气泡画出来没有，仍只有代码路径可作证
- 章鱼「懒散」：三件都接上了，也都只在假时钟和假画布里走过，真机上一件都还没亲眼见过——睡相画得出来（`STATES.sleeping` + `drawSleepZ`），`nap.rs` 量着「指针多久没碰过身体」，两分钟就睡、一碰就醒；闲着四十秒从右腰伸一只手、1.5 秒收回（`stir()` + `drawStretchArm`）；闲着九十秒从脚边喷一小摊墨、2.6 秒吸回去（`squirt()` + `drawInkSpill`）
- 章鱼「装扮」：六个颜色 token 已全部走 `PALETTE`，`window.tako.palette()` 换得动（本机 789 次绘制赋值对照证明默认配色一字未变），`palette_set` 命令 + `palette.json` 落盘，换过的颜色重启还在（stub 的 `AppHandle` + 真临时目录验过）；`axes` 与第一件配饰（头顶蝴蝶结）也进了页面，`window.tako.dress()` 换得动，不戴时 1,332 帧逐字节不变；但面板里既没有选颜色的地方也没有选配饰的地方，配饰同样落盘（`dress_set` + `dress.json`，重启还戴着）——离「用户能换装」还差一个界面

## 下一步

- 逐字浮现的节奏对不上：这一轮页面自己报数了（补记之二十六：49 次、第 1 字 @ 0 ms、第 2 字 @ 69 ms、第 49 字 @ 3697 ms），「字一个个出来」不再只靠嘴说；但同一行数字也说出别的事——实测约 77 ms 一个字，比页面与壳都写着的 55 ms 慢四成，整句 3697 ms 对壳算的 3415 ms。慢在哪**未核实**（候选：`setTimeout` 每次从回调里重排、`eval` 排在 `window.show()` 之前让页面先在隐藏窗口里跑了一段）。下一步二选一：把逐字改成按 `performance.now()` 对齐的时间表排，或者承认 77 ms 是真速、把常数改成量到的值——先量清楚再改数；横向那 87 px 在那之后。

- 横向那 87 px 要不要收：这一轮量出气泡在章鱼上方 8 px 一毫不差，但章鱼停在屏右缘（`x=2272`，右边缘 2542，离屏边 18 px）时，480 宽的气泡按中心算会越界 87 px，于是 `place` 把它夹到 2080，气泡左侧盖住章鱼一大半。下一步要么让章鱼靠边时气泡改从左侧伸出去（像 Freefall 那样贴着身体走），要么给气泡一个更窄的靠边形态；先在图上比一比再动代码。

- `point` 墨圈的第二眼：0.4.x 第 ① 条（`click` / `fill`）已在真机上过了，第 ② 条的「看得见」这一轮也看见了——`ink::last_shown()` 报 893x923 @ (779, 189)，窗口的实际矩形跟它逐像素相等，外部采样看见它 775–975 ms 后自己收（截图在补记之十六）。卡住的是**同一台机器上的第二遍**：上一轮自检把「Tako 到 Windows 了」填进记事本后从不保存、也不关窗，Win11 记事本重启时把那个脏标签原样恢复，下一次自检读到「已经有 16 个字，那是你自己的东西」就停在第 3 步之前。下一步让自检认得这句话是自己的：读到的正文正好等于 `LINE` 就先清掉那一格再来一遍，别把上一轮的残局当成主人写的字。——**这一轮做掉了**（见补记之十八）：正文正好等于 `LINE` 就认作自己的残局，`clear: true` 清掉那一格再填一遍。还差真机连跑两遍，第二遍也要走到「手过得去」。

- 墨圈被屏幕截掉一截：记事本 899x1080 高过屏 960，圈跟着到 1112。这一轮修掉了（见补记之十七：元素先按屏裁，圈再整体挪进工作区），还差真机复跑一次确认四条边都在屏里。此前它只能报「调用排队了」；从这一轮起会自己报一次真身——`ink::last_shown()` 记下窗口 `visible` 与**实际**落点/尺寸（`outer_position` / `inner_size` 读回），自检在 `show` 之后停 120 ms 打一行 `Tako self-check: 墨圈 <w>x<h> @ (<x>, <y>) visible=<true|false>`。这一轮补上后半句：收窗那一下也会自己报——`hide()` 之后读回 `is_visible`，并记下从 `show` 到 `hide` 的真实毫秒，自检在判词之前再打一行 `Tako self-check: 墨圈已收 visible=<true|false> 停了 <n> ms`。「看得见」和「自己消失」各有一行自报。这一轮又收掉一个会让那一眼看起来「坏了」的缺口：窗口原来只认「有人要画」，谁都能撤、谁都能再扶起来——第二次 `point` 落在第一次的 900 ms 里，第一个定时器会把刚画出来的圈提前撤掉；页面若在停留期之后才加载完，`repaint` 会把圈重新扶上屏，而那时已经没有定时器管它了（一直挂着）。现在 `Marks { serial, until }`：`begin` 给新圈发序号并记截止时间，`hide` 只撤最新的那一个，`repaint` 只在截止时间之前才画，撤完把截止时间清掉。这一轮补的是同一个缺口的另一半：那 900 ms 原先从 `show` 返回那一刻开始数，而 `paint` 是排到 UI 线程去的队列——主线程正忙着跑这次自检时，圈可能只露了几百毫秒，日志却照样写「900」。现在 `Shot` 带着自己的 `serial` 和上屏时刻，`hide` 线程先等这一道画真的落地（最多等到 `HOLD_MS + 400 ms`），再只睡剩下的那一段；`Gone` 另记一个 `held_ms`，是拿窗口自己的时刻减出来的「真挂了多少」。自检两行因此变成 `墨圈 <w>x<h> @ (<x>, <y>) visible=<…> 上屏 <n> ms 前` 与 `墨圈已收 visible=<…> 在屏上挂了 <n> ms（从请求算 <m> ms）`。下一步：真机上跑一次，对着这两行 + 一张截图确认，不用录像计时。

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

## 12-21 补记之十六：真机上圈上屏、也收了

- 前提变了：这一轮的环境列表里 VIBEBOOK（Windows 真机）回来了，前几轮只有云主机——所以「肉眼那一眼」第一次有地方落。
- 先确认包是新的：`tako-win-preview` 的 `Tako-win-x64.zip` 已是 15,330,309 B / `updatedAt 07:45:36Z`，晚于 `eb0360f6`（07:41:49Z）；包内 `tako-shell.exe` 9,620,480 B / 07:44:56Z。`patch/30`、`32`、`34`、`36` 都在这个包里。
- 第一遍没跑通，是我自己搅的：一边跑自检一边每 40 ms 枚举窗口、抓整屏，记事本冷启动被拖到 4 s，而 `LAUNCH_WAIT_MS` 正是 4000，于是 `target()` 在死线那一刻还没看见可打字的正文，`fallback()` 那一下也扑空，打出「手这次没出去：没找到记事本，自己开一个也没等它出来」。单量一次冷启动：窗口 724 ms、正文可打字 1042 ms——4 s 不是不够，是被观测搅慢了。
- 第二遍只读窗口、不抓屏，直到大窗出现才拍：`记事本 hwnd=921360 app=Notepad title="*tako-selfcheck.txt - Notepad" 899x1080`；`墨圈 893x923 @ (779, 189) visible=true 上屏 94 ms 前`；大窗 t=7.92 s 出现、t=8.81 s 消失，100 ms 采样网格下在屏 775 ms；第三遍 t=8.16 s 出现、t=9.12 s 消失，在屏 847 ms（两次的真值都落在采样间隔之内，与 900 ms 不矛盾）。第三遍在同一刻抓了局部与整屏两张，圈是深色圆角描边、正好压在正文框上。
- 像素对得上，是对着截图量的：整屏 1707x960，两条竖线在 x=780 与 x=1670、上边在 y=190，与应用报的 `893x923 @ (779, 189)` 逐像素吻合（宽 890，差的 2–3 px 是描边与圆角）；屏就是 1707x960、100% 缩放，中间没有换算这一层。
- 圈的下边落到屏幕外：自检把记事本摆成 899x1080，比屏高 960 还高，圈 923 高、从 y=189 起，到 1112——整屏截图上两条竖线走到 y=959 就被屏幕截断。「看得见」这一条不受影响，但「圈整个框住正文」在这个窗口尺寸上做不到。
- 第二行日志这一遍没出现，不是没发生：`墨圈已收 …` 是 `selfcheck.rs` 在填字之后打的，而这一遍停在第 3 步之前（记事本里已有 16 个字），所以只留下第一行；收窗本身发生了，t=8.81 s 大窗消失。
- 要修的下一处不是墨圈，是自检自己留下的残局：填进去的字从不保存、记事本也不关，Win11 记事本把脏标签恢复到下一次启动，同一台机器上第二遍必然停在第 3 步。改法写在「下一步」第一条。

## 12-21 补记之十七：圈按工作区夹紧

- 起因是补记之十六量出来的那一截：记事本 899x1080 高过屏 960，圈 923 高从 y=189 起，到 1112，整屏截图里两条竖线走到 y=959 就被屏幕截断。
- 先说清一件事：元素比屏高的时候，「一个圈把元素整个框住、四条边又都在屏里」不存在——960 px 高的屏里没有这样一个矩形。选的是标出**看得见的那一半**：元素先按屏裁掉出界的部分，圈再围着裁完的矩形画。左、上两边的描边仍压在正文框上，下边落在屏幕底边上。
- 光裁元素不够：圈的窗口比元素每边大 `PAD`（6 px），元素正好贴在屏边时轮廓仍会溢出 6 px。所以第二步是把圈整体挪进工作区——只挪位置，不改尺寸，也不改圆角。
- 落在 `ink.rs` 的四个纯函数上：`seen`（元素 ∩ 工作区，裁没了就是 `None`，此时宁可不画，也不在屏边画一个指着别处的圈）、`fitted`（把圈挪进工作区）、`in_room`（两者串起来）、`placed`（问显示器：`monitor_from_point(元素中心)` 拿那块屏的 `Monitor::work_area()`；问不到就退回原来的 `ring_for`，跟此前每一次 `point` 一模一样）。
- 算这一步的地方挪到了 `paint`：它在主线程，问显示器不用等；`show` 在服务大脑那条线程上，在那里问就会卡在正好最忙的 UI 线程上。为此 `LAST` 从存 `Ring` 改成存元素的屏幕矩形，`repaint` 用同一个元素、同一块屏重算一次，得到同一个圈。
- 四条测试钉的是判断，不碰窗口：放得下的圈一个像素都不动（含副屏原点在 1920 的那一组）；899x1080 @ (780, 195) 在 1707x960 上裁成 899x765，圈 y=183、下边正好 960、高度小于 1080；全在屏外与只剩两像素残条都判 `None`；边界是工作区 912 而不是整屏 960（taskbar 底下不放圈）。
- 补丁 9,248 B（`patch/40-ink-ring-in-work-area.patch`，sha256 `afb19464…`）：`b3c62318`（推，读回字节相同）→ `dc1d12ae`（apply，补丁在 main 上 404）→ CI run `50772310382`，**125 passed / 0 failed / `TEST_EXIT=0` / `EXIT=0`**（121 + 4 条新测试）。线上 `ink.rs` 28,019 B / sha256 `cb206e58…`，与本地应用后逐位相同。
- 还没做：真机复跑一次（四条边都在屏里的那一眼），以及「自检认得出上一轮自己填的那 16 个字」——后者仍在「下一步」第一条。

## 12-21 补记之十八：自检认得出自己留下的那一行

- 起因是补记之十六、之十七那两遍：同一台机器上，第二遍必然停在第 3 步之前。上一轮把「Tako 到 Windows 了」填进记事本后从不保存、也不关窗，Win11 记事本重启时把那个脏标签原样恢复，下一次自检读到「已经有 16 个字，那是你自己的东西」，于是圈画了、点中了，字不填。三遍复现一致，不是偶发。
- 判据只有一条：读到的正文 `trim()` 之后正好等于 `LINE`，才算自己的残局（`selfcheck.rs::ours`）。前后夹着别的字、或者有两份，都算「不是我们的」——在一次近似匹配上清空文档，会真的把主人的字弄丢，宁可挡住也不猜。
- 认得出来之后做两件事：挑窗口时它跟空白窗口同级（`holds_words` 对它是 false，`rank` 归 0），所以 `target()` 敢选它；填之前 `clear_first` 说是自己的，`fill` 就带 `clear: true`——清掉那一格再写一遍，正文最后还是 `LINE`，不会一跑长一行。日志多一行「记事本里是上一轮自己留下的那行，清掉再来一遍」。
- 「清空」只用在这一个分支上：主人自己的字仍然一步都不往里写（`not_ours` 那条早退没动），所以没有一处会去清主人的文件。
- 三条测试：`ours` 认全等、认尾随换行，不认前后夹着别的字、也不认两份；自己的残局在挑窗口时算空白（`pick` 选它、`rank` 是 0）；`clear_first` 只在正好是自己的那行时为真，空文档、主人的字、读不到的窗口都为假。
- 补丁 6,852 B（`patch/42-selfcheck-own-leftover.patch`，sha256 `b9681da0…`）：`cad546cf`（推，读回字节相同）→ `d1ecde1d`（apply，补丁在 main 上 404）→ CI run `50782250812`，**128 passed / 0 failed / `TEST_EXIT=0` / `EXIT=0`**（125 + 3 条新测试）。线上 `selfcheck.rs` 29,113 B / sha256 `f526626c…`，与本地应用后逐位相同。
- 还没做：真机连跑两遍（第二遍也要走到「手过得去」），以及预览包是否已含这条改动——按上一轮的实测，补丁落地后 3–4 分钟包会更新。

## 12-21 补记之十九：真机两遍，第二遍被多出来的一个 `d` 挡住

- 「下一步」第一条里那句「还差真机连跑两遍」这一轮已经跑了，改口看这一节。
- 包下不到：当晚 release 资产在 VIBEBOOK 上只有约 1.7 KB/s，15 MB 的 zip 二十分钟才走 4 MB，还被 gh 自己重来一次清成 0。改成在真机上自己编：`codeload` 取 main 源码 5,045,205 B / 2.6 s；`shell/src-tauri` 先照 `shell.yml` 里那段 pwsh 用 `docs/assets/icon.png` 造出 `icons/icon.ico`（tauri-build 缺它直接报 `icons/icon.ico not found`），再 `cargo +stable-x86_64-pc-windows-msvc build --release`（本机 rustc 1.97.1、VS 2022 14.44），1 分 12 秒出 `tako-shell.exe`。编的是 main 的 `d9340166`，`selfcheck.rs` 与线上同一份 29,113 B。
- 第一遍（记事本里留着上一轮的 16 个字），日志按顺序：`记事本 hwnd=3411346 app=Notepad title="*tako-selfcheck.txt - Notepad" 899x1080`、`墨圈 893x923 @ (779, 189) visible=true 上屏 98 ms 前`、`记事本里是上一轮自己留下的那行，清掉再来一遍`、`墨圈已收 visible=false 在屏上挂了 900 ms（从请求算 922 ms）`、`手过得去：圈画了、点中了、16 个字填进去了`。补记之十八那条修法在真机上成立：认得出来、清得掉、判词回到「手过得去」。
- 第二遍（紧接着同一条命令）：`记事本 hwnd=12782424 …`、`墨圈 893x923 @ (779, 189) visible=true 上屏 96 ms 前`，然后 `手停在第 3 步之前：圈画了、点中了，但这个记事本里已经有 17 个字，那是你自己的东西`。
- 这 17 个字读回来了：`dTako 到 Windows 了`，字符码 `100,84,97,107,111,32,21040,32,87,105,110,100,111,119,115,32,20102` —— 正文前面多了一个 `d`，后面正是 `LINE` 的 16 个。所以第二遍挡它的不是补记之十八的判据，而是第一遍填完之后多出来的这一个字符；`ours` 只认全等，照章不填。
- 这个 `d` 从哪来，没查清（未核实）。同一小时还有一次干扰读数：我在外部用 UIA 把文档清空后立刻跑，记事本不在前台，自检照实报 `手卡在第 3 步：圈画了、点中了，字没进去（这一步后台做不了：要真键鼠，Notepad 不在前台）` —— 那条是测试姿势造成的，不算产品的账。
- 下一轮第一件事：把 `d` 抓现行。`set_value` 本来就前后各读一次正文（`before`/`after`），只是没打出来；在 `fill` 前后各打一行带字符码的正文，就能分清它是 UIA 那次写进去的，还是 `SendInput` 那 16 个字符之前多按了一个。
- 这一轮没改代码、没推补丁：只把「真机两遍」这一眼补上。临时目录、编出来的 `target/`、自检留下的记事本与 `%TEMP%\tako-selfcheck.txt` 都已清掉，机器上没有 tako 进程。

## 12-21 补记之二十：把正文按码点打出来，先让那个 `d` 自己露出马脚

- 从 0.4.x 第 ② 条接着走：真机两遍卡在一个看不见的字符上（17 个字的正文 = `d` + `LINE`），可自检的日志里从来没有正文的字符码，只能靠外部 UIA 事后去读——那一次读得出来，下一次不一定。
- 只改 `selfcheck.rs`，加了两样东西：`codepoints()`（一个字符一个数，空正文写「（空）」）与 `say_body()`（一行日志，读不到就直说这个窗口不给读），再在 `walk()` 里填之前 / 填之后各叫一次。那两处本来就各读一次正文，这一轮只是把读到的字节说出来。
- 位置选在这里，因为它能把三种可能分开：填之前就有 `d`（上一轮留在窗口里的，与 `ours` 无关）、填之后才多出来（`fill` 某条路写进去的）、两处都没有而下一遍却看到 17 个字（不在自检里，得往外找）。同一行还带着 `fill` 自己选的 `method` 与 `verified`，哪条路写进去的一眼对得上。
- 补丁 3,223 B（`patch/45-selfcheck-codepoints.patch`，sha256 `c57dfd8d…`）：`dab48db6`（推，读回 3,223 B、sha256 逐位相同）→ `43ccaa1d`（apply，`selfcheck.rs` 29,113 → 30,897 B，补丁在 main 上 404）→ CI run `50805309573`，**129 passed / 0 failed / `TEST_EXIT=0` / `EXIT=0`**。
- 自证：`rustfmt --check` 把改后的 `selfcheck.rs` 整个解析过（报的都是仓库里本来就有的换行风格，没有语法错）；`codepoints()` 与新测试单独用 `rustc --test` 跑，2 passed，打印出的 17 个字是 `100,84,97,107,111,32,21040,32,87,105,110,100,111,119,115,32,20102`，与真机上 UIA 读回的那串逐位相同；补丁在干净副本里 `git apply --check -v` 通过，apply 后的 sha256 与本地改完的文件一致。
- 这一轮没上真机（手上只有云主机，没有 Windows 桌面），那个 `d` 仍没查清（未核实）。下一轮在 VIBEBOOK 上连跑两遍，读「填之前 / 填之后」这两行就能定案。

## 12-21 补记之二十一：真机两遍都走完了，那个 `d` 没再出现

- 这一轮 VIBEBOOK 在线，第一件事就是把补记之二十装的眼睛看到底。`codeload` 取 main（head `1255bb88`）5,047,747 B，`selfcheck.rs` 30,897 B；照 `shell.yml` 造出 `icons/icon.ico`（25,779 B），`cargo +stable-x86_64-pc-windows-msvc build --release` 1 分 03 秒出 `tako-shell.exe`（9,556,480 B），`BUILD_EXIT=0`。先按字节确认新日志真编进去了：`填之前`、`填之后`、`这个窗口不给读` 在 exe 里各出现 1 次。
- 第一遍（现开的 0 字节文件）：`记事本 hwnd=71634424 app=Notepad title="tako-selfcheck.txt - Notepad" 899x1080`、`填之前正文 0 个字：（空）`、`墨圈 893x923 @ (779, 189) visible=true 上屏 81 ms 前`、`填之后正文 16 个字：84,97,107,111,32,21040,32,87,105,110,100,111,119,115,32,20102`、`墨圈已收 visible=false 在屏上挂了 900 ms（从请求算 939 ms）`、`手过得去：圈画了、点中了、16 个字填进去了`。
- 第二遍（只收 shell、留着那个记事本）：`填之前正文 16 个字：84,97,…`（与 `LINE` 逐位相同）、`记事本里是上一轮自己留下的那行，清掉再来一遍`、`填之后正文 16 个字：84,97,…`、`墨圈已收 visible=false 在屏上挂了 900 ms（从请求算 922 ms）`、`手过得去：圈画了、点中了、16 个字填进去了`。0.4.x 第 ② 条「真机连跑两遍」这一眼两遍都过了。
- 补记之十九那个 `d` 没有复现，来历仍按未查清记（未核实）。两次读数顺手给了它一个方向：那一晚的记事本标题带 `*`（有待存的改动），`填之前` 读到的是 **1 个字符 `13`（CR）**——脏标签页里本来就藏着一个看不见的字符；这一轮从 0 字节的干净文件起跑，`填之前` 是 0 个字。要定案得在「带 `*` 的脏标签页」上再跑一遍，那不是这一小时的事。
- 这一轮没改代码，只补这条文档：真机上跑的就是 main 上已经绿的 `selfcheck.rs`（30,897 B / sha256 `34062b74…`）。机器已清：`%TEMP%\tako-hb4` 整棵删掉（`Set-Location` 曾把手停在里面，`rmdir` 报 handle invalid，最后用 `[IO.Directory]::Delete` 删掉）、`%TEMP%\tako-selfcheck.txt` 删掉、tako 与记事本进程一个不留。
- 下一轮：在带 `*` 的脏标签页上把两遍再跑一次，看 `填之前` 那行是又冒出 1 个 `13`，还是会多一个 `100`（`d`）。有，就把那条路堵掉；没有，就把 `d` 记成一次脏状态的读数，转去 0.5.x 第 3 条最后那一截。

## 12-21 补记之二十二：气泡自己说它上了屏

- 0.4.x 的两条上一轮都验完了，这一轮转 0.5 的第 1 条：气泡。`say` 窗早就在，可没人知道它到底上没上过屏——和墨圈当初的缺口一模一样。现在 `say::show` 与 `ink::paint` 一个写法：`show` 之后读回 `is_visible` / `outer_position` / `outer_size`，存成 `Said { serial, hold_ms, at }`；定时器收窗之后再读一次 `is_visible`，存成 `Gone { serial, held_ms }`。自检把这两行打出来：`气泡 <w>x<h> @ (<x>, <y>) visible=<…> 上屏 <n> ms 前（要停 <m> ms）` 与 `气泡已收 visible=<…> 在屏上挂了 <n> ms（从请求算 <m> ms）`。
- 代码走 patch 通道：`patch/48-say-bubble-report.patch` 6,777 B / sha256 `03dea7a0…`，推 `1246614793` → apply `485aedd9` → `say.rs` 9,105 → 12,045 B（`c6393eaf…`）、`selfcheck.rs` 30,897 → 32,591 B（`27562f8c…`）。CI run **`50824576351`，129 passed / 0 failed / `TEST_EXIT=0` / `EXIT=0`**。
- 真机上跑了两遍（VIBEBOOK 本地 MSVC 自编 `tako-shell.exe` 9,629,696 B，`BUILD_EXIT=0`；先按字节确认 `气泡 ` / `气泡已收` / `气泡没自己收` / `气泡没说话` 各在 exe 里出现 1 次）：
  - 第一遍：记事本标题带 `*`（脏标签页又被 Win11 恢复），`填之前正文 16 个字：84,97,…`（= `LINE`）→ `记事本里是上一轮自己留下的那行，清掉再来一遍` → `墨圈 893x923 @ (779, 189) visible=true 上屏 95 ms 前` → `墨圈已收 visible=false 在屏上挂了 900 ms（从请求算 924 ms）` → `手过得去` → `气泡 480x138 @ (2080, 889) visible=true 上屏 103 ms 前（要停 5015 ms）` → `气泡已收 visible=false 在屏上挂了 5019 ms（从请求算 5015 ms）`。
  - 第二遍：同样 16 个字、同样 `893x923 @ (779, 189)`、同样 `手过得去`；`气泡 480x138 @ (2080, 889)` 上屏 97 ms 前、挂了 5019 ms。两遍逐位一样。
- 顺手把「2/3 之谜」结了：这台机器实际是 **2560x1440、150%（144 dpi）**，`[Screen]::AllScreens` 报的 1707x960 是逻辑坐标；Tauri 的 `outer_position()` / `outer_size()` 报物理像素。893/1.5 = 595，923/1.5 = 615，779/1.5 ≈ 519，189/1.5 = 126——正是补记之十六里「对不上」的那组数。气泡 480x138 也是 320x92 乘 1.5；`x = 2080` 加宽 480 正好等于 2560，即被 `place` 夹到屏的右缘；右缘之外还有一块 1400x1000 的副屏（原点 x=2560），它没被夹到那一块去。
- 还没验的：`place` 用的是 goo 的矩形，日志里没有 goo 那一行，所以「气泡贴在章鱼上方 8 px」仍然只是算式；逐字浮现与「第一次见面」也还没被眼睛看过。下一小步把 goo 的矩形也打一行，让两张卡对得上。
- 机器已清：`%TEMP%\tako-hb5`（源码、`main.zip`、`build.bat`、`build.log`、`run1|run2.txt`）与 `%TEMP%\tako-selfcheck.txt` 删掉；记事本（只按标题 `*tako-selfcheck*` 与空标题筛）与 `tako-shell` 进程一个不留。

## 12-21 补记之二十三：气泡贴在哪，第一次有数可查

- 上一轮的结尾留了一句「`place` 那个 GAP 8 谁也没量过」。这一轮把它变成可查的：`say::show` 在算位置时把当时读到的章鱼矩形与屏幕矩形一起存进 `Said`（`body: Option<Rect>`、`screen: Option<Rect>`），自检在气泡那行之后多打一行判词——`章鱼 <w>x<h> @ (<x>, <y>)；气泡在它上方，缝 <n> px 正好，中心偏 <n> px；屏 <w>x<h> @ (<x>, <y>)`，接不上时写「没接上：上方缝 … px、下方缝 … px（应为 8）」，连章鱼矩形都拿不到时写「气泡旁边没人」。
- 代码走 patch 通道：`patch/50-say-beside.patch` 4,340 B / sha256 `a58813c1…`，apply `da8d6dff` → `say.rs` 12,045 → 12,752 B（`79786024…`）、`selfcheck.rs` 32,591 → 33,969 B（`28622b7e…`）。CI run **`50836429802`，129 passed / 0 failed / `TEST_EXIT=0` / `EXIT=0`**。
- 中途折了一次，记在这里：第一次推的是手抄的补丁（2,263 B），抄到 `say.rs` 最后一个 hunk 就断了，两个 hunk 头的行数也写错。`git apply` 会照这个残缺补丁失败，读回比 size 才发现（4,340 ≠ 2,263）。补全那份重推 `bca209c7`，读回 `sha256` 与本地逐位相同（`a58813c1…`）才放过。下次照旧：补丁正文一律从本地文件抄，不凭记忆写。
- 真机两遍（VIBEBOOK 本地 MSVC 自编，`tako-shell.exe` 9,697,280 B，`BUILD_EXIT=0`，构建 3 分 30 秒）：
  - 第一遍：`记事本 hwnd=266946 title="*tako-selfcheck.txt - Notepad" 899x1080`（脏标签页又被恢复）→ `填之前正文 16 个字`（= `LINE`）→ `墨圈 893x923 @ (779, 189) visible=true 上屏 102 ms 前` → 清掉重来 → `手过得去` → `气泡 480x138 @ (2080, 889) visible=true 上屏 105 ms 前（要停 5015 ms）` → **`章鱼 270x270 @ (2272, 1035)；气泡在它上方，缝 8 px 正好，中心偏 -87 px；屏 2560x1440 @ (0, 0)`** → `气泡已收 visible=false 在屏上挂了 5019 ms（从请求算 5015 ms）`。
  - 第二遍：同样 `270x270 @ (2272, 1035)`、同样「缝 8 px 正好，中心偏 -87 px」，气泡上屏 99 ms 前、挂 5019 ms。两遍逐字一样。
- 这行数把三件事同时钉住了：① 章鱼窗物理 270 = 配置的 180 × 1.5，与上一轮解开的 150% 缩放对上；② 气泡底边 889 + 138 = 1027，章鱼顶边 1035，缝正好 8 px——`place` 的那句话不再是算式；③ 中心偏 -87 px 不是错位：章鱼中心 2272 + 135 = 2407，气泡理想左边 2167，但 2167 + 480 = 2647 越出 2560，`place` 按设计夹到 2080，于是中心左移 87。章鱼停在屏右缘 18 px 处，气泡右侧贴着屏边。
- 机器：`%TEMP%\tako-hb6` 里的源码与 `target` 已删空、`%TEMP%\tako-selfcheck.txt` 已删、记事本与 `tako-shell` 进程一个不留；只剩那个被占用的源目录根（内容已空，句柄释放后可删）。
- 下一轮：横向 87 px 这一处要不要改（气泡靠边时改从左侧伸出去，或给它一个更窄的靠边形态），先在图上比一比，再决定动不动 `place`。

## 12-22 补记之二十四：只说一次，第一次能看见

- 上一轮结尾写着「`say_once` 不写日志，第二次不吭声这件事从外面看不见」。这一轮把它变成可查的：`hints.rs` 里 `say_once` 的四种答案收成 `enum Once { Said, Already, NoBubble, NoStore }`，每种一句判词（`Once::line(id, at)`，带 id、带文件路径），`say_once` 把决定打进日志再返回；判定本身搬进 `take(app, at, id, text)`——「先看有没有气泡、再看有没有地方记、最后才写盘」这个次序收在一个函数里。新增单测 `each_answer_names_itself_the_hint_and_the_file`：四种答案都带 id；「说过」与「没吭声」不能读成一句；文件路径算答案的一部分。
- CI 红了一轮，红得对：`patch/53` 落进 main 后，run `50848453532` 的 `cargo test` 编译失败——`error[E0382]: borrow of moved value: said`、`borrow of moved value: already`。测试里我把两个 `String` 放进数组遍历，之后又拿来断言。**本地自证只做了 `rustfmt --check`（只证明能解析），它不是类型检查**；这条错误只有真编译测试才会露出来。`patch/54` 改成借 `&said` / `&already` 之后，本机先跑 `cargo test --release` 到 **130 passed / 0 failed / `TEST_EXIT=0`** 才推。
- 补丁：`patch/53-hint-once-log.patch` 4,107 B / sha256 `6982725975…`，apply `9fc26b94` → `hints.rs` 8,622 B（`7eaf144d…`）；`patch/54-hint-test-borrow.patch` 1,300 B / `04256cbd…`，apply `0079eef2` → `hints.rs` 8,737 B（`99364e89…`）。两个补丁在 main 上都已 404。CI：run **`50849603911`，130 passed / 0 failed / `TEST_EXIT=0` / `EXIT=0`（commit `0079eef2`）**。本机同版 `cargo test --release` 也是 130 passed。
- 读回又踩了同一个坑：`patch/53` 补推之后按 `main` 读回，拿到的还是旧那份 4,401 B（CDN），按 `90ad38b8` 读才是 4,107 B、逐位相同。**补丁读回一律按提交 sha**，`main` 只当参考。
- 另外记一条读 CI 的口径：`patch/*.patch` 那次运行的 `Crate check` 会是红的，原因不在代码——工作流自己在提交那一步报 `error: cannot rebase: You have unstaged changes`（补丁刚被 `git rm` 掉，工作区不干净）。**看绿红只看 apply 提交那次运行的 `.ci/last-check.txt`**。
- 真机两遍（VIBEBOOK 本机 MSVC 自编，`BUILD_EXIT=0`，重启后增量 45 s，`tako-shell.exe` 9,636,864 B）：
  - 第一遍（先把 `%APPDATA%\top.techisle.tako\hints.json` 删掉）：`提示 hello 说了，记进 C:\Users\cubeyu\AppData\Roaming\top.techisle.tako\hints.json，往后不再说`；跑完记录文件 14 B / `["hello"]`。
  - 第二遍（记录在）：`提示 hello 上次说过了，这次不吭声（C:\Users\cubeyu\AppData\Roaming\top.techisle.tako\hints.json 里已有）`。
  - 跑完记录文件仍是 14 B 的 `["hello"]`，与跑之前逐字节相同；`tako-shell` 进程 0，`%TEMP%\tako-hb7` 清空。0.5 第 2 条到这一步才算「有数可查」——之前只有 7 条单测与一次 stub 端到端。
- 抓 stderr 的曲折也记一下：`Start-Process -RedirectStandardError` 直接把工具调用拖到超时（和上一轮 build 那次同一个毛病），`cmd /c "exe" 2> file` 成了一次、第二次没落文件；最后走 `run_in_background: true` + `& $exe 2>&1 | Out-File` 才稳。以后抓 `eprintln` 用后台任务。
- 下一轮：逐字浮现那一眼——它现在是两处各写一遍的常数（页面 55 / 180 ms，Rust 侧同名同值），谁也没数过字。

## 12-22 补记之二十五：写多快只有一个出处，每句自带一行账

- 上一轮结尾写着「逐字浮现是两处各写一遍的常数，谁也没数过字」。这一轮先把「漂了会知道」补上：`say.rs` 用 `include_str!("../assets/say.html")` 把页面读进测试，`the_page_writes_at_the_speed_the_shell_waits_for` 断言页面里的 `REVEAL_MS` / `PAUSE_MS` 与 Rust 的 `REVEAL_PER_CHAR_MS` / `PAUSE_MS` 同值，`the_page_takes_its_breath_after_the_same_characters` 断言两边的停顿字符集一字不差。页面改速而 shell 不知道，`cargo test` 当场红——这条以前只靠人记得「两个文件都要改」。
- 算术收进 `fn pace(text) -> (chars, pauses, reveal)`：`hold_ms_for` 与日志各行都从它出，不再各算一遍。新增单测 `the_logged_writing_time_is_what_the_hold_was_built_from` 钉住「日志里那个数」与「隐藏定时器那个数」是同一笔账。
- `show()` 每句话打一行：`气泡 {n} 字：逐字 55 ms ＋ {k} 个停顿 × 180 ms ＝ 写 {reveal} ms；停 {hold} ms`。真机（VIBEBOOK 本机 MSVC 自编，`BUILD_EXIT=0`，`tako-shell.exe` 9,627,648 B）`--self-check` 的判词那句读到 `气泡 49 字：逐字 55 ms ＋ 4 个停顿 × 180 ms ＝ 写 3415 ms；停 5015 ms`：49 × 55 = 2695，加 4 × 180 = 720，共 3415；3415 + 1600 尾巴 = 5015，与同一轮 `气泡已收 … 在屏上挂了 5018 ms（从请求算 5015 ms）` 对上。此前 `hold_ms = 5015 ms` 只是算出来的，现在它是跑起来的二进制自己报的。
- 局部裁：`say.rs` 12,752 B（`44ea6cd4…`）→ 16,626 B（`A4E673BA…`），commit `ad6f4f39`，CI run **`50861256152`，133 passed / 0 failed / `TEST_EXIT=0` / `EXIT=0`**；本机同版 `cargo test --release` 也是 133 passed（130 + 3 条新的）。`Windows shell` 那次也 success（`50861256161`）。
- 本地自证这回走对了：先把整棵源码拉到 `%TEMP%`、把改好的 `say.rs` 覆盖进去，`cargo +stable-x86_64-pc-windows-msvc test --release` 跑到 133 passed **才**推——上一轮 `E0382` 的教训是「`rustfmt --check` 不是类型检查」，这一轮没再省那一步。
- 还留着的：`PAGE` 只在测试里用，`cargo build` 多一条 `never used` 警告（仓库里同类警告已有 79 条，没有把它当红）。
- 下一轮：让页面把「第 n 个字上屏」写成能读回的数（或截两张相隔半秒的图比字数），逐字浮现才算被看见；横向那 87 px 在那之后。
## 12-22 补记之二十六：字是一个一个出来的，页面自己报了 49 次

- 上一轮结尾写着「让页面把第 n 个字上屏写成能读回的数」。这一轮补上：`say.html` 每写完一个字就调一次 `say_progress`，带上 `shown`（已经几个字）与 `ms`（`performance.now() - began`，从这句开始写的时刻算），页面拿不到 `__TAURI_INTERNALS__` 就安静地不报、不抛错。
- `say.rs` 新增 `Drawn`：`serial`（这句的票号，被换掉的旧句子迟到的报告不算这句的）、`reports`（收到几次）、`chars`（最多几个字同时在屏上）、`first_ms`、`second_ms`、`last_ms`。`show()` 每次开新账，`say_progress` 只往当前 `SHOWN` 票号上记。
- `second_ms` 是这个结构存在的理由：页面一次跳到头只会报一次，`second_ms` 就是 `None`；真的一字一字写，它才有值。自检把它写成人话：`气泡页面自己报 49 次：第 1 字 @ 0 ms，第 2 字 @ 69 ms，第 49 字 @ 3697 ms；壳算写 3415 ms`（真机 `--self-check`，紧接在 `气泡已收 visible=false 在屏上挂了 5019 ms` 之后）。
- 这行数说明两件事。好的一件：49 个字 49 次通报、`second_ms` 有值，「逐字推进」第一次有了自己的数，不再只靠「两处常数一致」推。新冒出来的一件：3697 ms 写完 49 个字＝一个字约 77 ms，不是 55 ms，比壳算的 3415 ms 慢 282 ms。整句仍在 `hold` 5015 ms 之内，卡片不会被写一半收走，但「55 ms 一个字」这个说法目前不成立。慢在哪**未核实**。
- 单测 +4（共 137）：`the_page_tells_the_shell_how_far_it_has_written`（页面确实调 `say_progress`、有 `__TAURI_INTERNALS__`、有 `performance.now()`）、`a_page_that_writes_one_at_a_time_reports_every_step`（1..49 逐字报 → 49 次、`second_ms = 55`、`last_ms = 48×55`）、`a_page_that_jumped_to_the_end_leaves_no_second_step`（一次报 49 → `second_ms` 为 `None`）、`a_report_that_goes_backwards_does_not_rewind_the_count`（倒退的小数不把计数卷回去，也不算第二步）。
- 落地：`say.rs` 16,626 B → 21,536 B（`671764A5…`）、`assets/say.html` 2,523 B → 3,167 B（`21A7C538…`）、`selfcheck.rs` 33,969 B → 35,134 B（`A4E41DE3…`）、`main.rs` 21,859 B → 21,890 B（`83421DBD…`，只多注册 `say::say_progress` 一行），一次提交 `28987e09`。本机 `cargo test --release` 到 137 passed 才推；CI run `50873845542` **137 passed / `TEST_EXIT=0` / `EXIT=0`**，`.ci/last-check.txt` 里 `say.rs` / `selfcheck.rs` / `main.rs` 的 sha256 与本机逐位相同。
- 自证顺序：`codeload` 拉整棵源码 → 改四个文件 → 按 workflow 的 "Make the icon" 造 `icon.ico`（25,779 B）→ `test.bat`（`vcvars64` + `cargo +stable-x86_64-pc-windows-msvc test --release`）约 6 分钟到 137 passed → `build.bat` 增量 59 s → `--self-check` 抓到上面那行。
- 下一轮：先量清楚 77 ms 从哪来（页面在隐藏窗口里先跑、还是每次从回调重排），再决定改排程还是改常数；没量清楚之前不把 55 调成 77。

## 12-22 补记之二十七：77 ms 的候选，先用旧数字筛掉一条

- 这一轮只有云主机（Linux）：VIBEBOOK 不在环境列表里，`cargo +stable-x86_64-pc-windows-msvc test --release` 跑不了。按「改 Rust 必须先本地 `cargo test`」的规矩，这一轮不动 Rust，也不推没验过的代码。CI 仍是上一轮的 `137 passed`（run `50874771107`，提交 `8106630e`），head 是 `f9b7d08f`。
- 先用现成的数字筛，筛掉一条：`say.html` 里 `takoSay` 是同步调 `step()` 写第一个字的（`began = performance.now()` 紧挨在上面），所以 `first_ms` 在任何情况下都是 0。真机报的 `第 1 字 @ 0 ms` 是这条路径的直接证据，不是巧合。
- 同一条路把「隐藏窗口」划掉：Chromium 对被遮住或隐藏的窗口把定时器压到秒级，而真机上相邻两字的间隔是 `第 2 字 @ 69 ms`、全程 77 ms 一个字。秒级节流不可能是 69 ms，所以「`eval` 排在 `window.show()` 之前、页面先在隐藏窗口里跑了一段」不成立。
- 剩下两条靠现有日志分不开：① Windows 的默认时钟粒度约 15.6 ms，55 ms 会落在 62.4 或 78 ms 的刻度上（78 = 5 个刻度，与实测 77 吻合）；② 每个字一次 `invoke` 的往返——`tell(at)` 排在 `setTimeout` 之前，同一次回调里多做一次跨进程投递，每次都把下一拍往后推一点。
- 要分开得再加一个数：`step()` 里记「这次实际等了多久」（两次 `performance.now()` 相减），比现在这列累计 `ms` 直。这只加读数，不改行为，等 Windows 机器回来再做。
- 文档这一轮顺手校正一处旧账：`ACCEPTANCE.md` 第二节的「活着」那行还写着「气泡待办没有」，与 12-21 起的现实不符，在第二节表后加了一句校正；`ROADMAP.md` 五、文档同步 TODO 那条也注明改法。
- 仍欠着的两件文档：`CHANGELOG.md` 的 0.4.0 条目（42 KB，走 patch）、`PROGRESS.md` 还是 Mac 时代的内容。
- 下一轮：Windows 机器回来先加那一行「实际等了多久」，量清楚再决定改排程还是改常数。没量清楚之前不把 55 调成 77。

## 12-22 补记之二十八：0.4.0 的账补上了

- 开工先按 head `1353df3e` 读 `.ci/last-check.txt`：`commit: e8ba9fb8` / `run: 50883743816` / `137 passed` / `TEST_EXIT=0` / `EXIT=0`，各源码 sha256 与上一轮记录逐条相同——补丁 58 那次确实只动了文档。head 自 `19:46:55Z` 起没再变过：这两轮之间没有新提交。
- 环境仍是只有云主机：`manage_environment list` 只回 `vm`（在线）。本机 `~/.cargo/bin` 有 `cargo 1.100.1` / `rustc 1.100.1`，`x86_64-pc-windows-msvc` 的 target 也装着；但 `test` 要链接、要跑，Linux 上没有那套工具，所以 Rust 一行不动。
- 这一轮补的是 `ROADMAP.md` 五、与上一段末尾都点名的欠账：`CHANGELOG.md` 的 0.4.0 条目。写法照 0.3.x 的老样子，写给用的人看，只写真在真机上过过的那几条：记事本上点得中填得进（UIA 值接口，目标不必在前台、不动真指针，窗口不收才退到真按键）、托盘「试一下手」不经模型自己验、`point` 的墨圈真画在屏幕上并约 900 ms 自收。
- 装配上没含糊：0.5 的内容（气泡、提示只说一次、打扮轴、懒散动作）不混进 0.4.0，标题写「未发布」——`VERSION` 是 0.4.0，仓库里只有 `windows-preview` / `tako-win-preview` 两个 tag，没有 0.4.0 的 tag，日期不能凭空造。
- 改法：`CHANGELOG.md` 42,613 B 超单文件写入上限，走 `patch/59` + `patch-apply.yml`。补丁正文由 `/tmp` 里只含这两份文件的仓库 `git diff -U1` 生成，插入点用 Python 脚本做、每条 `assert` 只命中一次，apply 到干净副本后与编辑结果比 sha256。补丁里的路径按真树写（`CHANGELOG.md` 在根、`STATUS.md` 在 `docs/`），生成前先按提交 sha 确认这两条路径存在——`git apply` 找不到文件会整份失败，补丁留在原地。
- 还欠着：`PROGRESS.md` 仍是 Mac 时代的内容；77 ms 仍分不开（要 Windows）；横向 87 px 的处置等你拍板，`place` 没动。


## 12-22 补记之二十九：气泡不吃点击，主人看着就不收

- 开工读数：head `c92ff9ba`（自 `20:47:30Z` 起没再变）；按该 sha 读 `.ci/last-check.txt`：`commit: 983790b0` / `run: 50895161734` / `137 passed` / `TEST_EXIT=0` / `EXIT=0`，25 个源码 sha256 与上一轮记录逐条相同。
- 前两轮都卡在同一句话上：环境只有云主机，`cargo test` 跑不了，所以不碰 Rust。这一轮先把「Linux 上能不能至少把类型检查做完」试出来了：`cargo check --target x86_64-pc-windows-msvc` 可以（check 不链接）。缺的两样都有解——`icons/icon.ico`（`tauri-build` 要它，按 32×32 BGRA 手写一个），`llvm-rc`（`tauri-winres` 要它生成 `.res`，用只写占位文件的脚本顶住；真构建仍在 CI 的 Windows 上跑）。教训一条：`cargo check` 默认不看 `#[cfg(test)]`，要看单测代码得 `--tests`。
- 改的两处：`main.rs` 的 setup 里给 `say` 窗加 `set_ignore_cursor_events(true)`——卡片托着一句话，但它不是按钮，点击要穿到后面那个窗口去（`goo` 与 `ink` 早就这样）；`say.rs` 的收场从「睡够 `hold_ms` 就收」改成每 120 ms 看一眼指针：指针在卡片上就把剩下的时间换成 700 ms 宽限（一直在看就一直不收），手一抬从这 700 ms 开始数。
- 为什么不交给页面自己报事件：窗口不吃指针事件，页面永远不知道手在不在上面；指针只能从桌面读（`AppHandle::cursor_position`，物理像素，和卡片落点同一套坐标）。
- 有唯一正解的部分都配了测试：`over_card`（半开区间，右下边不算卡片的）、`next_wait`（只剩 60 ms 时伸过手，也给满 700 ms）、外加一条「每看一眼只减 120，5015 ms 的场地 42 眼走完」——防的是以后有人把分段 sleep 改回整段，把场地悄悄拉长。断言里的数字先用 Python 复算过一遍才写进去。
- 尚未真机：鼠标停在气泡上不收、以及点击穿过去，都要 Windows 上一只手才看得见。CI 绿只证明编译干净、既有 137 条与新增 5 条都过。`Gone.held_ms` 现在可能明显大于 `after_ms`——那就是有人在看，读数能分开。
- 走法：`say.rs` 21.5 KB 本来够单文件覆盖，这轮仍走 `patch/`：`patch/60` 带 `say.rs` 与 `main.rs`，`patch/61` 带 `docs/STATUS.md`（这份 103 KB，只能打补丁）。正文由 `git diff -U3` 出，干净副本上 `git apply --check` 过后再比 sha256；推上去的补丁也按提交 sha 读回比一次。
- 还欠着：77 ms 仍要 Windows 才量得清；横向 87 px 等你拍板，`place` 没动；`PROGRESS.md` 还是 Mac 时代的内容。

## 12-22 补记之三十：第二下双击自己退

- 开工读数：head `9cb7ad86`（自 21:47:18Z 起没再变）；按该 sha 读 `.ci/last-check.txt`：`commit: 47e31eb7` / `run: 50906494064` / `142 passed` / `TEST_EXIT=0` / `EXIT=0`，`say.rs` `ED23E621…`、`main.rs` `638A0384…`、`STATUS.md` `1d156cb6…` 三份与上一轮本地逐位相同，`patch/60`、`patch/61` 已 404。
- 为什么拣这一件：0.4.x 两条、0.5 与 0.5.x 的第 4 条都在等 Windows 上一只手；0.5.x 第 3 条最后一截（面板里选色 / 选配饰）在 Python sidecar，本仓库无处下手。翻完 ACCEPTANCE 一、壳，「只开一份 = 没有」是那张表上唯一还整块落在这个仓库里、又能在 CI 的真 Windows 上验的一项；ROADMAP 五 冒烟第 9 步也正点着它（双击两次会多一个托盘、多一份大脑）。
- 做法：`alone.rs` 拿一个本会话命名互斥体（`Local\top.techisle.tako.shell`）占名，`main()` 一进门就 `claim()`，`Alone::Already` 直接 `return`。不取所有权（`binitialowner: false`），持有句柄就是「我在跑」，`main` 返回时 `Claim` 的 `Drop` 关掉句柄、名字自然放开——所以**被杀掉也不留任何要清理的东西**（没有锁文件可陈旧）。名字挂在 `Local\` 下：同一台机器两个登录会话各开各的 Tako，互不挡。
- 一个坑，写在这里省下一个人踩：`CreateMutexW` 无论「新建成功」还是「本来就在」都返回 `Ok`，区别只在 last error；而 last error 可能是进程里更早某个调用留下的 `183`（`ERROR_ALREADY_EXISTS`）——照读就是「已经有一份在跑」，于是**第一份也永不打开**。所以调用前先 `SetLastError(ERROR_SUCCESS)`，并且专门留一条测试：先塞进去一个 `183`，再去要一个没人用过的名字，必须拿到 `Mine`。
- 另一件装配事：`CreateMutexW` 在 `windows` crate 里挂在 `Win32_Security` 特性后面（`Win32_System_Threading` 本身不够）。`Cargo.toml` 补了那一行，特性只是开绑定，不新增 crate、不改体积。
- 三条测试在 `windows-latest` 上真跑（不是编译过就算）：第二份看到名字已被占；关掉句柄后名字放开、再占又变成「已被占」；陈旧 `183` 不冒充「已在跑」。加上原有的 142 条，这一轮 `145 passed`。
- 未验（口径不变）：真机双击两次、托盘是不是真的只有一个；以及「关掉再双击」能不能正常起来。第二份退得没有提示也是已知取舍——`windows_subsystem = "windows"` 没有控制台可说话，只能指望屏幕上那只 Tako 自己算是答复。
- 本地只做了类型检查：`cargo check --tests --target x86_64-pc-windows-msvc` 0 error（`icons/icon.ico` 手写、`llvm-rc` 用占位脚本顶住，配方见补记之二十九）。跑测试仍需 Windows，CI 是裁判。
- 走法：`patch/62`（7,572 B）一次带 `Cargo.toml` + 新增 `alone.rs` + `main.rs`；正文 `git diff -U3` 出，干净副本 `git apply --check` 过后比 sha256 全同；推上去按提交 sha `30c03c0e` 读回，7,572 B、`d1e1aaf3…` 与本地逐位相同；apply 成 `574298f9`，CI `145 passed`。
- 还欠着：77 ms 仍要 Windows 才量得清；横向 87 px 等你拍板，`place` 没动；`PROGRESS.md` 还是 Mac 时代的内容；面板里选色 / 选配饰的界面仍没有。

## 12-22 补记之三十一：第二下双击改成一条命令问

- 开工读数：head `fc2b35db`（自 23:03:21Z 起没再变）；按该 sha 读 `.ci/last-check.txt`：`commit: 315dfa65` / `run: 50920618744` / `145 passed` / `TEST_EXIT=0` / `EXIT=0`；`docs/STATUS.md` `df91aa3f…`、`docs/ACCEPTANCE.md` `a94a441d…`、`alone.rs` `f9a1d122…` 与上一轮本地逐位相同，`patch/62`、`patch/63` 已 404。
- 这一轮不添新功能，补的是上一轮结尾那句「只差真机双击」。双击两次要两只手、两只眼睛盯着托盘；而自检（`--self-check` 与托盘「试一下手」）早就在真机上跑过好几轮。把这道题交给它，一个人按一下就有答案。
- 做法：`alone.rs` 多一个 `pub const PROBE = "--alone-probe"` 与 `probe_exit()`——子进程的一生只有一句「要名字」，答案写在退出码里：`3`（`PROBE_ASIDE`）= 名字被别人占着、它退了；`0` = 名字到手，也就是会开出第二个 Tako。`main()` 第一件事就是读这个参数并 `exit`，在 `claim()` 之前、在任何窗口 / 托盘 / 大脑之前。
- 自检那头：`walk()` 一进门先 `ask_alone()`——用 `current_exe()` 以 `--alone-probe` 起一个自己的子进程，`try_wait` 每 50 ms 问一次，八秒没退就 `kill` 掉（不留一个没人要的 Tako），记作「没问成」。结果并进气泡末尾：`手过得去：…；单实例：第二下双击自己退了`；起不来、退错了也各有一句，不含糊。
- 两个坑写在这里：
  - `--alone-probe` 不能被读成 `--self-check`。互相读错就是子进程自己又跑一遍整份自检、再起一个子进程，一直开到桌面满是 Tako。`main.rs` 的 `the_probe_flag_is_never_the_full_check` 把两个方向都钉住（argv[0] 也不算）。
  - 子进程「名字到手」不能算过。`0` 正是「多一个托盘、多一份大脑」那一档，气泡里写「没过」而不是「自己退了」；`only_the_aside_answer_is_called_a_second_double_click` 把 `3` / `0` / 没答三种各断言一次，防的是以后有人把「退出了」当成「退对了」。
- 单测 +2（共 147）。跑的顺序没省：本机 `cargo check --tests --target x86_64-pc-windows-msvc` 0 error、50 条警告与改之前同数；真正的判定交给 CI 的 `windows-latest`——`test tests::the_probe_flag_is_never_the_full_check ... ok`、`test selfcheck::tests::only_the_aside_answer_is_called_a_second_double_click ... ok`，`147 passed`。
- 走法：`patch/64`（8,894 B）一次带 `alone.rs`、`main.rs`、`selfcheck.rs`；正文 `git diff -U3` 出，干净副本 `git apply --check` 过后与编辑结果比 sha256 全同；推上去按提交 sha `0844185d` 读回，8,894 B、`2b438734…` 与本地逐位相同；apply 成 `e8a9f97f`，三份文件按该 sha 读回与本地同（`b09c4fe7…` / `a4efac00…` / `94ed3497…`），`patch/64` 已 404。
- 未验（口径照旧）：这一条只把「问」这件事变成一条命令，答案本身仍要在 Windows 上按下自检才有；`--alone-probe` 还没在真机上跑过；资源管理器双击那条壳路径没变，`main()` 之后走的是同一条路。
- 还欠着：77 ms 仍要 Windows 才量得清；横向 87 px 等你拍板，`place` 没动；`PROGRESS.md` 还是 Mac 时代的内容；面板里选色 / 选配饰的界面仍没有。

## 12-22 补记之三十二：互斥体没做成时，别赖第二份

- 开工读数：head `881e52ec`（自 00:08:24Z 起没再变，也就是上一轮收尾那个 ci 提交）；按该 sha 读 `.ci/last-check.txt`：`commit: 118bd657` / `run: 50931767729` / `147 passed` / `TEST_EXIT=0` / `EXIT=0`，25 份源码 sha256 与上一轮记录逐条相同，`patch/64`、`patch/65`、`patch/66` 已 404。
- 这一轮补的是上一轮自己留下的一个谎：`probe_exit()` 把 `Alone::Unsure`（`CreateMutexW` 失败、guard 根本没跑）和 `Alone::Mine`（名字到手）一起折进退出码 `0`，而 `alone_line(Some(0))` 那句话写的是「第二份也拿到了名字，会多一个托盘、多一份大脑」。于是真机上万一互斥体没做成，自检会指着托盘让主人去找一个从来没开过的第二份——这正是验收通道最不该干的事（把不知道说成知道）。
- 做法：`alone.rs` 多一个 `pub const PROBE_UNSURE: i32 = 4`，并把映射从 `probe_exit()` 里拆成 `pub fn probe_code(Alone) -> i32`（`Already` → `3`、`Mine` → `0`、`Unsure` → `4`）——拆出来才好让测试直接钉每个答案，不必真去起第二个壳。
- 自检那头：`ask_alone()` 的返回值从 `Option<i32>` 换成 `enum Asking { Code(i32), NeverStarted(String), TooSlow }`。原来三种「没答案」共用一个 `None`，气泡只能说「8000 ms 内没退（或起不来）」——真机上要追的是哪一件，这句话答不了。现在起不来会带上系统的原话（`起不来（拒绝访问。）` 这种），等不到会写「等不到它（…）」，八秒没退仍是 `TooSlow`。
- 气泡那头：`4` 说成「没问成：互斥体没做成，这一档既不算过也不算不过（退出码 4）」，并且明确不写「第二份也拿到了名字」；`NeverStarted` 说成「没问成：第二个自己起不来（原因）」。
- 单测 +2（共 149）：`alone::tests::a_name_that_could_not_be_asked_is_neither_answer`（`3` / `4` / `0` 三个答案各断言一次，`4` 还必须不等于 `0`）、`selfcheck::tests::a_guard_that_never_ran_is_not_blamed_on_a_second_shell`（`4` 那句话里不能出现「第二份也拿到了名字」，且必须写清退出码 `4`，好让日志能对着 `alone.rs` 读）。原来那条 `only_the_aside_answer_is_called_a_second_double_click` 跟着换成 `Asking`，并加了「起不来要带上原因」一截。
- 本机只到类型检查：`cargo check --tests --target x86_64-pc-windows-msvc` 0 error、50 条警告与改之前同数（`icons/icon.ico` 仍按 CI 那套办法用 Python 包一层、`llvm-rc` 仍是只写占位 `.res` 的脚本）。跑测试要 Windows，CI 是裁判——`windows-latest` 上 `149 passed / 0 failed`（run `50937726990`），`test alone::tests::a_name_that_could_not_be_asked_is_neither_answer ... ok`、`test selfcheck::tests::a_guard_that_never_ran_is_not_blamed_on_a_second_shell ... ok`，`TEST_EXIT=0 / EXIT=0`。
- 走法：`patch/67`（10,601 B）一次带 `alone.rs` 与 `selfcheck.rs`；正文 `git diff -U3` 出，干净副本 `git apply --check` 过后与编辑结果比 sha256 全同；推上去按提交 sha `8a2fe9a2` 读回，10,601 B、`fe45b501…` 与本地逐位相同；apply 成 `9663dbbb`，两份源码按该 sha 读回 `a8755631…`（8,076 B）/ `b5085f4d…`（40,924 B）与本地同，`patch/67` 已 404。
- 未验（口径照旧）：`4` 这条路要在真机上才会走到（`CreateMutexW` 正常时不会失败），所以它这一档在真机上多半永远看不到——留着是为了「真失败时不撒谎」，不是为了让谁去看。`--alone-probe` 本身仍没在真机上跑过。
- 还欠着：77 ms 仍要 Windows 才量得清；横向 87 px 等你拍板，`place` 没动；`PROGRESS.md` 还是 Mac 时代的内容；面板里选色 / 选配饰的界面仍没有。

## 12-22 补记之三十五：认下「Pane + class Edit」，并给这条判据配一条不用桌面的单测

三十四量到：`Server 2025` 上的经典记事本，正文在 UIA 里报 `ControlType.Pane` + class `Edit`；而 `is_text_area` 只认 `Edit` / `Document`，于是 `locate_document` 会说「这个窗口里没有能打字的地方」。不是读不到，是没认出来。

这一轮只改这一处：

- `UiaNode` 多一个 `class: String`，只在 `role == Pane` 时读 `CurrentClassName()`，别的节点不为此多付一次跨进程调用。
- 判据抽成 `text_area_role(role, class)`：`Edit`、`Document` 照旧；再放过「`Pane` 且 class 等于 `edit`（不分大小写）」。
- 四个调用点（`locate_document` 两处、`document_text`、`set_document_value`）改传 `node`；`widest()` 取面积最大没动，所以状态栏、Find 框不会被误当正文。
- 单测 `a_pane_that_is_a_win32_edit_is_a_page_too`：`Pane`+`Edit` 算正文、大小写不敏感、`msctls_statusbar32` 不算、空 class 不算、`Edit`/`Document` 不看 class、`Text` 角色哪怕 class 叫 `Edit` 也不算。

没一起做：`RichEditD2DPT`、`_WgG` 这类还没量过，没量过不猜；`point` 墨圈真机截屏、`--alone-probe` 真机按一下仍未做。

验证：Linux 上 `cargo check --tests --target x86_64-pc-windows-msvc` 0 error（`llvm-rc` 仍是占位脚本）；断言要 `windows-latest` 上的 `cargo test --bin tako-shell` 才真跑。

## 12-22 补记之三十四：把 CI 的 Windows 跑测机当眼睛试了一遍

- 开工读数：head `61dfb43b`（上一轮收尾那个 ci 提交）；按该 sha 读 `.ci/last-check.txt`：`run: 50956040101` / `149 passed` / `TEST_EXIT=0` / `EXIT=0`；`patch/70`、`patch/71` 已 404。
- 起点不是新功能，是一个前提问题：`ACCEPTANCE` 三、里 `point` / `step` / `fill` 都要「真机上验」，而环境列表里只有云主机（Linux），主人的 Windows 桌面不在。于是先问「`check.yml` 那台 `windows-latest` 到底有没有桌面」。新建 `.github/workflows/eyes.yml`：起记事本、走 UIA、贴 `WM_CHAR` / `WM_LBUTTONDOWN`、抓屏，结果写 `.ci/eyes.txt` + `.ci/eyes.png` 并自己提交（`.ci/**` 在 `check.yml` 的 `paths-ignore` 里，两边不互相触发）。
- 五跑之后的答案：`Microsoft Windows Server 2025 Datacenter`、`host runnervm8z2it`、`screen 1024x768 at 0,0`、记事本 `Untitled - Notepad` `visible True` `rect 78,78 - 846,597`、UIA 只按 pid 找窗口就够；截图 `2406 / 3072` 个采样点亮于 0.12（图已读回看过：任务栏、浏览器里的 runner 日志、记事本的经典菜单栏与状态栏 `Ln 1, Col 1` 都在）；`WM_CHAR` 发的 `Tako 到 Windows` 读回逐字相同；`WM_LBUTTONDOWN` 之后补一个 `Z`，读回 `TZako 到 Windows`、`Z` 在第 1 位。末行 `verdict: screen yes | window yes | uia yes | fill yes | click yes | pixels yes`。
- 所以「跑测机能当眼睛」在原理上成立：有真桌面，能起窗口、能抓到像素、`PostMessageW` 的消息（含中文）真进得了经典记事本的正文。但它**不是**「0.4.x 能用」的证人——这里验的是消息投递这条路，不是 `tako-shell --self-check` 走通；这两件事今天还没同时成立过。三档验收因此一个字没改。
- 撞出的真缺口（有据，不是假设场景）：这台机器上的记事本是经典 Win32 记事本，正文控件在 UIA 里报 `ControlType.Pane` + class `Edit`（`uia descendants: 2`，另一个是 `msctls_statusbar32`），既不是 `Document` 也不是 `Edit`；而 `hands.rs::is_text_area` 只认 `UIA_EditControlTypeId` / `UIA_DocumentControlTypeId`（第 971–973 行），`locate_document` / `document_text` / `set_document_value` 全靠它。于是这类窗口会被判成「这个窗口里没有能打字的地方」——不是读不到，是没认出来。改动留到下一轮（`hands.rs` 45 KB，必走 `patch/`），与这一轮的基建不是同一件事，不合并。
- 探针自己踩的两个坑，留给下次读的人：
  - 第一版的判据是「猜」：点击取正文左上 +8/+12，落点在第一个字形之后，于是 `Z` 落在第 1 位、读回 `TZako 到 Windows`，而断言只写了 `StartsWith('Z')`——把「光标确实动了」判成「没动」。改成「`Z` 在、且不等于行尾追加」才对。这与 `reach.rs::took()` 是同一个道理：判据问「变了吗」，不问「变成我猜的那个样子」。
  - P/Invoke 的 `[DllImport("user32.dll")]` 默认 `CharSet.Ansi`，`PostMessage` 绑成了 `PostMessageA`，中文 `到`(U+5230) 被截成 `0`(U+0030)，读回 `Tako 0 Windows`。这是探针的 bug，不是 App 的（`reach.rs` 用的是 `PostMessageW`）。
- 走法：`eyes.yml` 连推五版（`734360b3` → `005582e2`｜`e8d8e65a`），每版都在本地用 pwsh 7.4.6 的 `[Parser]::ParseFile` 做解析级校验（只抓解析错，抓不到运行期错）；每版推完按具体 sha 读 `.ci/eyes.txt`，不按 `main`（CDN 缓存）；workflow 成败没有日志可读（`gh` 未登录、未认证 API 被限流 `101.47.168.179`），改用徽章 `eyes.yml/badge.svg` 判。末版 13,328 B，`git hash-object` 与本地逐位相同。
- 未验（口径照旧）：`point` 的墨圈仍没在真机上截过屏；`--alone-probe` 仍没在主人的 Windows 上按下过；逐字浮现 77 ms 的成因仍未分开；`STATUS` 第 13 / 124 行与 `ACCEPTANCE` 三、那处「有没有跑过真机」的内部冲突照旧未决。
- 还欠着：`hands.rs::is_text_area` 认不出 `Pane` + class `Edit` 的正文（下一轮就改这一处）；`shell/README.md` 那三条（要主人点头才动）；横向 87 px 等你拍板，`place` 没动；`PROGRESS.md` 还是 Mac 时代的内容；面板里选色 / 选配饰的界面仍没有。

## 12-22 补记之三十三：四份文档还在指着一笔已经还掉的账

- 开工读数：head `79019115`（自 00:48:01Z 起没再变，也就是上一轮收尾那个 ci 提交）；按该 sha 读 `.ci/last-check.txt`：`commit: ad0449add` / `run: 50938307651` / `149 passed` / `TEST_EXIT=0` / `EXIT=0`，25 份源码 sha256 与上一轮记录逐条相同，`patch/67`、`patch/68`、`patch/69` 已 404。
- 这一轮不开新功能，先还文档的账：同一条欠账在三份文档里还活着，第四份（发布说明）自己也在说一件不成立的事。逐条核过仓库再改，只改事实，不动任何一档验收口径。
  - `STATUS.md` 版本表：`CHANGELOG.md` 那行写着「**0.4.0 的条目还没有**；42,613 B」。事实相反——文件第 5 行就是 `## 0.4.0 2026-12-22（未发布，先记）`，12-22 05:49 那一轮补的（补记之二十八，`patch/59`）；字节数也涨到 43,687。
  - `ROADMAP.md` 五、：`CHANGELOG.md` 缺 0.4.0 条目那条一直没划掉。
  - `ACCEPTANCE.md` 六、：说 `shell.yml` 里发布那句 notes 还写着「还没有手，也没有小章鱼」。事实是两条 `gh release`（`create` 与 `edit`）都走 `--notes-file docs/RELEASE-WINDOWS.md`，说明文字从仓库取，不是 yml 里写死的旧话。
  - `RELEASE-WINDOWS.md` 自己：「七条命令里，六条能用」那段末尾写「剩下的事——点一下、往输入框里填字、读微信、听声音——都还没有」。前两件 12-19 就进了 main（`reach.rs`）。这一句每次构建都会被 `gh release edit` 贴到发布页上——用户下载时读到「没有手」，而手在。
- 发布说明那一句按保守口径改：「点一下、往输入框里填字这两件也接上了…**只填不发**，发送键永远留给你。按验收清单在真机上正式走完之前，这两条仍按「一半」算。」不改口为「能用」，因为两份文档对不上：`STATUS.md` 第 13 / 124 行记着 12-21 12:47 与 22:05 两遍真机跑通（16 个字、UIA 读回、磁盘仍 0 字节），而 `ACCEPTANCE.md` 三、`step` 与 `fill` 两行仍写着「一次真机都没跑过」。哪一边对，只有 Windows 上再按一次自检能定；这一轮只把冲突写明，不替它拍板。
- 这一轮**没**改 `shell/README.md`，虽然 `ACCEPTANCE` 六、下一句就是它（正文「There is still no hands」、末尾三条都过时）。原因不是懒：`patch-apply.yml` 落地后会看补丁碰了哪些路径，命中 `^(shell/|windows/|Sources/brain/|\.github/workflows/shell\.yml)` 就 `gh workflow run shell.yml`，而那个工作流在 `main` 上会 `gh release edit` + `gh release upload --clobber`——改一行 README 等于重写一次公开发布页、重传一次 zip。对外发布不在一小时的自主范围内，等主人点头，或等下一轮本来就要动 `shell/**` 时捎带。
- 走法：`patch/70` 先带了 `ACCEPTANCE.md` 与 `RELEASE-WINDOWS.md` 两份，`patch/71` 再带 `ROADMAP.md` 与 `STATUS.md`。第一次推的时候正文只写到一半就发了，`git apply` 照样成功、apply 提交照样出（`b7fdca3f`），只是少改两份；读回 `patch/70` 是 4,181 B 而不是本地的 14,995 B 才发现。正文 `git diff -U3` 出，干净副本先 `git apply` 前一份、再 `--check` 后一份，两份都过、四份文档 sha256 与本地全同；推上去按提交 sha 读回比 size + sha256；apply 后按 apply sha 读回，两份补丁都应 404。
- 未验（口径照旧）：`click` / `fill` 的档位一个字没动，`point` 的墨圈也没动——两件都还等 Windows。
- 还欠着：`shell/README.md` 那三条（要主人点头才动）；77 ms 仍要 Windows 才量得清；横向 87 px 等你拍板，`place` 没动；`PROGRESS.md` 还是 Mac 时代的内容；面板里选色 / 选配饰的界面仍没有。

## 12-22 补记之三十六：真机第一次跑在主人的桌面上，多出 6 个不是我们写的字符

- 开工读数：head 仍 `9cbe1415`（`7b9dcb44` 的 ci 提交），按该 sha 读 `.ci/last-check.txt`：`run: 50966234632` / `150 passed; 0 failed` / `TEST_EXIT=0` / `EXIT=0`，`hands.rs` 记的是 `2B12B407…`；`patch/74` 已 404。main 自上轮起没有新提交。
- 免编译路径上真机：`get_latest_release` 仍 404（仓库只有 prerelease），`list_releases` 那两条看不到重打时间；改读资产头，`content-length: 15342456`、`last-modified: Tue, 22 Dec 2026 03:50:28 GMT`——构建落在 `7b9dcb44` 之后，已含 `is_text_area` 那处修复。下载大小与资产一致，解压只有 `tako-shell.exe`（9,644,032 B）与 `brain\Tako.exe`（3,337,833 B）。
- `tako-shell.exe --self-check` 在 VIBEBOOK（Windows 桌面，PowerShell 7.6.4）上跑，stderr 日志 1,313 B，逐条值：
  - `记事本 hwnd=1641016 app=Notepad title="记事本" 899x1080`（Win11 新版记事本）
  - `填之前正文 0 个字：（空）`
  - `墨圈 893x923 @ (779, 189) visible=true 上屏 96 ms 前`
  - `填之后正文 22 个字：119,97,39,106,39,97,84,…` —— 解码是 `wa'j'aTako 到 Windows 了`，即 `LINE` 那 16 字前面多了 6 个字符
  - `墨圈已收 visible=false 在屏上挂了 900 ms（从请求算 924 ms）`
  - `手过得去：圈画了、点中了、16 个字填进去了`
  - `气泡 480x138 @ (2080, 889) visible=true 上屏 98 ms 前`；`气泡 63 字：逐字 55 ms ＋ 6 个停顿 × 180 ms ＝ 写 4545 ms；停 6145 ms`；`在屏上挂了 6074 ms`
  - `章鱼 270x270 @ (2272, 1035)；气泡在它上方，缝 8 px 正好，中心偏 -87 px；屏 2560x1440 @ (0, 0)`
  - `气泡页面自己报 63 次：第 1 字 @ 0 ms，第 2 字 @ 64 ms，第 63 字 @ 4921 ms；壳算写 4545 ms` —— 实际约 79 ms/字，再次坐实「计划 55 ms、实测 77–79 ms」，成因仍未分离
  - `单实例：第二下双击自己退了`（`PROBE_ASIDE` 那一档）；`hello` 提示因 `hints.json` 里已有而未再吭声
- 这一轮坐实两件事：0.4.x 第 2 条（墨圈）在真机上**可见、可见时长 900 ms、坐标落在正文矩形上**，`ink::last_shown()` 报的是窗口实际落点与尺寸；0.4.x 第 1 条在真机上**点中了、填进去了**。
- 但第 1 条不能算「能用」：读回 22 个字，多出 6 个。**来源未查明**，三个候选都没有证据——上一轮的残留被 Win11 记事本标签恢复、输入法组字残留、`post_text` 路径的额外投递。日志里「填之前」读的是 0 字，所以这 6 个字符是在 `fill` 过程中与 `LINE` 一起落的，顺序在前。
- 一个连带推论（未在真机第二次验证）：`selfcheck.rs` 的 `ours()` 只在整篇 trim 后**恰好等于 `LINE`** 时才认作自己上一轮留下的，`not_ours(chars)` 会在正文属于用户时停在第 3 步之前。这 22 字既不是空、也不等于 `LINE`，所以同一个记事本下次按「试一下手」会被判成「已经有 22 个字」，从而拒填。
- 收尾出过一次事故：跑完没关进程（`tako-shell 39904`、`Tako 36616`、两个记事本 20052 / 38140），主人从手机端说「给我电脑整卡了」。当即 `Stop-Process -Force` 掉这四个、删 `D:\Temp\tako-hb`（约 55 MB）与 `%TEMP%\tako-selfcheck.txt`，只留那 1,313 B 日志。累计 CPU 前八里没有这四个进程（是 `DoubaoWork`、`Trae CN`、`llama-server`、`daozai` 等），但从我起的进程确实一直没关。**此后真机验证跑完即收进程、即删临时目录**；要不要改成「主人说可以才跑」已经问了，还没答。
- 上游同轮看过（`JoeSangAI/Tako`，head `9f82c4ac`，12-20 04:51Z）：自 12-14 的基线起 17 个 commit 里只有两个动 `Sources/`——`672b912f`（0.3.21：`hands.py` +292/−80、`Hands.swift` +277/−33、`webfill` / `lecture` / `listen_worker`，新增 `FrontLoan.swift`）与 `74ad3765`（`turns.py` 一行）。本仓库的 `Sources/brain` 已与上游分叉（多 `intent` / `judge` / `ledger` / `portrait` / `tako_acp` 等模块，上游把同类逻辑并进了 `turns.py`），整目录同步不可行，只借行为。
- 借的两条：① 0.3.21 的「填入结果不确定时提醒你核对，不自动重复粘贴，也不发送」——正对上面那 6 个字符；② `FrontLoan` 的借前台边界（只借这一轮点名的应用、手停 5 秒、30 秒窗口、一动就还、最多 2 分钟）。②**不照搬**：`reach.rs` 已经守着「`real_click` / `real_text` 只在目标已在前台且手停 900 ms 时发，否则回 `needsFront`、一个键都不发」，`wait_front` 只等不抢；而 `shell/design/coreui-spike/REPORT.md` 在同一台机器上量过 `SetForegroundWindow` 被前台锁拒（`ime_focus_ok = 0`，先发 F24 也不成），并记着一次未加保险时按键落进前台另一个窗口的事故。改为「挂起续做」：`needsFront` 时把目标与剩下几个字挂起，等主人把窗口点上来、手停就续做，超时清掉——零抢前台，等主人拍板。
- 没动的：`ACCEPTANCE.md` 三档一个字没改（真机只跑过一次，且读回多 6 个字）；`STATUS.md` 第 13 / 124 行与 `ACCEPTANCE` `step` / `fill` 两行的冲突照旧写明、不替它拍板；`place` 的横向 87 px、`shell/README.md`、`PROGRESS.md` 都还欠着。
- 这一轮没有代码改动，所以没有新 run（`50966234632` 仍是最近一次绿）。

## 12-22 补记之三十七：`fill` 把每条路前后的字数记下来（`patch/77`）

- 6 个字符的来路，一对 before / after 读不出来：`fill` 依次试三条路（`post_text` 投递 → UIA `set_value` → 真键 `real_text`），等答案回到 `selfcheck` 时三条都已经跑完，那两次读之间没有任何东西留下。所以这一轮只加记录，**不改任何一条路的行为**。
- 做法：`fill` 拆成 `fill_in`（干活）+ 薄壳 `fill`（接管 `trail` 并 `tagged()` 挂到答案的 `readBack` 键上）。`fill_in` 每读一次正文就 `stage(trail, 名字, 读数)`，名字按跑的顺序：`before` / `post` / `valueIn` / `value` / `keysIn` / `keys`。每一条提前返回的分支（没点上、投递被丢、主人接手、真键被拒）都带着这条链走——挂在薄壳上而不是每个 return 上，就是为了不漏。
- **只记字数，不记内容**：这条链要回答的是「哪条路写进来的」，主人正文的内容不是这个壳要留着的东西。读不到记 `?` 而不是 `0`——把读不到的窗口记成空白，正是「以为清空了其实没有」那类错的源头。
- `wait_took` 从 `-> bool` 改成 `-> (bool, Option<String>)`，把最后一次读到的正文一并交出来，省掉收尾时多读一次 UIA。
- `selfcheck.rs` 在 `fill` 之后多一行 stderr：`fill 路数=… 读回链=…`；`填之前` / `填之后` 两个读数原地不动，它们说的是「现在正文里是什么」，不是「谁写进去的」。
- 自证：vm 上 `cargo check --tests --target x86_64-pc-windows-msvc` 过（2 分 57 秒，50 条既有 warning、0 error）；`patch/77-fill-readback-trail.patch` 10,491 B 推上去后读回**逐字节相同**（`cmp` 无差异），apply 提交 `d432d43`，两份源码 sha256 与本地一致（`reach.rs` `9EAC8496E0B5…` 35,637 B、`selfcheck.rs` `B3198D3A2A9D…` 41,437 B，`.ci/last-check.txt` 里也是这两个值）；4 条新单测（链路顺序 `before=0 → post=16 → valueIn=6`、读不到是 `?`、按字符不按字节、空链也带键）+ 老 150 条 = **154 passed**（run `50992953071`，`TEST_EXIT=0 / EXIT=0`）。
- 下一步（还差一次真机）：在跑测机上按一次 `--self-check` 或托盘「试一下手」，看 `读回链` 那一段——`before=0 → post=6` 说明 6 个字是 `post_text` 投进去的；`post=0 → valueIn=6` 说明是 UIA 之前就有的（上一轮残留）；`keysIn=6 → keys=22` 说明是真键那一路带出来的。**按之前先等主人点头**（12:38 跑完他说过「给我电脑整卡了」）。

## 12-22 补记之三十八：经典记事本不认值模式（`.github/workflows/eyes-value.yml`）

- 开工读数：head `c1ab00e`，按该 sha 读 `.ci/last-check.txt`：`run: 50993711922` / `154 passed; 0 failed` / `TEST_EXIT=0` / `EXIT=0`，`reach.rs` `9EAC8496…`、`selfcheck.rs` `B3198D3A…`；`patch/77`、`patch/78` 已 404。0.4.x 两条（`click`/`fill`、墨圈）都只剩真机证据，而真机要主人的桌面。
- 这一轮不碰主人的桌面，改问跑测机一句：三条路里中间那条（UIA `ValuePattern`）单独跑，写进去的是不是它拿到的那一行？新增 `.github/workflows/eyes-value.yml`（`workflow_dispatch`，另加只在自己路径变动时跑的 `push.paths`；答案写 `.ci/eyes-value.txt`，再由 bot 提交，和 `eyes.yml` 一个走法）。直推提交 `c127d5c`（不走 `patch/` 通道，因为 `patch-apply.yml` 用 `GITHUB_TOKEN` 落地，那种提交不会再触发别的 workflow）。
- 结果（`.ci/eyes-value.txt`，`041aaf3`，跑在 `Microsoft Windows Server 2025 Datacenter`、`session ''`、`id 2`，`notepad pid 9564 hwnd 262666`）：
  - `uia descendants: 2` → `ControlType.Pane class 'Edit' hwnd 66076` 与 `ControlType.Pane class 'msctls_statusbar32' hwnd 66078`；
  - `text area: uia 'Edit' hwnd 66076`；
  - `phase 'value' threw: MethodInvocationException: Exception calling "GetCurrentPattern" with "1" argument(s): "Unsupported Pattern."`；
  - `verdict: pattern no | exact no`。
- 这条读数的意思：经典 Win32 记事本的 `Edit` 控件不暴露 `ValuePattern`，所以 `set_value` 在那类窗口上一定失败、`fill` 一定落到下一路。它不是一处待修的 bug，是一条边界——**「不打扰主人」的那条路只在支持值模式的控件上存在**。
- 对那 6 个字符的意义（推断，未定案）：如果主人那台记事本的正文也是 `Pane` + class `Edit`（11:53 那处修复正是为这类窗口加的），`set_value` 同样走不通，`wa'j'a` 就不可能来自 UIA，只可能来自 `post_text` 或上一轮残留。真机那行 `读回链` 会直接说清：`valueIn` 有读数说明值模式在这台机器上可用；是 `?` 说明它失败、一个字都没写。
- 没动的：`reach.rs` / `selfcheck.rs` 一行没改，`ACCEPTANCE.md` 三档一个字没动，`VERSION` 没动，`shell/**` 没碰（所以 `patch-apply.yml` 那侧的 `shell.yml` 重发不会被连带触发）。
- 顺带一条口径：这条工作流只在自己文件被推时跑，不会在每次代码改动时白跑一次；答案要更新，就再推它一次或手动 dispatch。
- 下一步：真机按一次 `--self-check` 之前仍等主人点头；等到了，那行 `读回链` 就能定案。定案之后如果确认 `set_value` 在经典记事本上不可用，下一个可做的小步是给这类控件补一条 `WM_SETTEXT`（整行一次写、不抢焦点、不动指针），但那是**新的行为**，先有读数再动手。

## 12-22 补记之三十九：窗口消息写得进，但不把文档标脏（`.github/workflows/eyes-text.yml`）

- 开工读数：head `de5d7c05`，按该 sha 读 `.ci/last-check.txt`：`run: 51002920691` / `154 passed; 0 failed` / `TEST_EXIT=0` / `EXIT=0`；`patch/79` 已 404。0.4.x 两条仍只差真机证据。
- 这一轮问的是补记之三十八留下的那条下一步：既然 `ValuePattern` 在经典记事本上不可用，`WM_SETTEXT` 是不是那条不需要前台的替代路？新增 `.github/workflows/eyes-text.yml`，开两个记事本，**第二个占前台**，往第一个的 `Edit`（`FindWindowEx` 拿到的 `hwnd 66072`）发 `WM_SETTEXT`，再用 `WM_GETTEXT` 读回；第二个记事本也读一次做对照。机制照抄 `eyes-value.yml`：`workflow_dispatch` 加只在自己路径变动时跑的 `push.paths`，答案写 `.ci/eyes-text.txt` 由 bot 提交。
- 读数（`.ci/eyes-text.txt`，`3291050`，`Microsoft Windows Server 2025 Datacenter`、`session ''`、`id 2`）：
  - `first notepad: pid 9064 hwnd 131590`、`second notepad: pid 7460 hwnd 66116`、`first text area: Edit hwnd 66072`；
  - `foreground: 66116 | first: False | second: True` —— 目标窗口确实在后台；
  - `before: '' (0 chars)` → `WM_SETTEXT returned 1` → `after: 'Tako 到 Windows' (14 chars)`，`after codes: 84,97,107,111,32,21040,32,87,105,110,100,111,119,115`；
  - `second still: ''` —— 前台那个一个字没动；
  - 第二次写 `abc` 读回 `'abc' (3 chars)`，即整段替换、不是插入；
  - `first title now: 'Untitled - Notepad'` —— **没有**变成 `*Untitled - Notepad`；
  - `verdict: exact yes | replace yes | target in foreground no`。
- 这条读数的意思：`WM_SETTEXT` 能把整行一次写进经典记事本，逐字相同，且不需要那个窗口在前台。代价有两条——**整段替换**（正文非空时会把主人的字一起擦掉，只该用在「空文档或我们自己的残留」上），以及**不把文档标脏**（标题不带 `*`，关上记事本不会提示保存，写进去的字可能悄悄丢掉）。
- 那 6 个字符仍不定案：这条读数只说明「补上这条路之后，它自己不会多字」，不能反推 12:38 那 22 个字是谁写的。要定案还是那一行 `读回链`。
- 没动的：`reach.rs` / `selfcheck.rs` 一行没改（这一轮只量、不接），`ACCEPTANCE.md` 三档没动，`VERSION` 没动，`shell/**` 没碰。
- 自证：`.github/workflows/eyes-text.yml` 推上去后按提交 `1a40c6e2` 读回，blob `0f0eb87e…`、7,025 B；探针自己回的 `.ci/eyes-text.txt` 落在 `3291050`。
- 下一步：把 `WM_SETTEXT` 接成 `set_value` 的兜底——`ValuePattern` 抛 `Unsupported Pattern.` 时取元素的原生 `hwnd`，发一条 `WM_SETTEXT`，再用 `WM_GETTEXT` 读回核对；只在正文为空或是我们自己的残留时用（这件事 `ours()` 已经在管），并想办法让它像手打一样变脏（`EM_SETMODIFY` 或补一条 `EN_CHANGE`，哪个真管用还得在跑测机上量）。单测只能覆盖判定，真效果仍要真机那一次。

## 12-22 补记之四十：`WM_SETTEXT` 接成 `set_value` 的兜底（17:52）

- 三十九量到的那条路，这一轮接进 `fill`。顺序仍是「先不打扰、再打扰」：`post_text`（`WM_CHAR`）→ UIA `set_value`（值模式）→ `set_message_text`（`WM_SETTEXT`）→ 真键 `real_text`。
- `hands.rs`：两处找正文的代码原本各抄一遍（`document_text` / `set_document_value`），这一轮抽成 `text_area(win) -> Option<UiaNode>`——同一个「最大的 `Edit` / `Document`」判据，读和写从此指向同一个控件。新增 `text_area_hwnd(win)`（取元素的 `CurrentNativeWindowHandle`，空句柄当没找到）与 `title_now(hwnd)`（把已有的 `window_title` 露给 `reach`）。
- `reach.rs`：新增 `set_message_text`。先读一次正文（`msgIn`），`may_replace(clear, before)` 不过就直接让给下一路——**整段替换的写不许落在别人的字上**；再过 `text_area_hwnd` 拿句柄，`WM_SETTEXT` 写完紧跟 `EM_SETMODIFY(1)`，最后 `document_text` 读回（`msg`），`took(...)` 判有没有写进。
- 为什么不用 `SendMessage`：它等到目标泵完消息才返回，窗口一卡就把壳一起卡住。改用 `SendMessageTimeoutW` + `SMTO_ABORTIFHUNG`、`MESSAGE_WAIT_MS = 1000`，超时按没写算，往下走真键那条路。`EM_SETMODIFY`（`0x00B9`）在 `windows` crate 里挂在 `Win32_UI_Controls` 后面，本仓库没开这个 feature，按控件 ABI 的定值写在 `reach.rs` 里并注明来源。
- 答案多了 `dirty`：写完读窗口标题，`*` 开头才算应用认下这次改动。三种 `note` 分开说——写进去且标脏 / 写进去但窗口不认（关窗不会提示保存）/ 消息发出去了正文没变。这一条是本轮最不该含糊的地方：三十九量到的「不标脏」意味着字可能悄悄丢，答案里必须能看见。
- 读回链现在能长这样：`before=0 → post=0 → valueIn=0 → msgIn=0 → msg=16`——后一段是消息写，前两段是它顶替掉的两条路。
- 单测只覆盖答案三档（`a_write_the_app_did_not_notice_says_so`）；`WM_SETTEXT` 本身在 CI 上跑不了（`cargo test --bin tako-shell` 不起窗口），真效果仍要真机那一次。
- 没动的：`ACCEPTANCE.md` 三档没动（真机没跑，不能改档），`VERSION` 没动，`selfcheck.rs` 没动，`shell/README.md` 仍故意不改（补丁碰 `shell/**` 会重发预览包，这一轮已经因为源码改动重发了一次，README 那三条等有人点头再清）。
- 补丁走两段而不是一段：`patch/81-message-fallback.patch`（`hands.rs`，4,104 B，apply 提交 `44f429e`）先落，`patch/82-reach-message.patch`（`reach.rs`，8,368 B，apply 提交 `98ac05a`）随后。两段都在干净副本上 `git apply --check` 后才推，推完按提交 sha 读回比 `sha256`（`82` 读回与本机逐字节相同：`0067e2a3…`），apply 后的源码再读回比一次（`reach.rs` `4E8332B1…`、`hands.rs` `9CCD349A…`），CI 的 `.ci/last-check.txt` 里记的也是这两个值。
- 下一步：真机那一行 `读回链` 现在能直接分清「消息写进去的」与「`post_text` 写的」；跑之前仍要主人点头。若真机也读不到 `dirty`，说明经典记事本连 `EM_SETMODIFY` 都不认，那就得在「写进去但不标脏」和「落真键」之间给个取舍，而不是默认前者。

## 12-22 补记之四十一：让跑测机自己跑 `--self-check`，把答案写回仓库（20:08）

- 0.4.x 只剩两条等真机：①`click`/`fill` 在记事本上点得中、填得进；②`point` 墨圈看得见。这一轮环境只有云主机，于是不问主人的桌面，改问 CI 那台 `windows-latest`——它有自己的桌面（补记之三十四量过：1024×768、记事本可见、`WM_CHAR`/`WM_LBUTTONDOWN` 都真动了）。`--self-check` 走的正是「试一下手」那条路（`reach::run` / `ink::show`），它说的话就是这次构建对这两条的答案。
- 新增 `.github/workflows/selfcheck.yml`：checkout → 工具链 → 缓存 →「Ask the hands」（造 `icon.ico`、`cargo build --release`、起 `tako-shell.exe --self-check`、边跑边读 stderr、见 `墨圈` 行就抓两张屏、见 `墨圈已收` 收工、`finally` 把整份日志写进 `.ci/selfcheck.txt`）→「Say it where it can be read」（关键行打 `::notice::`）→「Put the answer back in the repo」（`gh api` 推回 main）。
- 七跑才通（`b95fc25`→`0094511`→`348d05d`→`ac184f1`→`add97a5`→`e51dde0`→`14ab4e4`）。两个真原因各咬掉几跑：**一是**这个 job 的 `git push` 一直被拒（本地 commit 成、远端没有），而同 token 的 20 秒探针 `gitprobe.yml` 一次推成功（run `51048995748`，`push works: exit=0`）——不是权限，是这个 job 的 git 状态，于是绕开 git 走 contents 接口；**二是**把 20 万字节截图 base64 成 27 万字符塞进 `gh api -f`，撞上 Windows 命令行 32 KB 上限，`gh` 一句话不留就 exit 1，改 `$json | gh api --method PUT … --input -` 才落。中途还学到两条：别的进程开着 stderr 时要用 `FileShare::ReadWrite` 才读得到（`ReadAllText` 抛 `being used by another process`，第四跑起「Ask the hands」稳定 success）；`::error::` 与 `::notice::` 是唯一能在红跑页上看见原因的地方。
- run `51051978592`，Success，6m 02s。落到 main：`.ci/selfcheck.txt`（含整段 `cargo build` 输出）、`.ci/selfcheck.png`（202,252 B）、`.ci/selfcheck-ring.png`（204,578 B，墨圈还挂着的那一帧）。`.ci/selfcheck-ring2.png` 在跑测机上生成了但没进回传清单（main 上 404），下一轮补进清单或不再抓。
- 照抄 stderr：`单实例：第二下双击自己退了`；`记事本 hwnd=66104 app=notepad title="tako-selfcheck.txt - Notepad" 768x519`；`填之前正文读不到（这个窗口不给读）`；`墨圈 764x449 @ (158, 201) visible=true 上屏 111 ms 前`；`fill 路数=postMessage 读回链=before=? → post=?`；`墨圈已收 visible=false 在屏上挂了 900 ms（从请求算 909 ms）`；`手卡在第 3 步：圈画了、点中了，字没进去（字符已投递，是否生效看这一步的前后两帧）`；`气泡 320x92 @ (704, 398)`、`章鱼 180x180 @ (832, 498)；气泡在它上方，缝 8 px 正好，中心偏 -58 px`。
- 分量：**②墨圈**——`visible=true`、挂了 900 ms 才收、截屏入库，这是「真 Windows 桌面上看得见」的第一份可复核证据（之前只有 12-21 真机一句 `visible=true`，仓库里没图）；代码侧（`transparent`/`decorations:false`/`alwaysOnTop`/`skipTaskbar`/`set_ignore_cursor_events(true)`）早齐，这一条的代码缺口是零。**①`click`**——`手卡在第 3 步` 本身是证据：找记事本、画圈、点中正文都过了。**①`fill`**——`读回链=before=? → post=?` 与「这个窗口不给读」说明这台跑测机的记事本正文读不出来，`fill` 只能落到 `postMessage`；**「填得进」这半截跑测机答不了**，而且它和 12:38 主人那台不是同一个东西（主人那台读回 22 字）。
- `中心偏 -58 px` 是贴右边缘被夹出来的（章鱼 `x=832`、气泡 320 宽，理想左沿 762，屏上只留到 704），与 `ROADMAP` 五那条「横向 87 px」同源，等主人拍板。
- 没动的：`shell/` 一字未改（`check.yml` 一直绿），`VERSION` 没动，`ACCEPTANCE.md` 三档一字未改（跑测机不是主人的桌面，凭证仍要真机那一次），`ROADMAP.md` 没动。
- 下一步：给自检一个「读得回来」的靶子——跑测机记事本不给读时，自检自己开一个普通 `Edit` 窗口当第二个靶；或在 `fill` 的答案里把「读不到，等于没验」写明。真机那行 `读回链` 仍是 0.4.x ① 的最终凭证，跑之前要主人点头。

## 12-22 补记之四十二：读不到时换一种读法——`WM_GETTEXT` 当 UIA 文本模式的替补（20:38）

- 上一轮留下的缺口很具体：跑测机的经典记事本不给 UIA 文本模式（`Unsupported Pattern.`），于是 `document_text` 一律返回 `None`，日志写「这个窗口不给读」、`读回链` 全是 `?`。`None` 在下游被当成「空的」：`may_replace` 拿它判能不能整段替换、`ours()` 拿它判断是不是自己留下的字、`fill` 的读回链拿它判到底写进去没有。结果是这台机器上 `fill` 永远只能报「字符已投递」，验收答不了。
- 改法只有一处（`hands.rs`）：`document_text` 先走 UIA 文本模式（原逻辑原样挪进 `text_pattern_text`），拿不到就问控件自己的 `WM_GETTEXT`——`WM_GETTEXTLENGTH` 量长度、再按长度取正文，两步都用 `SendMessageTimeoutW` + `SMTO_ABORTIFHUNG`、上限一秒，与 `fill` 的写同一个耐心。拿到的正文与 UIA 那条是同一个控件（`text_area_hwnd` 用 UIA 找元素、不认 class 名），只是换了个问法。
- `Some("")` 与 `None` 仍是两个答案：空文档是「可以写」的，读不到的才是「不可以」。`WM_GETTEXT` 把「零个字」和「没回话」压成同一个值 0，这里按空文档读——真正不回话的窗口由每一条写路径自己的超时兜住，没有一处把这个读当成「字到了」的证据。
- 这一轮的读数（run `51057986270`，与上一轮同一台跑测机、同一份 release 壳）：
  - `填之前正文 0 个字：（空）` —— 上一轮这里是「读不到」。
  - `fill 路数=uia 读回链=before=0 → post=0 → valueIn=0 → value=16` —— 值模式这次真的写进去了，最后一段读回 16。
  - `填之后正文 16 个字：84,97,107,111,32,21040,32,87,105,110,100,111,119,115,32,20102` —— 逐位是 `Tako 到 Windows 了`。
  - `手过得去：圈画了、点中了、16 个字填进去了。记事本里该多一行“Tako 到 Windows 了”` —— 气泡第一次在跑测机上说“过得去”。
  - `墨圈 764x449 @ (158, 201) visible=true`、挂了 901 ms 后 `visible=false`。
- 顺带把上一轮漏传的 `.ci/selfcheck-ring2.png` 补进回传清单；回传从 `gh api` 换成 `Invoke-RestMethod`（`gh` 那句在文件已存在时把 sha 查空、于是 PUT 撞 409，报错还只说 `does not match`），三张图与日志现在都落。
- 没动的：`VERSION` 没改，`ACCEPTANCE.md` 三档一字未改（跑测机不是主人的桌面，那一栏的凭证仍要真机），`reach.rs`/`selfcheck.rs` 没动（这一轮只改读，不改写路线），`ROADMAP.md` 没动。单测数不变（155）：`WM_GETTEXT` 本身在 `cargo test --bin tako-shell` 里跑不起来，判定靠跑测机那一轮。
- 下一步：主人那台 12:38 的 22 字（`LINE` 只有 16 字，多出来的 6 个字符）仍只有真机能定案——现在跑测机给了一份「16 个字、逐位对上」的对照，真机再跑一次就能看出差在哪一段（`读回链` 会指出是 `post` 还是 `value` 写进去的）。

## 12-22 补记之四十三：第二次 fill 问出了答案——它换了一条路，把字往已有的十六个字后面打（21:05）

上一轮加的 `再填一次` 一直没出现，原因不在代码：workflow 读到 `墨圈已收` 就 `break`，400 ms 后 `Stop-Process`，问题落在被砍掉的最后半秒里。这一轮两处动，都不碰写入路线：

- `patch/88`（`selfcheck.rs` 42,912 B）：把第二次 `fill` 挪到 `墨圈已收` 之前。圈的收官行是这份检查自己的句号，要说的都得排在它前面。
- `selfcheck.yml`（13,434 B）：收尾条件从「见到 `墨圈已收`」改成「`再填一次` 和 `墨圈已收` 都见到」，否则下次再有人在收尾前加一句，又被同一个 `break` 砍掉。

读数（selfcheck run `51062141739` Success；check run `51062141431` `155 passed`）——`check ran 15.3 s: ring=True done=True exited=False`，整段现在都在 `.ci/selfcheck.txt` 里：

- `填之前正文 0 个字：（空）`
- `fill 路数=uia 读回链=before=0 → post=0 → valueIn=0 → value=16`、`填之后正文 16 个字`
- `再填一次 ok=true 路数=sendInput 读回链=before=16 → post=16 → valueIn=16 → msgIn=16 → keysIn=16 说明=主人接手了，打了 4 / 16 个字就停手`
- `墨圈已收 visible=false 在屏上挂了 900 ms（从请求算 908 ms）`
- `手过得去：圈画了、点中了、16 个字填进去了。记事本里该多一行“Tako 到 Windows 了”；单实例：第二下双击自己退了` —— 那句总结这次也进了日志，因为收尾不再砍尾巴。

两个新事实，都还没定案到「是不是主人那台 12:38 多出 6 个字的原因」：

1. **同一句话填第二遍走的是另一条路。** 第一遍是 `uia`（`set_message_text`），第二遍是 `sendInput`（`real_text` 逐字按键）。原因是路线的门槛：`set_value` 与 `set_message_text` 都只在空文档上写，`post_text` 的 `WM_CHAR` 被经典记事本丢掉，于是落到真按键——也就是「往已有文字上填」今天的行为是**往后接**，不是拒绝。主人那台多出的 6 个字符，这条路是嫌疑之一。
2. **`主人接手了` 是误报。** 跑测机上没有人。`reach.rs::own_excluded` 在自己刚发过键时，把 `GetLastInputInfo` 那条「最后输入」算成主人的手（`own_age` 接近 0 → `taken_over` 成立）。后果不只是这一行日志：真的用起来，任何超过 4 个字的 `fill` 都会在第 4 个字停下来说「主人接手了」；而这次 `post=16` 说明那 4 个字也没落进文档（落在别处或没进输入焦点）。

没动的：`VERSION`、`ACCEPTANCE.md` 三档一字未改、`reach.rs`、`ROADMAP.md`。单测仍 `155`。

下一步：先修 `taken_over` 的误报——「最后一条输入是不是我们自己发的」要和「主人闲了多久」分开算，自家按键不能当成接手；修完再看第二遍 `fill` 该拒绝还是该接上，那时才轮到 `ACCEPTANCE` 那两行改字。

## 12-22 补记之四十四：把「最后一条输入是我们发的」和「主人回来了」拆开（21:48）

上一轮在跑测机上读到 `再填一次 … 说明=主人接手了，打了 4 / 16 个字就停手`，而跑测机上没有人。原因在 `reach.rs` 的一处概念混用：`own_excluded` 回答的是「这个桌面安静了多久」，自家刚发的那一发就是起点，所以答案≈0；而 `taken_over` 拿同一个数字去回答另一个问题「主人回来了吗」——自家按键当然不是主人。

这一轮只改这一处判断，不碰三条写入路线：

- `owner_input(age, own_age, grace)`：`own_age > age + grace` 才是别人的输入。`own_excluded` 改成调它，等待那边的语义一字不变。
- `owner_back(idle, ours)`：`!ours && idle < TAKEN_OVER_MS`。逐字打字时只认主人的输入。
- `Gate` 多一位 `ours`，由 `sample` 每次填：记录到的那一条如果就是我们的发送，`ours = true`；指针在 300 ms 内动过，`ours` 一律清成 `false`（动了鼠标的是人，不该被键盘那条盖掉）。
- `taken_over` = `sample()` 取安静时长 + `last_was_ours()`。

新增 2 条单测：`a_fill_does_not_stop_on_its_own_keys`（自家键 0 ms 不停、别人 0 ms 停、299 ms 停、300 ms 不停）、`our_own_send_is_not_the_owner`（同一组数，`own_excluded` 仍返回 `own_age`，`owner_input` 返回 false）。老 155 条不动。

`157 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`（run `51072778148` Success，apply 提交 `f4780882`，`patch/90` 5,220 B 已消费，`reach.rs` `7152B3A4…` 与本地逐字节相同）。

没动的：`VERSION`、`ACCEPTANCE.md` 三档一字未改、`ROADMAP.md`、`selfcheck.rs`、`selfcheck.yml`。

下一步：在跑测机上跑一次 `--self-check` 看第二遍 `fill` 是不是打满 16 个字（`再填一次` 那行的 `chars` 与 `post` 该是 16 与 32）。要让它跑起来得改 `selfcheck.yml`（GITHUB_TOKEN 的提交不触发 workflow），那一份 13,434 B 要整份推，单独一轮做。

## 12-22 补记之四十五：跑测机上按了一次，0.4.x 的两条都看见了（22:44）

读数卡在开关上：`selfcheck.yml` 只在自己被改或被派发时才跑，重跑就得把 13,434 B 的 workflow 整份推回来。这一轮先把开关做便宜，再按了一次。

- 新增 `.github/workflows/selfcheck-ask.yml`（2,142 B）：`push` 到 `selfcheck-ask.txt` 就 `gh workflow run selfcheck.yml --ref main`；那一行字说明这次问什么，打在 run 页的 `::notice::` 上。以后重跑只改这一行。
- 提交 `9bcb42c`：ask run `51084802305` → 自检 run `51084903553`（都 Success，`BUILD_EXIT=0`、`check ran 14.3 s: ring=True done=True`），日志与三张图落在 `318a355` 的 `.ci/`。

照抄 stderr：`fill 路数=uia 读回链=before=0 → post=0 → valueIn=0 → value=16`；`再填一次 ok=true 路数=sendInput 读回链=before=16 → post=16 → valueIn=16 → msgIn=16 → keysIn=16 → keys=32 说明=真键鼠打完，正文已读回核实：那行字在里面`；`墨圈 764x449 @ (28, 71) visible=true`、收 901 ms。

三件事落定：「主人接手了」没再出现；第二遍 `fill` 打满 16 字（`keys=32` 是两遍之和）；墨圈看得见——`selfcheck.png` 里正文是两遍「Tako 到 Windows 了」、光标 `Ln1 Col33`，`selfcheck-ring.png` 里圈四边在上 72–73、下 517–518、左 29–30，都在报出的矩形里 1–3 px。

文档一起改：`ACCEPTANCE.md` 的 `point`、`step` 一半 → **能用**；`fill` 仍一半，缺口换成 12-22 12:38 VIBEBOOK 开着中文输入法多出的 `wa'j'a` 六个字符（跑测机 US 键盘复现不出来，属 `ROADMAP.md` 第 8 条）；`ROADMAP.md` 第 6、7 条与「等这 6 个字符查清再走」一并改准。

没动的：`VERSION`、`reach.rs`/`selfcheck.rs`/`ink.rs`、`shell/**`（不触发预览重发）。单测仍 `157`（run `51084802439`）。

下一步：IME 开着时按一次 `--self-check` 看 `wa'j'a` 落在 `读回链` 哪一段——只能在主人那台走；在那之前读 `asr` 的 `imeHoldsPunctuation`/`openClipboard`，把「输入法开着改走剪贴板」的判据写清。

## 12-22 补记之四十六：填字成功的判据从「长了」改成「正好是这句话」（23:45）

12:38 在 VIBEBOOK 上，16 个字符的一句话读回 22 个（前面多出 `wa'j'a`），答案却是「正文已读回核实：那行字在里面」。原因不在谁少写了一个判断，而在判据本身：`reach.rs::took()` 不清空文档时只问 `after > before`——只要长了一个字符，就算这一行进去了。长了多少、长出来的是什么，没人问。

这一轮只改这一处判断（`shell/src-tauri/src/reach.rs`，`patch/94` 12,525 B）：

- 新增 `Landed` 五档：`Nothing`（一字未动）、`Whole`（正好这句话）、`Short(n)`（少 `n` 个）、`Over(n)`（多 `n` 个）、`Unread`（读不回来），配一个纯函数 `landed_chars(before, after, text)` 按字数对齐。
- `took()` 的含义收窄成「正好是这句话」：不清空时要求增长的字数等于这句话的字数；清空过的那条仍看尾部（旧文档删掉后正文可以更短，尾部才是答案）。
- `post_text` 那条路不再「长了就 `verified`」：`Whole` 才算，`Short`/`Over` 直接回一个 `verified: false` 的答案并说明多/少几个字符——**不再往下走**，因为半句话已经在文档里，再整句打一遍会留下三份。
- 真键那条约 `keys` 的答案同样按五档措辞（`wait_took` 返回 `Landed`）：多出来的字不再被说成「那行字在里面」。
- 新增 2 条单测：`a_document_that_grew_more_than_the_line_is_not_a_fill`（把 `before=0 → after=22`、`text=16` 那组真实读数钉成 `Over(6)`，并证明老的 `grew_by` 在同一份读数上会放行）、`a_line_that_landed_off_by_a_few_characters_says_how_many`（两种「差几个字」的措辞、投递那条路的措辞、读不回来不冒充核实）。老 157 条不动。

自证：`cargo check --tests --target x86_64-pc-windows-msvc` 0 error（`icons/icon.ico` 按 `shell.yml` 那套用 `docs/assets/icon.png` 现造 25,779 B，`llvm-rc` 仍是只写占位 `.res` 的壳脚本），53 条警告里没有一条在 `reach.rs`。单测要 Windows 才跑得起来，CI 是裁判。

没动的：`VERSION`、`ACCEPTANCE.md` 三档、`ROADMAP.md`、`selfcheck.rs`、`hands.rs`、`ink.rs`。

下一步：在主人那台开中文输入法按一次 `--self-check`——现在日志会直接说「多 6 个字符」，那 6 个字落在 `读回链` 的哪一段也就一并有了；据此再决定第 8 条的剪贴板通路怎么接（先读 `asr` 的 `imeHoldsPunctuation`/`openClipboard`，不动代码）。

自证里那条错：新单测的第一版把「正文里已有一遍、再接一遍」写成 `Over(16)`——增长正好是一句话，其实是 `Whole`。CI 首跑（run `51099636408`，`158 passed / 1 failed`）就红在它，改成「从空文档起读回 32 个 → `Over(16)`」，另补一条「接上第二遍 → `Whole`」把两种情形分开。

## 12-23 补记之四十七：填进去之前，先看一眼输入法（00:51）

12:38 那 6 个字符（`wa'j'a`）到现在还没查明从哪来，但上一轮之后它至少不会再被说成「那行字在里面」。这一轮补的是它**为什么会来**的那一半：这个窗口上挂着的输入法，现在是不是正在吃字。

改的只有 `shell/src-tauri/src/reach.rs`（`patch/98` 7,481 B）：

- 新增 `Ime` 三档：`Absent`（布局上没有输入法，或窗口不给输入上下文——字原样进去）、`Direct`（有输入法，停在它自己的英文档——字和标点原样进去）、`Composing`（有输入法且正在转换——发出去的字是它的输入，不是文档的）。
- 判据抽成纯函数 `ime_from(lang, context, conversion)`：只有布局是中文（PRC `0x0804` / 台湾 `0x0404`）、日文 `0x0411`、韩文 `0x0412` 时才往下问；`conversion & IME_CMODE_NATIVE` 才是「转换中」。窗口读不到上下文就答 `Absent`——一次没读成的猜想不许改填字的路。
- `ime_state(win)` 读两处：布局问窗口所属线程（`GetWindowThreadProcessId` → `GetKeyboardLayout`），输入上下文问窗口自己（`ImmGetContext` / `ImmGetConversionStatus` / `ImmReleaseContext`）。三支都手写 `extern`，`imm32` 用 `#[link]` 直接链，不为它开一个新 feature。
- `fill()` 在字进去**之前**读一次（等答案回来，这几样已经在同两行日志后面了），把结果接在读回链末尾，并写进答案的 `ime` 键。`stage()` 因此拆出 `stage_word()`：计数和词共用一条链的拼接，老输出一字不差（`before=? → post=4` 那条老单测仍过）。
- 新增 2 条单测：`only_a_composing_ime_on_a_far_east_layout_takes_the_characters`（四个断言：中文档→`Composing`、英文档→`Direct`、不给上下文→`Absent`、英语布局→`Absent`）、`the_ime_reading_is_the_last_link_of_the_trail`（链尾那一段的写法，含「一条路都没走成也要在」）。老 159 条不动，现 161 条。

自证：Linux 上 `cargo check --tests --target x86_64-pc-windows-msvc` 0 error（这一轮先撞出一处：`win.hwnd.0` 在这个版本里是 `*mut c_void` 不是 `isize`，补一个 `as isize`；`icons/icon.ico` 与 `llvm-rc` 仍是老配方）。单测要 Windows 才跑，CI 是裁判：run `51113355686`（apply 提交 `16e0a0e`）`161 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。

跑测机上真跑了一次（`selfcheck-ask.txt` 改一行派发，run `51114143783`、提交 `3f5fc9e`）：

```
fill 路数=uia 读回链=before=0 → post=0 → valueIn=0 → value=16 → 输入法=无
再填一次 ok=true 路数=sendInput 读回链=before=16 → post=16 → valueIn=16 → msgIn=16 → keysIn=16 → keys=32 → 输入法=无
手过得去：圈画了、点中了、16 个字填进去了。
```

这一截读数在真桌面、真记事本上打得出来、也没误报（英语布局就该是「无」）。它同时说明跑测机答不了 12:38 那件事：那台的输入法**不在**这条链上。主人在自己那台按一次 `--self-check`，这一截会直接写成「转换中」或「英文」，`wa'j'a` 落在「字之前 / `keys` 那一步」也就分得清了。

没动的：`VERSION`（0.4.0）、`ACCEPTANCE.md` 三档（`fill` 仍一半）、`ROADMAP.md`、`selfcheck.rs`、`hands.rs`、`ink.rs`。

下一步：读一次主人那台的读数再定第 8 条（剪贴板第三通路）怎么接——顺序是 `asr` 的 `imeHoldsPunctuation` / `openClipboard` 先读、判据写清，再动代码；若那台报的是「英文」，说明 6 个字不是 IME 吃的，得回头查 `post_text` 那条路。

## 12-23 补记之四十八：输入法在转换中，就不按真键（01:46）

上一轮把「输入法在干什么」读出来了，但它只是链尾的一段字，没人用它。这一轮让它挡一次：

- `fill_in` 多收一个 `ime`。三条后台写入路（`post_text` 的 `WM_CHAR` → UIA `set_value` → `WM_SETTEXT`）跑完、正文没动、`dropped` 已记下之后，先问 `keys_are_the_imes_input`：`Composing` 就停手，`Direct` / `Absent` 照原样去按真键。
- 判据只有一条：`SendInput` 交给窗口的是**按键**，中文档输入法先把它当自己的输入，12-22 12:38 那 16 个字读回 22 个（多出 `wa'j'a`）就是这条路上会发生的样子。`WM_CHAR` 交给窗口的是**字符**，暴露面不同，所以没一并禁掉——它仍在嫌疑里，但不动它；`Ime` 的文档注释按这个分寸重写了一遍（原来那句把两条路说成同一回事）。
- 停手是一条正式的答案，不是异常：`ok: true`、`method: "none"`、`verified: false`、`stoppedBy: "ime"`（主人的 `"user"` 仍是 `"user"`）、`note` 为「三条后台写入路都试过了，正文没动；这个窗口的输入法在转换中，真键会被它当成自己的输入，没往里打——先把输入法切到英文再让我填」（连点都没点上时没有前半句）。`selfcheck` 的气泡 `verdict` 读的是 `verified` 与 `note`，所以那台机器上会报「手卡在第 3 步（…转换中…）」，不会报成「手过得去」。
- 读回链末尾多一截 `停手=输入法在转换中`，紧挨着 `输入法=转换中`：看日志一眼能分清是「读数说转换中」还是「因此停手」。
- 两条单测：`only_a_composing_input_method_stops_the_keys`（三档各一次，`Direct` / `Absent` 不许停）、`a_fill_that_stopped_at_the_input_method_is_not_a_fill`（`ok` 真而 `verified` 假、`stoppedBy` 是 `ime`、`method` 是 `none`、点都没点上时不许带「三条后台路」那句）。`161` → `163 passed`。

这一轮的取舍要写明：主人那台若真是「转换中」，结果从「填进去了但多六个字」变成「一个字没往里打，并说清原因」。前者脏了正文，后者只脏一次操作——`fill` 在 `ACCEPTANCE` 里仍是「一半」，两种结果都不算过，但后者不改主人的文档。改动只在一个分支上生效（`Ime::Composing`）；跑测机读数是 `无`，那里行为逐字不变，所以这一轮没有新的真机读数，只有单测和 CI。

没动的：`VERSION`（0.4.0）、`ACCEPTANCE.md` 三档、`ROADMAP.md`、`selfcheck.rs`、`hands.rs`、`ink.rs`。

下一步：仍等主人那台一次 `--self-check`，但那一行现在直接给结论——若日志写 `… → 输入法=转换中 → 停手=输入法在转换中`、气泡说卡在第 3 步，6 个字就落在真键这条路上，第 8 条（`IME 判定 + 剪贴板第三通路`）该先把 `asr` 的 `imeHoldsPunctuation` 读一遍，写清「填之前把窗口的输入法切到英文档、填完还原」的判据；若是 `输入法=英文`，说明 6 个字不是 IME 吃的，回头查 `post_text`。

## 12-23 补记之四十九：自己开的那个记事本，跑完自己关（02:57）

上一轮把「输入法在转换中就不按真键」做完了，但它只在那台机器上才有读数；这一轮回到 12:38 那句「给我电脑整卡了」里唯一还没人管的那一件：桌面上留下的记事本是自检自己开的，谁都不关它。

`notepad()` 原来写的是 `let _ = opened.spawn();`——进程句柄当场丢掉，之后没有任何东西能把它收走。跑测机上是 `selfcheck.yml` 收尾时 `Get-Process notepad | Stop-Process` 兜着，所以从没暴露；主人那台是从托盘按的，没有这层兜底，按一次就多一个窗口。

改的只有 `shell/src-tauri/src/selfcheck.rs`（`patch/102` 7,986 B）与 `.github/workflows/selfcheck.yml`：

- `notepad()` 返回 `Picked { win, started }`：`win` 是它工作的窗口，`started` 只有自检自己起的那份进程才有（`target()` 直接找到主人已经开着的记事本时是 `None`）。
- `walk` 在 `再填一次` 那行之后 `sleep(NOTEPAD_SHOT_MS = 900)`，再 `eprintln!("… 记事本 {}", close_ours(started))`。
- `close_ours` 用 `kill` + `wait`，不是 `WM_CLOSE`：那一刻正文里是自检自己打的那 16 个字、文档是脏的，关窗会弹「是否保存」给主人——为一个他从没要过的临时文件。自己起的进程、自己起的临时文件，是这里唯一可以不问就停的东西。答话三档：「自己开的那个已关（{status}）」、「已发停止，等不到它退（{e}）」、「没能关掉（{e}）」；`started` 为 `None` 时写「没开新的：主人自己开的一个也没碰」。
- 那 900 ms 是为截图留的。CI 里「字填进去了」的凭证是 `.ci/selfcheck.png`，原来在日志收尾后 400 ms 拍；记事本一关，照片里就只剩桌面。所以 `selfcheck.yml` 多了 `$doneShot`：看见 `再填一次` 就拍一次，收尾那张只在没拍到过时才补（比如手停在第 3 步、或记事本没起来）。这一行也必须排在 `墨圈已收` 之前拍——那个 job 读到它就把壳停掉。
- 两条单测：`a_notepad_this_check_did_not_open_is_left_alone`（主人的窗口不许关，答话里不许出现「已关」）、`the_notepad_this_check_started_is_stopped_and_waited_for`（真起一个 `cmd /c ping` 的子进程，`kill` + `wait` 要拿到状态——「发了信号」不算关掉，正是这一条让桌面上不会留两个记事本）。`163` → `165 passed`。

一处流程事实，记在案上：把 `selfcheck.rs` 与 `.github/workflows/selfcheck.yml` 放在**同一份** patch 里推，apply 没落（`patch/102` 还在仓库里、`selfcheck.rs` 一个字节没动）；同一份删掉 workflow 那半、只留 Rust，75 秒内 apply 成功并派发 check。推测是 `GITHUB_TOKEN` 推不动 workflow 文件（**未核实**：这一小时匿名 API 打满 403，没读到那份 run 的日志）。现在的做法是 workflow 文件用连接器直写（`f37b2c61`），Rust 走 `patch/`。

自证：Linux 上 `cargo check --tests --target x86_64-pc-windows-msvc` 0 error（`icons/icon.ico` 与 `llvm-rc` 仍是老配方；这一轮撞出一处——`Picked` 的字段原名 `ours` 与同文件里的函数 `ours(words)` 重名，`!ours(words)` 被当成调用局部变量，改字段名为 `started`）；CI run `51140261691`（apply 提交 `f90413e`）`165 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`；`selfcheck.yml` 直写后本地 `yaml.safe_load` 能解析，跑测机自检 run `51141013729` 真跑了一遍，读数在 `.ci/selfcheck.txt`（写回 `b482c45`）：

```
Tako self-check: 记事本 hwnd=66170 app=notepad title="tako-selfcheck.txt - Notepad" 768x519
Tako self-check: 再填一次 ok=true 路数=sendInput 读回链=before=16 → post=16 → valueIn=16 → msgIn=16 → keysIn=16 → keys=32 → 输入法=无 说明=真键鼠打完，正文已读回核实：那行字在里面
Tako self-check: 记事本 自己开的那个已关（exit code: 1）
Tako self-check: 墨圈已收 visible=false 在屏上挂了 900 ms（从请求算 905 ms）
Tako self-check: 手过得去：圈画了、点中了、16 个字填进去了。记事本里该多一行“Tako 到 Windows 了”；单实例：第二下双击自己退了
done line at 12.4 s — shooting
check ran 13.3 s: ring=True done=True exited=False
ring-shot: yes  done-line: yes  failure: none
```

这一轮第一次让「关掉自己开的那个」这件事在真 Windows 桌面上走到尽头，并且那张凭证图没有丢：新的 `.ci/selfcheck.png` 里正文还是两遍「Tako 到 Windows 了」、光标 `Ln1 Col33`（拍在关之前），日志随后才写「已关」。跑测机上还有一个不能算数的地方：那个 job 自己也会 `Stop-Process notepad`，所以「真没了」这件事在跑测机上分不清是谁干的；能证明我们这条路的只有那行 `已关（exit code: 1）` 与那条真起子进程的单测。

没动的：`VERSION`（0.4.0）、`ACCEPTANCE.md` 三档（`fill` 仍一半）、`ROADMAP.md`、`reach.rs`、`hands.rs`、`ink.rs`。主人的文档仍然一个字节不碰——`ours(words)` 那条判据没动，别人的正文照旧只描述不写入。

下一步：`fill` 仍等主人那台一次 `--self-check`（现在按一次不会再留一个记事本）；那行读数一到，第 8 条按 `imeHoldsPunctuation` / `openClipboard` 把「填之前切英文档、填完还原」的判据写清再动代码。

## 12-23 补记之五十：读数要留得下来（03:50）

托盘按一次「试一下手」，那个进程没有控制台。`windows_subsystem = "windows"` 让 stderr 无处可去，而气泡说一句就收（这一轮它是 102 个字、停 8.6 秒）。12:38 那次之所以还能查，是因为它跑在带控制台的入口上；主人从托盘按的那条路，读数当场就没了——而取输入法读数要走的正是那条路。

改法只有一处出入口：这个文件里 20 处 `eprintln!` 全部换成 `note!`——宏先 `format!` 一次，然后同时写 stderr 与文件，两处措辞不会漂。文件是 `%LOCALAPPDATA%\Tako\selfcheck.log`（`log_path()` 取环境变量，`append_line()` 建目录、追加一行），每次跑先落一个空行加一行 `=== 2026-12-23 03:20:15 ===`：一小时按两次才分得清哪个读数是新的，`std` 没有日期格式化，这一行直接问 Windows（`GetLocalTime`，照 `reach.rs` 的老样子手写 `extern "system"` 与 `#[repr(C)] struct RawTime`，不新增 crate）。写不进去就只是这一行不留下，press 仍以气泡结束——日志不能变成自检的新失败点。气泡末尾多一句「读数写在 `%LOCALAPPDATA%\Tako\selfcheck.log`」，这个地址短到能直接粘进资源管理器的地址栏。

三条新单测（165 → 168）：两次跑之间留得下分隔（真写一个文件再逐行读回，`the_log_keeps_one_run_apart_from_the_next`）、日志打不开不算答案也不算崩（`a_log_that_cannot_be_opened_is_not_the_checks_answer`）、时间戳的形状（`the_stamp_has_the_shape_of_a_date`，19 个字符、14 个数字、月 1–12、日 1–31）。

自证：Linux 上 `cargo check --tests --target x86_64-pc-windows-msvc` 0 error（`icons/icon.ico` 与 `llvm-rc` 老配方）；CI run `51152595778`（apply 提交 `6f6befb`）`168 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`；跑测机自检 run `51153198670`（`selfcheck-ask.txt` 换一行派发，读数写回 `b04c57b`）：

```
=== 2026-12-22 19:49:24 ===
Tako self-check: 单实例：第二下双击自己退了
Tako self-check: 记事本 hwnd=66136 app=notepad title="tako-selfcheck.txt - Notepad" 768x519
Tako self-check: 墨圈 764x449 @ (158, 201) visible=true 上屏 112 ms 前
Tako self-check: fill 路数=uia 读回链=before=0 → post=0 → valueIn=0 → value=16 → 输入法=无
Tako self-check: 再填一次 ok=true 路数=sendInput 读回链=before=16 → post=16 → valueIn=16 → msgIn=16 → keysIn=16 → keys=32 → 输入法=无 说明=真键鼠打完，正文已读回核实：那行字在里面
Tako self-check: 记事本 自己开的那个已关（exit code: 1）
Tako self-check: 墨圈已收 visible=false 在屏上挂了 900 ms（从请求算 908 ms）
Tako self-check: 手过得去：圈画了、点中了、16 个字填进去了。记事本里该多一行“Tako 到 Windows 了”；单实例：第二下双击自己退了；读数写在 %LOCALAPPDATA%\Tako\selfcheck.log
气泡 102 字：逐字 55 ms ＋ 8 个停顿 × 180 ms ＝ 写 7050 ms；停 8650 ms
ring-shot: yes  done-line: yes  failure: none
```

那一行 `=== 2026-12-22 19:49:24 ===` 是跑测机自己的本地时间——那台机器在 UTC 上，所以它比主人那台的钟慢八小时，不是时间算错。气泡从 22 字（提示）长到 102 字，写 7050 ms、停 8650 ms，一句没截。

没动的：`VERSION`（0.4.0）、`ACCEPTANCE.md` 三档（`fill` 仍一半）、`ROADMAP.md`、`reach.rs`、`hands.rs`、`ink.rs`、`selfcheck.yml`。行数、字数、路线都没变，只是这些读数现在落得下来。

不算进去的那一处：跑测机的 job 不读那个日志文件——「文件真的写成了」这件事在 Windows 上由 `append_line` 那条真写真读的单测兜着，托盘按一次的效果仍要主人那台按过才算数。

下一步：`fill` 仍等主人那台按一次「试一下手」（或 `tako-shell.exe --self-check`）——按完 `%LOCALAPPDATA%\Tako\selfcheck.log` 最后一段就是那行 `读回链=… → 输入法=…`；读数一到，第 8 条按 `asr` 的 `imeHoldsPunctuation` / `openClipboard` 把「填之前切英文档、填完还原」的判据写清再动代码。

## 12-23 补记之五十一：「无」有四种说法（04:52）

- 读回链以前只写 `输入法=无`，三种很不一样的桌面读出来一模一样：英语布局、中文布局但窗口不给输入上下文、上下文在手却读不出状态。12:38 那台多出的 6 个字符恰好落在这三种里的某一种，而日志分不出是哪一种。
- `reach.rs` 的 `ime_state` 现在返回 `ImeRead { ime, detail }`；`ime_detail(lang, context, conversion)` 把布局号与窗口给回的东西拼成一句，接在读回链末尾，答案多一个 `imeDetail` 键（`ime` 键不变，还是那三个词）。
- 四种句子：`布局=0x0409，不是远东布局` / `布局=0x0804，窗口不给输入上下文` / `布局=0x0804，上下文在手但读不出状态` / `布局=0x0804，转换=0x0001`。
- 行为一字未改：`keys_are_the_imes_input` 仍只认 `转换中`，括号里的读数是给人看的，不参与任何一条填字路线的判断。
- 跑测机读数（run `51165299542`）：`fill 路数=uia 读回链=before=0 → post=0 → valueIn=0 → value=16 → 输入法=无(布局=0x0409，不是远东布局)`；第二次 `再填一次` 那条同样以 `输入法=无(布局=0x0409，不是远东布局)` 收尾，16 个字照样读回。
- 单测 168 → 169（`a_flat_no_says_which_desk_it_was`：四档文案逐字对上，且三档「无」互不相同）。
- 没动：`VERSION`、`ACCEPTANCE.md` 三档、`ROADMAP.md`、`hands.rs`、`ink.rs`、`selfcheck.yml`。

下一步：主人那台按一次「试一下手」，日志里那句话现在是 `输入法=无(布局=0x0804，…)` 还是 `输入法=转换中(…)`，一眼就能定 12:38 那 6 个字符的来路。

## 12-23 补记之五十二：输入法停下时，气泡只说那句话（05:52）

- 主人那台按下「试一下手」，若目标窗口的输入法在转换中，`fill` 会停手（01:46 那条守卫）。停手之后气泡说什么，以前没人看过：`verdict` 没有这一档，答案落到「手卡在第 3 步：字没进去（<`fill` 的 note>）」——九十来个字，其中「先把输入法切到英文再让我填」排在最后一句。
- 现在 `stoppedBy: "ime"` 在 `verdict` 里有自己的一句话：「手停在输入法上：圈画了、点中了，这个窗口的输入法在转换中，真键没敢按——把输入法切到英文，再按一次「试一下手」」（55 字，气泡 320×92 装得下）。
- 长理由不丢：第一次 `fill` 那行日志补上了 `说明=`（与 `再填一次` 那行同一个形状），三条路试过、正文没动这些细节留在 `%LOCALAPPDATA%\Tako\selfcheck.log` 里。
- 判据是 `stopped_at_the_ime(fill)`，与 `interrupted(fill)`（主人接手）并列、各占一句；既不说「手过得去」，也不再说窗口把字丢了——那两句话各自指向不同的下一步动作，混成一句就没人照着做。
- 单测 169 → 170（`a_fill_stopped_at_the_input_method_says_which_switch_to_flip`：开头是「手停在输入法上：」、不提「第 3 步」、不报「手过得去」、含「切到英文」、整句不超过 80 字）。
- 跑测机验不了这一档（那台是英语布局，走不到停手），所以凭证是单测与 CI；这句文案第一次被真人读到，仍是主人那台按下一次的时候。
- 没动：`VERSION`、`ACCEPTANCE.md` 三档、`ROADMAP.md`、`reach.rs`。

下一步：仍是主人那台按一次「试一下手」——现在无论走到哪一档，气泡都是一句能读完的话；日志里那句 `输入法=…` 才定 12:38 那 6 个字符的来路。

## 12-23 补记之五十三：墨圈挡不挡手，问桌面（06:57）

- 墨圈的「不挡手」到这一轮为止只是 `ink.rs` 里那一行 `set_ignore_cursor_events(true)`，桌面从没被问过：一个样式设上了，跟一个点真的穿过去了，是两件事。
- 自检现在在圈还挂着的那 120 ms 里问一句：圈心那个点落在谁家的窗口上。用的是 `WindowFromPoint` + `GetWindowThreadProcessId`（两份声明手写在 `selfcheck.rs` 里，与 `reach.rs` 同一个理由：这个壳不建的 feature 就不引进 crate），判据 `through_word(pid, ours)` 三档：落在自己 = 圈把点吃了、落在别人 = 穿过去了、那里没有窗口 = 没问成（不算过）。
- `WS_EX_TRANSPARENT`（`set_ignore_cursor_events` 设的正是它）会让 `WindowFromPoint` 跳过这个窗——所以一个正确的圈在这句问话里是**看不见**的。这是这条检查成立的全部理由，不是巧合。
- 跑测机读数（run `51192657002`，写回 `f02a573`）：`墨圈不挡手 过了：圈心那个点是别人家的窗（圈心 (540, 425) 落在 pid=Some(10148)，自己是 4220）`。圈心的点在记事本的进程里，不在壳自己身上。
- 这行只进日志不进气泡：圈若真挡住了目标，下面那一下 `click` 本来就会失败，而那一档已经有句子了；再多一句只是把同样的坏消息说两遍。
- 单测 170 → 171（`a_ring_that_keeps_the_point_to_itself_is_not_click_through`：三档逐字对上，且「没问成」不等于过）。
- 没动：`VERSION`、`ROADMAP.md`、`reach.rs`、`ink.rs`、`selfcheck.yml`、`tauri.conf.json`（墨圈那四个窗口属性早就在）。

下一步：`0.4.x` 的两条在跑测机上都已带读数（圈画得出、不挡手；点得中、16 个字填得进），唯一欠的仍是主人那台一次 `fill` 的 `输入法=…` 读数——它决定 12:38 那 6 个字符的来路，也决定第 8 条要不要按「填之前切英文档、填完还原」推进。

## 12-23 补记之五十四：填不准的那一次自己留一行（07:52）

- `fill` 的读数到上一轮为止只在自检里：`selfcheck.rs` 跑完 `fill` 之后把那行打进日志。可 12-22 12:38 那 6 个字符不是自检按的——是模型让它往一个开着中文输入法的记事本里填的，那一遍没有留下任何一行。缺的读数，正好长在这条路上。
- 现在 `reach.rs::fill` 自己判断这一遍落没落定：`verified: true` 的不记（窗口已经答了，每填一次记一行会把要找的那句埋掉），其余（停手、少 N 个、多 N 个、一条路都没走通）记一行 `fill 没落定 路数=… 停手=… 说明=… 读回链=…`，写进同一个 `%LOCALAPPDATA%\Tako\selfcheck.log`，行首带本地时间（沿用自检那套 `now_text()`）。
- 为什么同一份文件：主人只需要记一处——自检气泡末尾那句「读数写在 %LOCALAPPDATA%\Tako\selfcheck.log」早就说了。再开一个文件名，等于让主人记两处。
- 只记字数、路数与读回链，不记填进去的内容（沿用 14:46 那条规矩）。
- 落盘没复制代码：`selfcheck::log_line` 原本私有，这一轮只多一个 `pub(crate) fn keep(reading: &str)`，写出 `{时间} {一行}`；路径、建目录、追加全用原来那三条。
- 单测 171 → 173（`a_fill_that_settled_leaves_nothing_in_the_log`：核实过的不留行；`an_unsettled_fill_leaves_its_route_and_its_chain_in_the_log`：把 12:38 那个「多 6 个字符」的形状与停手那一遍的 `停手=ime` 各自钉成断言）。
- 没动：`VERSION`、`ROADMAP.md`、`ink.rs`、`hands.rs`、`selfcheck.yml`、`tauri.conf.json`；自检自己那行 `Tako self-check: fill 路数=…` 一字未改。

下一步：主人那台的那一次读数现在有两条路可取——托盘「试一下手」，或者下次真让 Tako 往任何窗口里填一次字（没落定才留行）。拿到 `输入法=…` 那一句，才知道 12-22 12:38 的 6 个字是「转换中」还是「中文布局、英文档」，第 8 条（剪贴板第三通路）也才有依据。

## 12-23 补记之五十五：多出几个，是一个数（08:52）

- 12-22 12:38 那一遍的真实形状早就清楚：空文档起读回 22 个字，也就是 16 个字的这句话进去了、另外 6 个也进去了（`Landed::Over(6)`）。23:45 起 `fill` 把这遍判成「没落定」，判得对；错的是它之后的报告。
- `verdict` 的判据只有 `landed`（读 `verified`），`verified: false` 就落到「手卡在第 3 步：…字没进去（{note}）」。而 `note` 里写着「字符投递了，正文比这句话多 6 个字符——别的字符也进去了」：一句话的前半截说没进去、括号里说进去了，读的人只会记住前半截。这偏偏就是「填得进」这条验收要判的那一次。
- 现在「多了几个」是答案里的一个数：`off_by`（投递那条路）与 `landed`（真键那条路）在 `Over(n)` 时挂上 `extra: n`。两边都挂，是因为哪条路把字送进去，不该改变读法的形状。
- 气泡多一档，插在「停手（输入法）」之后、「字没进去」之前：「手进去了，没落干净：点中了、字也在里面，正文还多出 {extra} 个别的字——多半是输入法带的，切到英文再按一次「试一下手」」。57 字，与输入法那一句（55 字）同一个尺寸；「多半」两个字留着，是因为只知道多出几个、不知道是谁带进来的。
- 行为一条没改：`fill` 判落没落定的判据不动，`verified` 仍是 `false`，仍不重打第二遍（已经落进去的那半句是主人的页面）。这一轮只让报告说出它已经知道的事。
- 单测 173 → 174（`a_fill_that_landed_with_other_words_says_the_line_is_in_there`：含「6 个别的字」、不含「没进去」、不含「第 3 步」、含「切到英文」、整句不超过 60 字）；老那条 `a_line_that_landed_off_by_a_few_characters_says_how_many` 补了 `extra` 的断言——投递那条路有数、少字那条路没有。
- 顺手记下一处仍不成立的地方（这轮不修）：少字（`Short`）那边没有数，气泡仍会说「字没进去」；那是真少字，那句话不算错，先留着。
- 没动：`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`、`reach.rs` 的判据、`ink.rs`、`hands.rs`、`selfcheck.yml`、`tauri.conf.json`。

下一步：0.4.x 两条在跑测机上都带读数，欠的仍是主人那台一次读数（托盘「试一下手」，或下次真让 Tako 填一次字且没落定）。现在无论按下后走到哪一档，气泡说的都是真事：字进去了就说进去了，说清多出几个，再把该切的开关点名。

## 12-23 补记之五十六：读数交出去，一按键（09:52）

- 08:52 之后，气泡已经说的是真事，可它说的是「读数写在 %LOCALAPPDATA%\Tako\selfcheck.log」。这句话对着一台主人的电脑，等于让人先开资源管理器、显示隐藏项、找着那个文件、再把它塞进聊天框——0.4.x 欠的那一次读数，就卡在最后这一里地。
- 现在按完「试一下手」，这一跑写的那一段（从它自己的 `=== 时间 ===` 到文件末尾，`last_section` 取的是最后一段，绝不会把上一跑的读数交出去）会以 `CF_UNICODETEXT` 放进剪贴板，然后**读回来数一遍字数**（`GlobalLock` 到结尾的 0，`clip_chars`），气泡说的是数回来的那个数：「读数已复制到剪贴板（804 字），粘给我就行」。
- 为什么要读回来：气泡说「复制了」而剪贴板是空的，等于把人送到一个空聊天框前——比报文路径更糟。所以成功与否不问 API 的返回值，问剪贴板上现在有几个字。
- 拿不到就退回原样：`OpenClipboard` 五次、每次隔 40 ms（主人桌面上的剪贴板管理器会短暂占着它，那不是这次检查的失败），仍拿不到就还是「读数写在 %LOCALAPPDATA%\Tako\selfcheck.log」，气泡一个字不改地说实话。
- 只在一按键之后发生：剪贴板是主人的地方，压掉他先前复制的东西这件事只在「他自己按了自检」这一个动作里做，并且气泡把这件事说出来（「读数已复制…」）。不在任何别的时刻往剪贴板写东西。
- 落点全在 `selfcheck.rs`：`copy_section` / `last_section` / `put_on_clipboard` / `clip_chars` / `handed_over`，外加 `kernel32` 的 `GlobalAlloc` / `GlobalLock` / `GlobalUnlock` / `GlobalFree` 与 `user32` 的 `OpenClipboard` / `EmptyClipboard` / `SetClipboardData` / `GetClipboardData` / `CloseClipboard` 手写 extern。`SetClipboardData` 失败时那块内存仍是自己的、要 `GlobalFree`；成功之后所有权归剪贴板，不再碰。
- 单测 174 → 176，两条都只碰字符串（`the_reading_handed_over_is_the_last_block_in_the_file`：取最后一段、没有 `===` 行时返回 `None`；`a_copied_reading_says_paste_it_and_a_missed_one_says_where_it_is`：有数说「剪贴板」与那个数、没数说路径且不说「复制」）。剪贴板本身没有单测——那要一张真桌面，跑测机给了：`读数已复制到剪贴板（804 字）`。
- 没动：`fill` 的任何判据、`verdict` 的任何一档、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`、`ink.rs`、`hands.rs`、`selfcheck.yml`、`tauri.conf.json`。

下一步：这一轮之后，主人那台的一次读数只需要两下——托盘「试一下手」，然后 Ctrl+V。拿到的那一段里会有 `输入法=…`、`fill 路数=…`、`读回链=…`，第 8 条（IME 判定 + 剪贴板第三通路）才有依据。

## 12-23 补记之五十七：posted 字符要投到输入区，不是窗口框（10:52）

- 病根在一条路的目标上：`reach.rs::post_text` 从 0.4.0 就这样写着「`WM_CHAR` per UTF-16 unit」，发的是 `win.hwnd`——记事本的框。框的窗口过程没有正文可接，消息就落在框上没了；这条路的说明也一直诚实地写「是否生效看前后两帧」，于是每一遍填字都在这里读回 `post=0`，靠 UIA 或真键收尾。跑测机上量过：改成投给输入区以后，同一台机器、同一个经典记事本，`post=16`。
- 目标怎么找：`hands::text_area_hwnd(win)`——UIA 找正文元素、取它的 `CurrentNativeWindowHandle`，与 `set_message_text` 用的是同一个来源；取不到（窗口没有单独的输入区）才退回 `win.hwnd`。说明分两句（`post_note`）：有输入区说「字符已投递到输入区」，没有就说「窗口没有单独的输入区，字符投给了窗口本身」——读日志的人不用猜这一遍投到了哪。
- 为什么这条比真键值得：它不经过键盘队列，也就不经过窗口的输入法。12-22 12:38 那 6 个字符（`wa'j'a`）是 `SendInput` 的按键被中文档输入法吃成了拼音的一部分；posted 字符是消息，输入法没有机会把它当成自己的输入。这条路上「多 6 个字符」的形状不存在。
- 判据一条没改：posted 这条路仍只在「正文正好比投递前多出这句话」时算落定（`landed_chars` → `Landed::Whole`），多一个字、少一个字都照旧往下走或如实报数。改成投给输入区只换来「这一路终于能落定」，不换来「投出去就算成功」。
- 跑测机读数（`.ci/selfcheck.txt`，提交 `e4967c9`）：第一遍 `fill 路数=postMessage 读回链=before=0 → post=16`，第二遍 `再填一次 ok=true 路数=postMessage … before=16 → post=32`——两遍都不再走真键（上一轮的第二遍是 `sendInput`、`keysIn=16 → keys=32`）；正文 16 个字码点逐位对上 `Tako 到 Windows 了`；气泡仍是「手过得去：圈画了、点中了、16 个字填进去了」。
- 单测 176 → 177（`a_posted_line_never_calls_itself_landed`：`post_note` 两档都带「是否生效」、都不许出现「核实」，且两句不同）。Win32 那边没有单测——要一张真桌面，跑测机给了。
- 没动：`fill` 的任何判据、`verdict` 的任何一档、`set_value` / `set_message_text` / `real_text` 三条路、`hands.rs`、`selfcheck.rs`、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`、`tauri.conf.json`。

下一步：这一条给第 8 条（IME 判定 + 剪贴板第三通路）留了个新问题——posted 这条路在浏览器、UWP、自绘界面里大概率不灵（它们的正文不是 `Edit`，`text_area_hwnd` 也取不到）。下一轮量的是「取不到输入区时退回窗口框，会不会把字符投到一个会回显的框里」，或者直接拿主人那台的读数（现在两下：托盘「试一下手」→ Ctrl+V）。

## 12-23 补记之五十八：说了清空的填字，不能把新行接在旧行后面（11:52）

- 病根在一条路的能力与一份判据之间：posted 字符落在光标处，只能往后接、删不掉任何东西；判据却只数增长量。页面里本来有 16 个字，投进去 16 个，`landed_chars` 算出「正好等于这句话」，`Landed::Whole`、`verified: true`——旧字还在，新行接在后面，答案说填进去了。`may_replace` 回答的不是这个问题：它能说的是「整篇重写可不可以」，值模式与窗口消息都会整篇重写，投递不会。
- 这条路在主路上：`reach.rs` 的命令入口 `let clear = command.get("clear").and_then(|v| v.as_bool()).unwrap_or(true);`——主人让 Tako 往一个已经有字的输入框里填，走的就是 `clear: true`。
- 判据：`may_append(clear, before) = !clear || before.trim().is_empty()`。只有两种情况放行——调用方明说了接在后面，或页面本来就是空的（空页面上接与写是同一件事）。正文读不到（`None`）保持原来的提议：不知道里面有什么，就不覆盖、也不冒充。
- 跳过要留痕：读回链里多一截 `post=跳过(正文里已有字)`，日志能看出这一遍为什么没投。`dropped` 不动——没投出去，就没有东西掉了。
- 后面三条路不受影响：`set_value` 与 `set_message_text` 本来就按 `may_replace` 管、会整篇重写；真键那条先 `Ctrl+A` 再打，也是替换。说了清空的那次填字仍然替换，只是不再由投递完成。
- 自检第二遍一直诚实：`selfcheck.rs` 第 261 行那句就是 `"clear": false`，注释写着 `with nothing cleared`——它要的就是把同一行再写一遍、接在后面。所以跑测机读数 `before=16 → post=32`、`ok=true` 不是假通过，这一轮没有动它。代价是跑测机答不了这道守卫：自检从不清主人已写的正文。
- 单测 177 → 178（`posted_characters_do_not_land_on_a_page_that_is_already_written`：空页与只有空白的页放行、`clear: false` 放行、`clear: true` 加已写字不放行，并把「16 接 16 也读成 `Landed::Whole`」钉成断言——那就是这道守卫存在的理由）。
- 没动：`fill` 的任何判据、`verdict` 的任何一档、`post_text` 的目标（仍先输入区、再窗口框）、`set_value` / `set_message_text` / `real_text`、`selfcheck.rs`、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：给自检加第三遍——`clear: true` 打在自己刚写的那页上，读回该是 16 个字（`value=16` 或 `keys` 那条），不是 32。那一遍才是这道守卫的真桌面凭证；在此之前，能说的只有断言与代码。

## 12-23 补记之五十九：自检第三遍，说清空的那次不再由投递完成（12:56）

- 上一轮那道守卫（`may_append`）当时只有断言与代码：跑测机答不了，因为自检从不清主人已写的正文——第一遍 `clear: leftover`、第二遍 `clear: false`。这一轮在第二遍之后加了第三遍 `clear: true`，页面里 32 个字时让它说清空，正好把守卫放到桌面上来答。
- 跑测机读数（`.ci/selfcheck.txt`，提交 `34a469d`，21,753 B）：`第三遍(说清空) ok=true 路数=uia 读回链=before=32 → post=跳过(正文里已有字) → valueIn=32 → value=16 → 输入法=无(布局=0x0409，不是远东布局) 说明=字符经界面自动化写入，正文读回核实 之后正文 16 个字`。投递这一截被跳过（`post=跳过(正文里已有字)`），值模式整篇重写（`valueIn=32 → value=16`），最后 16 个字，不是第三份拷贝。
- 前两遍形状没变：第一遍 `before=0 → post=16`，第二遍 `before=16 → post=32`（`clear: false`，接在后面本来就是它要的）；第三遍才是说清空的那一遍。
- 落点全在 `selfcheck.rs::walk`：第二遍 `again` 之后追加第三遍 `reset = reach::run("fill", … "clear": true)`，读回 `after_reset`，一行 `note!` 把 `ok / 路数 / 读回链 / 说明 / 之后正文字数` 写进日志；`verdict` 主句不参与第三遍，气泡仍只报第一遍的结果。
- 单测这一轮没新增：改动是 `walk` 里的流程代码，纯函数断言一条没碰；`178 passed`（run `51250948687`）。
- 已知缺口：done-shot 仍在看见 `再填一次` 那一帧拍，也就是第三遍跑之前；截图里还是两份拷贝的 32 个字，第三遍收尾的 16 个字没有画面凭证，只有日志读回链。
- 没动：`fill` 的任何判据、`verdict` 的任何一档、`post_text` / `set_value` / `set_message_text` / `real_text`、`reach.rs`、`ink.rs`、`hands.rs`、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：把 done-shot 的触发行从 `再填一次` 挪到 `第三遍`，让截图也落在收尾的 16 个字上；主人那台的一次读数仍只需要两下——托盘「试一下手」，然后 Ctrl+V。

## 12-23 补记之六十：收尾截图挪到第三遍那一帧（13:52）

- 上一轮（补记之五十九）留下的已知缺口：done-shot 仍在看见 `再填一次` 那一帧拍，也就是第三遍跑之前；截图里是两份拷贝的 32 个字，收尾 16 字只有日志读回链、没有画面凭证。这一轮把 `.github/workflows/selfcheck.yml` 的触发正则从 `再填一次` 改成 `第三遍`，截图落在第三遍 `第三遍(说清空)` 那一行之后、记事本被关掉之前的 900 ms 停留里。
- 跑测机读数（run `51259296993`，`.ci/selfcheck.txt` 提交 `aa88b4cc`，21,755 B）：`done line at 12.2 s — shooting`、`check ran 13.1 s: ring=True done=True exited=False`、`ring-shot: yes  done-line: yes  failure: none`；第三遍链没变：`第三遍(说清空) ok=true 路数=uia 读回链=before=32 → post=跳过(正文里已有字) → valueIn=32 → value=16 → 输入法=无(布局=0x0409，不是远东布局) 说明=字符经界面自动化写入，正文读回核实 之后正文 16 个字`。
- 画面凭证（`.ci/selfcheck.png`，提交 `968796ae`，200,627 B，1024×768）：记事本正文只剩一行「Tako 到 Windows 了」，光标 Ln1 Col1；不再是上一版两行 32 字。截图与日志 `value=16` 对上，五十九那条缺口关掉。
- 改动两处：工作流里三处注释（第二遍 / 第三遍说明、fallback 说明）跟着触发词改；`selfcheck.rs` 对应注释从「reads `再填一次`」改成「reads the third-pass `第三遍(说清空)` line」。填字判据、三条路、`verdict` 一档没碰。
- 单测这一轮没新增：触发正则在工作流里、注释在 Rust 里，都不进断言；`178 passed`（run `51259296848`）。
- 没动：`fill` 的任何判据、`verdict` 的任何一档、`post_text` / `set_value` / `set_message_text` / `real_text`、`reach.rs`、`ink.rs`、`hands.rs`、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：跑测机这边点得中、填得进、圈肉眼可见都已有画面与读回链；剩下的硬缺口仍是主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）。第 8 条「IME 判定 + 剪贴板第三通路」按 ROADMAP 排在 7 之后，等主人那台的表态再动。

## 12-24 补记之六十一：provider 缺 curl 与网络错误分流，不再把缺 curl 报成连不上（01:19）

- 病根：`Sources/brain/provider.py` 的 curl 调用把「系统里压根没有 curl」和「key 不对 / 连不上」折成同一类返回，`check()` 探测模型与响应两处都报「这个 key 不对，或者已经停用了」——而这台机器可能只是没装 curl。测试 `test_missing_curl_says_so_not_a_network_error` 一直断言缺 curl 要报「找不到 curl」；此前一次 `sync: bundle` 把分流实现回退掉了，测试与代码脱节。
- 分流：`_curl_path()` 先 `shutil.which("curl")`，非 Windows 且 `/usr/bin/curl` 存在才回退，否则返回 `None`；`_curl` 返回三元组 `(status, body, missing_curl)`，curl 缺失记 `True`，`OSError` / `SubprocessError` 记 `False`。`check()` 在 models 与 responses 两处判 `missing_curl`，报「这台电脑上找不到 curl，装一个或改用系统自带的。」；chat/completions 兜底解包第三值 `_`。
- 边界：只动报错归类，不改任何请求路径、超时、重试与模型选择；`only-fill-never-send` 守卫一条没碰。
- 本地自证：`test_windows.py` 10 OK / 3 skip（平台相关条在 Linux skip）；`test_mcp` / `test_hub` / `test_first_run` / `test_intent` 全绿。基线对照：`test_guards.py` 在改动前后同为 failures=5 / errors=1（Linux 临时目录与符号链接行为差异，与本次改动无关）。
- CI：check.yml run `51392603480`，`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判（`test_windows.py` / `on_windows.py`）与 `build.ps1` 打包结论本轮未读到——仓库内无其产物、无 runs 接口，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条按 ROADMAP 排在 7 之后，不提前动。


## 12-24 补记之六十二：给 ladder 比对纯函数补单测（01:51）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；brain 现有逻辑本地核对未发现可证伪缺陷。这一轮把第 3 条（提醒 / 日程比对）里四个一直没有直接单测的纯函数钉住，防后续回归。
- 覆盖：`names_in`（最长名名胜出 / 短名不在文本不保留 / 两字门槛 / 去空白后匹配 / 无命中）、`meeting_line`（会前窗口内命中 held 的人 / 窗口外或他人返回 None / 已说过不再说）、`next_meeting_moment`（空与全过期返回 None / 返回下一个会前 LEAD 时点）、`reminder_items`（命中有人名的未完成提醒 / 已完成丢弃 / dismissed 丢弃 / 已 held 去重）。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰。
- 本地自证：`test_ladder.py` 15 OK；相邻 `test_hub` / `test_memory` / `test_intents` 复跑全绿。`test_guards.py` 的 5 failures / 1 errors 仍是 Linux 临时目录与符号链接行为差异，基线同数，未当回归修。
- CI：check.yml run `51399141235`，`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。

## 12-24 补记之六十三：给 greetings 招呼句规则补单测（02:43）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；brain 现有逻辑本地核对未发现可证伪缺陷。这一轮把 `greetings.py` 里一直没有直接单测的规则与状态钉住，防后续回归。
- 覆盖：`fit`（剥编号 / 项目符号 / 首尾引号、长度 6–30、发送 / 链接 / 助手 / 括号黑名单、冒号结尾）、`ask_for`（40 字符截断）、`secret`（去标点空格归一化、整词命中、emoji、非命中 None）；`Greetings`（`next` 逐条弹出后空返、`take` 去重且滤掉不合格行、`wants_more` 空应用 / 够数 / 重试窗口三档、`chat_lines_are_old` 重试窗口、`take_chat_lines` 不足一批保留原样 / 够数才入库、节日句当日只出一次、第 100 次彩蛋）。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰。
- 本地自证：`test_greetings.py` 27 OK；相邻 `test_ladder` / `test_windows` / `test_memory` / `test_hub` / `test_intents` / `test_intent` / `test_first_run` / `test_ledger` / `test_memory_engine` / `test_portrait` / `test_portrait_feed` / `test_office_acp` / `test_entrust_revisions` / `test_codex_log` 复跑全绿。`test_guards.py` 的 5 failures / 1 errors 仍是 Linux 临时目录与符号链接行为差异，基线同数，未当回归修。
- CI：check.yml run `51409390228`，`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。

## 12-24 补记之六十四：给 prompts 构造器补单测（03:44）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；brain 现有逻辑本地核对未发现可证伪缺陷。这一轮把 `prompts.py` 里一直没有直接单测的构造器纯函数钉住，防后续回归。
- 覆盖：`tool`（required 排除 optional、其余属性闭合、空属性表无必填）、`codex_servers`（命令 / 参数 / env 映射、空 env dict 省略、空工具表）、`pointed_at`（①②③ 编号、名称 / 链接 / 文件 / 所在文档前缀、坐标前四个、正文换行缩进、多点逐行、缺省编号）、`point_label`（圈中字引用、无标记用原文、回退名称 / 这一块、图片局部图上「…」/ 图的一角、链接域名、路径末段、超宽截断、空白折叠）。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰。
- 本地自证：`test_prompts.py` 22 OK；相邻 `test_greetings` / `test_ladder` / `test_windows` / `test_memory` / `test_hub` / `test_intents` / `test_intent` / `test_first_run` 复跑全绿。`test_guards.py` 的 5 failures / 1 errors 仍是 Linux 临时目录与符号链接行为差异，基线同数，未当回归修。
- CI：check.yml run `51421681913`，`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 待办（未落代码）：`codex_servers` 取 `spec["env"]` 在工具项缺 `env` 键时会 KeyError；线上经 `settings` 清洗补了 env 键，当前不触发。本轮未改 `Sources/brain/**` 源码——补丁碰该路径会派发 `shell.yml` 重 clobber 预览包；等下次本来就要动 brain 或主人点头发预览时，一并把取值改成 `spec.get("env")`。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。

## 12-24 补记之六十五：给 outputs 目录命名与列举补单测（04:43）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；brain 现有逻辑本地核对未发现可证伪缺陷。这一轮把 `outputs.py` 里一直没有直接单测的目录命名与列举纯函数钉住，防后续回归。
- 覆盖：`folder_name`（缺省 / 空 dict 回退 `tako`、中文保留、空格与路径符号 / 标点折叠成单横杠、首尾横杠剥离、emoji 剥离、下划线与数字保留、纯非法名回退、连续非法字符合并、截 24 字符）、`files_in`（递归列举普通文件、隐藏点文件连同子目录一并排除、缺失目录空表）、`made_since`（快照前后未变空表、新增文件列入、mtime 改动列入）。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰。
- 本地自证：`test_outputs.py` 15 OK；相邻 `test_prompts` / `test_greetings` / `test_ladder` / `test_windows` / `test_memory` / `test_hub` / `test_intents` / `test_intent` / `test_first_run` 复跑全绿。`test_guards.py` 的 5 failures / 1 errors 仍是 Linux 临时目录与符号链接行为差异，基线同数，未当回归修。
- CI：check.yml run `51433092907`，`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。

## 12-24 补记之六十六：给 feedback 报告规则补单测（05:42）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；brain 现有逻辑本地核对未发现可证伪缺陷。这一轮把 `feedback.py` 里一直没有直接单测的失败归类、脱敏与抽取解析纯函数钉住，防后续回归。
- 覆盖：`failure_kind`（15 组固定词归类、未命中 `other`、空值 / `None` 回退、首条命中规则胜出）、`scrub`（姓名长度≥2 替换、短名不替换、长名优先；邮箱 / 链接 / 本地路径 / 账号 / 长数字替换、5 位短编号保留、空白剥空）、`parse_extract`（tags 三词表过滤、wants / stuck 词表过滤、非 dict 项跳过、非法 JSON / 空答案空返、tags 截断 20）。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰；测试全程不发任何上报。
- 本地自证：`test_feedback.py` 17 OK；相邻 `test_outputs` / `test_prompts` / `test_greetings` / `test_ladder` / `test_windows` / `test_memory` / `test_hub` / `test_intents` / `test_intent` / `test_first_run` 复跑全绿。`test_guards.py` 的 5 failures / 1 errors 仍是 Linux 临时目录与符号链接行为差异，基线同数，未当回归修。
- CI：check.yml run `51444449510`，`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。

## 12-24 补记之六十七：给 webfill 页面代码辅助补单测（06:43）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；brain 现有逻辑本地核对未发现可证伪缺陷。这一轮把 `webfill.py` 里一直没有直接单测的 AppleScript 转义、载荷打包、窗口挑选、回答解析与文件类型规则纯函数钉住，防后续回归。
- 覆盖：`quoted`（反斜杠 / 双引号 / 换行转义、空串）、`page_code`（None→null、UTF-8 base64、field 空回退）、`answer`（dict 透传、空 / None→{}、非法 JSON 截 200 留 raw）、`scripting_off`（英中 Apple Events 阻断识别、普通错误 / 空否）、`kind_of`（video / image / 混合 / 未知 / 空列表）、`type_of`（MIME 查表、大写后缀、无扩展名与未知后缀空）、`which_window`（frame 唯一命中、title 唯一命中、单行回退、不命中 None）、`upload_code`（None→null、dict JSON、str 原样）、`windows_script` / `run_script` / `upload_script`（bundle id 转义、window id 转 int）。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰；测试全程不起浏览器、不执行任何页面脚本、不发上报。
- 本地自证：`test_webfill.py` 27 OK；相邻 `test_feedback` / `test_outputs` / `test_prompts` / `test_greetings` / `test_ladder` / `test_windows` / `test_memory` / `test_hub` / `test_intents` / `test_intent` / `test_first_run` 复跑全绿。`test_guards.py` 的 5 failures / 1 errors 仍是 Linux 临时目录与符号链接行为差异，基线同数，未当回归修。
- CI：check.yml run `51455548137`，`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。

## 12-24 补记之六十八：给 file_access 受保护目录识别补单测（07:44）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；brain 现有逻辑本地核对未发现可证伪缺陷。这一轮把 `file_access.py` 里一直没有独立单测的受保护目录识别规则钉住，防后续回归（`test_guards` 里原有几条只覆盖基础形状）。
- 覆盖：错误形状——`Operation not permitted` 措辞大小写不敏感、可位于文本中部、空串 / None / 无目录否；目录名单——`~/Documents`、`~/Downloads` 同样命中、目录名大小写不敏感、目录后可接引号 / 冒号 / 尾斜杠、粘连后缀（`Desktopfoo` / `Documents123`）不算、`/tmp/Desktop` 不算；命令守卫——`cat` / `head` / `tail` / `stat` / `file` / `less` / `more` 白名单放行、未列首词（`ls`）与首词大写（`CAT`）拒、`|` `&` `;` 换行等 shell 元字符拒、未闭合引号 shlex 失败拒、空命令拒、多余空格分隔接受。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰；测试全程不探测任何磁盘目录、不发上报。
- 本地自证：`test_file_access.py` 21 OK；相邻 `test_webfill` / `test_feedback` / `test_outputs` / `test_prompts` / `test_greetings` / `test_ladder` / `test_windows` / `test_hub` / `test_intents` / `test_intent` / `test_first_run` 复跑全绿。`test_guards.py` 的 5 failures / 1 errors 仍是 Linux 临时目录与符号链接行为差异，基线同数，未当回归修。
- CI：check.yml run `51465815700`，`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。

## 12-24 补记之六十九：给 judge 问卷状态与答案摘要纯函数补单测（08:44）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；brain 现有逻辑本地核对未发现可证伪缺陷。这一轮把 `judge.py` 里一直没有独立单测的问卷状态打包、noul 措辞、答案摘要行、排名题与载荷序列化纯函数钉住，防后续回归。
- 覆盖：`build_state`（空消息 / None 空返、非 dict 跳过、`is_me` 回退、缺 text 空串、name / reply_to 非空才保留、keep 截断、is_group 判定、reply_to 取最近一条、空 relationship 空串）；`_noul_line`（literal_question / should_reply_now / tension_resolved 三档 0.5 分界各两句）；`guidance_text`（空 dict / None 空串、按问卷顺序出要素、未知 choice 标签不出行、分数 0/9 档带场景、8.6 入 9 档、越界分数丢弃、bool 不当数值、缺题无占位、上限五行）；`build_rank_question`（None 空 criteria、空白项过滤、至多三条 reply_a/b/c）；`question_payload`（noul false/true 对、choice 全选项映射标签、score 恰十条场景）；`rank_payload`（criteria 浅拷贝不污染源）。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰；测试全程不起模型、不开窗口、不发上报。
- 本地自证：`test_judge.py` 30 OK；相邻 `test_webfill` / `test_feedback` / `test_outputs` / `test_prompts` / `test_greetings` / `test_ladder` / `test_file_access` / `test_windows` / `test_hub` / `test_intents` / `test_intent` / `test_first_run` / `test_memory` 复跑全绿。`test_guards.py` 的 5 failures / 1 errors 仍是 Linux 临时目录与符号链接行为差异，基线同数，未当回归修。
- CI：check.yml run `51475301366`，`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。
## 12-24 补记之七十：给 portrait 状态累加与历史情绪纯函数补单测（09:44）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；brain 现有逻辑本地核对未发现可证伪缺陷。这一轮把 `portrait.py` 里一直没有独立单测的历史情绪加权、风格均值、意图汇总、尾部情绪覆盖与 `add_result` 状态机纯函数钉住，防后续回归（`test_portrait.py` 原有覆盖落在 MBTI 阈值、亲和曲线、契约校验与状态 trait 均值）。
- 覆盖：`historical_mood`（无信号 None、空 emotion 跳过、单条记样本次数、多条按序号加权取主导、rawLabel 缺省回退 label、kaomoji 按主导情绪查表）；`style_traits`（空行 []、evidence 为 None 或缺键的行不计 sampleCount、六维均值四舍五入、标签顺序与六轴一致）；`summary_from_signals`（空 rows None、多条 intentBroad 概率累加后再交汇总句）；`covers_tail_emotions`（空 tails 通过、已知标签覆盖通过、未知 tail 标签否、moodCount 不足否）；`add_result`（尾部情绪未覆盖抛 ValueError、me 侧只增 count 不累加 target/score/用词/风格/支持轴、other 侧累加情绪/意图/用词/广义意图、score 按既有计数加权、latest 位置不回退、可达轴计入 supported 与左右和、不足轴计入 unsupported 桶、personalityEvidence 缺失全落 insufficient）；`api_portrait_scope`（源 id 拼修订号）；`affinity_from_progress`（两条按加权进度算亲和分）。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰；测试全程不起模型、不开窗口、不发上报。
- 本地自证：`test_portrait_state.py` 24 OK；相邻 `test_portrait` / `test_portrait_feed` / `test_judge` / `test_file_access` / `test_webfill` / `test_feedback` / `test_outputs` / `test_prompts` / `test_greetings` / `test_ladder` / `test_windows` / `test_hub` / `test_intents` / `test_intent` / `test_first_run` / `test_memory` 复跑全绿。`test_guards.py` 的 5 failures / 1 errors 仍是 Linux 临时目录与符号链接行为差异，基线同数，未当回归修。
- CI：check.yml run `51484657046`，`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。

## 12-24 补记之七十一：给 tako CLI 的转交身份判断与状态退出码映射补单测（10:42）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；brain 现有逻辑本地核对未发现可证伪缺陷。这一轮把 `tako_cli.py` 里一直没有独立单测的转交身份判断 `who` 与状态退出码 / 输出分流 `show` 钉住，防后续回归（`memory_status` 已在 `test_memory_engine` 覆盖，`door` / `call` / `follow` / `main` 碰磁盘、网络与子进程，不测）。
- 覆盖：`who`（无环境标记 → Agent；`CLAUDECODE` 有值 → Claude；`CODEX_` 前缀 → Codex；两者并存 Claude 优先；非 `CODEX_` 前缀（`OPENAI_CODEX`）不算；`CLAUDECODE` 空串不算）；`show`（拒办 → 1、done → 0、failed → 1、stopped → 4、进行中 / queued → 3；JSON 模式仍按状态映射退出码；answer 走 stdout；拒办 error 走 stderr、无 error 兜底「没成功」；failed 的错误行带 `[error]`；trouble / note / 卡片依次走 stderr；stopped 报 `[已停] id=...` 且不报「还在做」；进行中报 `[还在做] id=... 状态=...`；拒办分支不打 note 行）。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰；测试全程不起模型、不开窗口、不读 door 文件、不发上报。
- 本地自证：`test_tako_cli.py` 21 OK；相邻 `test_mcp` / `test_memory_engine` / `test_feedback` / `test_portrait_state` / `test_judge` / `test_portrait` / `test_webfill` / `test_outputs` / `test_prompts` / `test_greetings` / `test_ladder` / `test_file_access` / `test_hub` / `test_intents` / `test_intent` / `test_first_run` / `test_windows` 复跑全绿。`test_guards.py` 的 5 failures / 1 errors 仍是 Linux 临时目录与符号链接行为差异，基线同数，未当回归修。
- CI：check.yml run `51493476136`，`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。

## 12-24 补记之七十二：给 stdio MCP 服务的 schema 匹配、元数据门槛与响应信封补单测（11:44）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；brain 现有逻辑本地核对未发现可证伪缺陷。这一轮把 `tako_mcp.py` 里一直没有独立单测的 schema 校验 `matches`、元数据准入 `valid_metadata`、信封 `tool_error` / `unique` / `number` / `error` / `reply` / `send` 钉住，防后续回归（`ask` 走 Unix socket、`call` 起线程回 socket、`main` 吃 stdin 循环，不测）。
- 覆盖：`matches`（enum 命中/不命中；object required 缺键；额外键默认放行、`additionalProperties` False 拒绝；嵌套字段类型错；array 元素全对/含错；number 收 int·float 拒 str；integer 拒分数；string/boolean；未知 kind 拒绝；object 值非 dict、array 值非 list；空 schema 拒绝）；`tool_error` 文本信封；`unique` 无重复成 dict、重复键抛 ValueError；`number` 数值转 float、nan/inf/-inf 与非数值串/空串抛 ValueError；`valid_metadata`（缺 caps、caps 非 dict；roots/extensions/experimental 值非 dict；extension key 缺 `/`、非法字符、命名空间合法；sampling/elicitation 字段非 dict；clientInfo 非 dict、字段非 str、缺字段；logLevel 非法、缺省与 debug 合法）；`error` 无 id 无 data 与带 data；`reply` modern 加 `resultType=complete` 与 `_meta.serverInfo`、legacy 原样；`send` 拼 jsonrpc 2.0 并从 pending 移除 id。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰；测试全程不起模型、不开窗口、不连 socket、不读 door 文件、不发上报。
- 本地自证：`test_tako_mcp.py` 43 OK；相邻 `test_mcp` / `test_memory_engine` / `test_feedback` / `test_portrait_state` / `test_judge` / `test_portrait` / `test_webfill` / `test_outputs` / `test_prompts` / `test_greetings` / `test_ladder` / `test_file_access` / `test_hub` / `test_intents` / `test_intent` / `test_first_run` / `test_ledger` / `test_ledger_routes` / `test_office_acp` / `test_outfit` / `test_portrait_feed` / `test_own_scratch` / `test_entrust_revisions` / `test_codex_log` / `test_acp` 复跑全绿（`test_outfit` 7 skip 为既有）；`test_windows` 10 OK / 3 skip；`test_guards.py` 的 5 failures / 1 errors / 25 skip 仍是 Linux 临时目录与符号链接行为差异，基线同数，未当回归修。
- CI：check.yml run `51502520874`，`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。

## 12-24 补记之七十三：给 ontology 的 prompt_item 与 OntologyView 解码/解析补纯函数单测（16:45）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；brain 现有逻辑本地核对未发现可证伪缺陷。这一轮把 `ontology.py` 里一直没有独立单测的 `prompt_item` 与 `OntologyView` 的 `decode` / `find` / `resolve` 纯数据分支钉住，防后续回归（`related_items` 走 `engine.query` 与 `records.current_citation`、`owner_actions` 走 records 台账，偏集成，不测）。
- 覆盖：`prompt_item`（evidence→sources 按 citation 转换并 unique 保序；无 evidence 不挂 sources 键；provenance/evidence/disagreements 键剔除；disagreement 合并 sources + evidence refs + source 单值、去重保序；无 `value` 的 dispute 跳过；空 disagreements 不挂键；citation 透传包装）；`OntologyView.decode`（items dict 与 list 两种形态；name 缺省回退 id；schema_version 非 1、items 非集合、未知 kind、重复 id、at 非数字、sources 非 list、redirect 目标非 str 各抛 ValueError）；`resolve`（直连命中、跟随 redirect 链、目标不在 items 返回 None、循环重定向返回 None）；`find`（反引号精确解析、redirect 命中、未知标签返回空）。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰；测试全程不起模型、不开窗口、不读台账门文件、不发上报。
- 本地自证：`test_ontology.py` 18 OK；相邻 `test_memory` / `test_memory_engine` / `test_hub` / `test_entrust_revisions` 复跑 139 passed / 1 skipped（既有 skip）；`test_guards.py` 的 failures/errors 仍是 Linux 临时目录与符号链接行为差异，基线同数，未当回归修。
- CI：check.yml run `51547686046`（基线提交 `d08d0a2`），`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。

## 12-24 补记之七十四：给 records 的引用归一与记忆承诺判定补纯函数单测（17:42）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；brain 现有逻辑本地核对未发现可证伪缺陷。这一轮把 `records.py` 里一直没有独立单测的 `current_citation`（旧台账路径归一到当前输出 folder）与 `memory_entrust`（记忆承诺角色判定）纯函数分支钉住，防后续回归（`own_words` / `_block` / `entrust` 偏文件读写，未在本轮覆盖）。
- 覆盖：`current_citation`（非 str 原样返回；entry/owner/job/entrusted 四个已知前缀归一到当前 folder；other- 未知前缀保留；其他 folder 的记录保留；非法日期名保留；无 # 的路径保留；空 position 保留）；`memory_entrust`（`r=entrusted_memory` 为记忆；endpoint 为 None 视为记忆；`/api/memory` 结尾为记忆；带 #fragment 的 `/api/memory` 仍为记忆；`/api/notes` 不是；空 dict 不是；legacy `r=entrusted` 不是）。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰；测试全程不起模型、不开窗口、不写台账、不发上报。
- 本地自证：`test_records.py` 14 OK；相邻 `test_memory` / `test_entrust_revisions` / `test_hub` / `test_ledger_routes` / `test_memory_engine` 复跑 151 passed / 1 skipped（既有 skip）；`test_guards.py` 的 failures/errors 仍是 Linux 临时目录与符号链接行为差异，基线同数，未当回归修。
- CI：check.yml run `51557618234`（基线提交 `29e039f3`），`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。
## 12-24 补记之七十五：给 chats 的消息行渲染、应用名归一与钉钉会话键补纯函数单测（18:42）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；brain 现有逻辑本地核对未发现可证伪缺陷。这一轮把 `chats.py` 里一直没有独立单测的 `render`（消息行拼接）、`named_chat_app`（应用名归一）、`dingtalk_chat`（钉钉会话键）、`chat_app`（包名判定）纯函数分支钉住，防后续回归（`Chats` 类读微信导出库、轮询与候选挑选偏 IO，未在本轮覆盖）。
- 覆盖：`render`（str time 原样透传；数值 time 走 `clock`；无 `file` 键不加路径后缀；真实文件路径显示「本机路径」；空 `file` 提示「这个文件微信还没下到本机」；多行 `\n` 连接；超长文本截到 `MAX_MESSAGE_CHARS`）；`named_chat_app`（微信/WeChat/wechat/WECHAT/包名 → wechat；钉钉/DingTalk/dingtalk/包名 → dingtalk；未知 None）；`dingtalk_chat`（key 与 username 走 `normalized` 去空格/emoji/非字母数字；display name 保留内部空格、只去首尾；kind=dingtalk）；`chat_app`（钉钉 bundle → dingtalk；未知 bundle → None；微信 bundle 在导出开关关闭时 None、打开时 wechat，测试内还原开关）。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰；测试全程不起模型、不开窗口、不连微信/钉钉、不读台账、不发上报。
- 本地自证：`test_chats.py` 15 OK；相邻 `test_records` / `test_outputs` / `test_first_run` / `test_windows` / `test_intents` / `test_greetings` 120 passed / 3 skip，`test_hub` / `test_memory` / `test_feedback` / `test_webfill` / `test_prompts` / `test_ladder` / `test_file_access` 169 passed / 1 skip 复跑全绿；`test_guards.py` 的 failures/errors 仍是 Linux 临时目录与符号链接行为差异，基线同数，未当回归修。
- CI：check.yml run `51567568150`（基线提交 `97e67891`），`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。

## 12-24 补记之七十六：给 judge_api 退避/候选/JSON/题面折叠与 codex_tools 写权限根/截断/沙箱串补纯函数单测（19:43）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；brain 现有逻辑本地核对未发现可证伪缺陷。这一轮把 `judge_api.py` 与 `codex_tools.py` 里一直没有独立单测的内部纯函数分支钉住，防后续回归（连网、请求、补丁落盘、shell 进程等偏 IO/副作用路径未在本轮覆盖）。
- 覆盖：`_retry_after`（Retry-After 头正数/零/负值 clamp，垃圾值回退指数退避；无头走 2^attempt）；`_candidate_count`（noul 计 2，choice 计 criteria 字典长，其他计 criteria 列表长，混合求和）；`_load_json`（对象/数组/数字解析，非法文本与 None 返回 None）；`_questions_object`（id 提出为键、缺 id 用 q{n}、非 dict 行跳过、按位编号）；`inside`（根相等、子路径在内、兄弟名与前缀边界拒绝、多根命中与未中）；`_clip`（短文本原样，超长留首尾并插入中间省略标记）；`profile`（每个写权限根出 subpath，deny file-write* 豁免 /dev/null、/dev/zero）。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰；测试全程不起模型、不开窗口、不连网、不读台账、不发上报、不读密钥文件。
- 本地自证：`test_judge_api.py` 15 OK、`test_codex_tools.py` 15 OK；相邻 `test_judge` / `test_codex_log` / `test_hub` / `test_prompts` 等复跑全绿；`test_guards.py` 6 failed 仍是 Linux 缺 macOS `sandbox-exec` 与符号链接/权限位差异，基线同数，未当回归修。
- CI：check.yml run `51577424396`（基线提交 `44950fe`），`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。

## 12-24 补记之七十七：给 settings 的路径展开/命令拆分/时钟形状/笔记块/会话键/只读工具过滤补纯函数单测（20:43）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；brain 现有逻辑本地核对未发现可证伪缺陷。这一轮把 `settings.py` 里一直没有独立单测的纯函数分支钉住，防后续回归（碰磁盘/网络/时区/子进程的路径未在本轮覆盖）。
- 覆盖：`configured_path`（字符串展开 user，空串/None/非 str 返回 None）；`command`（本机包成单元素 argv，.cmd/.bat 在非 Windows 不走 cmd.exe 包装分支）；`clock`（时间戳按配置时区格式 `MM-DD HH:MM`）；`voice_block`（空笔记留空，非空块带主人名与笔记文本）；`conversation_key`（chat username 优先，否则落 `events:` 键，不同事件对象不同键）；`read_only_tools`（合法只读 MCP 服务保留并展开 command、截断 about 到 300；`tako` 名、非只读、空命令、非 str 参数/env/about、非法名字符串排除；非 dict 返回空）。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰；测试全程不起模型、不开窗口、不连网、不读台账、不发上报、不读密钥文件。
- 本地自证：`test_settings.py` 24 OK；相邻 `test_prompts` / `test_records` / `test_judge` / `test_judge_api` / `test_codex_tools` / `test_hub` / `test_intent` 176 passed / 2 subtests 复跑全绿；`test_guards.py` failures 仍是 Linux 缺 macOS `sandbox-exec` 与符号链接/权限位差异，基线同数，未当回归修。
- CI：check.yml run `51586983330`（基线提交 `4af28aab`），`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。

## 12-25 补记之七十八：给 entrusted 的节奏/等待/话术/称谓/比对/时间往返补纯函数单测（01:46）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；vm 无 Windows 桌面，真机那一步跑不了。这一轮把 `entrusted.py` 里一直没有独立单测的模块级纯函数钉住，防后续回归（`Entrusted` 类的 HTTP/台账路径未在本轮覆盖）。
- 覆盖：`pace_mode`（整句说节奏才给 today/fewer/normal，带具体事物的句子留 None）；`wait_after`（推迟一次翻一倍，封顶一天）；`later_line`（一小时内半小时、中文映射小时数、未映射回落数字、一天及以上明天）；`with_age`（满一天带天数，自称「你」插到主语后，「你们」与其余挂括号，当天原文）；`same_words`（去全部空白比对，空值/None 不算相等）；`display_time` / `due_time`（时间戳与带时区 ISO 串往返一致，空串 None，naive 串补时区）。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰；测试全程不起模型、不开窗口、不连网、不读台账、不发上报、不读密钥文件。
- 本地自证：`test_entrust.py` 19 OK；相邻 `test_entrust_revisions.py` 32 passed / 2 subtests 复跑全绿；纯函数基线 504 passed / 7 skipped / 35 subtests。`test_guards.py` failures 仍是 Linux 缺 macOS `sandbox-exec` 与符号链接/权限位差异，基线同数，未当回归修。
- CI：check.yml run `51636657889`（基线提交 `0830c7da`），`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。


## 12-25 补记之七十九：给 provider 的服务清单/档位取舍/轻量模型回落补纯函数单测（02:43）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；vm 无 Windows 桌面，真机那一步跑不了。这一轮把 `provider.py` 里一直没有独立单测的纯分支钉住，防后续回归（`check`/`save`/`_curl` 等连网、落盘、子进程路径未在本轮覆盖）。
- 覆盖：`services`（deepseek/qwen/kimi/glm 固定顺序在前，custom 收尾、page 为空）；`owner_effort`（codex 自带合法档位优先，配置档位回落，非法/缺省 None，provider 固定 medium，acp 等其余 None；九条白名单档位逐一断言）；`light_model`（当前 provider 轻量模型优先，回落其主模型，再回落主人 Codex 轻量模型/主模型，都没有 None）。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰；测试全程不起模型、不开窗口、不连网、不读台账、不发上报、不读密钥文件。
- 本地自证：`test_provider.py` 14 OK；相邻 `test_first_run.py` / `test_settings.py` / `test_entrust.py` / `test_judge_api.py` / `test_codex_tools.py` 113 passed / 5 subtests 复跑全绿；纯函数基线 751 passed / 11 skipped / 82 subtests。`test_guards.py` 6 failed 仍是 Linux 缺 macOS `sandbox-exec` 与符号链接/权限位差异，基线同数，未当回归修。
- CI：check.yml run `51645862508`（基线提交 `c83c2821`），`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。

## 12-25 补记之八十：给 hub 的报文组装/地址归属/链接与 ask 取舍补纯函数单测（03:42）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；vm 无 Windows 桌面，真机那一步跑不了。这一轮把 `hub.py` 里 `entrust_packet` / `base_of` / `_link` / `_ask` 几个一直没有独立单测的纯分支钉住；`held_items` / `line` / `endpoint` 已由 `test_hub.py` 覆盖，本轮不重复。
- 覆盖：`entrust_packet`（基础报文只带核心字段；created 优先于 at，due 转 isoformat，people 取 chat，quote 原文；revision 路径带版本/revision/event_id 且回退用自己的 at，缺 due/people 补 None/[]；quote 截断 2000）；`base_of`（http/https 取 scheme+netloc，其余与空值 None 归空）；`_link`（相对拼 base，绝对 http/https 保留，非 http 与无 base 相对归空）；`_ask`（url 走 http/https，单行 command 保留，含换行与空白 label 拒绝，link 透传）。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰；测试全程不起模型、不开窗口、不连网、不读台账、不发上报、不读密钥文件。
- 本地自证：`test_hub_packet.py` 13 OK；相邻 `test_hub.py` / `test_entrust.py` / `test_entrust_revisions.py` / `test_records.py` 88 passed / 4 subtests 复跑全绿；纯函数基线 764 passed / 11 skipped / 82 subtests。`test_guards.py` 仍是 Linux 缺 macOS `sandbox-exec` 与符号链接/权限位差异，基线同数，未当回归修。
- CI：check.yml run `51654754704`（基线提交 `bacf7687`），`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。
## 12-25 补记之八十一：给对外 MCP 的放行名单/记录过滤/结果打包补纯函数单测（04:42）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；vm 无 Windows 桌面，真机那一步跑不了。这一轮把 `tako_mcp_server.py` 里 `_allowed` / `_matched` / `_tool_result` 几个一直没有独立单测的纯分支钉住；`_context` 端到端与 `_forward` 连网路径由 `test_mcp.py` 覆盖，本轮不重复。
- 覆盖：`_allowed`（缺省/非 list/空列表关闭；名单内大小写不敏感、去周围空格；`*` 对所有人放行；非 str 元素被忽略，合法 str 仍计入；不在名单关闭）；`_matched`（空 query 原样切片 limit；子串命中；lower 不敏感；未中为空；结果按 limit 截断且不回写原列表）；`_tool_result`（成功打包整段 state 且不带 isError；`ok=False` 或存在 error 键标 isError；错误文本可 JSON 还原）。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰；测试全程不起模型、不开窗口、不连网、不读台账、不发上报、不读密钥文件。
- 本地自证：`test_mcp_server.py` 14 OK；相邻 `test_mcp.py` / `test_tako_mcp.py` 60 passed 复跑全绿；纯函数基线 778 passed / 11 skipped / 82 subtests。`test_guards.py` 6 failed 仍是 Linux 缺 macOS `sandbox-exec` 与符号链接/权限位差异，基线同数，未当回归修。
- CI：check.yml run `51663401273`（基线提交 `fcc1ec52`），`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。

## 12-25 补记之八十二：给 Claude CLI 运行时的命令行拼装/用量归一化补纯函数单测（05:41）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；vm 无 Windows 桌面，真机那一步跑不了。这一轮把 `claude_runtime.py` 里 `_argv` / `_token_usage` 两个一直没有独立单测的纯分支钉住；`_answer` / `_read` / `start_thread` 等连进程、队列、网络的路径未在本轮覆盖。
- 覆盖：`_argv`（基础旗标 `claude -p --output-format stream-json --verbose --input-format stream-json`；新会话带 `--session-id`，resume 带 `--resume`；resume 无 session 不带会话旗标；`permission_mode` 空串丢弃；`allowed_tools` 空列表/None 丢弃并逗号拼接；resume 与 session-id 同给时 resume 优先）；`_token_usage`（`inputTokens`/`cachedInputTokens`/`outputTokens` 字段映射，`totalTokens` 为输入+输出且缺省按 0；缺缓存输入为 None；空字典 total 0；None/list/str 等非 dict 返回空）。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰；测试全程不起模型、不开窗口、不连网、不读台账、不发上报、不读密钥文件。实例化只建内存字典，子进程在 `start()` 才起，本轮不起进程。
- 本地自证：`test_claude_runtime.py` 13 OK；相邻 `test_codex_log.py` / `test_mcp.py` / `test_tako_mcp.py` / `test_mcp_server.py` 79 passed 复跑全绿；纯函数基线 791 passed / 11 skipped / 82 subtests。`test_guards.py` 6 failed 仍是 Linux 缺 macOS `sandbox-exec` 与符号链接/权限位差异，基线同数，未当回归修。
- CI：check.yml run `51671821625`（基线提交 `aa24719b`），`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。

## 12-25 补记之八十三：给 ontology_journal 的字段过滤补纯函数单测（06:42）

- 背景：0.4.x 剩余全真机验收项（主人那台一次 IME 读数），第 8 条按 ROADMAP 不提前；vm 无 Windows 桌面，真机那一步跑不了。这一轮把 `ontology_journal.py` 里 `journal_fields` 一直没有独立单测的纯分支钉住；`legacy_records`（读文件）、`convert_legacy`（耦合引擎 replay/allocate/resolve，分支多）与 `Journal` 台账类未在本轮覆盖。
- 覆盖：`journal_fields`（RESERVED 七键 `id`/`kind`/`at`/`source_updated_at`/`evidence`/`disagreements`/`certainty` 与 `sources` 全部剔除，其余字段保留；`home` 非空字符串 strip 后收成单元素列表，纯空白串成 `[]`，缺省不加该键，非 str（list 等）原样透传；返回新字典、不回写原 dict）。
- 边界：纯测试文件，不改任何产品行为、请求路径、填字判据与守卫；不引入 Electron、不退纯坐标、只填不发一条没碰；测试全程不起模型、不开窗口、不连网、不读台账、不发上报、不读密钥文件。
- 本地自证：`test_ontology_journal.py` 8 OK；相邻 `test_ontology.py` / `test_entrust_revisions.py` / `test_ledger.py` / `test_records.py` 83 passed / 2 subtests 复跑全绿；纯函数基线 799 passed / 11 skipped / 82 subtests。`test_guards.py` 6 failed 仍是 Linux 缺 macOS `sandbox-exec` 与符号链接/权限位差异，基线同数，未当回归修。
- CI：check.yml run `51680001069`（基线提交 `721e547c`），`178 passed / 0 failed`、`TEST_EXIT=0 / EXIT=0`。`windows.yml` 的 Python 裁判与打包结论未读到，未核实。
- 没动：`fill` / `click` / `point` 任何判据、Rust 壳、输入法判定、`Sources/brain/**` 源码、`VERSION`、`ACCEPTANCE.md`、`ROADMAP.md`。

下一步：仍等主人那台一次 IME 读数（托盘「试一下手」→ Ctrl+V）；第 8 条不提前动。
