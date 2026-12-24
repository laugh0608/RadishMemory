---
maintenance: living
status: partial
statusNote: 三平台各有正常链路证据，失败与恢复场景仍需逐项核对，完整 P1-S05 仍开放。
---

# P1-S05 隔离原生验收计划

本计划承接[桌面宿主](../implementation/phase1-source-vault-host.md)与 [ADR 0008](../adr/0008-phase1-encrypted-source-vault.md)。[验收矩阵](source-vault-matrix.md)汇总原 P1-SF01–SF18 和宿主技术证据，[质量页](phase1-local-library-quality.md#source-vault-closeout)解释对有限文本交付的影响。当前任务只从[下次建议](../status/current.md#下次建议)进入，历史操作单和授权均不续用。

<a id="platform-gates"></a>

## 三平台技术验收与发布兼容

| 用途 | 范围与通过条件 | 结论边界 |
| --- | --- | --- |
| [P1-S05 核心技术验收](source-vault-matrix.md#s05) | 对照矩阵在 macOS、Windows、Linux 分别核对 locked 构建、合成迁移和故障注入、真实 provider 与 GUI、关闭重开、回源导出、删除，以及适用的失败关闭和恢复。每项标明源码、构建、平台、操作、结果与未覆盖面 | 有缺口就保留相应阻塞。必要的三平台技术证据不能推至发布期。本门槛与 P1-S02 至 P1-S04 原条件继续约束 PDF / 图片评审 |
| [发布准备期全面兼容](source-vault-matrix.md#release-compat) | 用候选版本和实际支持目标核对新字体可见显示、窗口尺寸与缩放、中文格式切换、新增工作流和平台行为。见[显示证据](../implementation/phase1-desktop-chinese-display.md#debian-arm64-font)与[质量清单](phase1-local-library-quality.md#source-vault-closeout) | 单列各平台发布结论。全面桌面兼容不作为 P1-S05 的额外前置。如问题影响凭据、迁移、原请求、删除真实性或安全交付，仍回到相应技术项判定 |

### 已有原生证据与限制

- **macOS** 已有[正常闭环](../implementation/2026-10-13-encrypted-host.md#2026-10-06-macos-最小真实闭环)、[受损库恢复](../implementation/2026-10-13-encrypted-host.md#2026-10-06-受损库重启与恢复扩展)、[原请求恢复](../implementation/2026-10-13-encrypted-host.md#2026-10-09-原请求恢复的-macos-原生验收)与[锁竞争](../implementation/2026-10-13-encrypted-host.md#2026-10-09-原生锁竞争与-keychain-只读核对)证据。另有[待处理采集关闭](../implementation/phase1-source-vault-host.md#macos-pending-capture-close)和[原删除请求回执恢复](phase1-encrypted-deletion-recovery-native.md#native-window-result)。
- **真实凭据** 在[有资料库单次刷新](phase1-encrypted-refresh-native.md#bundled-a-refresh-denied)中，用户选择拒绝，应用返回 `KeyStoreCancelled`，等待和返回后均撤下旧资料。点击当帧与入口、交付前的精确时序沿用[合成证据](records/2026-11-29-library-acceptance.md#desktop-credential-loads)。[离线更新对照](records/2026-12-24-source-vault-offline.md#credentials)已区分准备、采集、提交后刷新失败。真实 `KeyStoreDenied`、锁定与写入中途授权行为仍待验。
- **Windows / Linux ARM64** 各有[两轮真实凭据与 GUI 正常链路](phase1-windows-linux-provider-gui-plan.md)，含重登后读取、精确导出和应用层删除。未覆盖的原生故障、其他架构与文件系统须分别报告。旧正常路径不能证明新字体和新增界面兼容。
- **独立诊断** [D01 和 D02](phase1-keychain-prompt-diagnostic-plan.md)保留原观测范围，M01 仍暂停。身份与源码摘要未重新核准时不执行，不以重签、修改 ACL 或绕过绑定解决。

## 已实现的隔离入口

正常无参数启动使用默认目录，已有库先检查格式与迁移状态，首次新建明文库使用 SQLite v6。原生验收使用同一个默认构建产物与 production worker / provider，只显式选择另一目录和既有 host profile：

```bash
./target/debug/radishmemory-desktop \
  --acceptance-root "$ACCEPTANCE_DATA" \
  --acceptance-namespace "$ACCEPTANCE_NAMESPACE" \
  --acceptance-device "$ACCEPTANCE_DEVICE"
```

三个参数必须各出现一次，顺序不限。未知、重复、缺值、不完整组合和不合法身份均拒绝，不回退默认启动。macOS 另有[独立诊断参数](phase1-keychain-prompt-diagnostic-plan.md)，常规验收不启用。namespace / device 沿用 `namespace-` / `device-` 加 32 位小写 hex，profile 沿用 `radishmemory.phase1-host-profile/1`，不增加 canonical schema、key slot 映射或依赖。

- `ACCEPTANCE_DATA` 是预建的绝对目录；拒绝父目录遍历、目录或祖先符号链接，以及默认资料库目录的自身、子目录和祖先。默认路径尚不存在时，也解析最近存在的祖先以排除别名重叠。
- Unix 验收根必须没有 group / other 权限，准备时使用 `0700`；入口不自动改权限。Windows ACL 与 reparse 按[已执行构建](records/2026-10-24-platform-builds.md#2026-10-24-windows-arm64-离线构建与合成测试结果)及实际目标分别判定。
- `host-profile-v1.txt` 必须已经存在、格式合法且与两个显式身份完全相同；不自动生成、修复或替换。数据库文件的符号链接 / 非普通文件也拒绝。
- 参数解析、worker 创建及每条命令执行前复验目录和 profile；重开、原请求重试、failed-open 维护复用同一目标。profile 丢失或换身份时隐藏旧视图并失败关闭，恢复原 profile 后才可继续。
- 原生 UI 工具绑定后先检查窗口身份；正常关闭后通过原进程退出状态确认，不再查询已关闭应用的界面，以免工具重新启动无参数入口。发现默认窗口立即正常关闭并记录副作用。
- 窗口标题和界面标记 Synthetic acceptance；不显示路径、namespace、device 或 slot。无输出 logger / panic 策略提前到原生窗口创建之前安装，worker 内仍复验安装结果。

这提供显式目标绑定与运行前检查，不是抵抗同用户恶意并发替换、硬链接别名或所有 OS 文件别名的文件系统沙箱；不扩张已有 adapter 的保证。文件选择器仍沿用一次性选文件授权，验收操作只选择本任务的合成文件。不能复制日常库 profile 作为“合成”身份。

## 准备与授权材料

准备阶段只在本任务专用、已忽略的目录创建合成材料，不启动 GUI，不访问系统凭据。每批建立独立的 `data`、`input`、`export`、`evidence` 目录，创建随机合成 namespace / device 并写入既有 profile；`data` 中不预置数据库或 key。输入至少包含一个带 ASCII 检索词的 UTF-8 / 中文 Markdown 版本及其更正版本；中文分词质量不因 ASCII 找回通过而关闭。

运行前在仓库外或已忽略的任务操作单填写并核对：

| 项目 | 必须明确的内容 |
| --- | --- |
| 精确目标 | 实际绝对目录、输入 / 导出文件、namespace、device、二进制路径与摘要 |
| 系统 slot | macOS User domain 默认 keychain；generic password；service `io.github.laugh0608.RadishMemory.source-vault`；account `v1:<namespace>:<device>`；label `RadishMemory Source Vault key` |
| 执行动作 | 启动 / 关闭 / 重开本次 GUI；只查询该 slot 是否已存在；经 application 初始化协调器创建或复用、设置固定 label、读回验证；不直接注入 secret |
| 预期影响 | 写入隔离 SQLite、对象 / staging、合成导出和一个系统凭据；可能弹出 Keychain 授权提示，需要用户处理；无服务端、端口、网络、同步或真实资料 |
| 时长 | 最小闭环预计 30–45 分钟；系统提示、失败定位和恢复扩展另按实际评估 |
| 收尾 | 正常退出本次窗口并等待 worker join；保留隔离目录、证据和 slot 以便复验。失败同样保留，不自动删 key 或对象，不停止用户原有进程 |

随机身份降低碰撞概率但不证明 slot 空闲。授权后先精确检查；如出现非本批已记录的既有凭据，停止初始化，不复用或覆盖。不得输出 secret，系统工具不得使用显示密码的选项，不收集全 keychain dump。

以上操作单不授予执行权限。常规验收不含删除 key、锁定整个 keychain、修改默认 keychain / ACL、系统设置、签名安装或远程操作。关闭进程能停止本批运行，不能撤销已发生的迁移或凭据创建；如需完全清理，先确认合成库不再需要，再单独明确授权精确删除 slot 与任务目录，不能将销毁 key 称为普通回滚。

## macOS 验收顺序与判据

| 顺序 | 操作 | 观察与通过条件 |
| --- | --- | --- |
| 1 | 精确 slot 预检后，带完整参数启动空验收根 | 核对 Synthetic acceptance 标识，选择 `Create acceptance library` 后创建 v6。profile 未被替换，无真实库访问 |
| 2 | 导入初始合成 Markdown，检索 ASCII 标记 | 可浏览、回源；记录初始来源 / 版本；不将该结果当作中文检索缺口已修复 |
| 3 | Prepare key → Migrate / resume bodies → Open encrypted objects | 每步按 UI 确认，系统提示由用户处理；创建 / 复用同一 slot，成功认证打开迁移资料；仍显示 FTS 完整明文边界 |
| 4 | 加密导入另一合成文件、更新既有来源、检索、导出历史版本 | 新版本关系正确；旧版导出与原始合成 bytes 精确一致；不重读外部原件冒充历史导出 |
| 5 | 关闭重开并显式 Open encrypted objects | [启动引导](records/2026-11-29-library-acceptance.md#desktop-startup-native)只提示显式打开，不自动读取 key 或退回明文。显式加密打开成功，原 profile、slot、版本与正文可复验，无新 key |
| 6 | Verify、显式删除本批来源、查看 evidence | 按真实组件结果记录 completed / partial / failed；删除后目录 / 搜索不再召回；原输入和此前导出仍在 |
| 7 | 正常退出、核对诊断与产物 | 本批 worker 退出；仅保留约定目标；诊断不含合成正文、身份或 secret；记录原生 stderr 与系统提示的实际观察范围 |

验收证据记录精确构建、场景、操作顺序、真实结果、合成文件摘要、是否产生系统提示及清理 / 保留状态；不记录 secret，不用“没有看到提示”替代取消 / 拒绝测试。日志无泄露检查不等于系统崩溃报告、交换区或第三方内存已清理。

## 后续恢复和失败扩展

按可安全构造的状态单独安排：busy 下重复动作、关闭时原快照提示、提交后刷新失败、原请求重试、重启精确放弃、原删除授权继续、failed-open 派生维护、多实例锁，以及真实提示的取消 / 拒绝。需要故障 seam 的场景必须标记为合成注入，不将默认 production 构建无法构造的状态记为通过。

每次只对照矩阵补缺项。原请求恢复、受损库和权限故障的操作与结果见[10 月 macOS 记录](records/2026-10-28-macos-vault.md#2026-10-06-与-10-09-受损库及原请求恢复)。真实断电、设备级故障或无法安全构造的系统失败保留为未验。

## 分批验收记录

按历史执行批次查阅构建、方法及结果。每项链接指向原始记录的对应段落。

### 10 月 24 日 · 跨平台准备、构建与运行

- <a id="2026-10-24-集中跨平台准备"></a>[2026-10-24 集中跨平台准备](records/2026-10-24-platform-builds.md#2026-10-24-集中跨平台准备)
- <a id="已复核的-ci-证据"></a>[已复核的 CI 证据](records/2026-10-24-platform-builds.md#已复核的-ci-证据)
- <a id="本机离线输入"></a>[本机离线输入](records/2026-10-24-platform-builds.md#本机离线输入)
- <a id="后续分批与停止条件"></a>[后续分批与停止条件](records/2026-10-24-platform-builds.md#后续分批与停止条件)
- <a id="2026-10-24-串行环境核对结果"></a>[2026-10-24 串行环境核对结果](records/2026-10-24-platform-builds.md#2026-10-24-串行环境核对结果)
- <a id="实际环境"></a>[实际环境](records/2026-10-24-platform-builds.md#实际环境)
- <a id="结果回收异常与收尾"></a>[结果回收、异常与收尾](records/2026-10-24-platform-builds.md#结果回收异常与收尾)
- <a id="下一批范围"></a>[下一批范围](records/2026-10-24-platform-builds.md#下一批范围)
- <a id="2026-10-24-linux-离线输入包与-arm64-执行方案"></a>[2026-10-24 Linux 离线输入包与 ARM64 执行方案](records/2026-10-24-platform-builds.md#2026-10-24-linux-离线输入包与-arm64-执行方案)
- <a id="输入封包与宿主验证"></a>[输入封包与宿主验证](records/2026-10-24-platform-builds.md#输入封包与宿主验证)
- <a id="下一批精确范围与命令"></a>[下一批精确范围与命令](records/2026-10-24-platform-builds.md#下一批精确范围与命令)
- <a id="2026-10-24-linux-arm64-离线构建与合成测试结果"></a>[2026-10-24 Linux ARM64 离线构建与合成测试结果](records/2026-10-24-platform-builds.md#2026-10-24-linux-arm64-离线构建与合成测试结果)
- <a id="输入与真实运行结果"></a>[输入与真实运行结果](records/2026-10-24-platform-builds.md#输入与真实运行结果)
- <a id="回收与单机收尾"></a>[回收与单机收尾](records/2026-10-24-platform-builds.md#回收与单机收尾)
- <a id="2026-10-24-windows-arm64-离线构建与合成测试结果"></a>[2026-10-24 Windows ARM64 离线构建与合成测试结果](records/2026-10-24-platform-builds.md#2026-10-24-windows-arm64-离线构建与合成测试结果)
- <a id="输入与执行边界"></a>[输入与执行边界](records/2026-10-24-platform-builds.md#输入与执行边界)
- <a id="实际结果与修复复验"></a>[实际结果与修复复验](records/2026-10-24-platform-builds.md#实际结果与修复复验)
- <a id="证据与收尾"></a>[证据与收尾](records/2026-10-24-platform-builds.md#证据与收尾)
- <a id="windows--linux-真实-provider-与-gui-准备"></a>[Windows / Linux 真实 provider 与 GUI 准备](records/2026-10-24-platform-builds.md#windows--linux-真实-provider-与-gui-准备)

### 10 月 6 日至 28 日 · macOS 恢复、凭据与关闭

- <a id="2026-10-09-keychain-与多实例准备"></a>[2026-10-09 Keychain 与多实例准备](records/2026-10-28-macos-vault.md#2026-10-09-keychain-与多实例准备)
- <a id="2026-10-09-可区分实例与拒绝构造准备"></a>[2026-10-09 可区分实例与拒绝构造准备](records/2026-10-28-macos-vault.md#2026-10-09-可区分实例与拒绝构造准备)
- <a id="2026-10-09-可区分实例的原生结果与许可偏差"></a>[2026-10-09 可区分实例的原生结果与许可偏差](records/2026-10-28-macos-vault.md#2026-10-09-可区分实例的原生结果与许可偏差)
- <a id="2026-10-09-新增许可撤销与拒绝重验"></a>[2026-10-09 新增许可撤销与拒绝重验](records/2026-10-28-macos-vault.md#2026-10-09-新增许可撤销与拒绝重验)
- <a id="2026-10-24-当前构建的关闭验收准备"></a>[2026-10-24 当前构建的关闭验收准备](records/2026-10-28-macos-vault.md#2026-10-24-当前构建的关闭验收准备)
- <a id="2026-10-24-授权执行结果"></a>[2026-10-24 授权执行结果](records/2026-10-28-macos-vault.md#2026-10-24-授权执行结果)
- <a id="2026-10-13-剩余宿主窗口核对与有限检查点"></a>[2026-10-13 剩余宿主窗口核对与有限检查点](records/2026-10-28-macos-vault.md#2026-10-13-剩余宿主窗口核对与有限检查点)
- <a id="2026-10-13-首轮原生结果与新增交互缺口"></a>[2026-10-13 首轮原生结果与新增交互缺口](records/2026-10-28-macos-vault.md#2026-10-13-首轮原生结果与新增交互缺口)
- <a id="2026-10-13-只读动作会话的后续验收边界"></a>[2026-10-13 只读动作会话的后续验收边界](records/2026-10-28-macos-vault.md#2026-10-13-只读动作会话的后续验收边界)
- <a id="2026-10-13-新构建的局部原生结果"></a>[2026-10-13 新构建的局部原生结果](records/2026-10-28-macos-vault.md#2026-10-13-新构建的局部原生结果)
- <a id="2026-10-13-单动作逐提示观测提案"></a>[2026-10-13 单动作逐提示观测提案](records/2026-10-28-macos-vault.md#2026-10-13-单动作逐提示观测提案)
- <a id="2026-10-13-单动作逐提示观测结果"></a>[2026-10-13 单动作逐提示观测结果](records/2026-10-28-macos-vault.md#2026-10-13-单动作逐提示观测结果)
- <a id="2026-10-13-secitem-secret-候选的验证边界"></a>[2026-10-13 SecItem secret 候选的验证边界](records/2026-10-28-macos-vault.md#2026-10-13-secitem-secret-候选的验证边界)
- <a id="2026-10-13-secitem-secret-单动作实测结果"></a>[2026-10-13 SecItem secret 单动作实测结果](records/2026-10-28-macos-vault.md#2026-10-13-secitem-secret-单动作实测结果)
- <a id="2026-10-18-受限观测补丁与原生停止线"></a>[2026-10-18 受限观测补丁与原生停止线](records/2026-10-28-macos-vault.md#2026-10-18-受限观测补丁与原生停止线)
- <a id="2026-10-28-有资料视图撤回的有限验收准备"></a>[2026-10-28 有资料视图撤回的有限验收准备](records/2026-10-28-macos-vault.md#2026-10-28-有资料视图撤回的有限验收准备)
- <a id="选择的单一失败窗口"></a>[选择的单一失败窗口](records/2026-10-28-macos-vault.md#选择的单一失败窗口)
- <a id="目标与影响"></a>[目标与影响](records/2026-10-28-macos-vault.md#目标与影响)
- <a id="执行与通过条件"></a>[执行与通过条件](records/2026-10-28-macos-vault.md#执行与通过条件)
- <a id="本批准备结果"></a>[本批准备结果](records/2026-10-28-macos-vault.md#本批准备结果)
- <a id="2026-10-28-macos-有资料-refresh-原生结果"></a>[2026-10-28 macOS 有资料 Refresh 原生结果](records/2026-10-28-macos-vault.md#2026-10-28-macos-有资料-refresh-原生结果)
