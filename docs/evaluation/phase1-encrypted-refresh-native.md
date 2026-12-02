# macOS 加密库单次刷新操作单

2026-12-02

**合成预演已通过。分步原生复验补齐了有资料库显式打开时真实取消的失败关闭证据。刷新遇拒后的正文撤回仍待验。** 定向回归用新的 worker 引擎从启动引导重开只有一个活动来源的合成加密库，使用生产 egui 按钮和合成 Provider。打开后已自动选中唯一来源，直接查看原文即可。没有检索、手动选择、重复按钮动作或后台凭据重试。[首次原生执行](#native-result) · [分步复验结果](#native-open-cancelled)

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
