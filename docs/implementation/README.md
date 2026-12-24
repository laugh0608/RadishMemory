# 实施专题与历史依据

[文档索引](../README.md) · [当前状态](../status/current.md) · [验收索引](../evaluation/README.md)

## 桌面与检索

- [版本化中文检索落地](phase1-chinese-recall.md)
- [桌面中文显示切片](phase1-desktop-chinese-display.md)
- [P1-S04 application 加密用例与生命周期](phase1-source-vault-application.md)
- [P1-S05 桌面加密宿主接入](phase1-source-vault-host.md)

## 来源、加密与维护

- [Source Vault portable crypto 落地记录](phase1-source-vault-portable-crypto.md)
- [Source Vault immutable object filesystem adapter](phase1-source-vault-filesystem.md)
- [Source Vault 独立 platform key provider 落地](phase1-source-vault-key-provider.md)
- [Source Vault 密钥初始化与 SQLite 事务协调](phase1-source-vault-key-bootstrap.md)
- [Source Vault 正文迁移与恢复](phase1-source-vault-body-migration.md)
- [Source Vault 加密 capture 协调](phase1-source-vault-capture.md)
- [Source Vault inventory reconciliation](phase1-source-vault-reconciliation.md)
- [capture 显式放弃与 orphan retirement](phase1-source-vault-abandonment.md)
- [object-backed verify / rebuild](phase1-source-vault-maintenance.md)
- [object-backed 删除执行](phase1-source-vault-deletion.md)
- [P1-S04 历史删除请求迁移兼容](phase1-source-vault-legacy-deletion.md)
- [P1-S04 加密资料库读取切片](phase1-source-vault-reader.md)

## 依赖与分发

- [Rust 依赖基线](m0-rust-dependency-baseline.md)
- [第三方 notices 与条件平台依赖复核](phase1-third-party-notices.md)
- [桌面宿主依赖评审](phase1-desktop-dependency-review.md)
- [加密 Source Vault 依赖与密码套件评审](phase1-encrypted-source-vault-dependency-review.md)

## 首批桌面宿主验收

- [macOS 桌面宿主交互验收](phase1-macos-host-acceptance.md)
- [Windows 桌面宿主交互验收](phase1-windows-host-acceptance.md)
- [Linux 桌面宿主交互验收](phase1-linux-host-acceptance.md)

## 历史审阅与实测

- [2026-09-05 项目审阅记录](2026-09-05-project-review.md)
- [Source Vault platform provider 隔离预检](2026-09-15-source-vault-provider-preflight.md)
- [2026-10-06 至 10-13 加密宿主与凭据观察](2026-10-13-encrypted-host.md)
- [2026-10-28 至 11-02 中文检索成本与优化记录](2026-11-02-recall-cost.md)
