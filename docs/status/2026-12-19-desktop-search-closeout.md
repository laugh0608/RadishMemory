# 2026-12-19 桌面中文找回、编辑与对照日终记录

在临溪木作展的长笔记里，参与者能从搜索结果进入要改的那一行，确认草稿高亮有助于认出目标句。此前搜不到的银杏组原句也能找回了。另有两项限制值得保留。河湾读书会的键盘操作停在标题，未进入编辑。合成对照中，正确资料把领取地点另起一行时，唯一的部分匹配可能是另一组的安排。

## 当日提交与代码核对

按北京时间复核本地所有 Git 引用可见的 12 月 19 日提交，日终文档提交前共 20 笔。第一笔 `37f0020` 合并 PR #8，父提交为 `3600628` 和 `134a7b0`，文件树与后者完全一致。[12 月 14 日的长文定位](2026-12-14-desktop-search-closeout.md)随这次合并进入稳定分支的历史。

此后 `dev` 到 `3ad2d60` 有 9 笔包含代码的提交和 10 笔纯文档提交。净改动涉及 32 个 Rust 文件及 11 个文档文件。没有修改依赖、锁文件、数据库迁移或索引格式。

| 代码与测试 | 配套记录 | 核对结果 |
| --- | --- | --- |
| `31f655d` | `3e63ea6` | [从命中行编辑](../implementation/phase1-chinese-recall.md#edit-hit)先重验引用与对应原文字节。只在草稿首次显示时定位，保留完整正文和基准版本。 |
| `b87b735` | `0509b76`、`7442b77` | [编辑位置提示](../implementation/phase1-chinese-recall.md#edit-hint)区分标题与命中行。应用层提供手输标记，不能据此编辑导入文件或历史版本。 |
| `c446bdc` | `71d2e6c`、`63b94c5` | [编辑器高亮](../implementation/phase1-chinese-recall.md#edit-highlights)绑定所选行的实际命中。修改文字时移动或移除标记，保存的正文不含样式。 |
| `8522a45` | `a36693e`、`e57bf15`、`4cd967a` | [部分匹配](../implementation/phase1-chinese-recall.md#partial-search)由桌面资料搜索显式启用。精确检索成功且为空后，才在同一批合格资料中按相邻汉字对选候选。两种存储入口共用规则，普通检索和本地摘录式问答仍走精确模式。 |
| `27523e2` | 同笔含河湾读书会记录 | [键盘编辑](../implementation/phase1-chinese-recall.md#keyboard-edit)区分目录标题、结果标题与命中行。打开更正草稿时正文获焦，放弃后核对原版本再返回编辑按钮。 |
| `ad34f62` | `d5107b3` | [星期冲突](../evaluation/phase1-chinese-retrieval-baseline.md#weekday-check)在选择最佳窗口前逐句检查。四库重放排除 11 条星期明确不符的部分匹配，保留全部 64 条精确结果。 |
| `6e07c33` | 同上 | [零结果提示](../implementation/phase1-chinese-recall.md#empty-search-hint)跟随已提交查询和筛选。部分匹配分别说明标题、正文预览中缺少的词和已在标题高亮的线索。 |
| `c22483f` | `62c2bba` | [多处差异](../evaluation/phase1-chinese-retrieval-candidates.md#multi-term-check)共用一条提示。120 张条件不符的卡片中，至少列出一个关键差异的从 24 张增至 120 张，只有 57 张列全。 |
| `3ad2d60` | 同笔含离屏评测 | [对照卡](../implementation/phase1-chinese-recall.md#comparison-line-context)补出同行前文，前文与引用合计不超过 400 字符，引用起点不变。用同一次核验的版本列表更新目录和详情，撤下含旧版的搜索结果，保留仍能读取的历史引用。 |

## 八轮 macOS 合成明文库观察

每行对应一次开窗。下列 SHA-256 前缀标识当时的调试程序。部分程序在提交前构建，关窗后又修改过代码。后续离屏结果与当时的用户反馈分开记录。

| 场景 | 程序摘要前缀 | 实际操作与限制 |
| --- | --- | --- |
| [青岚灯会](../evaluation/phase1-long-project-value-review.md#edit-hit-native) | `ff3610687e9ef72d` | 从标题进入并手动滚动，完成更正与找回。同窗经提示点击目标行后，首屏可见地点，未再次保存。 |
| [云杉合唱周](../evaluation/phase1-long-project-value-review.md#edit-hint-native) | `7c19d56b1a054916` | 自行点击关键词行，编辑首屏可见地点。此前已学过入口，仍需目视找词，不能归因于提示。 |
| [临溪木作展更正](../evaluation/phase1-long-project-value-review.md#edit-highlights-native) | `f28061f3078a3429` | 反馈编辑框高亮有帮助。南园 v2 只改了地点，历史 v1 和北园 v1 原文未变。 |
| [银杏组长句](../evaluation/phase1-chinese-retrieval-baseline.md#partial-search-native) | `2ea4ccca5107249c` | 按指定原句搜到南园 v2，参与者只试了这一句。 |
| [蓝桉组自主查询](../evaluation/phase1-chinese-retrieval-baseline.md#free-search-native) | `2ea4ccca5107249c` | 自行搜索，凭高亮组名认出唯一结果并点开资料。没注意到其他提示，资料此前已见过。 |
| [松汀风筝节](../evaluation/phase1-chinese-retrieval-baseline.md#kite-native) | `2ea4ccca5107249c` | 改词后找对两组，报告未找到海棠组。关窗后重放为 0 → 4 → 0，核对八份原文才确认缺少该组。三次均未出现部分匹配卡。 |
| [河湾读书会](../evaluation/phase1-chinese-retrieval-baseline.md#keyboard-edit-native) | `9138f7eef3eb0a5f` | 改写后找到标题，按回车后未进入编辑。未确认是哪个标题入口。库中仍只有 v1，后续按键提示与焦点恢复只有离屏证据。 |
| [榕溪自然课](../evaluation/phase1-chinese-retrieval-baseline.md#banyan-native) | `98758a72799b7d61` | 改过搜索内容后答对周六地点。首次查询、结果数和改写原因未知。星期冲突修复在关窗后完成。 |

## 离屏结果能说明什么

- [行首与引用](../evaluation/phase1-chinese-retrieval-candidates.md#comparison-line-check)分别核对显示范围和引用起点。明文样本中对照卡能读全名称的从 12/28 增至 28/28。两种库在两种尺寸下共完成 144 次长行与边界检查。放满五张长卡后逐张打开，再删除一份资料并打开保留的卡片，合计 24 次均回到预期版本与字节。
- [单库不同职责](../evaluation/phase1-chinese-retrieval-candidates.md#role-variants)中，36 次查询只问到了负责门卫的组，有 27 次组名与领取地点都高亮。强制三个关键词同句出现又会丢掉 72 条正确查询中的 12 条。
- [两份安排同库](../evaluation/phase1-chinese-retrieval-candidates.md#role-mixed)时，加上「请问」会使精确检索转入按句计分的部分匹配。目标地点分行时，18 次都只返回另一组。把「请问」换成「加急」，候选与顺序相同，两份资料却都没有加急安排。由用户决定保留哪些条件，不自动删词。
- 仅桌面资料搜索使用这次的字面部分匹配。未引入语义检索。固定 Q01 标签、旧版 Q04 性能数据和以往的系统凭据验收不能外推到新路径。阶段 1、完整 P1-S05、跨平台与发行范围不变。下一步的离屏改词对照见[后续事项](current.md#下次建议)。

## 日终检查

- 在 `3ad2d60` 上离线运行 `./scripts/check-repo.sh --base-ref 37f0020`，格式、Clippy 与工作区测试通过。合计 542 项通过、0 项失败、15 项忽略，其中桌面 146 项通过、1 项忽略。之后仅更新文档，复核了 188 个 Rust 源文件、11 个 TOML 文件和 `Cargo.lock` 的摘要，均与该提交一致。
- [架构与进度图](../architecture/architecture-map.html)更新了 21 个节点的说明或引用，节点关系与阶段状态不变。离屏 Chromium 检查了 124 个节点、497 处证据链接和三种视口下的详情布局。核对本次涉及的文档和图中 163 个不同的 Markdown 章节目标，均可定位。
- 上述检查未新增真人验收，未使用个人资料或系统密钥库。
