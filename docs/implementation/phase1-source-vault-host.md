---
maintenance: living
---

# P1-S05 桌面加密宿主接入

接线时状态：`P1-S05 encrypted desktop integration — native acceptance pending`（2026-10-01）。

恢复前置改动为 `b982cec`，worker、controller、显式加密及维护入口和诊断抑制为 `6a413f8`。正常启动沿用 v6，已迁移库由用户显式打开。真实 Keychain 和其他平台结果按[三平台技术矩阵](../evaluation/source-vault-matrix.md#s05)核对。

[双入口中文格式](phase1-chinese-recall.md)、[有资料刷新遇拒](../evaluation/phase1-encrypted-refresh-native.md#bundled-a-refresh-denied)与[待处理采集关闭](#macos-pending-capture-close)各有独立证据。以下日期记录中的缺口只对应当时构建。

## 实现与操作边界

所有存储、全库认证、迁移和 provider 操作均在一个串行 worker 内执行。UI 只发送显式动作并接收只读快照；系统文件选择器仍在主线程，选择结果作为一次性请求进入 worker，消费后不存入 host profile 或诊断。worker busy 时不接受第二条操作，退出时发送停止信号并 join；线程失败显示 `WorkerStopped`，不能伪造成功或空目录。

`LibraryController` 使用共用的目录、版本和选择逻辑，内部区分旧 `LocalLibrary` 与显式 `EncryptedLibrary`。桌面提供如下动作，初始化和迁移前销毁旧 controller / SQLite 连接；普通打开失败不自动执行准备、迁移、重建或明文 fallback。

| 动作 | 真实行为 |
| --- | --- |
| Open legacy plaintext | 默认旧 v6 入口；遇 v7 至 v12 仍拒绝 |
| Open encrypted objects | 只加载既有 key，在一次只读会话内认证打开、目录 / 版本及恢复状态，首尾复验后交付快照 |
| Prepare key | 确认后调用既有初始化协调器；可能创建系统凭据，已有 checkpoint 缺 key 时不重新生成 |
| Migrate / resume bodies | 确认后使用既有 key 执行 v7 / v8 正文迁移或精确恢复；之后须显式打开 |
| Verify / Rebuild recall | 分别只核对或显式重建派生行；加密打开失败时仍使用同一目录 / profile，拒绝修复损坏 canonical 或自动推进 pending |
| View original | 加密库读取选中版本时，若凭据被拒或操作取消，关闭资料视图并显示错误。合成回归核对了后续两帧，凭据只加载一次，未见自动重试。[原文读取回归](../evaluation/phase1-encrypted-refresh-native.md#preparation-offline-review) |
| Refresh | 加密库工具栏点击当帧撤下旧目录、摘录和原文，再等待目录、版本与恢复状态通过首尾认证。命令派发时 worker 已断开也保持关闭并显示 `WorkerStopped`。[点击帧回归](../evaluation/records/2026-11-29-library-acceptance.md#desktop-credential-loads) · [macOS 单次刷新被拒后的可见结果](../evaluation/phase1-encrypted-refresh-native.md#bundled-a-refresh-denied) |
| Enable Chinese phrase search / Use legacy search | 健康库确认后验真并原子重建派生格式。旧客户端拒绝新版检索格式，降级检索后还须支持库内回执表格式才能重开。busy、pending 或无有效视图时禁用 |
| Upgrade deletion receipts… | 用户确认后升级已有库的回执表，保留历史回执、删除请求与执行记录。加密库使用既有凭据。升级后的明文 v6 和加密 v11 均已验证[旧客户端启动时拒绝](../evaluation/phase1-encrypted-receipt-upgrade-native.md#legacy-desktop-reopen) |

界面明确显示 FTS 仍保留完整可读正文。初始化、迁移、检索格式切换及放弃的确认窗口冻结其它操作，避免用户确认期间当前选择或 inspected target 被 UI 动作替换。各 coordinator 仍在实际执行时复验状态，抵抗其它进程在确认期间改变目录。

## 原请求和恢复

worker 在执行 capture 前持有完整 canonical `SourceCapture`。写入失败保留同一快照和 provenance，阻止新写入、切换库和重新准备；“Retry original request”不重新读外部文件，也不生成新 ID。提交成功立即释放快照，之后目录 / 选择刷新失败单独显示，保留“已提交”的真实结果并引导 Refresh，不提供重复 capture 的错误暗示。一般读取错误隐藏旧 UI 数据，显式 Refresh / reopen 成功后再恢复显示。

原 capture 仅在内存持有，不新增明文磁盘 journal，不承诺在崩溃后保留快照或清零全部进程内副本。关闭时若仍有原请求，提示快照损失与后续限制；busy 时取消关闭请求，等待真实执行结果；2026-10-13 起，关闭帧开始仍 busy 时，即使本帧收到结果也取消这次关闭，保留结果供查看，用户须再次请求关闭。同一帧多次布局保持取消决定，接受关闭后不再派发同帧动作。进程被强制结束不具备该交互保证。重启后已提交 capture 通过目录恢复；未提交 capture 若快照丢失，不允许从 fingerprint 或外部文件伪造精确重试。认证 inspect 只保留不透明 target，明确确认后才调用精确放弃；没有自动清理。未知文件、已提交来源和其它库 target 不在其授权范围。

backend 执行删除失败时保留收到的原 `DeleteRequest`。`unfinished_delete_requests` 在认证 reader 内发现同 namespace 尚无 Completed 最新 evidence 的原授权，包括执行已结束但 evidence 尚未落盘的窗口。它先复验最新 evidence 的身份、时间、计划和真实持久化组件结果，再排除 Completed；不只过滤 status 字段。重启恢复按钮绑定原 request ID 和完整请求，明确继续时不重新规划当前选择的闭包。完成、失败或部分状态按真实 evidence 展示；外部原件、导出、备份和其它设备不属于本地回执。

用户点击 `Continue persisted deletion` 后，`ResumeDelete` 将选定的原请求交给 backend。若在取得回执前失败，worker 撤回资料视图、旧待办和可放弃目标，将恢复状态标为未知。已经交给 backend 的请求仍可由用户显式重试。即使此时没有回执，该次执行和组件结果也可能已经落盘。

导入文件、更新文件、新建或更正手输资料成功后，controller 读取目录首页，再按回执的 lineage 读取当前版本。目标位于页外也直接选中。四种加密写入在合成回归中各省去一次凭据加载。[写后目录与版本读取](../evaluation/records/2026-11-29-library-acceptance.md#desktop-credential-loads)

重试原请求（`RetryOriginal`）、继续删除（`ResumeDelete`）和确认放弃（`Abandon`）成功后，worker 先使旧恢复目标失效，再刷新目录。只有目录刷新成功才检查恢复状态。回执已为 `Completed` 而刷新失败时，界面保留回执并单独报告刷新错误，用户可显式 `Refresh` 查看资料和待办。B 单已用既有系统凭据验证继续一次后生成唯一 v2、重开后无待办。[提交后遇拒的回归](../evaluation/phase1-encrypted-deletion-recovery-native.md#native-resume-after-fix)、[B 单原生结果](../evaluation/phase1-encrypted-deletion-recovery-native.md#native-window-result)

若请求在 durable mutation 之前因永久冲突失败，worker 仍保留它以免误判提交边界；用户可以保留窗口进行诊断，或确认关闭以丢弃内存副本。只有实际存在并认证通过的 uncommitted capture 才出现精确放弃入口，不能凭 UI 错误状态合成删除授权。

## 有界诊断与日志策略

`DesktopError` 只保留 application operation / code / reason、Source Vault code 以及数据库枚举和数值错误码。key missing、locked、denied、cancelled、authentication 与 database 原因可区分，不保存路径、slot identity、正文、密钥或上游错误链。

创建生产 worker 前安装 process-wide 无输出 `log::Log`，设置等级 Off；即使上游提高等级，这个 logger 仍没有 sink。已有 logger 导致安装失败时不创建 worker、不访问 provider。panic hook 丢弃任意 payload，worker 通过 channel 断开报告线程失败。该策略牺牲进程原始 panic 诊断以保护可能携带私密内容的 payload；logger 本身不新增文件、网络或 telemetry 输出。2026-10-18 的显式受限验收 trace 是独立入口，详见下述补丁记录。

检查器对 `logging.rs` 的完整已审阅内容保存 SHA-256，变更必须重新审阅；只放行该精确文件，其余第一方源文件继续禁止 log / tracing / print sink。检查器回归覆盖精确实现通过、该文件追加输出被拒绝，以及其它文件的输出仍被拒绝。隔离子进程测试验证 logger、等级被上游提高与带合成敏感标记的 panic 都不输出该标记；另在已有 logger 的隔离进程证明安装失败会阻止 worker 创建。此证据不覆盖原生库 stderr、系统崩溃报告或真实 Keychain 的诊断行为，仍需原生验收。

[SF18 合成 worker 复验](../evaluation/records/2026-12-24-untrusted-markdown.md#worker)把这项策略用于一次完整的导入、重开、读取遇拒、恢复和删除。父进程检查具名子用例确实通过、标准错误为空、标准输出只含测试框架信息。`GetSource` 遇合成凭据拒绝时的错误全文、删除回执与独立重开读回也已核对。此处没有启动真实窗口或独立验收 trace。

## 已批准的依赖连线

| 位置 | 声明 | 用途与影响 |
| --- | --- | --- |
| desktop runtime | `radishmemory-source-vault.workspace = true`，workspace `=0.1.0` | 直接引用已经可达的 sealed provider 和有界错误，不新增第三方 package |
| desktop runtime / workspace | `log = "=0.4.34"` | 沿用已锁定 MIT / Apache-2.0 版本，安装无输出策略 |
| desktop dev-dependency | Source Vault `acceptance-test-support` | 以固定合成 key 驱动相同 worker / controller 流程；默认生产构建不启用 |

离线 Cargo 解析仅增加 desktop 的两条 lockfile 边；全部 453 个 package 的 name / version / source / checksum 集合与改动前逐项一致。依赖基线、manifest 精确检查与 notices lockfile 摘要同步更新。没有下载或升级第三方包，没有访问真实系统密钥库，也没有新增持久 schema、依赖宿主 journal 或第二套删除算法。

## 验收证据

前置 application 批次通过完整检查：245 个仓库文件、25 个 Rust test suites 共 334 项通过、10 个 ignored helper 由父测试调用，42 项 Python 检查器回归、M0 fixture（12 场景 / 86 操作 / 12 gate）及 compile-fail doctest 通过。本批 desktop 已通过 targeted fmt、locked all-targets / all-features Clippy 与 26 项测试（11 项新增）；另一个 ignored 日志子测试由父测试在隔离进程执行。

新增覆盖：显式准备与缺 key 不重建；publish / commit 后原 bytes / provenance 重试；阻止新请求替换；提交成功但目录刷新失败不保留 retry；原请求重试成功后恢复检查失败单独回报；重启丢失 capture 后只观察并明确放弃；删除 intent / execution / evidence commit 前后四个恢复窗口；provider 失败诊断及旧视图隐藏；真实 worker 线程执行、串行 busy 拒绝、停止和 join；failed-open 后维护位置保留；加密更新、搜索和历史版本导出；隔离日志 / panic 抑制。

最终 `CARGO_NET_OFFLINE=true ./scripts/check-repo.sh` 在沙箱外完整通过：249 个仓库文件、notices、fmt、locked all-targets / all-features Clippy，25 个 Rust test suites 共 345 项通过；11 个 ignored helper 由父测试调用。43 项 Python 检查器回归、M0 fixture（12 场景 / 86 操作 / 12 gate）、1 个 compile-fail doctest、默认 desktop 构建和 `git diff --check` 通过。默认 normal / build / features 依赖图未启用 `acceptance-test-support`。首次完整检查仅在既有 P1-F17 临时端口处受沙箱拒绝，获准重跑；最终代码与已审阅日志源码摘要已复验。所有测试使用合成资料、固定测试 key 或随机合成 ID，清理自身隔离目录、子进程和临时端口；无长期测试服务。日志留在仓库外任务临时目录，不包含真实个人资料。

## 未完成范围

10 月 1 日尚无原生验收，当时的回执加载器只检查摘要格式。现行 [v2 回执](phase1-source-vault-deletion.md#deletion-evidence-v2-implementation)复算完整规范投影，历史 v1 只校验旧投影。摘要不证明整库可以抵御恶意一致改写。

系统提示、账户、错误和操作阶段逐项取证。原生验收前核对隔离目录、合成身份、精确 slot、命令、时长、影响与保留方式，并取得当次授权。不得把删除 key 当作普通回滚。

默认启动仍是 SQLite v6 inline plaintext body；显式原始对象加密不等于整个资料库静态加密，FTS 保留完整正文，旧 SQLite 页、快照和备份也未证明物理清除。中文检索、目录第 201 条、性能和默认 v6 的 failed-open 修复等质量缺口不在本批闭环范围，不授权真实个人资料使用。

2026-10-01 记录的原生隔离入口缺口已由 2026-10-06 的准备切片接线：原生启动严格解析独立根与两个合成身份参数，worker 每条命令复验既有 profile，不自动补建或切回默认库。正常无参数启动仍保持旧入口。具体参数、失败关闭边界、精确 slot 授权材料与待执行场景见[原生验收计划](../evaluation/phase1-source-vault-native-acceptance.md)。不替换 HOME 或全局配置，不新增依赖、持久 schema 或密钥映射。准备切片结束时真实 Keychain / GUI 尚未执行；后续结果见下文最小真实闭环。


## 早期原生验收与诊断

历史结果按日期和操作定位，保留构建身份与权限偏差。

- <a id="2026-10-06-隔离入口准备证据"></a>[2026-10-06 隔离入口准备证据](2026-10-13-encrypted-host.md#2026-10-06-隔离入口准备证据)
- <a id="2026-10-06-macos-最小真实闭环"></a>[2026-10-06 macOS 最小真实闭环](2026-10-13-encrypted-host.md#2026-10-06-macos-最小真实闭环)
- <a id="原生复验收尾与异常"></a>[原生复验收尾与异常](2026-10-13-encrypted-host.md#原生复验收尾与异常)
- <a id="2026-10-06-受损库重启与恢复扩展"></a>[2026-10-06 受损库重启与恢复扩展](2026-10-13-encrypted-host.md#2026-10-06-受损库重启与恢复扩展)
- <a id="2026-10-09-原请求恢复的文件系统故障预演"></a>[2026-10-09 原请求恢复的文件系统故障预演](2026-10-13-encrypted-host.md#2026-10-09-原请求恢复的文件系统故障预演)
- <a id="2026-10-09-原请求恢复的-macos-原生验收"></a>[2026-10-09 原请求恢复的 macOS 原生验收](2026-10-13-encrypted-host.md#2026-10-09-原请求恢复的-macos-原生验收)
- <a id="2026-10-09-keychain-与多实例准备"></a>[2026-10-09 Keychain 与多实例准备](2026-10-13-encrypted-host.md#2026-10-09-keychain-与多实例准备)
- <a id="2026-10-09-原生锁竞争与-keychain-只读核对"></a>[2026-10-09 原生锁竞争与 Keychain 只读核对](2026-10-13-encrypted-host.md#2026-10-09-原生锁竞争与-keychain-只读核对)
- <a id="2026-10-09-实例身份与系统拒绝方案准备"></a>[2026-10-09 实例身份与系统拒绝方案准备](2026-10-13-encrypted-host.md#2026-10-09-实例身份与系统拒绝方案准备)
- <a id="2026-10-09-双实例原生验收与-prompt-许可变化"></a>[2026-10-09 双实例原生验收与 Prompt 许可变化](2026-10-13-encrypted-host.md#2026-10-09-双实例原生验收与-prompt-许可变化)
- <a id="2026-10-09-prompt-许可精确撤销与拒绝重验"></a>[2026-10-09 Prompt 许可精确撤销与拒绝重验](2026-10-13-encrypted-host.md#2026-10-09-prompt-许可精确撤销与拒绝重验)
- <a id="2026-10-13-busy-关闭竞争修复与剩余窗口核对"></a>[2026-10-13 busy 关闭竞争修复与剩余窗口核对](2026-10-13-encrypted-host.md#2026-10-13-busy-关闭竞争修复与剩余窗口核对)
- <a id="2026-10-13-原生首轮的重复密钥提示与收尾"></a>[2026-10-13 原生首轮的重复密钥提示与收尾](2026-10-13-encrypted-host.md#2026-10-13-原生首轮的重复密钥提示与收尾)
- <a id="2026-10-13-只读动作认证会话实现与合成验证"></a>[2026-10-13 只读动作认证会话实现与合成验证](2026-10-13-encrypted-host.md#2026-10-13-只读动作认证会话实现与合成验证)
- <a id="2026-10-13-新构建原生入口取消与提示预算停止"></a>[2026-10-13 新构建原生入口取消与提示预算停止](2026-10-13-encrypted-host.md#2026-10-13-新构建原生入口取消与提示预算停止)
- <a id="2026-10-13-单次空库打开的八提示逐次定位"></a>[2026-10-13 单次空库打开的八提示逐次定位](2026-10-13-encrypted-host.md#2026-10-13-单次空库打开的八提示逐次定位)
- <a id="2026-10-13-secitem-secret-新构建逐提示观测"></a>[2026-10-13 SecItem secret 新构建逐提示观测](2026-10-13-encrypted-host.md#2026-10-13-secitem-secret-新构建逐提示观测)

## 2026-10-18 单动作受限观测入口

完整三项隔离验收参数之外，仅 macOS 可显式提供 `--acceptance-key-read-trace` 和一个库外的新绝对路径；解析验证现有 profile / 数据库、私有父目录及路径隔离，不创建 trace。诊断模式的自动 OpenPlain 只显示固定就绪提示、不触发业务读写；仅一次 OpenEncrypted 可进入观测作用域，成功或失败后都拒绝其它业务动作和重试。正常关闭仍经过既有 worker join 生命周期。

Action end 写出前不发布快照，观测错误撤回目录、正文及恢复选择；没有原请求或第二次读取可供重试。普通默认入口与原三参数验收不受单动作限制，`logging.rs` 保持原摘要。真实文件故障的 worker 回归用严格 `cfg(test)` 私有钩子破坏自己的合成 trace，生产构建没有该钩子，也没有 provider override。具体允许文件、失败关闭策略与独立验证见[受限补丁记录](../evaluation/phase1-keychain-prompt-diagnostic-plan.md#受限观测补丁实现与独立审阅)；补丁实现阶段未执行 GUI / 真实 Keychain，不能把该阶段合成结果作为提示或原生关闭验收证据。

后续独立授权的 [D01](../evaluation/phase1-keychain-prompt-diagnostic-plan.md#2026-10-18-d01-单次原生结果与交接缺口)取得完整 4 / 12 / 25 预算，但八提示缺少逐提示交接；[D02](../evaluation/phase1-keychain-prompt-diagnostic-plan.md#2026-10-18-d02-首对同区间与拒绝收尾)仅观察入口第一读，确认同一 SecretSearch 区间的两次提示，第二提示拒绝后真实 KeyStoreCancelled，GUI 正常退出、空库保持。两批均未覆盖末轮取消、有资料 Refresh 或 busy / pending 关闭。随后 M01 在独立 CLI 进行，未修改宿主；副本范围冻结不构成原 app 授权证据。当天提交回顾与后续窗口见[日终记录](../status/2026-10-18-source-vault.md)。

## 2026-10-24 空库锁等待下的原生关闭验收

准备文档已按项目所有者要求提交为 `b13c3b6`，随后按本次精确授权执行 N 批。运行的是 `5365e27` 默认 desktop 构建的独立冻结包装，提交仅涉及文档，161 份源码与构建输入保持；全量 169 份冻结输入在前后核对一致。固定目标为历史 v11 空合成库，沿用唯一既有 profile，不进行系统密钥查询或允许提示。首次进程核对受沙箱 `ps` 限制，按权限流程只读复核通过后才启动 GUI；未跳过占用检查。

| 场景 | 实际执行与结果 | 证据边界 |
| --- | --- | --- |
| N00 空闲关闭 | 第一次 GUI 自动旧入口打开拒绝，显示 StorageFailure 与资料库不可用；不点击业务按钮，正常关闭，原进程退出 0 | 关闭后空库只读状态保持，不以窗口消失替代进程退出 |
| N01 busy 关闭 | 第二次 GUI 就绪后，第一轮持锁在点击打开前遇到 UI 工具进程检查调用不可用；未触发业务动作，主动释放并核对 helper 退出 0、基线保持，记未覆盖。第二轮实际点击一次 OpenEncrypted，观察 Working、busy 指示与业务按钮禁用；请求一次关闭后窗口保留，明确提示等待真实结果。随后显示 `database=Migration / None / SQLite Some(5)`，窗口未自动退出、无资料视图或已验证恢复目标 | 第一轮不计通过。第二轮为自然可见 busy，未注入精确同帧事件；存在 Inspect recovery 入口不代表已交付恢复授权，未点击该入口 |
| N02 结果后关闭 | 锁错误交付后主动释放第二轮锁；helper 约 19.7 秒完成 rollback / close，退出 0。再请求窗口关闭，第二个 GUI 正常退出 0 | 第三轮未使用；没有在释放后执行 Open / Refresh / Verify 来扩大访问范围 |

两轮锁均因显式 release 结束，未等到 deadline、未强杀；两个 GUI 及两个 helper 均有真实退出 0 / 回收记录，最终只读进程检查确认已不存在，指定数据库无打开句柄。GUI stdout / stderr 和 helper stderr 均为空。前后数据库 / profile 摘要、文件身份 / 权限、v11、五项零活动表 / pending / deleting、空 objects / staging 与根目录清单保持。没有资料写入、导入、删除、迁移、权限 / ACL 修改、重签、安装、VM 或远程动作。

保存五份窗口截图、六份 AX 状态、锁 ready / release / released、进程回执、前后状态及摘要索引，全部留本机忽略目录。未出现系统密钥提示，未执行任何允许动作或额外 Keychain 探针；本批未启用系统调用观测，不仅凭“无提示”推断全部 OS 调用计数。M01 v2 保持暂缓，新 native 输出未创建，旧冻结件和唯一 key 保留。

本批关闭自然 busy / 锁错误交付 / 正常退出的有限缺口，不宣称精确同帧竞争、末轮 key 取消、有资料旧视图撤回、pending 原请求 Cancel / Confirm、其它系统错误或 Windows / Linux 原生通过。P1-S05 及 PDF / 图片停止线保持；剩余范围按[当前状态](../status/current.md#后续事项)推进。

原生记录更新后的完整 `CARGO_NET_OFFLINE=true ./scripts/check-repo.sh` 退出 0：271 文件仓库基线、fmt、locked Clippy 与 25 suites 共 398 项 Rust tests 通过，11 个 ignored 子进程 helper 由父测试调用。准备阶段的默认 desktop 构建与 17 项持锁 helper 合成回归已通过，原生执行未改代码，不重复构建或扩充测试。补记后再次完成仓库文本 / 链接检查和 `git diff --check`；未运行其它平台、额外 Keychain 诊断或远程检查，未 push。

## 2026-11-02 中文格式切换的局部原生补充

`3cde127` 收录[独立旧格式库与三轮原生结果](../evaluation/phase1-recall-native-acceptance.md#2026-11-02-macos-原生局部结果)：同一默认构建在明文 / 加密模式完成升级、降级 Cancel / Confirm、真实中文找回、关闭重开、四份精确导出和 Verify；三个可见窗口串行退出 0，合成资料与专用测试 slot 保留。首次失败启动计入预算，追加一次经当前任务明确授权后才执行 N03；没有修改 worker、key 认证会话或错误恢复语义。

默认明文打开 v8 的真实界面仍为通用 `StorageFailure` / 资料不可用，显式 OpenEncrypted 后成功；不能将失败关闭当作模式引导体验已修复。没有可见系统提示不证明无系统调用或取消通过；760×520 原生内容尺寸、Windows / Linux 新切换 UI、首尾 key 取消和其它失败窗口仍待验，完整 P1-S05 保持开放。

后续的[11 月 15 日启动分流](../evaluation/records/2026-11-29-library-acceptance.md#desktop-startup-native)已区分正文维护与已迁移库的显式打开，并在独立批次实测[双入口 760×520 内容区](../evaluation/records/2026-11-29-library-acceptance.md#macos-catalog-and-min-viewport)。有资料时的真实凭据失败和待处理原请求关闭继续按[当前后续事项](../status/current.md#后续事项)验收。

<a id="populated-open-observation"></a>

## 2026-11-29 有资料库的单次打开观察

从 [A 单封存件](../evaluation/phase1-encrypted-receipt-upgrade-native.md)独立复制一份含 1 个活动来源、1 个密文对象的 v11 合成库。原 A 清单的 19 项通过校验。新包为 `.tmp/2026-11-29-populated-open-ox3o8jbo/`，源码 `1a8f52c`，默认桌面构建 SHA-256 为 `7653095d16666ad19a8ac7fcb1c3a40c7ac93db7645ff544d8f3840e6ecce611`，新清单 SHA-256 为 `d3c827c135962ffcfd79e2d8f9ce21c5080690e211029b38ec1f23eb3c062e65`。

所有者授权在现有单次观测入口打开该副本，若遇系统提示由其拒绝。按目标 PID 截取的初始画面显示观测已就绪。定向输入后按钮获得焦点，所有者随后报告直接打开且未见提示。收尾前同一窗口仍显示 `Open local library`，预定的 `evidence/open.jsonl` 未生成。本轮未取得打开动作开始、成功或拒绝的证据。窗口正常退出 0，副本句柄归零。关闭后的数据库、profile、密文与封存件逐字节一致，staging 为空，SQLite 完整性与外键复验通过。

无窗口回归在有资料的合成库上串起生产按钮、worker 与单次观测文件。按下尚未释放时没有命令、凭据加载或观测文件。释放后，打开成功、入口取消、数据库被另一 reader 持锁三种情况均只有一对 `Action` 开始和结束记录。成功路径显示原来源，后两种分别显示 `KeyStoreCancelled` 和 SQLite 错误码 5，资料视图保持关闭。三个打开动作分别加载合成凭据 2、1、0 次。

另从 A 单封存件复制数据库做锁对照。空的 `BEGIN EXCLUSIVE` 事务使第二个只读连接返回 SQLite 错误码 5；回滚后能读到原活动来源，完整性检查通过，数据库与封存件逐字节一致。结果见新包的 `evidence/sqlite-control.json`。

据此选择在独立副本持锁时验证原生输入。对照判据为同一打开动作留下 `Action` 记录、界面报告锁错误，且观测未进入凭据读取阶段。实际结果见[原生持锁对照](#populated-open-lock-control)。

<a id="populated-open-lock-control"></a>

## 2026-11-29 macOS 原生打开按钮的持锁对照

在 `0c2f9f9` 上，从 A 单封存件另建 `.tmp/2026-11-29-populated-lock-9cozpptv/data/`。本轮桌面程序、数据库、profile 及唯一活动密文的初始 SHA-256 与上节清单一致。一次打开前的锁探针因宿主 Python 未提供数字错误码而退出，空事务随连接关闭。换用已有的 Python 3.14 后，独立只读连接实际返回 `SQLITE_BUSY`（5），发送打开动作前再次核对为 5。

启动引导显示单次观测已就绪。聚焦目标窗口并读取其辅助功能树后，能按名称定位唯一启用的 `Open encrypted objects` 按钮。持锁期间向此按钮发送一次 `AXPress`。约 5.23 秒后，界面显示 `Local library unavailable` 和 `database=Migration / None / SQLite Some(5)`，恢复状态未核验，活动来源未显示。

观测文件 `evidence/locked-open.jsonl` 记录了同一个 `Action` 的开始和结束，结束结果为 `business_failed`，共两条事件。其间没有 `Entry`、`Release` 或系统凭据查询事件。按钮派发、界面结果和观测记录共同确认了输入到达 worker。这次打开在数据库锁检查处返回，真实凭据拒绝及刷新时的正文撤回仍待原生取证。

动作结束后，收尾工具观察到前台系统授权窗口并暂停。所有者确认该窗口属于其他程序并自行处理。验收窗口随后正常退出，持锁进程回滚空事务并退出，两者退出码均为 0，副本句柄归零。关闭后复验数据库、profile 和唯一密文与封存件逐字节一致，staging 为空。SQLite 完整性与外键检查通过，活动来源与 `mockcontrol` 的存储层命中均为 1。动作记录、目标窗口画面和磁盘复验保存在新包的 `evidence/`。

<a id="populated-open-unlocked"></a>

## 2026-11-29 macOS 有资料库的无锁打开结果

从 A 单封存件另建独立副本 `.tmp/2026-11-29-populated-unlocked-m4z1mfe3/data/`。数据库、profile 和密文的起始摘要与[持锁对照](#populated-open-lock-control)一致。沿用持锁对照的同一可执行文件和 A 单的既有测试项，确认副本可读且无占用后，向启动页唯一启用的 `Open encrypted objects` 按钮发送一次 `AXPress`。

入口第一次 `SecretSearch` 等待期间观察到系统提示，所有者报告选择了「允许」。`evidence/unlocked-open.jsonl` 中只有一个打开动作，128 条事件首尾配对，入口与交付前各两次 `SecretSearch` 均返回 `ok`。这里计数的是应用调用，系统提示次数没有单独计量。窗口随后显示加密对象已打开、全文索引仍含明文，并列出活动来源 `EncryptedControl.md`。

直接关闭窗口后进程退出码为 0，副本句柄归零。数据库、profile 和唯一密文与封存件逐字节一致，staging 为空，SQLite 完整性与外键检查通过。活动来源、密文对象和存储层 `mockcontrol` 命中均为 1。按钮派发、窗口结果和退出后复验分别保存在同包的 `evidence/dispatch.json`、`evidence/open-result-ax.json` 和 `evidence/final-storage.json`。

本轮到打开成功即结束。真实凭据拒绝后的资料视图，以及已展示正文在刷新遇拒时的撤回，仍按[质量清单](../evaluation/records/2026-11-29-library-acceptance.md#desktop-credential-loads)分别待验。

<a id="macos-pending-capture-close"></a>

## 2026-12-03 macOS 待处理采集的关闭与独立重开

**单个文件系统发布失败留下待处理采集时，取消关闭、确认关闭与独立重开已通过。** 经所有者当次授权，从[已验证独立回源的合成 v8 库](../evaluation/phase1-encrypted-refresh-native.md#fresh-slot-reopen-result)复制独立副本。该库含一个 66 字节的 `Fresh slot preparation` v1 及其密文，staging 为空。沿用已冻结的常规桌面构建 `a738eb5`、可执行文件原路径与既有合成条目。执行前复验签名、程序及库文件摘要和副本目录身份。两个窗口串行运行，桌面控制工具未能绑定该进程，画面和动作结果由所有者逐步确认。

| 步骤 | 实际结果 |
| --- | --- |
| W1 保存失败 | 显式打开后新建一条合成文本笔记。仅将副本对象目录从 `0700` 暂时设为 `0500`，staging 仍可写。一次保存返回 `ImportNewSource` 的 `vault=Io`。界面提示 worker 持有原文快照，并显示 `Retry original request`。 |
| W1 取消关闭 | 首次关窗提示将丢失内存中的原请求。选择 `Cancel` 后，原窗口和重试入口仍在。此时只有一份暂存密文，既有 v1 密文摘要与起始清单一致。 |
| W1 确认关闭 | 再次关窗并选择 `Confirm`，进程退出码为 0。恢复同一对象目录的原 `0700` 后，SQLite v9 中只有既有活动 v1 和一个 `prepared` 采集。暂存密文与取消关闭后的摘要相同，profile 和既有密文也保持。 |
| W2 独立重开 | 显式打开后只列出既有 v1，`View original` 回读 `v1 · bytes 0..66 of 66`。界面提示有未完成采集，提供 `Abandon inspected capture…`，已无原快照和重试入口。保留待办并正常关窗，退出码为 0。 |

两次关窗后均确认句柄归零。W2 结束后的数据库、profile、原密文和暂存密文摘要均与 W1 确认关闭后的记录一致。唯一 `prepared` 记录仍与暂存对象匹配，SQLite 完整性及外键检查通过，行内正文为零。对象目录的设备号、inode、所有者、恢复后的 mode 及 ACL 均与起始记录一致。冻结程序和原封存库也通过原摘要清单复验。隔离副本与逐步观察、退出回执及只读证据留本机。

本批覆盖专用合成副本的发布权限故障及正常关窗。待处理采集按操作单保留，重试与放弃沿用各自既有证据。真实钥匙串拒绝后的刷新、精确同帧关闭竞争和完整 P1-S05 继续按各自范围验收。准备阶段的六项关闭回归和四项文件系统故障回归通过。
