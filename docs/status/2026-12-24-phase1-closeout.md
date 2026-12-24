---
maintenance: frozen
---

# 2026-12-24 阶段 1 检索与加密库日终复核

**阶段 1 维持 macOS 桌面文本资料库有限技术验收。** 今天补齐了检索资格和加密资料异常处理的合成证据。[P1-S05 三平台核心技术验收](../evaluation/source-vault-matrix.md#s05)仍开放。下次从[当前状态](current.md#下次建议)接续。

## 提交与证据

按本地日期核对 `dev` 从 `a42c07f` 之后到 `e3affbb` 的 9 笔提交。下表列出测试最终所在提交。各批实际运行时的构建基线、追加断言及复跑范围保留在原记录。

| 提交 | 本次核对的实现与结论 |
| --- | --- |
| `73fab1b` | [文档与规划整改](2026-12-24-document-review.md)明确路线图、六条主线和子专题的分工，拆出实测记录，补索引、章节、图和复验命令检查。阶段 4 是完整 MVP 出口，伴侣体验在阶段 5。 |
| `2cd04f5` | [单条部分匹配](../evaluation/records/2026-12-24-query-revision.md)对照应用层重放与桌面离屏操作。保留搜索框手动改词、主动提交及引用回源。卡片选词只做实验，分行漏检和无答案误选风险仍在。 |
| `f5be998` | [Q05](../evaluation/records/2026-12-24-search-eligibility.md)直接调用 SQLite 正式检索接口，检查每轮资格表和 `matching_keys` 返回的全部键。受限强命中不能挤占合法结果的唯一位置。未观察 SQLite 内部求值顺序。 |
| `305dcfe` | [P1-S05 首批离线验证](../evaluation/records/2026-12-24-source-vault-offline.md)将凭据失败、发布中断、字段损坏、迁移与多版本删除回执对照到数据库、对象和应用结果。 |
| `86accb2` | [仓库治理](../governance/repository-governance.md#资产与单文件体量)在本地钩子和 PR 内加入体量检查。协作入口要求在请所有者决策时附上建议和理由。该提交位于 SF18 记录的测试基线与最终提交之间。 |
| `abba91a` | [SF18](../evaluation/records/2026-12-24-untrusted-markdown.md)通过加密导入、检索、删除及定向诊断检查。样本回环端口未见额外连接，五张记忆表为空。缺少全进程网络、模型调用与工具授权的独立计数。 |
| `d9342b0` | [SF08 和 SF05](../evaluation/records/2026-12-24-object-locators-and-export.md)分别核对 8 次引用冲突、3 组对象异常和 12 次同进程双库导出竞争。每次竞争只有一方发布完整原件，子进程仅用于检查写锁释放。 |
| `aea29bc` | [SF02](../evaluation/records/2026-12-24-source-governance.md)对照正文相同的两个来源，各自按敏感度和期限检索与解析引用。两个删除方向均保留另一份密文和治理。到期未测自动清除。 |
| `e3affbb` | [SF10](../evaluation/records/2026-12-24-publication-failures.md)从采集入口注入 11 个步骤的前置错误和一次部分写入错误。均无新增正式来源。9 组沿用密文，1 组重新封装，恢复后均只提交一次。2 组暂存残缺，读取器和重试均拒绝。 |

## 代码与文档对照

- 当日净改动涉及 24 个 Rust 文件，含合成样本。应用包在[开发依赖](../../crates/radishmemory-application/Cargo.toml)中为文件入口启用 `acceptance-test-support`，用于[同步两个导出请求](../../crates/radishmemory-file-entry/src/publication_test.rs)。Q05 和 SF10 的观测点受 `cfg(test)` 限制。工作区第一方运行依赖、`Cargo.lock`、数据库迁移和索引格式未变。
- [系统架构](../architecture.md#阶段-1-加密内容寻址-source-vault-边界)补明 SQLite 先保存待提交请求，再发布文件、提交正式引用并认证回读。[质量表](../evaluation/phase1-local-library-quality.md#q05-跨阶段交接)明确 Q05 观测点。[场景矩阵](../evaluation/source-vault-matrix.md#sf-matrix)区分 Unix 文件系统单测和待验的采集组合。
- [文档规范](../STANDARDS.md#5-索引与历史记录)补足两层文件预算与复验选择规则。共享脚本按路径分类，仓库检查器另限制 `docs/` 下 Markdown 的行数。保留原有冻结记录及其当时统计。

<a id="checks"></a>

## 验证与限制

- [SF10 最终代码回归](../evaluation/records/2026-12-24-publication-failures.md#回归与复核)在 macOS ARM64、Rust 1.96.0 和锁定依赖下完成。全仓通过 565 条、忽略 16 条。桌面、Source Vault、应用三包复跑通过 415 条、忽略 15 条。两轮均零失败，覆盖重叠。提交树与验证过的 9 个文件一致。日终复核只改文档。
- 本地核对当日范围的资产与体量检查。体量脚本按策略排除启用基线 `f5be998` 及祖先。`scripts/check-repo.py` 已有超限维度未增长，脚本给出提示并通过。
- 日终文档检查、仓库基线、66 条检查器测试及 M0 的 12 个合成场景通过。[架构与进度图](../architecture/architecture-map.html)保留 124 个节点及其状态、归属和 188 条直接依赖，核对 258 个来源与 712 处节点引用。修正窄屏长函数名溢出后，用离线无头 Chromium 在 1440、1024、768、390、320 像素宽度下逐一检查全部节点详情，均无横向溢出。搜索、筛选、上下游与证据链接复核通过，未见控制台错误或外部请求。
- 本批未使用真实系统凭据，未新增真人或原生窗口验收，未验证真实磁盘满、同步系统调用失败或断电。Windows、Linux、远端聚合检查和真实宿主证据独立补齐。SF13 仅登记在[后续事项](current.md#sf13)，本日未开展该组合验证。
