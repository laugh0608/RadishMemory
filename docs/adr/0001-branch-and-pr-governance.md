---
maintenance: normative
---

# ADR 0001：分支、PR 与 Ruleset 治理

日期：2026-08-29

状态：Accepted

## 背景

决策时，RadishMemory 处于文档先行和实现前定义阶段。产品范围、记忆状态、隐私承诺、同步信任与删除语义都属于高影响长期边界；如果长期直接在稳定主线上累积提交，日常探索、阶段基线和紧急修复会混在同一条历史中，也难以形成可复核的晋级门禁。

Radish、RadishMind、RadishCatalyst、RadishFlow 和 RadishAxiom 已共同验证了“日常集成分支、稳定主线、PR 门禁、稳定主线合并后回流”的基本拓扑。本项目采用这些通用原则，但只保留技术栈无关的治理骨架，并把个人数据、记忆语义、隐私和删除声明作为自己的审查边界。

## 决策

### 分支职责

- `master`：稳定主线和 GitHub 默认分支，只通过 Pull Request 接收变更。
- `dev`：常态开发与集成分支。由于 GitHub 默认目标是 `master`，普通贡献创建 Pull Request 时必须显式选择 `dev`。
- `feature/*`：边界清楚的产品或实现功能。
- `fix/*`：非紧急缺陷修复。
- `docs/*`：不改变实现行为的文档工作。
- `proposal/*`：产品、记忆语义、隐私、同步、公共 schema 或跨项目协议提案。
- `experiment/*`：检索、模型、索引、同步或评测实验；实验结果不自动成为正式架构。
- `chore/*`：仓库、脚本、CI、依赖和治理工作。
- `hotfix/*`：仅用于必须直接修复稳定主线的问题。
- Agent 需要隔离或并行时使用 `agent/<topic>`，串行普通任务沿用 `dev`。

不同时维护 `main` 别名。若未来迁移默认稳定分支，必须通过新的治理变更同时更新远程设置、Ruleset、工作流、模板和文档。

### 开发与合并拓扑

普通变更形成 `dev -> master -> dev` 闭环；确有隔离或评审需要时，在前面增加 `topic -> dev`：

1. 串行推进的普通开发直接在 `dev` 完成，并执行风险匹配的本地验证；项目所有者明确要求、外部贡献、并行写入、风险隔离或明确评审需求才使用主题分支 PR。Agent 不自动创建 `codex/*` 分支或额外 worktree。
2. 产品、文档、schema、治理或实现切片达到阶段稳定标准后，从 `dev` 向 `master` 发起 PR。
3. `dev -> master` 阶段 PR 优先使用 merge commit，以保留阶段边界并让未继续前进的 `dev` 可以 fast-forward 回流。
4. 仓库允许 rebase merge，但使用后必须接受提交 SHA 改变，并以普通 merge 把 `master` 回流到 `dev`。
5. 禁用 squash merge；仓库需要可审计的提交粒度，贡献者应在合并前整理无意义的临时提交。
6. 任何进入 `master` 的阶段 PR 或 hotfix PR 合并后，都必须在下一轮 `dev` 开发前完成 `master -> dev` 回流。
7. 共享 `dev` 不通过 rebase、reset、force push 或其它历史重写伪造同步状态。

回流后应确认：

```bash
git merge-base --is-ancestor origin/master dev
git rev-list --left-right --count origin/master...dev
```

第一条必须成功，第二条左侧计数必须为 `0`。可快进时使用 fast-forward；无法快进时先检查分支图，再以普通 merge 回流并执行与冲突或实际文件变化相称的验证。

### Pull Request 规则

- `master` 禁止直接 push、force push 和删除。
- 所有 `master` 变更必须通过 PR，并解决全部 review conversation。
- `master` PR 必须通过 strict / up-to-date 的 `Candidate Quality` 聚合检查。
- 单人维护阶段要求 `0` 名批准者；形成稳定第二维护者或持续外部贡献后，再提升审批数并评估 CODEOWNERS。
- 启用 unattributed Copilot changes 的额外审批；仅当 GitHub 无法把 Copilot 提交归因给 Pull Request 作者时，要求至少一名批准者。
- 产品范围、记忆状态、时间冲突、权限、外发、同步、删除、RadishMind 边界或公共 schema 变化必须说明兼容性、迁移、失败模式、隐私影响和验证证据。
- 只有静态检查、mock 或局部测试时，不得把结果表述为隐私保证、删除完成、零知识或生产可用。
- 管理员绕过仅限 Pull Request 内，不开放直接 push 绕过。

### CI 与 required context

远程 Ruleset 只绑定稳定 context `Candidate Quality`，并限定来源为 GitHub Actions App。它聚合 `Repo Hygiene` 与 `Rust Quality`。前者覆盖治理文件、文本、链接、JSON、敏感路径、模板、Ruleset、workflow、提交信息和 diff 卫生。PR 事件另逐笔检查[二进制资产与源码、文档体量](../governance/repository-governance.md#资产与单文件体量)。后者在 Linux amd64 和 Windows 运行固定工具链的 fmt、Clippy 和 locked test，macOS 原生相关包在本机回归。

随着实现推进，schema 兼容、权限拒绝、记忆状态、删除传播和供应链检查应按稳定职责加入聚合 job，而不频繁更换远程 required context。

2026-10-18 首次拆分 Windows 的 Source Vault 与其余 workspace 测试。2026-11-29 的 PR #6 中，Linux 和 macOS 都在完成桌面测试后进入 Source Vault 时触及 10 分钟上限。三平台改为按包并行运行 application 与 Source Vault 一组、其余 workspace 一组。两组合计覆盖全工作区，每个平台执行完整 fmt 和 Clippy。逐 job 10 分钟上限及聚合失败关闭继续生效。[仓库治理](../governance/repository-governance.md#ci-契约)

2026-12-09 的 PR #7 中，Windows 的 `remaining-workspace` 用时 9 分 59 秒，其中 Clippy 用时 1 分 35 秒，测试步骤用时 7 分 57 秒。桌面包单元测试占其中约 4 分 41 秒。Windows 将桌面包发到独立的并行测试组，由同一个 `Candidate Quality` 门禁汇总三组结果。逐 job 保留 10 分钟上限。[PR #7 Windows 日志](https://github.com/laugh0608/RadishMemory/actions/runs/48292462757/job/148263205127)

Conventional Commits 由仓库检查器对 PR commit range 执行，不在 Ruleset 中添加提交信息正则，避免 GitHub 自动生成的 merge commit 与远程规则冲突。

### `dev` 的阶段性保护

当前单人维护阶段不保护 `dev`，普通 push 不自动触发 CI；目标为 `dev` 的 PR 会运行完整 `PR Checks`，供外部贡献和并行分支使用。

满足任一条件时重新评估 `dev` Ruleset：

- 有两名或以上稳定维护者；
- 持续接受外部贡献；
- 多个自动化协作者并行写入共享分支；
- 曾因绕过检查导致隐私、记忆语义、治理或构建基线回归。

### 暂不启用的规则

- 不创建 CODEOWNERS 或要求 code owner review；当前没有真实多人所有权结构。
- 不要求签名提交；跨平台签名、密钥恢复和机器人身份方案尚未建立。
- 不创建 tag Ruleset、自动 Release 或部署 workflow；当前没有冻结版本载体、支持矩阵、兼容承诺和发布验收。
- 不启用 Merge Queue；当前单人阶段没有并发合并收益，workflow 也未监听 `merge_group`。未来启用必须先补触发器并进行队列验证。
- 不把个人资料路径限制委托给远程 push Ruleset；仓库内检查始终执行，未来可在计划与仓库可见性允许时增加远程纵深防御。

## 远程落地

仓库中的 JSON 是声明式模板，不会自动修改 GitHub。启用顺序、现状核对和回滚要求见 [Ruleset 说明](../../.github/rulesets/README.md)。远程写入属于独立管理动作，必须先确认目标仓库、现有 Ruleset、Merge options、默认分支和 `Candidate Quality` 已实际产生。

## 后果

收益：稳定主线、日常探索和紧急修复边界明确；每次稳定合并都会回到下一轮 `dev` 祖先链；required context 可在检查组件增长时保持稳定；隐私和记忆语义变化在合并前获得显式审查。

代价：阶段合并后多一次强制回流和拓扑确认；禁用 squash 后需要维护可审计的提交历史；Ruleset、workflow、PR 模板、检查器和文档必须同步维护；`dev` 未保护阶段依赖直接提交者执行本地验证。

## 变更要求

调整分支职责、默认分支、合并方式、required context、审批数、bypass、CODEOWNERS、签名、发布或回流规则时，必须同步更新本 ADR、仓库治理文档、Ruleset 模板与说明、PR 模板、workflow、贡献指南和协作入口。

## 二进制资产门禁

本仓采用 [Radish 系列资产规则 v1](https://github.com/RadishIntelligence/.github/tree/main/asset-policy/v1)。单个二进制超过 5 MiB 时须登记例外，新增二进制合计超过 10 MiB 时提示复核。本仓的输出路径和例外以 [policy.tsv](../../.radish-assets/policy.tsv) 为准。

新克隆在仓库根目录运行 `git config --local core.hooksPath .githooks` 启用本地钩子。PR 检查会核对新增提交中的资产。可用 `bash .radish-assets/check.sh --staged` 检查暂存区。

pre-push 与 PR 门禁逐个检查范围内的新增提交。合并结果在同一路径沿用任一父提交的相同 Git 对象时，按继承处理，`master` 快进回流到 `dev` 也遵循此规则。合并时增加的路径或与所有父提交都不同的内容仍按资产规则检查。范围内曾新增又删除的资产也在引入它的提交上检查。
