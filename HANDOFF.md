# Makepad Kit · M0 开发交接

**接手入口**　[公开仓库](https://github.com/futuping/makepad-kit) · [M0 代码快照](https://github.com/futuping/makepad-kit/tree/d79593a950e9546c92d1fac5619edc679785dfc2) · [组件清单](docs/components.csv) · [本轮 CI](https://github.com/futuping/makepad-kit/actions/runs/52207847346)

## 给 Gemini / Antigravity 的第一条任务

> 在 Makepad Kit 的现有工作区继续开发。先阅读 HANDOFF.md、README.md、tests/visual/README.md 和 docs/components.csv，检查当前 Git 分支与用户改动，跑通原有 Button Gallery 和自动化场景。M0 的 Button、原生 Gallery 和独立消费者已打通。先用 `scripts/check-ui` 复查禁用焦点与两套视觉基准。不要替换原始浏览器参考图或放宽比较规则。下一批只实现 v0.1 的 K-001 Label、K-002 Icon、K-003 Divider、K-005 IconButton，保留 K-004 Button 的公开模板、动作与基线。按 shadcn/ui Base 页面选定一套明确的视觉参照，先记录尺寸、颜色和字体再编码。优先派生原有控件，给每个新增组件补默认场景、关键边界场景、暗色、可访问语义与回归断言。保持独立消费者可以编译。完成后报告修改范围、测试结果、截图对比和未解决差异，更新交接文档。暂缓节点图、数据库和大规模拆包。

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
| [apps/gallery/src/specimen.rs](apps/gallery/src/specimen.rs) | 示例单元独立居中，按 1/64 设备像素的网格计算剩余空间，不给特定文案写偏移 |
| [crates/kit/src/navigation.rs](crates/kit/src/navigation.rs) | 针对上游 Button 注册 Tab 停靠点的兼容处理，升级 Makepad 时必须复查 |
| [apps/gallery/src/story.rs](apps/gallery/src/story.rs) | 10 个可交互案例和 1 个禁用案例的稳定 ID、控件路径、变体、尺寸与 Inspector 代码片段 |
| [tests/fixtures/kit-only](tests/fixtures/kit-only) | 独立 Cargo workspace，只依赖 Kit，验证原生与 Kit 按钮共存。examples 下另有独立焦点与文案案例 |
| [tests/scenarios/button.py](tests/scenarios/button.py) | 启动自己的隐藏窗口，按语义找控件、在真实区域点击、按键、保存截图，退出时回收实例 |
| [tests/visual](tests/visual) | 浏览器截图、采样范围、比较和自检脚本、许可与误差口径 |
| [字体生成](scripts/build-button-font.py) · [字体说明](crates/kit/resources/fonts/README.md) | 可复现的字形生成工具，日常开发直接使用随仓库提供的资源 |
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
direnv exec . cargo check --manifest-path tests/fixtures/kit-only/Cargo.toml --all-targets --locked
direnv exec . python3 -m unittest discover -s tests/visual -v
direnv exec . scripts/check-ui
```

用下面的命令直接运行独立消费者与焦点样例。

```sh
direnv exec . cargo run --manifest-path tests/fixtures/kit-only/Cargo.toml --locked
direnv exec . cargo run --manifest-path tests/fixtures/kit-only/Cargo.toml --example navigation --locked
```

第一个窗口依次点击 Makepad 和 Kit，预期输出 Makepad 1、Kit 2。关闭窗口后运行第二个。在 Continue 聚焦时按 D 禁用，再按 D 恢复。这个程序只依赖 Kit，没有引入 Gallery 的组件或焦点代码。

## 3. M0 第二轮验收 · 2026-12-28

### 视觉结果

[设计参照](https://ui.shadcn.com/docs/components/base/button) 使用 shadcn/ui Base 的中性色和 Geist Medium。默认高度 32px，外圆角 10px，1px 边框，水平内边距 10px，字号 14px 对应 10.5pt。两套检查均为 macOS 27.0.1、Apple Silicon、2× 像素密度的静态按钮矩形。完整口径、截图和命令见[视觉测试](tests/visual/README.md)。

| 指标 | 原 M0 | 本轮原基准 | 本轮新增独立文案 |
|---|---:|---:|---:|
| 取样区域 | 14 | 14 | 22 |
| 严格 RGB 一致率 | 93.068% | **99.693%** | **99.738%** |
| 不一致像素 | 9,245 | 409 | 623 |
| 每通道平均绝对误差（0–255） | 1.49630 | 0.00247 | 0.00219 |
| 最大单通道差 | 142 | 4 | 4 |

- 原始图片与坐标未动，离线测试锁定了两个文件的 SHA-256。最初差异集中在文字带 8,686、圆角 537、其他边 22。本轮降至 150、259、0。409 个差异像素中有 395 个仅相差一个色阶。两组尺寸误差均小于 0.007 逻辑像素。
- 组件保留任意文本、Makepad 排版与原生事件。新字体从锁定的可变 Geist 字体提取字形覆盖率，按四个水平子像素相位采样。字重在可变字体上求值，保留更精细的字宽。脚本使用语义色、Display P3 混色、圆角覆盖和单独的半透明描边裁剪。字体生成器不读取任何样例文案或对照图。KitText 约增加 1.24 MiB 资源。
- 新增用例使用普通左对齐布局，包含 11 个不同文案及全部四个尺寸。它帮助定位 XS 的基线、Small 的 12.8px 分数尺寸与连字问题。两套分数独立统计，不代表整个窗口或所有屏幕。
- **尚未逐像素完全一致**。两套严格检查目前都会返回非零。剩余差异主要是抗锯齿覆盖、半透明暗色 Outline 内侧、字形混色和 8 位取整。不要把测试图当运行时资源，不要在比较器中平移搜最优位置。若继续优化，优先核对 GPU 色彩转换和轮廓采样，并复查第二套用例。

```sh
direnv exec . python3 tests/visual/compare.py --strict
direnv exec . python3 tests/visual/compare.py --captions --strict
# 仅在 Apple Silicon 上验证随库提交的字体，日常构建无需运行
nix develop .#fonts --no-update-lock-file --command python3 scripts/build-button-font.py --check
```

### 禁用焦点修复

[上游 Button](https://github.com/makepad/makepad/blob/15cf31c3a0f67f762acf7c382b8322554b6415d3/widgets/core/src/button.rs#L2050) 即使在禁用时也会登记停靠点。Kit 在注册时每个 Cx 安装一次兼容处理。它用脚本原型识别 Kit 按钮，在普通 Tab 或 Shift+Tab 分发时暂时屏蔽不可用停靠点，下一事件到来时只恢复仍有效的记录。窗口、模态作用域和滚动定位继续由 Makepad 管理。当前聚焦按钮被动态禁用时，在绘制前清除仍指向它的焦点。原生 Button 的默认行为不变。

- Gallery 测试实际读取完整正反向焦点顺序，核对可用控件只经过一次，Disabled 保持可见且点击不产生动作。测试还覆盖主题往返、Space、Return、计数、Inspector 和 Reset。
- [独立样例](tests/fixtures/kit-only/examples/navigation.rs) 验证首尾及连续禁用、嵌套布局、与原生控件共存、动态禁用、恢复和重新激活。焦点过滤不依赖 Gallery 的路径。上游语义仍可能同时报告 focusable 和 disabled，测试以实际 focused 状态和动作结果为准。
- 当前对 Tab 的过滤会遍历已挂载控件。未来大表格和弹窗接入时应测开销及模态焦点环。升级上游时先确认其是否已跳过禁用项目，再通过两个窗口的测试决定能否删除兼容模块。

### 验证边界

本机 Rust 1.101.0、Cargo 1.101.0，已通过 Nix 校验、格式、Clippy、4 项 Rust 测试、3 项比较器测试和原生窗口场景。首次 `scripts/check-ui` 会把匹配当前 Makepad 提交的 CLI 安装到 `target/tools`，需要桌面会话。截图和诊断均留在 `target/scenarios/`。另在 1×、1.25×、1.5× 和 3× 做了原生显示冒烟检查，未用这些倍率计算严格一致率。

[桌面 CI](.github/workflows/ci.yml) 检查 macOS 和 Ubuntu 的工具链、构建、离线比对逻辑及独立消费者。图形和键盘回归在本机桌面执行。悬停色仅做抽查，焦点、按下、不同背景、其他文字系统、大量组件和读屏不在静态比较成绩内。Windows、Web、iOS、Android 尚未完成验证。未发布 crates.io 包或正式安装包。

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
