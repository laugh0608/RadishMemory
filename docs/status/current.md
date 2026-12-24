---
maintenance: living
---

# RadishMemory 当前状态

**2026-12-24 · 阶段 1，桌面文本资料库。** macOS 已选路径通过有限技术验收。

[SF10 发布失败](../evaluation/records/2026-12-24-publication-failures.md)已从采集入口验证 12 组中断，均未提交新来源或覆盖旧对象。9 组沿用完整密文，1 组重新封装，均只提交一次。另 2 组暂存残缺，读取器打开和原请求重试均失败，残片保留。未模拟真实断电或同步系统调用失败。

[SF02 同摘要来源](../evaluation/records/2026-12-24-source-governance.md)已在同一加密合成库对照不同敏感度和保留期。精确检索和原引用按各自治理返回。分别删除任一版本链后，另一份原文、片段、密文和治理在重开重建后保持不变。

[SF08 对象定位](../evaluation/records/2026-12-24-object-locators-and-export.md#sf08)已验证 8 次引用冲突被拒绝，三组定位异常均阻止读取、导出和维护。[SF05 并发导出](../evaluation/records/2026-12-24-object-locators-and-export.md#sf05)连续 12 次均只发布一份完整原件。每个导出调用返回后，独立进程均可取得相应数据库的写锁。

[SF18 合成 Markdown](../evaluation/records/2026-12-24-untrusted-markdown.md)已贯穿加密导入、重开、检索与删除，核对了应用回执和桌面子进程输出。样本端口未观测到额外连接，五张记忆表为空。全进程网络、模型调用和工具授权仍缺独立计数。

[首批离线验证](../evaluation/records/2026-12-24-source-vault-offline.md)覆盖凭据失败、发布中断、字段损坏、迁移与多版本删除。[三平台验收](../evaluation/source-vault-matrix.md#s05)仍开放。近期离线批次均在 macOS ARM64 执行。Windows、Linux、聚合检查与真实宿主仍须独立取证。真实凭据、开窗和 VM 另行授权，M01 仍暂缓。

[Q05 正式资料检索](../evaluation/records/2026-12-24-search-eligibility.md)已验证合成库中敏感度、命名空间与时点对候选的限制。[单条部分匹配的离屏对照](../evaluation/records/2026-12-24-query-revision.md)已完成，保留手动改词与主动提交。合成样本仍会漏掉分行资料，存在混淆职责及无答案时误选的风险。最近的真人观察见[12 月 19 日记录](2026-12-19-desktop-search-closeout.md)。

## 下次建议

**下一步建议复核 [SF13 权限与链接](../evaluation/source-vault-matrix.md#sf-matrix)。** [文件系统单测](../../crates/radishmemory-source-vault/src/filesystem_tests.rs)已覆盖目录和对象符号链接。优先在隔离合成库核对待提交记录与暂存、正式对象路径的符号链接组合，验证重开读取和原请求重试均拒绝，库外目标、旧对象及待提交记录保持原样。真实磁盘满与平台权限另验。

[SF18 剩余项](../evaluation/records/2026-12-24-untrusted-markdown.md#limits)在有独立观测能力后补验。不可用无日志、空表或单端点观察代替全进程零调用结论。

[Q05 阶段 1](../evaluation/phase1-local-library-quality.md#q05-跨阶段交接)已核对 V1 / V2 的资格表和截断前候选。受限精确命中被排除后，合法资料在 `top_k=1` 仍可找到。证据限于应用接收的候选，未验证 SQLite 内部执行顺序。阶段 2 再验关闭重开后的历史查询。

自主改词对照已确认手动操作能回到更正版本。未引入差异词链接、自动删词或重搜。提示效果和快速双击时的选区表现留待日常使用反馈，不单独开窗。

[键盘编辑](../implementation/phase1-chinese-recall.md#keyboard-edit)保留离屏回归，不再单独安排标题入口和正文行定位的真人复验。提示是否容易发现留待日常使用反馈。VoiceOver 仍暂缓。

加密库切换检索格式的等待与失败恢复已完成[合成凭据回归](../evaluation/records/2026-12-14-search-navigation.md#encrypted-search-credential-loads)。后续原生复验需能区分维护、提交后目录与版本读取，再针对指定位置观察系统授权和资料撤回。跨平台与完整 P1-S05 各按原判据处理。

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

文案小修用 `python3 -B scripts/check-repo.py --docs-only`。治理及检查器改动用 `python3 -B scripts/check-repo.py` 并复核负例。定向测试见[复验命令](../evaluation/replay.md)，历史命令仅用于当时版本。Rust 和跨模块变更按影响面执行下列入口。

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

近期工作只从[下次建议](#下次建议)接续。下列事项按进入条件安排。

- **P1-S05 技术验收**按[场景与平台矩阵](../evaluation/source-vault-matrix.md#s05)逐项补证，直接影响安全、恢复和删除一致性的缺口不能推迟到发布兼容批次。三平台 locked 构建、测试、聚合检查与真实宿主各自取证。
- **全面桌面兼容**在发布准备期有目标设备和候选构建后集中复核 Windows / Linux。核对账户与可执行文件摘要，隔离明文库导入合成 `项目资料-v2.md`，搜索「项目」，逐处检查界面、预览、原文的字形、缩放、裁切和重叠，记录未到达步骤与进程退出。另验新字体、检索切换及新增流程。[Debian 无窗口回归](../implementation/phase1-desktop-chinese-display.md#debian-arm64-font)不能证明实际显示。
- **M01 暂缓**。恢复前重查身份、源码漂移和独立冻结范围，按[诊断计划](../evaluation/phase1-keychain-prompt-diagnostic-plan.md)另行授权。不重签、不改 key / ACL、不复用旧授权。精确时序无法安全构造时保留合成证据。
- **测试环境**优先在本机 macOS 验证受影响路径。使用容器或移动模拟器前核对可用空间，结束或中止只清理本轮测试数据、临时卷和实例，保留共享资源与宿主原件。测试 VM 全机串行。

### 已验证事项与阶段边界

[验收索引](../evaluation/README.md)按能力查结论。[阶段基线](2026-09-03-baseline.md)、[整理前快照](2026-12-24-before-reorganization.md)、[本轮复核](2026-12-24-document-review.md)和[历次交接](README.md)保留历史过程。
