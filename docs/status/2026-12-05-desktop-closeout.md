# 2026-12-05 桌面资料库验收与平台复核

从上次日终提交 `a738eb5` 到 `af90b16`，`dev` 新增 13 个提交。3 个提交补充桌面或 SQLite 回归，1 个调整 CI 和仓库检查，其余 9 个记录原生验收与用户复核。这段范围内，应用和存储 crate 的变动均在测试文件，桌面运行代码、数据库 schema 和依赖锁文件均无变动。

## 代码与验收结论

| 提交 | 对照代码、工作流与验收记录的结果 |
| --- | --- |
| `6d1c719`、`cd519c0` | 单来源加密库在启动、打开、查看原文、刷新四步中，合成凭据加载增量依次为 0、2、1、2。若在查看原文时拒绝或取消，后续两帧均显示库不可用，旧标题与原文撤下，凭据加载停在这一次。[刷新预演与原文读取回归](../evaluation/phase1-encrypted-refresh-native.md#preparation-offline-review) |
| `7c1809c` | PR 工作流在 Linux amd64 与 Windows 各运行两组 Rust 测试。其中一组同时负责全工作区 fmt 和 Clippy。两平台四个矩阵项和仓库基线汇总至 `Candidate Quality`。本次修正进度图中仍写作三平台的治理节点。[CI 契约](../governance/repository-governance.md#ci-契约) |
| `d3ed078`、`a6c7b9e`、`2891766`、`39b6195`、`da6ef35`、`c39272a` | 先区分打开时取消、新合成库正常刷新、独立重开和提示归属。12 月 5 日在已显示 60 字节原文的 A 单副本中，所有者对唯一一次刷新触发的提示选「拒绝」。窗口返回 `ListSources … KeyStoreCancelled`，正文、标题与来源列表持续撤下，关窗后五项文件摘要一致。所选 macOS 文本资料库技术批次至此通过。[原生拒绝结果](../evaluation/phase1-encrypted-refresh-native.md#bundled-a-refresh-denied) · [有限出口](../evaluation/phase1-local-library-quality.md#finite-desktop-closeout) |
| `1930ea7`、`7b5dcfe` | macOS 在发布失败且采集待处理时，取消关闭保留内存请求，确认关闭后重开仍可见持久化待办。另在 SQLite 合成回归中，延迟外键使回执在 `COMMIT` 时失败。解除故障后直接提交同一回执，最终为 1 次删除执行、10 项组件结果、1 份 v2 回执。[采集关闭与重开](../implementation/phase1-source-vault-host.md#macos-pending-capture-close) · [回执提交回归](../implementation/phase1-source-vault-deletion.md#evidence-commit-failure) |
| `0784eee`、`af90b16` | 海棠观测在明文库保存两条合成资料，间隔 12 分 15 秒后，参与者用「第六」找回原决定，更正后用同一词读到 v2。观察者确认 v1 仍可从历史打开，删除目标两版并独立重开后只剩归档对照可回源。参与者暂未提出改进要求。更长周期与更大资料量仍待观察。[分工与结果](../evaluation/phase1-long-project-value-review.md) |

## 本次收尾

Debian 13.6 ARM64 已从 `af90b16` 离线构建桌面程序，三项无窗口回归通过，覆盖中文绘制、混排换行和实际桌面绘制帧。客体桌面当时由另一会话使用，已保留可执行文件供下一次目视核对。字体专题记录产物 SHA-256，进度图的字体与平台节点均可直接查到该证据。[Debian 字体结果](../implementation/phase1-desktop-chinese-display.md#debian-arm64-font)

下次从 Debian 原生窗口的中文标题、查询和原文开始。开窗条件、样本、验收标准与桌面仍被占用时的安排见[当前后续事项](current.md#后续事项)。
