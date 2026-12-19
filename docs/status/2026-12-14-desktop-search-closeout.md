# 2026-12-14 桌面长文找回与定位日终记录

在两份各有 1392 个字符的相似笔记中，参与者一次查询就选对第二份，点击交接行后直接读到预览里没有的封条规定。打开原文后，版本和位置都保留了。同一份资料进入编辑时仍会显示开头。[下次建议](current.md#下次建议)已列出更正长文时的验证条件。

## 提交与代码核对

按北京时间复核本地 `dev`。起点为 12 月 13 日的 `9d7e21c`，检索基线见[上次日终记录](2026-12-13-desktop-search-closeout.md)。下表覆盖本次日终文档提交之前的全部十笔提交。五笔代码与测试只涉及 `radishmemory-desktop` 下的十个 Rust 文件。应用服务、索引格式、排序、问答证据资格及依赖均未改动。

| 代码或测试 | 配套文档 | 代码行为和证据 |
| --- | --- | --- |
| `99f786d` | `c4481cf` | [重开回归](../../apps/radishmemory-desktop/src/ui/fragment_tests.rs)验证更正通知 v2 和另一份独立清单 v1 可同时命中。记录云帆剧社的隔日找回，以及栖湾自然馆的翻段困难和原文位置丢失。 |
| `3973087` | `efa0829` | [阅读区](../../apps/radishmemory-desktop/src/ui/reading.rs)显示段落进度、版本和已提交搜索词的高亮。[后台](../../apps/radishmemory-desktop/src/worker.rs)接收片段标识和当前段首，重新核验后打开原文。棠溪手作节只使用了其中的进度与位置改动。 |
| `ebe0689` | `9728aee` | [长文预览](../../apps/radishmemory-desktop/src/controller/search_preview.rs)在总计 400 个字符内最多选三处原文，分段高亮。澄江风筝节关窗后才加入，先用同一查询离线复跑。 |
| `10cdcf4` | `ee514ca` | 行尾命中时，用同一行的剩余预算补回行首，减少站名被截掉的情况。望川观星夜的单站名查询复跑覆盖两站，真人使用的是组合查询。 |
| `dcfeb90` | `ab7f453` | [结果页](../../apps/radishmemory-desktop/src/ui/results.rs)允许点击高亮行或用 Tab 和 Enter 定位。[控制器](../../apps/radishmemory-desktop/src/controller.rs)只接受当前结果中可见命中行的起点。清漪版画节走标题翻段路径，桐湖陶艺节走命中行路径。 |

## 七轮原生复验

下列标识是本机程序 SHA-256 前缀。七轮均使用 macOS ARM64 隔离合成明文库。按实际使用的程序区分参与者的操作、答复后的窗口状态和观察者的原文核对。部分改动在关窗后才完成，不能把同一笔提交中的所有改动都算作该轮真人体验。

| 任务与程序 | 参与者实际使用 | 答复后核对 |
| --- | --- | --- |
| [云帆剧社](../evaluation/phase1-long-project-value-review.md#2026-12-14-云帆剧社隔日找回) `b5ae4682a4829aa7` | 隔日从两条结果读对新安排和清单 | 两项来源都有效，观察者回读清单原文。未确认参与者逐条打开原文。 |
| [栖湾自然馆](../evaluation/phase1-long-project-value-review.md#2026-12-14-栖湾自然馆长文找回) `b5ae4682a4829aa7` | 首次采用另一场馆的安排，后经提示翻段答对 | 摘录在 `1188..1692`，打开原文回到了 `0..1188`。 |
| [棠溪手作节](../evaluation/phase1-long-project-value-review.md#2026-12-14-棠溪手作节长文复验) `08f52295a506af8e` | 看到进度后自行翻段，提出正文高亮需求 | 摘录和原文均为 `1192..1742`。正文高亮和打开提示随后加入。 |
| [澄江风筝节](../evaluation/phase1-long-project-value-review.md#2026-12-14-澄江风筝节来源辨认) `93e805a726ab9239` | 选对营地，注意到正文高亮，未留意打开提示 | 原文保留 `1222..1651`。当时预览没有交接行。 |
| [望川观星夜](../evaluation/phase1-long-project-value-review.md#2026-12-14-望川观星夜等长结果复验) `3daf40fbbd6d8ff9` | 从列表读全答案，打开后核对标题和版本，未在正文重读 | 摘录和原文均为 `18..1210`，交接行在下一段。 |
| [清漪版画节](../evaluation/phase1-long-project-value-review.md#2026-12-14-清漪版画节正文补充条件复验) `03b23feecadb3277` | 从第二份笔记翻一段，找到无人值守规定 | 观察者首次触发后仍见摘录，激活窗口再试后原文保留 `1210..1689`。首次未切换的原因未定。 |
| [桐湖陶艺节](../evaluation/phase1-long-project-value-review.md#preview-line-jump-native) `3a61d18fd23098c4` | 按站名辨认来源，点第二个高亮行，答对两项交接要求和两项补充规定 | 两次答复后及观察者打开原文后均为 v2 的 `3895..4134`，与封存件逐字节相同。 |

七个窗口进程都正常退出，退出码为 0。日终只读核对了各次程序摘要、窗口记录及副本。七份窗口副本的数据库和配置文件均与各自的封存件相同。合成副本和核对记录留在本机已忽略的 `.tmp`。

## 验证范围与交接

- **阅读与编辑分开验收。** [同一查询离屏对照](../evaluation/phase1-long-project-value-review.md#preview-line-jump-native)中，从标题打开需翻三段，点击交接行无需翻段。参与者事先知道定位功能，首次接触的用户能否发现入口仍待验证。[编辑区离屏检查](../evaluation/phase1-long-project-value-review.md#从命中行进入编辑的离屏检查)确认更正草稿保留完整正文，但目标行在可见范围下方。未改动编辑器。
- **失败和过期结果。** [键盘测试](../../apps/radishmemory-desktop/src/ui/recall_profile_tests.rs)覆盖旧行失效后的重查和焦点恢复。[后台测试](../../apps/radishmemory-desktop/src/worker/tests/read_session.rs)覆盖非法位置、合成凭据拒绝和阻止重用失效视图。新入口的键盘操作和加密路径只有离屏证据。
- **文档与架构。** 核对工作区八个包的第一方运行依赖，保持既有节点归属和阶段状态。更新[宿主数据流](../architecture.md#阶段-1-本地资料库宿主边界)、[检索与阅读规则](../implementation/phase1-chinese-recall.md#preview-line-jump)和[架构与进度图](../architecture/architecture-map.html)。保留历史查阅结果的构建上下文。阶段 1、完整 P1-S05、跨平台和发布各自沿用既有验收条件。

## 日终检查

- 离线运行 `./scripts/check-repo.sh`，仓库基线、格式、严格 Clippy 和工作区全特性测试通过。合计 507 项通过、0 项失败、15 项按配置忽略，其中桌面端 118 项通过、1 项忽略。忽略项包含由父测试单独调用的子进程和手动性能测量。本次未重测性能。
- 用 SHA-256 逐一核对参与检查的桌面端 42 个 Rust 源文件，与 `dcfeb90` 的内容一致。随后的改动限于文档和架构图。
- 通过 `python3 -B scripts/check-repo.py --base-ref 9d7e21c` 核对当日提交范围。离线 Playwright 检查了架构图的 124 个节点、482 处证据链接和上下游关系，逐一搜索本次更新的 12 个节点。没有页面错误或外部请求。
