# RadishMemory

`RadishMemory` 是一个用户拥有、模型无关、隐私优先的个人长期记忆与上下文系统。

长期目标是允许用户持续保存短语、灵感、文件、对话、网页、图片、音频和其它个人资料，通过可追溯的记忆生命周期、混合检索与上下文编译，为 GPT、Gemini、Claude、Grok、DeepSeek、本地模型及未来模型提供长期记忆。

本项目只有一个产品名称：`RadishMemory`。个人伴侣、虚拟形象、聊天、写作和编程助手都是它之上的产品体验，不拆成独立项目。

## 核心定义

RadishMemory 不是“无限聊天记录”，也不只是向量数据库或传统个人知识库。它的核心职责是：

> 把无限、私密、持续变化的个人资料，编译成当前任务需要的有限、可靠、可追溯上下文。

模型上下文窗口无论增长到多大，都仍然是一次推理的工作内存；RadishMemory 承担跨会话、跨设备、跨模型的长期记忆真相、隐私策略和检索治理。

## 产品原则

- **用户拥有**：用户拥有数据、密钥、部署和迁移权，不依赖必须存在的托管云。
- **本地优先**：单机必须可用；多端同步允许选择官方端点或用户自部署零知识服务，不依赖必须存在的托管云。
- **模型无关**：任何模型只能消费受控上下文并提出记忆候选，不能成为记忆真相源。
- **来源可追溯**：回答和记忆都应能回到原始资料、时间与处理记录。
- **写入可治理**：模型推断默认是候选；确认、更新、冲突、过期和撤回都有明确状态。
- **索引可重建**：全文、向量、图、摘要和缓存都是派生索引，不是唯一真相。
- **遗忘可验证**：删除必须覆盖正文、索引、缓存、同步副本和受控备份生命周期。
- **隐私是硬边界**：权限、敏感度和外发策略在检索前过滤，不能靠相关性分数软控制。

2026-10-12 已确认[客户端连接规划](docs/client-server-connection-plan.md)：同一个官方客户端安装包运行时支持官方端点和用户自部署的兼容后端，无需重新编译。官方端点是后续交付目标；同步仍属阶段 4，当前桌面产品与本地加密建设不因规划确认取得同步完成结论。

## 文档入口

- [协作入口](AGENTS.md)
- [文档索引](docs/README.md)
- [当前状态](docs/status/current.md)
- [架构与进度图（单文件 HTML）](docs/architecture/architecture-map.html)
- [产品范围](docs/product-scope.md)
- [系统架构](docs/architecture.md)
- [记忆模型](docs/memory-model.md)
- [M0 Canonical Schema](docs/schema/m0-canonical-schema.md)
- [M0 Fixture 与指标契约](docs/evaluation/m0-fixture-contract.md)
- [阶段 1 文本 / Markdown 文件入口 ADR](docs/adr/0006-phase1-text-markdown-file-entry.md)
- [阶段 1 本地资料库宿主与显式文件授权 ADR](docs/adr/0007-phase1-local-library-host.md)
- [阶段 1 加密内容寻址 Source Vault ADR](docs/adr/0008-phase1-encrypted-source-vault.md)
- [阶段 1 加密 Source Vault 依赖与密码套件评审](docs/implementation/phase1-encrypted-source-vault-dependency-review.md)
- [阶段 1 Source Vault portable crypto 落地记录](docs/implementation/phase1-source-vault-portable-crypto.md)
- [阶段 1 Source Vault filesystem adapter 落地记录](docs/implementation/phase1-source-vault-filesystem.md)
- [阶段 1 桌面宿主依赖评审](docs/implementation/phase1-desktop-dependency-review.md)
- [阶段 1 macOS 桌面宿主交互验收](docs/implementation/phase1-macos-host-acceptance.md)
- [隐私与威胁模型](docs/privacy-threat-model.md)
- [与 RadishMind 的边界](docs/radishmind-boundary.md)
- [MVP 路线图](docs/mvp-roadmap.md)
- [仓库治理](docs/governance/repository-governance.md)
- [分支、PR 与 Ruleset ADR](docs/adr/0001-branch-and-pr-governance.md)
- [参考系统与研究问题](docs/references.md)

## 当前状态

当前处于 `Phase 1 encrypted desktop integration; macOS minimal native loop verified; extended acceptance pending`；`Phase 1 host acceptance complete` 是已有合成宿主验收事实，具体能力与近期缺口见[当前状态](docs/status/current.md)。

- 已有 canonical core、SQLite v6 connection / migration、来源与记忆事件、FTS5、本地删除证据和真实 M0 runner；runner 的词项扩展、历史投影与部分断言存在[证据限制](docs/evaluation/m0-fixture-contract.md#当前实现的证据边界)。
- [ADR 0006](docs/adr/0006-phase1-text-markdown-file-entry.md)的文本入口与 [ADR 0007](docs/adr/0007-phase1-local-library-host.md)的 application service / 桌面宿主已落地，支持合成 UTF-8 `.txt` / `.md` 导入、更新、搜索、版本导出与本地删除。已有系统 picker 和合成测试证据不授权本任务使用真实个人资料，也不等于日常资料库或签名发行包已经完整可用。
- [ADR 0008](docs/adr/0008-phase1-encrypted-source-vault.md)冻结每个来源版本独立加密。普通明文库使用 SQLite v6 inline plaintext body。完成迁移后通过显式入口打开加密对象库。对象静态加密覆盖受管原始正文，SQLite FTS 仍保存整文件片段的完整可读正文。[启动与原生验收](docs/evaluation/phase1-local-library-quality.md#desktop-startup-native)
- P1-S02 选择 XChaCha20-Poly1305 + STREAM-BE32；P1-S03a 已完成 portable manifest / `Cargo.lock`、cipher / wrap / AAD 与合成测试。[P1-S03a 落地记录](docs/implementation/phase1-source-vault-portable-crypto.md)记录扩大到 344 项的 notices；[P1-S03b](docs/implementation/phase1-source-vault-filesystem.md)已实现 versioned envelope、immutable object filesystem 与认证回读，通过 macOS 合成测试及 Windows ARM64 / NTFS 提升权限、普通用户与 ACL 验收，文件身份替换缺陷已修复；Linux ARM64 / ext4 普通用户验收也已通过；[P1-S03c-2](docs/implementation/phase1-source-vault-key-provider.md) 的早期宿主验收结论为「独立 platform provider 已实现；macOS 最小真实密钥库与宿主加密闭环已通过，恢复 / 失败扩展与跨平台仍待验收」。12 月 5 日已在 macOS 验证有资料加密库单次刷新遇到钥匙串拒绝后撤下原文与来源列表。[刷新拒绝验收](docs/evaluation/phase1-encrypted-refresh-native.md#bundled-a-refresh-denied)

- [P1-S04a](docs/implementation/phase1-source-vault-key-bootstrap.md) 已实现 SQLite 密钥初始化事务、v7 维护 checkpoint 和合成失败 / 并发验证；[P1-S04b](docs/implementation/phase1-source-vault-body-migration.md) 已实现 v8 维护专用正文迁移与中断恢复切片；[加密 capture 切片](docs/implementation/phase1-source-vault-capture.md) 已实现维护专用 v9 的新来源 / 版本原子提交与恢复；[核对切片](docs/implementation/phase1-source-vault-reconciliation.md) 已建立独立 inventory 核对与 committed staging link 清理；普通入口仍停在 v6，[显式放弃切片](docs/implementation/phase1-source-vault-abandonment.md) 已完成维护 v10 的两阶段 orphan retirement，[verify / rebuild](docs/implementation/phase1-source-vault-maintenance.md) 已完成独立认证与派生行事务修复；[删除切片](docs/implementation/phase1-source-vault-deletion.md) 已建立维护 v11 的对象清理与既有十组件结果，[历史请求兼容](docs/implementation/phase1-source-vault-legacy-deletion.md) 已建立维护 v12 的旧执行凭据引用和原范围接管；[读取切片](docs/implementation/phase1-source-vault-reader.md) 已建立独立认证读取、目录和检索，并通过精确导出组合验收；[application 加密用例](docs/implementation/phase1-source-vault-application.md) 已接入显式准备、迁移恢复、打开和完整读取 / 导出会话，并接入 import / update、精确删除恢复与 verify / rebuild；[桌面接线](docs/implementation/phase1-source-vault-host.md) 已完成串行 worker、原请求恢复、显式加密 / 维护交互和日志抑制。macOS、Windows ARM64 和 Linux ARM64 已通过真实系统密钥库与桌面正常链路，剩余失败场景与平台范围见[当前状态](docs/status/current.md)。

2026-09-05 审阅发现的中文短语找回、目录只取前 200 条和启动失败后无法进入派生重建，已有版本化中文检索、目录分页与页外回源，以及默认 v6 的显式派生修复入口。各项实际验证范围见[资料库质量验收](docs/evaluation/phase1-local-library-quality.md)。

桌面可以手输或粘贴文本与 Markdown，按来源、格式和保存时间筛选资料。新库默认搜索标题和正文。使用汉字短语索引的资料库中，精确检索完成且没有结果时，桌面会对符合条件的中文长句尝试[按相邻汉字部分匹配](docs/implementation/phase1-chinese-recall.md#partial-search)。看到「部分匹配」时，请核对组名、日期和原文。即使只有一条结果，也可能是另一份安排。可以用空格分开关键词，保留必要条件后再查。

点击搜索结果中的[高亮行](docs/implementation/phase1-chinese-recall.md#preview-line-jump)可定位正文。更正现行手输笔记时，点 `Edit note…` 可在[完整草稿中看到所选行的高亮](docs/implementation/phase1-chinese-recall.md#edit-highlights)。从标题进入则从开头编辑。更正后仍可查看历史版本。[对照卡](docs/implementation/phase1-chinese-recall.md#comparison-line-context)会保留引用的原版本。带出处的本地摘录式问答只使用经核验的精确正文命中。详见[用户复核记录](docs/evaluation/phase1-long-project-value-review.md)和[当前状态](docs/status/current.md)。

首个重点验证场景是围绕一个长期项目保存资料、找回依据、确认和更正事实，再提供受控上下文。完整记忆控制台、真实模型问答、PDF / 图片、向量、多模型、同步、恢复和个人伴侣的阶段依赖见[MVP 路线图](docs/mvp-roadmap.md)。历史 CI 与批次证据见[阶段基线归档](docs/status/2026-09-03-baseline.md)。

## 仓库数据边界

本 Git 仓库只承载代码、规范、治理资产和合成 / 明确脱敏的测试材料，不是用户资料库或 Source Vault。真实个人文件、对话、记忆、ContextPack、Embedding 输入、密钥、本地数据库、同步状态和备份不得进入 Git、Issue、Pull Request 或 CI。

本地仓库检查入口：

```bash
./scripts/check-repo.sh
```

## 许可证

本仓库采用 [RadishMemory Source-Available License](LICENSE)，不是开放源码许可证。未经版权所有者书面许可，不授予复制、修改、再分发或商业使用权。

用户自部署是产品目标，不等于本仓库已授予安装、复制或修改等使用授权。外部试用与发行前需明确授权渠道、分发形式和维护范围；本轮文档不改变 `LICENSE`。

桌面目标的第三方 crates、选定 license option、checksum、默认字体与 bundled SQLite 归属见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) 和 [第三方许可证文本](third_party/licenses/README.md)；这些第三方条款不改变 RadishMemory 自身许可证。
