---
maintenance: frozen
---

# 2026 年 11 月 15 日至 29 日 · 启动、窗口、凭据与回执

由 [本地资料库质量](../phase1-local-library-quality.md) 分出。下文的构建、命令、操作授权、待验项和后续安排仅适用于所述批次。

## 有限批次记录

<a id="desktop-startup-guide"></a>

### 2026-11-15 启动引导合成验证

- 启动按 SQLite 格式、迁移历史、key profile 绑定和正文迁移 checkpoint 分流。v6 沿现有明文路径打开或进入派生修复。v7 或仍在迁移的 v8 提供显式维护指引。已完成迁移的 v8–v12 提供显式加密打开，沿现有读取路径认证原件。
- macOS ARM64 的合成 worker 用已有导入与迁移路径构造 v6、v7、中断 v8 和完成 v8，复核启动及再次检查前后的 SQLite 字节相同，Provider 构造、密钥读取与创建计数无增量。合成认证取消后视图为空，显式重试成功并精确导出。未知版本、损坏或配置已存在但数据库缺失时保持关闭。生产首次空目录仍初始化 v6，预置 profile 的空验收根由操作者显式选择创建。
- SQLite 回归覆盖 v7–v12 的格式与 checkpoint，拒绝不匹配的设备绑定、后期格式的未完成 checkpoint 和缺失 checkpoint。已有 v5 不自动升级。760×520 无窗口桌面回归确认只有迁移完成状态可发出显式加密打开命令。上述测试使用合成资料、合成密钥 Provider 和无窗口 UI。

<a id="desktop-startup-native"></a>

### 2026-11-15 macOS 启动引导限定原生验收

所有者确认操作单后，在 macOS 27.0.1 ARM64 串行启动六个 `Synthetic acceptance` 窗口。使用本地 `dev` 基线 `452d840` 加启动引导变更的默认 locked debug 构建。验收包装的可执行文件和构建产物逐字节相同，SHA-256 为 `c2acf29c6fae38e91fc944cc53b4286b6977f976720b2843f721bc93a1cd79db`，Mach-O UUID 为 `2A11BB16-F0FF-3312-BC04-5C89665024A8`。窗口、LLDB 输出和运行证据留在本机隔离目录。

| 合成库 | 窗口结果 |
| --- | --- |
| v6 普通明文 | 正常打开，显示预置的唯一合成来源和当前版本 |
| v7 key checkpoint、v8 `migrating` | 显示迁移未完成与显式维护操作，预置来源和正文保持隐藏 |
| v8 `objects_ready` | 显示显式加密打开入口。一次打开返回 `KeyMissing`，窗口保持不可用，正文和恢复状态未交付 |
| 未知 v99、损坏文件 | 分别显示 `UnsupportedSchemaVersion` 与 SQLite 错误 26，资料库保持关闭 |

LLDB 在启动前设置九个观测点，从应用入口验证解析与计数。五个纯启动场景到退出均为零。已迁移 v8 在显式打开前也全部为零。指针事件派发后界面及计数保持不变，随后通过同一窗口的辅助功能动作完成唯一一次有效打开。由此命中两次 `SecKeychainCopyDomainDefault` 和一次 `SecItemCopyMatching`。该查询的调用栈经过 `Store::attributes`，范围是操作单绑定的新合成账户。密钥内容读取和写入停止点均为零，无系统提示或永久访问许可操作。

六个应用进程均正常退出 0，LLDB 与 debugserver 已退出。六份数据库和 profile 摘要均保持。只有已迁移 v8 在显式操作后生成两个空对象目录，其他根目录清单保持，未生成替代库。本结果关闭启动引导的限定原生项。已有密钥下成功打开、其它 Keychain 失败窗口、真实 760×520 内容区和跨平台场景各有独立验收范围。

<a id="macos-catalog-and-min-viewport"></a>

### 2026-11-15 macOS 加密库分页与明文 / 加密最小窗口

按所有者确认的冻结操作单，使用上述同 SHA-256 的 macOS ARM64 默认构建，先启动独立明文窗口，再串行启动同一加密验收库的两个窗口。输入、资料库、导出与截图均为本批独立合成材料。A 初始为 v6 LegacyUnicode61、2 lineage / 3 versions。B 预置 201 lineage / 201 versions，首 200 条同一时间，目标较早，顺序以导入与保存回执为准。

| 场景 | 原生结果 |
| --- | --- |
| A / B 的尺寸 | 两个窗口的 egui `inner_rect` 和 `screen_size_in_points` 均为 760×520。实际缩放为 2×，`screen_size_in_pixels` 为 1520×1040。独立 AX 外框为 760×552 点，窗口截图为 1520×1104 像素。两处 LLDB 读回完成后解除调试，再核对同一窗口、同一外框和实际控件操作 |
| A 明文格式与回源 | 最小窗口内可读取升级弹窗，取消一次、确认一次。Legacy 当前 ASCII 词命中 v2。升级 Han 后旧版独有 ASCII 词零命中，当前 ASCII 词和中文短词各命中 v2，历史仍可打开 v1。原文简繁 / API 混排可读，v2 导出与原件逐字节相等。只读复核 v6 保持、Han 格式持久化、两版原件保持 |
| B 迁移与分页 | 精确测试账户原先不存在，一次准备和一次迁移后，v8 有 201 个对象引用、零行内原始正文。原生 AX 读回首页全部 200 条，与独立回执逐项相同，往返后仍一致。末页只有绑定目标，首尾翻页按钮正确禁用 |
| B 页外更正、导出与删除 | 从首页搜到页外 v1，通过原生选择器更正到 v2。旧词为零，从第二页找到位于首页的页外 v2。两版的窗口摘录均从第 1916 字节起定位，历史 v1 与现行 v2 导出均保留原始 BOM / CRLF。删除取消后两版和对照保持，确认后目标收到本设备 `Completed`，10 项组件均成功，旧视图撤下 |
| B 独立重开和最小窗口 | 关闭后重开、显式加密打开。首页恰有 200 条、下一页禁用，两版独有词零命中，对照仍可找回。Verify 为 200 对象、零待处理捕获和删除对象。在实测最小窗口操作对照检索、混排正文回源及精确导出；降级弹窗文案及 Cancel / Confirm 控件可见且启用，取消后保持 Han |

明文组未访问 Keychain。加密组范围为唯一合成账户的属性预检、一次准备、一次迁移、两次显式打开和已选操作的 provider 读取，未观察到需要用户处理的系统提示。保留唯一测试密钥。A 解除调试后正常关闭并确认 PID 退出，未采集原始退出码。B 两次退出码均为 0，两个数据库的打开句柄及本批调试进程均归零。原输入和 profile 摘要保持，四份导出与各自输入逐字节一致。

B 的退出后库为 v11、200 个活动对象引用、零行内正文。目标两版均为 deleted，校验零目标活动对象引用、片段和相关 FTS 行，保留对照。B2 退出后的 SQLite 摘要与 B1 退出时相同。证据与隔离库留本机。以上为限定功能与几何验收；中文标签独立人工复核、其余选入路径、性能预算、其他平台与完整 P1-S05 各自维持原判据。

<a id="macos-text-workflows-760"></a>

### 2026-11-15 macOS 手输、组合筛选和版本对照

按所有者确认的冻结操作单，在 macOS 27.0.1 ARM64 用 `3d3514f` 的默认 locked debug 构建串行启动 A 首开、A 重开、B 首开、B 重开。构建与前批逐字节一致，SHA-256 为 `c2acf29c6fae38e91fc944cc53b4286b6977f976720b2843f721bc93a1cd79db`。两组各从独立 v6 / HanPhraseV1 合成库的 4 个来源、4 个版本开始。B 一次准备密钥、一次迁移，首开与重开各显式打开一次。B 重开时，显式打开前的普通资料视图保持关闭。

| 场景 | 原生结果 |
| --- | --- |
| 内容区 | A 和 B 首开都从 LLDB 读到 `inner_rect` 与 `screen_size_in_points` 为 760×520 点、缩放 2×、输入像素尺寸 1520×1040。独立 AX 外框为 760×552 点，对应无阴影截图 1520×1104 像素。解除调试后在同一窗口完成以下业务操作。两次重开使用常规尺寸 |
| 双入口组合筛选 | 同一关键词按全量、笔记、Markdown、最近 7 天、最近 24 小时依次得到 4、3、2、2、1 条。24 小时的唯一结果为预绑定 v1。导入 Markdown 命中预绑定文件，切换导入纯文本后零命中，清除筛选回到 4 条 |
| 加密手输 | 原生编辑器各保存一份纯文本和 Markdown，分别为 41 和 44 字节。各自独立 lineage、v1 和格式正确，均可检索和回源。只读复核正文摘要与合成输入一致，含结尾换行 |
| 版本与导出 | 双入口从三个查询各加入一个对照。更正后旧词零命中，新词仅命中 v2。历史对照仍回源到 v1 的 UTF-8 字节 1398..1414，原生保存面板导出的 v1 与合成原件逐字节一致 |
| 删除与重开 | 两组分别对唯一预绑定的合成文件取消删除一次，再确认一次。均返回本设备 `Completed` 与 10 个成功组件。旧正文撤下、引用禁用，另两条引用保持。重开后删除目标仍零命中，v2 可检索、v1 可从历史打开。B 的两份笔记仍可检索和读取 |

四个进程均正常退出 0，调试器已解除，资料库句柄归零。每组重开退出时的数据库摘要与各自首开退出时一致。A 保持 v6，3 个活动来源、4 个活动版本，界面 Verify 通过。B 为 v11，5 个活动来源、6 个活动版本和对象引用、零行内原始正文。Verify 核对 6 个对象，待处理捕获和待删除对象均为零。两库的取消与确认记录、删除目标状态、目标索引撤下、对照保留、只读检查和导出均留本机。

A 无 Keychain 操作。B 仅对绑定合成账户执行一次属性预检、一次准备和本批应用内读取，未观察到系统提示。保留测试项及隔离资料。结果覆盖上述正常工作流和删除取消，失败后恢复、其他平台和完整 P1-S05 沿各自判据验证。

<a id="macos-populated-key-failure-attempt"></a>

### 2026-11-15 macOS 有资料加密打开与刷新自然提示观察

按所有者确认的操作单，以 `afb3825` 的默认 locked debug 构建在 macOS 27.0.1 ARM64 启动两次隔离窗口。构建 SHA-256 为 `c2acf29c6fae38e91fc944cc53b4286b6977f976720b2843f721bc93a1cd79db`。以一次属性预检查验唯一合成 Keychain 条目不存在。首窗创建 v6，通过系统文件选择器导入一份 97 字节合成 Markdown，执行一次 Prepare 和一次正文迁移。迁移后 v8 保留同一来源 v1、一个规范对象引用与一份密文，行内原始正文及暂存为空。

| 场景 | 实际结果 |
| --- | --- |
| 有资料时显式加密打开 | 首窗退出后，次窗停在 `Open local library`，常规资料视图关闭。一次 `Open encrypted objects` 直接成功，未观察到匹配的系统提示，加密打开取消及失败关闭仍待验 |
| 有资料时刷新 | 检索只命中原 v1，正文和搜索摘录已展示。一次 Refresh 直接成功，普通目录仍可用，旧原文面板和搜索结果清空。未观察到匹配的系统提示，凭据失败后的撤回仍待验 |

两窗均退出 0，原 PID 与数据库句柄均已清空。迁移后的数据库、profile、密文摘要及文件身份在重开、刷新和收尾复验中一致。保留唯一合成密钥和库。只执行一次打开与一次刷新，未执行重试、故障注入或待处理原请求场景。首次原生 AX 只显示窗口标题，等待控件可见后才绑定建库入口，未额外启动。

本轮确认当前构建的正常加密打开和刷新。无可见提示无法定位真实凭据失败阶段。操作级取消以及入口和末轮归因保留待验，密文认证失败沿用既有原生证据。

<a id="desktop-credential-loads"></a>

### 2026-11-29 桌面凭据读取次数与正文撤回

从空的合成加密库开始，依次导入文件、更新文件、新建手输资料、更正该资料。worker 实测导入与新建各从 5 次凭据加载降到 4 次，更新与更正各从 6 次降到 5 次。四次写入后都重新读取第一页目录和回执所指来源的当前版本。

写后刷新现在直接选择本次回执指定的来源，省去为默认选择或上一次选择读取版本的一次认证。检索、打开与显式刷新仍按各自的凭据边界执行。

对中断的文件更新分别执行「重试原请求」和重开后的「放弃已检查的采集」。向写后目录读取注入拒绝，两条路径都停在该命令第 2 次加载，撤回资料视图和旧恢复目标，保留已提交的结果。用户显式刷新后，逐字节导出分别得到新正文和原正文。此前重试在第 2 次被拒绝后还会再读取两次。

在生产 egui 界面中先检索已加密的合成资料，再打开原文。在显式打开和刷新各自的入口与交付前分别注入拒绝、取消，共八种情况。等待凭据时，原文、摘录和来源标识已从界面撤回。失败后的连续重绘没有新增凭据读取，只有显式恢复成功才重新显示目录，再次检索才重新显示命中。

随后通过工具栏的 `Refresh` 按钮检查松开鼠标的当帧。修复前，该帧仍画出旧原文，若 worker 恰在命令派发时断开，报错后仍能看到旧原文。修复后，从按钮激活帧起，原文、搜索摘录、资料标题和来源标识均已撤下。命令未送达时，界面显示 `WorkerStopped`，保持资料视图关闭，凭据读取增量为零。此项使用无窗口生产界面与合成凭据。

日常开发与故障回归使用合成凭据。真实 Keychain 只留给必须观察 macOS 行为的验收。A 单临时包装已在回源后的一次刷新定位真实钥匙串读取。所有者允许后刷新成功。另一次独立复验中，所有者拒绝后窗口返回 `ListSources … KeyStoreCancelled`，旧正文和资料视图保持关闭。[拒绝结果](../phase1-encrypted-refresh-native.md#bundled-a-refresh-denied) · [A 单窗口证据](../phase1-encrypted-refresh-native.md#bundled-a-refresh-result)。以上次数统计应用调用，此前在一次系统调用中已观察到连续两次提示。[归因与复验条件](../phase1-encrypted-refresh-native.md#refresh-prompt-retest-gate) · [原生提示诊断记录](../phase1-keychain-prompt-diagnostic-plan.md#2026-10-18-d02-首对同区间与拒绝收尾)。12 月 13 日的[加密库检索切换](2026-12-14-search-navigation.md#encrypted-search-credential-loads)另行验证确认当帧撤下旧资料、分步加载次数及提交前后的失败恢复。

当日首次单窗未取得打开动作记录。随后用同一原生按钮在两个独立副本上对照。持锁时返回 SQLite 错误码 5，凭据读取为零。无锁时所有者报告选择「允许」，入口与交付前各两次凭据查询全部成功，界面显示原活动来源。两份副本关闭后均与封存件一致。[首次观察与合成回归](../../implementation/phase1-source-vault-host.md#populated-open-observation)、[持锁对照](../../implementation/phase1-source-vault-host.md#populated-open-lock-control)、[无锁打开结果](../../implementation/phase1-source-vault-host.md#populated-open-unlocked) 12 月 2 日分步复验中，有资料库打开时取消钥匙串提示后显示 `KeyStoreCancelled`，资料未显示。同日用新合成凭据完成了原生回源和单次正常刷新，原文收起且来源保留。12 月 3 日独立重开读回同一 66 字节原文，关窗后库文件摘要保持。12 月 5 日另用 A 单 v11 副本验证了回源后拒绝单次刷新的资料撤回。[刷新拒绝](../phase1-encrypted-refresh-native.md#bundled-a-refresh-denied) · [打开取消](../phase1-encrypted-refresh-native.md#native-open-cancelled) · [原生正常刷新](../phase1-encrypted-refresh-native.md#fresh-slot-native-result) · [独立重开](../phase1-encrypted-refresh-native.md#fresh-slot-reopen-result)

<a id="macos-plaintext-receipt-upgrade"></a>

### 2026-11-23 macOS 明文旧库删除回执升级操作单

**离线核对与[三轮 macOS 明文原生验收](#macos-plaintext-receipt-result)均已通过。** 本批验证用户能取消或明确同意升级，升级后还能核验过去的删除记录，并能为下一次删除生成 v2 回执。[回执实施与历史兼容](../../implementation/phase1-source-vault-deletion.md#deletion-evidence-v2-implementation)

#### 冻结构建与输入

本机批次目录为仓库下的 `.tmp/2026-11-23-plaintext-receipts/`。其中 `baseline/` 保存只读备份，`native/` 是原生窗口唯一操作库，`offline/` 供离线预演使用。三份库和 profile 均为独立文件。来源是[11 月 8 日资料对照验收](2026-11-15-library-workflows.md#macos-原生资料对照与版本回源)退出后留下的合成库。Beta 有一条历史删除回执，Gamma v1 是本次唯一删除目标，Alpha v1、v2 留作对照。

| 冻结项 | 身份或 SHA-256 |
| --- | --- |
| 默认桌面构建 | `0f49ec1c089311296828ea985f250c2297223c4a`，macOS 27.0.1 ARM64、Rust 1.96.0，`cargo build --offline --locked -p radishmemory-desktop`，debug 产物 `e7ebd2b5e8aab96cba08ecdaf2e51e54f145e1cafa8d756ec1784040f1d82ecc` |
| 升级前 `library.sqlite3` 与 `host-profile-v1.txt` | 数据库 `38779fca14d2e3cbcc6a365fb3acb237759161cd51e1d68ca61ed65505a6cfe9`，profile `35866b79f2f8705d08746d6ab9e04200b13997696250718bec389045b7bd2d7c` |
| Beta 历史 v1 | `deletion-evidence-d5e94b10b52ff23ebb99050b3cb33d8d`，回执摘要 `6097afa211b1dfb17343a72d07753f93314ff544c466282ca881d4dc156c74ba`，`Completed`，10 项组件结果 |
| 本机清单 `SHA256SUMS` | `14fe1b0efac68687915b4a16a0b97834862ff744fac2e40b6059d5586a8d16a6`，覆盖备份、桌面产物、两版核对工具、源码和窗口入口 |

#### 已执行的离线核对

1. 从回执升级实现的父提交 `0ce38b0` 离线构建 SQLite adapter，用其生产 `inspect_library_format` 只读检查升级前副本，返回 `Plaintext`。新版应用读回并复验 Beta 的 v1。此时请求删除 Gamma 返回 `EvidenceUpgradeRequired`，整库 SHA-256 与请求前相同。
2. 经新版 `LocalLibrary::upgrade_deletion_evidence` 显式升级后，同一旧探针返回 `SchemaDrift`（`SQLite schema metadata is inconsistent`）。新版重开后按原 ID 复验 v1 成功。SQLite 的 `user_version` 仍为 6，迁移表新增 `0013_deletion_evidence_v2`。逐列比对原回执、请求、执行 attempt 和组件结果相同，来源和正文相同，完整性与外键检查通过。
3. 仅在 `offline/` 删除 Gamma 一次。关闭并从快照读回，原 v1 和新增 v2 均通过生产回读与摘要复算。两条均为 `Completed`，各 10 项组件结果。新请求只指向 Gamma，其正文、片段、目录项和相应 FTS 行均已撤下，Alpha 两版的来源与正文逐列一致。离线日志及各次独立快照保存在 `evidence/`。原合成库、只读备份和待原生执行的起始副本已核对摘要。

#### 原生步骤与通过判据

预计 15–25 分钟，至多启动三次默认桌面程序，同一时间只开一个常规窗口。写入限于本批 `native/` 的显式格式升级、一次 Gamma 受管删除，以及 `evidence/` 的本地核对快照和记录。Keychain 操作范围为零，遇到系统凭据提示立即交由所有者处理。旧客户端的拒绝证据来自上述只读探针，旧 GUI 和加密库各自另验。

以下命令中的 `python3` 指支持 `hashlib.file_digest` 的解释器，本批使用 Python 3.14.5。从仓库根进入 `.tmp/2026-11-23-plaintext-receipts/`，先用 `shasum -a 256 SHA256SUMS` 对照本页清单摘要，再运行 `python3 tools/native-window.py check A`。入口会校验冻结件、数据库句柄及副本状态。获本批授权后，每轮用 `python3 tools/native-window.py launch A` 启动，B、C 只替换最后一个字母。入口固定传入 `native/` 的绝对路径及冻结 profile 的 namespace、device。每轮记录界面结果，正常关闭，核对进程退出码 0 和库句柄归零，再从关闭后的库取快照。

| 窗口 | 操作 | 通过判据及退出后核对 |
| --- | --- | --- |
| A · 取消 | 确认窗口显示 `Synthetic acceptance library` 及明文说明，选中 `NativeCompare Gamma`。打开 `Upgrade deletion receipts…`，核对停写、备份、旧客户端限制的提示，点击 `Cancel`。 | 升级入口仍在，已选 Gamma 的 `Delete managed lineage…` 禁用。退出后运行 `python3 tools/verify-stage.py native legacy`，整库与 profile 的摘要等于备份，Beta 的 v1 仍可复验。 |
| B · 确认 | 重开同库，选中 Gamma，再次打开升级提示，点击一次 `Confirm`。 | 显示 `Deletion receipts upgraded. Existing receipts and requests were preserved.`，升级入口消失。退出后运行 `python3 tools/verify-stage.py native upgraded`，旧探针拒绝，新版重开快照读回原 v1，仍只有一条回执。 |
| C · 重开与新删除 | 重开同库，确认升级入口已消失，按标题及 `compgamma` 回源确认目标。只对 `NativeCompare Gamma` 点击 `Delete managed lineage…` 并确认一次。查询 `compgamma`、`compalpha` 并核对 Alpha 历史。 | 界面报告 `Completed` 和 10 项组件结果，Gamma 零命中，Alpha 的当前版和历史版均可回源。退出后运行 `python3 tools/verify-stage.py native deleted`，读回原 v1 与唯一新增的 v2，核对各自摘要、实际目标及对照正文。 |

任一阶段遇到摘要、资料身份、库句柄或预期结果不符，停止后续窗口，保留现场。收尾时复核备份摘要，保留工作副本、快照和本批工具。需要重新开始时，先关闭本批窗口并归档已写入的副本，再以冻结的升级前库和配套 profile 创建新的隔离副本。恢复到升级前副本会回到 Gamma 删除前的状态。

<a id="macos-plaintext-receipt-result"></a>

#### 2026-11-23 原生执行结果

按上述清单在 macOS 27.0.1 ARM64 串行启动三个窗口。首次从图形会话启动 A 时，系统 Python 3.9 在文件摘要预检阶段退出，桌面程序尚未启动。随后显式使用 Python 3.14.5 执行冻结脚本。桌面可执行文件没有 bundle ID，经所有者确认，按各轮持有合成库的 PID 核对可执行路径并通过 macOS 辅助功能操作。每轮都读到了合成库标识及明文正文说明。

| 窗口 | 实际观察 | 关闭后复验 |
| --- | --- | --- |
| A · 取消 | 选中 Gamma，确认框说明需退出其他客户端、保留可恢复备份及旧版重开限制。点击 `Cancel` 后升级入口仍在，Gamma 的删除按钮禁用。 | 数据库和 profile 的 SHA-256 均与升级前备份一致。旧探针返回 `Plaintext`，新版按原 ID 读回并复验 Beta 的 v1。 |
| B · 确认 | 同库重开，点击一次 `Confirm`，界面报告回执已升级、已有请求和回执已保留。升级入口消失，Gamma 的删除按钮可用。 | 正文 `user_version=6`，新增迁移 13。旧版只读探针返回 `SchemaDrift`，新版复验唯一的 Beta v1。原请求、回执、执行记录、组件结果及来源正文与备份逐列一致。 |
| C · 重开与新删除 | 重开后升级入口已消失。`compgamma` 命中 Gamma v1，在所选条目打开原文并核对 `0..39` 字节后确认一次受管删除。界面报告 `Completed` 和 10 项组件结果。先用 `compalpha` 查询得到命中，再查 `compgamma` 得到零结果，随后 `compalpha` 再次命中。Alpha 当前 v2 的 33 字节与历史 v1 的 1406 字节均可回源，v1 两页覆盖 `0..1158` 和 `1158..1406`。 | 界面显示的新回执 ID 与落盘 v2 相同。原 v1 和新增 v2 均通过生产回读与摘要复算，各有 10 项成功组件结果。新请求只指向 Gamma。其正文、片段、目录项及对应 FTS 行均已撤下，Alpha 两版来源及正文与备份一致。完整性检查通过，外键异常为零。 |

新回执为 `deletion-evidence-4d7e0ffa6a0a3ced6841e4e7ef8310bc`，v2 摘要为 `f1638355ab5354cadc15fc88c53465023a17eba799eae9bab53f4448610581d5`。原 Beta v1 摘要保持冻结值。三轮 GUI 均正常退出 0，每次重开前及末轮退出后均确认库句柄归零。过程中出现过中文输入法候选面板，提交英文原词后在搜索框核对实际值。未观察到凭据提示，本批没有采集 Keychain 调用计数。

本机 `evidence/native-session/` 保留各轮窗口的控件状态，三次退出后的数据库快照与复验结果分别在 `evidence/native-legacy-57snh26z/`、`evidence/native-upgraded-qhkxll0_/`、`evidence/native-deleted-_v1un_7a/`。冻结清单和升级前备份复核通过。结论限于默认明文 v6 路径。加密旧库的后续结果见[独立原生记录](../phase1-encrypted-receipt-upgrade-native.md#native-result)。
