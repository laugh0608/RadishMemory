---
maintenance: living
---

# Phase 1 第三方 notices 与条件平台依赖复核

平台证据与依赖口径复核于 2026-12-24。

状态：`Accepted — P1-H05 distribution inventory gate complete; P1-S03a expansion reviewed; P1-S03c-2 expansion reviewed`

范围：复核 `radishmemory-desktop` 与独立 `radishmemory-source-vault` 在三个 ARM64 目标上的 locked normal / build 依赖、可分发许可证文本、默认字体、bundled SQLite 和操作系统条件依赖。desktop 根已有三平台真实宿主证据；P1-S03a 只增加 portable crypto 静态依赖图和本地合成测试，不把该证据外推为新的远程 CI 或平台 key-store 行为。P1-S03c-2 加入平台 provider，后续显式加密入口已有[三平台限定运行证据](../evaluation/source-vault-matrix.md#s05)。本文不授权签名、打包、发布、真实个人资料、PDF / OCR、向量、模型、网络或同步，也不把单个测试环境外推为所有平台版本和驱动组合。

## 可复现清单

根目录 [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md) 由 `scripts/generate-third-party-notices.py` 从以下三个 `cargo metadata --locked --filter-platform` 图生成：

| 目标 | 清单条目 | 已有运行证据 |
| --- | ---: | --- |
| `aarch64-apple-darwin` | 222 | desktop：macOS AppKit 可见窗口与 open / save panel；Source Vault：macOS filesystem 合成测试、provider 正常链路与单次刷新拒绝 |
| `aarch64-unknown-linux-gnu` | 301 | desktop：Debian ARM64 / GNOME Wayland 的 XDG Portal / GTK picker；Source Vault：ext4 普通用户 filesystem 验收；普通用户 provider / GUI 正常链路 |
| `aarch64-pc-windows-msvc` | 214 | desktop：Windows 11 ARM64 的 native dialog、重开与 ACL；Source Vault：NTFS 提升权限 / 普通用户 filesystem 验收、普通用户 provider / GUI 正常链路 |

三个图合并后为 366 个唯一第三方 package：365 个 crates.io package 有 `Cargo.lock` checksum，`windows-native-keyring-store 1.1.0` 使用经批准的本地可见性补丁，记录原 archive 与受审阅逐文件 provenance 摘要；全部保留上游声明许可证，没有 Git dependency、缺失许可证、未审查 source 或需要另行合并的 top-level `NOTICE` 文件。清单记录完整来源摘要、平台成员关系、upstream / author attribution、原始 license expression 与选定 distribution basis；当前 inventory SHA-256 为 `cbfe990725226152442d4fc7bf917ed728edf4bbd13ed3cebc5d4331479d37a1`。补丁前的历史摘要为 `fc17c7a1f4f93e93761c8668beb988fa83290fbbc81ef592f0ab0efe60692bf3`。

生成器从第一方 `radishmemory-desktop` 与 `radishmemory-source-vault` 两个分发根沿 normal / build edge 取并集，排除纯 dev dependency 和不可达的其它 lockfile 条目。`--check` 会重新解析三个目标图并逐字节比较生成物；新增 source、缺失 checksum / license、未知 license expression 或清单漂移均失败关闭。完整 lockfile 当前是 445 个第三方 package 的供应链上限，不应与 366 个三目标可达并集混写。P1-H05 收口时只有 desktop 根，历史并集为 333；P1-S03a 的 11 个新 package 使当时分发清单扩大到 344，但不改变既有宿主交互结论。

唯一非 registry 第三方例外是 [受摘要约束的 Windows keyring 补丁](../../third_party/vendor/README.md)。生成器在解析图前验证固定 provenance 摘要、全部 source / license 原字节和精确文件集合，拒绝 symlink；只接纳该 package / version / manifest path。未知第三方 path 不再被 `source=None` 分支静默漏列。文本检查对这一原发布副本保留 CRLF 与空白，以原字节摘要约束替代格式重写；第一方门禁不变。

P1-S03b 的 Windows file identity adapter 复用已有 `windows-sys 0.61.2` / `windows-link 0.2.1`；该批重新生成三目标 notices 后仍是相同 344 项与相同 inventory digest，没有遗漏新的独立分发根。两个 crate 的来源、版本和 MIT distribution basis 保持原记录；新增的是第一方隔离 FFI 与 Source Vault 到已在清单中的 Windows binding 的依赖边，不能把 portable crypto 本身无 FFI 的历史描述扩展到这个 adapter。安全不变量与维护风险见 [Rust 依赖基线](m0-rust-dependency-baseline.md)。

P1-S03c-2 在历史 344 个唯一 crates.io package 上增加 22 项，没有旧版本漂移；MIT 文本、checksum 与条件 feature 已复核。两个补充直接依赖只改变依赖边，没有扩大预检的 package / feature 集合，见[隔离预检](2026-09-15-source-vault-provider-preflight.md)和[provider 落地](phase1-source-vault-key-provider.md)。生成器使用 metadata 的保守 feature 并集，平台标记不能直接等同于该目标实际编译树；目标实际增量另由 Cargo tree 复验，未改动生成器缩减 notices。

## License option 与人工复核

- 多数 `MIT OR Apache-2.0` 及等价顺序 / 分隔写法选择 MIT；`self_cell` 的 `Apache-2.0 OR GPL-2.0-only` 选择 Apache-2.0，`moxcms` / `pxfm` 的 BSD / Apache 选项选择 Apache-2.0。因此当前 distribution basis 没有选择 GPL / LGPL 分支，也没有用 OR 表达式掩盖实际选择。
- `dpi` 明确声明 `Apache-2.0 AND MIT`，两份文本均保留；`option-ext` 保持 MPL-2.0，未来 binary package 还必须告知接收者如何按 MPL-2.0 以合理方式取得该 Covered Software 的对应 Source Code Form；`unicode-ident` 使用 `MIT AND Unicode-3.0`；`clipboard-win` / `error-code` 保持 BSL-1.0；`libloading` 保持 ISC；`foldhash` / `zlib-rs` 保持 Zlib。
- `epaint_default_fonts` 使用 `MIT AND OFL-1.1 AND Ubuntu-font-1.0`。除通用文本外，[字体专用 notices](../../third_party/licenses/epaint-default-fonts-notices.txt)保留 Hack / Source Foundry、DejaVu public-domain、Bitstream Vera reserved font names 和 John Slegers emoji font notice；Noto Emoji 与 Ubuntu Light 分别对应 OFL-1.1 和 Ubuntu Font Licence 1.0。
- `libsqlite3-sys 0.38.2` Rust wrapper 依清单使用 MIT；启用 `bundled` feature 编译的 SQLite `3.53.2` 是独立 public-domain material，[dedication](../../third_party/licenses/SQLite-public-domain.txt)没有被误写成 RadishMemory 自身许可证。
- P1-S03a 新增的 `aead`、`aead-stream`、`chacha20`、`chacha20poly1305`、`cipher`、`cmov`、`ctutils`、`inout`、`poly1305`、`universal-hash` 与 `zeroize` 均声明 `MIT OR Apache-2.0` 或等价顺序，本项目沿用 MIT distribution basis。它们没有新增 license identifier、专用 NOTICE、build script、proc macro、native `links`、OpenSSL、FFI、网络 client 或 async runtime。
- [许可证文本目录](../../third_party/licenses/README.md)包含实际选中的 Apache-2.0、MIT、MPL-2.0、OFL-1.1、Ubuntu-font-1.0、Unicode-3.0、BSL-1.0、ISC 与 Zlib 全文。表中 author / upstream attribution 与专用 notices 一起承载对应版权来源；选项选择不重新许可上游代码，也不改变根 `LICENSE` 的 source-available 条款。

## 条件平台依赖清单

以下组件由操作系统、桌面会话或图形驱动提供，不是 Cargo 打包的 Rust crate。发行说明必须按目标保留这些条件，不能把三平台任一实测结果写成无条件保证。

| 条件面 | macOS | Windows | Linux |
| --- | --- | --- | --- |
| 窗口与事件 | AppKit / Cocoa；系统窗口、事件、剪贴板和 accessibility API | Win32 windowing、剪贴板与 UI Automation / AccessKit | Wayland 与 X11 client 面均编译；运行时取决于会话和 compositor |
| 文件选择 | `rfd` 调用 AppKit open / save panel | `rfd` 调用 COM / Windows Shell native open / save dialog | 首选 XDG Desktop Portal over session D-Bus，依赖可用 portal backend；失败路径可能调用外部 Zenity |
| 应用数据目录 | Standard Directory 规则 | Known Folder API 与目录继承 ACL | XDG base directory 规则与 Unix mode / ACL |
| GPU | `wgpu` Metal backend | `wgpu` 的 DX12 / Vulkan / GLES 条件 backend，最终可用性由驱动决定 | `wgpu` 的 Vulkan / GLES 条件 backend，最终可用性由驱动和 display stack 决定 |
| 设备本地 KEK（显式对象加密入口） | User-domain legacy Keychain / Security framework | 当前用户 Local Credential Manager | session D-Bus 与可用的 Secret Service default collection；无 plaintext / session collection fallback |
| 辅助功能 / IPC | 系统 accessibility API | UI Automation / COM | AT-SPI / D-Bus 条件面 |

Linux 发行环境必须提供可工作的 XDG Desktop Portal 及与桌面匹配的 backend；如果承诺 Zenity fallback，还必须把 Zenity 作为外部运行依赖明确声明并测试。当前 Debian / GNOME Wayland 实测 portal active 且没有 Zenity 进程，这只排除了该次运行进入 fallback，不能删除 fallback 的分发说明。Wayland / X11、Vulkan / GLES 同样是编译与运行条件，不代表每条 backend 都在本批逐一执行。

Windows desktop 宿主证据来自 elevated ARM64 Developer Prompt，确认测试数据目录没有 `Everyone` / `BUILTIN\\Users` ACE，但 owner 是 `Administrators`；正式非提权安装仍须单独复核 owner 和安装器是否随包携带 notices。P1-S03b 独立 Source Vault adapter 后续补齐 Windows ARM64 / NTFS 普通用户与 ACL 验收，详见 [filesystem 记录](phase1-source-vault-filesystem.md)，不将该结果外推为 desktop 安装器 owner 验收。macOS 当前是未签名本机构建；签名、notarization、sandbox entitlement 和发行包内容不在本门禁内。

## 结论与持续门禁

P1-H05 所需的三平台真实宿主交互、当批 `wgpu` 图三平台 CI、可复现 target-specific crate inventory、license option、完整文本、字体 / SQLite notices 与系统条件依赖已全部形成可审查证据，因此 P1-H05 gate 完成。P1-S03a 后续扩大到两个分发根的 344 项 inventory；P1-S03c-2 再扩大到当前 366 项，均已复核并由生成器守护；该清单本身只覆盖分发依赖，不代替平台 key-store 或 object adapter 的实现与运行证据；后者以对应落地记录为准。

这不等于已有发行包或 production deployment：任何 installer / DMG / archive 必须实际携带 `THIRD_PARTY_NOTICES.md`、`third_party/licenses/` 及随包字体在 `third_party/fonts/` 中的许可证 / 版权来源记录，并在发布前验证包内容、目标架构、签名链、非提权数据 owner、平台最低版本和对应 native backend。后续依赖、feature、target、字体资产或 `Cargo.lock` 发生变化时，必须重新生成、人工复核并更新本页；检查器不会把未知表达式自动归为宽松许可证。

## P1-S04a 协调连线复核

Source Vault 增加现有 SQLite 第一方依赖和测试用 `rusqlite` 后，重新生成 notices：Cargo.lock SHA-256 更新为 `b4efc35519a91c33eca592251116f9434f8aaa3baa3e293fba3c9dea1fc1b698`；两个分发根的三目标 inventory 保持 366 项及既有 inventory digest。没有新增第三方条目、license option、版本或目标 feature。

## P1-S04 加密 capture 连线复核（2026-09-26）

Source Vault 直接复用已传递可达的 core 后，Cargo 离线更新 lockfile 仅新增该第一方依赖边；重新生成 notices，只有 Cargo.lock SHA-256 更新为 `c690188bcb1f53bc49e5cc854250de8e0e8f608d019c8fd9dbea79c4095d3a57`。第三方 package、版本、feature、license option 和 inventory digest 均未变；三目标数量仍为 222 / 301 / 214，并集 366 项。不据此宣称新协调代码已通过 Windows / Linux 编译或运行。

## P1-S04 认证读取 / 导出测试连线复核（2026-09-26）

经批准仅增加 Source Vault → file-entry 的第一方 dev-dependency，Cargo 离线解析不改变 453 个 package 的 name / version / source / checksum 集合。生成器更新 notices 后，只有 Cargo.lock SHA-256 变为 `842cb554e10292c655feb0acddeb055650c781c6219f734b6c1f94a58aa9301f`；reviewed inventory digest、366 项清单、三目标数量 222 / 301 / 214 和所有 license option 保持不变。production 依赖图不新增 file-entry 连线；本次静态图复核不替代 Windows / Linux 编译或运行。

## Windows provider 可见性补丁复核（2026-10-01）

修复 PR #4 的 E0603：从经 checksum 核验的 `windows-native-keyring-store 1.1.0` 发布 archive 保留 11 个编译 / 归属文件，仅修改 `src/cred.rs` 的 `Cred` 可见性。没有增加第三方版本、feature、build script 或原生调用。选择 MIT 分发并保留两份原许可证全文，原始 archive、逐文件摘要与补丁见 vendor 记录。完整 lockfile 保持 453 个 package，只有该包的 source / checksum 变为 Cargo path 表示；notices 仍为 366 项，三目标数量 222 / 301 / 214。

Windows 补丁批次结束时的 Cargo.lock SHA-256 为 `93532ce597bb17b0ca879442685e7b1bd88dfb9fcc17b63ca866dc9b3eb4b195`，inventory digest 变为上述当前值，因为该项明确记录原 archive 与补丁 provenance 两个摘要，不伪装成原 registry checksum。生成器与回归测试覆盖源文件 / provenance 漂移、缺失 / 新增文件、symlink、补丁不漏列及未知 path 拒绝。三平台 locked 构建与合成测试由 PR #4 的候选 head checks 复验；这一证据仍不覆盖真实 key store 或宿主交互。

## P1-S04 application 读取连线复核（2026-10-01）

经批准增加 application → Source Vault runtime 连线及既有 `rusqlite` 测试连线，重新生成 notices 后只有 Cargo.lock SHA-256 更新为 `1fe94baa871ab18322fba1cdf553473e4b0323dc0ca193b0c457746013919cdf`；366 项并集、三目标数量 222 / 301 / 214、reviewed inventory digest 和 license option 均不变。desktop 的传递构建可达面扩大至已有 Source Vault 依赖，但没有新第三方包、版本或分发许可证。合成 feature 仅由 application dev-dependency 启用；真实 key store 与 Windows / Linux 本批运行未验收。

## P1-S05 desktop 连线复核（2026-10-01）

`6a413f8` 按批准范围增加 desktop → Source Vault、desktop → `log =0.4.34` 直接依赖边，以及仅测试启用的 Source Vault `acceptance-test-support`。Cargo 离线解析后 453 个 package 的 name / version / source / checksum 集合未变；两个分发根的并集仍为 366 项，三目标数量仍为 222 / 301 / 214，reviewed inventory digest 保持 `cbfe990725226152442d4fc7bf917ed728edf4bbd13ed3cebc5d4331479d37a1`。notices 仅将 lockfile 摘要更新为 `a7d45a3df916f76fe0e1c7dcaf5e976c0e78cc471547ef36206e2ce162f3caf0`，没有新第三方版本、license option 或分发资产。默认 runtime 图不启用合成 provider；日志抑制与未完成的原生验收见[宿主记录](phase1-source-vault-host.md)。

## 桌面中文字体分发复核（2026-10-28）

项目所有者在本任务确认新增 `Noto Sans SC Regular 2.004` 原始 OTF 的范围：`8,331,336` bytes（约 `7.95 MiB`），SIL OFL-1.1，保留 Adobe 2014–2021 版权、原许可证与固定上游来源。具体 commit、字体 / 许可证摘要及字形边界见[字体来源记录](../../third_party/fonts/noto-sans-sc/README.md)和[显示切片](phase1-desktop-chinese-display.md)。不改写或裁剪上游字体；不复制系统字体。

该非 Cargo 资产由现有 notices 生成器的受审阅文件摘要映射核验，并列入 Additional bundled material。缺失或漂移的字体、许可证、版权来源记录均拒绝，直接文件 symlink 也拒绝；测试覆盖这些负向边界。原有默认字体及许可证保留，新的许可证全文使用上游原字节，不用通用 OFL 文本代替字体归属。

Cargo manifest / lockfile 没有变化，两个分发根的三目标 package 数量、inventory digest 与 lockfile digest 保持原值；字体字节在 `REVIEWED_FILE_SHA256` 中单独固定，不能误算为新增 crate。三个平台使用同一内嵌字体初始化代码；本机 headless 字形 / 排版证据不等同于三平台原生 GUI 或发行包验收。
