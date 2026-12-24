---
maintenance: living
status: partial
statusNote: macOS 文本资料库有限技术验收通过，完整 Q 场景、P1-S05 与阶段 1 仍开放。
---

# 阶段 1 本地资料库质量验收计划

阶段 1 的 macOS 文本资料库已通过有限技术验收，完整场景仍开放。Q01 至 Q08 用于引用[审阅发现](../implementation/2026-09-05-project-review.md)及后续质量判据，尚未成为 CI 门禁。具体顺位、停止线与授权以[当前状态](../status/current.md)为准。本计划补充生产入口和用户体验证据，保留 M0 fixture、`P1-F01` 至 `P1-F18`、`P1-HF01` 至 `P1-HF12` 与 Source Vault 的独立验收，不新增 canonical schema、fixture operation 或 application API。

<a id="quality-status"></a>

## R01–R08 对应的质量结论

以 2026-09-05 的问题编号追踪后续修复。下表列出截至 2026-12-24 已有证据的适用范围。[关闭条件](#场景与关闭条件)逐项执行，跨阶段项目在交接时保留同一编号。

| 审阅与验收 | 当前判断和依据 | 仍须核对 |
| --- | --- | --- |
| R01 / Q01 中文找回 | 部分通过。`373a1c1` 支持标题和正文组合，`8522a45` 加入桌面部分匹配。[固定语料](records/2026-11-15-chinese-corpus.md#q01-human-recheck)两入口均匹配 30/30 个相关来源关系 | [自主改词](records/2026-12-24-query-revision.md)可回到目标版本。[分行漏搜](phase1-chinese-retrieval-candidates.md#role-mixed)、相似职责、无答案误导和跨平台表现仍待核对 |
| R02 / Q02 目录 | macOS 选定范围通过。`e06d3ba` 增加[分页和页外选择](records/2026-11-15-library-workflows.md#2026-11-08-q02-桌面目录分页与页外选择)，[加密库](records/2026-11-29-library-acceptance.md#macos-catalog-and-min-viewport)也有 201 条原生证据 | 新工作流的其他平台结果独立记录。201 条是功能验证，不能据此推算容量 |
| R03 / Q03 启动维护 | 部分通过。`63c959a` 增加[默认 v6 派生修复](records/2026-11-15-library-workflows.md#2026-11-08-q03-默认-v6-启动失败后的派生修复)，macOS 已验[读锁失败与恢复](records/2026-11-15-library-workflows.md#q03-plaintext-busy-native) | 其他原生故障及平台待验。正文、绑定损坏和库文件缺失保留合成证据 |
| R04 / Q04 性能 | [100 来源、160 版本](phase1-local-library-scale.md#2026-12-13-组合搜索离线复测)选定查询达到 macOS 离线应用预算 | 部分匹配、桌面绘制、真实凭据、更大规模和跨平台成本未据此通过 |
| R05 / Q05 产品语义 | 部分通过。固定语料有正式入口对账。[阶段 1 权限对照](records/2026-12-24-search-eligibility.md)已观察资格表和截断前候选 | 保留 [M0 证据限制](m0-fixture-contract.md#当前实现的证据边界)。[阶段 2](#q05-跨阶段交接)用正式接口复核关闭重开后的两种历史语义 |
| R06 / Q06 回源 | 部分通过。`dcfeb90` 增加[命中行定位](records/2026-12-14-long-note-reading.md#preview-line-jump-native)，`3ad2d60` 修复[对照显示与过期搜索结果撤回](phase1-chinese-retrieval-candidates.md#comparison-line-check) | [键盘编辑](records/2026-12-19-search-variants.md#keyboard-edit-native)真人未完成，焦点修复和此次对照改动仅有离屏证据 |
| R07 / Q07 加密范围 | 部分通过。显式对象加密已接入。SQLite / FTS 保留可读正文，标题词项也在本地明文索引中。macOS 已验[刷新拒绝后撤回](phase1-encrypted-refresh-native.md#bundled-a-refresh-denied)。[写入、故障诊断与恢复](records/2026-12-24-source-vault-offline.md)新增合成证据 | [P1-S05 与 SF 场景](source-vault-matrix.md)按实际错误、操作和平台核对。迁移前明文、备份和外部导出不在对象加密范围 |
| R08 / Q08 资产迁移与恢复 | 整体能力待设计。已支持[单原件精确导出](../adr/0006-phase1-text-markdown-file-entry.md) | [完整资产迁移、密钥与备份恢复](../mvp-roadmap.md#可持续使用与交付验证)需要独立契约和恢复演练 |

### Q05 跨阶段交接

- **阶段 1** [同库权限对照](records/2026-12-24-search-eligibility.md#matrix)通过。先用[文件库回归](../../crates/radishmemory-sqlite/tests/local_search.rs)确认最终排名，再由[测试构建](../../crates/radishmemory-sqlite/src/derived_index/eligibility_tests.rs)直接调用 `SqliteDatabase::search_source_matches`。在每轮 `matching_keys` 查询前读取实际资格表，查询后核对截断前返回的全部键。只允许 `Personal` 时，受限强命中、其他命名空间和未来资料的键均未进入候选集。合法精确与部分结果在 `top_k=1` 时仍可返回。放宽敏感度、切换命名空间或推进查询时点分别能找回对应资料。
- **适用范围** 按 [ADR 0002](../adr/0002-m0-local-memory-loop.md) 验证到[正式 SQLite 资料检索](../../crates/radishmemory-sqlite/src/derived_index.rs)返回给检索逻辑的候选键，覆盖 V1 / V2 正文及部分匹配、V2 标题及组合。该组观测未经过应用层或桌面。不能由此推断资料加载范围、SQLite 内部求值顺序或全库统计对评分的影响。[runner](../../apps/radishmemory-m0/src/operations/context_search.rs) 仍返回常量 `policy-filter-ran-first = true`，该项不提供顺序证据。
- **阶段 2** 通过生产接口写入、关闭和重开，结合事后补录、追溯更正，分别解释[当时有效和当时已知](../memory-model.md#历史查询的两种问题)。保留 M0 历史投影的证据范围，不能用普通笔记版本列表代替记忆查询。
- **词项扩展** 仅在纳入正式能力后按相应产品契约验收。桌面部分匹配沿 [ADR 0009](../adr/0009-versioned-chinese-recall.md#2026-12-19-桌面资料搜索的部分匹配)限定范围，不复用 runner 的扩词逻辑。

<a id="finite-desktop-closeout"></a>

## 2026-11-10 macOS 文本资料库有限收口

方案已获所有者确认。启动引导、加密库 201 条分页及明文 / 加密最小窗口已通过选入范围的 macOS 原生验收。本节整合既有 Q / P1 场景，沿用原编号。本批关闭条件是所选用户路径及适用标准通过、阻塞关闭、未覆盖范围明确。必需项无法安全执行时保留为阻塞。当前排期见[当前状态](../status/current.md#下次建议)，历史证据按下文日期解释。

### 范围与用户路径

- 先验收 macOS 上既有 `.txt` / `.md`、手输资料和显式加密对象入口；普通 v6 与受支持且迁移完成的加密库分别记录。启动引导只读判断格式与迁移资格，不自动访问 key、升级、迁移、创建替代空库或回退明文。
- 串起保存 / 导入、中文找回、精确回源、更正、再次查询、历史与当前版本区分、精确导出、删除及关闭重开。已有筛选、对照和摘录式 mock 沿原功能范围验证，不扩新页面或新模型。
- 每次结果绑定实际源码 / 构建、资料分布、平台、正文模式、原生内容区和已覆盖场景；可复用旧证据，但先判断新改动是否影响其结论，不重复全量运行冒充新证据。

<a id="剩余工作与本批关闭口径"></a>

### 有限验收结果与适用范围

| 范围 | 已有依据 | 本批结论及限制 |
| --- | --- | --- |
| 启动引导 | [合成验证](records/2026-11-29-library-acceptance.md#desktop-startup-guide)覆盖 v6、未完成迁移、已完成受支持格式、未知 / 损坏及缺失场景 | [限定 macOS 原生验收](records/2026-11-29-library-acceptance.md#desktop-startup-native)已通过。原生证据覆盖六个隔离窗口、显式打开前零命中和单次缺 key 正对照 |
| Q01 / Q05 中文与正式入口 | [固定语料独立人工复核](records/2026-11-15-chinese-corpus.md#q01-human-recheck)已完成。12 份资料 / 24 个查询的人工标签与原候选一致，明文和合成密钥加密入口均通过逐题对账 | 固定语料项已通过。其余选入场景继续按既有权限、版本与来源资格验证 |
| Q02 / Q06 用户路径 | 明文库已有 macOS 201 条、页外文件操作与跨窗失效。[加密库 201 条分页](records/2026-11-29-library-acceptance.md#macos-catalog-and-min-viewport)已有原生页外更正、两版导出、删除与重开证据。[双入口工作流验收](records/2026-11-29-library-acceptance.md#macos-text-workflows-760)补齐 760×520 筛选 / 对照和加密手输 | 已选正常路径按原生记录通过。加密目录刷新遇拒时的资料撤回见本表加密项 |
| Q03 失败后的可恢复操作 | 默认 v6 正常修复与取消、[读锁下失败与恢复](records/2026-11-15-library-workflows.md#q03-plaintext-busy-native)、显式加密正常修复已有 macOS 证据 | 正文或绑定损坏、修复时库文件缺失沿用合成证据。派生重建不得替换来源或创建空库 |
| 原生最小窗口与旧格式 | [明文与加密原生窗口](records/2026-11-29-library-acceptance.md#macos-catalog-and-min-viewport)均实测 760×520 逻辑内容区和 2× 缩放。明文 Han 升级后旧 ASCII 词为零、当前词可回源 | 此项按已选 macOS 控件与操作收口。其他平台和其余界面另验 |
| Q04 延迟 / 资源 | [单次加密检索复测](phase1-local-library-scale.md#macos-q04-single-search-retest)在同一 100 来源 / 160 版本档位达到离线应用预算。两轮加密五命中 p95 为 283.9 / 284.8 ms | 201 条目录仍作为功能证据。GUI、真实 Keychain 与完整规模继续待验 |
| 加密与安全边界 | 原始对象、FTS 明文、迁移 / 恢复、取消和删除各有证据 | 失败关闭、迁移一致性和删除真实性沿用[整合缺口清单](#source-vault-closeout)。A 单独立窗口分别验证刷新时允许与拒绝。拒绝后 `ListSources` 返回 `KeyStoreCancelled`，原文、标题和来源列表持续撤下。[允许结果](phase1-encrypted-refresh-native.md#bundled-a-refresh-result) · [拒绝及退出核查](phase1-encrypted-refresh-native.md#bundled-a-refresh-denied) |

**2026-12-05 macOS 文本资料库有限技术验收通过。** 12 月 3 日逐项复核所余的刷新拒绝场景已取得原生证据。完整 Q 跨平台范围、P1-S05 和阶段 1 扩展验收仍开放。[逐项复核](phase1-encrypted-refresh-native.md#macos-finite-exit-review) · [最后一项原生结果](phase1-encrypted-refresh-native.md#bundled-a-refresh-denied)

[海棠观测](records/2026-12-14-project-recall.md#2026-12-05-隔时找回更正与删除结果)覆盖短间隔找回、更正、删除和归档对照。[12 月 14 日七轮复验](../status/2026-12-14-desktop-search-closeout.md#七轮原生复验)记录了云帆剧社的隔日找回、长笔记翻段及直接定位。[桐湖陶艺节](records/2026-12-14-long-note-reading.md#preview-line-jump-native)已在 macOS 合成明文库验证定位后段、核对相邻条件和原文位置。使用合成或有明确授权的材料，不自动开放真实资料、外部试用或模型。摘录式 mock 的成功只支撑证据链，不证明自然语言回答或完整长期记忆。

[12 月 19 日 Q01 与 Q06 复核](../status/2026-12-19-desktop-search-closeout.md)补充长笔记编辑、中文长句和历史引用。点击命中行后[草稿高亮](records/2026-12-19-long-note-editing.md#edit-highlights-native)有助于定位。[键盘编辑](records/2026-12-19-search-variants.md#keyboard-edit-native)真人未完成，焦点修复与[对照卡重验](phase1-chinese-retrieval-candidates.md#comparison-line-check)只有离屏证据。固定语料的 30/30 个相关来源关系不能衡量自由表达准确率。[分行安排](phase1-chinese-retrieval-candidates.md#role-mixed)仍有漏搜和误匹配。

<a id="source-vault-closeout"></a>

### Source Vault 剩余缺口与阻塞关系

本表只列对所选 macOS 文本路径的影响。完整技术验收见[三平台矩阵](source-vault-matrix.md#s05)。原 [ADR 0008](../adr/0008-phase1-encrypted-source-vault.md)的 P1-SF01–SF18、[P1-S05 原生判据](phase1-source-vault-native-acceptance.md)及各实施证据继续拥有技术合同。每项须补具体操作、平台、源码、证据类型和剩余项；不能从测试数量或旧摘要推断全部实现 / 通过。

| 缺口 / 能力 | 对当前有限批次的影响 | 收口或恢复条件 |
| --- | --- | --- |
| key 缺失 / 错误 / 取消、入口 / 末轮及已有正文撤回 | macOS 已验[有正文时刷新遇拒](phase1-encrypted-refresh-native.md#bundled-a-refresh-denied)后持续撤回。返回 `KeyStoreCancelled`，点击当帧及精确读取时序见[合成回归](records/2026-11-29-library-acceptance.md#desktop-credential-loads) | 复用已通过范围，明确缺失的 macOS 操作并按精确窗口授权补验；不能安全取得必需证据时保持该能力阻塞，不删 key 或锁整个 keychain 来强行构造 |
| pending 原请求关闭 Cancel / Confirm、失败后的重试 / 放弃 | 影响捕获 / 删除的原请求一致性，不能只凭自然 busy 或正常退出放行 | [macOS 待处理采集关闭与重开](../implementation/phase1-source-vault-host.md#macos-pending-capture-close)已验证同一个发布失败请求的取消关闭、确认关闭和独立重开。确认后内存重试入口消失，既有来源与持久待办保留。重试、放弃及原删除授权继续沿各自既有证据。 |
| capture publish / commit、删除 execution / evidence 中断 | 迁移、捕获和删除真相必须成立。发现本批不变量缺口即阻塞 | 按原 SF 核对各层证据。采集和删除协调器已有合成库子进程退出复验，桌面回执写入前后有中断回归。[回执提交失败复核](../implementation/phase1-source-vault-deletion.md#evidence-commit-failure)覆盖 SQLite `COMMIT` 拒绝时的回滚与原回执重试。真实断电保留待验。故障注入限于隔离测试。 |
| 精确同帧关闭及事件竞争 | 已有 headless UI / worker 回归，自然 busy 原生只覆盖其实际窗口 | 按[原有限检查点](records/2026-10-28-macos-vault.md#2026-10-13-剩余宿主窗口核对与有限检查点)区分自动化判据与原生限制；不重复追求不可稳定构造的同帧观察，也不据此关闭完整 P1-S05 |
| evidence_digest 复算与历史兼容 | [v2 实现](../implementation/phase1-source-vault-deletion.md#deletion-evidence-v2-implementation)覆盖新回执全字段复验、旧回执原投影复验、显式表升级和原请求恢复 | [明文旧库](records/2026-11-29-library-acceptance.md#macos-plaintext-receipt-result)和[加密旧库](phase1-encrypted-receipt-upgrade-native.md#native-result)均通过 macOS 取消、确认升级和重开验收。明文库另验证新写 v2，加密库验证历史 v1 与重开回源。[旧客户端重开](phase1-encrypted-receipt-upgrade-native.md#legacy-desktop-reopen)已确认，两种库升级后均在 macOS 旧版窗口返回 `SchemaDrift`，资料视图保持关闭。B 单两种持久化检查点均已离线恢复，其中已执行且缺回执的检查点另覆盖凭据拒绝。macOS 新包已通过[原请求只读回读](phase1-encrypted-deletion-recovery-native.md#native-readback-result)。B 单已在 macOS 验证升级、原请求恢复和终态重开，界面与数据库的唯一 v2 相符，重开检索零命中。[B 单原生结果](phase1-encrypted-deletion-recovery-native.md#native-window-result) |
| Windows / Linux 新字体、中文格式和新增 UI 流程 | 不作为本次 macOS 有限结果的前置；仍阻塞相应平台的发布兼容结论 | [P1-S05 必需的三平台技术验收](phase1-source-vault-native-acceptance.md#platform-gates)独立推进。发布准备期以实际支持目标和固定输入复验桌面兼容；旧两轮正常 provider / GUI 不能代签新功能。VM 仍全机串行 |
| M01 身份与重复提示诊断 | 独立诊断继续暂停，不作为正常资料路径的默认前置；若当前候选出现阻断交互的问题，转为具名阻塞 | 先复核源码漂移、绑定与独立冻结范围，再按新操作单授权；不重签、不改 ACL / key、不复用旧授权，副本结果不代表原 app 授权 |
| Q07 保护范围、Q08 恢复 / 迁移 | 本批须准确显示对象加密与 FTS 可读正文、历史明文 / 导出及 key 丢失边界；完整资产恢复未交付 | 不声明全库加密、取证级删除或备份可恢复；新的恢复能力需独立合同。PDF / 图片解析须满足 [P1-S02 至 P1-S05 的全部门槛](../adr/0008-phase1-encrypted-source-vault.md#实施单元)，不由有限批次放行 |

## 入口与数据

使用纯合成 `.txt` / `.md`、独立临时资料库、固定生成 seed 和显式授权根。业务操作通过 production application service；涉及 controller、UI 可到达性或系统 picker 时追加对应宿主验证。需要损坏注入时，只操作任务专用合成数据库，不访问用户资料库。

测试 oracle 必须与实现输出分离。不得将预期命中塞入 production query，不得只通过 runner 专用词项扩展或内存历史投影宣称产品能力成立。文件重启、默认 production features 与 opt-in 测试 features 的证据分别记录。

## 场景与关闭条件

| ID | 场景 | 后续验收要求 |
| --- | --- | --- |
| Q01 | 中文及中英混合找回，对应 R01 | 覆盖中文词语、标点、两字词、英文缩写、混合文本、无答案及高相似干扰；使用人工标注来源集合和固定 top-k，比对 production 检索的命中与误召回；测试包含已复现句子但不限于该句 |
| Q02 | 完整目录访问，对应 R02 | 至少 201 个来源，覆盖翻页边界、稳定排序、末页、跨页搜索定位及更新 / 导出 / 删除；不要求来源先在当前目录页缓存中；同时间记录有确定排序 |
| Q03 | 启动失败后的派生维护，对应 R03 | 关闭并重开仅派生损坏的库后，可以从明确维护入口验证 canonical facts 并显式 rebuild；完成后重新验证并恢复正常入口；canonical / binding 损坏、失败修复与用户取消均保持关闭，不创建空库掩盖故障 |
| Q04 | 数据量与读取性能，对应 R04 | 在例如 100 / 1000 / 10000 来源档位、短文 / 长文、多版本与大量匹配查询上记录冷 / 热启动、目录、搜索、导入、rebuild 耗时和峰值内存；发布构建、机器、文件大小分布、样本数及 p50 / p95 口径固定后再决定预算，不把合成内存 runner 耗时当磁盘产品性能 |
| Q05 | 评测与产品语义一致，对应 R05 | 全文候选选择前的硬过滤须有可观察拒绝证据，禁止以常量成功证明；历史查询关闭重开后仍走正式能力，区分 runner 编排与 product API；词项扩展如成为产品行为须在正式边界实现并覆盖安全 / 相关性回归 |
| Q06 | 回源与新旧结果，对应 R06 | 命中在正文第 400 字符之后仍能定位到实际版本与片段；更新后旧搜索结果明确失效或重新计算；删除后缓存结果不继续展示正文；UI 错误与用户能采取的动作对应 |
| Q07 | 加密保护范围，对应 R07 | 对象加密接入后分别检查对象目录、SQLite / FTS、迁移前明文、导出与备份边界；原始对象无法直接读取不等于全文副本已加密；缺 key、错误 key、损坏、取消和重启均按 ADR 0008 报告真实状态 |
| Q08 | 恢复与迁移，对应 R08 | 先明确已实现的单原件 exact export 与尚未设计的整体迁移 / 恢复；在方案授权后演练对应备份、密钥丢失 / 锁定、系统重装及恢复完整性；不能以复制数据库或密文文件宣称恢复全部记忆 |

Q01 至 Q06 沿现有文本路径核对，Q05 的生产历史查询在阶段 2 继续验证。Q07 随显式加密入口持续核对保护范围。Q08 的新恢复或整体迁移能力须先有受审阅契约，不能借本表扩大 ADR 0008 首批范围。

## 证据与指标

每次记录基线 commit、构建 features、平台、合成生成器 / seed、对象数量、大小和版本分布、实际入口、操作结果及未覆盖项。日志只保留最小计数、状态和耗时，不复制正文、路径、数据库或密钥。

检索质量除 Recall@k 外还应观察无答案误召回、高相似干扰、引用定位和更新后旧版本排除。性能指标先建立可重复基线，再由对应评审确定预算；优化不能省略权限拒绝、完整性、时间或删除验证。

后续记忆控制台增加候选接受 / 拒绝率、重复候选率、每次确认耗时及每周维护时间，用于衡量用户负担。已有[合成资料的用户复核](phase1-long-project-value-review.md#value-decision)。尚未测出长期主动维护时间，未引入 telemetry、模型调用或外发数据采集。

关闭某个审阅项时，必须在当前状态关联实际修复提交和对应证据；没有实现、未运行、环境受阻和已运行失败应分别报告。文档、静态检查或健康库上的 rebuild 成功不能替代受损库启动后的维护入口验证。

## 分批验收记录

按历史执行批次查阅构建、方法及结果。每项链接指向原始记录的对应段落。

### 10 月 1 日至 11 月 2 日 · 常规操作、早期找回与规模基线

- <a id="2026-10-01-局部进展未关闭-q03--q06--q07"></a>[2026-10-01 局部进展（未关闭 Q03 / Q06 / Q07）](records/2026-11-02-library-baselines.md#2026-10-01-局部进展未关闭-q03--q06--q07)
- <a id="2026-10-06-原生观察仍未关闭完整质量场景"></a>[2026-10-06 原生观察（仍未关闭完整质量场景）](records/2026-11-02-library-baselines.md#2026-10-06-原生观察仍未关闭完整质量场景)
- <a id="2026-10-24-跨平台正常链路补充"></a>[2026-10-24 跨平台正常链路补充](records/2026-11-02-library-baselines.md#2026-10-24-跨平台正常链路补充)
- <a id="2026-10-28-中文显示与有资料失败窗口准备"></a>[2026-10-28 中文显示与有资料失败窗口准备](records/2026-11-02-library-baselines.md#2026-10-28-中文显示与有资料失败窗口准备)
- <a id="2026-10-28-macos-原生局部结果"></a>[2026-10-28 macOS 原生局部结果](records/2026-11-02-library-baselines.md#2026-10-28-macos-原生局部结果)
- <a id="2026-10-28-q01-production-检索基线"></a>[2026-10-28 Q01 production 检索基线](records/2026-11-02-library-baselines.md#2026-10-28-q01-production-检索基线)
- <a id="2026-10-28-q01-独立候选比较"></a>[2026-10-28 Q01 独立候选比较](records/2026-11-02-library-baselines.md#2026-10-28-q01-独立候选比较)
- <a id="2026-10-28-q01-生产修复切片"></a>[2026-10-28 Q01 生产修复切片](records/2026-11-02-library-baselines.md#2026-10-28-q01-生产修复切片)
- <a id="2026-11-02-q01-标签静态复核与-q04-有限-release-基线"></a>[2026-11-02 Q01 标签静态复核与 Q04 有限 release 基线](records/2026-11-02-library-baselines.md#2026-11-02-q01-标签静态复核与-q04-有限-release-基线)
- <a id="2026-11-02-q04-派生字段局部优化"></a>[2026-11-02 Q04 派生字段局部优化](records/2026-11-02-library-baselines.md#2026-11-02-q04-派生字段局部优化)
- <a id="2026-11-02-q04-100-来源--部分多版本基线"></a>[2026-11-02 Q04 100 来源 / 部分多版本基线](records/2026-11-02-library-baselines.md#2026-11-02-q04-100-来源--部分多版本基线)
- <a id="2026-11-02-旧格式与最小窗口验收准备"></a>[2026-11-02 旧格式与最小窗口验收准备](records/2026-11-02-library-baselines.md#2026-11-02-旧格式与最小窗口验收准备)
- <a id="2026-11-02-macos-中文格式切换原生局部结果"></a>[2026-11-02 macOS 中文格式切换原生局部结果](records/2026-11-02-library-baselines.md#2026-11-02-macos-中文格式切换原生局部结果)

### 11 月 8 日至 15 日 · 分页、派生修复、对照与问答

- <a id="2026-11-08-q02-桌面目录分页与页外选择"></a>[2026-11-08 Q02 桌面目录分页与页外选择](records/2026-11-15-library-workflows.md#2026-11-08-q02-桌面目录分页与页外选择)
- <a id="macos-原生页外文件更新与精确导出"></a>[macOS 原生页外文件更新与精确导出](records/2026-11-15-library-workflows.md#macos-原生页外文件更新与精确导出)
- <a id="macos-原生页外文件删除与重开"></a>[macOS 原生页外文件删除与重开](records/2026-11-15-library-workflows.md#macos-原生页外文件删除与重开)
- <a id="2026-11-08-q06-正文后段回源与旧结果撤回"></a>[2026-11-08 Q06 正文后段回源与旧结果撤回](records/2026-11-15-library-workflows.md#2026-11-08-q06-正文后段回源与旧结果撤回)
- <a id="2026-11-08-q03-默认-v6-启动失败后的派生修复"></a>[2026-11-08 Q03 默认 v6 启动失败后的派生修复](records/2026-11-15-library-workflows.md#2026-11-08-q03-默认-v6-启动失败后的派生修复)
- <a id="macos-原生正常修复路径"></a>[macOS 原生正常修复路径](records/2026-11-15-library-workflows.md#macos-原生正常修复路径)
- <a id="2026-11-15-macos-明文修复遇读锁失败与恢复"></a><a id="q03-plaintext-busy-native"></a>[2026-11-15 macOS 明文修复遇读锁失败与恢复](records/2026-11-15-library-workflows.md#q03-plaintext-busy-native)
- <a id="2026-11-08-macos-手输资料原生验收"></a>[2026-11-08 macOS 手输资料原生验收](records/2026-11-15-library-workflows.md#2026-11-08-macos-手输资料原生验收)
- <a id="2026-11-08-资料搜索筛选"></a>[2026-11-08 资料搜索筛选](records/2026-11-15-library-workflows.md#2026-11-08-资料搜索筛选)
- <a id="macos-原生组合筛选与回源"></a>[macOS 原生组合筛选与回源](records/2026-11-15-library-workflows.md#macos-原生组合筛选与回源)
- <a id="2026-11-08-多份资料对照与引用"></a>[2026-11-08 多份资料对照与引用](records/2026-11-15-library-workflows.md#2026-11-08-多份资料对照与引用)
- <a id="macos-原生资料对照与版本回源"></a>[macOS 原生资料对照与版本回源](records/2026-11-15-library-workflows.md#macos-原生资料对照与版本回源)
- <a id="2026-11-08-本地资料问答原型"></a>[2026-11-08 本地资料问答原型](records/2026-11-15-library-workflows.md#2026-11-08-本地资料问答原型)
- <a id="macos-原生问答与跨窗口失效"></a>[macOS 原生问答与跨窗口失效](records/2026-11-15-library-workflows.md#macos-原生问答与跨窗口失效)
- <a id="q06-跨窗口证据失效后的统一刷新"></a>[Q06 跨窗口证据失效后的统一刷新](records/2026-11-15-library-workflows.md#q06-跨窗口证据失效后的统一刷新)
- <a id="macos-原生页外资料与跨窗口刷新"></a>[macOS 原生页外资料与跨窗口刷新](records/2026-11-15-library-workflows.md#macos-原生页外资料与跨窗口刷新)
- <a id="macos-加密正文问答与跨窗口刷新"></a>[macOS 加密正文问答与跨窗口刷新](records/2026-11-15-library-workflows.md#macos-加密正文问答与跨窗口刷新)

### 11 月 15 日至 29 日 · 启动、窗口、凭据与回执

- <a id="2026-11-15-启动引导合成验证"></a><a id="desktop-startup-guide"></a>[2026-11-15 启动引导合成验证](records/2026-11-29-library-acceptance.md#desktop-startup-guide)
- <a id="2026-11-15-macos-启动引导限定原生验收"></a><a id="desktop-startup-native"></a>[2026-11-15 macOS 启动引导限定原生验收](records/2026-11-29-library-acceptance.md#desktop-startup-native)
- <a id="2026-11-15-macos-加密库分页与明文--加密最小窗口"></a><a id="macos-catalog-and-min-viewport"></a>[2026-11-15 macOS 加密库分页与明文 / 加密最小窗口](records/2026-11-29-library-acceptance.md#macos-catalog-and-min-viewport)
- <a id="2026-11-15-macos-手输组合筛选和版本对照"></a><a id="macos-text-workflows-760"></a>[2026-11-15 macOS 手输、组合筛选和版本对照](records/2026-11-29-library-acceptance.md#macos-text-workflows-760)
- <a id="2026-11-15-macos-有资料加密打开与刷新自然提示观察"></a><a id="macos-populated-key-failure-attempt"></a>[2026-11-15 macOS 有资料加密打开与刷新自然提示观察](records/2026-11-29-library-acceptance.md#macos-populated-key-failure-attempt)
- <a id="2026-11-29-桌面凭据读取次数与正文撤回"></a><a id="desktop-credential-loads"></a>[2026-11-29 桌面凭据读取次数与正文撤回](records/2026-11-29-library-acceptance.md#desktop-credential-loads)
- <a id="2026-11-23-macos-明文旧库删除回执升级操作单"></a><a id="macos-plaintext-receipt-upgrade"></a>[2026-11-23 macOS 明文旧库删除回执升级操作单](records/2026-11-29-library-acceptance.md#macos-plaintext-receipt-upgrade)
- <a id="冻结构建与输入"></a>[冻结构建与输入](records/2026-11-29-library-acceptance.md#冻结构建与输入)
- <a id="已执行的离线核对"></a>[已执行的离线核对](records/2026-11-29-library-acceptance.md#已执行的离线核对)
- <a id="原生步骤与通过判据"></a>[原生步骤与通过判据](records/2026-11-29-library-acceptance.md#原生步骤与通过判据)
- <a id="2026-11-23-原生执行结果"></a><a id="macos-plaintext-receipt-result"></a>[2026-11-23 原生执行结果](records/2026-11-29-library-acceptance.md#macos-plaintext-receipt-result)
