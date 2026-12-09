# 2026-11-29 桌面刷新、删除恢复与仓库治理日终记录

按上海时间核对本地所有 Git 引用，写入本日终记录前共有 13 个当日提交，均可从 `dev` 到达，包括 PR #6 在 `master` 上产生的合并提交。

## 当日提交

| 提交 | 工作与结果 |
| --- | --- |
| `78c5243` | 增加单文件架构与进度图，节点关联上游、阶段、状态与证据。协作约定要求结论变化时同批更新，仓库检查核对树结构、证据文件和 Cargo 第一方运行依赖。 |
| `45baa6d` | 将成本测试辅助类型 `ClosedLibrary` 的明文配置和加密库位置装入 `Box`，缩小枚举布局。重开仍使用原配置或位置。 |
| `f7cecc1` | Linux、macOS、Windows 各并行运行两组 Rust 测试。application 与 Source Vault 为一组，其余工作区成员为另一组。每个平台执行一次全工作区 fmt 和 Clippy。 |
| `8af8ddc` | PR #6 以 merge commit 进入 `master`，第二父提交为 `f7cecc1`，随后 `dev` 快进回流到该合并点。 |
| `1fae71c` | 修复回流时对已有字体的误报。合并结果若在同一路径继承任一父提交的相同对象，按继承处理。回归覆盖合并新增内容、新路径及范围内先新增后删除的资产。 |
| `01975f2` | B 单用既有测试凭据完成原生只读回读。唯一待办匹配冻结请求，当时为 1 次执行、10 项组件结果、0 份回执，退出后数据库与封存件一致。 |
| `e402693` | B1 升级保留首次执行，B2 继续一次后累计 2 次执行、20 项组件结果、1 份 v2 回执。B3 重开无待办，目标词零命中，终态文件与 B2 一致。 |
| `1a8f52c` | 写后直接读取回执选中的来源。导入文件和新建手输资料的合成凭据加载各从 5 次降至 4 次，文件更新和手输更正各从 6 次降至 5 次。重试或放弃后刷新目录遇拒即停。 |
| `0c2f9f9` | 首次原生单窗只取得按钮焦点，缺少动作记录。新增无窗口按钮回归，在有资料的库上区分按下与激活，并验证成功、入口取消和数据库持锁三条路径。 |
| `4a94c39` | 原生持锁对照中，按名称激活打开按钮一次，界面显示 SQLite 错误码 5，动作在读取凭据前结束。 |
| `fdb3d94` | 同一程序无锁打开独立副本，所有者报告选择「允许」。入口与交付前各两次 secret 查询均成功，显示原活动来源，关闭后文件与封存件一致。 |
| `6e3f5d0` | 修复加密库工具栏刷新在点击当帧仍绘制旧原文的问题。命令派发时 worker 断开也撤下旧视图并显示 `WorkerStopped`，合成回归核对了点击帧和后续重绘。 |
| `a2ecacd` | 旧版 `0ce38b0` 分别重开已应用回执迁移 0013 的明文 v6 和加密 v11，两窗均在启动时报告 `SchemaDrift`，退出后副本完整。两窗未见 Keychain 提示，离线对照中凭据提供器的构造、读取、创建次数均为 0。 |

## 代码与文档核对

- 对照 PR workflow、仓库检查器和资产脚本，补齐了治理文档的资产检查入口。三平台六个 Rust 矩阵项与仓库基线仍汇总到 `Candidate Quality`。成本测试的枚举调整不改变性能预算。[CI 契约](../governance/repository-governance.md#ci-契约)、[资产继承规则](../adr/0001-branch-and-pr-governance.md#二进制资产门禁)
- 对照 controller、worker 和 UI 的点击帧回归，更新宿主文档中写后选中来源、刷新目录遇拒以及命令派发失败时的表现。无锁打开的四次 secret 查询属于应用调用，实际系统提示次数须单独观察。[宿主行为](../implementation/phase1-source-vault-host.md#原请求和恢复)、[合成回归](../evaluation/phase1-local-library-quality.md#desktop-credential-loads)、[无锁原生记录](../implementation/phase1-source-vault-host.md#populated-open-unlocked)
- 将删除实施文档中 B 单的待验描述更新为已验证的「已执行但缺回执」检查点。旧客户端兼容性覆盖上述两种升级后的库。真实凭据拒绝后的正文撤回和持有待处理原请求时的关闭交互仍有各自的验收条件。[删除回执实施](../implementation/phase1-source-vault-deletion.md#deletion-evidence-v2-implementation)、[B 单三窗](../evaluation/phase1-encrypted-deletion-recovery-native.md#native-window-result)、[旧客户端重开](../evaluation/phase1-encrypted-receipt-upgrade-native.md#legacy-desktop-reopen)

## 日终验证与接续

本机离线运行 `./scripts/check-repo.sh` 通过。仓库基线检查 348 个文件，55 项 Python 检查器回归通过，Rust 的 30 组测试共 473 项通过、0 项失败、14 项忽略。另用资产门禁复核当日 `f7cecc1` 到 `8af8ddc` 的实际回流区间，通过。

下次从单来源合成库开始，先确定展示原文所需的最少动作与凭据读取，再决定是否值得开一个常规窗口观察刷新。本次日终只整理文档。具体顺序与停止条件见[当前后续事项](current.md#后续事项)。
