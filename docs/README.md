# RadishMemory 文档索引

本目录承载 RadishMemory 的产品、架构、记忆、隐私、集成和实施真相。

客户端与同步服务的产品方向见[官方客户端与同步服务器连接规划](client-server-connection-plan.md)：同一安装包运行时选择官方端点或用户自部署后端，无需重新编译；详细模式、域隔离与后续验收以该专题为准。

长期研究入口：[长期记忆：参数、外部存储与可验证连续性](long-term-memory-research.md)，用于理解参数记忆、持久化边界和后续评测；不替代当前状态或已冻结契约。

整体目标、阶段与能力关系见[专题地图](topics.md)；近期任务由[current 后续事项](status/current.md#后续事项)进入。下列实现 / 平台条目保留原切片导航，历史摘要不作为另一份当前任务状态。

用浏览器打开[架构与进度图](architecture/architecture-map.html)，可以按模块浏览阶段、上下游与验收证据。导图支持单文件离线使用；从仓库内打开可继续查阅节点依据。

## 建议阅读顺序

1. [当前状态](status/current.md)：现在处于什么阶段、下一步、停止线和当前验证入口。
2. [产品范围](product-scope.md)：为什么做、为谁做、解决什么问题。
3. [系统架构](architecture.md)：数据如何进入、组织、检索、同步和提供给模型。
4. [记忆模型](memory-model.md)：什么是记忆，如何形成、更新、冲突、召回和遗忘。
5. [M0 Canonical Schema](schema/m0-canonical-schema.md)：首批对象的逻辑字段、类型、必填性和跨对象不变量。
6. [隐私与威胁模型](privacy-threat-model.md)：用户信任谁，数据可能在哪里泄露，系统如何失败关闭。
7. [RadishMind 边界](radishmind-boundary.md)：两个项目如何协作而不混淆数据真相。
8. [MVP 路线图](mvp-roadmap.md)：先验证什么，哪些能力后置。
9. [ADR 0002：M0 本地记忆闭环](adr/0002-m0-local-memory-loop.md)：首个可执行切片的范围、处理顺序和失败关闭规则。
10. [M0 合成验收](evaluation/m0-local-memory-loop.md)：固定场景、指标、证据和退出条件。
11. [M0 Fixture 与指标契约](evaluation/m0-fixture-contract.md)：JSON mapping、操作序列、稳定 ID、摘要和指标聚合方法。
12. [ADR 0003：首个同步采用零知识服务](adr/0003-zero-knowledge-sync-first.md)：服务端、受信设备、密钥、恢复、删除和可信计算节点边界。
13. [ADR 0004：RadishMind 首次以可选 Gateway 接入](adr/0004-radishmind-optional-gateway-entry.md)：首次进入阶段、逻辑交换、外发、失败和后续 Workflow 边界。
14. [ADR 0005：M0 实现栈与模块边界](adr/0005-m0-implementation-stack.md)：Rust workspace、SQLite / FTS5、依赖、迁移和验证入口。
15. [Rust 依赖基线](implementation/m0-rust-dependency-baseline.md)：当前 lockfile、第一方依赖图、供应链边界和三平台证据状态。
16. [Phase 1 桌面宿主依赖评审](implementation/phase1-desktop-dependency-review.md)：已授权 UI、系统文件选择、应用目录、production ID / clock 版本、解析图与平台影响。
17. [Phase 1 macOS 桌面宿主交互验收](implementation/phase1-macos-host-acceptance.md)：纯合成数据的真实窗口、AppKit picker、重启、重建、导出与删除 evidence。
18. [Phase 1 Windows 桌面宿主交互验收](implementation/phase1-windows-host-acceptance.md)：Windows ARM64 可见窗口、原生 picker、重启、脱敏与应用数据 ACL 证据。
19. [Phase 1 Linux 桌面宿主交互验收](implementation/phase1-linux-host-acceptance.md)：Debian ARM64 / GNOME Wayland 可见窗口、XDG Portal / GTK picker、重启、脱敏与 Unix ACL / mode 证据。
20. [Phase 1 第三方 notices 与条件平台依赖复核](implementation/phase1-third-party-notices.md)：P1-H05 的 333 项、P1-S03a 的 344 项历史基线及当前两个分发根的 366 项清单、license option、默认字体、bundled SQLite 与 OS 条件面。
    - [Phase 1 桌面中文显示切片](implementation/phase1-desktop-chinese-display.md)：固定随包字体、来源 / 许可证、字形与排版证据，及独立于中文检索的验收边界。
21. [ADR 0006：阶段 1 文本 / Markdown 文件入口](adr/0006-phase1-text-markdown-file-entry.md)：显式选择、路径边界、字节、版本、导出、删除和合成验收。
22. [ADR 0007：阶段 1 本地资料库宿主与显式文件授权](adr/0007-phase1-local-library-host.md)：本地桌面宿主、一次性授权、application service、来源目录、UI 与宿主验收。
23. [ADR 0008：阶段 1 加密内容寻址 Source Vault](adr/0008-phase1-encrypted-source-vault.md)：原始对象认证加密、内容地址、密钥边界、SQLite 协调、迁移、删除与合成验收。
24. [ADR 0009：版本化中文检索](adr/0009-versioned-chinese-recall.md)：冻结字符规则、显式派生索引升级、旧客户端拒绝与降级边界。
25. [ADR 0010：阶段 1 桌面手输资料](adr/0010-phase1-desktop-text-entry.md)：应用内保存、来源绑定、正文更正和历史查阅。
    - [桌面检索与长文阅读](implementation/phase1-chinese-recall.md#reading-position)说明如何从搜索结果定位到正文、核对原文、[从命中行更正笔记](implementation/phase1-chinese-recall.md#edit-hit)和处理失效引用。实际使用反馈见[长期项目用户复核](evaluation/phase1-long-project-value-review.md)。
26. [Phase 1 加密 Source Vault 依赖与密码套件评审](implementation/phase1-encrypted-source-vault-dependency-review.md)：XChaCha20-Poly1305 / STREAM、DEK wrap、系统随机、secret memory、三平台 key provider 与实现前供应链门禁。
27. [Phase 1 Source Vault portable crypto 落地记录](implementation/phase1-source-vault-portable-crypto.md)：P1-S03a package、向量、负向测试、三目标依赖图、许可证 / notices 与 advisory 证据。
    - [Phase 1 Source Vault filesystem adapter 落地记录](implementation/phase1-source-vault-filesystem.md)：P1-S03b envelope、目录 capability、不可覆盖发布、认证回读、attempt 状态与平台证据限制。
    - [Phase 1 Source Vault key provider 落地记录](implementation/phase1-source-vault-key-provider.md)：精确平台依赖、严格读取、私有 bootstrap 编排与真实密钥库分批验收边界。
    - [Phase 1 Source Vault 密钥初始化协调](implementation/phase1-source-vault-key-bootstrap.md)：P1-S04a SQLite 事务资格、v7 维护 checkpoint、并发、提交失败与恢复限制。
    - [Phase 1 Source Vault 正文迁移与恢复](implementation/phase1-source-vault-body-migration.md)：P1-S04b 首个维护切片、v8 状态契约、故障验收和未覆盖范围。
    - [Phase 1 capture 显式放弃与 orphan retirement](implementation/phase1-source-vault-abandonment.md)：维护 v10、精确 target、不可逆决定、终态防重放与故障恢复。
    - [Phase 1 object-backed verify / rebuild](implementation/phase1-source-vault-maintenance.md)：独立维护入口、派生行事务修复、失败关闭与中断恢复。
    - [Phase 1 object-backed 删除执行](implementation/phase1-source-vault-deletion.md)：维护 v11、冻结请求、引用关闭、对象清理与十组件证据。
    - [历史删除请求迁移兼容](implementation/phase1-source-vault-legacy-deletion.md)：维护 v12、原请求 / 闭包校验、旧正文执行凭据与失败恢复。
    - [application 加密用例与生命周期](implementation/phase1-source-vault-application.md)：旧连接关闭、显式准备 / 恢复、读取 / 写入、原请求恢复及派生维护；宿主接入边界。
    - [桌面加密宿主接入](implementation/phase1-source-vault-host.md)：串行 worker、原请求恢复、显式加密 / 维护 UI、日志策略与原生验收边界。
    - [加密资料库读取切片](implementation/phase1-source-vault-reader.md)：认证读取会话、目录 / 检索复用、精确导出衔接与宿主接入限制。
    - [Phase 1 Source Vault inventory reconciliation](implementation/phase1-source-vault-reconciliation.md)：独立 inventory 核对、pending 状态报告、committed staging link 清理与失败关闭边界。
    - [Phase 1 Source Vault 加密 capture 协调](implementation/phase1-source-vault-capture.md)：v9 请求绑定、原子提交、认证回读、幂等恢复与剩余协调范围。
28. [参考系统与研究问题](references.md)：可借鉴的公开实现和需要自行验证的问题。

## 质量与历史记录

- [2026-12-19 桌面中文找回、编辑与对照日终记录](status/2026-12-19-desktop-search-closeout.md)对照当日提交与八轮 macOS 合成明文库观察，说明分行资料漏搜、键盘编辑和历史引用的验证边界。

- [2026-12-14 桌面长文找回与定位日终记录](status/2026-12-14-desktop-search-closeout.md)对照五组提交和七轮原生复验，区分结果预览、正文定位、打开原文和进入编辑的行为。

- [2026-12-13 桌面检索与用户复核日终记录](status/2026-12-13-desktop-search-closeout.md)对照四笔代码提交与各次测试构建，汇总组合检索、键盘回源、加密库切换及自行保存与更正的证据。

- [2026-12-10 桌面检索日终记录](status/2026-12-10-desktop-search-closeout.md)汇总隔夜找回、标题检索、Q04 性能复测、Q06 回源及代码与文档核对。

- [2026-12-05 桌面资料库验收与平台复核](status/2026-12-05-desktop-closeout.md)记录近期代码审阅、macOS 有限技术验收、海棠观测用户复核和 Debian 中文字体证据。

- [2026-11-29 桌面刷新、删除恢复与仓库治理日终记录](status/2026-11-29-desktop-closeout.md)汇总当日提交、原生与合成证据及代码审阅后的文档修订。

- 11 月 23 日收尾前的七个提交、两类旧库升级结果、B2 拒绝后的回执与待办行为，以及下次原生回读入口，见[删除回执升级与恢复日终记录](status/2026-11-23-deletion-recovery.md)。
- [2026-11-15 macOS 文本资料库日终记录](status/2026-11-15-macos-library.md)：当天实现、验收和审阅提交，含启动分流、Q01 / Q03 / Q04、删除回执 v2 与下次准备范围。
- [2026-11-10 有限交付规划收口](status/2026-11-10-planning-closeout.md)：macOS 文本资料库批次、技术与价值出口、验收缺口分工和静态 / 仓库检查结果。
- [收口前的接续流水](status/2026-11-10-planning-history.md)：从 current 提取的原接入进展与历史安排，不作为当前排期或授权。

- [2026-10-24 Source Vault 日终记录与后续事项](status/2026-10-24-source-vault.md)：当天九个既有提交、三平台有限原生证据、文档勘误、虚拟机收尾和下一次建议。
- [2026-10-18 Source Vault 日终记录与后续事项](status/2026-10-18-source-vault.md)：当天四个既有提交、受限观测代码与相关文档复核、D01 / D02 和 M01 副本范围证据，以及下一次继续时的建议。
- [2026-10-13 Source Vault 日终记录与明日事项](status/2026-10-13-source-vault.md)：当天八个既有提交、busy 关闭 / 只读认证会话 / SecItem 读取的代码与文档复核，以及提示未减少后的有限诊断建议。
- [2026-10-09 Source Vault 日终记录与明日事项](status/2026-10-09-source-vault.md)：当天四个提交、原请求恢复 / 锁竞争回归与真实系统取消证据复核，以及 10 月 10 日剩余宿主窗口和跨平台检查建议。
- [2026-10-06 Source Vault 日终记录与明日事项](status/2026-10-06-source-vault.md)：当天三个提交、隔离入口与原生正常 / 受损库验收复核，以及 10 月 7 日恢复交互安排。

- [2026-10-01 Source Vault 日终记录与明日事项](status/2026-10-01-source-vault.md)：当天八个提交、Windows 补丁与 application / 桌面接线复核，以及原生验收准备和 10 月 2 日安排。

- [2026-09-26 Source Vault 日终记录与明日事项](status/2026-09-26-source-vault.md)：当天七个实现提交、代码与文档复核、读取 / 导出验收及 application 生命周期接入安排。
- [P1-S05 隔离原生验收计划](evaluation/phase1-source-vault-native-acceptance.md)：显式验收入口、合成 profile 绑定、真实 Keychain / GUI 授权材料及待验场景。
- [旧检索格式与最小窗口验收](evaluation/phase1-recall-native-acceptance.md)：独立 LegacyUnicode61 旧库、明文 / 加密切换、中文命中、重开和四份精确导出的 macOS 局部结果。[11 月 15 日复验](evaluation/phase1-local-library-quality.md#macos-catalog-and-min-viewport)实测双入口 760×520 原生内容区与选定工作流。
- [Windows / Linux 真实 provider 与 GUI 验收方案](evaluation/phase1-windows-linux-provider-gui-plan.md)：专用普通账户、独立合成库 / slot、串行会话、凭据确认与分层清理范围，以及两平台真实正常链路、重登、导出、删除与保留结果。
- [Keychain 重复提示有限诊断与原生关闭方案](evaluation/phase1-keychain-prompt-diagnostic-plan.md)：2026-10-18 受限观测实现、D01 / D02 实测、M01 身份前置失败与副本范围 v2 冻结；M01 因源码摘要漂移暂缓，当前构建的空库自然 busy 关闭结果见宿主记录。
- [阶段 1 本地资料库质量验收](evaluation/phase1-local-library-quality.md)：production 入口、中文检索、目录、派生修复、性能与回源的关闭条件和实际证据，含明文与加密正文的 macOS 原生问答。
    - [Phase 1 中文找回基线](evaluation/phase1-chinese-retrieval-baseline.md)：固定合成语料、候选相关来源、两种 production 入口与重开 / 重建对照；记录真实漏召回，不替代 Q01 质量门禁。
    - [Phase 1 中文检索候选与兼容方案](evaluation/phase1-chinese-retrieval-candidates.md)包含固定语料比较、相邻短语反例、[星期与组名对照](evaluation/phase1-chinese-retrieval-candidates.md#weekday-variants)、[多处差异的提示](evaluation/phase1-chinese-retrieval-candidates.md#multi-term-check)、[对照卡与引用](evaluation/phase1-chinese-retrieval-candidates.md#comparison-line-check)和[同库分行资料漏搜](evaluation/phase1-chinese-retrieval-candidates.md#role-mixed)。接受范围见 ADR 0009。
    - [Phase 1 版本化中文检索落地](implementation/phase1-chinese-recall.md)记录双入口质量、显式升级 / 降级、旧代码兼容、长文成本与[对照引用的显示和重验](implementation/phase1-chinese-recall.md#comparison-line-context)。
- [2026-10-28 中文显示与检索日终记录](status/2026-10-28-chinese-recall.md)：当天全部提交、代码与文档核对、性能限制和下次建议。
- [2026-11-02 中文找回、成本与原生验收日终记录](status/2026-11-02-chinese-recall.md)：当天四个代码 / 验收提交及最后文档收口、按代码核对的证据更新、保留范围与下次建议。
- [2026-11-08 桌面资料库与加密问答日终记录](status/2026-11-08-desktop-library.md)：当天的实现和原生验收提交、代码与文档复核及保留范围。
- [2026-09-15 Source Vault 日终记录与明日事项](status/2026-09-15-source-vault.md)：当天四批提交、文档复核、密钥初始化证据及正文迁移的下一批范围。
- [2026-09-10 Source Vault 日终记录与明日事项](status/2026-09-10-source-vault.md)：当天提交、代码与文档核对、平台验证、环境收尾及 Linux 下一步。
- [2026-09-05 项目审阅记录](implementation/2026-09-05-project-review.md)：已复现问题、静态发现、风险、验证边界与待决策事项。
- [2026-09-03 阶段基线归档](status/2026-09-03-baseline.md)：M0 至 P1-S03a 的历史批次、CI 与依赖证据，不作为当前任务授权或顺位。

## 治理入口

- [界面与交互评审](governance/agent-collaboration.md#界面与交互评审)记录可选设计工具及源稿、预览和恢复的留档方式。

- [Agent 协作与执行规则](governance/agent-collaboration.md)：工作区、授权、数据边界、验证和交接细则。
- [仓库治理](governance/repository-governance.md)：规则层级、仓库资产、PR、CI、Ruleset 和同步矩阵。
- [ADR 0001：分支、PR 与 Ruleset 治理](adr/0001-branch-and-pr-governance.md)：`dev` / `master` 拓扑、合并方式和回流决策。
- [Ruleset 运维说明](../.github/rulesets/README.md)：远程启用顺序、核对、更新与回滚。
- [文档编写标准与规范](STANDARDS.md)

## 文档维护规则

- 本目录描述目标、边界和长期事实，不把愿景写成已实现能力。
- 阶段状态、近期顺位、临时门禁和“当前不做”只更新 `status/current.md`，不复制回 Agent 根入口或长期专题。
- 架构、协议、存储、加密和删除语义发生变化时，必须更新对应文档并记录决策理由。
- 仓库、协作、分支、PR、CI 或 Ruleset 变化时，同步检查治理专题、ADR、模板、workflow 和检查器。
- 历史推演、实验结果和完整验证流水进入带日期的记录或归档，不堆入索引、根入口或当前状态。
