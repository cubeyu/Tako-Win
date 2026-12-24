# 上游参照仓库基线

> 只借设计，不借代码。上游盯梢心跳每天 13:47 跑一次，比对下表 HEAD sha；新提交按 Tako 路线归类后写进当轮汇报或 STATUS。
> 仓库映射为按描述匹配。若上游 404、改名或搬家，标「未核实」，不自行替换仓库。

| 仓库 | 地址 | 基线 HEAD | 核对日期 (UTC) | 要点 |
| --- | --- | --- | --- | --- |
| Freefall | walidboulanouar/freefall | 88520b21c6afdb85ad616d3486ca6cf988a40eeb | 2026-12-24 05:50 | 0.3.1 发版；守卫扩到拉丁拼写印地语（Hinglish）风险词先问 |
| Deepfall | kingcharleslzy-ai/deepfall | ba562a9b153527d4813e8d975ef095ca178e7bbf | 2026-12-24 05:50 | 0.22.0：菜单收键/跨窗拖拽/填值留光标/表格带行号读；步骤备注走中文；宠物面板三尺寸、PDF 嵌宋体；pypdf/reportlab 随插件带 |
| OpenSky | saadkamal/opensky | 20b21ac1b82d2a05b92a70ff3d1d26b76f81ac3a | 2026-12-24 05:50 | 0.9.12：Windows 每键扫描码、浏览器换行保留；滚轮距离与迟结果复核；断连下载续传；慢连接/杀软证书兼容；语音模型忙时重试 |
| Sharkode Pilot | challmy/Sharkode | 9580c261d07f849057db4126e8b751f47b662ebe | 2026-12-24 05:50 | 无新提交（基线未变）：跨端同步触屏与缩放；本机会话只读、留同意记录 |
| Coopanion | Pal-AI-Lab/Coopanion | d24a554b89ce1a5509cc1782e1e059a7ceadc67a | 2026-12-24 05:50 | 无新提交（基线未变）：v0.2.30；切表情尾巴快甩恢复；启动 3.7s 到 1.2s |

## 核对记录

- 2026-12-23 18:55 CST：首次建档，五仓基线如上。
- 2026-12-24 13:50 CST：Freefall 2 条、Deepfall 36 条、OpenSky 33 条新提交；Sharkode、Coopanion 无。归类：Freefall 隐私与安全（多语种风险词守卫，对应 guards.py 风险词识别）；Deepfall 填字与手（菜单键/跨窗拖拽/填值留光标/表格读取/关窗后跟随）、气泡与提示（步骤备注中文）、打包与界面（三尺寸/PDF 嵌字体/依赖随插件）；OpenSky 填字与手（扫描码/换行/滚轮/迟结果复核/断连续传）、气泡与提示（小列表不误问）、语音（模型忙重试）、打包与界面（0.9.12/证书兼容）。只借设计，不搬代码。
