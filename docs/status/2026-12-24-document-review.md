---
maintenance: frozen
---

# 2026-12-24 文档整改与复核

基于 `dev` 的 `a42c07f`。整理前的[阶段状态与公开摘要](2026-12-24-before-reorganization.md)保留旧链接和结论，后续工作见[当前状态](current.md#下次建议)。

## 已确认的规划

- 阶段 4 的可信多设备闭环为完整 MVP 出口，阶段 5 伴侣体验后置，见[路线图](../mvp-roadmap.md)。
- [P1-S05 技术验收](../evaluation/source-vault-matrix.md#s05)保留三平台证据与十八项场景。发布期的全面兼容另验。PDF / 图片的原进入条件不变。

## 五批整改结果

| 范围 | 处置与复核依据 |
| --- | --- |
| 现状与过期说明 | [安全报告](../../SECURITY.md)按工程原型描述。[隐私模型](../privacy-threat-model.md)分清默认明文、显式对象加密和 FTS 可读正文。真实 Refresh 点击拒绝后返回 `KeyStoreCancelled`，与合成错误和耗时分开。校正 [provider 接入](../implementation/phase1-source-vault-key-provider.md)、[当前依赖](../implementation/m0-rust-dependency-baseline.md)及旧接续建议 |
| 文档结构 | [公开说明](../../README.md)只概述可用范围。[总索引](../README.md)下设决策、实施、验收、验收记录与交接索引。[当前状态](current.md)保留一个近期入口，正文从 30,706 字节减至 10,981 字节。两份研究材料标为参考，保留原路径 |
| 验收证据 | 质量、中文找回、长期项目价值与原生验收四页分出 [11 份实测记录](../evaluation/records/README.md)。加密宿主与检索成本另分出[两份历史记录](../implementation/README.md#历史审阅与实测)。[质量表](../evaluation/phase1-local-library-quality.md#quality-status)逐项区分通过范围与缺口，[价值复核](../evaluation/phase1-long-project-value-review.md#value-decision)区分自主、提示、观察者操作与未测 |
| 三级规划 | [路线图](../mvp-roadmap.md#mvp-exit)管阶段依赖和出口，[六条主线与子专题](../topics.md#子专题主要归属)列出 28 项子专题的归属、协同与原编号，原专题管执行和验收。补齐 [Q05](../evaluation/phase1-local-library-quality.md#q05-跨阶段交接) 的候选选择前硬过滤与跨重启历史查询、[Gateway](../radishmind-boundary.md#集成阶段) 接线与比较条件、[多设备演示](../mvp-roadmap.md#完整-mvp-首个可演示场景)的先同步后删除顺序。真实备份恢复与防回滚独立验收 |
| 自动检查与架构图 | [文档规范](../STANDARDS.md#5-索引与历史记录)、协作与治理同步。检查实际索引目标、章节锚点、架构图导航、来源及[定向复验](../evaluation/replay.md)测试目标与筛选条件。旧批次数字留在历史证据，现行披露单独校验。图中阶段、P1-S05、发布兼容和评测结论分别链接原依据 |

移除过期的现行指引、重复进度和会混跑不同权限场景的命令。保留 ADR、旧版本原始结果、失败记录和暂停项。本轮没有整份方案符合废弃条件，未删除文档，未新建空的 `deprecated/`。

## 整体复核

- 从总索引出发，`docs/` 中 117 份 Markdown 均在三次链接跳转内可达。对照 `a42c07f`，六份拆分文档的 280 个旧锚点均保留。入口从大段说明改为索引后，其他改动文档也未丢失原章节锚点。
- [架构与进度图](../architecture/architecture-map.html)保留 124 个节点的身份、归属与进度状态。用离线无头 Chromium 复核 172 条依赖及反向关系、189 个来源、539 处节点引用，57 处图内来源和 69 处现行文档链接改为直达拆分记录。修正窄屏导航换行后，1440×900、1024×768、768×1024、390×844、320×640 的阶段切换、搜索、筛选、缩放和布局检查均通过，未见脚本或控制台错误。Markdown 章节目标另用静态检查核对。
- [定向复验](../evaluation/replay.md)中 Q01 四组、Q04 两组分别实际运行。与 Cargo 测试清单对账，共覆盖 15 个常规用例。三条 release 成本命令以 `--list` 各选中一项，未重测性能。Windows 两条只核对源文件、测试层级与忽略标记。

- macOS 本地离线 `./scripts/check-repo.sh` 通过。Rust fmt、Clippy 与工作区测试通过，16 组结果合计 541 项通过、0 失败、15 忽略。与 [12 月 19 日](2026-12-19-desktop-search-closeout.md)相比少 1 项，原因是 `a42c07f` 将原先分别由 `q01_candidates` 和 `q01_search` 引入的同一评分测试合并为 `q01_metrics` 下的一项。共享评分与规模样本两条筛选命令已实跑。
- 完整检查后收尾仅涉及文档和 Python 检查器。复跑 `python3 -B scripts/check-repo.py --docs-only`、`python3 -B scripts/check-repo.py`、`python3 -B -m unittest discover -s scripts/tests` 和 `git diff --check`。文档检查覆盖 131 个文件，仓库基线覆盖 389 个文件，64 项检查器测试通过。

## 结论与保留范围

本轮保留六条能力主线、原实施编号与现有阶段顺序。没有改变产品代码、依赖、契约、权限或样本。未重做真人与跨平台原生验收、系统凭据操作、远程 CI 或发行验证。完整阶段 1、P1-S05 和价值判断各按原证据保留缺口。M01 与 VoiceOver 维持暂缓。后续仍按[当前状态](current.md#下次建议)先做单条部分匹配时自主改词的离屏对照。
