# Makepad Kit 全程开发交接手册

**交给 Gemini / Antigravity · v0.1 之后的组件、Web 门户与 v1.0 发布准备**

[仓库](https://github.com/futuping/makepad-kit) · [v0.1 参考快照](https://github.com/futuping/makepad-kit/tree/0492647385f46ea199d0e0127daee1faf9692e18) · [64 项清单](docs/components.csv) · [兼容矩阵](docs/compatibility.md) · [Web 门户](https://futuping.github.io/makepad-kit/) · [设置样例](https://futuping.github.io/makepad-kit/settings.html)

## 00　接到任务后立即做什么

> **发给 Gemini 的任务指令**
>
> 你负责在现有 Makepad Kit 仓库中完成本手册规定的全部开发。先读项目指令、下方接续记录和实际 Git 差异。沿用已有实现，从第一项未完成且依赖满足的工作开始，直接改代码、运行、观察真实界面、补测试和示例、更新文档。首轮从 A0 复现基线，随即交付 A1 的 K-013 TextArea。每批验收后继续下一批，直至 56 个计划组件、应用样例、Web 文档与原生用法、8 个候选验证及 1.0 的兼容和迁移工作全部有结论。不要在做完第一批、写好计划或做出静态展示后停下。
>
> 按本手册中每个 K 编号的行为契约和验收场景实现。面向全球开发者，只在现有 Web 门户展示组件。删除旧桌面 Gallery 是用户已确定的选择，不要恢复它。组件库继续支持原生应用，保留桌面测试和独立消费者。以 shadcn/ui Base 为视觉参照，保住现有输入、焦点和 Button 像素基准。每批保留能复跑的证据，更新接续记录后继续。遇到真实的平台或权限阻塞，写明缺什么、受影响的工作和补测步骤，继续所有可独立完成的任务。不要以占位组件、模拟成功、跳过失败断言或降低门槛代替交付。部署、推送和正式发布遵守仓库及用户授权边界。

**这份文件是独立的开发说明。** 实施时需要可读写的源码工作区。旧规划中的组件表、批次、依赖、接口选择、测试、平台验证和收尾条件已整理在这里。拿到附件时，优先查工作区里更新的接续记录，避免把旧快照覆盖到新代码上。

### 接续记录 · 每批完成或切换会话时更新此处

| 项目 | 当前值 |
|---|---|
| 核对基点 | `0492647385f46ea199d0e0127daee1faf9692e18`（清理前参考点）→ `26af2ed8d8a41d4fcc657fe98dac05b1fcbdaaba`（旧桌面 Gallery 退役）→ `ad5fe82`（交接手册基线）。Cargo 包版本 `0.0.1`，`publish = false` |
| 已有交付 | **v0.1 + v0.2 + v0.3 + v0.4（`7de714c`）+ v0.5 全量收官 `D1`..`D4`（`01aa1b2`、`dcae56d`、`33cb7ac` + `D4`）共全部 56/56 计划组件与 5 个交互式 Blocks**：K-001 至 K-012 常驻 + `forms`（K-013..020，含万项 `ComboBoxVirtualWindow`）+ `overlays`（K-021..022）+ `feedback`（K-023..026、K-038 `KitEmptyState`、K-055 `KitSkeleton`）+ `workbench`（`CommandRegistry`/`CommandInvoke` + K-027..033、K-045 `KitInlineRename`）+ `data`（K-034..037、K-039）+ `dock`（K-040 `KitDockLayout`）+ `graph` 实验特性（`RebasedCanvasCamera` vs `FixedOrigin32kCamera` 原型对照、K-041..044 + 双空间索引 + 三级 LOD）+ `inspector`（K-046 `KitPropertyGrid`、K-047 `KitInspectorPanel`）+ `rich-text`（K-048 `KitMarkdownView`）+ `adaptive`（K-049 `KitDrawer`、K-050 `KitNavigationStack`）+ `pickers`（K-051 `KitDatePicker`、K-052 `KitTimePicker`、K-053 `KitColorPicker`、K-054 `KitTagInput`）+ `dropzone`（K-056 `KitFileDrop`），每窗独立 `KitHost`（跨窗 `sweep_lock` 与 `Escape` 隔离），63 个 Web 页面含全部 56 个组件页与 5 个 Blocks（`#workspace-settings`、`#create-project`、`#data-workbench`、`#graph-studio`、`#adaptive-workspace`），窄屏 `390px`/`320px`/`667×375` 响应式导航/检索/代码复制与首错可见性适配，分平台逐组件真实能力矩阵，`10k` 列表/网格与 `1k/3k` & `10k/30k` 图画布五轮 Release Metal 性能报告，两套 Button 视觉基准（`99.693%` / `99.738%`） |
| 当前任务 | **全计划批次 `A0`..`A8`（`0797e4a`）、`B1`..`B6`（`22f0349`）、`C1`..`C4`（`7de714c`）、`D1`..`D4`（`308d497`）、`X1`..`X3`（`d32d076`）、`Q`（`fec512f`）、`R1`（`164faf7`）与 `R2` 本地收官演练已全部验收**（`main` 本地提交就绪，严格遵守未授权不执行 `git push` / `crates.io` 发布边界） |
| 下一次可见成果 | 待用户授权后执行 `git push origin main` 触发 `.github/workflows/pages.yml` 与 `Desktop` 工作流并复验线上 GitHub Pages，或在 Linux / Windows / 移动真机与系统读屏环境下补测 `docs/compatibility.md` 待验证列 |
| 尚欠证据 | 非 Button 常驻组件的独立冻结浏览器 PNG 对照图、Windows 和 Linux 真机图形会话、系统原生拼音候选窗与读屏（VoiceOver/NVDA）、Safari/Firefox 及移动真机。已如实分列于 [docs/compatibility.md](docs/compatibility.md) |
| 接续办法 | 执行第 02 节检查及 `tests/consumers/lite-settings`、`tests/consumers/studio-workspace` 独立消费回归；如需上线，获用户明确授权后推送并按第 13 节以 40 位完整 SHA 核验工作流与线上双入口 |

**读法**　第一次接手读 00–05，按当前版本读 06–10，每个任务都用 11–12 收尾，完整发布准备见 13。要查某个组件，搜索 `K-037` 或 `data-grid/default`。要恢复中断，先读本表和最后一条记录。

[任务表](#queue) · [基线与运行命令](#baseline) · [架构](#architecture) · [组件开发示范](#vertical) · [视觉与交互](#design) · [v0.2](#forms) · [v0.3](#workbench) · [v0.4](#graph) · [v0.5](#adaptive) · [候选](#candidates) · [质量](#quality) · [平台](#platforms) · [1.0](#release)

<a id="queue"></a>

## 01　范围、产品目标与任务表

**只有一个组件展示入口。** 沿用 `apps/gallery/src/web_shell/` 和 GitHub Pages 的 Docs、Components、Blocks。`makepad-kit-gallery` 是构建门户的 Cargo 包名。其两个二进制目标是 `makepad-kit-web` 与 `makepad-kit-settings`，共享一套页面代码。没有需要并行维护的桌面展示产品。若旧工作区说明仍要求同时维护独立桌面画廊或逐个遍历 68 条 Story，这两项已由本轮用户的清理要求取代。测试用的原生窗口继续承担字体、语义、键盘与集成回归。

一个已有 Makepad 应用可以只接入一枚 Button，也可以逐步采用工作台、数据网格和节点画布。保持一个主要入口 `makepad-kit`。使用同一套组件实现网站预览和嵌入式范例。用三条业务路径检验库的可组合性。

1. **设置与创建项目**。用户能修改设置、用中文检索项目所有者、修复错误、取消回退，再成功创建一次。检验受控输入、浮层和异步行为。
2. **数据工作台**。用户在树中选文件，在万行网格编辑记录，通过快捷键或工具栏执行同一命令，重开后恢复布局。检验大数据、命令与多窗口。
3. **节点工作区**。用户缩放、框选、连线、移动、改名、批量改属性和撤销。图模型、文件和历史都由独立宿主持有。最后在窄屏用触控和键盘完成这些流程中明确支持的子集。

### 如何计算完成度

- **56 个计划组件**分为基础与操作 4、布局与容器 5、输入与表单 17、浮层与菜单 4、状态与反馈 6、导航与命令 6、数据与集合 5、图编辑 4、工作区编辑 3、内容与图像 2。现有 12 个，余下 44 个。变体、宿主、演示和辅助类型不另计。每个组件均要交代码、可操作场景和验收证据。
- **8 个候选** K-057 至 K-064 逐项完成独立实验、验证和取舍记录。具备条件的交付可选实验实现。保留原规划的候选身份，未验证或不适合入库者不能计入稳定数。第 10 节规定每项至少做到哪一步。
- **v1.0** 要求完整核对 64 项去向、所有版本的集成样例、兼容面和两轮升级。可以只承诺有证据的稳定子集。开发完成、平台已测、接口稳定、已公开发布要分别记录。

### 批次和前置关系

按表从上往下做。批次内优先满足各组件的依赖。`Q` 持续补证。`A8` 等集成验收必须覆盖本版本全部前置批次。关闭某个可选特性后，其他明确独立的特性仍能工作。后续状态用「待做 / 进行中 / 待补证 / 受阻 / 已验收」。已验收时附代码提交与复验入口。

| 批次 | 前置 | 工作与交付 | 状态 |
|---|---|---|---|
| M | 已有 | K-001 至 K-012、KitHost、设置、Web 门户与独立测试，按第 02 节回归 | 已实现，平台分列 |
| A0 | M | 确认实际基点、配置、两个工作区的锁文件、基线与未知改动 | 已验收（`scripts/check-ui` + `scripts/build-web` + Chromium 双入口复验） |
| Q | A0 | 为旧组件逐项补视觉基准、双窗和三桌面证据，随每批核销 | 已验收（macOS Apple Silicon `2.0×`/`1.25×` 明暗与 `320px` + 纯常驻双窗 `resident_audit_q.py` + `shadcn-captions` SHA-256 锁定已核销；Windows/Linux 真机桌面列保持待补证） |
| A1 | A0 | K-013，首个可选组件，连通门户目录、独立消费和基准 | 已验收（`1423434`，`forms` 特性、`KitTextArea`、`#textarea`、`advanced_forms.py`） |
| A2 | A1 | K-014、018，密码安全与组合输入检索 | 已验收（`952c5bb`，`KitPasswordInput`、`KitSearchInput`、`#password-input`、`#search-input`、`advanced_forms.py`） |
| A3 | A1 | K-015、016、017，数值校验、组焦点、连续操作事务 | 已验收（`9b33946`，`KitNumberInput`、`KitRadioGroup`、`KitSlider`、`#number-input`、`#radio-group`、`#slider`、`advanced_forms.py`） |
| A4 | A1 | K-021、022，通用锚定面板、分层菜单和关窗清理 | 已验收（`15b59e6`，`overlays` 特性、`KitPopover`、`KitContextMenu`、`#popover`、`#context-menu`、`advanced_overlays.py`） |
| A5 | A2、A4 | K-019，按稳定键异步选择，测试乱序和失效 | 已验收（`49a5c89`，`forms` 特性、`KitComboBox`、`#combobox`、`advanced_forms.py`） |
| A6 | A3、A5 | K-020，表单草稿、错误定位、单次提交及失败回退 | 已验收（`9a82cfc`，`forms` 特性、`KitForm`、`#form`、`advanced_forms.py`） |
| A7 | A1 | K-023–026，通知队列、状态展示与减少动效 | 已验收（`eda27b7`，`feedback` 特性、`KitToast`、`KitAlert`、`KitBadge`、`KitProgress`、`#alert`、`#badge`、`#progress`、`#toast`、`feedback.py`） |
| A8 | A1–A7 | 创建项目样例、Settings 回归、三个开关组合、v0.2 报告 | 已验收（`0797e4a`，`#create-project` Block、`create_project.py`、五组特性矩阵、Settings 回归） |
| B1 | A8 | K-031、032，统一命令与快捷键录制 | 已验收（`e0eae68`，`workbench` 特性、`KitCommandPalette`、`KitShortcutRecorder`、`#command-palette`、`#shortcut-recorder`、`workbench_controls.py`） |
| B2 | B1 | K-027–030、033，命令入口、导航与面板布局 | 已验收（`d90019a`，`workbench` 特性、`KitToolbar`、`KitTabs`、`KitSidebar`、`KitSplitPane`、`KitBreadcrumb`、`#toolbar`、`#tabs`、`#sidebar`、`#split-pane`、`#breadcrumb`、`workbench_controls.py`） |
| B3 | A8 | K-034、035，变高回收、树与稳定选择 | 已验收（`a86b1c2`，`data` 特性、`KitVirtualList`、`KitTreeView`、`#virtual-list`、`#tree-view`、`data_controls.py`） |
| B4 | B3 | K-036–039，小表、网格、空态和分页 | 已验收（`4489da7`，`data` + `feedback`、`KitTable`、`KitDataGrid`、`KitEmptyState`、`KitPagination`、`#table`、`#data-grid`、`#empty-state`、`#pagination`、`data_controls.py` + `feedback.py`） |
| B5 | B2、B4 | K-040，Dock 迁移、容错恢复及多窗隔离 | 已验收（`5bffb0e`，`dock` 特性、`KitDockLayout`、`#dock-layout`、`dock_controls.py` 双系统窗口隔离） |
| B6 | B1–B5 | 双窗数据工作台，万行性能原始数据与恢复测试 | 已验收（`22f0349`，`#data-workbench` Block、`examples/workbench.rs` + `workbench.py` 双窗全流程、五轮 Release 万行 Metal 性能报告、万项 `ComboBox` 虚拟窗口与跨窗 `sweep_lock`/`Escape` 隔离） |
| C1 | B6 | K-041、044，相机原型对照、坐标和视口命令 | 已验收（`1d2ca42`，`graph` 实验特性、`RebasedCanvasCamera` vs `FixedOrigin32kCamera` 原型对照、`KitCanvasViewport`、`KitGraphControls`、`#canvas-viewport`、`#graph-controls`、`graph_controls.py`） |
| C2 | C1 | K-042、043，图事务、命中、连线和缩略导航 | 已验收（`5015a04`，`graph` 实验特性、`KitNodeGraph`、`KitMiniMap`、`#node-graph`、`#mini-map`、`node_graph.py`） |
| C3 | B6 | K-045–048，改名、属性、检查器、文档展示 | 已验收（`aa6f1c0`，`workbench`/`inspector`/`rich-text`、`KitInlineRename`、`KitPropertyGrid`、`KitInspectorPanel`、`KitMarkdownView`、`#inline-rename`、`#property-grid`、`#inspector-panel`、`#markdown-view`、`inspector_controls.py`） |
| C4 | C1–C3 | 独立图工作区、撤销证明、大图测量与最小依赖检查 | 已验收（`7de714c`，`#graph-studio` Block、`examples/graph_studio.rs` + `graph_studio.py` 键鼠与纯键盘双轮撤销往返、`1k/3k` & `10k/30k` 五轮 Release 测量、最小消费者零图依赖） |
| D1 | C4 | K-049、050，宽窄切换和导航栈 | 已验收（`01aa1b2`，`adaptive` 特性、`KitDrawer`、`KitNavigationStack`、`#drawer`、`#navigation-stack`、`adaptive_controls.py`） |
| D2 | A8 | K-051–054，日期、时间、颜色与标签 | 已验收（`dcae56d`，`pickers` 特性、`KitDatePicker`、`KitTimePicker`、`KitColorPicker`、`KitTagInput`、`#date-picker`、`#time-picker`、`#color-picker`、`#tag-input`、`picker_controls.py`） |
| D3 | A8 | K-055、056，占位与可替代文件导入 | 已验收（`33cb7ac`，`feedback` + `dropzone` 特性、`KitSkeleton`/`KitSkeletonRegion`、`KitFileDrop`、`#skeleton`、`#file-drop`、`content_input_controls.py`，达成 56/56 计划组件） |
| D4 | D1–D3 | 同一草稿跨宽窄与输入模式，分平台逐组件能力表 | 已验收（`308d497`，`#adaptive-workspace` Block、`examples/adaptive_workspace.rs` + `adaptive_workspace.py` 键鼠与纯键盘双向草稿往返、`320px`/`390px`/`899px`/`900px`/`1380px`/`667×375` 多视口与全量 `scripts/check-ui` 回归、`docs/compatibility.md` 分平台逐组件能力矩阵） |
| X1 | D4 | K-057、060、061，内容与媒体实验 | 已验收（`candidates` 隔离特性、`KitChartExperiment`/`parse_math_expression`/`KitImageViewerExperiment`、`examples/candidates_x1.rs` + `candidates_x1.py`、`docs/candidates.md`） |
| X2 | D4 | K-058、059，两个编辑器的真实交互原型与引擎决策 | 已验收（`candidates` 隔离特性、`CodeEditorExperiment` 50k 行 + 20k 长行 / `RichTextEditorExperiment` 结构化块与往返、`examples/candidates_x2.rs` + `candidates_x2.py`、`docs/candidates.md`） |
| X3 | D4 | K-062–064，路径编辑、树选择和看板 | 已验收（`candidates` 隔离特性、`KitEdgeEditorExperiment`/`TreeSelectModel`/`KanbanBoardModel`、`examples/candidates_x3.rs` + `candidates_x3.py`、`docs/candidates.md`） |
| R1 | A8、B6、C4、D4、Q、X1–X3 | 逐项审查、两个独立消费者、两轮升级、候选结论与迁移文档 | 已验收（`164faf7`，`docs/release-audit.md` + `release_audit_covers_all_64_*`、`tests/consumers/lite-settings` & `studio-workspace` 独立持锁、`ad5fe82 -> 22f0349 -> HEAD` 两轮升级回退实测、`docs/migration.md`、`CHANGELOG.md`、`CONTRIBUTING.md`、`ci.yml` 特性矩阵） |
| R2 | R1 | 干净克隆演练、授权范围内准备交付、逐项列明限制与版本证据 | 已验收（`$TMPDIR` 干净 `git clone` + 精确 40 位 Git `rev` 外部消费演练、全量 21 场景 `scripts/check-ui` + `99.693%`/`99.738%` M0 基准、`scripts/build-web` 生产子路径双入口 `ego-browser` 实测与 `Cmd+K` 五级相关性排序、`nix flake check`、零 `$HOME` 路径卫生及最终对抗性自省） |

缺少真机时把对应验收标为待补证，不宣告该平台完成。原规划按单人全职估算 v0.2 约 4–6 周、v0.3 约 6–9 周、v0.4 约 6–10 周、v0.5 约 4–7 周。用实际进度重估，时间不作通过条件。

<a id="baseline"></a>

## 02　A0 · 复现现状并保护已有功能

### 在哪个仓库操作

工作区通常位于 `~/makepad-kit`。先核对目录、分支、远端和用户改动，已有工作区直接复用。新机器优先通过交接包恢复完整 Git 仓库。若从 [futuping/makepad-kit](https://github.com/futuping/makepad-kit) 克隆，先核对远端是否已包含本地清理提交或同等改动，确认仅有两个门户二进制入口再继续。手册快照只用来比较，禁止直接重置用户分支。阅读本机与项目适用的 `AGENTS.md`（若有）、[README](README.md)、[工作区清单](Cargo.toml)、[开发环境](flake.nix)、锁文件与两条 CI 工作流。即使本地指令文件未跟随克隆，也按本手册保留工程约束。

```sh
cd "$HOME/makepad-kit"
git rev-parse --show-toplevel
git status --short --branch
git remote -v
git log -5 --oneline
git diff --stat
git diff --cached --stat
git rev-parse HEAD
```

复用 `.envrc` 的 `use flake` 与 `flake.lock`。新路径审阅配置后运行 `direnv allow .`，逐条显式加载。没有 direnv 时将 `direnv exec .` 换成 `nix develop --no-update-lock-file --command`。Rust、Python、Pillow、Binaryen 及一次性工具均走 Nix。不要装另一套 rustup、全局 Python 包或改系统 flake 来解决单仓问题。Shell 默认面向 Apple Silicon macOS 与 x86_64 Linux。其他平台先设计可复现的工具链和执行宿主，能力未落地时记缺口。

### 可直接运行的检查

```sh
nix flake check --no-update-lock-file
direnv exec . rustc --version
direnv exec . cargo --version
direnv exec . cargo fmt --all -- --check
direnv exec . cargo clippy --workspace --all-targets --locked -- -D warnings
direnv exec . cargo test --workspace --locked
direnv exec . cargo build --locked -p makepad-kit-gallery --bins
fixture=tests/fixtures/kit-only/Cargo.toml
direnv exec . cargo fmt --manifest-path "$fixture" -- --check
direnv exec . cargo check --manifest-path "$fixture" --all-targets --locked
direnv exec . cargo test --manifest-path "$fixture" --example navigation --locked
direnv exec . python3 -m unittest discover -s tests/visual -v
direnv exec . scripts/check-ui
```

首条命令单独运行设置集成测试样例，关闭后用后两条命令预览网站。`scripts/check-ui` 要有桌面会话，它自己启动隐藏窗口，保存 `target/scenarios/` 下本轮输出，在 `target/tools` 安装匹配当前上游的 Remote。保留打印的实际目录，避免读取别人的最新文件。`scripts/build-web` 会清空自己的输出目录，只能指向专用产物目录。

```sh
direnv exec . cargo run --locked --manifest-path tests/fixtures/kit-only/Cargo.toml --example settings
direnv exec . scripts/build-web
direnv exec . python3 -m http.server 8080 --bind 127.0.0.1 --directory target/web-dist
```

浏览 `http://127.0.0.1:8080/` 和 `/settings.html`，按第 12 节操作。完成后停止自己启动的服务。两个工作区分开跑，避免 Cargo 特性合并让丢失的依赖看似可用。只做某一项修复时可先运行 `direnv exec . cargo test --locked -p makepad-kit text_input`，合批仍需跑全套。出现基线失败时记下复现步骤、提交、日志和差异，将既有故障与本次变化分开。

### 当前实现与证据

| 范围 | 源码快照与复测 | 接手时要保留 |
|---|---|---|
| 依赖 | Makepad `15cf31c3a0f67f762acf7c382b8322554b6415d3`，Rust 2021，主库 `default = []`、上游 `default-features = false` | 主工作区与独立 fixture 各有自己的 Cargo.lock。源码、CLI、Wasm 打包器同 rev，不能编辑 Cargo 缓存 |
| 本次本地检查 | Apple Silicon macOS，Rust/Cargo 1.101.0、Python 3.14.11。Nix、格式、Clippy、独立项目全目标检查通过。Rust 共 21 项通过，工作区 Kit 15、model 3、Web 目录 2，独立导航测试另 1。视觉比较器离线测试 3 项通过 | 门户目录、浮层与输入选区测试都要持续执行，数量只用于定位遗漏 |
| 原生交互 | 键盘和 Button 基准合并在独立 `navigation` 测试窗口，`captions` 仍独立取样。另有 `foundation`、`forms`、`overlays`、`settings` 的 2× / 1.25× 窗口场景 | 每次按当前工作区重跑，区分真实 OS 候选窗与注入事件，区分桌面截图与无头单测 |
| Web | 实际构建门户与设置两个 Wasm 文件，SHA-256 与清理前相同。本地 Chromium 复验三栏导航、明暗切换、混排输入、下拉框嵌套在对话框内的双 Esc、取消恢复与零回声 | 既有 Chromium 交互记录见兼容表。此次没有重新部署或复验线上站点。组件单测不能代替浏览器验收 |
| 允许宣称 | 已有 12 个组件与设置样例。Web 门户提供公开展示，独立工程用来验证外部消费 | 不能从 Apple Silicon 证据推断 Windows、Linux、其他浏览器、真机、系统读屏或所有组件像素已达标 |

### M · 12 项回归契约

下表的用例键取自 `docs/components.csv`。它们是稳定标识，并不表示网站已有同名路由。最后一列是回归场景简记。`Kit` 前缀是公开脚本名的一部分。表中像素为逻辑像素。尺寸和表面不再额外计件。旧组件也要补本手册的 Q 任务。

| 编号与组件 | 默认用例键 | 不可破坏的行为与规格 | 复验场景 |
|---|---|---|---|
| K-001 Label | `label/default` | 正文 Medium 14、弱化 Regular 14、说明 Regular 12、标题 SemiBold 16。同基线处理空串、中英和截断，语义保留全名 | `label/baseline`、`label/ellipsis` |
| K-002 Icon | `icon/default` | 12/14/16/20 方框，24×24 Lucide 画布。纯装饰不单独播报，具名图标有图像语义，缺失保持尺寸 | `icon/named`、`icon/missing` |
| K-003 Divider | `divider/default` | 横竖 1px，带字双段。按设备像素取整，分数倍率不断裂 | `divider/vertical`、`divider/labelled` |
| K-004 Button | `button/default` | 六表面，24/28/32/36 高，圆角 8/8/10/10，字 12/12.8/14/14。沿用 ButtonAction，鼠标、Space、Enter 各一次，禁用零次 | `button/disabled`、`navigation`、两组冻结像素 |
| K-005 IconButton | `icon-button/default` | 五表面，24/28/32/36 方框，图标 12/16/16/16。有名称，提示不覆盖名称，禁用跳过焦点 | `icon-button/tipped`、`icon-button/disabled` |
| K-006 TextInput | `text-input/default` | 28/32/36 高。选词回车不提交，外部差量回写保选区和撤销，异步字体就绪后重排，密码与只读不误编辑 | `text-input/invalid`、`text-input/read-only`、中英文拖选单测 |
| K-007 CheckBox | `check-box/default` | 16×16，三态 Off/On/Mixed。长标签折行、Space 切换、受控拒绝不回声 | `check-box/mixed`、`check-box/controlled` |
| K-008 Switch | `switch/default` | 32×18 或 24×14，约 140ms。Switch 两态，点击、拖动和键盘结果一致。标签在前时胶囊不溢出 | `switch/checked`、`switch/controlled` |
| K-009 Field | `field/default` | 标签、必填、32 高输入和描述/错误纵排，间距 6。标签可点，关系完整，长错误不挤压编辑区 | `field/error`、`field/required` |
| K-010 Select | `select/default` | 32/28 高触发器，28 高选项，4 内边距。重排保 ID，禁用旧值仅从恢复接口写回，超高列表可滚动 | `select/reorder`、`select/disabled`、模态内选择 |
| K-011 Tooltip | `tooltip/default` | 12×6 内边距，最大宽 260，间距 6。贴边翻转，多行折行，滚动和延迟布局不跳动，锚点卸载即消失 | `tooltip/bottom`、`tooltip/side` |
| K-012 Dialog | `dialog/default` | 默认宽 420、圆角 14。矮窗内容可滚动，初始焦点是真实停靠点，Esc 一次退一层，无穿透，关闭恢复触发者 | `dialog/destructive`、嵌套下拉、触发者声明在后 |

**保留设置样例作为端到端回归。** 打开 [settings.rs](tests/fixtures/kit-only/examples/settings.rs)，以 `Committed#1` 为初始快照。未启用 SSO 时拒绝受控 2FA，非法 slug 在明暗切换后保留草稿并阻止保存。修改区域后，放弃更改应能恢复已禁用的历史选项 `eu-legacy`，且 `Echoes: 0`。确认框内先按 Esc 关下拉，再按 Esc 关对话框。Keep editing、关闭叉、遮罩、校验失败均保持原快照。最后真正 Apply 一次才到 `Committed#2`。原生和 Web 入口都做一遍。

<a id="architecture"></a>

## 03　架构决策与可修改的位置

### 保留什么，扩展什么

[GPUI Kit](https://github.com/longbridge/gpui-kit/tree/f7dce873252bae9074ea25b603eee92195c049e1) 的统一入口和独立消费者验证、[Rune](https://github.com/anomalyco/rune/tree/6d5395fc40c7f0dcfb369b9ce2533d0a714713c8) 的行为与视觉分离是原规划的参考。这里沿用 Makepad 的窗口、DSL、排版、输入法、事件和绘制。优先复用上游可用行为。只差外观就派生模板，需要多个部件就组合，需要业务无关规则再加适配层。决定自绘前，先用最小失败例指出上游缺口。

```text
GitHub Pages
  index.html / settings.html ── 两个入口 ── 同一个 web_shell
                                             │  只调用公开 API
独立使用方 / 测试工程 ───────────────────────┤
                                             ▼
                                makepad-kit（唯一常用入口）
                           ┌──────────┼───────────┐
                         主题与资源   组件与行为   窗口内浮层协调
                           └──────────┼───────────┘
                            ┌─────────┴───────────┐
                     makepad-kit-model       makepad-widgets
                      纯算法与数据协议         同一 rev 的运行时
```

| 要改什么 | 从这里开始 | 修改边界 |
|---|---|---|
| 纯状态、尺寸、选择 | [model](crates/model/src/lib.rs) | `#![forbid(unsafe_code)]`。用普通 Rust 数据和显式输入测试。现有 `SelectOption`、`step_enabled_option_index` 可复用。增长后按领域分文件，不依赖 Cx、WidgetRef、I/O、时钟或主题 |
| 新组件和 API | [模块表](crates/kit/src/components/mod.rs) · [公共入口](crates/kit/src/lib.rs) | 一个简单组件一个文件，复杂组件再分子模块。同步 `prelude`、必要的 WidgetExt / Ref、脚本注册和命名空间。基础模板保留上游 Ref/Action |
| 颜色、字体、图标 | [主题](crates/kit/src/theme.rs) · [字体](crates/kit/resources/fonts/README.md) · [图标](crates/kit/resources/icons/README.md) | 组件用 `mod.kit.palette`、`mod.kit.icons`。Web 门户自己的导航主题只负责站点外壳 |
| 焦点、禁用、菜单 | [navigation](crates/kit/src/navigation.rs) · [host](crates/kit/src/components/host.rs) · [dialog](crates/kit/src/components/dialog.rs) | Tab 停靠与输入方式由 navigation 协调。Host 以绘制 pass 区分窗口，协调菜单、提示、模态栈。Dialog 持有内容和结果。别让三处重复消费 Esc |
| 真正的输入适配 | [text_input](crates/kit/src/components/text_input.rs) · [field](crates/kit/src/components/field.rs) | 复用内部 TextInput 的排版、组合态、语义和撤销。包装层负责必要的兼容，Field 提供标签、描述、错误关系 |
| 门户目录与预览 | [catalog](apps/gallery/src/web_shell/catalog.rs) · [pages_a](apps/gallery/src/web_shell/pages_a.rs) · [pages_b](apps/gallery/src/web_shell/pages_b.rs) | 文档导航、真实控件、示例片段、页内目录、搜索词、复制入口。后续按领域增设页面模块 |
| 门户交互和布局 | [PortalState](apps/gallery/src/web_shell/mod.rs) · [站点控件](apps/gallery/src/web_shell/widgets.rs) · [站点主题](apps/gallery/src/web_shell/theme.rs) | 路由、预览动作、搜索、页内定位、断点、设置数据。Kit 不依赖门户状态 |
| 消费与自动化 | [外部工程](tests/fixtures/kit-only/Cargo.toml) · [场景](tests/scenarios) · [原生检查入口](scripts/check-ui) | fixture 是独立 workspace，仅从 Kit 接入，覆盖公开 API。保持最小消费者，其他例子各有明确的验证目标 |
| 构建和持续集成 | [Web 构建](scripts/build-web) · [Desktop CI](.github/workflows/ci.yml) · [Pages](.github/workflows/pages.yml) | 本地检查、无图形 CI、Web 打包、部署四种证据分开。网站分发包仅装入本轮选中的两个 Wasm 和配套资源 |

### 公开接入与状态流

接入时以 [最小消费者](tests/fixtures/kit-only/src/main.rs) 的完整可编译例子为准。已有应用复用自身 `AppMain`，一个应用只启动一次。每次脚本求值都按此顺序注册。

```rust
// 在应用 crate 根导入
pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;
kit_app_main!(App);

// 下列方法放在已有的 impl AppMain for App 中
fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
    makepad_widgets::script_mod(vm);
    makepad_kit::script_mod(vm);
    self::script_mod(vm)
}
```

脚本内引入 `use mod.kit.*`。常规应用每个 Window 的 body 末尾挂一个 `host := KitHost{}`。仅做简单组件共存验证且不需要浮层的最小 fixture 保持精简。门户已经通过 `register_all` 注册两层，页面不要再注册。`kit_app_main!` 声明四套字体，资源路径同时检查 `KIT_FONT_ASSETS` 和宏各分支。保留 Rust 2021 和同一份上游依赖。

| 数据 | 谁写入 | 对外契约 |
|---|---|---|
| 已提交值、工程模型、持久化、异步请求与权限 | 应用 | 接受或拒绝意图。拒绝后可恢复已提交值，异步结果必须与目标 ID 和当前代次匹配 |
| 草稿、焦点、组合输入、撤销、选区 | 输入控件与适配器 | 保留原有编辑器。`sync_external_text` 用于无回声差量回写，`set_text_reset` 只用于明确重置。组词冲突按策略延后 |
| 高亮候选、请求代次、拖动预览 | model 或组件私有状态 | 预览不提交。取消、目标移除、失捕或修订冲突使当前操作失效。丢弃旧响应时不能复活已关闭的 UI |
| 菜单、提示、模态、通知与焦点返回点 | 当前窗口的 Host 和控件 | 只保留有效弱引用与当前 Area。关窗、卸载、失效时清计时器、回调和锁。窗口 A 的操作不关闭 B 的菜单 |
| 主题、密度、语言与时间格式 | 宿主配置 | 当前主题按 Cx 共享。用户文案、日期和格式由应用提供。不要把站点文案或业务字段写进通用组件 |

**一次有效操作只允许一次业务意图。** 既有 Button 用 `.clicked(actions)`，TextInput 用 `.changed(actions)` / `.returned(actions)`，CheckBox 与 Switch 返回 `Option<bool>`，Select 返回 `Option<String>`。已有操作不要再包装出第二条同义事件。后文出现的 `Commit`、`Preview`、`Query` 等是待实现的行为约定，优先适配已有接口。例子中“回声为零”指程序回写、选项刷新、取消回滚不产生新的用户 Changed。组件仍可向宿主报告显式取消。

### 可选特性的接线图

**当前事实**　[Kit 清单](crates/kit/Cargo.toml) 只有 `default = []`，12 个基础组件与 Host 常驻。下表是逐批引入的方案。以[锁定的上游特性](https://github.com/makepad/makepad/blob/15cf31c3a0f67f762acf7c382b8322554b6415d3/widgets/Cargo.toml)和实际调用的代码为准。不为将来可能用到的能力提前拉入整组依赖。

| Kit 开关 | 对应 K 编号 | 计划依赖与防错点 |
|---|---|---|
| `forms` | 013–020 | A1 可先定义不引入额外依赖的特性，实际用 NumberField、RadioGroup 或 ComboBox 时接 `makepad-widgets/pickers`。可编辑下拉通过常驻 Host 协作，不能暗中要求开启全部 overlays |
| `overlays` | 021、022 | 先复用常驻定位和菜单机制。ContextMenu 仅发命令 ID，不能反向依赖未来的 workbench |
| `feedback` | 023–026、038、055 | 按需用上游 `catalog`。Host 扩展按开关编译。仅用 Badge 时检查引入成本 |
| `workbench` | 027–033、045 | 上游 `command_palette`、`hotkeys`、`catalog` 按需映射。若复用 KitContextMenu 则声明 `overlays` 或改用常驻底层，不能依赖门户帮它开启 |
| `data` | 034–037、039 | 先用常驻 PortalList，按需接上游 `data`、`collections`、`catalog`。独开时提供空状态槽位，使用 KitEmptyState 的组合主机显式开 `feedback` |
| `dock` | 040 | 依赖 Kit `workbench` 和所用上游 `dock` / `data`。基本组件不要反向导入 Dock |
| `graph` | 041–044 | 同源可选 `makepad-canvas` 先原型验证。GraphControls 留在 Kit 内部组合。单开图特性不要求 inspector |
| `inspector` | 046、047 | 依赖 Kit `forms`、`workbench`，按需接上游 `fab`。使用属性描述符，不能绑定图文档类型 |
| `rich-text` | 048 | Kit 名称带连字符，上游 `rich_text` 带下划线。链接事件交宿主处理 |
| `adaptive` | 049、050 | 复用常驻 Dialog、StackNavigation，保持无平台依赖的导航模型 |
| `pickers` | 051–054 | 上游 `dates`、`color`、`pickers`。不要将 Kit 同名开关与上游路径混用 |
| `dropzone` | 056 | 上游 `dropzone` 与按钮选择入口。文件策略和读取属于宿主 |

对每个开关同步核对 Cargo 依赖、模块和导出、脚本注册、资源、门户目录及测试消费者。只有共同依赖形成、成本能测量时才拆包。若图模块拆出，`makepad-kit-graph` 依赖 model、同源 Makepad 和绘制依赖，主库可选依赖它，反向引用 KitButton 的组合仍留在主库。不要新建第二套布局语言、状态框架、事件循环、网络客户端、编辑引擎或数据持久层。

<a id="vertical"></a>

## 04　A1 · 从空白到第 13 个组件的完整示范

**目标画面**　在门户侧栏 Input 附近找到 Textarea。进入后第一块是可输入的多行正文和能复制的最小示例，下方是自动换行、只读、禁用、错误与提交键案例。在独立消费者中用同一公开接口完成输入。没有额外的展示程序。

### 步骤一 · 先固定失败场景

1. 在锁定源码里查 `widgets/core/src/text_input.rs` 的 `is_multiline`、`submit_on_enter`、换行、组合输入和语义支持。再看 Kit 的 `KitTextInput.inner`、`is_composing`、`sync_external_text`、`diff_and_map_selection`、`handle_event` 和 `draw_walk`。当前有大量单行假设，包括横向越界滚动与按字符中点命中。多行需按行处理 y 坐标、换行、换行符和可视行滑动。
2. 确认参照页的实际变体及状态。在本批新基准中记录原始 URL、采集时间、主题、字体、DPR、边框、最小高度、内距、行高、换行宽度与截图权利说明。不要直接套单行输入框的固定高度。
3. 用 model 先写键盘决策测试，例子见下表。若逻辑已经由上游完整实现，只补真实控件回归。初始失败应能指向缺失能力，提交给下一批之前恢复全部测试。

| 先决状态 | 动作 | 必须观测的结果 |
|---|---|---|
| 正在输入拼音或本帧刚确认候选 | Enter / 小键盘 Enter / 提交快捷键 | 让输入法处理，零额外换行、零表单提交 |
| 普通编辑，内容 `甲乙`，光标在两字间 | Enter | 文本为 `甲\n乙`，只产生一次有效文本变化，无提交 |
| 启用显式提交快捷键 | macOS Cmd+Enter 或其他平台 Ctrl+Enter | 收到一次提交意图，无多余换行。按住键重复事件不能重复创建 |
| 只读 / 禁用 | 复制、粘贴、撤销、Tab | 只读可选可复制，不能写。禁用跳过 Tab 且不能触发动作 |
| 三行混排含 `👩‍💻` 和末尾空行 | 从末行向首行拖选，越出上下边缘再松手 | 锚点对称、整字素、自动滚动停止、无残留选区拖动 |
| 宿主规范化外部文本或切换主题两次 | 回写后继续编辑、撤销 | 合法保留选区和撤销链，零回声。组合输入中延后冲突写入 |

### 步骤二 · 贯通入口

下面是**新增文件与接口建议**，需要在实际分支编译验证。命令只在对应特性已定义后运行。

| 文件 | 本批最小改动 | 验收 |
|---|---|---|
| `crates/kit/Cargo.toml` | 保持 `default = []`，加 `forms = []` 或实际需要的依赖 | 默认构建仍只启用常驻组件 |
| `crates/model/src/lib.rs` 及按需拆出的模块 | 多行尺寸与纯按键规则。若新增可选模型接口，同步加模型特性并从 Kit 显式转发 | 无窗口测试覆盖上表，不引入 Makepad |
| `crates/kit/src/components/text_area.rs`、`mod.rs` | `#[cfg(feature = "forms")]` 控制模块。复用编辑行为，多行差异局部实现。`KitTextArea`、`KitTextAreaRef` 或可用的上游 Ref | 禁用、可读名称、错误和重载行为与 Input 一致。禁用内部编辑器的实际 NavStop |
| `crates/kit/src/lib.rs`、`navigation.rs`、`theme.rs` | 条件导出、注册和必要的不可用判定。保持基础注册先于派生组件 | 第一次注册和主题重载各有测试。关闭开关时没有残留模板和裸导入 |
| `tests/fixtures/kit-only/Cargo.toml` | 新增 fixture 特性 `forms = ["makepad-kit/forms"]` 和带 `required-features = ["forms"]` 的新 example。现有 `forms.rs` 是常驻组件回归，保持默认可编译 | 最小消费者、`--features forms` 及整个 workspace 分开编译 |
| `tests/fixtures/kit-only/examples/advanced_forms.rs`、`tests/scenarios/advanced_forms.py` | 新增按键和选区用例，显示非敏感事件计数。接入 `scripts/check-ui`，明确传 fixture 特性与同一 target 目录 | 自动化实际构建并运行了该文件。不要让 `--examples` 因缺少特性而静默跳过 |
| `apps/gallery/Cargo.toml` 与 `apps/gallery/src/web_shell/` | 门户显式启用已交付组件所需的 Kit 特性。若需要门户裁剪版本，定义转发开关并同步隐藏未编译入口 | 两个 Web 二进制共用同一目录。默认消费者的 `features` 不受影响 |
| `docs/components.csv`、`docs/compatibility.md`、README、HANDOFF | 保留原 K 编号、默认键、依赖与来源。补 API、能力、限制和复验结果 | 已实现的描述对应本批源码。未实现接口仍标计划 |

```sh
# A1 实现完成后，其他可选特性按同样方法单独验证
fixture=tests/fixtures/kit-only/Cargo.toml
direnv exec . cargo test --locked -p makepad-kit --no-default-features
direnv exec . cargo test --locked -p makepad-kit --no-default-features --features forms
direnv exec . cargo check --locked --manifest-path "$fixture" --no-default-features --all-targets
direnv exec . cargo check --locked --manifest-path "$fixture" --no-default-features --features forms --all-targets
direnv exec . cargo run --locked --manifest-path "$fixture" --features forms --example advanced_forms
direnv exec . cargo tree --locked --manifest-path "$fixture" -e features
```

首次真正增加依赖时，在 Nix 环境里用 Cargo 分别解析根工程和独立工程，逐项审查锁文件变化，再恢复 `--locked` 复验。不要为解决本地报错整体刷新依赖。

### 步骤三 · 在网站上交付

1. **目录**。`catalog.rs` 中同步 `PageId`、`ALL`、`PAGES`、`PageMeta`。`meta()` 通过下标找记录，顺序必须一致。当前两个定长数组各有 15 项，左栏对应两个指南、一个 Block 和 12 个组件。`Input` 对应 `KitTextInput`，`Checkbox` 对应 `KitCheckBox`。加页面时同步长度，优先消除重复的数字和硬编码“12 components”。
2. **真实渲染**。添加 `pages_forms.rs` 并在 `register_all` 里于根脚本之前注册，或沿用已有模块。在侧栏和内容容器放入唯一绑定，`sync_page` 切换可见性。新页面不复制顶栏、搜索框或主题切换。页面离开时隐藏浮层并清理键盘焦点。
3. **可发现性**。搜索可用组件名、常见别名、用途和关键词。在前后页、左栏、页内目录与搜索结果分别进入新页，确认定位正确。当前 `toc` 是五项固定偏移，对换行和动态高度敏感。A1 开始逐步换成按实际标题位置滚动的目标，确认窄屏也能访问。搜索列表短时检查末页组件仍能被精确搜出。
4. **示例和 API**。第一屏有真实控件、安装所需特性、最短可运行片段。接着给状态、键盘、Rust 读写、Token、语义和已知平台限制。复制原始代码时不带行号、占位符、注释掉的依赖或内部门户路径。用独立 fixture 编译复制出来的核心片段。公开网站面向全球开发者，保持既有英文导航和说明，演示文案覆盖中英文与长译文。
5. **自动化**。现有测试验证 `PageId` 顺序、绑定 ID、片段和常驻页面。为新组件添加开关对应的页面存在性和真实操作测试。默认键 `text-area/default` 与用例 `text-area/ime-enter` 作为测试与文档稳定关联，不依赖屏幕坐标。继续扩展时让目录驱动索引、示例和核对表，避免另建一份手写 Story 注册表。
6. **合批**。运行第 02、11、12 节相关检查，检查新增窗口截图，比较原有 Button 两组数值。提交测试、代码、示例、页面和文档，记录当前批次及下一项。接着做 A2。

<a id="design"></a>

## 05　统一视觉、输入与浮层行为

### 视觉任务 Q · 逐组件对齐 shadcn/ui Base

以 [shadcn/ui Base Button](https://ui.shadcn.com/docs/components/base/button) 同一套 Base / base-nova 风格为参照。目标为逐像素一致。优先使用具体组件页面的计算样式，避免混入另一种 style 或不同组件实现的默认值。一旦选择参照，要固定版本、场景和采集参数。每次从官方更新参考都需说明差异并独立复核。

| 层 | 设计决定 | 核对点 |
|---|---|---|
| 基础量 | 当前中性色、Geist 400/500/600、KitText、Lucide 图标。常用间距 4/8/12/16，字体 px 换算为 Makepad pt 时乘 0.75 | 控件高度、边框、圆角、可点范围、基线分别测量。KitText 的专用字形采样仅用于适配的渲染路径 |
| 语义令牌 | `surface`、`foreground`、`muted`、`separator`、`input_*`、`popover*`、`ring`、`halo`、`destructive_*` 等 | 明暗、普通、悬停、按下、禁用、错误、聚焦独立组合。颜色之外提供图形、文字或状态语义 |
| 组件配方 | 从主题取值。常规密度保持现有尺寸，紧凑密度逐组件验证。动效可关闭 | 圆角内外描边、半透明叠色、焦点环外扩、阴影、过渡速度和减少动态效果逐一检查 |
| 宿主覆盖 | 类型化白名单覆盖，合并宿主已有主题。`set_base_theme` 后合并一次 `request_style_reload` | 初始主题只设一次。输入法组合时推迟干扰编辑的重载。亮 → 暗 → 亮后值、选区、焦点和受控标志仍正确，事件不重复 |

**逐像素比较的四个不同结论**

- **理想值 100%**。Button 两套 `--strict` 目前会以非零退出。任何未对齐的颜色值都算差异。
- **M0 不退化**。在同机 macOS Apple Silicon、1120×800、2× 采样下，14 框至少 132,967 / 133,376，即 99.693%，另 22 框至少 237,281 / 237,904，即 99.738%。分别核对整数分子和分母，不能把两组平均。基准 MAE 为 0.00247 和 0.00219，最大通道差均为 4。旧比较器结果里的 `Gallery` 是原数据集名称。
- **组件准入线 99.5%**。对存在可比浏览器参照的组件，每套固定参考逐组检查精确 RGB 比率，逐框报告状态、框误差和最坏差异。交互顺序、焦点可见性、动效和读屏另验。没有直接对应组件（如 NodeGraph）时，比对共用原语，另用固定图数据、几何断言和人工视觉复核。不能虚构官方图或整页一致率。
- **现有脚本默认线**。`tests/visual/compare.py` 默认整组 ≥99% 且 MAE ≤0.1/255，另有逐框条件。退出码通过后还要核对上述更严格要求。不得修改旧参考、坐标、比较器或输入范围来提高成绩。新增校验可用单独脚本读取 `comparison.json`。

在保持 [原始协议](tests/visual/README.md) 的前提下，固定 `shadcn-base.png`、`bounds.json`、`shadcn-captions.png`、`captions.json`。首对已有哈希锁定，第二对也应加离线哈希检查。用语义框中心取完整矩形，ICC 转 sRGB，禁止最优平移、缩放、忽略圆角或从样例反制贴图。首套剩余 409 个像素中 259 在圆角、150 在文字带，395 个仅差一个色阶。复查暗色 Outline 的半透明内缘、字形覆盖和 8 位舍入时同时核对第二组 623 个残差。

**补测清单**　按 Label、Icon、Divider、IconButton → TextInput、Field、CheckBox、Switch → Select、Tooltip、Dialog 三组，为其他 11 个常驻控件建立参照。每组带明暗静态、典型交互帧、分数倍率、窄屏与宽屏和长译文。记录页面来源、字体、浏览器与设备、计算样式、采样框、期望及实测、放大差异图、人工判断。内嵌控件的裁剪范围需包含弹出层、阴影或焦点环。无完整参考时准确标记还缺哪项。对比图不打包进运行资源。

### 布局和渲染的已知风险

- Makepad 常规容器默认会裁剪。允许焦点光晕外扩的局部包装关闭相应轴裁剪。滚动区仍须裁剪，通过对称内距和反向外距留出 3px 光晕与阴影，不要一律关闭。检查 Dialog 底部输入框、圆角内灰边和分数 DPI 细线。
- 用实际排版测量单行垂直位置和多行折行，注意 `Flow::Right` 自动换行时文字行锚点。不要在滚动居中父容器内随便给叶子建独立 DrawList。定位提示和菜单时等父布局与延迟 Fill 闭合，再结合有效 Area、视图偏移和裁剪计算。测试第一帧和第二帧坐标一致。
- `#[live]` 布尔和枚举值可能被重载重置。需要保留的运行时状态在 `on_after_apply` 中按 `apply.is_reload()` 恢复，不能把首次配置永久锁死。检查动态颜色通道顺序，分数 DPI 的线宽保证至少一个设备像素。
- 异步字体到达要刷新排版缓存，缺字允许回退。检查中文、英文、重音、连字、组合 Emoji、极长文本和 200% 字号。字节索引、Unicode 标量、字素簇和 Web UTF-16 偏移要显式转换，不能混作一种索引。

### 输入、焦点与关闭次序

| 情况 | 处理和回归要求 |
|---|---|
| Tab / Shift+Tab | 可用控件各经过一次，顺序互逆，禁用与隐藏控件跳过。当前焦点被禁用时清除或移到合适目标，重启用不抢焦点。测实际 focused 和动作，别只读 focusable |
| 鼠标与键盘 | Button、IconButton、CheckBox、Switch、Select 和导航项根据输入方式显示焦点环。文本编辑区指针聚焦也显示。上游导航兼容逻辑集中在 `navigation.rs` |
| 命令与 Esc | 先让 IME 处理，再由最上层临时 UI、当前焦点控件、面板和窗口按作用域处理。每次只消费一次。菜单关掉的同一个按键不能触发重开、误保存或退出整个模态 |
| 弹窗 | 从真实可用 NavStop 选择焦点，包装容器 `is_interactive()` 返回 false。弹出前在可变借用外捕获触发者弱引用。关闭后恢复仍存在的停靠点，无目标时选最近可用项。没有可用目标时清空焦点 |
| 嵌套层 | 复用 Host 对同一 pass 的锁与层栈。菜单在 Dialog 遮罩上命中。背景不抢输入框选区。关闭不穿透，下一次独立点击有效。锚点消失、隐藏、重载、关窗都要清理锁 |
| 选择和 IME | 单击字符中点、双击按词、Shift 扩选、双向拖选、移出窗口松开与回入、只读复制、长行自动滚动、中英混排、ZWJ Emoji 均测试。输入法确认键不能继续冒泡为表单提交 |
| 无障碍 | 每个互动目标写清角色、名字、值、状态、可执行动作和顺序。隐藏装饰图标，错误与提示关联到控件。只有颜色或 hover 才可见的信息必须有文字、键盘和触控路径 |

下列任务表以 **默认 ID** 与 **重点边界** 定位场景。边界 ID 是开发建议，正式落地要记录实际路径。表中的“参考”是上游控件、模块或实现线索。它不保证类型已经导出。新模板通常为 `Kit` 加组件名，文件用 snake_case，默认用例键延续清单。每项均适用本节与第 11 节，表内补充各自的特殊要求。

<a id="forms"></a>

## 06　v0.2 · 让用户真正创建一个项目

**交付**　新增 14 个组件，累计 26 个。门户增加可操作的 Create Project Block。输入、校验、搜索、提交、失败重试和取消能从独立消费者复现。模拟数据源属于样例，明确显示为本地模拟，不接入真实账户或发送真实请求。

### A1–A3 · 编辑、检索、数值和连续操作

| 组件与场景 | 实现与状态 | 边界场景与通过条件 |
|---|---|---|
| K-013 TextArea<br>`text-area/default`<br>`text-area/ime-enter`<br>参考 `TextInput 多行` | **A1 · forms · 适配 · 前置 K-006**<br>复用 TextInput 编辑与排版，增加多行、软换行、纵向滚动、最小可见行数和可选提交快捷键。详见第 04 节 | 组词回车只落词，普通回车插入换行，显式提交一次。末行空白、拖过上下界、只读和主题往返后光标仍合法 |
| K-014 PasswordInput<br>`password-input/default`<br>`password-input/reveal-selection`<br>参考 `TextInput 密码模式` | **A2 · forms · 组合 · 前置 K-005、K-006**<br>组合密码编辑器和有名称的显隐按钮。默认掩码，保留选区和焦点。区分显示状态与业务值，失焦和卸载复核掩码策略 | 测中文、空格和组合 Emoji。显隐前后选区一致，双击掩码不泄露分词。只用虚构样本，日志、事件面板、语义快照、示例代码和保存的测试截图不得泄露用户明文 |
| K-018 SearchInput<br>`search-input/default`<br>`search-input/clear-composing`<br>参考 `TextInput / FieldWell` | **A2 · forms · 组合 · 前置 K-006、K-005**<br>组合输入和清除按钮。编辑立即反馈，检索在组合结束后按约定产生。宿主负责节流、请求和取消。清空使旧请求失效 | 模拟多次预编辑，只对确认后的有效查询通知。清空后仍可直接键入，未输入时清空无重复动作。Esc 不能跳过当前候选层 |
| K-015 NumberInput<br>`number-input/default`<br>`number-input/partial-decimal`<br>参考 `NumberField` | **A3 · forms · 适配 · 前置 K-006**<br>分开 `draft: String` 和已确认数值。允许空串、负号、小数点等临时输入。步进用整数刻度或十进制定点，明示舍入、最小/最大、空值与格式规则 | 以 0.1 连续加十次显示 1。`-` 允许编辑，提交时明确错误。粘贴超范围、非有限值、键盘步进、滚轮误调和受控拒绝均不污染确认值 |
| K-016 RadioGroup<br>`radio-group/default`<br>`radio-group/skip-disabled`<br>参考 `RadioGroup` | **A3 · forms · 适配**<br>组持有可选项稳定键，项保留标签和禁用状态。仅一个 Tab 停靠点，方向键循环，Home/End 到首尾，Space 选择 | 同名不同键可区分，禁用中间项时跳过，全部不可用时无死循环。删除当前项按策略回退，不擅自触发业务提交 |
| K-017 Slider<br>`slider/default`<br>`slider/cancel-drag`<br>参考 `Slider` | **A3 · forms · 适配**<br>轨道、滑块和数值语义使用同一量化规则。按下记录初值，移动发预览，释放一次提交，Esc / 失捕清预览。支持方向键与首尾键 | 连续 100 次移动只产生一笔提交。越界释放夹紧，Esc 或宿主拒绝回到原值。零宽轨道、相等上下界、禁用和减少动效无异常 |

### A4–A6 · 一套浮层管理与可取消表单

| 组件与场景 | 实现与状态 | 边界场景与通过条件 |
|---|---|---|
| K-021 Popover<br>`popover/default`<br>`popover/anchor-unmount`<br>参考 `Popover / overlay_place` | **A4 · overlays · 适配 · 前置 K-004**<br>提取 Host 里可共用的锚点、翻转、夹紧、关闭原因和焦点返回逻辑。Popover 支持可交互内容及首个可用焦点 | 把触发器放到滚动区四角，展开后缩窗、滚动、删除触发器。浮层跟随或消失，键盘关闭恢复焦点，外点不穿透，下一击能正常命中 |
| K-022 ContextMenu<br>`context-menu/default`<br>`context-menu/submenu-escape`<br>参考 `MenuLayer / MenuRow` | **A4 · overlays · 适配 · 前置 K-002**<br>使用命令 ID、启用状态和子项描述。支持右键、键盘菜单入口和触控替代。一个菜单会话含子菜单栈，复用窗口锁 | 禁用项、分隔符跳过。上下选项、右进左退、Esc 一次退一层。连续打开不同目标不沿用旧目标。鼠标释放与 Enter 不重复执行 |
| K-019 ComboBox<br>`combo-box/default`<br>`combo-box/stale-results`<br>参考 `ComboBox` | **A5 · forms · 适配 · 前置 K-006、K-010**<br>可编辑输入 + Select 选项规则 + Host 列表。`selected_id`、`highlighted_id`、查询文本和结果代次分开。显式加载、空、错误、重试和保留旧选项策略 | 同名项按键提交，禁用不可选。异步重排、先 B 后 A、清空后迟到、关窗又重开、首次 Esc 及 IME 落词按下表复验 |
| K-020 Form<br>`form/default`<br>`form/reject-submit`<br>参考 `Form` | **A6 · forms · 适配 · 前置 K-009、K-004**<br>Form 协调字段注册、dirty/touched、可见错误、整体验证和提交中状态。按焦点顺序处理首错，应用拥有业务快照、异步任务和提交凭据 | 首错在滚动区外也要滚到并聚焦。连按 Enter 或双击保存仅一次请求。失败保草稿，迟到响应不覆盖新草稿。取消恢复含禁用历史值的快照，回声为零 |

**ComboBox 必写的状态测试**　用可控的本地响应队列重放。一次请求携带 `(实例代次, 查询序号, 查询文本)`，每次替换数据检查会话是否仍存活。索引只在对应结果快照内有效。

| 序列 | 应观察到 |
|---|---|
| 已选 `u7`，两名选项都叫 Lee，分别为 `u7` 和 `u9`。打开后移动到 `u9` | 只变高亮。已选仍是 `u7`，读屏能区分高亮和已选。重复 ID 的数据集须明确报错或拒收 |
| 连续发 A、B，请求 B 先返回，A 迟到 | 列表和加载态来自 B。过期失败也不覆盖 B。高亮按 ID 重新解析 |
| 按下时第 2 行是 `u9`，释放前同一行变成 `u2` | 不得把 `u2` 当成用户刚才按下的项目提交。`u9` 若已消失或禁用则取消 |
| 当前高亮可选，用户按 Enter，宿主拒绝新值 | 仅一次选择意图。恢复 `u7`，无递归 Changed。原值已禁用时用明确的恢复路径 |
| 先启动请求再清空或关闭，随后同文案重开 | 相同查询文字不复用旧会话。迟到结果不重新打开菜单。卸载后无有效回调 |
| 在 Dialog 中打开列表，用系统输入法输入拼音并落词 | 落词键不提交选项。独立 Esc 先取消组合，再关列表回到编辑器，最后关闭对话框 |

短列表先解决裁剪、可视滚动条、滚动定位和选项语义。B3 完成后增加可选虚拟行适配，防止 `forms` 独开时被强制引入大表格依赖。

### A7 · 反馈组件

| 组件与场景 | 实现与状态 | 边界场景与通过条件 |
|---|---|---|
| K-023 Toast<br>`toast/default`<br>`toast/pause-queue`<br>参考 `Toaster` | **A7 · feedback · 适配 · 前置 K-005**<br>窗口内队列以稳定 ID 去重，限制同屏数量。时间由宿主或 Makepad 事件注入，悬停/键盘进入时暂停，离开继续剩余时长。提供关闭与可选动作 | 同时加入超额通知，用户关掉和超时落在同一帧只移除一次。提示出现不抢输入焦点，窗口销毁不留计时器 |
| K-024 Alert<br>`alert/default`<br>`alert/narrow-action`<br>参考 `Alert` | **A7 · feedback · 组合 · 前置 K-002、K-001**<br>组合图标、标题、正文和操作。成功、信息、警告、失败均有可读文案，允许关闭。区分普通状态和真正紧急播报 | 窄窗长中文和 200% 字号下操作仍可达，只有颜色变化不能作为唯一信号。重复渲染不反复播报 |
| K-025 Badge<br>`badge/default`<br>`badge/overflow`<br>参考 `Badge` | **A7 · feedback · 样式 · 前置 K-001**<br>状态与计数两种内容。处理零值显示策略、上限、省略和完整语义。可操作标签采用独立按钮语义 | 0、99、100、长状态名在明暗背景下均可辨。视觉显示 99+ 时精确数值仍可读。静态徽标不进入 Tab 环 |
| K-026 Progress<br>`progress/default`<br>`progress/reduced-motion`<br>参考 `Progress` | **A7 · feedback · 适配 · 前置 K-001**<br>允许确定值和未知进度。明确上下界和越界行为，值可读，隐藏、完成或减少动效时停止无效逐帧刷新 | 未知 → 40% → 100% → 重试，状态一致，零跨度不除零。检查减少动效后持续重绘数与读屏节流 |

### A8 · Create Project 验收脚本

后文 `examples/` 均指独立 fixture 下的 `tests/fixtures/kit-only/examples/`。建议 `examples/create_project.rs` 与 `tests/scenarios/create_project.py`，网站入口放 Blocks。示例用虚构成员和固定数据序列，允许手动触发延迟顺序与失败。演示说明和自动化共用同一行为约定。

1. 新建空表单，输入名称、多行说明、可选密钥、配额、权限和保留期。用上下文菜单恢复默认，Popover 解释配额，Badge 标明当前方案。
2. 输入两个查询，先返回后一个。选中同名成员的第二个 ID。触发一次空结果和失败重试。临时删除选项，首错应准确指向成员字段。
3. 提交无效数字，验证请求数为 0。修复并连续点击和按回车，请求数为 1。Progress 表示等待，失败显示可读 Alert，草稿仍在。再试成功，Toast 恰好一条，提交版本只增加一次。
4. 重开并修改，切换主题，逐个走 Esc、关闭、遮罩、Keep editing 与确认放弃。只有明确保存才改已提交数据。已提交密钥不得出现在摘要、日志或截图中。
5. 独开三个特性、合开三个特性、关闭全部分别编译。确认 Settings 仍可用，Web 示例能被搜索，错误与空态可复现，无重复命令或浮层残留。

<a id="workbench"></a>

## 07　v0.3 · 数据工作台

**交付**　新增 14 个组件，累计 40 个。门户 Blocks 提供 Data Workbench。左侧树、中间可编辑网格、顶部命令、右侧详情和底部状态同时工作。独立测试工程额外开两个窗口验证作用域。详情面板在 v0.3 使用通用字段，v0.4 再换为 InspectorPanel，避免循环依赖。

### B1、B2 · 先定义命令，再接各个入口

命令描述至少包含稳定 `CommandId`、本地化标题、作用域、快捷键、可见/可用状态和不可用原因。宿主在执行时再次检查权限与目标。工具栏、菜单、命令面板和快捷键都提交同一条 `Invoke(command_id, target_id, window_id)` 意图。具体平台窗口/控件引用留在适配层，model 用普通键。

| 组件与场景 | 实现与状态 | 边界场景与通过条件 |
|---|---|---|
| K-031 CommandPalette<br>`command-palette/default`<br>`command-palette/scope-conflict`<br>参考 `CommandPalette / Hotkeys` | **B1 · workbench · 适配 · 前置 K-006**<br>为命令注册表实现搜索、分组、高亮和执行。支持键盘打开、过滤、方向键、Enter 和 Esc。输入法组合期间不抢键 | 两个窗口同一快捷键绑定不同目标。焦点在文本框时编辑命令优先。选中后变成禁用的命令不可执行，退出后返回原焦点 |
| K-032 ShortcutRecorder<br>`shortcut-recorder/default`<br>`shortcut-recorder/record-cancel`<br>参考 `HotkeyEditor / Hotkeys` | **B1 · workbench · 适配 · 前置 K-001**<br>录制期间捕获组合键，规范化平台修饰键与显示文本。冲突由宿主决定覆盖、取消或另选 | 录制原有保存快捷键不能真的保存。单修饰键、重复按下、保留键、失焦、取消、清除和恢复默认均有明确结果 |
| K-027 Toolbar<br>`toolbar/default`<br>`toolbar/overflow`<br>参考 `Toolbar` | **B2 · workbench · 组合 · 前置 K-005、K-003**<br>用命令 ID 生成按钮、图标、分隔和溢出项。预留主要操作，按优先级收起次要项。入口变化保留可见焦点 | 窄到只容一项时仍能通过键盘进入溢出菜单，禁用原因一致，同一命令只执行一次。恢复宽度无重复入口 |
| K-028 Tabs<br>`tabs/default`<br>`tabs/close-active`<br>参考 `Tabs / TabBar` | **B2 · workbench · 适配 · 前置 K-005**<br>使用稳定 TabId 和活动键。分离激活、请求关闭、宿主允许和重排。保留脏标记、键盘相邻导航和焦点可见性 | 关闭中间活动页优先选右邻，无右邻选左邻。拒绝关闭时顺序不变。关最后一页进入可操作空态，重复名称不串页 |
| K-029 Sidebar<br>`sidebar/default`<br>`sidebar/collapse`<br>参考 `NavList` | **B2 · workbench · 组合 · 前置 K-001、K-002**<br>用稳定导航键管理分组、折叠与选择，收起后仍暴露可读名称，支持图标提示和键盘移动 | 先选折叠组的子项，再收起侧栏和切主题，展开后选择保持。选项删除时按已定义的父级或相邻项回退 |
| K-030 SplitPane<br>`split-pane/default`<br>`split-pane/min-constraints`<br>参考 `Splitter / SplitPane` | **B2 · workbench · 适配**<br>分隔条支持水平/垂直方向、最小尺寸、键盘调整、双击复位和单次提交。存相对比例，布局时夹紧 | 两边最小值之和超过可用空间时优先保主区，不能出现负宽。失捕撤销，跨 DPI 拖动不跳，缩放再恢复不积累误差 |
| K-033 Breadcrumb<br>`breadcrumb/default`<br>`breadcrumb/long-path`<br>参考 `Breadcrumb` | **B2 · workbench · 适配 · 前置 K-004**<br>面包屑按稳定路径键展开，保留末级与根，按宽度折叠中间层，完整名称可读 | 20 层含重名和长中文，折叠菜单选定正确祖先。当前页不可重复打开，弹层关闭后焦点回到仍存在的入口 |

### B3、B4 · 数据、选择与虚拟化

统一使用 `RowId`、`ColumnId`、`NodeId`。数据源至少能报告修订、行数或未知总量、可见范围请求和稳定键映射。排序、筛选、分页和保存由宿主接收请求。每个异步结果检查视图代次和对象修订。先跑确定性内存数据源，增加可控延迟的分页数据源，库不引入数据库客户端。

| 组件与场景 | 实现与状态 | 边界场景与通过条件 |
|---|---|---|
| K-034 VirtualList<br>`virtual-list/default`<br>`virtual-list/recycle-focus`<br>参考 `PortalList` | **B3 · data · 适配**<br>用 PortalList 或适配器挂载可视区与有限预取区。变高行以估算高度起步，用实测值修正前缀高度。锚点存 `(RowId, 行内偏移)` | 1 万行快速往返，首尾插入、图像迟到变高、改字宽、焦点行回收。滚动锚点保持，回收视图不串选区、校验错误和焦点。检查实际挂载数 |
| K-035 TreeView<br>`tree-view/default`<br>`tree-view/reorder`<br>参考 `TreeView / FileTree` | **B3 · data · 适配 · 前置 K-002**<br>展开集合和选择分离，树按可见行扁平化。支持懒加载、方向键父子移动、折叠和重排，丢弃已失效子树的响应 | 两个父节点下同名子节点重排仍跟随 ID。折叠包含焦点的分支时焦点退至父节点。删除、循环父指向和失败重试不会无限递归 |
| K-036 Table<br>`table/default`<br>`table/empty-long`<br>参考 `Table` | **B4 · data · 样式 · 前置 K-001**<br>小型静态表的标题、列头、对齐、空表、长文本与可选操作槽。文档给出 Table 与 DataGrid 的选择条件 | 无行仍能知道列含义，长文不会盖住操作列，截断有可读全名。行操作可键盘完成。大表需求明确引导到网格 |
| K-037 DataGrid<br>`data-grid/default`<br>`data-grid/sort-mid-edit`<br>参考 `DataGrid` | **B4 · data · 适配 · 前置 K-006**<br>适配上游网格。显示、选择、编辑器绑定与提交按行列键，复用输入控件。支持列宽调整、排序、键盘移动、可见区更新和失败回写 | 编辑 R42/C3 后排序到另一屏，确认只改 R42。删行或版本冲突时不写当前索引的新行。候选回车不越格。取消不改值。1 万行 × 12 列测量见第 11 节 |
| K-038 EmptyState<br>`empty-state/default`<br>`empty-state/filtered-empty`<br>参考 `EmptyState` | **B4 · feedback · 组合 · 前置 K-004、K-002**<br>允许宿主区分首次空表、过滤无结果、无权限与错误。给出对应图标、说明和创建、清除过滤或重试动作 | 无权限不显示无权操作。按 Enter 清除过滤一次，焦点回到合理位置。等待响应中不得先闪现“暂无数据” |
| K-039 Pagination<br>`pagination/default`<br>`pagination/delete-last`<br>参考 `Pagination` | **B4 · data · 适配 · 前置 K-004**<br>由应用控制页码、每页大小、总量和加载。明确页码基准，未知总量时用是否有下一页，禁止推测末页 | 21 条每页 10 条，删掉第 3 页唯一一条后只请求第 2 页一次。变更页大小时保持首行锚点或按文档回首页，过期响应不得覆盖当前页 |

### B5 · Dock 的持久化边界

| 组件与场景 | 实现与状态 | 边界场景与通过条件 |
|---|---|---|
| K-040 DockLayout<br>`dock-layout/default`<br>`dock-layout/missing-panel`<br>参考 `Dock` | **B5 · dock · 适配 · 前置 K-028、K-030**<br>用可版本化的分割树、标签组、活动标签和面板键描述布局。提供验证、迁移、恢复默认和布局变更意图。序列化与写盘由应用承担 | 拖入、分割、重新停靠、键盘替代、保存重开。模拟缺失插件、重复键、空组、非法比例和旧版本。降级后主工作区仍可见并能重置 |

**保存格式示意**　格式由宿主定义。面板键属于稳定兼容面，禁止持久化 WidgetRef、进程 ID、当前 Area 或数据行索引。

```json
{
  "schema": 1,
  "root": {
    "axis": "horizontal",
    "ratio": 0.24,
    "first": { "tabs": ["files"], "active": "files" },
    "second": { "tabs": ["editor", "table"], "active": "table" }
  }
}
```

恢复顺序为校验版本与树深 → 迁移键名 → 去重并过滤缺失面板 → 折叠空分支 → 修正活动项与比例 → 布局完成后恢复滚动和焦点。保留未能恢复的原始快照供宿主决定如何处理。

### B6 · 整体验收

1. 建议 `examples/workbench.rs`、`tests/scenarios/workbench.py`，提供固定种子数据和重放步骤。选择树叶，打开两个同名 Tab，编辑网格，调整列宽，切换主题。选项、编辑和聚焦对象始终跟随同一键。
2. 复制同一命令到工具栏、右键菜单、面板和快捷键。分别触发，核对四次意图都指向同一目标，禁用后四次都不执行。录制冲突后取消，原绑定仍有效。
3. 保存布局、关闭、重开，删除一个插件再恢复。确认核心编辑区仍在，恢复默认只改当前工作区。两个窗口间打开菜单、按 Esc、关窗，各自状态与锁互不影响。
4. 给出万行滚动与网格报告、关键截图、回收实例数量和可复验的失败修复。把 B3 的可选虚拟行用于长 ComboBox，验证仅启用 forms 的项目仍通过。

<a id="graph"></a>

## 08　v0.4 · 图编辑实验与属性工作区

**交付**　新增 8 个组件，累计 48 个。用户在 Graph Studio Block 里选中节点、连线、批量移动、改名、更改属性、查看说明和撤销。只使用 Button 的应用不包含图引擎。`graph` 初始标记实验，通用库不依赖任何具体图谱产品。

### C1 · 先证明视口和绘制方案成立

在同一组节点、交叉边、嵌套分组与长中文标签上，比较锁定版本的 [Camera](https://github.com/makepad/makepad/blob/15cf31c3a0f67f762acf7c382b8322554b6415d3/libs/canvas/src/camera.rs) 与 [FlowCanvas](https://github.com/makepad/makepad/blob/15cf31c3a0f67f762acf7c382b8322554b6415d3/libs/flowgraph/src/canvas.rs)。先验证 `world_at`、`zoom_about`、`fit`、局部重基准、文字清晰度和逆变换。Flowgraph 只作参考，避免将其编辑器依赖和发布限制带入基础库。记录取舍，保留选中的实现与可重复跑的对照数据，移除无用原型。

```text
world_at(s) = (s - viewport_origin - pan) / zoom
screen(w)   = viewport_origin + pan + w * zoom
锚点缩放
  w0   = world_at(cursor)
  z1   = clamp(requested_zoom, min_zoom, max_zoom)
  pan1 = cursor - viewport_origin - w0 * z1
```

上述公式约定 pan 为视口逻辑像素偏移。直接复用上游 Camera 时以其坐标契约为准，不再叠加一次变换。世界坐标用 f64，转相机局部后才提交 f32 顶点。验证不同缩放、负坐标、远坐标、分数倍率和零面积视口。测试光标点缩放前后指向同一世界点。建议先以屏幕往返偏差 ≤0.5 设备像素为实验目标，记录容错和实际取值。

| 组件与场景 | 实现与状态 | 边界场景与通过条件 |
|---|---|---|
| K-041 CanvasViewport<br>`canvas-viewport/default`<br>`canvas-viewport/zoom-anchor`<br>参考 `makepad-canvas Camera` | **C1 · graph · 适配**<br>视口只读数据投影、坐标变换、缩放、平移、裁剪、适配选择和空画布复位。滚轮与触控板区分平移和缩放。命令返回明确视口变化 | 光标位于四角或嵌套面板内缩放，命中与绘制保持一致。世界坐标到 ±10⁹ 做往返，记录误差。尺寸变 0、空选择和极小缩放不生成非有限矩阵 |
| K-044 GraphControls<br>`graph-controls/default`<br>`graph-controls/keyboard-fit`<br>参考 `缩放与视图命令` | **C1 · graph · 组合 · 前置 K-041、K-005**<br>组合已有 IconButton 与视口命令。提供缩放、适配全图、适配选择、复位和可读当前倍率 | 键盘和鼠标进入同一处理函数。达到上下限时禁用对应命令。空图或无选择时行为有定义。输入框编辑时不截获加减键 |

### C2 · 节点、连线与历史

| 组件与场景 | 实现与状态 | 边界场景与通过条件 |
|---|---|---|
| K-042 NodeGraph<br>`node-graph/default`<br>`node-graph/abort-revision`<br>参考 `Camera / DrawList / 参考 FlowCanvas` | **C2 · graph · 自研 · 前置 K-041**<br>自绘只读投影。节点、端口、边、选择和临时几何分层。支持单选、多选、框选、拖动、吸附、连接、取消与键盘替代。命中优先级显式定义，端口和编辑手柄优先 | 选 3 个节点拖动 100 次移动事件，提交后历史只增 1。Esc、失焦、删除目标、冲突或宿主拒绝均零历史。连线命中世界坐标换算正确，禁止连接时返回原因 |
| K-043 MiniMap<br>`mini-map/default`<br>`mini-map/feedback-loop`<br>参考 `自绘视口投影` | **C2 · graph · 组合 · 前置 K-042**<br>用世界包围盒投影简图，叠加主视窗矩形。主视口是唯一真值，缩略图发送导航意图并接收确认 | 点击空白、拖动视窗、切换超远节点和缩到空图，导航不递归。一次点击更新一次，主图变化不再触发反向相机命令 |

| 事项 | Kit 负责 | 图应用负责 |
|---|---|---|
| 模型 | 消费当前修订下的节点、端口、边与样式投影，发稳定 ID | 文件、业务 ID、权限、标签、超边、引用、存储与同步 |
| 连线 | 端口命中、临时路径、吸附、候选提示与连接意图 | 可否连接、方向、是否允许自环/重复边/环、端口类型与业务约束 |
| 编辑 | 从开始快照计算总位移、局部重绘、取消和待确认状态 | 原子接受或拒绝，生成正向与逆向操作，管理撤销/重做 |
| 可访问 | 键盘选中、移动、改名、连接到、可搜索节点列表和可读关系摘要 | 领域名称、禁用原因和长描述 |

**一笔连续操作的最小协议**　这里是待实现的行为模型。应用可以用现有 Action 类型承载等价信息。

```text
Idle → Begin(tx=9, revision=42, targets=[N1,N2], initial_positions)
     → Update(tx=9, total_delta=[8,3])
     → Update(tx=9, total_delta=[12,7])
     → Commit(tx=9, expected_revision=42, total_delta=[12,7])
     → Accepted(revision=43) → Idle
分支    Cancel(tx=9, reason) 或 Rejected(tx=9) → 丢弃预览 → Idle
```

- Update 是相对起点的总位移。本例最终位移是 (12,7)，不能把两帧位移再相加。撤销一笔回到开始位置，再重做回到结束位置。零位移与重复松手都不写历史。
- 暂存预览时不改业务文档或写磁盘。每个事务至多一次结束，取消后忽略迟到的移动、释放与过期确认。提交在途时按宿主协议处理取消，不能自行声称已撤销已接受的提交。
- 超边可由视图投影成交汇点和若干线段。选中任一线段回传同一业务边 ID，保存时无额外业务节点。命中与绘制使用同一曲线或折线几何，拾取半径以屏幕单位定义。
- 远景简化轮廓，近景绘制标注，只有编辑目标挂载真实编辑控件。分开测视口查询、命中、文字、路径生成和绘制。对热点加空间索引，拖动只更新受影响节点及相邻边。记录可见量，不以总节点量冒充实际绘制量。

### C3 · 工作区编辑和内容

| 组件与场景 | 实现与状态 | 边界场景与通过条件 |
|---|---|---|
| K-045 InlineRename<br>`inline-rename/default`<br>`inline-rename/rename-rejected`<br>参考 `TextInput` | **C3 · workbench · 组合 · 前置 K-006**<br>编辑态持有目标键、原名、草稿与版本。确认提交给宿主，取消还原。失焦行为可配置并写明 | 拼音回车不退编辑，服务拒绝保草稿和错误。目标被删后清理，不将旧回调写入新节点，Esc 恢复焦点 |
| K-046 PropertyGrid<br>`property-grid/default`<br>`property-grid/mixed-values`<br>参考 `PropertyInspector` | **C3 · inspector · 适配 · 前置 K-009、K-015、K-008**<br>属性描述符包含稳定键、显示名、类型、约束、只读与混合值。复用 Field、NumberInput、Switch。对多目标只发明确修改的属性 | A=1、B=2 显示 Mixed，打开即关闭不写 0。批量改为 3 只产生一笔操作。部分目标不可写时按应用策略拒绝或明确报告实际作用集 |
| K-047 InspectorPanel<br>`inspector-panel/default`<br>`inspector-panel/stale-target`<br>参考 `View / Splitter` | **C3 · inspector · 组合 · 前置 K-046、K-030**<br>容器协调属性组、折叠状态、空选择和脏草稿。切目标先结束编辑。令牌同时绑定实体键和修订 | 在 A 异步校验未完成时选 B。A 结果不污染 B。保存、放弃、继续编辑三条路径都复验，隐藏面板不丢失待确认状态 |
| K-048 MarkdownView<br>`markdown-view/default`<br>`markdown-view/link-intent`<br>参考 `Markdown / TextFlow` | **C3 · rich-text · 适配 · 前置 K-001**<br>适配 Markdown / TextFlow。段落、列表、代码、复制与链接有键盘路径。链接和资源只产生意图，实际打开由宿主决定 | 中英换行、长代码、坏链接、异常资源有局部降级。复制不带行号。默认不执行内嵌脚本或任意本地资源请求。切文档后无旧内容闪回 |

### C4 · Graph Studio 验收

在 `examples/graph_studio.rs` 和门户 Block 里提供确定性图数据、操作记录、撤销栈深度和可检索的节点列表。测试组至少含普通连线、多端关系、重名、长中文与循环拒绝。先用键鼠完成“定位 → 多选 → 拖动 → 连线 → 改名 → 批改 → 逐次撤销”，仅用键盘再走一遍。核对文档序列化前后相等、选中 ID 合法、无多余节点。最后切回最小消费者，依赖树和二进制均不携带图代码。性能档位见第 11 节。

<a id="adaptive"></a>

## 09　v0.5 · 自适应与内容输入

**交付**　新增 8 个组件，累计 56 个。让同一份项目草稿在宽屏、窄屏、物理键盘和触控下可用。先用门户自适应验证布局和状态，再验证移动浏览器与原生设备。三类结果分开记录。

### D1 · 宽窄切换

| 组件与场景 | 实现与状态 | 边界场景与通过条件 |
|---|---|---|
| K-049 Drawer<br>`drawer/default`<br>`drawer/resize-open`<br>参考 `Dialog / SlidePanel` | **D1 · adaptive · 适配 · 前置 K-012**<br>复用 Dialog 模态行为，支持侧边和底部抽屉、安全区、滑动关闭与明确关闭按钮。宽屏可转停靠面板，保持内容实例或可恢复的状态 | 编辑中跨断点，输入、选区和滚动不丢，遮罩锁只剩一份。内部滚动未到边缘时不能误关。返回键只关顶层，关闭恢复有效焦点 |
| K-050 NavigationStack<br>`navigation-stack/default`<br>`navigation-stack/restore-scroll`<br>参考 `StackNavigation` | **D1 · adaptive · 适配 · 前置 K-004**<br>页面以稳定路由键和参数建立栈，状态记录选择、滚动锚点和焦点候选。恢复按身份查找，深链缺页可恢复 | 列表滚到 R812 → 详情 → 编辑 → 返回两次，仍定位 R812。中间删除该项应选合理邻项。连续返回无重复出栈，根页不吞合法退出操作 |

**切换规则**　把数据保留在宿主，在同一状态上切换“侧栏 + 主区 + 检查器”和“页面栈 + Drawer”。先暂停或取消依赖旧几何的拖动，再切布局和锚点，最后恢复焦点与阅读位置。返回优先交给系统输入法、顶层临时 UI、抽屉或模态、页面栈，逐次处理。窗口宽高和主题变化不得重复提交、重置草稿或泄露锁。

### D2 · 选择器和标签

| 组件与场景 | 实现与状态 | 边界场景与通过条件 |
|---|---|---|
| K-051 DatePicker<br>`date-picker/default`<br>`date-picker/leap-range`<br>参考 `DatePicker / Calendar` | **D2 · pickers · 适配 · 前置 K-009**<br>日期用日历值，格式、周起始、禁用日和范围由宿主提供。输入草稿与已确认日期分开。面板有键盘移动、翻月和焦点返回 | 2024-02-29 有效，2025-02-29 无效。月末翻月夹紧，范围两端交叉和不可选日明确报错或按约定修正。跨时区不得偷偷换日 |
| K-052 TimePicker<br>`time-picker/default`<br>`time-picker/midnight`<br>参考 `TimePicker` | **D2 · pickers · 适配 · 前置 K-009**<br>存本地时分或日内分钟，12/24 小时制只影响展示。步长、范围、空值和越界行为明确。时区转换交宿主 | 00:00、12:00、23:59 两种制式来回相等。15 分钟步长与末端冲突时有明确规则。非法输入不写回，Esc 还原 |
| K-053 ColorPicker<br>`color-picker/default`<br>`color-picker/cancel-alpha`<br>参考 `ColorPicker` | **D2 · pickers · 适配 · 前置 K-009**<br>颜色及所属色彩空间、alpha 和输入草稿分开。HEX、RGB 与透明值明确格式。拖动只预览，确认一次，提供可键入替代 | 半透明颜色往返后误差有记录，透明度为 0 时能恢复原 RGB。输入半个 HEX、超界数字、连续拖动后取消均不污染原值 |
| K-054 TagInput<br>`tag-input/default`<br>`tag-input/ime-backspace`<br>参考 `TagField` | **D2 · pickers · 适配 · 前置 K-006**<br>组合 TextInput 和可移除标签。稳定键与显示名分离，去重、大小写、分隔符、数量策略由应用定义。支持键盘穿行与逐个移除 | 输入法组合时逗号和退格只编辑文本。粘贴重复项、同名不同 ID、超长标签、上限拒绝、删最后一项均有明确焦点和动作次数 |

### D3 · 加载与文件输入

| 组件与场景 | 实现与状态 | 边界场景与通过条件 |
|---|---|---|
| K-055 Skeleton<br>`skeleton/default`<br>`skeleton/layout-stability`<br>参考 `View / Animator` | **D3 · feedback · 组合**<br>占位预留与最终内容一致的尺寸，父容器负责忙碌语义。低动态模式用静态占位，隐藏和完成后停止刷新 | 慢数据转正常、空结果和错误。滚动锚点稳定，焦点不落在占位上，读屏不逐个播报。短请求避免反复闪烁 |
| K-056 FileDrop<br>`file-drop/default`<br>`file-drop/partial-reject`<br>参考 `DropZone / UploadList` | **D3 · dropzone · 适配 · 前置 K-004**<br>拖入、键盘按钮和系统选择器共用接收意图。传入文件描述或句柄，由宿主验证、读取、上传和取消。逐项报告拒绝原因 | 同一组合法、超限和不支持文件通过拖放和选择得到相同结果。嵌套落点只处理一次。取消选择不清空已接收项。无拖放能力时仍能完成流程 |

### D4 · 双向走完同一份草稿

1. 从工作台选择记录，打开属性，从宽屏收窄到约 390 逻辑像素，再测试 320、平板、常见桌面和两档断点两侧。窄屏可以触达导航、检索、示例代码和复制。横屏与软键盘遮挡下首错仍可见。
2. 修改日期、时间、标签和颜色，取消颜色预览，旋转，再宽屏恢复。比较实体键、草稿、滚动锚点、选区和副作用计数。读屏和纯键盘均能完成相同操作。
3. 慢加载过程中切换列表、选择和撤销，确认 Skeleton 不抢焦点，文件接受和拒绝可复查。用系统返回逐层关闭，恢复到原记录。
4. 对 iOS、Android 先选常驻控件、表单、选择器、导航与文件替代入口，逐项写真实可用范围。顶层示例能启动不能代表 Dock、图编辑、文件拖放或全部 56 项已在移动端通过。

<a id="candidates"></a>

## 10　候选专项 · 八个有结论的实验

每项都有实际工作。每个实验产出可运行的最小消费用例、成功与失败用例、依赖/许可核对、构建体积变化、平台证据和一份决策记录。用候选分支、隔离特性或独立样例验证，避免把实验引擎塞进常驻 Kit。没有实测证据时状态是待验证。确认不合适的原型保留决策、测量和可复现步骤，移除冗余生产路径。

| 组件与场景 | 最小可运行实验 | 入库前的判断条件 |
|---|---|---|
| K-057 Chart<br>`chart/default`<br>`chart/outlier`<br>参考 `Chart / Waveform` | **X1 · 候选 · 适配**<br>复用 Chart 或波形绘制，固定密集数据、孤立峰值、断点和负数。提供缩放、键盘查询和表格/文本摘要 | 采样后峰谷是否还在，命中能否映回原数据点？记录绘制与交互成本。不能准确保留极值就限制场景 |
| K-060 MathView<br>`math-view/default`<br>`math-view/bad-expression`<br>参考 `MathView` | **X1 · 候选 · 适配**<br>单独的公式展示，行内和块级排版，合法与非法表达式放在同一页。保留原文本替代 | 未知命令或超长公式是否局部降级并允许复制，是否阻塞同页其他内容？验证依赖能否与 rich-text 共用 |
| K-061 ImageViewer<br>`image-viewer/default`<br>`image-viewer/cancel-large`<br>参考 `Image / ImageCache` | **X1 · 候选 · 组合**<br>图片预览支持适配窗口、原始尺寸、平移缩放、键盘操作和错误占位。处理大图、坏图与异步切换 | 明确像素与内存上限。A 图加载中切 B 后旧回调不覆盖 B。取消和关页后缓存有界、资源可释放 |
| K-058 CodeEditor<br>`code-editor/default`<br>`code-editor/large-file-ime`<br>参考 `独立编辑引擎评估` | **X2 · 候选 · 评估**<br>对比独立编辑引擎与上游可复用能力。在隔离工程实现打开、输入、缩进、多步撤销、搜索和语法加载失败降级 | 中英文 IME、行尾、超长单行、大文件与大量行的延迟和内存是否可接受？选型记录需要引擎、许可、原生/Web 适配和维护成本 |
| K-059 RichTextEditor<br>`rich-text-editor/default`<br>`rich-text-editor/paste-roundtrip`<br>参考 `富文本编辑引擎评估` | **X2 · 候选 · 评估**<br>结构化文档中输入中英文，切换粗体与链接，跨段粘贴，撤销重做，导出再导入。明确允许的格式与降级 | 组合输入是否被拆成错误的历史记录？文字、样式范围和选择能否往返？未知格式能否安全退回纯文本？展示 Markdown 不能充当富文本编辑器 |
| K-062 EdgeEditor<br>`edge-editor/default`<br>`edge-editor/cancel-bend`<br>参考 `路径编辑手柄` | **X3 · 候选 · 自研 · 前置 K-042**<br>复用 NodeGraph 事务，给多段路径增删、移动控制点。包含键盘微调、曲线命中和取消 | 不同缩放下绘制与命中是否一致？一次拖动能否只撤销一次？目标删除或失焦取消后原路径必须完整 |
| K-063 TreeSelect<br>`tree-select/default`<br>`tree-select/filter-parent`<br>参考 `TreeSelect` | **X3 · 候选 · 适配 · 前置 K-035、K-010**<br>复用 TreeView 的层级与 Select 的选中键。筛选保留祖先、展开路径与禁用信息，临时高亮独立于确认值 | 同名子项、空搜索、异步加载、折叠后取消都能回到原值和原触发者。无不可达焦点或错选父节点 |
| K-064 Kanban<br>`kanban/default`<br>`kanban/reject-move`<br>参考 `Kanban` | **X3 · 候选 · 适配**<br>列表内和跨列移动使用卡片 ID、来源、目标及相邻键。鼠标、触控和“移到…”键盘菜单产生同一条意图 | 目标列被删、拖动越界、排序变化和宿主拒绝时能否无损复位？空列和虚拟滚动下能否准确定位？ |

**统一决策记录**　写明候选 ID、验证提交、复跑命令、数据规模、可用平台、故障复现、依赖代价、推荐去向和改变决策需要的新证据。选择“可选组件”“独立包”“应用范例”或“暂缓”。进入可选组件者须完整走第 04、05、11、12 节。需要新内核的候选优先隔离。候选验证完成与产品级交付分开计数，不替代任何主计划任务。

<a id="quality"></a>

## 11　每个组件如何证明做完

### 一张卡从开始到关闭

1. **确认需求和上游缺口**。查 `docs/components.csv` 的编号、特性、上游复用点和默认键。留一条成功路径、一条容易出错的路径。明确哪些由宿主决定，哪些必须跨平台一致。
2. **先约定接口**。列出 DSL 名与参数默认值、Rust Ref、可读状态、意图载荷、受控和不受控模式、程序回写、取消、错误及计时规则。提供直接模块路径。需要破坏既有接口时先写迁移示例。
3. **实现并验证模型**。测试空输入、最小/最大、重复 ID、过期响应、同帧重复事件、拒绝回退、销毁、重载和多次撤销。没有行为差异的简单派生可用模板和几何断言替代新状态机。
4. **打通完整操作路径**。独立工程只依赖 Kit。门户展示真实控件，至少包含默认和一个有意义的边界，关键交互组件必须覆盖全部风险状态。给出可复制片段、依赖开关、键盘与无障碍说明。不要保留空壳、死链接、仅有静态图片的预览或临时调试页。
5. **观察输出**。跑下面各层中适用的检查。目检真实截图和差异局部，记录测试命令、输入、输出与失败原因。截图、dump 和示例不能包含个人数据或凭据。
6. **反向验证**。刻意制造一次故障，确认对应测试能够识别，例如同名选项调换索引、关闭后返回过期结果、把焦点放在即将卸载的节点。撤销故障注入，复跑并审查最终 diff，不能把注入代码提交。
7. **记录和继续**。同步兼容表、本手册进度、变更说明及需要的迁移文档。对“实现、网站、独立使用、行为、像素、平台、发布”分别标注结果。遇到错误不要自动替换已审核的基准。

### 测试分工

| 层 | 运行与输入 | 判定 |
|---|---|---|
| model | `cargo test --locked -p makepad-kit-model`，用 Nix 壳执行。数据驱动的状态表、随机但固定种子的往返测试 | 无 GUI、无时钟依赖。稳定键、撤销、数值和取消可重复 |
| 真实 Widget 的无头测试 | 复用 [crates/kit/src/lib.rs](crates/kit/src/lib.rs) 里的 `HeadlessWindow`、`settle_focus`、`inspect_node`。测试树用 `set_root_widget`，根节点用实际 walk | 按顺序断言动作、状态、焦点和语义。请求聚焦后结算动作并分发 KeyFocus，勿把请求当成已聚焦 |
| 外部消费 | [kit-only](tests/fixtures/kit-only) 默认与单特性分别编译，新样例显式选择特性。检查无重名模板和重复 Makepad 来源 | 消费者无需直接依赖门户、内部 model 或测试工具。复制的示例能运行，缺失的可选导入被测试发现 |
| 原生图形与键盘 | [check-ui](scripts/check-ui) 为每个进程读取自己的 socket。用 `ui json=1` 的语义节点重新定位、真实点击/按键、收敛等待、保存坐标和两主题截图。文本测试按现有样例显式启用 a11y | 节点缺失与布尔 false 区分。检查动作次数、Tab 环、取消、重载和退出日志。截图定位使用当次真实坐标。虚拟时钟只用于确定性行为 |
| 浏览器 | 第 12 节同一站点两入口，桌面与窄屏、主题、深链接、路由、键盘、滚动、脚本和资源请求 | 真实交互、语义快照、帧图和日志一致。看不到异常并不足以证明行为正确 |
| 人工实机 | 系统候选输入、读屏器、切屏、真实拖放、触控、性能 | 记录硬件、后端、步骤、结果与已知限制。不可从 CI 推断平台通过 |

### CI 应怎样演进

- **已存在**　`ci.yml` 在 Ubuntu 与 macOS 上跑 Nix、静态检查、工作区单测、比较器离线测试、门户二进制和独立 fixture。它也执行导航样例的居中单测。它不执行所有真实窗口或系统输入法。`pages.yml` 是独立构建部署工作流。
- **从 A1 加入**　保留最小构建，增加已声明特性的单开、全开和消费场景。最小消费者要单独调用 Cargo，检查 `cargo tree -e features`。优先覆盖 `forms + overlays + feedback`、`data + workbench + dock`、`graph` 独开与 `graph + inspector + rich-text`、`adaptive + pickers + dropzone`。不要让依赖路径在单开时缺失。关掉模块后对应 DSL、导出和资源应消失。
- **从 B3 加入**　目录完整性、可复制示例、资产体积和沉重依赖检查。测同机空应用、基础 Kit、增加 data、增加 graph 的全量/增量构建和二进制差。模拟缺字、缺图标、网络慢和异步竞态。
- **发预览前**　以干净克隆重复安装与升级。确认上一可用版本的外部消费者仍能运行。出现可复现的错选、误提交、点击穿透、输入破坏、泄漏、崩溃或基准退化时，先修复再把相关能力升为预览。

### 可复现的性能预算

下表是待校准目标。用 release 构建和真实时钟，记录系统、CPU/GPU、渲染后端、窗口物理尺寸、刷新率、DPR、字体、工具链、Git SHA、场景种子和可见项数。预热后按同一输入轨迹至少跑五轮，保存每轮原始分布、P50/P95/P99、峰值内存和异常长帧。相同配置下中位结果退化超过 10% 时先复测和定位。

| 工作负载 | 目标和观察点 |
|---|---|
| 设置框开关 100 次 | 发起到首个可操作画面 P95 ≤100 ms，关闭后计时器、监听器和浮层回到原数 |
| 中英拖选 | 60/120Hz 上连贯，Web 事件处理 P95 目标 <3 ms。事件处理、从事件到呈现的延迟、整帧耗时分别测量 |
| 变高列表 1 万行、网格 1 万行 × 12 列 | 可见区与有限预取决定挂载数，60Hz 下滚动帧时长 P95 目标 ≤16.7 ms。检查预取、回收、离屏编辑和长文本的最坏帧 |
| 画布基础 1 千节点 / 3 千边 | 60Hz 缩放及拖动 P95 目标 ≤16.7 ms。测当前视口查询、拾取和路径重建 |
| 画布压力 1 万节点 / 3 万边 | 全图与局部两组分测。记录峰值、最差帧、可见量、降级策略与交互延迟。没有数据不宣传规模上限 |
| 网站冷启动 | 记录 HTML、Wasm、字体等实际请求量，下载、初始化和首个可交互时间分开。本次门户与 Settings 的 Wasm 大小分别为 8,500,941 与 8,500,947 字节，整个静态目录 69,225,837 字节。目录大小不能当单页下载量 |

每批只提交有长期价值的汇总、基准和复现方法。原始临时日志和操作视频放到被忽略的产物目录，跨机器必需证据另存可访问且脱敏的附件。不能把仅存在于某台机器的临时文件作为唯一结论依据。

<a id="platforms"></a>

## 12　网站与跨平台验收

### 门户是持续交付的一部分

[文档首页](https://futuping.github.io/makepad-kit/) 与 [Settings](https://futuping.github.io/makepad-kit/settings.html) 保留已有地址。`settings/` 是相对跳转入口。默认三个顶栏分区 Docs、Components、Blocks 共用主题与导航，不再增加一套桌面版。门户的 Rust 壳能在宿主编译只是同源调试能力。开发者仍可以把 Kit 控件嵌入其原生程序。

**A1 到 A8 的网站工作**

- 以 `catalog.rs` 为目录来源。正文、复制代码、搜索、侧栏、上/下页和页内导航必须指向同一页面。为每个组件加稳定 slug，处理 `TextInput → Input`、`CheckBox → Checkbox` 的历史命名。页面数量、组件数量和适用特性不要散落在多份文案里。外部用户看见的 API 名与 Rust/DSL 对应。
- 为新增组件提供直接可分享的链接。优先验证兼容 Pages 子路径的哈希路由或等价方案。当前两入口继续可用。测试刷新、无效 slug 降级、浏览器前进后退、主题切换、搜索定位和窄屏触达。不能假设静态主机支持任意深层路径重写。
- 组件文档每页至少包括用途、何时选用、安装和特性、最简预览、变体/边界、受控例子、Ref 与 Action、键盘与语义、设计令牌、平台限制、参考来源。复制示例必须包含所需依赖和注册路径。示例页不能偷偷依赖开发者本机路径或私有资源。
- B6、C4、D4 的业务范例增补到同一个 Blocks 目录，复用当前 Wasm 壳，不要每加一个范例都打包一份完整运行时，能直接试、重置并看见操作结果。专业能力在 Web 未就绪时明确展示受限原因和可运行子集，不能用能点击的静态假控件冒充原生能力。

### 每次 Web 变更必查

1. 用 `direnv exec . scripts/build-web` 重建，不改 `target/web-dist` 中的生成文件来修生产问题。默认输出为一次性目录，传入自定义参数前确认目录可被清理。检查 `index.html`、`settings.html`、`settings/index.html`、`.nojekyll` 和 HTML 引用的两份哈希 Wasm，确认无多余应用产物、残留本机路径或开发服务器请求。
2. 使用第 02 节的本地 HTTP 服务。在与生产相同的 `/makepad-kit/` 子路径再验证一次。可用 `direnv exec . scripts/build-web target/preview-site/makepad-kit` 后执行 `direnv exec . python3 -m http.server 8081 --bind 127.0.0.1 --directory target/preview-site`，仅将该临时目录用于本次测试。检查站内资源使用相对路径。
3. 在可用的本机环境先按 `ego-browser` 指南操作。待 `.canvas_loader` 消失，检查真实渲染、语义树与错误日志。Makepad 的 DOM 语义层可能被 Canvas 覆盖，先取目标的当前边界，再向中心发送真实指针事件。不能通过 JS 直接改业务状态代替点击。单击拖选和双击按词分开测，等待超过双击时间窗。
4. 从首页切暗色 → Input 输入 `新项目 Kit 03` → 拖选中英文 → 返回 Button → 搜索新组件 → 切换示例 → 复制代码并在独立工程编译。验证字体异步到达、窄屏、刷新和明暗重载后无空白、跳动或错页。检查控制台、失败的资源请求、Wasm 异常和无法操作的控件。
5. 打开 `settings.html`，改 Automatic daily backups，点 Save changes，在 Rollout window 打开时按两次 Esc。第一次只关列表，第二次焦点回 Save changes，保留未保存草稿。Cancel → Discard changes 后显示 Saved、`Echoes: 0`、`Committed#1`，开关恢复开启。再单独测试合法 Apply 只提交一次。关闭自建浏览器任务和临时服务。

**打包兼容层**　`scripts/build-web` 为当前 rev 用 `cargo-makepad` 的 `--no-threads`、`--no-location-detail` 和显式标准特性 `wasm-opt`。保留单线程静态托管，不要求站点提供 COOP/COEP 头。脚本内有对仅桌面适用的监视器、截图、时间戳、影子栈、资源路径和输入桥的适配。升级上游后逐项确认补丁仍命中，且旧问题尚存在才保留。当前不能假定 Wasm 中 `std::time::Instant` 可直接测性能，UI 定时用 Makepad 事件，浏览器测量使用浏览器时钟。

**文本桥是高风险区域**　Web 的 DOM 输入层接键盘、输入法和剪贴板，Canvas 按真实字形做指针命中。检查 `selectionchange` 只同步实际变化，不能重复提交或把光标拉回旧位置。高频移动可合帧，但在松手、按键、滚轮或离开窗口前必须冲刷最后一次移动。滚入视野、遮罩、打开 listbox 时不能误聚焦后面的输入框。修改打包器后必须看实物、测真实拖选，不只看生成 JS 中的字符串。

### 分平台证据矩阵

| 平台 | 当前可依据的结果 | 下一次升级前取证 |
|---|---|---|
| macOS Apple Silicon | 本机 Metal 真实测试窗口与自动化已有通过记录 | Retina / 外接屏、触控板、系统拼音候选、VoiceOver、200% 字号、增大对比度 |
| Windows | 待验证，当前 flake 没有 Windows 主机壳 | 明确可复现的构建与实机执行通道。Win32 / D3D11、125% 与 150% 跨屏、Ctrl 快捷键、拼音、高对比及 NVDA。现有脚本依赖 Unix 的进程和 socket 处理，要先移植或另用等价驱动 |
| Linux x86_64 | 有锁定 Nix 环境与 Ubuntu CI 定义，图形会话待验证 | 分别在 X11 和 Wayland 运行，记录后端。测 IBus 或 Fcitx 5、分数倍率、剪贴板、焦点与窗口生命周期 |
| Intel macOS | 当前未配置 | 如需承诺，先扩展 flake 并在对应硬件验证 |
| Chromium WebGL2 | 本地两入口及交互复验通过，旧版本有 Pages 记录 | 新提交每批检查。只有授权部署且线上复验后才写“线上通过” |
| Safari、Firefox、移动浏览器 | 待验证 | 冷启动、字体、输入控件与 Canvas 同步、复制、组合输入、触控捕获、软键盘与滚动 |
| iOS / Android 原生 | 只有打包入口设计，未完成真机验收 | D4 起核对 SDK 与签名条件，按实际设备验证安全区、返回、后台恢复、软键盘、文件选择和辅助技术 |

按平台和组件记录「通过 / 受限 / 失败 / 未测」，标明提交、系统与设备、渲染后端、倍率、场景、真实步骤、期望、结果和缺失证据。构建成功、浏览器模拟移动宽度、系统读屏实测分属不同列。用户在 Windows 和 Linux 使用 Kit 的需求保留，不因展示网站统一而取消。

<a id="release"></a>

## 13　R1、R2 · 稳定化、发布准备与跨会话交接

### 稳定等级及升级演练

| 等级 | 证据与责任 |
|---|---|
| 实验 | 能在独立消费者中运行，受开关隔离。文档写清尚未覆盖的设备、行为与变更风险 |
| 预览 | 默认、边界、键盘、主题、网站样例、真实使用方和声明支持的平台均有证据。已知限制已进入兼容表 |
| 稳定 | 独立 API 评审完成，至少两个独立消费者和两轮升级有证据，迁移说明完整，承诺的接口有回归测试 |
| 弃用 | 指向替代项与可运行迁移例，记录开始版本、兼容期和拟移除版本。稳定接口移除按主版本策略处理 |

**R1 工作包**

1. **覆盖核对**。将 64 个 K 编号与最终目录逐个核对。列出 56 个计划组件中每个的公开模板、具体特性、默认/边界键、站点入口、代码位置、消费者、测试和稳定等级。八项实验各有决策和证据。外部必需条件未满足时标待补证，不能把降级为实验当成完成缺失实现的方法。
2. **两种真实消费**。一个轻量设置或表单应用，一个数据或图工作区。彼此独立持锁，至少验证默认特性与复杂组合，开发目录、干净路径和资源打包均通过。两个共享同一门户的入口不算两个独立消费者。仅有仓库内自测时，还需取得独立使用证据才能宣称稳定。
3. **两轮升级**。选择实际存在的 A、B、C 三个可还原快照，分别练习 A → B 与 B → C。记录更新前后的 Rust 类型、`prelude`、DSL 名和属性、部件插槽、Action 语义、特性、主题键、静态资源、持久化格式和导入路径。每轮先用旧消费者运行并保存状态，再升级、迁移、重启、验证兼容和回退。记录需手改的文件及最短迁移示例。
4. **维护机制**。准备 `CHANGELOG.md`、迁移指南、支持矩阵、贡献指南、组件模板和兼容决策记录。每月评估上游升级，不机械追最新。改 Makepad rev 时独立提交，主工作区与独立消费者的锁文件、打包工具、导航兼容、主题、字体、语义和 Web 补丁一起复测。只撤回自己的失败变更，不能清空用户工作。
5. **资源和许可**。保留 [MIT](LICENSE-MIT) / [Apache-2.0](LICENSE-APACHE)、[Geist 与 KitText](crates/kit/resources/fonts/OFL.txt)、[Lucide](crates/kit/resources/icons/LICENSE-lucide)、[shadcn 参照](tests/visual/LICENSE-shadcn) 的来源。新增资源与第三方实现记录来源、固定版本、实际使用范围、修改和许可。不能把应用数据、个人路径或凭据打包进公开示例。

**R2 工作包**

- 先用 Git 精确 revision 准备消费者示例，确认依赖解算、字体、控件注册和主题。判断 Git 分发、预览包和注册表发布分别是否可行。当前 `publish = false`，不能在 README 宣称 crates.io 已发布。
- 如需发布到注册表，重查当时的依赖规则、所有可选依赖和上游兼容版本。先验证 model，再检查 kit 的打包内容与干净消费。图实验若阻挡发行，保持独立隔离，不牺牲基本消费者。不能通过跳过验证绕过依赖问题。
- 发布报告给出本次代码和文档提交、测试覆盖、实际支持平台、性能数据、已知限制、升级方法、源码复现与回退方法。真实设备尚缺则写待验证。没有发布授权时，完成本地验证和交接即可。
- 本地每批仅提交相关文件，先检查 staged、unstaged、untracked。只有用户明确授权时才能推送、部署、签名、打标签或发布包。`main` 有 Pages 自动部署，即使只改文档也可能触发。授权推送后用完整 40 位 SHA 分别检查 Pages 和适用的 Desktop 工作流。纯文档推送可能跳过 Desktop。等待结果，实测线上两个入口和本批新增路径，再报告 URL 与实际版本。

### 接续记录模板

每批结束时更新第 00 节的接续表、第 01 节任务行和下方记录。为节省上下文，保留最近一批详细记录，旧证据转入仓库内的版本文档或 Git 历史。不要每次重写整份手册。多个会话接力时，读取最新本地进度优先于附件中的初始状态。

```text
批次 / K 编号 / 状态
起始提交与已验证的代码提交
实际完成的文件、接口与默认及边界用例
门户页面、复制示例、独立消费命令与对应开关
执行过的检查及结果，包含失败、未测平台和复现方式
视觉记录，含参考版本、样本数、逐组精确率、MAE 与最差差异
反向验证发现的风险、修复和复测
阻塞项、可独立继续的工作、恢复条件
下一项的第一个文件、第一条命令和预期观察
本地提交、远端推送、Pages 与发布状态分别记录
```

### 最近一批 · R2（干净克隆与精确 Git `rev` 外部消费演练、全量原生与 Web 生产子路径验收、对抗性自省收官）

- 基于 `164faf7`（R1），完成 **`R2` 全流程收官演练与对抗性自省加固**：
  1. **干净克隆与精确 Git `rev` 外部消费者演练**：在 `$TMPDIR` 独立临时目录执行干净 `git clone`，运行 `makepad-kit-model --features candidates`（64 项单测）、`lite-settings` 与 `studio-workspace` 全部通过；另建仓外独立工程以 40 位精确 Git `rev` 依赖 `makepad-kit`（`default-features = false`），验证依赖解算、`KIT_FONT_ASSETS` 四套字体声明、控件脚本注册与 `vm.with_reload` 亮/暗主题状态保留全部通过。明确结论：Git 精确 `rev` 与本地 `path` 分发完全可行；由于上游 `makepad-widgets` 当前以锁定 Git `rev = "15cf31c3..."` 消费而非 `crates.io` 版本，工作区保持 `publish = false`（`makepad-kit-model` 零 Git 依赖，待上游发布后可率先发包）。
  2. **全量双倍率原生回归与冻结 M0 Button 基准**：`direnv exec . scripts/check-ui` 完整跑通全部 21 组双倍率（`2.0×` & `1.25×`）窗口场景与两组 Button 采样，23 份场景日志零 `"[E] "` 错误，M0 冻结基准保持 **`132,967 / 133,376` (`99.693%`)** 与 **`237,281 / 237,904` (`99.738%`)** 一字不差。
  3. **生产子路径静态 Web 包实测与截图目检捕获修复**：`scripts/build-web target/preview-site/makepad-kit` 构建单线程 Wasm 双入口（`makepad-kit-web` `10,472,206` B、`makepad-kit-settings` `10,472,210` B，动态校验全部 4 套字体与 29 枚 Lucide 图标，零 `$HOME` 字节残留）。通过 `ego-browser` 实测 `/makepad-kit/` 与 `/makepad-kit/settings/`（自动跳转 `settings.html`）冷启动、亮/暗切换、`#input` `新项目 Kit 03` 中英混排拖选、`#graph-studio`/`#adaptive-workspace`、`320px` 窄屏响应式布局及模态框内 `Select` 双层 `Escape` 与取消零回声（`Echoes: 0`、`Committed#1 -> Committed#2`）；在 `read_file` 逐张目检截图时发现 `Cmd+K` 搜索无空格别名 `"FileDrop"` 因未按匹配权重排序而落入摘要提及 `KitFileDrop` 的 `Adaptive Workspace`，当即实现 `rank_search_pages` 五级相关性排序并补齐全部 63 页首项命中单测（`cmd_k_search_ranks_every_page_and_tail_component_first_by_title_slug_and_kit_alias`），同时加固模态 `KitDialog`/`KitDrawer` 内 `KitSplitPane`/`KitDataGrid`/`KitNodeGraph` 活跃拖拽或单元格编辑的按层 `Escape` 让渡及 HTML 启动壳 `v0.5` 版本号一致，重打包后于 Chromium 实测确认 `#file-drop` 与末页 `#virtual-list` 均首项直达。
  4. **洁净树与授权边界**：通过全套 `cargo fmt --check`、`clippy -D warnings`、四套独立锁文件工作区测试、冻结基准零改动校验、全仓零 `$HOME` 路径泄漏检查与 `nix flake check --no-update-lock-file`。所有变更仅在本地 `main` 提交，未执行 `git push`、未部署线上 Pages、未打标签或发布注册表。
