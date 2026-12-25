# 上游仓库基线

> 分两类：**本体上游**是被 fork 的代码/设计来源，提交需评估移植；**设计参照仓**只借设计、不搬代码。
> 上游盯梢心跳每天 13:47 跑一次，比对下表 HEAD sha；新提交按 Tako 路线归类后写进当轮汇报或 STATUS。
> 仓库映射为按描述匹配。若上游 404、改名或搬家，标「未核实」，不自行替换仓库。

## 本体上游（代码/设计继承）

| 仓库 | 地址 | 基线 HEAD | 核对日期 (UTC) | 要点 |
| --- | --- | --- | --- | --- |
| Tako（本体） | JoeSangAI/Tako | eea2f11c16d94bc1d44f2f93a288b0e5d046a77e | 2026-12-25 11:04 | 被 fork 源：SwiftUI app + Python brain。近期提交：权限回归沿用本机测试连接并隔离系统代理；侧栏首击光标与草稿重排；微信取图先切窗再读新帧、限等待；首页并列 Windows 预览版与 Mac 稳定版下载入口 |

## 设计参照仓（只借设计，不搬代码）

| 仓库 | 地址 | 基线 HEAD | 核对日期 (UTC) | 要点 |
| --- | --- | --- | --- | --- |
| Freefall | walidboulanouar/freefall | 3e3ff81aa4eb66c88b6e5cfe7e66a194e7bd8209 | 2026-12-25 05:48 | 守卫：Esc 两次判 stopped、发送前逐 decider 问、回车非发送、重复动作 8 次无变化停、路径/密文/隐私输入拒；填字：整字形多字节输入、按键前重聚焦；语音：停后重启引擎不重播旧句；打包：官方下载+SHA256 校验、启动耗时基准 |
| Deepfall | kingcharleslzy-ai/deepfall | ba562a9b153527d4813e8d975ef095ca178e7bbf | 2026-12-25 05:48 | 无新提交（基线未变）：0.22.0 菜单收键/跨窗拖拽/填值留光标/表格带行号读；步骤备注走中文；宠物面板三尺寸、PDF 嵌宋体；pypdf/reportlab 随插件带 |
| OpenSky | saadkamal/opensky | 1740d9ebdb0a1999cabd8ae53bee2277654dc150 | 2026-12-25 05:48 | 0.9.14：Gemini Live 模糊屏点偏按钮修复；清晰画面每帧实测 527 token；多语言下载链接与对比页版本名修正 |
| Sharkode Pilot | challmy/Sharkode | aaf457cad390414125054ecb516d1024ad2269d4 | 2026-12-25 05:48 | Canvas 投递守卫、任务通知、Pilot 与私有中继；服务端点可配置，保留本地历史过滤 |
| Coopanion | Pal-AI-Lab/Coopanion | d24a554b89ce1a5509cc1782e1e059a7ceadc67a | 2026-12-25 05:48 | 无新提交（基线未变）：v0.2.30；切表情尾巴快甩恢复；启动 3.7s 到 1.2s |
| Lookout | kangarooking/lookout | 43b8cf3665f146093b69de7c1d61cf42510ff47e | 2026-12-25 11:04 | macOS 14+ Swift 6；代码 Apache-2.0，袋鼠形象/3D 模型/头像/字标/图标单独授权不可抄。多助手适配：Codex App Server、ACP×3、Claude Code JSON 流、辅助功能×2；任务编号状态机；语音派单润色、指代消解、回执核对；共享默认关、密钥存钥匙串；并发上限与 CLI 路径本地可配。仅 macOS，只借设计；语音走 MOSS 云端，Tako 不接 |

## 核对记录

- 2026-12-23 18:55 CST：首次建档，五仓基线如上。
- 2026-12-24 13:50 CST：Freefall 2 条、Deepfall 36 条、OpenSky 33 条新提交；Sharkode、Coopanion 无。归类：Freefall 隐私与安全（多语种风险词守卫，对应 guards.py 风险词识别）；Deepfall 填字与手（菜单键/跨窗拖拽/填值留光标/表格读取/关窗后跟随）、气泡与提示（步骤备注中文）、打包与界面（三尺寸/PDF 嵌字体/依赖随插件）；OpenSky 填字与手（扫描码/换行/滚轮/迟结果复核/断连续传）、气泡与提示（小列表不误问）、语音（模型忙重试）、打包与界面（0.9.12/证书兼容）。只借设计，不搬代码。
- 2026-12-25 13:48 CST：Freefall 10 条、OpenSky 6 条、Sharkode 1 条；Deepfall、Coopanion 无。归类：Freefall 隐私与安全（发送前守卫/路径拒写/密文不落日志/重复动作兜底）、填字与手（整字形多字节输入/按键前重聚焦/过期帧兜底）、语音（停后重启引擎不重播旧句）、打包与界面（官方下载+SHA256 校验/启动耗时基准）；OpenSky 填字与手（模糊屏点偏落点复核，UIA 优先）、打包与界面（0.9.14 多语言链接）、成本标注（每帧 token 实测）；Sharkode 隐私与安全（投递守卫/私有中继/本地历史过滤）、气泡与提示（任务通知）、打包与界面（端点可配置）。只借设计，不搬代码。
- 2026-12-25 19:04 CST：新增本体上游 Tako（JoeSangAI/Tako）基线 eea2f11c；新增设计参照仓 Lookout（kangarooking/lookout）基线 43b8cf36。Lookout 对应 Tako：多助手接入与 ACP/A2A 适配层、任务状态机与回执、语音意图整理与追问、桌宠伴生可缩回、隐私默认关与审批不代授权、本地并发/路径配置。注意：仅 macOS 不可搬 Swift 代码；品牌素材单独授权；成熟度未核实（仅 3 条提交）。
