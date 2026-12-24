---
maintenance: living
status: partial
statusNote: 三平台已有选定路径的原生证据，完整合成场景与宿主失败窗口仍待逐项核对。
---

# Source Vault 场景与平台验收矩阵

**完整 P1-S05 仍开放。** [ADR 0008](../adr/0008-phase1-encrypted-source-vault.md#合成验收)定义通过条件。本页分别记录合成场景、三平台核心技术验收和发布兼容。[macOS 文本资料库有限验收](phase1-local-library-quality.md#finite-desktop-closeout)仅覆盖已选路径。显式加密只保护受管原始对象，SQLite / FTS 仍保留完整可读正文，详见[隐私与威胁模型](../privacy-threat-model.md)。

<a id="sf-matrix"></a>

## P1-SF 合成场景

表中保留原批次证据并接续 [12 月 24 日离线验收](records/2026-12-24-source-vault-offline.md)。“待核”表示所引证据尚不足以直接判定该项，先核对已有测试和结果，再补缺失的观察。更新时给出构建、入口、输入、实际结果和未覆盖范围，区分未实施、未运行、受阻和运行失败。

| 场景 | 实施与已有证据 | 判定范围及待核项 |
| --- | --- | --- |
| P1-SF01 新建来源 | [加密采集](../implementation/phase1-source-vault-capture.md#提交与重试)在密文发布后原子写入引用、来源、片段、FTS、绑定、最新版本和审计，提交后认证回读。[事务失败回归](../implementation/phase1-source-vault-capture.md#验证与限制)验证回滚。 | 已覆盖协调器成功和提交失败。提交后、返回前中断见 SF12。 |
| P1-SF02 相同字节、不同来源 | [独立导入](../implementation/phase1-source-vault-application.md#写用例合成验收)保留不同来源和版本链，[删除回归](../implementation/phase1-source-vault-deletion.md#验证与限制)保留另一来源。 | [同一默认策略的多版本删除](records/2026-12-24-source-vault-offline.md#deletion)及[不同治理的双向删除](records/2026-12-24-source-governance.md#deletion)均通过。同摘要来源拥有独立的版本链、片段和密文。来源与片段分别保留各自治理。[敏感度与到期时点](records/2026-12-24-source-governance.md#visibility)分别约束精确检索与原引用。限合成应用入口。 |
| P1-SF03 同一绑定重试 | [采集测试](../../crates/radishmemory-source-vault/src/capture/tests.rs)核对来源、对象、尝试记录和审计，[应用回归](../implementation/phase1-source-vault-application.md#写用例合成验收)覆盖版本前进后重放原请求。 | 已覆盖幂等重放。改变输入或过期更新不得据此覆盖新版本。 |
| P1-SF04 重开与读取 | [应用读取](../implementation/phase1-source-vault-application.md#读取批次合成验收)覆盖移除外部原件后重开，[读取会话](../implementation/phase1-source-vault-reader.md#精确导出衔接)核对版本、长度和原字节摘要。 | 已覆盖迁移与新增版本。独立进程重开与系统凭据重登分别取证。 |
| P1-SF05 精确导出 | [导出组合验收](../implementation/phase1-source-vault-reader.md#精确导出衔接)验证原字节、已有目标和越界拒绝。[文件入口](../adr/0006-phase1-text-markdown-file-entry.md#合成验收)另有符号链接与并发占用判据。 | 已验 [Unix 加密导出拒绝目标符号链接](records/2026-12-24-source-vault-offline.md#objects)。[两个加密库在发布点竞争同一目标](records/2026-12-24-object-locators-and-export.md#sf05)连续 12 次均仅一方成功，无覆盖或临时文件残留。跨进程发布与 Windows 链接行为另验。 |
| P1-SF06 密文、标签或 nonce 损坏 | [对象测试](../implementation/phase1-source-vault-filesystem.md#验收与实际证据)覆盖各字段。[应用](../implementation/phase1-source-vault-application.md#读取批次合成验收)和[桌面 worker](../implementation/2026-10-13-encrypted-host.md#2026-10-06-受损库重启与恢复扩展)拒绝坏对象。 | [整体损坏](records/2026-12-24-source-vault-offline.md#objects)在打开、读取、目录、检索、导出、验证和重建均被拒绝。单段合成对象的[密文、标签和两种 nonce](records/2026-12-24-source-vault-offline.md#diagnostics)共 28 次认证失败，已核对各入口的操作名和完整错误文本。 |
| P1-SF07 对象与元数据错配 | [信封测试](../../crates/radishmemory-source-vault/src/envelope_tests.rs)验证外部元数据和加密字段，[文件系统](../implementation/phase1-source-vault-filesystem.md#验收与实际证据)拒绝错误定位信息。 | [交换两份可读对象](records/2026-12-24-source-vault-offline.md#objects)并保留原 SQLite 引用，七个应用入口均拒绝。未修改元数据合同。 |
| P1-SF08 对象缺失或定位分叉 | [读取回归](../implementation/phase1-source-vault-reader.md#验证与限制)拒绝缺失、未知对象，[应用](../implementation/phase1-source-vault-application.md#读取批次合成验收)拒绝原件回退。 | [缺失、未知对象和改放另一定位](records/2026-12-24-source-vault-offline.md#objects)均拒绝，未返回空目录或回退原件。[v8 / v9 引用冲突](records/2026-12-24-object-locators-and-export.md#sf08)被约束拒绝。v8 原对象旁多出未登记副本、缺引用、关联一致但定位错误时，七个入口均拒绝，未改动故障现场。未逐版复验 v10–v12。 |
| P1-SF09 密钥不可用或错误 | [应用读取](../implementation/phase1-source-vault-application.md#读取批次合成验收)区分缺失、锁定、拒绝、取消、错密钥。[写入与维护](../implementation/phase1-source-vault-application.md#写用例合成验收)拒绝并保留原库。 | [应用 20 组拒绝和 worker 更新 5 个位置](records/2026-12-24-source-vault-offline.md#credentials)区分准备、采集和提交后刷新，核对原请求与凭据创建次数。真实 provider 和系统错误仍按平台取证。 |
| P1-SF10 暂存、同步或发布失败 | [文件系统](../implementation/phase1-source-vault-filesystem.md#验收与实际证据)注入发布中断并核对残留，[采集测试](../../crates/radishmemory-source-vault/src/capture/tests.rs)覆盖目标抢占。 | 在[首批四组](records/2026-12-24-source-vault-offline.md#publication)基础上，从采集入口复验[12 组中断](records/2026-12-24-publication-failures.md#matrix)。均未提交新来源或覆盖旧对象。9 组沿用原尝试，1 组重新封装，2 组暂存不完整而拒绝读取与重试。未验证真实同步调用失败或断电。 |
| P1-SF11 发布后、提交前中断 | [子进程退出](../implementation/phase1-source-vault-capture.md#验证与限制)后能用原请求恢复。[对象清单核对](../implementation/phase1-source-vault-reconciliation.md#验证与限制)保留待处理状态并拒绝未知文件。 | 已覆盖未提交来源不可见、精确恢复和未知对象保留。[首次重试拒绝](records/2026-12-24-source-vault-offline.md#publication)后仍仅旧版可读，再用原请求完成新版本。未验真实断电。 |
| P1-SF12 提交后、返回前中断 | [采集检查点](../../crates/radishmemory-source-vault/src/capture/tests.rs)覆盖提交和回读后退出，[应用重试](../implementation/phase1-source-vault-application.md#写用例合成验收)保持对象和来源身份。 | [首次重试拒绝](records/2026-12-24-source-vault-offline.md#publication)后新版已可读，再次执行返回幂等结果。宿主丢失内存快照时不得从外部原件重造请求。 |
| P1-SF13 磁盘满、权限与链接 | [文件系统回归](../implementation/phase1-source-vault-filesystem.md#验收与实际证据)覆盖部分写入后注入 `StorageFull`。[撤销暂存写权限和符号链接单测](../../crates/radishmemory-source-vault/src/filesystem_tests.rs)仅在 Unix 编译。[原生发布失败](../implementation/phase1-source-vault-host.md#macos-pending-capture-close)留下可辨认的密文。 | [空暂存与 20 字节信封前缀](records/2026-12-24-publication-failures.md#visibility)均阻止打开读取器和原请求重试，现场保留。与待提交记录组合时，链接和权限异常下的读取、重试与库外目标保护仍待验。真实磁盘满与其他平台另验。 |
| P1-SF14 健康 v6 迁移 | [迁移前后逐值比较](../implementation/phase1-source-vault-body-migration.md#验证与限制)覆盖多版本、绑定、审计、片段及原字节，已迁移正文由对象提供。 | 迁移前后的[两条既有引用](records/2026-12-24-source-vault-offline.md#migration)均指向各自版本，相同片段、范围和摘要，导出原字节一致。 |
| P1-SF15 迁移中断与重试 | [迁移回归](../implementation/phase1-source-vault-body-migration.md#验证与限制)覆盖六个检查点及四处子进程退出，[应用恢复](../implementation/phase1-source-vault-application.md#读取批次合成验收)复用已发布对象。 | [应用正例](records/2026-12-24-source-vault-offline.md#migration)已复跑，普通打开不续作，显式恢复复用原对象。真实断电未验。 |
| P1-SF16 旧正文、迁移状态或对象损坏 | [迁移回归](../implementation/phase1-source-vault-body-migration.md#验证与限制)拒绝旧正文损坏、状态漂移及坏对象，[维护回归](../implementation/phase1-source-vault-maintenance.md#验证与限制)拒绝修复原始事实。 | [三类损坏各两轮](records/2026-12-24-source-vault-offline.md#migration)均拒绝迁移和普通打开，格式保持 v7 或迁移中的 v8。未遍历每个中断点的组合。 |
| P1-SF17 版本链删除 | [对象退役与十组件](../implementation/phase1-source-vault-deletion.md#验证与限制)、[回执复验](../implementation/phase1-source-vault-deletion.md#deletion-evidence-v2-implementation)及[重建后不可见](../implementation/phase1-source-vault-reader.md#验证与限制)已有证据。 | [两版本和依赖记忆的回执恢复](records/2026-12-24-source-vault-offline.md#deletion)已核对受管对象、引用、十项执行结果及唯一 v2 回执。包装密钥随信封退役，未证明介质、导出或备份已清除。 |
| P1-SF18 不可信内容与诊断 | [文件入口 P1-F17](../../crates/radishmemory-sqlite/tests/source_capture.rs)覆盖不可信 Markdown，[宿主日志策略](../implementation/phase1-source-vault-host.md#有界诊断与日志策略)有隔离进程回归。 | [四组认证失败](records/2026-12-24-source-vault-offline.md#diagnostics)及[加密 Markdown](records/2026-12-24-untrusted-markdown.md#application)已复验。样本端口未观察到额外连接，五张记忆表为空。已查采集、导出、删除回执和[桌面子进程输出](records/2026-12-24-untrusted-markdown.md#worker)。[未覆盖](records/2026-12-24-untrusted-markdown.md#limits)全进程网络、模型与工具授权独立计数、原生和系统日志，仍为部分验证。 |

全部场景须符合原判据。汇总时逐次核对读取和导出的原字节摘要，认证失败、缺失密钥、中断或迁移损坏均不得误报成功。删除后普通召回与重建复活数、策略违规数、持久化明文暂存数和未知对象自动删除数均须为零。未观察的计数保持待核。

<a id="s05"></a>

## P1-S05 三平台核心技术验收

按[实施单元](../adr/0008-phase1-encrypted-source-vault.md#实施单元)核对 application / UI、合成迁移与重启、密钥失败、故障注入、三平台 locked 构建与测试、聚合 `Candidate Quality` 和真实凭据及宿主授权。逐项关联[原生验收计划](phase1-source-vault-native-acceptance.md)和[有限批次缺口](phase1-local-library-quality.md#source-vault-closeout)。仅对所列构建和路径认定结果。

**12 月 24 日离线批次。** 下列记录分别注明测试时的基线和当时加入的改动。表中提交用于定位最终入库的代码。SF18 测试基线与提交之间另有 `86accb2` 的仓库治理调整。

| 测试提交 | macOS ARM64 合成证据 |
| --- | --- |
| `305dcfe` | [凭据失败、发布中断、字段损坏、迁移与删除](records/2026-12-24-source-vault-offline.md) |
| `abba91a` | [SF18 不可信 Markdown 与诊断](records/2026-12-24-untrusted-markdown.md) |
| `d9342b0` | [SF08 定位分叉和 SF05 并发导出](records/2026-12-24-object-locators-and-export.md) |
| `aea29bc` | [SF02 同摘要来源的治理独立性](records/2026-12-24-source-governance.md) |
| `e3affbb` | [SF10 暂存、同步与发布失败](records/2026-12-24-publication-failures.md) |

这些批次未执行 Windows、Linux 构建与测试，也未触发聚合检查。下表的系统凭据与窗口结果均来自各自的历史构建。

| 平台与构建 | 已验证路径 | 失败、限制与待验 |
| --- | --- | --- |
| macOS | `85a1722` [真实 Keychain 与文件选择器](../implementation/2026-10-13-encrypted-host.md#2026-10-06-macos-最小真实闭环)覆盖迁移、读写、导出与删除。`6376def` [受损库](../implementation/2026-10-13-encrypted-host.md#2026-10-06-受损库重启与恢复扩展)验证派生重建和密文损坏拒绝。另有[缺回执恢复](phase1-encrypted-deletion-recovery-native.md#native-window-result)。 | `a738eb5` [刷新遇拒](phase1-encrypted-refresh-native.md#bundled-a-refresh-denied)返回 `KeyStoreCancelled` 并撤回资料。精确读取时序仅有合成证据，`KeyStoreDenied`、锁定或写入中途凭据失败仍待验。 |
| Windows ARM64 | `da4cd4f` [两轮普通用户窗口](phase1-windows-linux-provider-gui-plan.md#2026-10-24-windows-真实执行结果)经 Credential Manager 完成迁移、重登读取、五份精确导出和删除。 | 文件系统 ACL 和 reparse 证据独立。系统拒绝、中途撤权、并发事务与其它错误窗口未由正常链路验证。 |
| Debian ARM64 / GNOME | `c30b310` [两轮窗口](phase1-windows-linux-provider-gui-plan.md#重登第二轮与最终结果)经 Secret Service 完成迁移、重登读取、五份精确导出和删除。 | [失效别名](phase1-windows-linux-provider-gui-plan.md#2026-10-24-linux-前置核对)经单独授权修复。重登后集合锁定阻止预检，用户解锁后才运行，应用遇锁、取消和拒绝仍待验。 |

[历史 PR #5](records/2026-10-24-platform-builds.md#已复核的-ci-证据)在候选 `5dc1dbe` 上取得三平台 CI 和聚合结果。[现行 CI](../governance/repository-governance.md#ci-契约)运行 Linux 与 Windows，macOS 另留本机 locked 构建和测试证据。核对候选提交、构建输入与实际执行范围，旧 CI、离屏测试和真实宿主各自留证。缺项保持开放。

[M01 提示诊断](phase1-keychain-prompt-diagnostic-plan.md)因源码摘要漂移单独暂缓。按[当前状态](../status/current.md)复核身份、冻结范围及当次授权。历史操作单不授权新操作。

<a id="release-compat"></a>

## 发布准备期全面兼容

按支持目标和实际发布候选复验 Windows / Linux 的中文显示、检索格式切换、手输、更正、筛选、对照及相应失败恢复。旧构建曾显示中文方框。[Debian 新字体构建与离屏回归](../implementation/phase1-desktop-chinese-display.md#debian-arm64-font)只覆盖 `af90b16`，可见窗口和 Windows 新字体仍待验。平台支持结论按各自结果更新。

后置的是全面兼容复验。三平台核心技术缺口仍计入 P1-S05。P1-S02 至 P1-S05 分别通过后才可另行评审 PDF / 图片解析，有限技术验收不能提前放行。
