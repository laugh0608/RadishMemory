---
maintenance: frozen
---

# 2026 年 10 月 24 日 · 跨平台准备、构建与运行

由 [Source Vault 原生验收](../phase1-source-vault-native-acceptance.md) 分出。下文的构建、命令、操作授权、待验项和后续安排仅适用于所述批次。不能复用旧授权、环境或操作包。

更新：2026-10-24。状态：隔离入口已实现，macOS 最小正常链路、派生损坏重启恢复与密文损坏拒绝已完成；2026-10-09 另按精确授权完成权限故障下的原请求重试、重启精确放弃与原删除授权恢复，以及外部 SQLite 持锁下的 GUI 失败恢复和唯一测试 Keychain 项的只读核对。随后双 GUI 交替及四份精确导出通过；经精确撤销误加的 Prompt 常许许可并重新交接操作，真实系统交互返回 `KeyStoreCancelled` 的显式打开失败关闭已验收。2026-10-13 已修复 busy 结果与关闭同帧到达及接受关闭后继续派发动作的问题，并补齐 headless UI / worker 退出回归；该修复批次未启动原生窗口。2026-10-24 当前构建的空库自然 busy 关闭拒绝、锁错误交付保留及结果后正常退出已通过，详见[本次结果](2026-10-28-macos-vault.md#2026-10-24-授权执行结果)。随后 Linux ARM64 的离线默认构建与 workspace 合成测试通过，见[本批结果](#2026-10-24-linux-arm64-离线构建与合成测试结果)；Windows ARM64 当前构建、常规合成测试与两项显式文件系统验收随后通过，见[Windows 结果](#2026-10-24-windows-arm64-离线构建与合成测试结果)；随后 Windows / Linux ARM64 均完成两轮真实 provider / GUI 正常链路、重登后精确导出与应用层删除；Linux 新账号失效 default 按追加授权修复，观测脚本属性判据修正及重登后的 collection 解锁均保留独立回执，见[执行记录](../phase1-windows-linux-provider-gui-plan.md#2026-10-24-windows-真实执行结果)。其它系统错误 / 操作阶段与其余原生失败窗口仍待执行。实际范围见[最小闭环](../../implementation/phase1-source-vault-host.md#2026-10-06-macos-最小真实闭环)、[恢复原生证据](../../implementation/phase1-source-vault-host.md#2026-10-09-原请求恢复的-macos-原生验收)与[锁及凭据观察](../../implementation/phase1-source-vault-host.md#2026-10-09-原生锁竞争与-keychain-只读核对)，本计划不等于全部场景已通过。

本计划承接[桌面宿主接入](../../implementation/phase1-source-vault-host.md)与[ADR 0008](../../adr/0008-phase1-encrypted-source-vault.md)。先验收 macOS 当前代码，再进入 Windows / Linux 集中检查点；合成 provider、headless 测试和历史平台证据分别保留边界。 2026-11-10：原判据保持，当前有限批次的[剩余缺口与阻塞关系](../phase1-local-library-quality.md#source-vault-closeout)集中维护；实际顺序只见[current](../../status/current.md#后续事项)，历史批次不恢复操作授权。

2026-10-18 诊断与准备进展见[有限诊断与原生关闭方案](../phase1-keychain-prompt-diagnostic-plan.md)：既有两轮八提示证据已离线复核；受限补丁与冻结构建已完成，D01 单次打开验证完整调用预算但缺少逐提示交接；随后 D02 首对观测已确认入口第一读同一区间双提示，第二提示拒绝后真实失败关闭，范围见 [D02 记录](../phase1-keychain-prompt-diagnostic-plan.md#2026-10-18-d02-首对同区间与拒绝收尾)。M01 单次执行在静态身份阶段失败、目标查询为零；后续副本范围 v2 已实现并冻结，尚未执行真实 Keychain 访问，副本结果不能代表原 app 授权。2026-10-24 普通文件门禁发现旧源码摘要漂移，M01 原生执行暂缓。原生关闭另缩小为空库 SQLite 锁等待切片，不申请读取真实 Keychain、不导入资料或修改对象目录权限；该切片已按当前构建重新冻结并取得精确授权，实际 GUI / 既有库持锁验收通过。该切片不替代原请求 Cancel / Confirm、末轮取消或有资料旧视图撤回。现行后续顺位见[当前状态](../../status/current.md#后续事项)。

## 2026-10-24 集中跨平台准备

当前已满足[有限检查点](2026-10-28-macos-vault.md#2026-10-13-剩余宿主窗口核对与有限检查点)的准备条件：窗口判据和原生限制明确，合成回归、默认 macOS desktop 构建通过，自然 busy 原生关闭已补证。项目所有者明确要求本批只完成准备，不直接操作虚拟机；以下不是 VM、依赖安装或系统凭据访问授权。

### 已复核的 CI 证据

本批通过连接器只读读取 PR #5、最终候选 `5dc1dbefd161218eca1a325d6f1b851e8f1c61fc` 的 workflow run、各 job 状态及日志。[第三轮 run 39125672125](https://github.com/laugh0608/RadishMemory/actions/runs/39125672125) 的 Repo Hygiene、下列四个 Rust Quality 分组及 Candidate Quality 均为 success；没有重跑 CI 或写入远程状态。

| 分组 | 日志中的实际工具链 / runner | 测试结果 | 未执行项解释 |
| --- | --- | --- | --- |
| [Linux](https://github.com/laugh0608/RadishMemory/actions/runs/39125672125/job/117670150591) | Rust 1.96.0，`x86_64-unknown-linux-gnu`，Ubuntu 24.04 | 25 suites，387 passed，0 failed，11 ignored | ignored 为父测试调用的隔离 helper；Linux 普通用户权限回归通过 |
| [macOS](https://github.com/laugh0608/RadishMemory/actions/runs/39125672125/job/117670150456) | Rust 1.96.0，`aarch64-apple-darwin`，macOS 26 ARM64 | 25 suites，398 passed，0 failed，11 ignored | ignored 为父测试调用的隔离 helper；不代表本机 GUI / Keychain 验收 |
| [Windows 其余 workspace](https://github.com/laugh0608/RadishMemory/actions/runs/39125672125/job/117670150576) | Rust 1.96.0，`x86_64-pc-windows-msvc`，Windows Server 2025 | 22 suites，195 passed，0 failed，3 ignored | ignored 为父测试调用的隔离 helper |
| [Windows Source Vault](https://github.com/laugh0608/RadishMemory/actions/runs/39125672125/job/117670150518) | 同上 | 3 suites，173 passed，0 failed，10 ignored | 8 个隔离 helper；普通用户 ACL 与需 symlink 权限的 reparse 两项显式验收未运行 |

四组 fmt、locked all-targets / all-features Clippy 与对应测试步骤均成功。两个 Windows 分组并集为 368 passed、13 ignored；其中两项真正待授权运行，不能都当作 helper 或通过。平台条件编译导致测试数不同，不能套用 macOS 的 398 项作为三平台统一数量。

当前准备基线 `3e5a766` 与 CI 候选相比，仅五份 `docs/` 文件不同；全部非文档文件（含源码、workflow、manifest、lockfile、vendor、fixture 和检查脚本）一致。该对照使旧 CI 可作为相同实现的证据，不把它改写成当前 HEAD 的新 CI，也不替代 ARM64 运行、默认 desktop 分发构建、真实 provider 或 GUI。

### 本机离线输入

- 已从 `3e5a766` 用 Git archive 导出 271 个受跟踪文件，逐文件登记 SHA-256、长度和模式，并验证归档无绝对路径、父目录穿越、链接或忽略目录内容。归档约 3.73 MB，仅含仓库资产，没有 `.git`、真实资料库、key 或本机原生证据；输入包与精确清单留本机忽略目录，尚未传输。
- 对 `aarch64-unknown-linux-gnu` 和 `aarch64-pc-windows-msvc` 分别运行 default / all-features 的 locked offline Cargo metadata，取 workspace 依赖闭包并集。Linux 301 个、Windows 213 个 registry archives 在本机缓存均存在，SHA-256 全部符合 `Cargo.lock`；Windows 另包含已审阅的本地 vendor patch。未下载、安装、修改共享缓存、更新依赖或 lockfile。
- metadata 是保守依赖图，缓存存在不证明客体离线解析、系统库、linker 或实际构建可用；本批没有生成可直接使用的完整 Cargo 缓存包。未来传输前需明确任务专用缓存和索引策略，不能直接覆盖客体共享缓存。
- 本机没有已安装的 Linux GNU / Windows Rust target，也未安装；既有 Android metadata 探针不替代上述目标。当前没有已核对的 VM UUID、客体身份、磁盘、工具链、系统库或运行会话，因此仍是准备状态。

本批文档与准备复核后的 `CARGO_NET_OFFLINE=true ./scripts/check-repo.sh` 已通过：仓库基线、fmt、locked all-targets / all-features Clippy、25 suites 共 398 passed、0 failed、11 个父测试调用的 ignored helper。首次沙箱内检查因合成本地网络观察器绑定端口被拒而失败；保留失败日志，经权限流程在沙箱外重跑通过，没有改测试或放宽门禁。此结果仅为当前 macOS 本机检查。

### 后续分批与停止条件

1. **环境只读核对**：指定并核对测试 VM、初始电源状态、普通用户 / elevation、ARM64 架构、文件系统、Rust 1.96.0、Clippy / rustfmt、C / MSVC linker、磁盘余量及图形会话条件。启动、agent 通道、持续时间和正常关机方式必须先精确说明并授权；不安装缺失项，不读取密钥库，不结束已有进程。
2. **locked 编译与合成检查**：环境成立后另行批准源码 / 依赖输入传输、任务专用 CARGO_HOME / target / 临时目录及输出回收。复用现有 fmt、Clippy 和 workspace 测试命令，Windows 保持两个测试分组；追加默认 `cargo build --locked --offline -p radishmemory-desktop`。权限用例只在其身份 / 权限前提成立时另行运行，普通检查不得偷偷启用 ignored 权限测试。记录实际命令、输入摘要、完整日志、退出码和未执行项，空输出 / 通道返回 0 不能代替客体结果。
3. **真实 provider / GUI**：前批通过后再冻结独立合成库、唯一 slot、日志抑制、具体业务动作、提示预算、失败停止与精确收尾；Windows Credential Manager、Linux Secret Service、普通用户权限和 GUI 必须分别取得证据。普通编译 / 合成运行不自动授权创建、读取、删除凭据或修改 ACL。

缺工具链、依赖、权限、可用会话或出现输入漂移即停止对应步骤并报告，不联网补齐、不降级校验、不改变系统配置。清理只覆盖本批明确创建且已核对的路径，历史库、唯一 key 与其它项目环境保留；恢复 VM 原电源状态也需包含在具体操作范围中。本准备不关闭 P1-S05，不解除 PDF / 图片停止线。

## 2026-10-24 串行环境核对结果

项目所有者随后授权日常 Linux / Windows VM 的环境核对，并要求任何时刻最多运行一台 VM。该长期限制已同步至 `AGENTS.md` / `CLAUDE.md` 和[协作细则](../../governance/agent-collaboration.md#授权进程与远程状态)。本批仅盘点环境与回收报告，没有传输项目源码 / 依赖、安装工具、执行客体构建 / 测试或调用真实凭据 provider。

先由 UTM 原生界面确认日常 Debian 的外部 bundle 路径，避免误选与其共用历史 UUID 的未注册 `DependencyFrozen`；Windows 通过原生“在访达中显示”确认位于 UTM 默认 Documents。没有修改目录隐私权限、移动 bundle 或访问 CleanBase / 兄弟项目专用 VM。Windows 配置文件的直接读取仍受宿主隐私权限限制，不声明已完成配置字节摘要核对。

### 实际环境

| 项目 | Linux 日常测试机 | Windows 日常测试机 |
| --- | --- | --- |
| OS / 架构 | Debian 13，`aarch64`，内核 `6.12.101+deb13-arm64` | Windows 11 Pro build `26200`，系统 ARM64；agent 的 PowerShell 进程报告 AMD64，不能据此改写 Rust target |
| 文件系统 / 可用空间 | ext4，约 25.4 GiB | NTFS，约 21.0 GiB |
| Rust | Rust / Cargo `1.96.0`，host `aarch64-unknown-linux-gnu`，Clippy / rustfmt 均实际执行版本查询成功 | Rust / Cargo `1.96.0`，host `aarch64-pc-windows-msvc`，Clippy / rustfmt 均实际执行版本查询成功 |
| 原生工具 | GCC `14.2.0`、pkg-config `1.8.1`、CMake `3.31.6`、Ninja `1.12.1` 存在；Wayland / X11 / xkbcommon 开发包、Vulkan、Portal 与 gnome-keyring 已安装 | Build Tools `17.14.37614.0` 报告完整；ARM64 linker 文件版本 `14.44.35228.0`、SDK `10.0.26100.0` 的 ARM64 UM / UCRT 库存在；未执行链接验证 |
| 执行身份 | agent 为 root；另以既有普通账户核对 UID 1000、`CapEff=0`，同一 rustc 版本查询成功 | agent 为 SYSTEM、system integrity、管理员 token，`EnableLUA=0`；没有把它视为普通用户证据 |
| 桌面条件 | 普通账户无活动会话，用户 D-Bus socket 不存在；系统中存在 GNOME / Portal 进程不等于该用户会话可用 | 未发现 Explorer 会话，界面处于锁屏；未登录或调用 Credential Manager |

环境盘点只支持“已有工具可进入下一批编译验证”的判断，不证明完整依赖闭包可离线解析、当前桌面构建通过或真实 provider 可用。Linux 旧 P1-H05 源码、cache 和合成数据路径仍存在并保留；旧记录不升级为当前代码的验收结果。

### 结果回收、异常与收尾

- 每次启动前核对完整九台清单；仅 Linux 启动后执行其盘点，确认九台全部停止后才启动 Windows。Windows 运行期间 Linux 与其余七台均停止，最终再次确认九台全部 `stopped`。未并行启动、克隆、暂停替代关机或强制停止 VM。
- Linux 的直接 stdout 通道返回零退出码但无报告，未判为成功；改由本批专用临时目录保存报告，回收 JSON、nonce、实际退出码和错误流后确认完成。普通账户核对单独留证，未登录桌面或改变账户。
- Windows 首次请求因启动期间 guest agent 不可用而未执行；有限等待后文件通道响应且任务路径不存在，才执行盘点。首轮脚本因 PowerShell 5.1 对 `vswhere -utf8` 输出解码不一致而退出 1；只调整脚本进程内 UTF-8 编码，新目录中的 v2 报告与真实退出码 0 回收通过。旧失败材料保留，没有改系统编码或安装项。
- UTM 控制命令的零退出码、空 stdout 或文件暂未出现均不作为 guest 成功证据。Windows 清理回执首次回收时尚未出现，后续只读确认其已写出；未因此重跑删除。后续执行仍需等待完整结果与实际退出码。
- 两台仅生成本批盘点临时文件。Linux 精确删除六个已回收报告和空目录；Windows 校验四个回收文件的 SHA-256 后精确删除两个任务目录。清理回执回收后也已删除，并以文件通道明确的不存在结果复核；历史资料、工具链和既有凭据保留。Linux 配置前后 SHA-256 一致，不承诺 VM 磁盘逐字节恢复。
- Linux 正常关机完成。Windows 的 UTM `--request` 未让系统停止，保持其它 VM 全停，随后调用系统自身 `shutdown.exe /s /t 0` 正常关机，未使用 `/f` 或强制断电。最终完整清单确认全部停止。

本机离线 `./scripts/check-repo.sh` 通过仓库基线、fmt、locked Clippy 和 398 项测试（25 suites，0 failed，11 个父测试调用的 ignored helper）；结果文档补齐后另复核文本门禁和差异。探测脚本、原始报告、失败材料、清理回执和清单留本机忽略目录，不纳入 Git。

### 下一批范围

先在日常 Linux 的普通用户下准备任务专用离线输入与缓存，再执行当前源码的 fmt、locked Clippy、workspace 合成测试和默认 desktop 构建；其正常关机并确认全停后，才进入 Windows 同类批次。本轮环境核对结束时的缓存清点尚不等于完整可携带的离线包；随后已完成下述 Linux 输入封包，客体传输与运行仍待执行。

Windows 的 SYSTEM 通道不能承担普通用户 ACL 或用户凭据验收；不得隐式改变 UAC、创建账户或借用兄弟项目身份。真实 provider / GUI 还需单独准备普通用户桌面会话、独立合成库与唯一测试 slot。环境缺项、权限变更或新副本需求应按具体范围处理，不自动安装或扩大权限。本批不关闭 P1-S05，M01 与 PDF / 图片停止线保持。

## 2026-10-24 Linux 离线输入包与 ARM64 执行方案

项目所有者要求先提交环境核对与单台 VM 约束，再准备 Linux 离线输入和构建 / 合成测试方案。前批五份文档已提交为 `c30b310`；以下准备绑定该提交，未启动 VM、传输输入、执行客体命令或安装依赖。单台 VM 限制继续覆盖全机及其它项目。

### 输入封包与宿主验证

- 源码由 `c30b3108bb5d2b43c64f3a56e93015594130599f` 的 Git archive 导出，含 271 个受跟踪文件及既有 vendor patch；不含 `.git`、真实资料、历史验收库或本机配置。
- 从既有宿主缓存复制 `Cargo.lock` 中全部 444 份 registry archives，逐份 SHA-256 与 lockfile 一致；携带对应 403 个 crate 名称的 sparse index 缓存及官方 registry 配置，逐版本 index checksum 同样核对。没有下载、改依赖 / lockfile、写共享缓存或复制用户 credentials / Cargo 配置。
- 首次仅携带 Linux 可达闭包的 301 份 archives 时，隔离 offline metadata 仍要求 `accesskit_consumer 0.38.0` 而失败。保留该失败，并补齐同一锁文件全量 archives；没有扩大依赖图或联网回退。平台过滤不等于 Cargo 解析所需缓存的完整边界。
- 完整缓存使用空 HOME、独立 CARGO_HOME / target / TMPDIR 和直接调用的 Rust 1.96.0 工具链，在宿主分别通过 default / all-features 的 `cargo metadata --locked --offline --filter-platform aarch64-unknown-linux-gnu`，错误流为空；封包解到另一全新目录后，再次通过 all-features offline metadata。
- 成品 `linux-arm64-offline-c30b310.tar.gz` 为 78,771,462 bytes，SHA-256 为 `0c18e36f3e2dfc2bd4270bbfef46c0cab86c3c1329ba45d9f021b3ed8a39e3ce`。清单绑定 1,119 个 payload 文件的相对路径、长度、模式与 SHA-256；解包验证文件集合完全相符，拒绝绝对路径、父目录穿越、重复成员及链接 / 特殊文件。包、清单、操作单和失败 / 成功证据仅保存在本机忽略目录，未传输或发布。

以上证明当前宿主 Cargo 可使用独立输入离线解析目标依赖，不证明 Linux 编译、系统库链接、权限测试或 GUI 通过；缓存格式在客体 Rust 1.96.0 下仍需实际解析复核。

准备文档更新后的完整离线 `./scripts/check-repo.sh` 通过仓库基线、fmt、locked Clippy 和 398 项 Rust tests（25 suites，0 failed，11 个由父测试调用的 ignored helper）。首次沙箱内 P1-F17 的合成本地 TCP 绑定被拒；原失败日志保留，经权限流程在沙箱外重跑同一检查通过，未修改测试。该结果仍仅为 macOS 宿主证据。

### 下一批精确范围与命令

目标仅为已核对的日常 Debian 13 ARM64，排除 CleanBase、DependencyFrozen 和兄弟项目专用 VM。具体 UUID、bundle、全新任务根、包与清单摘要已写入本机操作单。预计启动 / 输入核对 5–10 分钟、首次编译与测试 20–40 分钟、回收 / 关机 5–10 分钟；超过 60 分钟先报告实际进度。执行前须取得该批启动、传输、任务目录写入、普通用户检查及正常关机范围授权。

1. 启动前完整清单必须全部 `stopped`，启动后只能目标运行，关机后再确认全停；在阶段转换时复核。其它 VM、未知状态、查询失败或关机超时均停止后续动作，不强停、不启动第二台排障。
2. 复核现有工具链、ext4、空间、全部 UID 非零与 `CapEff=0`。以既有普通用户建立不存在的私有任务根，上传后先核对包摘要、安全解包，再核对完整清单。禁止覆盖共享 Cargo / rustup 或历史 H05 目录；缺依赖、工具、权限或磁盘条件时停止，不自动安装。
3. 在任务源码目录运行下列命令。用 `env -i` 仅设置任务专用 HOME、CARGO_HOME、CARGO_TARGET_DIR、TMPDIR、固定工具链 PATH、`LC_ALL=C`、`CARGO_NET_OFFLINE=true`、`CARGO_BUILD_JOBS=2`、`RUST_TEST_THREADS=2`；不继承桌面 D-Bus、显示、代理或凭据环境。这是进程环境隔离，不声明操作系统网络沙箱。

```bash
cargo metadata --format-version 1 --locked --offline --filter-platform aarch64-unknown-linux-gnu
cargo metadata --format-version 1 --locked --offline --filter-platform aarch64-unknown-linux-gnu --all-features
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked --offline -- -D warnings
cargo test --workspace --all-targets --all-features --locked --offline
cargo build --locked --offline -p radishmemory-desktop
```

沿用现有 workspace 合成测试，覆盖 Linux 普通用户文件系统拒绝和父测试调用的 helper，不增加 `--ignored`。测试会在任务临时目录操作合成文件 / 权限并短暂绑定本地 TCP 端口；默认桌面产物仅构建，不启动或调用真实 Secret Service。既有 Linux CI 的数量仅作参考，实际通过、失败和 ignored 数量以本轮客体日志为准。

Git archive 没有 `.git`，而仓库检查器使用 `git ls-files`。因此宿主运行完整仓库基线，客体通过清单绑定源码并执行同一 fmt / Clippy / workspace test 命令及默认构建；不创建伪 Git 元数据，不宣称客体完整 `check-repo.sh` 通过。每步保存真实退出码、时间、stdout / stderr 和本轮 nonce；失败立即停止后续命令，UTM 返回 0、空 stdout 或缺失结果均不算成功。构建后记录二进制 ARM64 身份与摘要，并复核源码 / lockfile 未变。

结果回收验证后默认保留本批输入、target 和证据，报告实际占用；清理须另列精确范围，不能宽泛删除。正常关机后确认完整清单全停才结束，Windows 不在本批。真实 provider、普通用户桌面会话与 GUI 仍另批准备；P1-S05、M01 和 PDF / 图片停止线不变。

## 2026-10-24 Linux ARM64 离线构建与合成测试结果

项目所有者明确授权提交准备文档，并执行单台 Linux 的启动、输入传输、普通用户运行和正常关机。准备文档已提交为 `4eb5f32`；实际源码仍使用已冻结的 `c30b310` 输入包，两提交仅两份准备文档不同，全部非文档输入一致。本批未修改实现、依赖、lockfile 或系统配置，未启动 Windows。

### 输入与真实运行结果

客体重新核对 Debian 13 / `aarch64`、ext4、Rust / Cargo 1.96.0、rustfmt / Clippy。执行身份四个 UID 字段均为 1000、`CapEff=0`，初始可用空间约 25.4 GiB。通过 agent 传入的唯一输入文件交给该普通用户后，以其身份验证包 SHA-256、安全解包，并逐项确认 1,119 个文件的内容、长度和模式与冻结清单相符。没有使用客体共享 Cargo cache 或旧 H05 目录。

随后在全新任务 HOME / CARGO_HOME / target / TMPDIR 中，按前述方案以两个构建 job 和两个测试线程顺序执行；真实退出码均为 0，六步共约 3 分 22 秒。每步 stdout / stderr、起止时间、执行参数、身份及本轮 nonce 均已回收。

| 步骤 | 实际结果 |
| --- | --- |
| default / all-features 目标 metadata | 两次 `--locked --offline` 均通过，客体完整缓存可解析 |
| fmt | `cargo fmt --all --check` 通过 |
| Clippy | workspace、all-targets、all-features、locked offline 与 `-D warnings` 通过 |
| workspace 合成测试 | 25 suites，387 passed，0 failed，11 ignored |
| 默认 desktop 构建 | `cargo build --locked --offline -p radishmemory-desktop` 通过；仅构建，未启动 |

11 个 ignored 均为父测试调用的隔离 helper，没有跳过另行要求的 Linux 权限用例。三项 Linux 文件系统集成测试均实际通过：普通用户创建 / 读取权限撤回的失败关闭及恢复、FIFO 对象 / staging 拒绝、替换私有目录不继承旧打开能力。本批不把这些合成文件系统证据扩大为真实 Secret Service、桌面会话或 GUI 验收。

默认产物经 `file` / `readelf -h` 确认是 AArch64 ELF PIE，含 debug info、未 strip、动态链接，并非发布安装包。长度为 358,504,336 bytes，SHA-256 为 `3a03ca92d4ec0fc268589cb82a59f7307ead6cc7a2599f9bfcc835a7cc823a2c`。构建结束后 271 个源码文件逐项复验保持，包含 `Cargo.lock`；目标缓存 / target 的生成内容单独保留。没有把宿主 offline metadata 或历史 x86_64 CI 当作本批 ARM64 执行结果。

### 回收与单机收尾

UTM exec 通道仍会返回 0 且 stdout 为空，因此通过带 nonce 的客体结果、六步退出码和最终 `run-exit` 文件确认成功。证据归档回收后复算 SHA-256、验证成员路径与内容并独立重算测试数量；归档为 251,787 bytes，SHA-256 为 `5f3258f56e6d6b03a18cd0741d1aaed91818fb315071596b3c9dcd0086777328`。传输等待时只观察文件长度，没有重发包或重跑命令；不以空输出或传输返回码代替实际结果。

只启动已核对的日常 Debian。启动前、启动后、各阶段及运行期间每 45 秒的完整清单均复核单台约束，未启动第二台排障。回收后使用 UTM `--request` 正常关机，最终九台 VM 全部 `stopped`，未使用 force / kill；目标配置文件前后 SHA-256 一致，不宣称 VM 磁盘逐字节恢复。

按方案保留客体本批私有根内的输入、缓存、target、临时目录和证据，运行结束时约 5.03 GiB，剩余磁盘约 20.35 GiB；历史 H05、工具链及既有凭据未清理。宿主操作脚本、完整清单、日志、归档与回执留本机忽略目录，不纳入 Git。构建命令、监控及 VM 已结束；没有安装依赖、启用用户桌面、调用真实 provider 或写入 GitHub 等外部服务。

结果文档更新后的宿主完整离线 `./scripts/check-repo.sh` 通过仓库基线、fmt、locked Clippy 和 398 项测试（25 suites，0 failed，11 个隔离 helper）；记录补齐后另复核文本门禁和差异。此 macOS 检查与上述 Linux 客体结果分别保留，不合并计数。

下一步为 Windows ARM64 同类输入和执行身份方案；SYSTEM 通道仍不能承担普通用户 ACL 或用户凭据验收。Linux / Windows 的真实 provider 与 GUI 仍需独立准备和授权。P1-S05 不整体关闭，M01 与 PDF / 图片停止线保持。

## 2026-10-24 Windows ARM64 离线构建与合成测试结果

项目所有者授权提交 Linux 结果并完整推进 Windows 准备、执行、缺陷修复与复验，以及目标 VM 启动、传输、构建测试和正常关机；随后单独授权临时普通账户及本批目录 ACL。Linux 结果提交为 `da4cd4f`，本批源码与离线包均绑定该提交。未安装依赖、更新 lockfile、修改 UAC / 全局登录权限或调用真实凭据 provider。

### 输入与执行边界

- 复用已有 Rust / Cargo `1.96.0`、MSVC `14.44.35207` 与 Windows SDK `10.0.26100.0`，目标为 `aarch64-pc-windows-msvc`，系统为 Windows 11 Pro build `26200`、NTFS。agent 的 PowerShell 为 AMD64 进程，不改变 Rust 与实际产物的 ARM64 身份。
- 当前 271 个源码文件、全部 444 个 locked registry archives、403 个 sparse index 缓存及 registry 配置组成 1,119 项输入清单；仅复制现有缓存，没有联网下载。ZIP 为 79,158,772 bytes，SHA-256 为 `f7828b865f56ad483ac58b63dd965c69c39c51d41650e9a1d92a9d89d6e49255`。宿主隔离 cache 的 Windows 目标 metadata 通过后，客体重新核对归档、逐文件摘要、长度、路径和 reparse 边界。
- 常规批次在 SYSTEM 下运行，任务根 DACL 仅 SYSTEM / Administrators；使用独立 HOME、CARGO_HOME、target、临时目录，进程环境限定已有工具链及 SDK，`CARGO_NET_OFFLINE=true`、构建并行度与测试线程数均为 2。SYSTEM 结果不作为普通用户或用户凭据证据。
- 源码归档没有 `.git`，仓库级文档 / 治理检查仍在宿主执行；客体复用现有 Rust 检查命令并逐项核对源码清单，不创建假 Git 元数据或跳过检查冒充完整门禁。

### 实际结果与修复复验

| 检查 | 实际结果 |
| --- | --- |
| default / all-features 目标 metadata，`--locked --offline` | 两步退出 0 |
| `cargo fmt --all --check` | 退出 0 |
| workspace all-targets / all-features Clippy，locked / offline，`-D warnings` | 退出 0 |
| workspace 排除 Source Vault 的常规测试 | 22 suites，195 passed，0 failed，3 ignored |
| Source Vault 常规测试 | 3 suites，173 passed，0 failed，10 ignored |
| 默认 `radishmemory-desktop` locked / offline 构建 | 退出 0，ARM64 PE；仅构建，未启动 GUI |
| 显式 reparse / 非普通文件测试 | 使用既有 symlink 权限，1 passed，0 failed |
| 显式普通用户 ACL 撤回 / 恢复测试 | 非管理员、medium integrity，1 passed，0 failed |

常规两组合计 368 passed、13 ignored，其中 11 个为父测试调用的隔离 helper；其余两项已在本批按各自身份前提单独运行并通过，合计 370 项实际通过。没有批量启用所有 ignored 测试，没有把常规跳过项计作通过。常规八步运行约 5 分 12 秒，最终各步真实退出码均为 0。

本批先修正两处验收脚本问题：预检误将 `stddef.h` 归入 MSVC include，改按实际 SDK UCRT 与 MSVC 各自头文件核对；首次执行脚本在 PowerShell 5.1 下用空备份路径调用 `File.Replace` 保存状态失败，发生在 Cargo 启动前。保留原失败报告，使用显式备份路径做三次替换探针通过后，在新结果目录重新执行完整批次。后续运行与最终结果回收均通过，未修改产品源码或放宽断言。运行中部分日志暂不可读时仅保留读取失败，结束后回收完整日志，不以空输出或 UTM 通道退出 0 作为测试成功。

普通用户追加批次使用临时本地账户、仅 Users 组与随机临时密码，通过 `LogonUser` / `CreateProcessAsUser` 启动非交互进程，不加载 profile、不改变 UAC 或全局登录权限。启动前验证账户 SID、非管理员 token 和 medium integrity；子进程再次核对身份并证明控制目录写入被拒绝。只在本批 run 目录授予写权限，执行已冻结摘要的 `windows_filesystem` 测试二进制，验证创建 / 读取权限撤回后的失败关闭及恢复；测试与子进程退出码均为 0。随后删除临时账户、移除本批目录中的 SID 授权；独立审计确认账户与 profile 不存在、SID ACL 不残留、子进程及构建 / 测试进程已结束，UAC 保持原值。

默认 desktop 产物为 ARM64 PE（machine `0xAA64`），长度 36,832,768 bytes，SHA-256 为 `9b74a671bca32de4c57acc10e8a42486a398ba8a743833bbf3add04d40883bec`；它是 debug 构建，不是签名发行包。结束与收尾审计两次复核 271 个源码文件保持，包含 `Cargo.lock`。本批测试未发现需要修改产品实现的缺陷，该结论只覆盖上述范围。

### 证据与收尾

最终证据归档 205,295 bytes，SHA-256 为 `cb389e6037361d8c8fbc8d84968ac9561772840f5793943c5360a45bd5a24480`；宿主核对归档摘要、成员路径、运行 nonce、全部退出码、普通用户 / 清理回执，并从完整日志独立重算测试数。原始失败、脚本、完整清单和报告保存在本机忽略目录，不纳入 Git。

仅日常 Windows VM 启动；启动前、各阶段与构建监控均核对完整九台清单，其余八台始终停止。回收完成后调用 Windows `shutdown.exe /s /t 0` 正常关机，未使用 `/f` 或强制断电；最终完整清单确认九台全部停止。本批输入、缓存、target 与证据按方案保留：主要目录约 5.08 GiB，普通用户验收目录约 2.83 MiB，审计时磁盘剩余约 13.18 GiB；临时账户及授权已回收，不宣称 VM 磁盘字节或系统审计历史恢复原样。

结果文档更新后的宿主完整离线 `./scripts/check-repo.sh` 退出 0：仓库基线、fmt、locked Clippy 及 398 项测试通过（25 suites，0 failed，11 个父测试调用的隔离 helper）；补齐记录后复核文本门禁与差异。宿主 macOS 与 Windows 客体证据分别计数。

Windows / Linux 当前 ARM64 的离线默认构建与合成测试至此均已补齐；下一步准备两平台真实 provider / GUI 的普通用户会话、独立合成库、唯一测试 slot、具体操作和回收方案，凭据动作仍另行确认。P1-S05 不整体关闭，M01 与 PDF / 图片停止线保持。

## Windows / Linux 真实 provider 与 GUI 准备

2026-10-24 已提交上述 Windows 结果为 `6d164a8`，并按项目所有者要求完成[两平台执行方案](../phase1-windows-linux-provider-gui-plan.md)与本机合成材料准备。方案拟为两台 VM 各新建一个普通测试账户，绑定各自 profile / 唯一 slot，以两轮 GUI 和中间注销重登验证；明确精确凭据查询 / 创建 / 读取、正常退出后保留，以及另行批准的不可恢复清理。该准备未启动 VM、创建账户、传输材料、访问系统凭据或启动 GUI；实际账户 / 会话 / store 前提与凭据动作仍须执行前确认，全机单 VM 约束保持。

随后准备提交为 `41663d7` 并分别取得 Windows / Linux 精确执行授权。两平台各完成两轮 GUI、一次 Prepare、跨登录读取、五份精确导出与两条 lineage 删除；四个 GUI 退出 0，两个测试账号均已注销，完整九台 VM 清单全部停止。Linux 失效 default 按追加授权修复，GNOME schema 属性检查修正及用户解锁均保留独立回执。原始失败、交接异常、保留材料与未覆盖项见[本轮执行记录](../phase1-windows-linux-provider-gui-plan.md#2026-10-24-windows-真实执行结果)。
