---
maintenance: living
---

# Phase 1 版本化中文检索落地

首次记录于 2026-10-28。2026-12-19 增加[命中行编辑](#edit-hit)、[键盘操作](#keyboard-edit)、[中文长句部分匹配](#partial-search)和[对照与版本核验](#comparison-line-context)。各项实现、所用构建和真人复验范围见[当日核对记录](../status/2026-12-19-desktop-search-closeout.md)。

状态：`production dual-entry implemented; synthetic and limited macOS verification recorded; full Q01/Q04 acceptance open`

## 范围与实现

项目所有者在候选评审后确认[ADR 0009](../adr/0009-versioned-chinese-recall.md)的汉字连续短语、旧库显式升级、旧客户端拒绝及显式降级范围。首轮实验基于 `dev` / `f2f8e10`。下文按日期记录实现及验证范围。没有新增依赖、改动 lockfile、调用模型或更改 canonical / 正文版本。

SQLite 适配器用 `radishmemory.recall.han-basic-a/1` 和 `radishmemory.recall.han-basic-a/2` 标记两种中文检索格式。自 [12 月 13 日的检索变更](#2026-12-13-组合检索与结果高亮)起，新库默认建立第二版。已有库保持原格式，正常打开不会升级。索引和查询共用冻结字符规则，基本汉字及扩展 A 按相邻有序短语检索，非汉字仍使用锁定 SQLite 的 unicode61。每次查询限制 4096 UTF-8 bytes / 128 个非空项，超限明确返回 `SearchQueryLimit`，没有截断或扩大权限 fallback。

健康默认 v6 和正文迁移完成的显式加密入口均提供原子切换。切换前验真 canonical、全部历史正文、派生数据及未完成请求，事务内重建 FTS，commit 后回读真实格式。对象模式沿原独占会话认证密文，commit 前再次验证；不创建 key、不读取外部原件。未知 / 部分 profile、schema 漂移和 pending capture / 删除阻止切换。正文版本、原始 bytes、对象、记忆状态及删除证据保持。

application 与桌面单 worker 已接线。健康视图显示最后刷新得到的格式，升级 / 降级有兼容性确认；Cancel 不派发，busy / pending / 无有效视图禁用。完成后清空搜索并刷新；操作失败撤回视图，commit 后独立刷新失败与写入结果区分。后续显式 Refresh 以数据库实际格式恢复，不假定失败一定未提交。

## 质量与故障证据

固定 `q01-synthetic-v1` 的 12 份资料 / 24 个查询及来源标签保持，top-k 5。默认 v6 与显式加密 production 入口，各在导入、重开、重建后取得：相关来源 **30/30**，有答案查询 **20/20**，完全匹配 **24/24**，额外来源 **0**，无答案误召回 **0/4**。原句中文短词遗漏已在固定样本中修复。历史 15/30 观测保留于[基线记录](../evaluation/phase1-chinese-retrieval-baseline.md)，没有改写为历史成功。

独立 production 反例覆盖分散 / 倒序汉字、标点与 Latin 边界、完整英文词；codec 回归覆盖字符区间端点、扩展 B 不冒充子串支持、简繁不转换、组合字符、variation selector、私用字符、重音与 FTS 操作符字面处理。SourceFragment / 已确认 MemoryRecord 的 namespace、敏感度、时间、撤回、更新与删除继续按原资格过滤；proposal 不直接成为记忆。

格式往返验证包括旧库打开保持、两连接看到实际格式、旧版本精确导出、更新后旧词排除、删除后不复活、新格式随 key bootstrap / 中断正文迁移 / capture / 删除恢复链保留。真实 SQLite deferred foreign-key commit 失败在两个方向均回滚；对象协调的 commit 前后故障、对象晚期损坏与独立进程退出分别验证旧 / 新完整状态及 canonical / 密文保持。桌面 headless 使用真实 worker，覆盖确认、取消、单次派发、原请求阻止切换与提交后刷新失败恢复。

首次全量测试中，历史正文迁移 fixture 直接写旧 FTS 列，却由新建库得到新格式，17 项中的 16 项在 bootstrap 阶段失败。已让该 fixture 显式建立旧格式，定向 17 项通过；生产新格式迁移由 `q01_upgrade` 保持覆盖，没有放宽一致性检查。

## 真实旧代码兼容

从 `f2f8e10` 的 `git archive` 构建真实旧 SQLite adapter，并与本批当前源码探针使用独立 target 目录。每步核对探针身份、退出码、profile 表及 `user_version`：旧格式可由旧代码打开；升级后旧代码返回 `SchemaDrift`；显式降级后再次可打开。六步均符合预期，基础正文版本一直为 v6。

首轮共享 target 目录复用了旧探针产物，已判无效并保留原记录；有效结果来自独立构建后的重新执行。该证据只覆盖空合成 v6 和实际 adapter，不代表旧 GUI 或所有加密版本兼容。完整资料的双入口升级、导出、更新、删除另由 production 集成测试覆盖。

## 成本与历史实现

[现行命令](../evaluation/replay.md)分别选择 32 份长文与 100 来源档位。下列测试和优化记录按当时格式留存。最新预算与适用范围见[规模评测](../evaluation/phase1-local-library-scale.md)。

- <a id="有限长文成本"></a>[有限长文成本](2026-11-02-recall-cost.md#有限长文成本)
- <a id="验证与交接"></a>[验证与交接](2026-11-02-recall-cost.md#验证与交接)
- <a id="2026-11-02-分阶段读取成本"></a>[2026-11-02 分阶段读取成本](2026-11-02-recall-cost.md#2026-11-02-分阶段读取成本)
- <a id="实现与复验方法"></a>[实现与复验方法](2026-11-02-recall-cost.md#实现与复验方法)
- <a id="实测结果"></a>[实测结果](2026-11-02-recall-cost.md#实测结果)
- <a id="成本归属与首个优化范围"></a>[成本归属与首个优化范围](2026-11-02-recall-cost.md#成本归属与首个优化范围)
- <a id="2026-11-02-派生字段编码局部优化"></a>[2026-11-02 派生字段编码局部优化](2026-11-02-recall-cost.md#2026-11-02-派生字段编码局部优化)
- <a id="热点与改动边界"></a>[热点与改动边界](2026-11-02-recall-cost.md#热点与改动边界)
- <a id="同条件-release-对照"></a>[同条件 release 对照](2026-11-02-recall-cost.md#同条件-release-对照)
- <a id="2026-11-02-规模基线与原生后续"></a>[2026-11-02 规模基线与原生后续](2026-11-02-recall-cost.md#2026-11-02-规模基线与原生后续)

## 2026-12-10 标题检索与引用回源

`7fd4487` 将带常驻 `Search sources` 标签的查询框与筛选移到目录上方。`2f8236d` 按 [ADR 0009](../adr/0009-versioned-chinese-recall.md#标题与正文检索扩展)接入可显式启用的 `HanPhraseV2`。SQLite 用 canonical 来源标题重算两列标题词项，与正文分别匹配完整查询。资料入口按相同的权限和版本资格先取正文结果，再用去重后的标题结果填满剩余名额。加密 `LibraryReader` 在同一次认证读取中回源并交付 `title_only`。本地摘录式问答从当前正文命中选证据。

`df55237` 让桌面控制器在点开结果时复验引用、现行版本与标题，并保留已提交查询的命中类型。引用或标题失效时，控制器按原查询和筛选重算结果。回源继续使用版本、片段和正文的精确字节范围。明文及合成加密回归覆盖保留 `Title match` 和更正后的旧结果撤回。macOS 两种正文模式的标题检索启停与回源、旧适配器拒绝及切回、明文原生跨进程更正有各自的[验收记录](../evaluation/records/2026-12-14-search-navigation.md#标题匹配基线与兼容评审)。

`5b9e9a3` 增补 100 来源、160 版本的 locked release 对照。两轮仅标题命中的 p95 都在明文 100 ms 与加密 1 秒的本机应用预算内，加密每次记录 3 轮对象认证。[Q04 复测](../evaluation/phase1-local-library-scale.md#2026-12-10-标题检索离线性能复测)记录样本、大小和范围。原生键盘回源、真实凭据下的延迟、更大规模及跨平台验收分别取证，近期顺位见[当前后续事项](../status/current.md#后续事项)。

## 2026-12-13 组合检索与结果高亮

组合检索、结果高亮、键盘焦点和加密库切换分别提交为 `373a1c1`、`7e08211`、`df2ec9a` 和 `5aba021`。各次复验使用的程序及覆盖范围见[日终记录](../status/2026-12-13-desktop-search-closeout.md#验收范围)。

按 [ADR 0009 修订](../adr/0009-versioned-chinese-recall.md#2026-12-13-新库默认与跨字段查询)，普通建库和空库密钥准备共用 `RecallProfile::NEW_LIBRARY`，值为 `HanPhraseV2`。只在新建时写入。已有库按原 profile 读取，已有 V2 复用原列。固定语料仍先验证 V1，再验证 V2。Q04 的 V1 档位显式固定格式。沿用百来源样本的[组合搜索离线复测](../evaluation/phase1-local-library-scale.md#2026-12-13-组合搜索离线复测)记录三类查询的首次与重复延迟。

[查询编译](../../crates/radishmemory-sqlite/src/recall_codec.rs)沿用汉字连续短语和 unicode61。多项查询在 V2 资料入口增加一条 MATCH 表达式，每一项限定在同类的标题列或正文列，所有项在同一条合格的 FTS 行上取交集。[检索](../../crates/radishmemory-sqlite/src/derived_index.rs)依次返回完整正文、仅标题、标题加正文，后两组按来源去重，共享数量上限。`SourceMatchKind` 随已验证的片段通过明文和对象读取路径交付。本地问答仅用 `Body`。

[应用层](../../crates/radishmemory-application/src/lib.rs)的 `SourceSearchResult::title_only()` 只识别 `Title`。组合命中也会返回 `false`，所以[问答预览](../../apps/radishmemory-desktop/src/controller/question.rs)在解析引用前显式要求 `match_kind() == SourceMatchKind::Body`。单独解析引用只复验片段和版本，无法恢复原查询如何匹配。桌面点选结果会在复验现行引用与标题后保留原查询的标记。

桌面控制器的 [`search_preview.rs`](../../apps/radishmemory-desktop/src/controller/search_preview.rs) 模块在后台按已提交查询和原文计算 UTF-8 范围。标题与正文各自标记字面命中，忽略 ASCII 大小写，合并重叠及相邻范围。长文按[命中分布选择预览范围](#separated-hit-preview)。仅由 unicode61 规范化产生且原文找不到相应字面的命中不推算高亮位置。点击结果标题和加入对照共用定位规则。仅标题命中从片段开头起读，其余结果优先定位完整查询，再取正文预览中的第一个字面命中。均无法定位时从片段开头起读。片段引用和完整原文保留原始字节。[双入口回归与 macOS 明文原生结果](../evaluation/records/2026-12-14-search-navigation.md#2026-12-13-组合搜索与高亮)

键盘激活标题或高亮行后，桌面在后台复验期间只暂存用于恢复焦点的资料标识。交付新快照后，打开摘录时聚焦原文按钮，读完原文时回到该结果的标题链接。更正触发重查后，只聚焦同一资料现行版本的结果，目标消失时回到查询框。标题入口已有原生键盘证据，高亮行入口见[离屏回归](../evaluation/records/2026-12-14-search-navigation.md#2026-12-14-q06-命中行和原文位置)。[标题键盘回源复验](../evaluation/records/2026-12-14-search-navigation.md#2026-12-13-q06-原生键盘与刷新焦点)

加密库切换检索格式时，先处理确认，再绘制资料区。确认当帧撤下旧资料。索引维护和提交后的视图刷新分别报告结果。若切换已提交但目录或版本读取失败，显式刷新以核对实际格式，避免重复写入。[合成凭据逐步复核](../evaluation/records/2026-12-14-search-navigation.md#encrypted-search-credential-loads)

<a id="reading-position"></a>

### 从搜索摘录继续阅读原文

[搜索结果](../../apps/radishmemory-desktop/src/ui/results.rs)支持从标题打开，也支持[点击高亮行定位正文](#preview-line-jump)。摘录和原文使用同一组翻段按钮。每段最多 400 个字符，起点可以是字面命中位置。进度按当前段的结束字节占片段或原文总字节数的比例向下取整。直接打开最后一段时也会显示「已到末尾 · 100%」，不代表此前的段落都读过。没有前段和后段时隐藏翻段控件。

[阅读区](../../apps/radishmemory-desktop/src/ui/reading.rs)标明已打开摘录或原文及版本号，当前选中的结果卡片有边框。摘录和从该摘录打开的原文按已提交查询标出本段字面匹配。每次只检查当前显示的文字，沿用预览的分词、ASCII 大小写折叠和范围合并规则。搜索框中的草稿不会改变高亮。没有相应字面位置时保留原文字节并说明本段状态。手动切换资料或历史版本后不套用旧搜索提示。[关窗后离屏复核](../evaluation/records/2026-12-14-long-note-reading.md#reading-feedback) · [澄江风筝节原生复验](../evaluation/records/2026-12-14-long-note-reading.md#2026-12-14-澄江风筝节来源辨认)

翻段只改变当前视图。点击 `View original` 后，[后台](../../apps/radishmemory-desktop/src/worker.rs)接收片段标识和段首在片段内的 UTF-8 字节偏移。[控制器](../../apps/radishmemory-desktop/src/controller.rs)核对当前选择，沿用打开结果时的权限、引用、现行版本和标题复验。校验通过后，从同一次读取的原文中定位到片段起点加段首偏移。该位置只在这次打开时使用，不保存阅读历史，也不恢复段内滚动距离。

引用失效时重新加载目录，沿用已提交的查询和筛选，不把旧位置带到新版本。读取被拒或位置无效时不显示旧内容。手动选择目录和历史版本、编辑笔记仍走原有入口。[明文与合成凭据加密回归](../evaluation/records/2026-12-14-long-note-reading.md#long-note-resume)

<a id="separated-hit-preview"></a>

### 搜索结果中的多处命中预览

[后台取段](../../apps/radishmemory-desktop/src/controller/search_preview.rs)对每条结果最多选取 400 个原文字符。短正文完整显示。仅标题命中或无法按字面定位时保留开头。正文与组合命中如果能在开头或首个命中附近的一段中读全，保持连续预览。

相隔较远时优先选取首尾命中所在行，余量允许时再选中间一处，按原文顺序最多显示三段。取行时先保留命中前最多 40 个字符，再取同一行的后文。遇到行尾时，把剩余额度用于同一行更早的文字，尽量保留说明归属的行首。整行过长时仍只取命中附近的上下文。两端的词合计超过预算时保留首处的连续窗口。相接范围合并，有缺口才在段间显示独立的省略号。每段按原文 UTF-8 范围分别标色，省略号不计入引用或回源偏移。预览不保证列全所有命中。

[结果页](../../apps/radishmemory-desktop/src/ui/results.rs)标明多段预览只显示命中片段。点击标题和加入对照仍按完整查询或首处字面位置定位。搜索排序、筛选、版本复验与问答资格保持不变。[澄江风筝节离线复跑](../evaluation/records/2026-12-14-long-note-reading.md#separated-hit-review) · [望川观星夜原生复验](../evaluation/records/2026-12-14-long-note-reading.md#2026-12-14-望川观星夜等长结果复验) · [行首截断修复与离线复跑](../evaluation/records/2026-12-14-long-note-reading.md#preview-line-prefix)

命中行的下一行可能不含任何查询词。[清漪版画节复验](../evaluation/records/2026-12-14-long-note-reading.md#2026-12-14-清漪版画节正文补充条件复验)中，该行没有进入预览。用户从第二条结果打开笔记，在后段读到了这项条件。摘录与原文的范围一致。

<a id="preview-line-jump"></a>

### 点击高亮行定位正文

[结果页](../../apps/radishmemory-desktop/src/ui/results.rs)有可定位的正文行时显示「点击高亮行定位正文」。点击有高亮的正文行，或用 Tab 选中该行再按 Enter，阅读区会从该行打开摘录，显示「已定位到命中行」。点击 `View original` 保留这一位置。若一行在界面中折成多行，打开时会将第一个高亮词滚入视野。之后可自由滚动、向前或向后翻段。仅标题命中、没有字面高亮的上下文和段间省略号没有行链接。

[预览](../../apps/radishmemory-desktop/src/controller/search_preview.rs)按原文 LF、CRLF 或 CR 分行。可点击位置是该行在片段内的 UTF-8 起点。长行开头被截去时，从预览实际展示的首个原文字符开始。重复行分别保留自己的位置，自动折行和省略号不参与偏移计算。翻离该行时，阅读区改为提示当前段的高亮情况。`Add to comparison` 仍按结果标题的定位规则取摘录，不继承刚点击的行。

[后台](../../apps/radishmemory-desktop/src/controller.rs)按资料、版本来源和片段标识确认结果，行起点必须属于已提交查询的可见命中行。随后沿用原有的权限和现行引用复验。更正或删除触发重新检索，旧位置不带到新版本。无效位置或读取被拒时撤下旧视图。视图仍无效时，[worker](../../apps/radishmemory-desktop/src/worker.rs)会拒绝再次用旧结果选段或打开原文。[离屏验证及三组长度对照](../evaluation/records/2026-12-14-long-note-reading.md#preview-line-jump-review) · [桐湖陶艺节原生复验](../evaluation/records/2026-12-14-long-note-reading.md#preview-line-jump-native)

<a id="edit-hit"></a>

### 从命中行更正长笔记

选中现行手输笔记的高亮行，在该行的摘录或原文中点 `Edit note…`，[编辑器](../../apps/radishmemory-desktop/src/ui.rs)首次显示完整草稿时将该行的第一个高亮词滚入视野。编辑器按实际折行位置定位一次，之后用户可自由滚动。通过目录、结果标题进入或已翻离该行时，普通编辑从正文开头显示。仅更正现行手输笔记，历史版只读，导入资料沿用文件更新入口。

界面提交片段标识和行首偏移。[控制器](../../apps/radishmemory-desktop/src/controller.rs)核对已选命中行，复用打开原文的现行引用复验。以同一次读取的完整正文把首个字面命中的 UTF-8 字节位置换成编辑光标的字符位置，避免多次出现相同词时跳到第一处。位置不写入资料库。草稿仍绑定来源和基准版本，保存遵守 [ADR 0010](../adr/0010-phase1-desktop-text-entry.md#更正与查看)。

打开前已更正的来源会触发重查，不创建旧草稿。读取被拒时撤下正文，拒绝复用失效视图。打开后发生并发更正时，保存仍校验基准版本。[原问题](../evaluation/records/2026-12-14-long-note-reading.md#从命中行进入编辑的离屏检查) · [明文和合成加密离屏复验](../evaluation/records/2026-12-19-long-note-editing.md#edit-hit-regression)

[青岚灯会 macOS 明文复验](../evaluation/records/2026-12-19-long-note-editing.md#edit-hit-native)中，参与者自行选择标题后需要滚到末尾。提示点击交接行再编辑，第一屏就能看到地点。两条路径的首屏差异已用同一查询在更正前后分别复现。

<a id="edit-hint"></a>

### 编辑位置提示

要在长笔记中更正某一处，先点搜索结果中对应的正文高亮行，再点 `Edit note…`。有多行命中时，桌面采用用户选中的那一行。笔记标题旁的提示和编辑按钮共用同一次位置判断。

| 当前选择 | 编辑前的提示 | 完整草稿首次显示的位置 |
| --- | --- | --- |
| 笔记有可点击的正文命中行，尚未选中具体行、点击了标题或已经翻离该行 | 从开头编辑 · 可先点高亮行 | 正文开头 |
| 所选行的摘录或同一位置的原文 | 从所选行编辑 | 该行的首个高亮词 |
| 从结果标题打开，当前笔记没有可点击的正文命中行 | 从开头编辑 | 正文开头 |

[应用层](../../crates/radishmemory-application/src/lib.rs)从检索已解析的来源取得手输标记 `SourceSearchResult::is_note()`。[结果区](../../apps/radishmemory-desktop/src/ui/results.rs)仅在可更正且结果中有可定位的笔记正文时说明笔记可以从该行编辑。混合结果的说明仅适用于笔记，导入文件仍走文件更新入口。历史版只读。提示不触发额外读取，不授予编辑权限，也不改变检索排序、索引或保存规则。[离屏对照](../evaluation/records/2026-12-19-long-note-editing.md#edit-hint-check)

[云杉合唱周复验](../evaluation/records/2026-12-19-long-note-editing.md#edit-hint-native)中，参与者从关键词行进入编辑后无需滚动，当时的草稿没有命中词底色，仍要目视找词。保存后重查会清除旧版本的选中行，标题旁重新显示「从开头编辑 · 可先点高亮行」，说明下一次编辑的起点。

<a id="edit-highlights"></a>

### 更正草稿中的命中词高亮

点击搜索结果中的高亮行或用键盘激活该行再编辑，草稿保留该行预览中所有字面命中的黄色底色。正文其他位置的同词、尚未提交的查询、标题或目录入口不参与着色。[控制器](../../apps/radishmemory-desktop/src/controller.rs)用行首偏移核对预览文字与现行原文，按原文位置交付高亮范围。无需额外检索或读取凭据。

[正文编辑器](../../apps/radishmemory-desktop/src/ui/note_body.rs)把光标放在第一个命中词前，直接输入会插入文字。编辑器按每次插入、删除的实际位置移动后方的高亮，修改命中范围内的文字会撤下该范围的底色。新粘贴的同词不会获得高亮。全文替换（包括编辑器以整份正文执行的撤销、重做）会清除原有高亮。手动滚动不会重新定位。

高亮只随当前草稿保存在内存里，保存和丢弃时随草稿清除。并发更正导致保存失败时保留本地正文，撤下失效的高亮。写入的正文不含样式。[明文和合成加密离屏对照](../evaluation/records/2026-12-19-long-note-editing.md#edit-highlights-check)

[临溪木作展 macOS 明文复验](../evaluation/records/2026-12-19-long-note-editing.md#edit-highlights-native)中，参与者从目标行进入编辑，反馈高亮帮助其快速定位关键词。南园 v2 的编辑截图可见交接行三个词的黄色底色。关窗后复核仅领取地点发生变化。普通键盘和加密库中的编辑高亮尚未原生复验。

<a id="keyboard-edit"></a>

### 用键盘从标题或命中行进入编辑

在现行笔记的搜索结果标题或命中行按 Enter，焦点随摘录移到 `View original`。保留再次 Enter 读原文的操作。若可编辑，界面提示按 Shift+Tab 到 `Edit note…`，再按 Enter。用键盘激活目录标题时，若返回的仍是同一版本的可编辑笔记，直接聚焦编辑按钮。该按钮获焦时提示按 Enter 编辑。

[桌面界面](../../apps/radishmemory-desktop/src/ui.rs)收到草稿后，首次设置光标时将焦点交给正文。标题入口从开头编辑，只有选择预览中的正文命中行才在该行首次命中词前定位和高亮。此后 Tab 可移到保存和放弃按钮。键盘放弃更正草稿后，只把焦点交还给原版本仍可用的编辑按钮。

从命中行编辑时，若另一实例已更正，后台重查并撤下旧位置，界面不会打开旧草稿。焦点沿用检索结果的恢复规则，优先落到同一资料的现行结果标题，目标消失则回到查询框。[离屏对照与按键数](../evaluation/records/2026-12-19-search-variants.md#keyboard-edit-check)

[河湾读书会 macOS 明文复验](../evaluation/records/2026-12-19-search-variants.md#keyboard-edit-native)中，参与者选择了标题，未找到编辑入口。该次查询只部分匹配标题，不能从预览跳到正文行。键盘提示及两个标题入口的焦点修复均在关窗后完成，只有[离屏证据](../evaluation/records/2026-12-19-search-variants.md#keyboard-title-check)。

<a id="partial-search"></a>

## 2026-12-19 中文长句部分匹配

用户在临溪木作展复验后反馈，查询「临溪木作展临时调整安排，银杏组的拼花板领取地点」没有结果。原文没有「临时调整安排」，精确检索要求的第一个连续短语无法命中。按 [ADR 0009](../adr/0009-versioned-chinese-recall.md#2026-12-19-桌面资料搜索的部分匹配)增加桌面资料搜索选项。输入方式不变，用户可直接粘贴整句。

1. [资料搜索](../../apps/radishmemory-desktop/src/controller.rs)选择 `PartialIfEmpty`。精确命中、失败和越限均直接结束。旧 unicode61 格式、通用检索、默认应用接口与本地问答保持原行为。数字、英文等经 unicode61 产生词项的查询只走精确检索。
2. [查询编译](../../crates/radishmemory-sqlite/src/recall_codec.rs)对每个连续汉字段取相邻字对，去重后有 4 至 64 对才尝试部分匹配。标点和空白两侧不拼接。沿用 4096 UTF-8 字节、128 项的原限制。复用原有 FTS5 列，以编码后的字对构造 OR 查询。V1 只查正文，V2 同时查标题。没有新索引、模型、凭据请求或后台写入。
3. [候选排序](../../crates/radishmemory-sqlite/src/derived_index/partial.rs)只读同批合格的 FTS 命中。每个正文片段、标题分别取单句不超过 96 字符的窗口。句号、问号、叹号、分号和换行分隔窗口。至少命中 4 对，且覆盖查询不同字对的三分之二。覆盖数多的优先，同数时跨度短的优先，同片段标题与正文同分时选正文。其余平分沿用 BM25 和稳定 ID 顺序。排序后按来源去重，最后取 top-k。
4. [结果卡](../../apps/radishmemory-desktop/src/ui/results.rs)区分标题和正文部分匹配。正文部分匹配展示最佳窗口所在行，仍有 400 字符上限。该行可能含其他句子。[同一行的高亮](../evaluation/phase1-chinese-retrieval-candidates.md#role-variants)可能来自不同职责的描述。按已提交查询在可见原文中标出真实字对，重叠和相接的底色合并。标题部分匹配不提供正文行链接。点击、查看原文及编辑仍复验现行引用。阅读和编辑不写入匹配信息。
5. [预览](../../apps/radishmemory-desktop/src/controller/search_preview.rs)按实际出现的字对反查已提交的查询。符合[两词提示条件](#multi-term-hint)时一起列出。其余情况指出最长一段未覆盖的连续汉字，至少两字，超过 12 字以省略号截短。如果只剩单字差异，按[独立查询词规则](#partial-term-hint)处理。没有合适的片段时提示核对原文。提示只描述参与比较的标题或正文预览。

这些阈值来自本批合成样本，短词、跨句分散的线索或改述较多时可能没有结果。相似名称、重复模板仍可能误召回。[分行候选对照](../evaluation/phase1-chinese-retrieval-candidates.md#role-mixed)还复现了正确资料漏搜、只返回相似资料的情况。未加入纠错、同义词表或语义模型。[长句离屏复核](../evaluation/records/2026-12-19-search-variants.md#partial-search)覆盖明文和合成加密库。macOS 明文真人复验中，[银杏组指定原句](../evaluation/records/2026-12-19-search-variants.md#partial-search-native)找回南园 v2，[蓝桉组自主查询](../evaluation/records/2026-12-19-search-variants.md#free-search-native)找回北园 v1。后一次参与者依靠组名高亮确认地点，未注意通用核对提示。[相似资料离屏对照](../evaluation/records/2026-12-19-search-variants.md#free-search-check)仍有漏召回和无答案误召回，本轮保留原阈值。

[松汀风筝节复验](../evaluation/records/2026-12-19-search-variants.md#kite-native)区分了两次零命中。首句的活动名和发放安排分行，单句覆盖不足，参与者去掉「发放」并分词后精确命中四份。末次查询指定的组在库内没有记录。若直接跨行合并字对，两句都可能达到阈值，详见[字对覆盖对照](../evaluation/records/2026-12-19-search-variants.md#kite-check)。本轮未改变单句边界或自动改写查询。

<a id="empty-search-hint"></a>

### 桌面资料搜索零结果提示

只有非空白查询成功返回零条，且输入框和筛选仍与[已提交的查询](../../apps/radishmemory-desktop/src/controller.rs)一致时，[桌面界面](../../apps/radishmemory-desktop/src/ui.rs)才在筛选栏下方显示[改写建议](../../apps/radishmemory-desktop/src/ui/results.rs)。此时不重复显示结果区的空列表文案。尚未搜索、重新提交、等待返回、读取失败或已有任何结果（含部分匹配）时均不显示这条建议。

默认显示「未找到匹配的资料」，启用筛选时显示「当前筛选下未找到匹配的资料」。按空白分隔后只有一个词时，建议「试试用空格分开关键词，去掉不必要的描述。」已有多个词时，建议「请核对关键词，保留名称、日期等必要条件。」两种提示适用于各检索格式，均保留原输入和筛选，不自动改写或重试。检索阈值、排序和问答行为不变。[离屏对照与验证边界](../evaluation/records/2026-12-19-search-variants.md#empty-search-check)

[榕溪自然课](../evaluation/records/2026-12-19-search-variants.md#banyan-native)中，参与者改写后找到正确地点，是否使用零结果提示未知。早期[离屏对照](../evaluation/records/2026-12-19-search-variants.md#constraint-check)发现日期不符也可能只返回一条部分匹配。

<a id="weekday-conflict"></a>

### 部分匹配中的星期冲突

查询「周六 山茶组 蓝染围裙」时，周日的资料仍能覆盖组名和物品的 5 个字对，超过 6 对中至少 4 对的门槛。[部分匹配计分](../../crates/radishmemory-sqlite/src/derived_index/partial.rs)现先排除星期明确冲突的句子，继续在其余句子、标题与正文候选中选择。保留原有字对门槛、96 字窗口、排序、来源去重与 top-k。单独提高门槛会导致有效长句漏搜，见[候选比较](../evaluation/phase1-chinese-retrieval-candidates.md#weekday-variants)。

- 沿用[查询字面分段](../../crates/radishmemory-sqlite/src/recall_codec.rs)。只有独立汉字段完整写出「周」或「星期」加「一」至「六」、「日」或「天」时才识别。「天」与「日」仅在冲突判断中视为同一天，不增加命中字对或高亮。
- 只有查询和待选句各自指定一个星期值时才比较，重复同一天仍算一个。两者不一致才跳过该句。缺少星期、包含多个不同星期、连写为「周六上午」或「每周一次」时不据此排除。数值日期、相对时间及跨行、跨字段推断不在本次范围。
- 查询只解析一次。只有可能成为最佳窗口的句子才需要核对完整句子，每句至多一次。星期出现在匹配字节范围之后仍能排除冲突。换句后重新判断，保留原文 UTF-8 偏移。V1 仍只读正文，V2 独立评估标题和正文。

精确检索（含 V2 组合命中）优先，普通记忆搜索和问答不变。没有新增索引、凭据访问或写入。若排除后没有结果，桌面显示[零结果提示](#empty-search-hint)。没有标明星期的资料仍可作为部分匹配，按原规则提示预览中的缺词。[离屏复核](../evaluation/records/2026-12-19-search-variants.md#weekday-check)

<a id="partial-title-hint"></a>

### 正文部分匹配时的标题提示

正文预览缺少的查询文字有时已在标题高亮。[结果卡](../../apps/radishmemory-desktop/src/ui/results.rs)只在 V2 标题的一个高亮范围内完整包含这段文字时显示「正文部分匹配 · 标题含『…』，请核对原文」。标题只覆盖一部分或使用只查正文的 V1 时，沿用缺词提示。尚未提交的改写不会改变原结果的提示。评分、排序、原文定位和命中类型不变。[离屏对照](../evaluation/phase1-chinese-retrieval-candidates.md#group-variants)

<a id="partial-term-hint"></a>

### 只差一个字时的独立查询词提示

搜「周六 黄枫组 风筝材料包」时，「青枫组」也含「枫组」。原先只有「黄」没被覆盖，结果卡只能提醒核对原文。现在会提示预览中没有「黄枫组」。原文中的「枫组」仍按实际匹配高亮。

只提示一个词时，若没有连续两字以上的缺口，且查询按现有字面分段得到至少两个各含两字以上的词，则取首个含单字缺口且不超过 12 字的完整词。若该词在 V2 标题已完整高亮，沿用[标题提示](#partial-title-hint)。不从连写长句猜测词界，不按「组」等后缀识别实体。[近似名称对照](../evaluation/phase1-chinese-retrieval-candidates.md#near-name-check)

<a id="multi-term-hint"></a>

### 多个查询词与原文不符时的提示

搜「请问 黄枫组 风筝材料包 领取地点」时，青枫组的结果曾只提示缺少「请问」。现在同一条提示写「正文部分匹配 · 预览中没有『黄枫组』和『请问』」。如果缺少的是「周五」或「加急」，也保留这个条件。桌面端不判断哪些词可以忽略。

- 只比较已提交查询中至少两字的独立词。若有差异的词都只剩一个字未被字对覆盖，按查询顺序取前两个不同的完整词。字对可能分散在不同位置，不保证找到了对应实体。
- 允许其中一个词完全没命中。保留这个词和首个只缺一字的词，较长的在前，等长则完全没命中的在前。比如「周五 青石馆 手写本 紫云队 领取 登记凭条」匹配到未写星期的「紫云队在白石馆领取速写本，请带好登记凭条和通行凭证。」时，列出「青石馆」和「周五」。提示最多列两个词，其他条件仍需核对。
- 两个以上整词完全没命中、同一词内有多处缺口或部分命中的词缺连续多字时，保留单项提示。单字差异所在词超过 12 字、拟列出的两词互相包含或合计超过 12 字时也只提示一项。
- 正文部分匹配逐词核对[标题高亮](#partial-title-hint)。例如「标题含『青云队』，预览中没有『请问』」。标题部分匹配仅说明「标题不含」哪些词，卡片下方的正文可能出现这些词，仍不提供正文命中行链接。

只改结果卡说明。分词、候选资格、排序、字对高亮、原文定位和凭据读取均不变。提示可能把「领取地点吗」列作字面差异，不能据此判断资料是否回答了问题。[离屏对照与限制](../evaluation/phase1-chinese-retrieval-candidates.md#multi-term-check)

<a id="comparison-line-context"></a>

### 单条结果与手动改词

部分匹配提示只解释已提交的查询。用户选词、改写和回车提交分别处理。未提交时仍可点击旧引用，引用继续指向原来的资料和版本，搜索框保留用户的新输入。[桌面回归](../evaluation/replay.md#q01-单条部分匹配与自主改词)覆盖重复词、保留筛选和回到更正后的原文。[卡片定位实验](../evaluation/records/2026-12-24-query-revision.md#interaction)未进入正式界面。检索规则与提示数量不变。

### 对照时看全名称，引用仍从首处高亮开始

搜「黄枫组」时，部分匹配可能只命中「青枫组」中的「枫组」。过去加入对照就看不到「青」。现在[对照卡](../../apps/radishmemory-desktop/src/ui/comparison.rs)把同一行的前文与引用连起来显示，只高亮实际命中的字对。版本旁写明「引用从首处高亮开始」，字节范围只计算引用正文。打开引用仍从「枫」起读，需要前文时可点「上一段」。

- [正文预览](../../apps/radishmemory-desktop/src/controller/search_preview.rs)只为正文部分匹配且引用从首处高亮起读的结果保留行范围与高亮位置。加入对照时不另存查询和原文。精确、仅标题、标题加正文等命中的起点仍按 [ADR 0007](../adr/0007-phase1-local-library-host.md#多份资料对照与引用)确定。
- [摘录](../../apps/radishmemory-desktop/src/comparison.rs)只用本次核验通过的片段重取前文。前文不跨换行，与引用合计最多 400 个字符。片段前后有省略时显示「…」。长行保留命中附近的文字，前文占用的字符会缩短引用末尾，结束字节以实际展示的引用为准。只沿用加入对照时那一行的高亮。
- 同一行较早的位置也有查询字对时，搜索预览原来会裁到目标字对。现在向前保留紧邻的字母和数字（含汉字），遇到标点、空白或更早的匹配就停，跨边界的字对也检查。点命中行后阅读起点随可见文字前移，编辑光标和引用仍对准首处高亮。对照卡能显示更多同行前文，其中较早的弱匹配不再高亮。[重复词与不同职责的反例](../evaluation/phase1-chinese-retrieval-candidates.md#repeated-line-check)

### 更正后同时核对引用、搜索结果与目录

只固定 v1，另一实例先后更正到 v2、v3 时，仅比对片段 ID 会漏掉搜索结果中的 v2。[桌面控制器](../../apps/radishmemory-desktop/src/controller.rs)现在用同一次引用核验返回的版本列表核对这份资料。若搜索结果仍含旧版，撤下整批旧结果，等用户重新搜索。详情保留明确选中的历史版并按只读显示。目录仅就地更新当前页已有的对应行，重新加载目录时再分页和排序。

添加、打开或刷新对照期间，同时撤下搜索结果、对照正文与已打开的原文。引用不可用时撤下该卡标题和摘录，若同批也没有其他卡片能核实上次的现行来源，则撤下对应的旧显示。不可用本身不能证明已删除。失败不自动重试，不另查历史内容或加载额外凭据。[更正、删除与凭据验证](../evaluation/phase1-chinese-retrieval-candidates.md#comparison-line-check)
