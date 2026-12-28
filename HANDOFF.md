# Makepad Kit · M0 开发交接

**接手入口**　[公开仓库](https://github.com/futuping/makepad-kit) · [M0 代码快照](https://github.com/futuping/makepad-kit/tree/f4dacda149310b8ab7255f787a9efcf1f8ce4232) · [组件清单](docs/components.csv) · [CI](https://github.com/futuping/makepad-kit/actions)

## 给 Gemini / Antigravity 的第一条任务

> 在 Makepad Kit 的现有工作区继续开发。先阅读 HANDOFF.md、README.md、tests/visual/README.md 和 docs/components.csv，检查当前 Git 分支与用户改动，跑通原有 Button Gallery 和自动化场景。M0 已有一个能用的 Button 垂直切片。下一批只实现 v0.1 的 K-001 Label、K-002 Icon、K-003 Divider、K-005 IconButton，保留 K-004 Button 的公开模板、动作与基线。按 shadcn/ui Base 页面选定一套明确的视觉参照，先记录尺寸、颜色和字体再编码。优先派生原有控件，给每个新增组件补默认场景、关键边界场景、暗色、可访问语义与回归断言。保持独立消费者可以编译。完成后报告修改范围、测试结果、截图对比和未解决差异，更新交接文档。暂缓节点图、数据库和大规模拆包。

本机仓库位于 `~/makepad-kit`，远端是 `futuping/makepad-kit` 的 `main`。上述快照是代码起点，后续提交以仓库实际历史为准。不要用 reset 覆盖用户新增的代码。跨机器接手可以从远端克隆。

## 1. 五分钟定位

| 位置 | 接手时看什么 |
|---|---|
| [Cargo.toml](Cargo.toml) | Workspace 统一指定 Makepad 的 Git URL 和精确 rev，关闭上游默认特性 |
| [crates/model/src/lib.rs](crates/model/src/lib.rs) | 纯 Rust 变体、尺寸和单位，完全不依赖 GUI |
| [crates/kit/src/lib.rs](crates/kit/src/lib.rs) | 唯一常规入口、prelude 和脚本注册顺序 |
| [crates/kit/src/theme.rs](crates/kit/src/theme.rs) | Light / Dark 中性语义色与三套 Geist 字重，跟随 Cx 的 BaseTheme |
| [crates/kit/src/components/button.rs](crates/kit/src/components/button.rs) | 基于 ButtonFlat 的样式、SDF 圆角、焦点、按压与禁用绘制 |
| [apps/gallery/src/main.rs](apps/gallery/src/main.rs) | 窗口、按钮实例、动作分发、主题重载、复制代码、重置 |
| [apps/gallery/src/story.rs](apps/gallery/src/story.rs) | 10 个可交互案例和 1 个禁用案例的稳定 ID、控件路径、变体、尺寸与 Inspector 代码片段 |
| [tests/fixtures/kit-only](tests/fixtures/kit-only) | 独立 Cargo workspace，只依赖 Kit，验证原生与 Kit 按钮共存 |
| [tests/scenarios/button.py](tests/scenarios/button.py) | 启动自己的隐藏窗口，按语义找控件、在真实区域点击、按键、保存截图，退出时回收实例 |
| [tests/visual](tests/visual) | 官网截图、浏览器边界、比较脚本、许可、误差口径 |
| [docs/components.csv](docs/components.csv) | 10 类、56 个分期目标、8 个候选。按 K 编号追踪，不等于已实现清单 |

## 2. 用已有 Nix 环境复现

本机 Apple Silicon macOS 已运行。Linux 的 Nix shell 目标是 x86_64-linux。进入仓库后先检查 `.envrc`、`flake.nix`、`flake.lock`，沿用现有环境和锁文件。首次克隆到新路径时，确认配置后可执行 `direnv allow .`。使用 Nix 提供的工具链，不需要安装 rustup 或系统 Python。

```sh
cd "$HOME/makepad-kit"
git status --short --branch
git log -3 --oneline
direnv exec . rustc --version
direnv exec . cargo run --locked -p makepad-kit-gallery
```

没有 direnv 时，等价入口是 `nix develop --command cargo run --locked -p makepad-kit-gallery`。主窗口使用英文，点击六个变体或四个尺寸可查看示例代码和事件计数。用 Dark / Light 切换主题，Reset 重置，Copy code 将示例写入剪贴板。关闭窗口或另开终端再运行以下检查。

```sh
nix flake check --no-update-lock-file
direnv exec . cargo fmt --all -- --check
direnv exec . cargo clippy --workspace --all-targets --locked -- -D warnings
direnv exec . cargo test --workspace --locked
direnv exec . cargo build --workspace --locked
direnv exec . cargo fmt --manifest-path tests/fixtures/kit-only/Cargo.toml -- --check
direnv exec . cargo check --manifest-path tests/fixtures/kit-only/Cargo.toml --locked
direnv exec . scripts/check-ui
```

独立消费者也要运行一次：

```sh
direnv exec . cargo run --manifest-path tests/fixtures/kit-only/Cargo.toml --locked
```

依次点击 Makepad 和 Kit，预期输出 Makepad 1、Kit 2。这验证了宿主同时使用上游模板与 Kit 模板时两条事件路径独立。不要用 Gallery 的依赖或默认特性掩盖这个小项目的错误。

## 3. 已验证和仍待关闭的项目

- 本机 Rust 1.101.0，Cargo 1.101.0。Nix 检查、格式、Clippy、3 项 Rust 测试、主工程构建及单依赖消费者通过。
- 原生 Gallery 实际运行。已自动验证 6 种变体、4 档高度、禁用控件、Tab 从 Default 切换到 Secondary、Space / Return、Inspector 内容、重置、主题来回切换和状态保留。另有[亮色](docs/gallery-light.png)和[暗色](docs/gallery-dark.png)截图。
- 首次执行 UI 检查会用同一 Makepad rev 将 Remote CLI 装入 `target/tools`。需要正常的桌面会话。进程使用本地 socket、虚拟时钟、1120 × 800 逻辑像素、2 倍像素密度。结果只写到 `target/scenarios/button-*`。若首帧未到，等语义节点出现再推进时钟。
- 设计参照为 [shadcn/ui 的 Base Button](https://ui.shadcn.com/docs/components/base/button)。默认 32px 高、外半径 10px、1px 边框、水平内边距 10px、Geist Medium 14px。Makepad 文字以点为单位，14px 对应 10.5pt。默认填充只占边框内的 30px。舞台色和禁用态按中性背景校准。
- **逐像素完全一致仍未达成**。本机 2× 静态对比覆盖 6 个变体和 Disabled 的亮暗两组共 14 个矩形。124,131 / 133,376 个像素的 RGB 三通道完全相同，约 93.068%，每通道平均绝对误差 1.496/255，尺寸最大差 0.021 逻辑像素。基线检查通过。运行 `direnv exec . python3 tests/visual/compare.py --strict` 应返回非零，保留此结果。优先分析字形抗锯齿、子像素定位和圆角边缘。不能以 Kit 输出替代官网基准、降低阈值或用静态图片替代控件。
- 其他尺寸已测高度与交互，尚未对各尺寸 × 变体、悬停、焦点、按下、图标和非中性背景执行像素等价检查。复制按钮的系统剪贴板和读屏仍需人工验收。上游 Button 会为被禁用控件保留 Tab 停靠点。已确认点击 Disabled 不产生动作，完整 Tab 环中仍能聚焦该项。可先用独立用例验证，再评估在上游 [Button 导航注册处](https://github.com/makepad/makepad/blob/15cf31c3a0f67f762acf7c382b8322554b6415d3/widgets/core/src/button.rs#L2050)修正，避免在 Gallery 硬编码跳过某个 ID。固定宽度内容区在小窗口可滚动，完整窄屏布局留待后续。
- [.github/workflows/ci.yml](.github/workflows/ci.yml) 覆盖 macOS 与 Ubuntu 构建，不代表两端实机视觉验收。Linux 已修复 Git 和宿主 glibc 混用。Windows 未设置构建环境。Web、iOS 和 Android 未验证。没有发布 crates.io 包、安装包或正式版本。

## 4. 保持的架构约束

1. 应用根保持 `pub use makepad_kit::makepad_widgets;`，宏需要在 crate 根解析同一副本。注册顺序是上游 widgets、Kit、应用。每轮重载都重新注册，默认主题只在首次启动设置。切换使用 `set_base_theme` 加 `cx.request_style_reload()`。
2. 用 `mod.kit` 和 `Kit*` 隔离脚本命名。Button 保留 Makepad 的 ButtonRef、ButtonAction、命中、焦点和键盘处理。同一次用户激活不再平行派发 Kit 动作。
3. 视觉组件只读取语义色，基础量放在 model 或统一主题层。字体和第三方资源要有来源和许可。用真实可运行的 Gallery 验证，Rust 编译成功不能发现所有脚本或 GPU 错误。
4. 依赖方向是 Gallery → Kit → model / makepad-widgets。model 不引入 Cx、WidgetRef、磁盘、网络和计时器。主库暂不依赖数据网格、图编辑或媒体组件族。Kit 主库与 fixture 各有一个锁文件，升级时需一起验证。
5. 目前上游固定在 [15cf31c](https://github.com/makepad/makepad/tree/15cf31c3a0f67f762acf7c382b8322554b6415d3)。不要直接改用较旧的 crates.io API。多窗口主题仍按 Cx 共享，KitHost 是 v0.1 的计划，不是现成接口。

## 5. 到 v0.1 的建议提交顺序

| 批次 | 内容 | 合并前的验证 |
|---|---|---|
| A | K-001 Label、K-002 Icon、K-003 Divider、K-005 IconButton | 增加 Gallery 分组，稳定 Story ID，图标来源与许可，中文长文案、125% 缩放、装饰图标与按钮名称 |
| B | K-006 TextInput、K-009 Field | 中文输入法候选回车不提交，光标和撤销保持，错误文案换行，标签和输入框建立语义关系 |
| C | K-007 CheckBox、K-008 Switch | 混合态、禁用、Space、受控值拒绝后的回退 |
| D | K-010 Select、K-011 Tooltip、K-012 Dialog 和每窗 KitHost | 同一窗口只挂一套菜单和提示层。菜单内按 Esc 回到 Dialog，再按 Esc 回到触发者，无点击穿透 |
| E | 设置样例与兼容表 | 12 个控件均有默认和边界案例，取消不改业务值，三桌面验证证据分开记录 |

**第一批的完成条件**是新控件可以从外部项目使用，Gallery 有能定位和复现的场景，既有 Button 行为和视觉检查没有退化。不要把所有候选组件一次性加入构建。

后续 v0.2 做表单、异步检索与浮层，v0.3 做虚拟列表、数据工作台、命令和 Dock。v0.4 才引入可选图编辑实验。宿主持有文档、业务 ID 和撤销历史，图组件只提交 Begin / Update / Commit / Cancel 意图。v0.5 再系统验证触控和窄屏。详细条目见组件清单。
