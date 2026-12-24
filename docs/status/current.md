---
maintenance: living
---

# RadishMemory 当前状态

**2026-12-24 · 阶段 1，桌面文本资料库。** macOS 已选路径通过有限技术验收。

[12 月 24 日交接](2026-12-24-phase1-closeout.md)汇总当日提交、离线回归和未验范围。最近的真人观察见[12 月 19 日记录](2026-12-19-desktop-search-closeout.md)。

- **检索与更正** [单条部分匹配对照](../evaluation/records/2026-12-24-query-revision.md)支持保留手动改词和主动提交，仍有分行漏检、职责混淆和无答案误选风险。[Q05](../evaluation/records/2026-12-24-search-eligibility.md)直接调用 SQLite 正式检索接口，核对 V1 / V2 每轮资格表和截断前的返回键。敏感度、命名空间和时点排除不合格键后，合法结果在 `top_k=1` 仍可返回。未验证 SQLite 内部求值顺序。
- **加密库** macOS ARM64 已补[故障恢复与删除](../evaluation/records/2026-12-24-source-vault-offline.md)、[不可信内容与诊断](../evaluation/records/2026-12-24-untrusted-markdown.md)、[定位分叉与并发导出](../evaluation/records/2026-12-24-object-locators-and-export.md)、[同摘要来源的独立治理](../evaluation/records/2026-12-24-source-governance.md)等合成证据。[SF10](../evaluation/records/2026-12-24-publication-failures.md)的 12 组中断均未提交新来源或覆盖旧对象。10 组恢复后各提交一次，2 组残缺暂存阻止打开读取器和重试。
- **验收范围** [P1-S05 三平台核心技术验收](../evaluation/source-vault-matrix.md#s05)仍开放。Windows、Linux、聚合检查与真实宿主须独立取证。真实凭据、开窗和 VM 另行授权，M01 仍暂缓。

## 下次建议

先做 [SF13 待提交期间的符号链接验证](#sf13)，沿用 SF10 的隔离合成库。先查已有单测与采集入口的组合缺口，再按下方步骤补证。

## 当前阶段

首个场景是长期项目中的保存、找回、核对原文和更正。按[四项用户价值](../evaluation/phase1-long-project-value-review.md#value-decision)判断是否值得改交互。参与者已有自主查询和更正记录，初次使用、无答案误用风险和持续维护成本尚未充分测量。完整阶段 1、P1-S05、产品价值和发行分别判断。

[路线图](../mvp-roadmap.md)以阶段 4 的可信多设备闭环作为完整 MVP 出口，阶段 5 伴侣体验后置。当前没有开放媒体解析、模型外发、向量、同步、整库恢复或签名发行。

## 能力与证据

| 能力 | 实际范围 | 依据与缺口 |
| --- | --- | --- |
| M0 | core、SQLite、记忆事件、FTS5、本地删除和固定合成 runner | [ADR 0002](../adr/0002-m0-local-memory-loop.md) · [schema](../schema/m0-canonical-schema.md) · [fixture 证据限制](../evaluation/m0-fixture-contract.md#当前实现的证据边界)。runner 常量未观测过滤顺序，历史投影和上下文编排仍限该组合路径 |
| 文件与桌面 | 手输、文件导入、分页、版本、引用对照、导出、删除和摘录问答 | [文件](../adr/0006-phase1-text-markdown-file-entry.md) · [宿主](../adr/0007-phase1-local-library-host.md) · [手输](../adr/0010-phase1-desktop-text-entry.md)。[Q01–Q08](../evaluation/phase1-local-library-quality.md#quality-status)分项跟踪，201 条分页只证明功能 |
| 查找与更正 | 新库默认 HanPhraseV2，现有库保留格式。仅桌面资料精确检索成功且为空才尝试[中文长句字面部分匹配](../adr/0009-versioned-chinese-recall.md#2026-12-19-桌面资料搜索的部分匹配)。对照引用保留原版本 | [分行反例](../evaluation/phase1-chinese-retrieval-candidates.md#role-mixed)中 18 次带「请问」的查询只返回另一组。「加急」无正确答案，候选次序相同。[主动改词](../evaluation/records/2026-12-24-query-revision.md#interaction)后可回源，不能根据排名或高亮确定职责 |
| 质量与成本 | 启动、页外操作、派生修复、凭据撤回等已取得[限定 macOS 证据](../evaluation/phase1-local-library-quality.md#finite-desktop-closeout) | [100 来源、160 版本](../evaluation/phase1-local-library-scale.md)的应用层精确与组合查询达到该批离线预算，未覆盖部分匹配、GUI、真实授权等待和大规模成本 |
| Source Vault | 显式迁移、读写、待办恢复、删除回执 v2 和维护已接入。三平台正常链路有历史证据，已补[合成删除回执对账](../evaluation/records/2026-12-24-source-vault-offline.md#deletion) | [ADR 0008](../adr/0008-phase1-encrypted-source-vault.md) · [SF01–18 和宿主矩阵](../evaluation/source-vault-matrix.md)。[刷新遇拒](../evaluation/phase1-encrypted-refresh-native.md#bundled-a-refresh-denied)仅覆盖所列构建、窗口和返回值 |

## 已确认待实施的客户端方向

阶段 4 由同一官方安装包在运行时选择官方或自部署端点，[两条路径分别验收](../client-server-connection-plan.md#验收标准)。服务器选择和同步尚未交付。

## 当前顺位

近期动作统一见[下次建议](#下次建议)。[专题地图](../topics.md)只登记归属、协同和验收来源。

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

- [ADR 0005](../adr/0005-m0-implementation-stack.md)采用 Rust 2024 模块化单体。版本与依赖见[解析基线](../implementation/m0-rust-dependency-baseline.md)及[分发清单](../implementation/phase1-third-party-notices.md)。
- 默认入口仅用 v6。v7 为密钥准备，正文迁移入口只收 v7 / v8。普通显式加密打开要求 v8–v12 已完成迁移。维护与读取按[历史请求兼容规则](../implementation/phase1-source-vault-legacy-deletion.md)复验删除与旧正文缺失凭据。verify、rebuild 和 reconciliation 不自动推进删除。
- 每个来源版本独立认证，依次发布、提交、回读。未知格式、缺 key、认证失败和歧义均失败关闭。标题词项、历史明文、进程内明文、交换区、快照、备份及用户导出不在对象静态保护内。
- [ADR 0003](../adr/0003-zero-knowledge-sync-first.md)约束首次同步。[ADR 0004](../adr/0004-radishmind-optional-gateway-entry.md)约束阶段 3 可选接入，直接模型的首次云端调用也须先落实权限、清单和接收方限制。

## 当前停止线

- 不将独立 adapter 或文档更新视为产品缺陷已修复，不扩大 P1-H05、M0 fixture 或 portable crypto 的证据范围；P1-S03b 已有平台证据不替代其它 Linux / Windows 文件系统、架构、真实断电、SQLite / host 验收。
- `P1-S02` 至 `P1-S05` 分别通过前，不声明加密 Source Vault 整体可用，不进入 PDF / 图片解析。真实 key store、迁移与宿主验收沿各自范围单独授权。
- 不将原始对象加密表述为整个资料库静态加密；不声明零知识同步、取证级永久删除、备份可恢复或生产可用。
- 不使用真实个人资料进行仓库 / CI 验收；不自动接入模型、网络、同步或兄弟项目，不增加虚拟形象、图数据库或微服务。
- 不改变数据所有权、canonical schema、记忆确认、权限失败关闭、许可证或远程治理；待决策建议须先明确影响再取得范围确认。

## 当前验证入口

文案小修用 `python3 -B scripts/check-repo.py --docs-only`。治理及检查器改动用 `python3 -B scripts/check-repo.py` 并复核负例。提交范围另按[资产与单文件体量](../governance/repository-governance.md#资产与单文件体量)检查。定向测试见[复验命令](../evaluation/replay.md)，历史命令仅用于当时版本。Rust 和跨模块变更按影响面执行下列入口。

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

近期顺位见[下次建议](#下次建议)。下列事项按各自进入条件推进。

<a id="sf13"></a>

### SF13 权限撤销与符号链接

[场景矩阵](../evaluation/source-vault-matrix.md#sf-matrix)中的 SF13 尚未完成。现有 [Unix 文件系统单测](../../crates/radishmemory-source-vault/src/filesystem_tests.rs)已验符号链接、发布时目录替换和暂存写权限撤销。下批先核对与 SQLite `prepared` 记录组合后的行为。

1. 复用 [SF10 用例](../../crates/radishmemory-source-vault/src/filesystem_capture_tests.rs)，为每组准备旧来源、待提交请求与独立的库外合成对照文件。先跑无异常时的原请求恢复作对照。
2. 分别核对暂存和正式对象路径出现符号链接时，重开读取与原请求重试是否均拒绝。逐次确认库外目标、旧密文、定位与尝试记录不变，无新增正式来源、引用或索引命中。
3. 单独核对权限撤销的现有证据和待验平台。真实磁盘满、同步系统调用失败、断电和平台权限实验分别取证。涉及权限变更、VM 或真实宿主时先说明影响及恢复方式，按当次授权执行。

### 依条件推进

- **SF18** 有独立观测能力后再核对[全进程网络、模型调用与工具授权](../evaluation/records/2026-12-24-untrusted-markdown.md#limits)。单端口无连接、空表或无日志都不足以证明零调用。
- **Q05** 阶段 2 再验证[关闭重开后的两种历史查询](../evaluation/phase1-local-library-quality.md#q05-跨阶段交接)。
- **桌面交互** 未引入差异词链接、自动删词或重搜。提示效果、快速双击选区和[键盘编辑](../implementation/phase1-chinese-recall.md#keyboard-edit)入口的可发现性留待日常使用反馈。保留标题入口和正文行定位的离屏回归，不单独开窗。VoiceOver 仍暂缓。
- **检索格式切换** 加密库等待与失败恢复已有[合成凭据回归](../evaluation/records/2026-12-14-search-navigation.md#encrypted-search-credential-loads)。能区分维护、提交后目录与版本读取后，再针对指定位置观察系统授权和资料撤回。
- **P1-S05 技术验收**按[场景与平台矩阵](../evaluation/source-vault-matrix.md#s05)逐项补证，直接影响安全、恢复和删除一致性的缺口不能推迟到发布兼容批次。三平台 locked 构建、测试、聚合检查与真实宿主各自取证。
- **全面桌面兼容**在发布准备期有目标设备和候选构建后集中复核 Windows / Linux。核对账户与可执行文件摘要，隔离明文库导入合成 `项目资料-v2.md`，搜索「项目」，逐处检查界面、预览、原文的字形、缩放、裁切和重叠，记录未到达步骤与进程退出。另验新字体、检索切换及新增流程。[Debian 无窗口回归](../implementation/phase1-desktop-chinese-display.md#debian-arm64-font)不能证明实际显示。
- **M01 暂缓**。恢复前重查身份、源码漂移和独立冻结范围，按[诊断计划](../evaluation/phase1-keychain-prompt-diagnostic-plan.md)另行授权。不重签、不改 key / ACL、不复用旧授权。精确时序无法安全构造时保留合成证据。
- **测试环境**优先在本机 macOS 验证受影响路径。使用容器或移动模拟器前核对可用空间，结束或中止只清理本轮测试数据、临时卷和实例，保留共享资源与宿主原件。测试 VM 全机串行。

### 已验证事项与阶段边界

[验收索引](../evaluation/README.md)按能力查结论。[阶段基线](2026-09-03-baseline.md)、[整理前快照](2026-12-24-before-reorganization.md)、[文档复核](2026-12-24-document-review.md)、[日终复核](2026-12-24-phase1-closeout.md)和[历次交接](README.md)保留历史过程。
