# macOS 加密库单次刷新操作单

2026-12-02

**2026-12-05 已验证 macOS 有资料加密库刷新遇真实钥匙串拒绝后的正文与来源撤回。** [本轮窗口结果与有限技术出口](#bundled-a-refresh-denied)记录操作归属、实际错误和关窗核查。 定向回归用新的 worker 引擎从启动引导重开只有一个活动来源的合成加密库，使用生产 egui 按钮和合成 Provider。打开后已自动选中唯一来源，直接查看原文即可。没有检索、手动选择、重复按钮动作或后台凭据重试。[首次原生执行](#native-result) · [打开取消](#native-open-cancelled) · [新合成库原生结果](#fresh-slot-native-result) · [独立重开结果](#fresh-slot-reopen-result)

| 操作 | 合成 Provider 加载增量 | 实际预演结果 |
| --- | ---: | --- |
| 启动引导 | 0 | 进入显式加密打开入口 |
| `Open encrypted objects` | 2 | 显示唯一活动来源，已选中目标 |
| `View original` | 1 | 成功绘制该合成原文 |
| 工具栏 `Refresh` 一次 | 2 | 点击当帧撤下正文。成功返回后仍保持选中，旧原文面板内容未重新绘制 |

`CARGO_NET_OFFLINE=true cargo test --locked -p radishmemory-desktop read_session` 的 11 项均通过，覆盖上述成功路径和[既有拒绝、取消及命令未送达回归](phase1-local-library-quality.md#desktop-credential-loads)。这些增量是应用的 Provider 加载次数。原生阶段按按钮动作记录实际系统提示次数。

## 原生前置与冻结输入

- 本机操作包为 `.tmp/2026-12-02-encrypted-refresh-66j2gmg4/`。`data/` 是 [A 单升级前封存库](phase1-encrypted-receipt-upgrade-native.md#库构建和凭据绑定)的独立副本，沿用对应的既有合成测试 slot。离线核对通过，SQLite v11 完整、外键错误为零，只有一个活动来源 `EncryptedControl.md`、一个密文对象，staging 为空，三个库文件的摘要与原封存件一致，副本无打开句柄。
- 常规桌面程序从 `a738eb5ffba205e2ab98c725a87d44a6fe28feea` 的生产源码以 `cargo build --offline --locked -p radishmemory-desktop` 构建，macOS 27.0.1 ARM64、Rust 1.96.0，包含 `6e3f5d0`。可执行文件与三个库文件已纳入 `SHA256SUMS`，清单摘要为 `57ba79f7374eafd7b6bad4ec0d6897a11ac51df4c144ac55b2dceb2bc86fd9e0`。启动前从操作包目录重验 `shasum -a 256 -c SHA256SUMS` 和库句柄。
- 一次窗口预计 5–10 分钟，需所有者在场并单独授权启动、使用现有合成测试项以及关闭窗口。目标是将系统提示明确归属到唯一一次工具栏刷新。启动使用 `--acceptance-root` 指向操作包的绝对 `data/` 路径，`--acceptance-namespace` 与 `--acceptance-device` 分别取该副本 profile 的 `namespace_id` 和 `device_id`。常规窗口省略只支持打开动作的 `--acceptance-key-read-trace`。本单的凭据操作范围为应用读取既有测试项与所有者处理本窗口提示。

### 使用电脑操作工具的窗口前置

2026-12-03 的 A 单候选直接启动了冻结的 Mach-O，窗口进程已启动，但电脑操作工具的运行应用清单没有该目标，按名称绑定返回 `Invalid app`。同一会话可以绑定 Finder 并读取其辅助功能树。使用电脑操作工具执行本单时，沿用独立的临时 `.app` 包装和唯一 bundle ID。历史验收已用相同二进制内容的包装解决窗口归属。[既有包装和关窗边界](../implementation/phase1-source-vault-host.md#2026-10-06-macos-最小真实闭环)

显式启动时带齐三个隔离参数，先确认旧实例退出且副本无句柄。等唯一 bundle ID 出现在运行应用清单后才绑定，并在操作前确认 `Synthetic acceptance library`。应用绑定接口可能自动启动未运行的应用，因此找不到运行身份时停止，关窗后只等待原进程退出并复核文件，不再查询该应用的界面，避免无隔离参数的默认启动。

包装前后核对可执行文件 SHA-256、签名标识与 CDHash，保留原程序路径和封存件。应用路径和 bundle 身份参与本轮归因，钥匙串行为按本轮实际观察记录。保持现有签名、密钥、ACL 与默认钥匙串设置。电脑操作工具可以操作验收应用，系统 `SecurityAgent` 受保护，提示正文与按钮由所有者现场核对和处理。准备阶段只处理可归属的单次提示，密码由所有者在系统窗口内输入，禁止选择永久允许。刷新前先确认所有者已就绪，提示出现时按既定拒绝动作处理。

## 一次窗口的步骤与判定

打开和查看原文期间，若出现钥匙串提示，先保持待选，确认它对应刚才的动作并记录，再由所有者决定是否单次允许。准备阶段第二次要求密码或提示无法归属时，取消并收尾。

1. 核对 `Synthetic acceptance library` 和 `Open encrypted objects` 已可见。点击一次 `Open encrypted objects`，单独记录这次打开的时间、提示和结果。等 `Working…` 消失，并确认窗口报告打开成功且唯一选中 `EncryptedControl.md` 后，再进入下一步。若出现错误或目标未自动选中，记录画面后收尾。
2. 点击一次 `View original`，单独记录这次读取的时间、提示和结果。确认窗口显示原文且范围为 `v1 · bytes 0..60 of 60`，随后在原文界面等待交接。若读取失败，记录界面显示的错误并收尾。
3. 确认准备动作完成且没有未处理提示，在原窗口记录点击前状态，点击工具栏 `Refresh` 一次，并记录动作时间和画面。如果随后出现可归属的系统提示，由所有者选择拒绝，核对旧原文、资料标题与来源视图已撤下，窗口显示 `Local library unavailable` 及实际错误，后续重绘仍保持关闭。若直接成功，记录正常刷新以及旧原文撤下，真实拒绝继续待验。提示归属不明时记录现场并收尾。该窗口以一次 `Refresh` 为上限。
4. 正常关闭该窗口，验证进程退出、库句柄归零以及数据库、profile、密文摘要与起始清单一致，复核 SQLite 完整性、外键和空 staging。若存在差异，保留现场。若需复跑，重新从 A 单封存件复制并冻结新副本，沿用既有测试项并另行授权新窗口。点击当帧与入口或交付前的精确时序沿用合成回归。

<a id="native-result"></a>

## 2026-12-02 原生执行结果

所有者授权后，以冻结构建在独立副本上启动一个常规窗口。桌面控制工具未能连接该进程，画面与操作结果由所有者确认。初始画面空白。请求稍微拉大窗口后，所有者确认打开按钮可见。

准备时出现要求输入密码以授予许可的提示。所有者报告准备期间输入密码约 7–8 次，已看到来源文件，尚未看到原文。因反复要求密码，在准备阶段结束。所有者确认关闭窗口，工具栏 `Refresh` 点击次数为 0。密码输入次数为所有者报告，窗口没有命令级凭据观测。刷新遇拒、界面撤回和系统提示发生于哪一轮仍无本次原生证据。

进程退出码为 0，副本句柄归零。可执行文件、数据库、profile 和密文均通过起始清单校验，三个库文件与 A 单封存件逐字节一致。SQLite 仍为 v11，完整性检查通过，外键错误为零，保留一个活动来源、一个密文对象及空 staging。本地操作包的 `evidence/` 保留启动、所有者观察与退出后复验记录。

<a id="preparation-offline-review"></a>

## 2026-12-02 准备阶段离线复核

重新逐条配对 [11 月 29 日有资料库打开记录](../implementation/phase1-source-vault-host.md#populated-open-unlocked)的 128 条事件，确认一次打开完成，入口与交付前各两次 `SecretSearch` 成功。两轮关窗后的数据库、profile 和密文逐字节相同。两份可执行文件均通过离线 `codesign --verify`，都是同一标识的 ad hoc 构建，`CDHash` 不同。现有证据未核对钥匙串对这两份构建的授权判定，也未定位首次 12 月 2 日原生窗口中密码提示归属的具体动作。

依当前实现，打开和刷新各使用一次目录快照，在入口和交付前各加载一次凭据。`View original` 另开一次认证 reader。macOS Provider 每次完整加载各有两次 `SecretSearch`，中间及前后保留元数据、身份和密钥一致性检查。由此得到成功路径的应用调用预算为打开 4 次、查看原文 2 次、刷新 4 次。真实系统提示按现场单独计量。[Provider 双读与快照接线](../../crates/radishmemory-source-vault/src/provider.rs) · [macOS 查询](../../crates/radishmemory-source-vault/src/provider/macos.rs) · [一次原文读取](../../crates/radishmemory-application/src/encrypted.rs)

桌面合成回归单独在 `View original` 注入 `KeyStoreDenied` 和 `KeyStoreCancelled`。两种情况均在一次合成凭据加载后显示对应错误和 `Local library unavailable`，已选来源及原文不再显示，后续重绘无自动重试。该结果支持分开记录打开和查看原文的动作与画面。真实钥匙串在查看原文或刷新时失败后的表现仍待原生复验。

<a id="native-open-cancelled"></a>

## 2026-12-02 分步复验与有资料库打开取消

经所有者当次授权，用同一常规可执行文件和从 A 单封存件新建的独立副本，只启动一个窗口。本机复验包为 `.tmp/2026-12-02-encrypted-refresh-retest-bk143fts/`，清单摘要与首轮一致。启动前对照清单、验证签名，并确认新旧副本无打开句柄。

本轮把打开与查看原文分开交接。所有者在单独点击 `Open encrypted objects` 后报告首次钥匙串提示，并先保持待选。随后报告第二次提示已取消，窗口显示 `KeyStoreCancelled`，资料未显示。操作止于打开，查看原文和刷新未执行。界面结果由所有者现场确认。现有证据精确到打开动作，尚无命令级 trace 可定位入口、交付前或单次 `SecretSearch` 内的提示区间。刷新前仍须能稳定展示原文，并能单独观察刷新动作。

窗口正常退出，退出码为 0，副本句柄归零。可执行文件与三个库文件通过起始清单复验，数据库、profile 和密文与 A 单封存件逐字节一致。SQLite 完整性及外键检查通过，仍为 v11，保留一个活动来源、一个密文对象及空 staging。启动记录、所有者观察和退出后复验均保存在本机复验包的 `evidence/`。

<a id="fresh-slot-preparation"></a>

## 同一构建初始化新合成凭据的离线准备

已有两项原生证据可作为候选依据。11 月 8 日 `df23cbc` 在同一构建下创建独立合成凭据、迁移、显式打开并完成回源，现场未见钥匙串提示。11 月 15 日分页验收同样从单独核对为空的合成账户起步，重开后可在最小窗口回源。当前两轮停止发生在复用 A 单既有条目的流程。下一项验证选用当前冻结构建和全新合成身份，观察同一可执行文件完成初始化后能否稳定显示原文。历史结果未定位当前提示成因。[11 月 8 日回源记录](phase1-local-library-quality.md#macos-加密正文问答与跨窗口刷新) · [11 月 15 日分页回源记录](phase1-local-library-quality.md#macos-catalog-and-min-viewport)

本机准备包为 `.tmp/2026-12-02-encrypted-refresh-fresh-slot-_zdu1f4r/`。通过生产 `LocalLibrary::create_new` 和 `save_note` 构造独立 v6，重读确认一个合成 Markdown 来源、一个版本及完整原文字节。SQLite 完整性、外键和起始文件核对通过。`baseline/` 与 `data/` 文件逐字节相同且相互独立。沿用含刷新当帧修复的冻结可执行文件。已从既有属性探针源码编译只绑定新 profile 的检查程序，本次仅作文件、签名和库结构检查。`SHA256SUMS` 摘要为 `22f30c876313a04aa17f87fad26a79396f2690d1a04ca89747cd9d211a3136eb`。

本次按以下范围单独授权，预计 15–25 分钟。

1. 重新校验清单并核对副本无句柄，只对新身份执行一次 `tools/key_slot_probe absent`。它只查默认 User 钥匙串内精确选定项的属性。无法确认该项为空或出现未预期提示时结束本次尝试。
2. 启动一个常规验收窗口，使用本包同一可执行文件和绝对 `data/` 路径。核对明文 v6 中唯一的 `Fresh slot preparation`，再分别确认一次 `Prepare key…` 和一次 `Migrate / resume bodies…`。新建一个合成钥匙串条目、写入专用库的密钥准备记录和密文对象均属于本次授权范围。
3. 继续按[分步操作单](#一次窗口的步骤与判定)分别完成显式打开和 `View original`。本包的来源为 `Fresh slot preparation`，原文应显示 `v1 · bytes 0..66 of 66`。核对原文和范围后才进入单次刷新。准备阶段第二次要求密码或提示归属不明时收尾。刷新若直接成功，登记正常刷新结果并保留真实取消待验。
4. 正常关闭窗口，核对进程、句柄及实际落盘状态。若已初始化或迁移，记录 SQLite 格式、活动对象、完整性及保留的唯一测试条目。基线副本、实际产物和已创建的合成测试条目保留供复验。进一步清理须单独授权，既有 A 单条目和原封存件保持为对照。

<a id="fresh-slot-native-result"></a>

## 2026-12-02 新合成凭据的同窗回源与正常刷新

执行时重新校验清单、可执行文件签名和副本句柄。一次指定测试项的属性预检确认条目不存在。只启动一个验收窗口。所有者提交的起始截图显示 `Synthetic acceptance library`、明文资料库已打开和唯一一条 `Fresh slot preparation`。

| 阶段 | 原生结果 |
| --- | --- |
| 准备与迁移 | 一次 `Prepare key…` 完成密钥准备，一次 `Migrate / resume bodies…` 完成正文迁移。两步各有成功消息。 |
| 显式打开与回源 | 同一窗口显式打开成功并选中 `Fresh slot preparation`。`View original` 显示预期原文，范围为 `v1 · bytes 0..66 of 66`。 |
| 工具栏刷新 | 一次 `Refresh` 正常返回，原文面板收起，来源仍在列表中。 |

所有者确认上述操作期间均未见需要处理的钥匙串提示，界面结果由所有者现场确认。证据范围为新合成凭据、同一构建和同一窗口内的正常流程。刷新遇钥匙串拒绝后的撤回仍待验。点击当帧的撤回时序沿用合成回归。

窗口退出码为 0，副本句柄归零。离线复核得到 SQLite v8、`key_ready` 和 `objects_ready`，一个活动来源和一个匹配引用的密文对象，行内原文为零，staging 为空。SQLite 完整性及外键检查通过。v6 基线、profile 与冻结工具摘要保持。新合成凭据、已迁移副本和本机 `evidence/` 中的截图、用户观察与退出后结果已保留供复验。

<a id="fresh-slot-reopen-result"></a>

## 2026-12-03 既有合成凭据的独立重开与回源

核对上次进程已正常退出，已迁移的 v8 库无打开句柄。经当次授权，沿用同一冻结可执行文件路径、已迁移的 `data/` 和绑定合成凭据，只启动一个新进程。启动前重验可执行文件签名及包括数据库、profile 和唯一密文对象在内的重开清单。

所有者现场确认显式打开前资料未显示。点击一次 `Open encrypted objects` 后成功打开并自动选中 `Fresh slot preparation`。点击一次 `View original` 后，读回同一原文及 `v1 · bytes 0..66 of 66`。两步均未见钥匙串提示，本轮操作止于回源和关窗。

窗口退出码为 0，副本句柄归零。可执行文件、数据库、profile 和密文均通过重开清单复验。SQLite 完整性及外键检查通过，仍为 v8、一个活动来源、一个密文对象、零行内原文与空 staging。证据保存在该包的 `evidence/reopen-2026-12-03-czws30py/`。刷新遇真实钥匙串拒绝后的正文撤回继续待验。

<a id="refresh-prompt-retest-gate"></a>

## 2026-12-03 刷新提示归因与复验条件

**刷新遇真实钥匙串拒绝仍待验。** 12 月 2 日复用 A 单条目的两次尝试都止于准备阶段，已归属的取消发生在显式打开。新合成 v8 库完成原生正常刷新及独立重开回源，均未观察到提示。12 月 3 日临时 A 单包装完成回源，采样将真实钥匙串读取归属到唯一一次 `Refresh`。所有者报告选择允许，最终刷新成功。下次沿用该候选，仍须逐提示核对请求者与目标并取得拒绝结果。复制库可隔离文件，macOS Provider 仍从默认 User 钥匙串查询 profile 绑定的条目。[打开取消](#native-open-cancelled) · [正常刷新](#fresh-slot-native-result) · [独立重开](#fresh-slot-reopen-result) · [A 单包装结果](#bundled-a-refresh-result) · [macOS Provider](../../crates/radishmemory-source-vault/src/provider/macos.rs)

常规 worker 空闲时等待命令，逐条执行并交付结果。加密打开、`View original` 和工具栏 `Refresh` 都各自认证。单来源、无检索和对照的路径中，刷新以 `ListSources` 读取目录快照，入口和交付前各加载一次凭据。若打开与回源都已完成、worker 空闲且无待处理提示，然后唯一一次 `Refresh` 尚未返回时出现与冻结程序及目标查询匹配的提示，可将提示归属到这次刷新。应用读取次数无法推出系统提示次数或所处的读取阶段。`--acceptance-key-read-trace` 只支持单次 `OpenEncrypted` 的业务观测，无法贯通同窗回源与刷新。[worker 与观测入口](../../apps/radishmemory-desktop/src/worker.rs) · [目录快照](../../crates/radishmemory-source-vault/src/reader/snapshot.rs) · [应用操作](../../crates/radishmemory-application/src/encrypted.rs)

按下列条件冻结独立副本，单独授权下一次窗口。

1. 独立副本只含一个合成来源，固定冻结可执行文件的签名与摘要、profile 和既有测试条目。候选须有依据表明能在保持现有签名、密钥、ACL 和默认 User 钥匙串状态的情况下完成准备，并在回源后的单次刷新观察到目标提示。重签、锁定或切换默认钥匙串以及改密钥或 ACL 均超出本项范围。
2. 单独记录显式打开、查看原文和工具栏 `Refresh` 的动作及结果。准备过程结束后，核对原文及字节范围已显示、worker 空闲、无待处理提示。只点击一次 `Refresh`。由所有者现场核对提示的请求者与可见 service，并以冻结 profile 和唯一进行中的命令绑定目标条目，确认归属后选拒绝。准备阶段失败、提示归属不清、刷新无提示直接返回或无法取得结果时停止新增动作，保留实际结果与待验状态。
3. 验收须同时观察到 `ListSources` 的真实凭据错误和 `Local library unavailable`，旧正文、资料标题和来源视图撤下，后续重绘保持关闭。照录实际 `KeyStoreCancelled` 或 `KeyStoreDenied`，以及界面可见的错误细节。点击当帧与入口、交付前的细分时序继续以合成回归为据。正常关窗后确认进程退出、库句柄归零，复核数据库、profile 和密文的起始摘要，以及 SQLite 完整性、外键和空 staging。差异保留现场。

首次归因复核仅检查源码和既有结果。后续窗口见 [A 单包装结果](#bundled-a-refresh-result)。

<a id="bundled-a-refresh-result"></a>

## 2026-12-03 A 单临时包装的原生刷新

旧裸进程在启动引导阶段正常退出。经所有者授权，使用同一冻结二进制和三个显式隔离参数启动单个 `RadishMemory A Refresh Acceptance.app` 窗口。包装内二进制与原件逐字节相同，签名标识和 CDHash 一致。完整包验证报告缺少资源封装，未安装或重签。应用运行身份出现在电脑操作工具清单中，绑定后读到 `Synthetic acceptance library`。

| 步骤 | 观察结果 |
| --- | --- |
| 显式打开与回源 | 电脑操作工具各点击一次 `Open encrypted objects` 和 `View original`。唯一选中的源为 `EncryptedControl.md`，原文范围为 `v1 · bytes 0..60 of 60`。回源完成后 `Refresh` 可用。 |
| 工具栏刷新 | 仅点击一次 `Refresh`。在 `Working…` 期间，原文与来源视图已撤下。1 秒调用栈采样将 `SecItemCopyMatching` 和系统钥匙串读取定位于 `refresh_encrypted_snapshot` 本次调用。同期有 `SecurityAgent` 进程，电脑操作工具拒绝绑定其界面。 |
| 系统选择与最终窗口 | 所有者报告在交接消息到达前已点允许。逐个提示的请求者、条目和次数未取得独立核对。命令返回后唯一来源重新显示，旧正文未重新绘制，无 `ListSources` 凭据错误。真实拒绝后的失败关闭仍待验。 |
| 退出及库文件 | 电脑操作工具正常关窗，进程退出码为 0，封存件与副本句柄归零。冻结程序、数据库、profile 和密文的起始摘要一致。SQLite v11 完整性及外键检查通过，保留一个活动来源和一个密文对象，零行内原文、空 staging，无新增库文件。 |

本轮未执行签名、密钥、系统配置或 ACL 写入，也未单独采集 ACL 前后快照。运行证据和摘要保留在本机隔离包 `evidence/bundled-window/`。复验沿用本轮包装路径与签名，从封存件准备新副本。开始刷新前约定只对与本轮请求者及条目相符的提示选择拒绝。准备未完成、提示归属不清或刷新直接返回时收尾，不重复点刷新。

<a id="bundled-a-open-cancelled"></a>

### 2026-12-03 同包装的独立拒绝复验止于打开

经所有者单独授权，沿用同一 `.app` 路径、二进制、嵌入签名和测试凭据，用新的独立 A 单副本启动。电脑操作工具核对 `Synthetic acceptance library` 后点击一次 `Open encrypted objects`。画面先显示 `Working…`，随后返回 `LocalLibrary / ApplicationFailed · OpenLibrary / SourceVault / SourceVaultFailure · vault=KeyStoreCancelled`，显示 `Local library unavailable` 和 `Retry encrypted open`，资料视图未显示。本轮未独立取得系统提示文案或按钮选择。按准备失败停止条件收尾，未重试，`View original` 和 `Refresh` 点击次数均为零。

正常关窗后退出码为 0，封存件与两轮副本均无打开句柄。冻结原件、包装内二进制、数据库、profile 和密文五项摘要匹配，签名标识和 CDHash 一致。SQLite v11 完整性及外键检查通过，一个活动来源、一个密文对象、零行内原文及空 staging。证据保留在本机 `denial-retest/evidence/`。这次取消归属于打开。刷新候选仍以先前成功回源并定位钥匙串读取的窗口为据，后续应在打开前对齐准备阶段与刷新阶段的提示处理，再在回源成功后确认已就绪。

<a id="macos-finite-exit-review"></a>

## 2026-12-03 macOS 有限技术出口复核

**有资料时，刷新遇真实凭据拒绝后的撤回仍阻塞有限技术出口。** 本次按原[有限批次清单](phase1-local-library-quality.md#finite-desktop-closeout)复核已有证据和剩余条件。比较 `a738eb5` 与 `7b5dcfe` 的 `apps/`、`crates/`、workspace manifest、lockfile 和 `third_party/`，仅发现两份测试文件变更。既有冻结程序的签名，以及独立重开时的数据库、profile 和密文摘要复验通过。现有构建差异没有提供新的钥匙串提示触发条件。

| 所选范围 | 对账结果 |
| --- | --- |
| 启动、正常路径和本批性能 | [启动分流](phase1-local-library-quality.md#desktop-startup-native)、[201 条目录和最小窗口](phase1-local-library-quality.md#macos-catalog-and-min-viewport)、[双入口工作流](phase1-local-library-quality.md#macos-text-workflows-760)、[固定中文标签](phase1-chinese-retrieval-baseline.md#q01-human-recheck)和[百来源离线预算](phase1-local-library-scale.md#macos-q04-single-search-retest)均已有界结果。 |
| 修复、待处理请求与回执 | [明文读锁修复](phase1-local-library-quality.md#q03-plaintext-busy-native)、[待处理采集关闭与重开](../implementation/phase1-source-vault-host.md#macos-pending-capture-close)、[原删除请求继续和重开](phase1-encrypted-deletion-recovery-native.md#native-window-result)以及 [SQLite 回执提交失败](../implementation/phase1-source-vault-deletion.md#evidence-commit-failure)均沿各自验收范围成立。 |
| 真实钥匙串拒绝后的刷新 | 现有真实取消归属于显式打开。已显示原文的独立合成库只取得正常刷新结果。桌面无窗口 `read_session` 回归复跑 12 项通过，覆盖刷新当帧撤下旧正文、合成入口和交付前错误、关闭保持与显式恢复。真实拒绝结果仍待验。 |

有限技术出口继续保持开放。满足[刷新提示归因与复验条件](#refresh-prompt-retest-gate)后，按该单另行授权，确认真实错误、视图撤回和退出后的文件摘要。本轮仅执行无窗口合成回归与离线复核。

长期项目复核已备好同一组合成材料、操作单与观察表，明文和加密应用入口的离线预检结果一致。按[当前顺位](../status/current.md#后续事项)，正式用户复核在技术出口后进行。完整 P1-S05、跨平台验收和真实断电证据继续遵循各自合同。

<a id="bundled-a-refresh-denied"></a>

## 2026-12-05 单次 Refresh 遇真实钥匙串拒绝

沿用 A 单临时包装、同一冻结程序（`a738eb5`，SHA-256 前缀 `eb16eb4ac612`）和既有合成条目。所有者单独授权一窗。启动器核对起始摘要、嵌入签名与库句柄后，用三个隔离参数打开新的 SQLite v11 副本。以下按实际操作顺序记录。

| 操作 | 观察结果 |
| --- | --- |
| 打开与回源 | 在 `Synthetic acceptance library` 各点一次 `Open encrypted objects` 和 `View original`。先看到唯一选中的 `EncryptedControl.md`，再看到 `Original text`、合成正文及 `v1 · bytes 0..60 of 60`。此时 worker 空闲，`Refresh` 可用。准备期间的系统提示次数未采集。 |
| 单次刷新 | 所有者确认准备提示已清空后，点击一次工具栏 `Refresh`。`Working…` 期间按钮禁用，窗口已撤下原文、资料标题和来源列表。所有者随后报告已核对请求者与目标条目，并选择「拒绝」。系统提示的归属与选择由所有者确认，窗口结果由电脑操作工具读取。 |
| 拒绝返回与后续画面 | 窗口显示 `LocalLibrary / ApplicationFailed · ListSources / SourceVault / SourceVaultFailure · vault=KeyStoreCancelled`、`Local library unavailable` 和 `Retry encrypted open`。再次读取辅助功能树并核对画面，旧正文、标题和来源列表持续撤下。随后正常关窗。 |
| 退出后复核 | 进程退出码为 0，封存件及四份相关副本均无打开的库句柄。冻结原件、包装内程序、数据库、profile 和密文五项 SHA-256 匹配。两个程序的签名标识与 CDHash 一致，三个库文件与 A 单封存件逐字节相同。SQLite v11 完整性为 `ok`，外键违规为零，保留一个 60 字节的 v1 活动来源、一个对象引用、零行内正文，staging 为空。 |

本机操作包 `.tmp/2026-12-03-a-slot-refresh-candidate/denial-retest-2/evidence/` 保留启动、退出、窗口观察与关窗复核记录。真实窗口证据覆盖刷新等待和拒绝返回后的资料撤回。点击当帧及入口、交付前两处读取的精确时序仍以[合成回归](phase1-local-library-quality.md#desktop-credential-loads)为据。

按[12 月 3 日逐项复核](#macos-finite-exit-review)和[有限批次清单](phase1-local-library-quality.md#finite-desktop-closeout)，最后一项阻塞已关闭，**macOS 文本资料库有限技术验收通过**。下一项由实际使用者在同一长期项目中隔时找回并核对原文，再观察更正、删除后的引用和维护负担。
