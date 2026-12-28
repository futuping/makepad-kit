# Makepad Kit · v0.1 批次 A 开发交接

**接手入口**　[公开仓库](https://github.com/futuping/makepad-kit) · [组件清单](docs/components.csv) · [视觉基准说明](tests/visual/README.md) · [字体说明](crates/kit/resources/fonts/README.md) · [图标说明](crates/kit/resources/icons/README.md)

## 给下一轮开发的任务（v0.1 批次 B）

> 在 `~/makepad-kit` 的现有工作区继续推进 v0.1 批次 B。先阅读 `HANDOFF.md`、`README.md`、`tests/visual/README.md` 和 `docs/components.csv`，检查当前 Git 分支与工作树改动，运行 `nix flake check --no-update-lock-file`、工作区测试和 `direnv exec . scripts/check-ui`，确认 M0 + 批次 A（`K-001 Label`、`K-002 Icon`、`K-003 Divider`、`K-004 Button`、`K-005 IconButton`）的所有测试、两套 Button 视觉基准（`99.693%` / `99.738%`）及 `2×`、`1.25×` 场景通过。不要替换原始浏览器参考图或放宽比较规则。下一批只实现 v0.1 批次 B 的 **`K-006 TextInput`** 与 **`K-009 Field`**（复用已完成的 `KitLabel`），保留现有 `K-001`..`K-005` 的公开模板、动作与回归断言。按 `shadcn/ui Base` 的 Input / Field 页面选定并记录尺寸、颜色、圆角、焦点环与字重后再编码。重点验证中文输入法候选回车不误提交、外部回写不破坏光标选区与撤销历史、必填与错误提示换行不挤掉输入区，以及 `Label` 与 `TextInput` 的 `a11y.label_for` / `labelled_by` 语义关联。同步扩展 Gallery 分组案例、`tests/fixtures/kit-only` 独立消费者与自动化回归断言，完成后报告修改范围、测试结果、截图对比与未解决差异并更新本交接文档。暂缓节点图、数据库和大规模拆包。

本机仓库位于 `~/makepad-kit`，远端是 `futuping/makepad-kit` 的 `main`。不要用 `git reset` 覆盖用户未提交改动。

## 1. 五分钟定位

| 位置 | 接手时看什么 |
|---|---|
| [Cargo.toml](Cargo.toml) | Workspace 统一指定 Makepad Git URL 与精确 rev `15cf31c`，关闭上游默认特性 |
| [crates/model/src/lib.rs](crates/model/src/lib.rs) | 纯 Rust 组件变体、尺寸与像素度量（`LabelVariant`、`IconSize`、`DividerOrientation`、`Button*`、`IconButton*`），无 GUI 依赖 |
| [crates/kit/src/lib.rs](crates/kit/src/lib.rs) | 唯一常规入口、`prelude`、脚本注册顺序及无头 `Cx` 语义与排版单元测试 |
| [crates/kit/src/theme.rs](crates/kit/src/theme.rs) | Light / Dark 中性语义色（含 `separator`）与 Geist Regular / Medium / SemiBold + `KitText` 字重 |
| [crates/kit/src/components/label.rs](crates/kit/src/components/label.rs) | `K-001`：基于上游 `Label`，关闭 `ink_centered` 与抖动，保证中英文、省略长文案与空值共用同一排版基线 |
| [crates/kit/src/components/icon.rs](crates/kit/src/components/icon.rs) | `K-002`：`KitIcon` 与 `mod.kit.icons.*`，默认装饰态写入 `States::HIDDEN`，缺失或空 SVG 保持尺寸并绘制圆角斜线占位框 |
| [crates/kit/src/components/divider.rs](crates/kit/src/components/divider.rs) | `K-003`：基于上游 `Divider`，顶点着色器将横竖主副轴吸附至整数设备像素（`>= 1px`），支持带文字分隔且在 `125%` 缩放不断裂 |
| [crates/kit/src/components/button.rs](crates/kit/src/components/button.rs) | `K-004`：基于 `ButtonFlat` 的六种变体与四种尺寸、Display P3 混色、圆角覆盖与 3px 焦点环 |
| [crates/kit/src/components/icon_button.rs](crates/kit/src/components/icon_button.rs) | `K-005`：派生自 `KitButton` 的五种表面与四种方框尺寸，继承 `ButtonRef`/`ButtonAction`、禁用焦点过滤与 `a11y_name` |
| [crates/kit/src/navigation.rs](crates/kit/src/navigation.rs) | 按 `KitButton` 脚本原型链识别所有 `KitButton` 与 `KitIconButton`，在 Tab / Shift+Tab 中屏蔽禁用项并在动态禁用时释放焦点 |
| [crates/kit/resources/icons](crates/kit/resources/icons/README.md) | 随库提供的 9 个 ISC 许可 Lucide 24×24 图标，内含非渲染 24×24 外框以保持 `DrawSvg` 光学边距一致 |
| [apps/gallery/src/main.rs](apps/gallery/src/main.rs) · [story.rs](apps/gallery/src/story.rs) | `Foundation & Actions` 与 `Layout & Containers` 两大分组、38 个稳定 Story ID、常驻底栏 Inspector、`Next story` 目录巡检与 `OverlayLayers` |
| [tests/fixtures/kit-only](tests/fixtures/kit-only) | 独立 Cargo workspace：含 `main.rs`、`examples/navigation.rs`、`examples/captions.rs` 与批次 A 综合验收 `examples/foundation.rs` |
| [tests/scenarios/button.py](tests/scenarios/button.py) · [foundation.py](tests/scenarios/foundation.py) | 隐藏原生窗口自动化：覆盖 Gallery 全焦点环、38 个案例目录、全画布暗色切换，以及 `foundation` 在 `2×` 与 `1.25×` 下的语义和像素连续性断言 |
| [tests/visual](tests/visual/README.md) | 冻结的 `shadcn/ui Base` 浏览器参考图、采样坐标、比较器与离线锁定测试 |
| [docs/components.csv](docs/components.csv) | 10 类、56 个分期目标与 8 个候选；当前已完成 `K-001`..`K-005` |

## 2. 批次 A 视觉参照与设计记录（shadcn/ui Base）

所有新增组件均对齐 `shadcn/ui Base`（`button`、`label`、`separator` 页面实测计算样式），单位为逻辑像素（Makepad 字号换算 `1 CSS px = 0.75 pt`）：

| 组件 | 公开模板 (`mod.kit.*`) | 尺寸与字重 | 颜色映射 (`mod.kit.palette`) | 关键语义与边界处理 |
|---|---|---|---|---|
| **K-001 Label** | `KitLabel`、`KitLabelMuted`、`KitLabelCaption`、`KitLabelTitle` | `14px` Medium (500) / `14px` Regular (400) / `12px` Regular (400) / `16px` SemiBold (600)；`padding: 0`，`line_spacing: 1.0` | `foreground`（亮 `#000000` / 暗 `#fafafa`）、`muted`（亮 `#737373` / 暗 `#a1a1a1`） | `ink_centered: false` 使英文、中文回退（`lxgw_wenkai_regular`）、单行 `TextOverflow.Ellipsis` 长标题与空串 `""` 严格落在同一基线；省略后 `node.name` 与 `node.text` 仍暴露完整原文 |
| **K-002 Icon** | `KitIconXs` (`12`)、`KitIconSm` (`14`)、`KitIcon` (`16`)、`KitIconLg` (`20`)、`KitIconMuted` | 24×24 Lucide 描边图标（`stroke-width="2"`，圆头圆角），`clip_x/y: false` | 默认 `foreground`，弱化 `muted`，占位描边 `muted` (`70%` 透明) | `a11y_name` 与 `a11y.label` 均为空时默认标记 `States::HIDDEN`（由 `CxA11y` 剪除，零额外读屏或键盘焦点）；具名时暴露 `Role::Image`；缺失或空 SVG 保持 `size × size` 布局并绘制圆角斜线占位框 |
| **K-003 Divider** | `KitDivider`、`KitDividerVertical` | `1px` 细线（横向 `width: Fill`，纵向 `height: Fill`），`padding: 0`，可选 `12px` 行内文字（`spacing: 8`） | `separator`（亮 `#e5e5e5` / 暗 `rgba(255,255,255,0.10)`），文字 `muted` | 暴露 `Role::Separator`；顶点着色器按 `max(1, round(thickness * dpi)) / dpi` 对齐设备像素网格，横竖与带文字双段在 `1×`、`1.25×`、`2×` 均不断裂 |
| **K-005 IconButton** | `KitIconButton`、`Secondary`、`Outline`、`Ghost`、`Destructive` 及 `Xs` (`24`)、`Sm` (`28`)、`Lg` (`36`) | 方框 `24/28/32/36`，外圆角 `8/8/10/10`，内图标 `12/16/16/16`；`padding: 0`，`text: ""` | 与 `KitButton` 五套表面、悬停、P3 危险色及 3px 焦点光晕一致；禁用图标 `opacity: 0.5` | 派生自 `KitButton`，自动复用 `ButtonRef`、`ButtonAction` 与禁用 Tab 过滤；由 `a11y_name` 提供可读按钮名称，外包 `Tip{ text: "..." }` 时提示文案不会覆盖按钮 `name` |

## 3. 用已有 Nix 环境复现与验证

进入仓库后沿用现有 `.envrc`、`flake.nix` 与 `flake.lock`，无需安装 rustup、全局 Python 包或外部浏览器工具：

```sh
cd "$HOME/makepad-kit"
git status --short --branch
nix flake check --no-update-lock-file
direnv exec . cargo fmt --all -- --check
direnv exec . cargo clippy --workspace --all-targets --locked -- -D warnings
direnv exec . cargo test --workspace --locked
direnv exec . cargo fmt --manifest-path tests/fixtures/kit-only/Cargo.toml -- --check
direnv exec . cargo check --manifest-path tests/fixtures/kit-only/Cargo.toml --all-targets --locked
direnv exec . python3 -m unittest discover -s tests/visual -v
direnv exec . scripts/check-ui
```

手动体验原生窗口与独立消费者样例：

```sh
direnv exec . cargo run --locked -p makepad-kit-gallery
direnv exec . cargo run --manifest-path tests/fixtures/kit-only/Cargo.toml --locked
direnv exec . cargo run --manifest-path tests/fixtures/kit-only/Cargo.toml --example navigation --locked
direnv exec . cargo run --manifest-path tests/fixtures/kit-only/Cargo.toml --example foundation --locked
```

## 4. 当前验收结果与未解决差异 · 2026-12-28

### 测试与视觉对比结果

- **静态与单元测试**：`nix flake check`、`cargo fmt`、`cargo clippy -- -D warnings`、7 项工作区 Rust 测试（含 `crates/kit` 在 `1×`、`1.25×`、`2×` 下的无头 `Cx` 基线、省略语义、装饰图标隐藏、缺失图标尺寸、分隔线语义与 `IconButton` 原型链测试）、3 项离线视觉评分器锁定测试及 `kit-only` 全目标编译均通过。
- **既有 M0 Button 视觉基准（零退化）**：
  - Gallery 原始 14 个采样框（`2×`）：**`132,967 / 133,376` 严格一致（`99.693%`）**，不一致像素 `409`（文字带 `150`、圆角 `259`、其他边 `0`，其中 `395` 个仅差 1 色阶），`MAE = 0.00247 / 255`，最大单通道差 `4`。
  - 独立消费者 22 个新文案框（`2×`）：**`237,281 / 237,904` 严格一致（`99.738%`）**，不一致像素 `623`（文字带 `221`、圆角 `402`、其他边 `0`，其中 `611` 个仅差 1 色阶），`MAE = 0.00219 / 255`，最大单通道差 `4`。
- **批次 A 原生场景与多倍率回归（`scripts/check-ui`）**：
  - Gallery（`1120×800@2` 与全画布 `1120×1960@2`）：亮/暗主题切换无着色器或脚本错误；Inspector 完整巡检全部 38 个稳定 Story ID 与 2 个分组；正反向 Tab 环完整遍历 24 个可用按钮并跳过禁用的 `KitButton` 与 `KitIconButton`，`Label`、`Icon`、`Divider` 不抢焦点。
  - `kit-only` 独立消费者 `foundation`（`760×560@2` 与 `760×560@1.25`，亮/暗双主题）：实测英文、中文、中英混排与空标签行高及顶边/基线误差 `< 0.01px`；中文与英文长标题单行省略后语义树仍完整保留原文；7 个装饰图标在语义树中完全隐藏，具名图标与 `20×20` 缺失占位框均渲染可见像素；横竖及带标题分隔线在 `200%` 与 `125%` 缩放下逐像素连续无断裂；`Tip` 包裹的 `IconButton` 在键盘聚焦与超时揭示后仍保持 `a11y_name`（`"Search workspace"`）不被提示文案覆盖。

### 未解决差异与验证边界

- **Button 严格零误差模式（`--strict`）**：与 M0 相同，两套参考图在 `--strict` 下仍报告上述 `409` / `623` 个单色阶为主的边缘残差（主要来自抗锯齿覆盖、半透明暗色 Outline 内侧裁剪与 8 位取整）。未对新增的 `Label`、`Icon`、`Divider`、`IconButton` 建立独立浏览器逐像素 PNG 基准（当前通过几何尺寸、语义树与实测像素墨迹/连续性断言验证）。
- **跨平台与辅助技术边界**：原生窗口场景在本机 Apple Silicon macOS（Rust 1.101.0）执行；Ubuntu 仅在桌面 CI 验证无头编译与测试，Windows、Web、iOS、Android 及真实系统读屏器（VoiceOver / NVDA）语音播报尚未逐平台实机走查。
- **焦点过滤复杂度**：`navigation.rs` 在 Tab 按下时遍历已挂载控件树；后续大虚拟列表与模态弹窗（批次 D）接入时仍需复测开销与模态焦点环。

## 5. 保持的架构约束

1. 应用根保持 `pub use makepad_kit::makepad_widgets;`。注册顺序固定为 `makepad_widgets::script_mod(vm)` → `makepad_kit::script_mod(vm)` → 应用自身脚本；每轮样式重载都重新注册，默认主题只在首次启动设置，切换主题使用 `set_base_theme` 加 `cx.request_style_reload()`。
2. 用 `mod.kit` 和 `Kit*` 隔离公开脚本命名；内置图标统一挂在 `mod.kit.icons.*`。`KitButton` 与 `KitIconButton` 保持上游 `ButtonRef`、`ButtonAction`、命中、焦点与键盘激活协议，不平行派发重复点击动作。
3. 视觉组件只读取 `mod.kit.palette` 语义色，纯度量与枚举放在 `makepad-kit-model`。新增字体、图标等第三方资源必须附带明确来源与兼容许可证（当前 Geist 为 SIL OFL 1.1，Lucide 图标为 ISC）。
4. 依赖方向保持 `Gallery → Kit → model / makepad-widgets`，`model` 严禁引入 GUI、I/O 或计时器。主库与 `tests/fixtures/kit-only` 各自维护锁文件，修改公开接口时必须同时验证独立消费者。
5. 上游固定在 Makepad `15cf31c3a0f67f762acf7c382b8322554b6415d3`，不要混用旧版 crates.io API。窗口级浮层当前通过上游 `OverlayLayers{}` 挂载 `TipLayer`，完整每窗 `KitHost` 留待批次 D 统一收敛。

## 6. 到 v0.1 的分批进度

| 批次 | 状态 | 内容 | 合并前验证要点 |
|---|---|---|---|
| A | **已完成** | `K-001 Label`、`K-002 Icon`、`K-003 Divider`、`K-005 IconButton`（保留 `K-004 Button`） | Gallery 分组与 38 个稳定 Story ID、Lucide ISC 许可、中英文与空值基线及长文案省略、`125%` 横竖分隔线连续性、装饰图标隐藏、缺失占位与 `IconButton` 名称不随提示覆盖 |
| B | 下一批 | `K-006 TextInput`、`K-009 Field` | 中文输入法候选回车不提交，光标选区和撤销保持，错误文案换行，标签和输入框建立 `label_for` 语义关系 |
| C | 待开始 | `K-007 CheckBox`、`K-008 Switch` | 混合态、禁用、Space 切换、受控值拒绝后的回退 |
| D | 待开始 | `K-010 Select`、`K-011 Tooltip`、`K-012 Dialog` 和每窗 `KitHost` | 同一窗口只挂一套菜单和提示层；菜单内按 Esc 回到 Dialog，再按 Esc 回到触发者，无点击穿透 |
| E | 待开始 | 设置样例与兼容表 | 12 个控件均有默认和边界案例，取消不改业务值，三桌面验证证据分开记录 |
