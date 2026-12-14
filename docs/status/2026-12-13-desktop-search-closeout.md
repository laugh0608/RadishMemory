# 2026-12-13 桌面检索与用户复核日终记录

## 提交范围

12 月 13 日（北京时间）以 `b81783f` 为开发起点。该版本已恢复检索结果的链接语义，包含离屏键盘回归。标题检索的早期实现见 [12 月 10 日记录](2026-12-10-desktop-search-closeout.md)。

首笔提交 `112c52c` 仅更新文档，检出该提交时 Rust 代码与 `b81783f` 相同。随后在本地 `dev` 分四笔提交 28 个 Rust 文件，包含实现和测试。下表按提交列出变化。原生复验发生在提交前，构建顺序与提交顺序不同，具体程序见[验收范围](#验收范围)。

## 代码与文档对照

| 路径与提交 | 12 月 12 日基线 `b81783f` | 12 月 13 日实现与验证 |
| --- | --- | --- |
| 新库与已有库 `373a1c1` | 新库默认 V1，可显式切换 V2 | 普通建库和从空库准备对象密钥都默认 V2。已有库不自动切换。V2 仍在本地明文 SQLite 保存标题和正文词项。[格式决策](../adr/0009-versioned-chinese-recall.md#2026-12-13-新库默认与跨字段查询) |
| 资料检索 `373a1c1` | V2 要求整组词在正文或标题一处命中 | 先列正文命中，再列仅标题命中。剩余名额可补入同一现行版本标题与单个正文片段的组合命中。已有 V2 无需重建。问答只采纳正文能独立匹配的结果。[检索与高亮](../implementation/phase1-chinese-recall.md#2026-12-13-组合检索与结果高亮) |
| 结果高亮 `7e08211` | 预览仅显示正文开头，回源按完整查询定位 | [桌面预览](../../apps/radishmemory-desktop/src/controller/search_preview.rs)按已提交查询标出标题和正文中的字面命中。正文开头未命中时可定位到后段，回源和对照沿用原文的字节范围。 |
| 键盘回源 `df2ec9a` | 结果链接可激活，打开原文或更正后重查会丢失焦点 | 键盘激活后根据新快照定位原文按钮或同一资料的结果。目标消失时回到查询框。macOS 明文原生窗口验证更正后的焦点，删除后同名干扰项由离屏测试覆盖。[Q06 对照](../evaluation/phase1-chinese-retrieval-baseline.md#2026-12-13-q06-原生键盘与刷新焦点) |
| 加密库切换 `5aba021` | 确认切换后，等待期间仍能看到旧资料 | 确认当帧撤下资料。合成凭据验证维护、目录和版本读取分别失败时的恢复。应用加载次数无法推算系统授权提示次数。[分步回归](../evaluation/phase1-chinese-retrieval-baseline.md#encrypted-search-credential-loads) |

## 验收范围

- [青屿灯展](../evaluation/phase1-long-project-value-review.md#2026-12-13-青屿灯展)使用键盘焦点修复后的 macOS 构建 `8d283fd15b80122e`。当时新库默认 V1。参与者回报首次误选，加词后找回，答完时窗口已启用 V2。此处及下文的构建标识均为程序 SHA-256 前缀。
- [组合搜索](../evaluation/phase1-chinese-retrieval-baseline.md#2026-12-13-组合搜索与高亮)和[加密库切换回源](../evaluation/phase1-chinese-retrieval-baseline.md#2026-12-13-macos-加密库组合搜索与回源)使用构建 `2c34efa0dd38ce34`。后续等待界面修复只在无窗口合成回归中验证。
- 同一组合搜索构建中，[南桥书市](../evaluation/phase1-long-project-value-review.md#2026-12-13-南桥书市)首次查询唯一命中。[松湖夏令营](../evaluation/phase1-long-project-value-review.md#2026-12-13-松湖夏令营)两次加词后才首次打开。保留排序与预览，尚无误选率变化的结论。
- [Q04 百来源复测](../evaluation/phase1-local-library-scale.md#2026-12-13-组合搜索离线复测)中，五条组合命中的重复查询 p95 为明文 11.56 ms、合成加密 314.00 ms。范围限于应用服务，未计入界面绘制或真实系统授权。
- [云帆剧社](../evaluation/phase1-long-project-value-review.md#2026-12-13-云帆剧社)使用构建 `b5ae4682a4829aa7`。参与者自行保存、更正，通过 v2 判断更正生效。独立副本复验现行原文与历史版本。原生窗口已关闭，合成资料与证据留在本机。当日尚未验证隔日找回。[12 月 14 日复核](../evaluation/phase1-long-project-value-review.md#2026-12-14-云帆剧社隔日找回)中，参与者从两条结果读对集合决定与物品清单。

离线运行 `./scripts/check-repo.sh`，格式、严格 Clippy 与全特性测试通过，489 项通过、15 项按配置忽略。已核对文件摘要。截至 `5aba021`，四笔提交涉及的 28 个 Rust 文件均与受测版本一致。完整 Q01、Q04、P1-S05 与跨平台验收继续开放。后续顺位见[当前状态](current.md#下次建议)，模块和证据见[架构与进度图](../architecture/architecture-map.html)。
