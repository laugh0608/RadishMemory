---
maintenance: living
status: partial
statusNote: 固定语料已独立复核，分行资料仍会漏搜。自由表达与跨平台质量继续按 Q01 验收。
---

# Phase 1 中文找回基线

<a id="retrieval-status"></a>

## 已验证的检索范围

| 场景 | 已有证据 | 仍有的限制 |
| --- | --- | --- |
| 固定短语与中英混排 | [独立人工复核](records/2026-11-15-chinese-corpus.md#q01-human-recheck)的 24 题标签与候选一致。明文和合成密钥加密两入口各自导入、重开、重建后，每组均命中 30/30 个相关来源关系，4 道无答案题均返回空 | [旧基线](records/2026-11-15-chinese-corpus.md#2026-10-28-实测)的 15/30 对应 `f2f8e10`。固定样本只衡量字面检索 |
| 标题、组合与引用 | macOS 有[明文](records/2026-12-14-search-navigation.md#2026-12-13-组合搜索与高亮)和[加密](records/2026-12-14-search-navigation.md#2026-12-13-macos-加密库组合搜索与回源)的原生观察。[加密库切换等待与失败撤回](records/2026-12-14-search-navigation.md#encrypted-search-credential-loads)有合成回归 | 系统提示次数和等待时长待验。不同构建的原生结果各自保留 |
| 键盘编辑 | [河湾读书会](records/2026-12-19-search-variants.md#keyboard-edit-native)参与者未能进入编辑，修复后的[标题入口](records/2026-12-19-search-variants.md#keyboard-title-check)有离屏对照 | 键盘编辑的真实体验与 VoiceOver 仍未验证 |
| 长句、近似条件与无答案 | [蓝桉组自主查询](records/2026-12-19-search-variants.md#free-search-native)找回目标。[星期冲突修复](records/2026-12-19-search-variants.md#weekday-check)在每种视口排除 11 个候选，保留 64 个精确结果 | [同库分行反例](phase1-chinese-retrieval-candidates.md#role-mixed)显示只有一条结果时仍会漏掉正确来源。检索器不能判断原文缺少的词是礼貌语还是必要条件 |
| 单条结果与改词 | [同库重放与桌面改词](records/2026-12-24-query-revision.md)复核用户删掉「请问」后可从两条精确命中回到目标 v2。重复词、未提交输入与筛选有[离屏回归](replay.md#q01-单条部分匹配与自主改词) | 去掉「加急」会改变原意。保留手动选择，未测真人误选率与发现成本 |

[ADR 0009](../adr/0009-versioned-chinese-recall.md#2026-12-19-桌面资料搜索的部分匹配)限定部分匹配仅由桌面资料搜索显式启用。精确检索成功且为空才考虑部分匹配。权限拒绝、查询错误和越限不触发该流程。本地摘录式问答、普通检索和记忆检索保留精确模式。检索质量与[引用回源](phase1-local-library-quality.md#quality-status)分别判定。

## 范围与标注

语料与预期来源集合只定义在[固定 corpus](../../crates/radishmemory-application/tests/q01/corpus.rs)，版本为 `q01-synthetic-v1`：12 个纯合成 Markdown、24 个查询、固定 `top_k = 5`，全为单版本 / 整文件片段。数据是显式枚举的固定文本，不使用随机生成，因此没有 seed；每个查询至多 4 个相关来源，小于 top-k。语料覆盖 R01 原始句子、中文短词 / 整句、简繁中文、标点、英文缩写、连续中英文本、英文对照、无答案和近似词干扰。

标签最初由基线批次拟定，已按[独立复核记录](records/2026-11-15-chinese-corpus.md#q01-human-recheck)确认。相关性的候选口径是“同一资料包含查询所指的字面概念”，标点分隔概念，英文缩写按完整词处理并允许紧邻汉字。词干、同义词扩展、简繁转换和用户 FTS 语法均在这批字面范围之外。该口径用于量化用户意图与现状的差距，公共检索语义沿正式契约。

预期来源写为 `d01` 至 `d12` 的独立标签；实际结果仅通过 import receipt 的 source ID 映射到标签。测试只将原样 query、top-k 与允许敏感度传给 production API，不将预期标签、扩展词或答案拼进查询，不调用 M0 runner 的检索编排。

## 执行入口与可复验性

按[现行复验入口](replay.md)选择 application 的 `integration` 测试目标，核对匹配的测试名、非零执行数和输出。2026-12-21 的 `a42c07f` 合并了集成测试入口，历史记录中的独立 `--test q01_search` 等命令只适用于对应提交。

1. [基线测试](../../crates/radishmemory-application/tests/q01_search.rs)使用独立的明文与加密合成库，先在 `HanPhraseV1` 比较导入、重开、重建后的来源顺序、版本和精确字节范围。v6 保留行内正文，加密路径以 `SyntheticLibraryProvider` 驱动真实对象与 SQLite 调用，检查 v9 对象引用及零行内正文。
2. 显式切换到 `HanPhraseV2` 后，比较精确接口与桌面 `PartialIfEmpty` 模式在同一批标签上的结果。实际生产默认值见[检索格式决策](../adr/0009-versioned-chinese-recall.md#2026-12-13-新库默认与跨字段查询)。
3. 分别核对相关来源数、误召回、逐题集合和无答案题。只允许 `Restricted` 时不得返回 `Personal` 资料，同时保留允许范围的正例。固定标签通过不能推出过滤顺序已被观测。
4. 另看[更新、删除及格式切换回归](../../crates/radishmemory-application/tests/q01_upgrade.rs)、[规模与延迟边界](phase1-local-library-scale.md)和[相似资料反例](phase1-chinese-retrieval-candidates.md)。合成密钥、离屏界面及真实系统窗口分别取证。

[首次基线的输入与命令](records/2026-11-15-chinese-corpus.md#执行入口与可复验性)保留当时的测试口径。下列原生与离屏结果的构建对应关系另见 [12 月 13 日记录](../status/2026-12-13-desktop-search-closeout.md)和 [12 月 19 日记录](../status/2026-12-19-desktop-search-closeout.md)。

## 分批验收记录

按历史执行批次查阅构建、方法及结果。每项链接指向原始记录的对应段落。

### 10 月 28 日至 11 月 15 日 · 中文固定语料与独立复核

- <a id="2026-10-28-实测"></a>[2026-10-28 实测](records/2026-11-15-chinese-corpus.md#2026-10-28-实测)
- <a id="判断与下一切片"></a>[判断与下一切片](records/2026-11-15-chinese-corpus.md#判断与下一切片)
- <a id="本批验证与交接"></a>[本批验证与交接](records/2026-11-15-chinese-corpus.md#本批验证与交接)
- <a id="候选实验进展"></a>[候选实验进展](records/2026-11-15-chinese-corpus.md#候选实验进展)
- <a id="2026-11-02-标签静态审阅"></a>[2026-11-02 标签静态审阅](records/2026-11-15-chinese-corpus.md#2026-11-02-标签静态审阅)
- <a id="2026-11-15-独立人工复核与双入口复验"></a><a id="q01-human-recheck"></a>[2026-11-15 独立人工复核与双入口复验](records/2026-11-15-chinese-corpus.md#q01-human-recheck)

### 12 月 10 日至 14 日 · 标题、组合查询与回源

- <a id="标题匹配基线与兼容评审"></a>[标题匹配基线与兼容评审](records/2026-12-14-search-navigation.md#标题匹配基线与兼容评审)
- <a id="2026-12-10-macos-原生明文标题检索复验"></a>[2026-12-10 macOS 原生明文标题检索复验](records/2026-12-14-search-navigation.md#2026-12-10-macos-原生明文标题检索复验)
- <a id="2026-12-10-macos-原生加密标题检索复验"></a>[2026-12-10 macOS 原生加密标题检索复验](records/2026-12-14-search-navigation.md#2026-12-10-macos-原生加密标题检索复验)
- <a id="2026-12-10-q06-标题命中回源与旧结果撤回"></a>[2026-12-10 Q06 标题命中回源与旧结果撤回](records/2026-12-14-search-navigation.md#2026-12-10-q06-标题命中回源与旧结果撤回)
- <a id="macos-明文原生回源与跨进程更正"></a>[macOS 明文原生回源与跨进程更正](records/2026-12-14-search-navigation.md#macos-明文原生回源与跨进程更正)
- <a id="2026-12-12-q06-键盘回源"></a>[2026-12-12 Q06 键盘回源](records/2026-12-14-search-navigation.md#2026-12-12-q06-键盘回源)
- <a id="2026-12-13-q06-原生键盘与刷新焦点"></a>[2026-12-13 Q06 原生键盘与刷新焦点](records/2026-12-14-search-navigation.md#2026-12-13-q06-原生键盘与刷新焦点)
- <a id="2026-12-13-组合搜索与高亮"></a>[2026-12-13 组合搜索与高亮](records/2026-12-14-search-navigation.md#2026-12-13-组合搜索与高亮)
- <a id="2026-12-13-macos-加密库组合搜索与回源"></a>[2026-12-13 macOS 加密库组合搜索与回源](records/2026-12-14-search-navigation.md#2026-12-13-macos-加密库组合搜索与回源)
- <a id="2026-12-13-加密库组合搜索的凭据读取与等待界面"></a><a id="encrypted-search-credential-loads"></a>[2026-12-13 加密库组合搜索的凭据读取与等待界面](records/2026-12-14-search-navigation.md#encrypted-search-credential-loads)
- <a id="2026-12-14-q06-命中行和原文位置"></a>[2026-12-14 Q06 命中行和原文位置](records/2026-12-14-search-navigation.md#2026-12-14-q06-命中行和原文位置)

### 12 月 19 日 · 键盘编辑、长句找回与无答案对照

- <a id="2026-12-19-q06-键盘从命中行编辑"></a><a id="keyboard-edit-check"></a>[2026-12-19 Q06 键盘从命中行编辑](records/2026-12-19-search-variants.md#keyboard-edit-check)
- <a id="河湾读书会-macos-明文键盘复验"></a><a id="keyboard-edit-native"></a>[河湾读书会 macOS 明文键盘复验](records/2026-12-19-search-variants.md#keyboard-edit-native)
- <a id="两个标题入口的离屏对照"></a><a id="keyboard-title-check"></a>[两个标题入口的离屏对照](records/2026-12-19-search-variants.md#keyboard-title-check)
- <a id="2026-12-19-中文长句部分匹配复核"></a><a id="partial-search"></a>[2026-12-19 中文长句部分匹配复核](records/2026-12-19-search-variants.md#partial-search)
- <a id="2026-12-19-临溪木作展原句真人复验"></a><a id="partial-search-native"></a>[2026-12-19 临溪木作展原句真人复验](records/2026-12-19-search-variants.md#partial-search-native)
- <a id="2026-12-19-临溪木作展蓝桉组自主查询"></a><a id="free-search-native"></a>[2026-12-19 临溪木作展蓝桉组自主查询](records/2026-12-19-search-variants.md#free-search-native)
- <a id="2026-12-19-自由表达与相似资料离屏对照"></a><a id="free-search-check"></a>[2026-12-19 自由表达与相似资料离屏对照](records/2026-12-19-search-variants.md#free-search-check)
- <a id="2026-12-19-松汀风筝节多条结果与无对应记录真人复验"></a><a id="kite-native"></a>[2026-12-19 松汀风筝节多条结果与无对应记录真人复验](records/2026-12-19-search-variants.md#kite-native)
- <a id="松汀风筝节离屏对照与改进判据"></a><a id="kite-check"></a>[松汀风筝节离屏对照与改进判据](records/2026-12-19-search-variants.md#kite-check)
- <a id="2026-12-19-零结果提示离屏对照"></a><a id="empty-search-check"></a>[2026-12-19 零结果提示离屏对照](records/2026-12-19-search-variants.md#empty-search-check)
- <a id="2026-12-19-榕溪自然课自主搜索"></a><a id="banyan-native"></a>[2026-12-19 榕溪自然课自主搜索](records/2026-12-19-search-variants.md#banyan-native)
- <a id="日期组名和物品不符时的离屏对照"></a><a id="constraint-check"></a>[日期、组名和物品不符时的离屏对照](records/2026-12-19-search-variants.md#constraint-check)
- <a id="2026-12-19-部分匹配排除星期冲突后的复核"></a><a id="weekday-check"></a>[2026-12-19 部分匹配排除星期冲突后的复核](records/2026-12-19-search-variants.md#weekday-check)
