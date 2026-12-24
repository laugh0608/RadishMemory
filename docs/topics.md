---
maintenance: living
---

# 能力专题、实施切片与验收地图

整体范围见[产品定义](product-scope.md)，阶段 0–5 的顺序、依赖和出口见[MVP 路线图](mvp-roadmap.md)。本页连接能力主线、既有子专题及任务 / 验收入口，不重写 canonical schema、ADR、算法、格式或证据。

## 层级与来源

大专题按跨阶段能力归组；子专题复用架构 / 领域章节、ADR 及既有 implementation / evaluation 文档。P1-I、P1-H、P1-S 是原实施单元，P1-F / HF / SF 与 Q 是原验收或质量场景；一个子专题可以分多个切片，不新增第四层规划或替换编号。

current 维护实际能力、跨专题顺位、未关闭问题和停止线；原实施文档维护对应切片的版本、结果与剩余范围；evaluation 保存验收标准及实际证据，status 日期记录保存历史交接。地图只登记来源，不复制执行状态或另建任务卡。方案被接受、有限实现、局部验收与完整阶段通过分别判断。

近期任务统一见[下次建议](status/current.md#下次建议)。[阶段出口](mvp-roadmap.md#mvp-exit)决定交付顺序，任务、场景和结果沿本页的子专题进入。活跃项应能从下表找到输入与结果、依赖与非目标、失败恢复、实施单元、验证方法和未验证范围。远期项只登记边界和进入条件。

## 大专题

| 大专题 | 价值、范围与设计依据 | 阶段 / 协同 | 完成口径 |
| --- | --- | --- | --- |
| 资料库与安全存储 | 原始来源、版本、文件入口、对象加密、迁移、读取与删除；[Source Vault](architecture.md#阶段-1-加密内容寻址-source-vault-边界)、[隐私边界](privacy-threat-model.md#阶段-1-加密-source-vault-信任边界) | M0 / 阶段 1，后续同步复用；客户端与检索协同 | 存储、key provider、协调与宿主分别验收；对象加密不等于 SQLite / FTS 全库加密或完整恢复 |
| 检索与上下文 | 派生索引、权限过滤、中文找回、回源及 Context Compiler；[检索编排](architecture.md#7-retrieval-orchestrator)、[记忆编译](architecture.md#8-memory-compiler) | 阶段 1 / 3；依赖原始真相、时间和外发策略 | 相关性、无答案、权限拒绝、引用、成本与刷新分别有证据；合成命中不关闭完整 Q01 / Q04 |
| 记忆生命周期 | 候选、确认、更正、时间、冲突与遗忘；[记忆模型](memory-model.md) | M0 基线 / 阶段 2；检索与模型集成协同 | 模型输出不直接生成确认事实；拒绝、版本、冲突和删除按原场景验证 |
| 客户端体验 | 本地宿主、目录、可见交互、恢复窗口与中文显示；[宿主架构](architecture.md#阶段-1-本地资料库宿主边界) | 阶段 1，阶段 5 伴侣体验后置；存储与检索协同 | 正常 / 取消 / 错误 / 重开及平台可见证据成立；headless 不代替原生窗口，虚拟形象不独立持有画像 |
| 同步与模型集成 | [模型与 Gateway](radishmind-boundary.md)和[端点与同步域](client-server-connection-plan.md)分别治理 | 阶段 1 可选直接适配，阶段 3 多模型，阶段 4 多设备闭环 | 外发前授权，失败关闭。零知识同步独立取证，不以模型调用为前置 |
| 交付、质量与评测 | M0 固定评测、平台 / 原生验收、质量关闭、依赖与分发说明 | 贯穿各阶段，整合其他主线证据 | 输入、版本、平台、预算、结果和未验证面明确；有限正常链路不关闭 P1-S05，测试数不等于产品完成度 |

## 子专题主要归属

以下入口各有唯一主要归属；跨专题只链接协同。ADR、schema、隐私与案例是共同约束，不复制为各主线的另一套合同。

| 主要归属 | 子专题 / 原来源 | 实施单元与协同 | 验收与实际结果来源 |
| --- | --- | --- | --- |
| 资料库与安全存储 | [文件入口](adr/0006-phase1-text-markdown-file-entry.md) | P1-I01–I04；客户端提供显式选择，检索使用派生文本 | 原 P1-F01–F18 与 current；原件精确导出不代表整体记忆恢复 |
| 资料库与安全存储 | [来源身份与版本](memory-model.md#sourceartifact)、[媒体导入](architecture.md#3-ingestion-pipeline) | M0 固定来源与片段。阶段 1 媒体评审等待 P1-S02 至 S05 | 原件可回读，解析失败不伪造片段。媒体坐标、隔离和引用按[阶段门槛](mvp-roadmap.md#phase1-gates)单独评审 |
| 资料库与安全存储 | [对象加密合同](adr/0008-phase1-encrypted-source-vault.md)、[依赖与密码套件](implementation/phase1-encrypted-source-vault-dependency-review.md)、[P1-S03a portable crypto dependency landing](implementation/phase1-source-vault-portable-crypto.md) | P1-S01 / S02 / S03a。冻结密钥、AAD 与对象边界 | 核对 manifest / lockfile / notices 变化、合成测试及 [P1-SF01–SF18](evaluation/source-vault-matrix.md#sf-matrix) 适用项 |
| 资料库与安全存储 | [P1-S03b immutable object filesystem adapter](implementation/phase1-source-vault-filesystem.md)、[key provider](implementation/phase1-source-vault-key-provider.md) | P1-S03b / S03c-2。平台凭据和文件系统分别核对 | 对象发布按 durable no-overwrite publish 与认证回读验收。平台证据汇总至 [P1-S05](evaluation/source-vault-matrix.md#s05) |
| 资料库与安全存储 | [密钥初始化](implementation/phase1-source-vault-key-bootstrap.md)、[正文迁移](implementation/phase1-source-vault-body-migration.md)、[加密 capture](implementation/phase1-source-vault-capture.md) | P1-S04a / S04b 及后续协调；v7 / v8 / v9 保持原维护身份 | 原故障与中断证据；默认 v6 与显式已迁移入口不混用 |
| 资料库与安全存储 | [inventory 核对](implementation/phase1-source-vault-reconciliation.md)、[显式放弃](implementation/phase1-source-vault-abandonment.md)、[verify / rebuild](implementation/phase1-source-vault-maintenance.md) | P1-S04；精确请求 / pending / 派生维护 | 各原实施记录；不自动推进未授权删除或清理用户材料 |
| 资料库与安全存储 | [对象删除](implementation/phase1-source-vault-deletion.md)、[历史请求兼容](implementation/phase1-source-vault-legacy-deletion.md)、[认证读取](implementation/phase1-source-vault-reader.md) | P1-S04；v11 / v12、原请求、目录 / 搜索与精确导出 | 原结果、历史请求检查及跨进程证据；派生与备份保留范围单列 |
| 资料库与安全存储 | [Keychain 有限诊断](evaluation/phase1-keychain-prompt-diagnostic-plan.md) | D01 / D02 / M01；客户端与原生验证协同 | 原冻结件与日期结果；M01 按 current 暂缓，不沿用旧授权或绕过摘要 |
| 检索与上下文 | [全文与版本化中文检索](implementation/phase1-chinese-recall.md)、[部分匹配](implementation/phase1-chinese-recall.md#partial-search) | 阶段 1 依赖当前版本与权限。只允许桌面资料精确结果为空后按 ADR 0009 进入部分匹配 | [Q01](evaluation/phase1-chinese-retrieval-baseline.md#retrieval-status)、[Q04](evaluation/phase1-local-library-scale.md)、[Q06](evaluation/phase1-local-library-quality.md#quality-status)分别验相关性、成本及引用 |
| 检索与上下文 | [权限过滤](architecture.md#6-policy-engine)与[检索编排](architecture.md#7-retrieval-orchestrator) | 阶段 1 先验证硬过滤发生在全文候选选择前，再评审可替换向量和混合召回 | [Q05](evaluation/phase1-local-library-quality.md#q05-跨阶段交接)及[对照方案](mvp-roadmap.md#基线对照方法)。拒绝时不扩权，索引可重建 |
| 检索与上下文 | [上下文编译](architecture.md#8-memory-compiler)与[外发清单](privacy-threat-model.md#模型外发控制) | 首次云端调用前先有最小授权和清单。阶段 3 扩展预算、冲突说明和模型适配 | 能解释资料选择、引用、接收方和实际尝试。预算不足或授权变化按原策略处理 |
| 记忆生命周期 | [候选](memory-model.md#memoryproposal)、[决定](memory-model.md#memorydecision)与[状态机](memory-model.md#状态机) | M0 冻结约束，阶段 2 接入用户审查 | [M0 场景](evaluation/m0-local-memory-loop.md)与[阶段 2](mvp-roadmap.md#阶段-2长期记忆生命周期)分别核对确认、拒绝、暂缓、重复抑制和维护成本 |
| 记忆生命周期 | [时间、版本与冲突](memory-model.md#时间与冲突) | 阶段 2 将有效时间、记录时间和来源关联，历史查询接续 Q05 | 重开后能区分当时有效与已知，冲突未解时展示各方依据 |
| 记忆生命周期 | [遗忘与撤回](memory-model.md#遗忘与删除) | 本地请求与删除证据由存储执行，阶段 4 同步传播 | 删除后重建不复活。跨设备、离线和备份状态按[删除保证](privacy-threat-model.md#删除保证)分别报告 |
| 客户端体验 | [本地宿主](adr/0007-phase1-local-library-host.md)、[应用接入](implementation/phase1-source-vault-application.md)、[桌面加密入口](implementation/phase1-source-vault-host.md) | P1-H02–H05 / P1-S04–S05。一次性文件选择、明文与显式加密入口分开 | P1-HF01–HF12、Q02 / Q03 和[原生判据](evaluation/phase1-source-vault-native-acceptance.md#platform-gates)。失败撤回旧视图，重开核对原请求 |
| 客户端体验 | [手输](adr/0010-phase1-desktop-text-entry.md#更正与查看)、[阅读](implementation/phase1-chinese-recall.md#reading-position)、[编辑](implementation/phase1-chinese-recall.md#edit-hit)、[对照](implementation/phase1-chinese-recall.md#comparison-line-context) | 阶段 1 按所选来源、版本和命中位置回源 | Q06 与[隔日复核](evaluation/phase1-long-project-value-review.md#value-decision)。旧结果失效、历史引用、键盘操作分别核对 |
| 客户端体验 | [中文显示](implementation/phase1-desktop-chinese-display.md) | 固定字体 / 中文窗口；检索不以字形通过代替召回 | [macOS 760×520 原生记录](evaluation/records/2026-11-29-library-acceptance.md#macos-catalog-and-min-viewport)与[Debian ARM64 无窗口字体回归](implementation/phase1-desktop-chinese-display.md#debian-arm64-font) |
| 客户端体验 | [无障碍与键盘操作](implementation/phase1-chinese-recall.md#keyboard-edit) | 依赖可见焦点、位置提示和窗口状态 | 键盘任务、离屏回归和 VoiceOver 单列，不用鼠标成功代替 |
| 客户端体验 | [伴侣体验](architecture.md#10-companion-experience) | 阶段 5 在 MVP 后复用同一记忆核心 | [会话、解释和提醒](mvp-roadmap.md#阶段-5个人伴侣体验)需能恢复、回源和撤销 |
| 同步与模型集成 | [直接适配与可选 Gateway](radishmind-boundary.md#集成阶段) | 首次接线前按 ADR 0004 验证合格 mock 或直接 adapter，集成阶段保留两条可比较路径 | [调用验收](adr/0004-radishmind-optional-gateway-entry.md#验收门槛)覆盖授权、用量、取消和失败，首次不接 Workflow |
| 同步与模型集成 | [端点与同步域](client-server-connection-plan.md) | 阶段 4 同一安装包选择官方或自部署后端 | 断线本地可用。两个域的密钥、凭据和删除证据隔离，两侧分别验收 |
| 同步与模型集成 | [设备、复制与恢复](adr/0003-zero-knowledge-sync-first.md) | 受信设备处理密文操作与冲突，不依赖 Gateway | [第二设备演示](mvp-roadmap.md#完整-mvp-首个可演示场景)核对版本、离线删除与重建。设备吊销、真实备份恢复与防回滚按 [ADR 0003](adr/0003-zero-knowledge-sync-first.md#验收门槛)另验 |
| 交付、质量与评测 | [M0 合成评测](evaluation/m0-local-memory-loop.md)、[fixture 合同](evaluation/m0-fixture-contract.md) | M0 固定输入、操作与指标 | 原 runner 与 schema 证据，不更改样本 / 评分或用 production 输出反推期望 |
| 交付、质量与评测 | [本地资料库质量](evaluation/phase1-local-library-quality.md)、[中文基线](evaluation/phase1-chinese-retrieval-baseline.md)、[候选比较](evaluation/phase1-chinese-retrieval-candidates.md)、[分行漏搜与职责混淆](evaluation/phase1-chinese-retrieval-candidates.md#role-variants) | Q01–Q08；相应主线负责修复 | 原质量关闭条件、标签与结果；[R 与 Q 分项结果](evaluation/phase1-local-library-quality.md#quality-status)跟踪未验证面 |
| 交付、质量与评测 | [原生验收](evaluation/phase1-source-vault-native-acceptance.md)、[Windows / Linux provider 与 GUI](evaluation/phase1-windows-linux-provider-gui-plan.md) | [SF 与 P1-S05 矩阵](evaluation/source-vault-matrix.md)整合；存储 / 客户端 / 检索协同 | 原操作单与结果，保持固定输入、授权与未覆盖窗口；不重新消费历史操作包 |
| 交付、质量与评测 | [依赖基线](implementation/m0-rust-dependency-baseline.md)、[桌面依赖](implementation/phase1-desktop-dependency-review.md)、[第三方 notices](implementation/phase1-third-party-notices.md) | 工程与分发跨阶段约束 | 原锁定图、许可和目标范围；构建不等于发行包或供应链已全面验收 |
| 交付、质量与评测 | [用户价值](evaluation/phase1-long-project-value-review.md#value-decision)与[定向复验](evaluation/replay.md) | 有限技术验收后按长期项目复核自主找回、回源、更正与管理成本 | 区分自主、提示、观察者核对和未测，结合误用风险判断是否继续改动 |
| 交付、质量与评测 | [发布兼容](evaluation/source-vault-matrix.md#release-compat)与[发行准备](mvp-roadmap.md#可持续使用与交付验证) | 支持目标、候选包和分发授权明确后分平台核对 | 中文显示、安装包内容、许可与维护范围单列，发行独立验收 |

<a id="当前五项后续的任务与验收链"></a>

## 2026-11-10 有限批次证据索引

沿[当时的有限交付决定](status/2026-11-10-planning-closeout.md)查询原五项的证据。表内编号只用于回查，现行顺位见[下次建议](status/current.md#下次建议)。

| 原范围 | 牵头 / 协同 | 原任务与验收来源 |
| --- | --- | --- |
| 1. 已迁移库启动引导 | 客户端体验；存储提供只读格式 / 迁移资格 | [有限批次](evaluation/phase1-local-library-quality.md#finite-desktop-closeout)；先区分 v6、未完成迁移、已完成受支持格式与损坏 / 未知，保持显式 key 调用和失败关闭 |
| 2. 用户路径与必要质量 | 客户端体验；检索、存储与质量协同 | 原 Q01 / Q02 / Q03 / Q05 / Q06、[原生尺寸与旧格式](evaluation/phase1-recall-native-acceptance.md)及[Source Vault 整合清单](evaluation/phase1-local-library-quality.md#source-vault-closeout)；已有结果按原批次复用，必要缺口不因有限范围而免除 |
| 3. 本批性能边界 | 检索与上下文；质量和存储协同 | [Q04 有限规模评审](evaluation/phase1-local-library-scale.md#finite-scale-review)；代表输入与预算先定，100 来源成本与 201 条功能不互换，后续规模按支持目标启动 |
| 4. 技术后价值复核 | 交付、质量与评测；客户端与产品协同 | [有限出口](evaluation/phase1-local-library-quality.md#finite-desktop-closeout)、[产品价值场景](product-scope.md#首个价值验证场景)与[长期项目用户复核](evaluation/phase1-long-project-value-review.md) |
| 5. 平台分项与独立暂停 | 相应平台 / 存储专题；质量协同 | [技术验收与发布兼容](evaluation/source-vault-matrix.md#s05)分开跟踪。Windows / Linux 原[平台计划](evaluation/phase1-windows-linux-provider-gui-plan.md)、完整 P1-S05 与原合同继续开放；M01 沿[诊断计划](evaluation/phase1-keychain-prompt-diagnostic-plan.md)暂停，恢复需重新核对身份和冻结范围 |

## 后续能力与维护

阶段 2 记忆控制台、阶段 3 多模型 / Context Compiler、阶段 4 零知识同步和阶段 5 伴侣体验继续按原路线图进入；不为远期子专题创建占位任务或新依赖。[长期记忆研究](long-term-memory-research.md)提供问题和连续性验证线索，不能替代当前顺位、ADR 或实现证据。

活跃工作完成时更新原实施 / 验收文档与 current 引用；精确结果与交接进入日期记录。原始对象、结构化记忆和派生投影的所有权、规范版本和隐私边界保持原来源。维护规则见[协作专题](governance/agent-collaboration.md#规划层级与状态维护)。
