# RadishMemory 当前状态

**12 月 19 日，桌面[对照卡可在引用前显示同一行的名称](../implementation/phase1-chinese-recall.md#comparison-line-context)。** [离屏对照](../evaluation/phase1-chinese-retrieval-candidates.md#comparison-line-check)中，能看全名称的从 12/28 增至 28/28，打开引用仍落在原字节。连续更正后刷新对照，历史引用保留原版，已知过期的搜索结果撤下。另有前文重复查询词的样本，结果卡和点击命中行后能看全名称的均从 9/24 增至 24/24。未做新增真人复验。

[同库两份安排的离屏对照](../evaluation/phase1-chinese-retrieval-candidates.md#role-mixed)发现，带「请问」时，正确安排若分行书写，18 次都只返回了另一组的安排。将「请问」替换成两份资料都未提到的「加急」，候选和排序相同。保持原查询、检索阈值和排序。

**12 月 19 日，桌面资料部分匹配可[同时指出两个查询词的差异](../implementation/phase1-chinese-recall.md#multi-term-hint)。** [同日相似资料离屏对照](../evaluation/phase1-chinese-retrieval-candidates.md#multi-term-check)中，120 条条件不符的候选里，至少指出一个组名、物品或地点差异的从 24 条增至 120 条。21 条无答案查询仍返回候选。检索、排序、高亮与回源不变，提示能否减少真人误选尚未知。

**12 月 19 日，中文资料部分匹配已[排除明确的星期冲突](../implementation/phase1-chinese-recall.md#weekday-conflict)。** [四库离屏重放](../evaluation/phase1-chinese-retrieval-baseline.md#weekday-check)中，7 个只返回其他星期资料的查询均变为零条。94 条查询共排除 11 条星期不符的结果，保留全部 64 条精确结果和银杏组长句。仅处理查询和候选句中独立写出的单一星期，不推断日历日期。同日异组仍会误匹配。

**12 月 19 日，[榕溪自然课自主搜索](../evaluation/phase1-chinese-retrieval-baseline.md#banyan-native)中，参与者改写后找对藤萝组周六领取地点。** 未确认首次查询是否为空或是否受提示影响。星期冲突修复在关窗后完成，仅有离屏证据。

桌面资料搜索已增加[零结果提示](../implementation/phase1-chinese-recall.md#empty-search-hint)。保留输入和筛选，未分词时建议用空格拆词，已分词时提醒核对必要条件。[离屏对照](../evaluation/phase1-chinese-retrieval-baseline.md#empty-search-check)中，松汀风筝节三次查询仍为 0 → 4 → 0，四条结果的顺序、高亮和原文位置不变。

**12 月 19 日，[河湾读书会键盘复验](../evaluation/phase1-chinese-retrieval-baseline.md#keyboard-edit-native)未完成编辑。** 参与者改写查询后找到标题，回车后不知道如何编辑。第二次查询仅部分匹配标题，没有可定位的正文行。关窗重开仍只有原始 v1。关窗后已补上键盘编辑提示，修复目录选择后焦点丢失和从标题打开草稿后首次输入丢失的问题。[两个标题入口的对照](../evaluation/phase1-chinese-retrieval-baseline.md#keyboard-title-check)限离屏。

**从正文命中行进入编辑已有[明文和合成加密离屏回归](../evaluation/phase1-chinese-retrieval-baseline.md#keyboard-edit-check)。** 输入保留在选中词前，放弃草稿后可继续操作同一版本的编辑按钮。另一实例更正后，旧行不会打开过期草稿，重查仍命中时聚焦新版标题。真人尚未走到这条路径。

**12 月 19 日，[松汀风筝节真人复验](../evaluation/phase1-chinese-retrieval-baseline.md#kite-native)中，参与者改写查询后从多条结果中找到两组的周六地点，正确报告没找到海棠组。** 整句最初零命中，去掉「发放」并用空格分词后找到资料，追加海棠组又为零。关窗后[离屏复核](../evaluation/phase1-chinese-retrieval-baseline.md#kite-check)确认 0 → 4 → 0。参与者只注意到关键词高亮。三次均未返回部分匹配卡，排除误匹配的提示效果仍待验。

此前的[临溪木作展蓝桉组自主查询](../evaluation/phase1-chinese-retrieval-baseline.md#free-search-native)只返回一个结果。参与者根据高亮组名确认「石榴厅西门」，点开了资料，未注意其他提示。[离屏对照](../evaluation/phase1-chinese-retrieval-baseline.md#free-search-check)中，部分说法没有结果，库中不存在的组也可能匹配相似资料。

[银杏组指定原句](../evaluation/phase1-chinese-retrieval-baseline.md#partial-search-native)只返回南园 v2，预览可读到「月桂厅北门」。[中文长句部分匹配](../implementation/phase1-chinese-recall.md#partial-search)仅在桌面资料搜索精确结果为空时尝试，普通检索和问答保持精确模式。

**12 月 19 日，[临溪木作展复验](../evaluation/phase1-long-project-value-review.md#edit-highlights-native)中，参与者确认[编辑框高亮](../implementation/phase1-chinese-recall.md#edit-highlights)帮助其一眼认出目标句。** 在 macOS 合成明文库中，参与者从搜索结果目标行进入编辑，保存后南园 v2 只改了领取地点，历史 v1 和北园 v1 未变。明文与合成凭据加密库另有[离屏对照](../evaluation/phase1-long-project-value-review.md#edit-highlights-check)。参与者已熟悉入口，首次发现性未验。

**[云杉合唱周复验](../evaluation/phase1-long-project-value-review.md#edit-hint-native)中，参与者自行点了关键词行，打开编辑框后无需滚动就能看到领取地点，仍需目视找词。** 当时的编辑框没有高亮。小剧场更正为 v2，历史 v1 和音乐厅笔记未变。参与者此前用过该入口，未说明是否受[编辑位置提示](../implementation/phase1-chinese-recall.md#edit-hint)影响。原生复验限 macOS 合成明文库，另有[提示离屏对照](../evaluation/phase1-long-project-value-review.md#edit-hint-check)。

**改动前，macOS 明文长笔记更正和找回通过，编辑定位在操作提示后通过。** [青岚灯会复验](../evaluation/phase1-long-project-value-review.md#edit-hit-native)中，参与者选对笔记，从标题进入编辑，手动滚到末尾更正了地点。提示改点交接行后，编辑器第一屏直接显示目标句。独立副本重开后，旧地点只留在历史版本，另一份笔记未变。

**阅读定位已在 macOS 合成明文库复验。** [桐湖陶艺节复验](../evaluation/phase1-long-project-value-review.md#preview-line-jump-native)中，参与者一次查询选对第二份长笔记，点交接行读到预览未显示的封条规定，打开原文后仍为现行 v2 的 `3895..4134`。从标题打开同一结果需要翻三段。参与者事先知道定位功能。命中行键盘操作和加密库定位仅有离屏证据。[12 月 14 日提交与七轮复验](2026-12-14-desktop-search-closeout.md) · [明文与合成加密编辑回归](../evaluation/phase1-long-project-value-review.md#edit-hit-regression)

**macOS 文本资料库有限技术验收已于 2026-12-05 通过。** 在已显示原文的加密库中，所有者拒绝一次工具栏刷新触发的钥匙串提示，窗口返回 `ListSources … KeyStoreCancelled`，旧正文、标题和来源列表持续撤下。关窗后库文件与封存件一致。海棠观测已完成一轮短间隔用户复核。参与者用同一查询读回更正后的安排，删除并重开后目标零命中，归档对照仍可回源。[用户复核记录](../evaluation/phase1-long-project-value-review.md) · [刷新拒绝记录](../evaluation/phase1-encrypted-refresh-native.md#bundled-a-refresh-denied) · [有限批次清单](../evaluation/phase1-local-library-quality.md#finite-desktop-closeout)

**2026-12-10 改进搜索入口后，参与者在新任务中无提示发起查询。** 榆岸步道隔夜复核首先卡在搜索入口。新版在目录前提供带常驻标题的搜索区，同一参与者用新的 20 条合成资料自行查询并回报正确的现行记录。标题匹配期望另有记录。[隔夜复核](../evaluation/phase1-long-project-value-review.md#2026-12-10-榆岸步道隔夜找回) · [入口复验](../evaluation/phase1-long-project-value-review.md#2026-12-10-搜索入口复验)

**macOS 明文与加密库均已通过原生标题检索复验。** `HanPhraseV2` 在同一个搜索框匹配标题和正文。两种隔离合成库的结果均为 1 条 → 15 条 → 1 条，14 条仅标题命中有标记，各从中选一条逐字节对照原文。加密副本切回正文检索并正常关窗后，21 个密文对象摘要一致，资料库完整性检查通过。[原生明文结果](../evaluation/phase1-chinese-retrieval-baseline.md#2026-12-10-macos-原生明文标题检索复验) · [原生加密结果](../evaluation/phase1-chinese-retrieval-baseline.md#2026-12-10-macos-原生加密标题检索复验)

**Q06 标题命中的鼠标和键盘回源均已通过 macOS 明文原生复验。** 更正后激活旧结果会撤下旧原文并重算查询。键盘焦点直接到达同一资料的现行结果。两版原文保留 `Title match` 且字节与输入一致。明文与合成加密的离屏回归也已通过。按所有者决定，VoiceOver 兼容暂缓。[键盘与刷新焦点](../evaluation/phase1-chinese-retrieval-baseline.md#2026-12-13-q06-原生键盘与刷新焦点) · [鼠标回源与跨进程更正](../evaluation/phase1-chinese-retrieval-baseline.md#macos-明文原生回源与跨进程更正)

**新库默认同时搜索标题和正文，已有库保持原格式。** [青屿灯展复核](../evaluation/phase1-long-project-value-review.md#2026-12-13-青屿灯展)中，参与者首次误选，加词后找到现行通知。按所有者确认的 [ADR 0009 修订](../adr/0009-versioned-chinese-recall.md#2026-12-13-新库默认与跨字段查询)，`HanPhraseV2` 可将多个词分布在同一版本的标题和正文中。新版 macOS 明文窗口用「青屿灯展 松风廊」只找到现行通知，两处均高亮。既有加密库的独立副本用「信标 文件名」在启用前、启用后和切回后分别返回 0、1、0 条，21 个密文对象未变。组合命中不作为问答证据。标题词项保存在本地明文索引，旧客户端可能拒绝新库。[明文组合搜索与高亮](../evaluation/phase1-chinese-retrieval-baseline.md#2026-12-13-组合搜索与高亮) · [加密库切换与回源](../evaluation/phase1-chinese-retrieval-baseline.md#2026-12-13-macos-加密库组合搜索与回源)

[专题地图](../topics.md#当前五项后续的任务与验收链)路由职责与证据，近期顺位见[后续事项](#后续事项)。检索基线与之前的验证见[12 月 13 日代码与构建对照](2026-12-13-desktop-search-closeout.md#代码与文档对照)、[12 月 10 日桌面检索记录](2026-12-10-desktop-search-closeout.md)和[11 月 10 日归档](2026-11-10-planning-history.md)。

## 当前阶段

`Phase 1 encrypted desktop integration; macOS minimal native loop verified; extended acceptance pending`

已通过的 **macOS 文本资料库有限技术验收** 覆盖默认明文与显式加密对象两种入口的所选用户路径。技术批次、产品价值、完整 P1-S05、完整阶段 1 和发布分别判断。有限范围与退出条件统一见[质量验收](../evaluation/phase1-local-library-quality.md#finite-desktop-closeout)，原生执行结论按实际构建及场景记录。

M0、文本 / Markdown 文件入口和本地桌面宿主已建立；原始对象加密已完成独立 portable crypto 与 filesystem adapter 实现，并具备 macOS 本机、Windows ARM64 / NTFS、Linux ARM64 / ext4 的合成运行证据，现已接入显式 application 加密用例与桌面 worker / 恢复界面。启动引导按格式和迁移状态分流。默认入口的存储方式见[已接受的边界](#已接受的边界)。P1-S04a 的 v7 仅用于显式维护入口的密钥准备 checkpoint；P1-S04b 的 v8 承载正文迁移状态与已迁移对象库，后续 v9 供显式加密 capture 协调，v10 增加显式放弃与终态记录，v11 增加既有 DeleteRequest 下的对象删除执行 checkpoint，v12 保存历史正文缺失的原执行凭据引用；默认 `LocalLibrary` 入口拒绝 v7 / v8 / v9 / v10 / v11 / v12，显式加密入口只接受迁移完成的 v8 至 v12。项目具备受约束的工程原型。固定中文语料已完成独立人工复核和双入口复验。明文和显式加密库的分页与正文后段回源已有 macOS 原生证据。默认 v6 派生修复的正常路径和读锁失败恢复已有 macOS 常规窗口证据，跨平台仍待验。

P1-S03c-2 的独立 provider、macOS 构建与合成验证见[落地记录](../implementation/phase1-source-vault-key-provider.md)，三平台 locked CI 由下述 PR #4 复验；macOS 最小真实密钥库 / GUI 正常链路、受损库边界、权限故障下的三条原请求恢复路径及外部 SQLite 持锁下 GUI 失败恢复已验收；双 GUI 交替与精确导出也已通过。新签名副本首次误加的 Prompt 常许许可已按追加授权精确撤销；重新交接拒绝后，真实 `KeyStoreCancelled` 显式打开失败关闭通过。其它系统错误 / 操作阶段、失败窗口与平台仍待验收。P1-S03b 实现与证据见[filesystem adapter 落地记录](../implementation/phase1-source-vault-filesystem.md)；实现范围为独立 Source Vault package 与 Windows 文件身份 adapter，没有修复既有文本产品质量缺口。已确认问题、静态发现和待测风险见[2026-09-05 项目审阅](../implementation/2026-09-05-project-review.md)；截至 2026-09-03 的详细提交、三平台 CI、依赖数量与 M0 完成流水见[阶段基线归档](2026-09-03-baseline.md)。

## 能力与证据

| 能力 | 已成立 | 当前限制与真相源 |
| --- | --- | --- |
| M0 领域与存储 | canonical core、SQLite v6、来源 / 记忆 / 事件、FTS5、本地删除与真实 M0 runner 已经建立 | [ADR 0002](../adr/0002-m0-local-memory-loop.md)；runner 编排不等于 production 历史查询与上下文编译接口 |
| 字段与 fixture | M0 字段级 canonical schema 定义九种顶层对象；fixture 固定 12 个场景的 86 个有序操作和 12 个指标 gate | [M0 Canonical Schema](../schema/m0-canonical-schema.md)不绑定数据库、生产 ID 编码或语言类型；[M0 Fixture 与指标契约](../evaluation/m0-fixture-contract.md)说明实际证据限制 |
| 文件入口 | `radishmemory-file-entry` 的 P1-I01 file snapshot contract、P1-I02 atomic source capture、P1-I03 exact export、P1-I04 lineage deletion 已落地 | [ADR 0006](../adr/0006-phase1-text-markdown-file-entry.md)；`SourceCaptureStore` 原子提交，`P1-F01` 至 `P1-F18` 已有三平台证据，故障 seam 仅 opt-in `acceptance-test-support`；不代表完整 importer / exporter 已实现 |
| 本地宿主 | P1-H02 application service、P1-H03 source catalog、P1-H04 desktop UI、P1-H05 host acceptance 已有实现及合成宿主证据 | [ADR 0007](../adr/0007-phase1-local-library-host.md)的 `P1-HF01` 至 `P1-HF12` 保留历史记录；[Q02 第 201 条](../evaluation/phase1-local-library-quality.md#2026-11-08-q02-桌面目录分页与页外选择)双入口合成回归已通过，macOS 明文库原生窗口已验证第二页与页外回源，并通过[系统文件选择器验收](../evaluation/phase1-local-library-quality.md#macos-原生页外文件更新与精确导出)和[页外文件删除重开](../evaluation/phase1-local-library-quality.md#macos-原生页外文件删除与重开)；[Q03 默认 v6 派生修复](../evaluation/phase1-local-library-quality.md#2026-11-08-q03-默认-v6-启动失败后的派生修复)与显式加密入口的正常修复均有 macOS 真实 GUI 证据。默认 v6 已补[读锁失败与恢复](../evaluation/phase1-local-library-quality.md#q03-plaintext-busy-native)，其它原生故障及跨平台仍待验 |
| 加密 Source Vault | P1-S01 storage contract、P1-S02 dependency and cipher review、P1-S03a portable crypto dependency landing 已完成对应范围；P1-S03b immutable object filesystem adapter 已通过 macOS 合成验证、Windows ARM64 / NTFS 提升权限与普通用户验收、Linux ARM64 / ext4 普通用户验收 | [ADR 0008](../adr/0008-phase1-encrypted-source-vault.md)的 `P1-SF01` 至 `P1-SF18` 尚未全部实现；object adapter 的 Windows 文件身份替换缺陷已修复并通过普通用户 / ACL 回归；P1-S03c-2 独立 key provider 已实现并有 macOS 构建与合成测试证据；P1-S04a 已建立密钥初始化 checkpoint；正文迁移 / 恢复、加密 capture、inventory reconciliation 及显式放弃 / 精确 orphan retirement 合成切片已落地；独立 object-backed verify / rebuild、删除执行及历史请求接管已实现；认证读取、目录 / 检索及精确导出组合验收已通过；显式 application 打开 / 恢复、读取、原请求 capture / 删除及派生维护已接入；桌面后台接线与原请求恢复已实现并通过合成测试；macOS 最小正常链路、受损库边界及权限故障下的原请求重试 / 精确放弃 / 原删除授权恢复已完成真实 Keychain / GUI 验收；外部 SQLite 持锁下 GUI 失败恢复、双 GUI 交替及精确导出已通过；误加的 Prompt 常许许可已精确撤销，真实系统交互返回 `KeyStoreCancelled` 的空库及有资料库显式打开均已观察到失败关闭；当前 Linux / Windows ARM64 的默认构建与常规合成测试已通过，Windows 另通过显式 reparse 与普通用户 ACL 验收；Windows / Linux ARM64 两轮真实 provider / GUI 正常链路、重登后五份精确导出与应用层删除均已通过；Linux 新账号失效 default 已按追加授权修复，重登后本批 collection 由用户解锁；其它系统错误 / 操作阶段继续待验 |
| 用户价值 | 桌面可直接保存纯文本和 Markdown，也可导入文件。可搜索、从高亮行定位到正文、在相同位置打开原文、更正、查阅历史、精确导出及删除 | [手输资料规则](../adr/0010-phase1-desktop-text-entry.md)已有实现。明文手输有 macOS 常规窗口证据，[加密手输与双入口筛选 / 对照](../evaluation/phase1-local-library-quality.md#macos-text-workflows-760)有 macOS 760×520 原生证据。跨平台手输及明文 760×520 原生手输待验。尚无完整记忆控制台、模型问答、PDF / 图片解析、向量、同步、恢复或签名发行包 |

## 已确认待实施的客户端方向

2026-10-12 已确认[客户端连接规划](../client-server-connection-plan.md)：同一个官方安装包运行时支持官方零知识同步端点与用户自部署后端，无需重新编译。该目标归入阶段 4；本轮只更新产品和客户端文档，同步服务与服务器选择尚未交付，当前本地加密桌面集成顺位不变。

## 当前顺位

本节保留旧链接入口；唯一顺序见[后续事项](#后续事项)。已实现的桌面手输、筛选、对照、本地摘录式 mock 问答及跨窗口失效分别沿[质量证据](../evaluation/phase1-local-library-quality.md)核对；原接入进展与平台历史见[归档](2026-11-10-planning-history.md#当前顺位)。

## 已接受的边界

| 数据与接入边界 | 当前保证与限制 |
| --- | --- |
| 默认桌面正文 | `SQLite v6 inline plaintext body` |
| 显式对象加密范围 | 受管原始正文，不覆盖 SQLite metadata、FTS、派生数据 |
| FTS | 保存完整可读正文 |
| 跨 provenance 物理去重 | 禁止 |
| 零知识同步 | 未实现 |
| 可信计算节点 | 后置，显式可选 |
| RadishMind 首次接入 | 仅可关闭的 Model Gateway |
| 首次接入排除项 | Workflow、Tooling、RAG 数据 owner、Session owner、业务写回 |

- [ADR 0005](../adr/0005-m0-implementation-stack.md)冻结 Rust 2024 模块化单体，首个工具链固定为 Rust `1.96.0`。当前依赖、manifest / lockfile 和 notices 以[Rust 依赖基线](../implementation/m0-rust-dependency-baseline.md)及[第三方 notices 记录](../implementation/phase1-third-party-notices.md)为准。
- P1-S02 已选择 `radishmemory.xchacha20poly1305-stream-be32/1` 与 `radishmemory.xchacha20poly1305-dek-wrap/1`；P1-S03a 已使 portable manifest / `Cargo.lock` / notices 和 cipher 实现落地；P1-S03b 复用该依赖与 AAD，新增严格 envelope、不可覆盖发布及精确 attempt 检查；Windows 使用单独审阅的最小文件身份 adapter，P1-S03c-2 另落地独立 provider；后续已完成 macOS 最小真实系统 key store 正常链路验收。
- 原始对象按 source version 独立认证加密。publish → SQLite commit → read-back 必须完整成立。未知 profile、缺 key、认证失败或 ambiguous state 失败关闭，不回退旧 BLOB 或外部原件。
- 当前整文件片段使全文索引保留可读正文，不能简化为“只有少量元数据未加密”。历史明文、进程内明文、交换区、快照、备份和用户导出仍在该保证之外。
- [ADR 0003](../adr/0003-zero-knowledge-sync-first.md)选择零知识同步服务作为规划方向，客户端与服务端的支持范围按各自验收证据判断。
- [ADR 0004](../adr/0004-radishmind-optional-gateway-entry.md)将上表的首次接入放在完整 MVP 阶段 3。本地能力不依赖 RadishMind。

## 当前停止线

- 不将独立 adapter 或文档更新视为产品缺陷已修复，不扩大 P1-H05、M0 fixture 或 portable crypto 的证据范围；P1-S03b 已有平台证据不替代其它 Linux / Windows 文件系统、架构、真实断电、SQLite / host 验收。
- 不在 `P1-S03b` 至 `P1-S05` 完成前声明加密 Source Vault 可用，不进入 PDF / 图片解析；真实 key store、migration 与宿主接入须分别授权和验证。
- 不将原始对象加密表述为整个资料库静态加密；不声明零知识同步、取证级永久删除、备份可恢复或生产可用。
- 不使用真实个人资料进行仓库 / CI 验收；不自动接入模型、网络、同步或兄弟项目，不增加虚拟形象、图数据库或微服务。
- 不改变数据所有权、canonical schema、记忆确认、权限失败关闭、许可证或远程治理；待决策建议须先明确影响再取得范围确认。

## 当前验证入口

- 仅小型文案改动使用 `python3 -B scripts/check-repo.py --docs-only`，人工复核术语。
- 治理、工作流或检查器改动运行 `python3 -B scripts/check-repo.py` 并核对相关负例。Rust 和跨模块变更按下方完整入口及受影响路径验证。PR 检查范围不变。

原逐批命令、数量、提交、平台准备与运行 / 清理事实完整保留于[整理前验证流水](planning-before-alignment-2026-11-01.md#当前验证入口)，按其链接进入原证据。旧批次“未执行”与后续新增结果按日期区分，不将历史记录当今天的运行状态；本批文档验证另见[整理记录](2026-11-01-planning-alignment.md)。

| 范围 | 标准与实际结果入口 | 结论限制 |
| --- | --- | --- |
| M0 / 文件 / 宿主 | 原 ADR、[fixture](../evaluation/m0-fixture-contract.md)、[能力地图](../topics.md#子专题主要归属)与原平台记录 | 固定场景、runner 与真实产品入口分列，不扩大既有验收 |
| Source Vault 与 application / host | [宿主记录](../implementation/phase1-source-vault-host.md)、[原生验收](../evaluation/phase1-source-vault-native-acceptance.md) | 默认 v6、维护 v7 与已迁移 v8–v12 分开；FTS 明文、evidence_digest、原请求关闭及其它错误窗口仍按原边界 |
| Windows / Linux 正常链路 | [集中平台记录](../evaluation/phase1-windows-linux-provider-gui-plan.md)及其原输入 / 构建记录 | 10 月 24 日两轮正常链路已有记录。[Debian 新字体构建与无窗口回归](../implementation/phase1-desktop-chinese-display.md#debian-arm64-font)已通过，Linux 可见窗口、Windows 新字体与跨平台中文格式切换仍待验 |
| 中文检索、显示与质量 | [检索修复](../implementation/phase1-chinese-recall.md)、[中文显示](../implementation/phase1-desktop-chinese-display.md)、[质量标准](../evaluation/phase1-local-library-quality.md) | 标签、性能、原生窗口和跨平台分别验收；Q01 / Q04 / P1-S05 继续开放 |
| Keychain 有限诊断 | [诊断计划](../evaluation/phase1-keychain-prompt-diagnostic-plan.md)与原日期记录 | D01 / D02 观测不解释系统内部原因，M01 保持暂缓，旧冻结件不改写 |

当前维护与读取入口接受已完成迁移的 v8 至 v12，正文迁移入口仍仅接受 v7 / v8，普通产品入口仍为 v6。删除中的对象与历史正文缺失凭据须复验，verify / rebuild / reconciliation 不自动推进删除；详见[历史请求兼容](../implementation/phase1-source-vault-legacy-deletion.md)。数据库身份检查已修复 Unix 额外文件描述符关闭导致的 POSIX 锁释放，并分离单对象与数据库大小限制；[读取记录](../implementation/phase1-source-vault-reader.md)保存跨进程证据。每次读取的全库认证成本、持锁期间的操作串行化及产品 R01 至 R06 缺口尚需后续处理。

macOS / Linux：

```bash
./scripts/check-repo.sh
./scripts/check-m0-fixtures.py
```

日常 PR 的可移植 Rust 回归由 Linux amd64 与现有 Windows 矩阵执行。涉及 macOS 原生桌面、文件授权或 Source Vault 的变更，在本机 macOS 另跑以下包级回归。涉及真实 Keychain 或窗口的验收须使用对应批准的合成场景。

```bash
cargo test --locked --offline --all-targets --all-features -p radishmemory-desktop -p radishmemory-source-vault -p radishmemory-application
```

Windows：

```powershell
pwsh ./scripts/check-repo.ps1
```

这些是既有检查入口，不授权安装、联网、GUI、VM、真实 key store 或重跑旧操作包；按当前任务的明确范围执行。

## 后续事项

近期执行顺序在本节维护。原生窗口和系统操作按当次范围授权。

### 下次建议

**下一步优先评估只返回一条部分匹配、正确资料却被漏掉时，用户如何修改搜索条件。** 沿用[分行资料与无答案的同库对照](../evaluation/phase1-chinese-retrieval-candidates.md#role-mixed)，离屏比较在查询框手动改词与从结果卡选词回到查询框的操作成本，后者只做实验。核对改写前后哪些条件仍保留、能否找回正确原文、无答案时是否会误导。用[不同职责的反例](../evaluation/phase1-chinese-retrieval-candidates.md#role-variants)检查组名与领取地点同时高亮但分属不同安排的情况。

[更正对照](../evaluation/phase1-chinese-retrieval-candidates.md#revision-variants)中，相同的现行安排可能来自改地点或改组名，固定优先某个字段会选错其中一份。保留[星期与长句](../evaluation/phase1-chinese-retrieval-baseline.md#weekday-check)、[标题与邻行](../evaluation/phase1-chinese-retrieval-candidates.md#group-variants)及[多处差异](../evaluation/phase1-chinese-retrieval-candidates.md#multi-term-check)回归。暂不扩展提示数量，不自动改写查询或扩大历史检索范围。不再安排单独的相似资料窗口或逐条提示的真人复验，提示效果留待日常使用反馈。

[键盘编辑](../implementation/phase1-chinese-recall.md#keyboard-edit)保留离屏回归，不再单独安排标题入口和正文行定位的真人复验。提示是否容易发现留待日常使用反馈。VoiceOver 仍暂缓。

加密库切换检索格式的等待与失败恢复已完成[合成凭据回归](../evaluation/phase1-chinese-retrieval-baseline.md#encrypted-search-credential-loads)。后续原生复验需能区分维护、提交后目录与版本读取，再针对指定位置观察系统授权和资料撤回。跨平台与完整 P1-S05 各按原判据处理。

### 已验证事项与阶段边界

1. **启动引导限定原生验收已通过。** 2026-11-15 的六个隔离窗口覆盖四类启动状态。LLDB 在唯一一次显式打开前的密钥观测点零命中，正对照只查询指定合成条目属性并返回 `KeyMissing`。详见[启动引导原生记录](../evaluation/phase1-local-library-quality.md#desktop-startup-native)。
2. **所选 macOS 用户路径与质量已完成有限技术验收。** [加密库 201 条分页](../evaluation/phase1-local-library-quality.md#macos-catalog-and-min-viewport)、[加密手输和双入口 760×520 筛选 / 对照](../evaluation/phase1-local-library-quality.md#macos-text-workflows-760)、[固定中文语料的独立人工复核与双入口对账](../evaluation/phase1-chinese-retrieval-baseline.md#q01-human-recheck)已通过所选范围。本批适用的失败与恢复结果见[有限批次清单](../evaluation/phase1-local-library-quality.md#finite-desktop-closeout)。[Q03 明文修复遇读锁失败与恢复](../evaluation/phase1-local-library-quality.md#q03-plaintext-busy-native)已通过。[此前的有资料凭据失败试验](../evaluation/phase1-local-library-quality.md#macos-populated-key-failure-attempt)中，显式加密打开和刷新均正常返回。12 月 5 日的独立窗口已验证刷新遇真实拒绝后的正文撤回。[待处理采集](../implementation/phase1-source-vault-host.md#macos-pending-capture-close)已通过单个发布失败场景的 macOS 取消关闭、确认关闭与独立重开。[删除回执 v2](../implementation/phase1-source-vault-deletion.md#deletion-evidence-v2-implementation)已接入明文、加密与 M0 runner 的生成和回读。已有库经显式升级后允许继续写入回执。[明文旧库](../evaluation/phase1-local-library-quality.md#macos-plaintext-receipt-result)与[使用既有系统凭据的加密旧库](../evaluation/phase1-encrypted-receipt-upgrade-native.md#native-result)均已通过各自的 macOS 原生升级验收。[旧客户端重开](../evaluation/phase1-encrypted-receipt-upgrade-native.md#legacy-desktop-reopen)已验证两种格式升级后均被旧版拒绝，窗口保持资料视图关闭，退出后文件与封存件一致。影响本批的安全 / 一致性缺口仍阻塞对应能力，缺口归属见[Source Vault 整合清单](../evaluation/phase1-local-library-quality.md#source-vault-closeout)。
   - **B 单已通过 macOS 限定原生验收。** 已执行但缺回执的原请求经 B1 升级后保留首次执行及 10 项结果。B2 继续一次后得到唯一 v2，B3 重开后无待办，检索零命中，终态文件与 B2 一致。[逐窗结果与证据](../evaluation/phase1-encrypted-deletion-recovery-native.md#native-window-result)
   - [桌面凭据读取与正文撤回](../evaluation/phase1-local-library-quality.md#desktop-credential-loads)已通过合成回归。导入、更新、新建与更正各省一次加载，重试或放弃原请求后遇到目录读取拒绝即停。已验证加密打开与刷新在入口和交付前遇拒或取消后的资料撤回。点击工具栏刷新时，当前帧即撤下旧正文，命令因 worker 断开而未送达时也保持关闭。真实 Keychain 只在能针对指定操作观察拒绝时再验。
   - [加密库检索切换](../evaluation/phase1-chinese-retrieval-baseline.md#encrypted-search-credential-loads)在有一份资料且对照区为空时，每次切换加载凭据 3 次，搜索、点选和查看原文各 1 次。确认切换当帧撤下资料，等待时提示系统可能多次请求访问。启用遇拒、切回遇取消及派发失败均已离屏验证。系统提示次数与等待时长未测。
   - 有资料库的同一原生打开按钮已完成两项对照。[持锁打开](../implementation/phase1-source-vault-host.md#populated-open-lock-control)在凭据读取前返回 SQLite 错误码 5。[无锁打开](../implementation/phase1-source-vault-host.md#populated-open-unlocked)中，所有者报告选择「允许」，入口与交付前的凭据查询均成功，窗口显示原活动来源，关闭后副本与封存件一致。单次打开验收已收尾。
   - **有资料库打开取消已验证失败关闭，新合成库已验证正常刷新和独立重开回源。** 复用 A 单条目时，分步复验在打开阶段取消第二次钥匙串提示，窗口报告 `KeyStoreCancelled` 且资料未显示。新合成库用同一构建完成密钥准备、迁移和显式打开，读到 66 字节原文，单次正常刷新后原文面板撤下且来源保留。12 月 3 日沿用原构建和已迁移的 v8 库，在独立进程显式打开后再次读回同一原文。两次正常流程均未见钥匙串提示。独立重开关窗后，数据库、profile 与密文摘要保持，SQLite 完整性及外键通过。A 单临时包装后成功显示 60 字节原文，并在一次刷新中采样到真实钥匙串读取。等待时来源与旧原文撤下，所有者允许后来源恢复，旧原文未重绘。关窗后库文件摘要一致。合成回归继续覆盖点击当帧、拒绝及取消。[有资料库打开取消](../evaluation/phase1-encrypted-refresh-native.md#native-open-cancelled) · [新合成库的原生正常刷新](../evaluation/phase1-encrypted-refresh-native.md#fresh-slot-native-result) · [独立重开](../evaluation/phase1-encrypted-refresh-native.md#fresh-slot-reopen-result) · [归因与复验条件](../evaluation/phase1-encrypted-refresh-native.md#refresh-prompt-retest-gate)
   - **发布失败后的待处理采集关闭与重开已通过 macOS 限定原生验收。** 取消关闭保留窗口和内存原请求。确认关闭后 SQLite v9 保留一个 `prepared` 采集及其暂存密文。独立重开可回读既有 v1，界面保留待办，内存重试入口消失。两窗均正常退出，恢复原目录权限，重开前后的库文件与暂存摘要一致。[逐窗原生结果](../implementation/phase1-source-vault-host.md#macos-pending-capture-close)
   - **加密回执提交失败的 SQLite 回归已通过。** 回执 `COMMIT` 被延迟外键拒绝后，新回执不可读回，原请求与已退役状态保持。恢复后提交同一回执，只保留一次删除执行、十项组件结果和一条 v2 回执。[回执提交失败复核](../implementation/phase1-source-vault-deletion.md#evidence-commit-failure)
   - **有限技术出口已通过。** A 单 v11 副本已显示 60 字节原文，所有者确认准备提示清空后，唯一一次工具栏刷新遇拒。等待和返回后旧资料均已撤下，关窗后五项摘要匹配。此前只在打开阶段取消的窗口另有记录。点击当帧与交付前的精确时序沿用合成回归。[刷新拒绝](../evaluation/phase1-encrypted-refresh-native.md#bundled-a-refresh-denied) · [打开取消](../evaluation/phase1-encrypted-refresh-native.md#bundled-a-open-cancelled) · [此前的逐项复核](../evaluation/phase1-encrypted-refresh-native.md#macos-finite-exit-review)
3. **标题检索和组合检索达到本批离线预算。** 在 [100 来源、160 版本](../evaluation/phase1-local-library-scale.md#macos-q04-single-search-retest)的应用层样本中，[两轮仅标题命中](../evaluation/phase1-local-library-scale.md#2026-12-10-标题检索离线性能复测)的 p95 为明文 12.86 / 16.50 ms、合成加密 341.72 / 307.45 ms。[12 月 13 日一轮组合命中](../evaluation/phase1-local-library-scale.md#2026-12-13-组合搜索离线复测)的 p95 为明文 11.56 ms、合成加密 314.00 ms。各次查询均返回五条结果。201 条目录另作功能证据。GUI、真实 Keychain、更大规模、物理冷缓存与全平台成本仍待验收。
4. **找回、引用和更正已取得选定场景的用户证据。** 榆岸步道隔夜找回需要提示，改进搜索入口后，参与者能在新任务中自行查询。[云帆剧社隔日复核](../evaluation/phase1-long-project-value-review.md#2026-12-14-云帆剧社隔日找回)同时找回自己更正的决定和独立清单。长文从提示翻段到直接定位的变化见[七轮原生复验](2026-12-14-desktop-search-closeout.md#七轮原生复验)。单独站名的行首截断修复只做了[离线复跑](../evaluation/phase1-long-project-value-review.md#preview-line-prefix)。早期[标题检索原生加密结果](../evaluation/phase1-chinese-retrieval-baseline.md#2026-12-10-macos-原生加密标题检索复验)仅覆盖当时的入口。完整 P1-S05 与跨平台仍独立验收。

功能开发在本机 Mac 上跟进资料库使用反馈，按受影响的明文或加密路径验收。待功能完善、准备正式发布并转入长期维护时，再集中验收 Linux / Windows 桌面兼容。

macOS 优先，Windows / Linux 原生兼容验收等待目标设备。特殊验证按需使用 Docker 或已有移动模拟器。 使用容器或模拟器前核对可用空间，结束或中止仅清理本轮测试数据、临时卷和实例，保留共享资源与宿主原件。

**发布准备期的中文显示复验。** `af90b16` 的桌面程序已离线构建，三项无窗口字体回归通过。12 月 5 日客体桌面另有会话在用，原生窗口待验。[构建、字体与产物摘要](../implementation/phase1-desktop-chinese-display.md#debian-arm64-font)
- **何时开窗。** 发布准备期在新 Linux / Windows 机器核对候选版本、可执行文件摘要及测试账户，再用隔离明文库开窗。
- **看什么。** 导入合成文件 `项目资料-v2.md`，在查询框输入「项目」，检查文件标题、查询文字、结果预览和打开的原文。逐处记录简繁中文、拉丁字母和标点的实际显示，以及是否出现缺字方框、裁切或重叠。记录窗口尺寸和可核实的缩放，正常关窗并核对进程退出。若某步未到达，记录最后可见画面与未验部分。
- **后续分项。** Windows ARM64 的新字体构建与窗口、两平台中文检索格式切换和新增桌面流程各自补验。M01 暂缓，恢复前复核身份绑定、源码漂移和独立冻结范围，另行授权。继续遵守原有的不重签、不改 key / ACL、不跳过校验约束。无法安全构造的原生时序保留合成证据，影响用户路径的缺陷按对应阻塞跟进。完整 P1-S05、PDF / 图片、模型外发、同步、恢复与发行继续按原合同进入。

本批完成只表示已选 macOS 范围的技术路径与质量标准成立；未通过项、真实用户价值、全平台、完整阶段和发布结果继续分别记录。没有用户价值结论时不以新增功能替代复核。
