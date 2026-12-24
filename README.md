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

## 当前状态

项目处于阶段 1 工程原型验证。macOS 文本资料库已通过选定路径的有限技术验收，[P1-S05 三平台核心技术验收](docs/evaluation/source-vault-matrix.md#s05)仍开放。完整阶段、发布准备期的全面桌面兼容与发行资格分别验收。当前没有真实模型问答、PDF / 图片解析、向量检索、同步或完整资产恢复。

- 可手输、粘贴或导入 UTF-8 文本与 Markdown，按来源、格式和时间筛选，查看版本、回到原文、更正手输笔记、精确导出与本地删除。
- 新库默认搜索标题和正文。符合条件的中文长句在精确结果为空时尝试[部分匹配](docs/adr/0009-versioned-chinese-recall.md#2026-12-19-桌面资料搜索的部分匹配)。即使只有一条结果，也应回到原文核对组名、职责和日期。摘录式问答只用精确正文命中。
- 默认明文库使用 SQLite v6 inline plaintext body。完成迁移后通过显式入口打开加密对象库，每个来源版本独立加密。对象静态加密覆盖受管原始正文，SQLite FTS 仍保存整文件片段的完整可读正文。标题词项、元数据、历史明文和导出也在保护范围之外。

## 文档入口

- [当前状态与限制](docs/status/current.md) · [文档索引](docs/README.md) · [架构与进度图](docs/architecture/architecture-map.html)
- [产品范围](docs/product-scope.md) · [路线图](docs/mvp-roadmap.md) · [能力专题](docs/topics.md)
- [隐私与威胁模型](docs/privacy-threat-model.md) · [用户价值复核](docs/evaluation/phase1-long-project-value-review.md) · [协作入口](AGENTS.md)

完整 MVP 以阶段 4 的可信多设备闭环为出口。规划中同一安装包可选官方或自部署零知识端点，实际交付范围以[连接规划](docs/client-server-connection-plan.md)和验收证据为准。阶段 5 伴侣体验后置。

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
