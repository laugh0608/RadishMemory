---
maintenance: frozen
---

# 2026-12-24 · SF08 对象定位分叉与 SF05 并发导出

在 macOS ARM64 上用 `abba91a` 加本批测试、Rust 1.96.0 和锁定依赖离线运行。全部使用隔离合成库和测试凭据。[定向命令](../replay.md#sf08-sf05)对应下列两组应用验证及原有导出器单测。

按[当前验证入口](../../status/current.md#当前验证入口)执行的全仓 Rust 回归通过 558 条、忽略 16 条。桌面、Source Vault、应用三包复跑通过 408 条、忽略 15 条。两轮启动后进一步收紧应用测试，将写锁检查提前至应用句柄释放前，并要求子进程明确报告指定用例通过。最终应用包另跑通过 60 条、忽略 4 条，file-entry 默认配置另跑通过 13 条。各轮零失败，覆盖重叠，数量不累加。

锁定构建、格式、Clippy、66 条检查器测试与 M0 合成场景通过。复核应用与桌面的常规依赖图，均未启用 `acceptance-test-support`，`Cargo.lock` 未变。

<a id="sf08"></a>

## SF08 对象定位分叉

先核对[引用表约束](../../../crates/radishmemory-sqlite/migrations/0008_source_vault_objects.sql)。[测试连接](../../../crates/radishmemory-application/src/encrypted/tests/locators.rs)显式开启并回读外键开关。v8 迁移库有一个来源，通过应用再采集一条独立来源后进入 v9。对每次写入逐项检查 SQLite 扩展错误码。

| 尝试写入 | v8 | v9 | 拒绝原因 |
| --- | --- | --- | --- |
| 为同一来源再插入引用 | 1 | 1 | 主键冲突 |
| 单独将定位或尝试 ID 换为未登记值 | 2 | 2 | 复合外键不匹配 |
| 第二个来源单独复用第一个的定位或尝试 ID | — | 2 | 唯一约束冲突 |

8 次写入均被拒绝，原引用不变，外键检查无异常。重开后分别验证 1、2 个对象，所有来源仍可读，受管文件名和字节未变。

再分别在已打开的三个 v8 库构造下表状态。每组都保留外部输入，外键检查仍通过。

| 故障 | 观察 |
| --- | --- |
| 正常引用和原对象仍在，另一个格式合法的文件名下有相同密文字节 | `AttemptMismatch`。多出的副本没有登记。仅由测试移出这份副本后，重开读回原文并验证 1 个对象 |
| 仅移除引用，保留尝试和文件 | `InvalidStoredData / CaptureStateMismatch`。七次拒绝均未加载密钥 |
| 同一事务内改指引用和尝试，并将文件改为相应名称 | `InvalidLocator`。三列关联成立，定位与来源版本的元数据不符 |

每组逐次检查[重新打开、读取、列举、检索、导出、验证和重建](../../../crates/radishmemory-application/src/encrypted/tests.rs)。21 次均返回不可重试的 `SourceVault` 错误，错误链未出现所查正文、身份和目录标记。每次返回后，数据库主文件、受管对象路径和字节、外部输入均保持故障注入后的状态，暂存和导出目录为空，未创建替代密钥。每组结束时独立进程能取得写锁并回滚。

<a id="sf05"></a>

## SF05 并发占用导出目标

[两个线程](../../../crates/radishmemory-application/src/encrypted/tests/export_race.rs)各自使用一个已迁移的 v8 库，移除外部输入。两份正文不同，均含 BOM、CRLF 和组合 Unicode。两个请求来自同一组通过校验的目标和许可目录。初始目标不存在，目录中另有一个无关文件。

应用测试通过 file-entry 已有的 `acceptance-test-support` 启用[一次性同步](../../../crates/radishmemory-file-entry/src/publication_test.rs)。两方均须完成临时文件写入、刷盘、原字节校验、目标复查和临时文件身份检查，才可调用[实际的硬链接发布](../../../crates/radishmemory-file-entry/src/lib.rs)。等待对方超时或跳过同步点均使测试失败。

连续单跑 12 次，每次均满足以下条件。

- 恰有一方成功，回执的来源、命名空间、版本链、版本、媒体类型、长度和摘要与该方输入相符。目标逐字节等于成功方正文。无关文件不变，目录仅有这两份文件。
- 另一方在 `ExportSource` 返回 `FileEntry / FileEntryRejected`，原因是 `DestinationRejected / DestinationExists`，不可重试。错误链未出现所查标记和目标文件名。
- 双方各加载一次密钥。导出返回且应用句柄仍存活时，独立子进程均可执行 `BEGIN IMMEDIATE` 和 `ROLLBACK`。两库主文件和对象快照未变，重开仍能读回各自原文。

<a id="limits"></a>

## 证据边界

- SF08 分开验证写入约束与可落盘的异常。额外副本不构成第二个合法引用。未逐版复验 v10–v12，未模拟断电。
- SF05 只验证同进程、独立库、两个线程竞争同一路径。子进程仅检查锁释放。未要求固定赢家，也未据此认定跨进程竞争或其他文件系统具有相同结果。
- 本批未执行 Windows、Linux、真实凭据、窗口或 CI 聚合验收。[P1-S05](../source-vault-matrix.md#s05) 继续开放。
