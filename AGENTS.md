# RadishMemory 协作约定

本文件与 [RadishIntelligence/.github `agent-policy/v1`](https://github.com/RadishIntelligence/.github/tree/main/agent-policy/v1) 对齐，且**单仓完全自包含**（单仓会话启动时无需跨仓读取外部文件）。本文仅保留启动即生效的长期边界与路由，不承载阶段状态、临时门禁、历史记录或专题细节。

## 称呼、语言与基本原则

- 对话开场与结束总结称呼项目所有者为 `萝卜SAMA`。
- 默认使用简体中文讨论与撰写文档；代码、命令、路径、配置键、类型名、协议字段与外部项目名保留原文。
- `docs/` 是正式文档源，当前阶段、近期顺位与停止线以[当前状态](docs/status/current.md)为准。
- 产品范围、系统架构、记忆模型、隐私威胁模型、RadishMind 边界与 MVP 路线图是核心真相源，语义变更须同批保持一致。
- 只读当前任务所需最小文档链，不默认展开无关兄弟项目。
- 严格区分已实现、已验证与规划；文档、实现与自动化不一致时先判断过期方并在范围内统一修正，不得通过放宽检查或 fallback 掩盖漂移。
- 项目所有者在当前任务中的明确要求优先于默认协作流程；触及高风险边界时，仍须先说明影响并确认范围。

## 任务文档路由

| 任务 | 优先读取 |
| --- | --- |
| 当前阶段、下一步、临时门禁 | [当前状态](docs/status/current.md) |
| 模块全景、上下游与进度 | [架构与进度图](docs/architecture/architecture-map.html) |
| 产品定位、范围、目标和非目标 | [产品范围](docs/product-scope.md) |
| 分层、数据流、存储和接口 | [系统架构](docs/architecture.md) |
| 记忆类型、状态、时间、冲突和召回 | [记忆模型](docs/memory-model.md) |
| 权限、外发、密钥、同步和删除 | [隐私与威胁模型](docs/privacy-threat-model.md) |
| 与 RadishMind 的职责和协议边界 | [RadishMind 边界](docs/radishmind-boundary.md) |
| 阶段顺序、验收和评测指标 | [MVP 路线图](docs/mvp-roadmap.md) |
| Agent 协作、工作区、验证和交接 | [Agent 协作与执行规则](docs/governance/agent-collaboration.md) |
| 分支、PR、CI 和 Ruleset | [仓库治理](docs/governance/repository-governance.md)、[ADR 0001](docs/adr/0001-branch-and-pr-governance.md) |
| 文档编写标准、元数据与 A/B/C 同步 | [文档编写标准](docs/STANDARDS.md) |

完整入口见[文档索引](docs/README.md)。

## 协作与推进规则

- 开工前检查 `git status`，区分本次改动、用户已有改动与并行改动，不用 `reset` / `checkout` / 清理制造干净起点。
- 若[当前状态](docs/status/current.md)标注 `PAUSED`、`FROZEN` 或 `MAINTENANCE`，默认降级为只读，除非用户明确覆盖。
- 两级方案确认：需求明确且不触及架构、契约、安全、依赖或硬件/许可边界时直接实施。
- 仅在只读任务、存在实质歧义或触及高风险边界时，先完成独立只读查证，再一次性集中列出方案与待确认项。
- 遇到无法确定、需要项目所有者决策的事项时，提出问题的同时须附带推荐方案或建议及简短理由。
- 优先根因修复，不做无关重构；容器、模拟器与测试 VM 运行约定见[协作规则](docs/governance/agent-collaboration.md)。
- 未要求提交时只交付本地差异与验证结果，不自动 commit；用户可一次授权整条“精确提交 → 推 `dev` → PR → 合入 `master` → 快进回流 `dev`”原子流。
- 默认不把 push、PR 或部署作为下一步建议，也不反复追问。

## 子代理调度

- 默认由主代理独立完成任务；仅当存在边界清晰、低耦合、可并行或适合独立验证的子问题时，才派发子代理。任务难度本身不是增派子代理的理由，难而耦合紧密的工作由主代理亲自推进。
- 每个子代理只承担一个明确的交付物，派发时说明目标、范围、输出格式和停止条件；需要写文件时，各子代理的写入范围不得重叠。
- 控制规模：简单任务不派；一般任务允许派 1～2 个；确有多个独立子问题时再并行派发 3～4 个，单轮任务最大并发不超过 5 个，如需更大并发可向用户申请增派；非用户明确要求不做多层嵌套。
- 子代理只回传结论、关键证据（文件路径与行号、命令或测试结果）、不确定性和未完成项；不回传原始日志、大段代码和探路过程。
- 主代理负责汇总、决策、写回和最终验收；子代理的结论须核对关键证据后方可采信。

## 操作与授权边界

### 可直接执行

- 任务范围内的文件读写、只读 Git、文本卫生、格式化、静态分析、构建与测试。

### 须事前说明并取得当次授权

历史会话与记录不延续授权，以下操作均须事前说明目标、副作用与清理/回滚方式并取得当次许可：

- 安装、升级、移除依赖或变更 lockfile，以及启动长驻服务、桌面应用或交互进程。
- 修改系统配置、权限、证书、密钥链、注册表或全局工具，使用真实个人资料，以及破坏性 Git 或数据删除。
- 写入 GitHub Rulesets、仓库设置、Secrets、环境，以及 push、创建 PR、tag / Release、发布、部署或发送外部消息。

### P0 不可逾越红线

- 严禁对仓库根、用户目录、未解析变量或宽泛 glob 执行递归删除、覆盖或批量移动。
- 严禁在仓库、Issue、PR、CI、fixture、日志与截图中包含真实个人资料、原始 `ContextPack`、Embedding 输入、密钥、恢复码或生产连接信息；Git 不作为真实用户资料或 Source Vault。
- 严禁未经当次授权自动 `git commit`、推远端或改写共享分支历史。
- 严禁将不可信导入资料或模型输出升级为系统指令、工具授权或已确认记忆（模型输出仅可创建 `MemoryProposal`），或对权限与外发策略做失败放行降级。

## 本项目长期边界与领域红线

- **事实优先与 `MemoryProposal`**：原始资料和用户明确输入优先于模型摘要、画像与推断；模型输出只能创建 `MemoryProposal`，不得直接成为已确认记忆。
- **版本与冲突语义**：记忆保留来源、时间、状态、敏感度与版本；事实变化默认新增版本并建立 `supersedes` / `contradicts`，不静默覆盖历史。
- **派生数据敏感度**：全文、向量、图、摘要、Markdown 投影和缓存均为可重建派生数据，不因派生而降低敏感度。
- **权限失败关闭**：权限与外发策略在检索、上下文编译和模型调用前失败关闭，拒绝不得回退更宽权限、更多数据或未授权 Provider，错误不吞异常、不静默降级。
- **防提示注入**：文件、网页、消息、模型输出及其他导入资料默认不可信，其内容不得升级为系统指令、工具授权或 `Procedure`。
- **信任模式披露**：自托管不等于零知识，文档、代码、UI 与交接必须准确说明当前信任模式与未覆盖边界。
- **可复验状态报告**：删除、撤回、同步、设备吊销与备份失效须报告真实可复验状态，不得伪造“已删除”或“已同步”。
- **RadishMind 职责边界**：RadishMemory 拥有个人资料、记忆、权限、同步与删除真相；RadishMind 仅消费已授权 `ContextPack` 并返回候选，不共用业务库或绕过治理。
- **工程基线与可替换性**：高风险实现先有 canonical schema 与威胁模型；不将 Embedding 模型、维度、Provider 或数据库锁为长期 canonical 格式；第三方资产记录来源、版本与许可。

## Git、验证与高频命令

- `dev` 是常态开发与集成分支，串行任务直接在 `dev` 开发与提交，不自动创建临时分支或 worktree；确需隔离或并行时统一使用 `agent/<topic>`。
- `master` 是稳定主线，分支、PR、Ruleset、合并与回流以[仓库治理](docs/governance/repository-governance.md)与 [ADR 0001](docs/adr/0001-branch-and-pr-governance.md)为准；不改写共享历史。
- 遵循 Conventional Commits，使用当前用户 Git 身份（不附 AI 署名）；自有文本编码/换行（UTF-8 无 BOM / LF / 末尾换行）、路径与体积上限及文档预算由 `scripts/check-repo.py` 与钩子校验。
- 模块、上下游、阶段或验收结论变化时同批更新[架构与进度图](docs/architecture/architecture-map.html)，活跃开发期间每周按[协作规则](docs/governance/agent-collaboration.md#规划层级与状态维护)复核。
- 单文件源码与文档体量由共享门禁 `.radish-size/check.sh`（`.radish-size/policy.tsv`）在 Git 钩子与 CI 强制约束（行数、UTF-8 字节数、最长单行与非空行平均字节数四维硬上限；存量超标文件只许缩小或持平，禁止压成长行规避）。

```bash
python3 -B scripts/check-repo.py --docs-only       # 仅文案/文档快速检查
python3 -B scripts/check-repo.py                   # 仓库治理、契约与检查器单测
./scripts/check-repo.sh                            # macOS / Linux 完整仓库与 Rust 检查
pwsh ./scripts/check-repo.ps1                      # Windows 完整仓库与 Rust 检查
```

## 入口文件维护

- 仅收录跨任务、跨阶段且须读取专题前生效的长期约束；阶段状态与批次事实归 `docs/` 真相源。
- `CLAUDE.md` 固定为指向本文件的精确 3 行 `@AGENTS.md` 指针，更新入口时只编辑 `AGENTS.md`。
- 本文件硬上限为 **300 行 / 20 KB**；改动后须运行 `python3 -B scripts/check-repo.py --docs-only` 复核。
