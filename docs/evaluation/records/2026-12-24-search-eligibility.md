---
maintenance: frozen
---

# 2026-12-24 · Q05 正式资料检索的权限过滤

**本批通过。** 只允许 `Personal` 时，同库的受限强命中、其他命名空间资料和未来资料都没有进入全文查询返回的键集合。合法资料仍能占据唯一的结果位。该结论限于 `SqliteDatabase::search_source_matches`、下列合成样本和请求范围。[Q05 整体](../phase1-local-library-quality.md#q05-跨阶段交接)保持部分通过。

## 如何观察

[明文资料库的应用入口](../../../crates/radishmemory-application/src/read.rs)按命名空间、允许敏感度和筛选条件构造 `LocalSearchRequest`，再调用 [`SqliteDatabase::search_source_matches`](../../../crates/radishmemory-sqlite/src/lib.rs)。本次直接向这个 SQLite 接口传入请求，未经过桌面界面或 M0 runner。

在 `dev` 的 `2cd04f5` 上加入本批测试，使用 macOS ARM64、Rust 1.96.0 和锁定依赖离线执行。先跑[文件库回归](../../../crates/radishmemory-sqlite/tests/local_search.rs)，确认原断言覆盖最终排名和上限。提取[同一组 8 条样本](../../../crates/radishmemory-sqlite/tests/support/visibility.rs)后复跑通过。新增的[四条回归](../../../crates/radishmemory-sqlite/src/derived_index/eligibility_tests.rs)分别在内存 SQLite 中通过 `capture_source` 写入这组资料，使用独立来源、当前版本、单片段和 `LocalOnly`。同一测试的各次查询复用连接。

1. [正式检索代码](../../../crates/radishmemory-sqlite/src/derived_index.rs)按请求范围填充临时资格表。每次进入 `matching_keys` 时，测试从同一连接读取表中的键。
2. 查询执行后、函数返回前记录联接所得的全部 `(object_kind, object_id)`。调用方随后截取正文命中、按来源去重，或进入[部分匹配评分](../../../crates/radishmemory-sqlite/src/derived_index/partial.rs)。请求结束后，测试逐轮核对键和重复次数、最终结果及匹配类型，并确认临时表已清空。
3. 观测代码仅在 `cfg(test)` 下编译，按测试线程和单次调用启用。只在内存比较合成键，不记录正文、查询表达式或分数。执行方式见[定向复验](../replay.md#q05-eligibility)。

<a id="matrix"></a>

## 同库对照

默认命名空间为 `ns`，查询时点为 `2026-08-02T00:00:00Z`。采用 `SourceSearchScope::default()`，不额外限定录入方式、媒体或保存时长。每次请求用命名空间及允许敏感度列表限定可检索资料。下表用片段标签表示键，所有键的类型均为 `source_fragment`。

长句查询为「白桦乐团的集合地点在哪」。在 `HanPhraseV1` 和 `HanPhraseV2` 下分别核对 `top_k=1` 和 `10`。5 个合格的个人片段是 `below-threshold`、`split`、`spread`、`strong`、`tight`。

| 允许敏感度与模式 | 每轮匹配前资格 | 进入调用方的键 | 最终返回 |
| --- | --- | --- | --- |
| `Personal` 与 `Restricted`，`PartialIfEmpty` | 5 个个人片段和 `restricted` | 正文精确命中 `restricted`，未启动部分匹配 | 两种上限均只返回该精确命中 |
| 仅 `Personal`，`Exact` | 5 个个人片段 | 各轮精确命中均为空 | 空 |
| 仅 `Personal`，`PartialIfEmpty` | 每轮均为同样的 5 个片段 | 精确为空，部分匹配向评分交付全部 5 个键 | 上限 1 为 `strong`，上限 10 依次为 `strong`、`tight`、`spread` |
| 仅 `Sensitive`，`PartialIfEmpty` | 库中无该级别 | 未调用 `matching_keys` | 空 |

V2 在正文未填满结果位时还检查标题。长句只有一个词项，没有组合查询。`below-threshold` 和 `split` 都进入了部分匹配评分，因单句内覆盖不足而落选。三个强匹配在只允许 `Personal` 的默认时点和命名空间下均没有进入评分。

## 其余正反例

- **正文截断。** V1 和 V2 均用「白桦乐团的集合地点」和 `Exact`。上限 1 时，放行两级能观察到 `restricted`、`strong` 两个正文键，最终只返回其中一个。收紧到 `Personal` 后，只观察到并返回 `strong`。
- **命名空间与时间。** 长句、`Personal`、`Exact`、上限 1。单独切到 `other` 后精确返回 `foreign`。保持 `ns` 并将时点改为 `2026-08-03T00:00:00Z` 后精确返回 `future`。V1 和 V2 均通过，排除了两条对照资料本身不可检索的解释。
- **标题与组合。** 内存样本给 `restricted`、`below-threshold`、`tight` 设置合成标题。V2 查「合演 白桦」，`Exact`，上限 10。放行两级时，正文、标题、组合分别交付 0、2、3 个键。仅允许 `Personal` 后分别为 0、1、2 个，后两轮均已排除 `restricted`。去重后依次返回 `below-threshold` 的标题命中和 `tight` 的组合命中。

## 证据边界

[ADR 0002](../../adr/0002-m0-local-memory-loop.md) 的过滤顺序在上述应用候选边界得到直接验证。构造和核验目录时仍会处理未获本次检索资格的资料。SQL 内部已有 `ORDER BY bm25(...)`。本批没有测量 SQLite 的扫描、求值顺序或全库统计对评分的影响，也没有验证调用方如何取得权限、其他生命周期状态、加密宿主或外发。

[M0 runner](../../../apps/radishmemory-m0/src/operations/context_search.rs) 仍返回常量 `policy-filter-ran-first = true`，没有用它证明本批结论。[阶段 2](../../mvp-roadmap.md#阶段-2长期记忆生命周期)的正式历史查询仍需在关闭重开后区分当时有效与当时已知。
