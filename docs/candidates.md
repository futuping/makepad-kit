# Makepad Kit 候选组件实验报告与统一取舍决策 (`X1`–`X3` · `K-057`..`K-064`)

本文件对应 [HANDOFF.md](../HANDOFF.md) 第 10 节（候选专项 · 八个有结论的实验）与 [docs/components.csv](components.csv) 中 `K-057` 至 `K-064` 八项候选。

所有候选实验代码严格隔离在默认关闭的可选特性 **`features = ["candidates"]`** 下（`crates/kit/Cargo.toml` 保持 `default = []`，门户目录 `PageId::component_count() == 56` 不掺入未入库候选）：

- **纯算法与状态协议**（`#![forbid(unsafe_code)]`，零 GUI/时钟/I/O 依赖）：
  - `X1`：[crates/model/src/candidates_x1.rs](../crates/model/src/candidates_x1.rs)（`ChartSeriesModel`、`parse_math_expression`、`ImageViewerModel`）
  - `X2`：[crates/model/src/candidates_x2.rs](../crates/model/src/candidates_x2.rs)（`CodeEditorExperiment`、`RichTextEditorExperiment`）
  - `X3`：[crates/model/src/candidates_x3.rs](../crates/model/src/candidates_x3.rs)（`EdgeEditorModel`、`TreeSelectModel`、`KanbanBoardModel`）
- **GPU 实验绘制部件与独立外部消费样例**：
  - 隔离部件模块：[crates/kit/src/candidates.rs](../crates/kit/src/candidates.rs)（`KitChartExperiment`、`KitImageViewerExperiment`、`KitEdgeEditorExperiment`）
  - 独立消费样例：[candidates_x1.rs](../tests/fixtures/kit-only/examples/candidates_x1.rs)、[candidates_x2.rs](../tests/fixtures/kit-only/examples/candidates_x2.rs)、[candidates_x3.rs](../tests/fixtures/kit-only/examples/candidates_x3.rs)
  - 双倍率（`2.0×` & `1.25×`）明暗主题自动化场景：[candidates_x1.py](../tests/scenarios/candidates_x1.py)、[candidates_x2.py](../tests/scenarios/candidates_x2.py)、[candidates_x3.py](../tests/scenarios/candidates_x3.py)

---

## 1. 一键复跑命令

在仓库根目录 Nix 开发环境中执行：

```sh
# 1. 纯模型单元测试（默认 56 项 vs 开启 candidates 64 项）
direnv exec . cargo test --locked -p makepad-kit-model
direnv exec . cargo test --locked -p makepad-kit-model --features candidates

# 2. 构建独立外部消费者三个候选实验样例并运行 2.0× / 1.25× 原生自动化验收
direnv exec . cargo build --locked --manifest-path tests/fixtures/kit-only/Cargo.toml \
  --features candidates --example candidates_x1 --example candidates_x2 --target-dir target
direnv exec . cargo build --locked --manifest-path tests/fixtures/kit-only/Cargo.toml \
  --features candidates,graph --example candidates_x3 --target-dir target
direnv exec . python3 tests/scenarios/candidates_x1.py
direnv exec . python3 tests/scenarios/candidates_x2.py
direnv exec . python3 tests/scenarios/candidates_x3.py
```

---

## 2. 构建体积变化、零符号隔离与第三方依赖/许可证核对

在同一环境（`Apple M1 Max` · `macOS 27.0.1` · `rustc 1.101.0` `--release` · Makepad `15cf31c3a0f67f762acf7c382b8322554b6415d3`）实测独立消费者 `tests/fixtures/kit-only` 产物体积与符号表：

| 目标产物 | 启用特性 | Release 二进制大小 | 相对最小消费者增量 | 说明 |
|---|---|---:|---:|---|
| `target/release/kit-only` | 默认（无可选特性） | `30,908,592` bytes | 基准 (`+0 B`) | `nm` 检索全部 8 个候选符号计数为 **`0`**；`cargo tree -e features` 仅含 `makepad-kit-model` `default` |
| `target/release/examples/candidates_x1` | `candidates` | `31,086,144` bytes | `+177,552` bytes (`+173.4 KiB`) | 含 `Chart`、`MathView`、`ImageViewer` 实验模型与 GPU 画布，**零新增外部 crate 依赖** |
| `target/release/examples/candidates_x2` | `candidates` | `31,148,816` bytes | `+240,224` bytes (`+234.6 KiB`) | 含 `50,000` 行 `CodeEditor` 与结构化 `RichTextEditor` 原型，**零新增外部 crate 依赖** |
| `target/release/examples/candidates_x3` | `candidates,graph` | `31,604,816` bytes | `+696,224` bytes (`+679.9 KiB`) | 含 `EdgeEditor`、`TreeSelect`、`Kanban` 及 `graph` 画布引擎 |

- **锁定上游 `15cf31c` 可复用内核许可证与依赖审计**：
  - `makepad-latex-math`（`widgets/families/rich_text` 已内置）：`MIT OR Apache-2.0`，仅依赖 `ttf-parser`，可与 `rich-text` 共用。
  - `makepad-code-editor`（`code_editor/`）：`MIT OR Apache-2.0`，引入独立 `makepad-code-language`、`makepad-cell-width` 与专用选区/词法状态机。
  - `makepad-widgets-markdown-editor`（`widgets/families/markdown_editor`）：`MIT OR Apache-2.0`，额外拉入 `makepad-code-editor`、`makepad-markdown-edit`、`makepad-pdf-write` 与 `makepad-font-subset`。

---

## 3. 八项候选统一决策表 (`K-057`..`K-064`)

> **计数边界**：以下 8 项均保持**候选（Candidate）**身份，与 56 项计划组件分开统计，不计入 v1.0 稳定组件数。表格中的“验证提交”对应引入 `X1`–`X3` 套件的本地 `main` 提交（可通过 `git log -1 --oneline -- docs/candidates.md` 精确查验）。

| 候选 ID 与名称 | 默认与边界用例键 | 复跑入口 | 实测数据规模与关键指标 | 已测平台 / 待验证平台 | 故障与边界复现结果 | 依赖与体积代价 | 推荐去向 | 改变该决策所需的新证据 |
|---|---|---|---|---|---|---|---|---|
| **K-057 Chart** | `chart/default`<br>`chart/outlier` | `candidates_x1.rs`<br>`candidates_x1.py` | `10,000` 点密集序列（含 `@3141` `+987.5` 单点尖峰、`@7207` `-742.25` 负向深谷、`5000..5025` `None` 断点与负基线区间）；64 桶 4 点保极值抽样仅绘 `185` 顶点且 100% 保留峰谷并精确映回 `original_index` | **已测**：macOS Apple Silicon (`Metal` `2.0×`/`1.25×` 明暗主题 + 无头单测)<br>**待验证**：WebGL2、Linux、Windows、真机读屏 | 切换 `Naive Stride` 均匀步长抽样立即复现 `@3141` 与 `@7207` 极值丢失；4 点桶抽样与断点分段完全保留极值且不在 `None` 区间误连线；反向注入丢弃桶内极值时 `x1_chart_*` 单测立即失败拦截 | `+0` 外部依赖；`X1` 整包增量 `+173.4 KiB`（`MIT OR Apache-2.0`） | **可选组件**（候选孵化，拟于后续版本单独设立 `charts` 可选特性） | 按 `HANDOFF.md` §04/05/11/12 补齐多序列图例、坐标轴刻度格式化、Web 门户交互页以及跨浏览器/Linux/Windows 分数倍率实测 |
| **K-058 CodeEditor** | `code-editor/default`<br>`code-editor/large-file-ime` | `candidates_x2.rs`<br>`candidates_x2.py` | `50,000` 行中英混排源码（`4,355,718` bytes）+ `L25000` 单行 `20,025` 字符超长行；Debug 模式下打开 `~5.0 ms`、`20k` 超长行视口横向裁剪切片 **`19–22 µs`**、全量 `50k` 行字面检索 `~7.8 ms` | **已测**：macOS Apple Silicon (`Metal` `2.0×`/`1.25×` + 无头单测)<br>**待验证**：Web DOM/Canvas IME 桥接、Linux、Windows | 多步中文拼音预编辑（`"zh" -> "zhongwen" -> "// 中文IME落词 "`）仅生成 **1 步**原子撤销；未知语法 `unknown-dsl` 安全退回纯文本编辑不崩溃；`20k` 超长行按列窗口截断避免整行 GPU 字形爆炸 | 原型零新增依赖；若接入完整语法高亮/LSP/Rope（如上游 `makepad-code-editor` 或 `ropey` + `tree-sitter`）将引入独立编辑内核与词法状态机 | **独立包**（建议独立仓库/crate，如 `makepad-kit-code-editor`） | 上游 `makepad-code-editor` 提供轻量稳定嵌入接口、补齐 Web 端 DOM `<textarea>` 与 Canvas 多行双向 IME 光标同步，且单线程 Wasm 增量受控（`< 500 KiB`） |
| **K-059 RichTextEditor** | `rich-text-editor/default`<br>`rich-text-editor/paste-roundtrip` | `candidates_x2.rs`<br>`candidates_x2.py` | 多段结构化块 + 字符范围样式（`Bold`、`http(s)/mailto` 链接）文档，严格独立于只读 `K-048 KitMarkdownView` | **已测**：macOS Apple Silicon (`Metal` `2.0×`/`1.25×` + 无头单测)<br>**待验证**：跨平台系统富文本剪贴板（HTML/RTF）、Web/移动端输入法 | 拼音预编辑合并为单步历史；`javascript:alert(1)` 与 `data:` 危险链接显式拒收；含 `<script>steal()</script>` 的跨段 HTML 粘贴被剥离脚本并安全拆段降级为纯文本；`RICH_V1` 导出再导入逐字符、样式区间与选区 100% 相等 | 上游 `markdown_editor` 连带拉入 `code_editor` + `pdf_write` + `font_subset`，远超通用组件库职责 | **独立包**（建议独立包，如 `makepad-kit-rich-editor`） | 形成剥离 PDF/字体子集化的独立块级文档内核，并在 macOS/Windows/Web/移动端完成真实系统 HTML/RTF 剪贴板与组合输入兼容矩阵 |
| **K-060 MathView** | `math-view/default`<br>`math-view/bad-expression` | `candidates_x1.rs`<br>`candidates_x1.py` | 同页混排合法块级公式、合法行内公式与 3 类异常公式（未知宏 `\unknownMacro`、括号失衡、超 `2048` 字符超长公式，嵌套上限 `20` 层） | **已测**：macOS Apple Silicon (`Metal` `2.0×`/`1.25×` + 无头单测)<br>**待验证**：WebGL2 数学字形集、Linux、Windows、读屏 Math 播报 | 3 条异常公式均在各自局部降级并把原始 LaTeX 暴露于只读可复制输入框，同页后续合法行内公式 `\sum_{i=1}^{n} x_i^2 \leq \infty` 正常渲染零阻塞 | 上游 `makepad-latex-math`（`MIT OR Apache-2.0`）仅依赖 `ttf-parser` 且已随 `makepad-widgets-rich-text` 编译，依赖可共用 | **可选组件**（候选孵化，可与 `rich-text` 共用数学排版依赖） | 核验数学专用 OpenType 字形资源体积与许可（如 KaTeX/Latin Modern Math OFL）、补齐基线对齐像素测试、Web 门户文档页及读屏替代文本审查 |
| **K-061 ImageViewer** | `image-viewer/default`<br>`image-viewer/cancel-large` | `candidates_x1.rs`<br>`candidates_x1.py` | `4096px` 单边像素上限、`32 MiB` 单图 RGBA 解码上限、`48 MiB` 有界 LRU 缓存；支持 `Fit`、`1:1`、指针拖拽平移与键盘 `+`/`-`/`0`/方向键 | **已测**：macOS Apple Silicon (`Metal` `2.0×`/`1.25×` + 无头单测)<br>**待验证**：Web 异步图像解码流、移动端双指缩放手势 | `A` 图加载中途切 `B` 图后，`A` 迟到回调被代次票据精准丢弃（`late_a_discarded=true`），不覆盖 `B` 亦不污染缓存；`12000×9000` 超大图触发明确错误占位；关闭视图后 `cache_bytes` 归零 | 原型复用现有 `KitButton`/`DrawQuad` 零额外依赖；真实业务大图解码格式（WebP/AVIF/TIFF/瓦片流）与鉴权策略强依赖宿主 | **应用范例**（推荐以宿主组合范例 + `ImageViewerModel` 票据/有界缓存模式提供） | 上游 `makepad-widgets` 在原生与 WebGL2 统一暴露可取消异步纹理上传接口，且至少两个独立应用需要固定 UI 外壳 |
| **K-062 EdgeEditor** | `edge-editor/default`<br>`edge-editor/cancel-bend` | `candidates_x3.rs`<br>`candidates_x3.py` | 多段折线控制点增删改、`0.5×`/`1.0×`/`1.25×`/`2.5×` 跨倍率命中、单次 `100` 步连续拖拽微移与键盘微调 | **已测**：macOS Apple Silicon (`Metal` `2.0×`/`1.25×` + 无头单测，内部裁剪框防止放大越界)<br>**待验证**：WebGL2、Linux、Windows、触控手柄热区 | `0.5×`/`1.0×`/`2.5×` 下屏幕命中与绘制几何完全一致（`zoom_parity=true`）；连续 `100` 次移动仅写 `1` 笔撤销；拖拽中途 `Escape`/失焦/删除目标边均无损还原原路径且零历史污染（`cancel_clean=true`） | 依赖 `graph` 实验特性（`K-042 NodeGraph`），无第三方外部依赖 | **暂缓**（待 `graph` 与 `K-042 NodeGraph` 从实验态稳定后再并入 `graph` 特性） | `K-042 NodeGraph` 完成多宿主 API 稳定化，且正交自动避障路由与三次贝塞尔切线手柄的数据持久化协议达成一致 |
| **K-063 TreeSelect** | `tree-select/default`<br>`tree-select/filter-parent` | `candidates_x3.rs`<br>`candidates_x3.py` | 多区域云集群树（含非可选父分组、`[disabled]` 受限节点、同名不同键叶节点 `us-east/prod` vs `eu-central/prod` 及异步懒加载分支 `ap-lazy`） | **已测**：macOS Apple Silicon (`Metal` `2.0×`/`1.25×` + 无头单测)<br>**待验证**：WebGL2、Linux、Windows、万节点虚拟化弹层 | 搜索 `"prod"` 自动保留祖先路径与禁用标记；临时高亮 `eu-central/prod` 不改动已提交 `us-east/prod`；折叠/空搜索后取消精确恢复原值并将键盘焦点退回触发按钮；过期异步展开结果被代次号拦截（`stale_guarded=true`） | `+0` 外部依赖，完全复用 `K-035 TreeView` 层级规则与 `K-010 Select` 稳定键契约 | **可选组件**（候选孵化，后续可在 `data` 或 `tree-select` 特性下正式产品化） | 接入 `KitHost` 万行虚拟化浮层窗口、对齐 `shadcn/ui` 弹层视觉度量并完成门户页面、键盘树导航与跨端浏览器验收 |
| **K-064 Kanban** | `kanban/default`<br>`kanban/reject-move` | `candidates_x3.rs`<br>`candidates_x3.py` | 3 列看板（含 `WIP <= 2` 约束列与 `Done` 空列），卡片跨列/列内排位与虚拟滚动窗口切片 | **已测**：macOS Apple Silicon (`Metal` `2.0×`/`1.25×` + 无头单测)<br>**待验证**：WebGL2、触控长按跨列边缘自动滚屏 | 指针拖放与 `"Move to…"` 键盘菜单生成逐字段一致的 `KanbanMoveIntent`（`intent_parity=true`），支持移入空列 `Done`；越界释放、宿主拒绝、拖拽中途列重排（`RevisionChanged`）及目标列被删 4 种异常均 100% 无损复位（`rollbacks_clean=true`） | `+0` 外部依赖，由宿主卡片模板 + 列表容器组合 | **应用范例**（推荐作为 Blocks 业务组合模板，而非基础原子组件） | 至少两个独立消费工程收敛出统一的泳道/卡片插槽/跨滚动容器拖拽物理契约，且无需业务自定义卡片布局分叉 |
