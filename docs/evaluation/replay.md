---
maintenance: living
---

# 桌面资料库定向复验

自 `a42c07f` 起，application、core、sqlite、source-vault 各用一个 `integration` 目标。原文件名现在是模块名。以下命令在仓库根运行，使用锁定工具链和已有缓存。历史记录中的命令、测试数量和耗时只对应原构建。

## Q01 固定语料、独立候选和格式切换

分别验证评分逻辑、正式入口、独立实验和兼容性。旧版在 `q01_candidates` 和 `q01_search` 中分别引入同一份[评分测试](../../crates/radishmemory-application/tests/q01/metrics.rs)。[现行入口](../../crates/radishmemory-application/tests/integration.rs)只引入一次，须单独选择 `q01_metrics::`。逐条检查用例名称、实际执行数和失败数。零项、全部过滤或仅列出用例均不能判通过。

```sh
cargo test --locked --offline -p radishmemory-application --test integration q01_metrics::
cargo test --locked --offline -p radishmemory-application --test integration q01_search:: -- --nocapture
cargo test --locked --offline -p radishmemory-application --test integration q01_candidates:: -- --nocapture
cargo test --locked --offline -p radishmemory-application --test integration q01_upgrade:: -- --nocapture
```

固定语料见[中文基线](phase1-chinese-retrieval-baseline.md)。[同库分行反例](phase1-chinese-retrieval-candidates.md#role-mixed)是独立离屏观察，不能从上述结果推断自由表达效果。

## Q01 单条部分匹配与自主改词

[桌面离屏回归](../../apps/radishmemory-desktop/src/ui/search_revision_tests.rs)覆盖手动选词、用户提交、保留筛选、引用与原文版本，以及重复词和未提交输入。核对两条测试实际执行。[卡片选词对照](records/2026-12-24-query-revision.md#interaction)是独立实验。

```sh
cargo test --locked --offline -p radishmemory-desktop --lib ui::search_revision_tests::
```

## Q04 正确性与成本

先核对[规模样本](../../crates/radishmemory-application/tests/q04/corpus.rs)的数量、字节分布与查询标记，再跑小规模多版本回归。成本测量使用独立合成目录，按原[成本协议](../implementation/2026-11-02-recall-cost.md#2026-11-02-分阶段读取成本)和[规模预算](phase1-local-library-scale.md#macos-finite-q04-budget)固定环境、样本与统计方法。

```sh
cargo test --locked --offline -p radishmemory-application --test integration q04_corpus::
cargo test --locked --offline -p radishmemory-application --test integration q04_cost::
```

以下三项依次为 32 份长文、100 来源混合版本、标题检索对照。按需单项串行执行，先在每条命令末尾追加 `--list`，核对只选中预期的一项，再去掉 `--list` 测量。若省略模块筛选，会把不同样本的测量混在一起。

```sh
cargo test --release --locked --offline -p radishmemory-application --test integration q01_cost::q01_long_documents_measure_storage_upgrade_and_authenticated_query_cost -- --ignored --exact --nocapture --test-threads=1
cargo test --release --locked --offline -p radishmemory-application --test integration q04_cost::q04_hundred_sources_mixed_sizes_and_versions_release_baseline -- --ignored --exact --nocapture --test-threads=1
cargo test --release --locked --offline -p radishmemory-application --test integration q04_cost::q04_hundred_sources_title_search_release_comparison -- --ignored --exact --nocapture --test-threads=1
```

<a id="q05-eligibility"></a>

## Q05 资料检索的资格与候选

先核对[文件库最终结果](../../crates/radishmemory-sqlite/tests/local_search.rs)的 1 条集成测试，再核对[资格表和截断前候选](../../crates/radishmemory-sqlite/src/derived_index/eligibility_tests.rs)的 4 条库测试。核对实际执行数，不能以零项、空结果或 M0 常量代替[同库对照](records/2026-12-24-search-eligibility.md#matrix)。

```sh
cargo test --locked --offline -p radishmemory-sqlite --test integration local_search::partial_source_ranking_respects_visibility_before_top_k_without_changing_local_search -- --exact
cargo test --locked --offline -p radishmemory-sqlite --lib derived_index::eligibility_tests::
```

<a id="s05-offline"></a>

## P1-S05 受管对象与凭据失败

以下命令仅使用隔离合成库。按[离线验收记录](records/2026-12-24-source-vault-offline.md)核对凭据失败位置、字段损坏时的错误链、存储状态、恢复后的原请求和删除回执。第二、三条各选中 1 条测试，第一条也覆盖下文的 SF18、SF08、SF05 和 SF02，需要允许本机回环临时端口。加入 SF02 后在 macOS 上通过 39 条，另有 1 条子进程入口由父测试调用。符号链接导出用例只在 Unix 编译。不要用 `--include-ignored` 启动辅助进程。

```sh
cargo test --locked --offline -p radishmemory-application --lib encrypted::tests::
cargo test --locked --offline -p radishmemory-desktop --lib worker::tests::update_key_failures_distinguish_preparation_capture_and_committed_refresh -- --exact
cargo test --locked --offline -p radishmemory-source-vault --lib filesystem::tests::publication_faults_keep_prepared_capture_and_unrelated_source_intact -- --exact
```

本地包级检查和三平台宿主验收分别见[当前验证入口](../status/current.md#当前验证入口)和[平台矩阵](source-vault-matrix.md#s05)。

<a id="sf18"></a>

## SF18 不可信 Markdown 与诊断

按[本批记录](records/2026-12-24-untrusted-markdown.md)检查应用回执、子进程输出和组件诊断。前两条各在隔离目录创建合成资料，短时监听 `127.0.0.1` 的随机端口。各自先建立并接收一次本机正对照连接，再让样本的链接与图片指向该地址。环境不允许时标注受阻，不能把未运行记为零连接。第二、三条由父测试分别启动隔离子进程，勿直接运行被忽略的辅助入口。

```sh
cargo test --locked --offline -p radishmemory-application --lib encrypted::tests::untrusted_markdown_stays_data_through_encrypted_reopen_and_deletion -- --exact
cargo test --locked --offline -p radishmemory-desktop --lib worker::tests::untrusted_markdown_keeps_encrypted_worker_output_bounded -- --exact
cargo test --locked --offline -p radishmemory-desktop --lib logging::
cargo test --locked --offline -p radishmemory-source-vault --lib filesystem::tests::all_debug_and_io_errors_redact_paths_identity_plaintext_and_secrets -- --exact
cargo test --locked --offline -p radishmemory-source-vault --lib crypto::
```

在本批 macOS ARM64 上前四条各通过 1 条，第三条另有 1 条子进程入口按配置忽略。最后一条通过 8 条，包含 `debug_output_never_contains_key_nonce_tag_or_ciphertext_bytes`。桌面测试的输出检查对应当前锁定的 Rust 测试框架。

<a id="sf08-sf05"></a>

## SF08 对象定位分叉与 SF05 并发导出

按[验收记录](records/2026-12-24-object-locators-and-export.md)依次核对引用约束、三组可落盘异常、两个加密库竞争同一目标及原有导出器单测。每条命令在本批 macOS ARM64 上各选中并通过 1 条。第三条要求临时目录支持硬链接，双方都须到达发布点。第二、三条由父用例启动独立子进程检查数据库写锁。

```sh
cargo test --locked --offline -p radishmemory-application --lib encrypted::tests::conflicting_object_references_are_rejected_by_the_store -- --exact
cargo test --locked --offline -p radishmemory-application --lib encrypted::tests::ambiguous_object_locations_block_reads_export_and_maintenance -- --exact
cargo test --locked --offline -p radishmemory-application --lib encrypted::tests::competing_encrypted_exports_publish_exactly_one_complete_original -- --exact
cargo test --locked --offline -p radishmemory-file-entry --lib tests::p1_f16_publication_race_never_overwrites_target_and_cleans_task_file -- --exact
```

<a id="sf02"></a>

## SF02 同摘要来源的治理独立性

按[本批记录](records/2026-12-24-source-governance.md)核对两组来源、授权矩阵、保留期边界和两个删除方向。第一条在四个隔离库中各运行一个场景，第二条复验共用回执检查在多版本和依赖记忆下的结果。第三条复验引用约束。三条命令在本批 macOS ARM64 上分别通过 4、2、1 条，均无忽略。

```sh
cargo test --locked --offline -p radishmemory-application --lib encrypted::tests::governance::
cargo test --locked --offline -p radishmemory-application --lib encrypted::tests::memory_deletion::
cargo test --locked --offline -p radishmemory-application --lib encrypted::tests::conflicting_object_references_are_rejected_by_the_store -- --exact
```

<a id="sf10"></a>

## SF10 暂存、同步与发布失败

第一条从采集协调器发起请求，按[12 组现场](records/2026-12-24-publication-failures.md#matrix)核对三个目录同步点、其余发布步骤及部分写入。第二条独立核对文件系统的 11 个检查点。另复跑[首批离线验收](#s05-offline)第三条，保留预先准备待提交记录的四组对照。三条在本批 macOS ARM64 上分别通过 3、1、1 条，均无忽略。使用支持硬链接的临时目录，无需耗尽磁盘空间或更改系统权限。

```sh
cargo test --locked --offline -p radishmemory-source-vault --lib filesystem::capture_faults::
cargo test --locked --offline -p radishmemory-source-vault --lib filesystem::tests::every_interrupted_publication_has_explicit_exact_attempt_state_after_reopen -- --exact
```

## Windows 对象目录

只在对应的 Windows 目标使用。第一项验证目录句柄，第二项需要当次获准的符号链接创建权限和隔离环境。普通账户 ACL 变更另按[文件系统记录](../implementation/phase1-source-vault-filesystem.md)单独准备和授权。不得用整组 `--include-ignored` 混跑不同权限场景。

```powershell
cargo test --locked --offline -p radishmemory-source-vault --test integration windows_filesystem::windows::windows_directory_capabilities_prevent_rename_until_dropped -- --exact
cargo test --locked --offline -p radishmemory-source-vault --test integration windows_filesystem::windows::windows_reparse_and_nonregular_entries_fail_closed -- --ignored --exact
```

公共检查与原生操作边界见[当前验证入口](../status/current.md#当前验证入口)。任何实测须记录版本、平台、所选输入、实际结果及未覆盖范围。
