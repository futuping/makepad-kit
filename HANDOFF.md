# Makepad Kit · v0.1 收官与 v0.2 开发交接

**接手入口**　[公开仓库](https://github.com/futuping/makepad-kit) · [线上 Web Gallery](https://futuping.github.io/makepad-kit/) · [线上 Settings 演示](https://futuping.github.io/makepad-kit/settings.html) · [平台与上游兼容表](docs/compatibility.md) · [组件清单](docs/components.csv) · [设置样例](tests/fixtures/kit-only/examples/settings.rs) · [视觉基准说明](tests/visual/README.md) · [字体说明](crates/kit/resources/fonts/README.md) · [图标说明](crates/kit/resources/icons/README.md)

## 给下一轮开发的任务（v0.2 起步：表单进阶与反馈组件）

> 在 `~/makepad-kit` 的现有工作区基于已收官的 **v0.1**（`K-001`..`K-012`、每窗 `KitHost`、端到端 `settings` 样例与 `docs/compatibility.md` 兼容矩阵）启动 **v0.2** 开发。先阅读 `HANDOFF.md`、`README.md`、`docs/compatibility.md`、`tests/visual/README.md` 和 `docs/components.csv`，检查当前 Git 分支与工作树改动，运行 `nix flake check --no-update-lock-file`、`cargo test --workspace --locked` 和 `direnv exec . scripts/check-ui`，确认 v0.1 全部 18 项工作区单元测试、两套 M0 Button 视觉基准（`99.693%` / `99.738%`）及全部 `2×`、`1.25×` 原生场景（含 `settings.py`）通过。不要替换原始浏览器参考图或放宽比较规则。随后按 `docs/components.csv` 规划分批推进 v0.2（`K-013 TextArea`、`K-014 PasswordInput`、`K-015 NumberInput`、`K-016 RadioGroup`、`K-017 Slider`、`K-018 SearchInput`、`K-019 ComboBox`、`K-020 Form`、`K-021 Popover`、`K-022 ContextMenu`、`K-023 Toast`、`K-024 Alert`、`K-025 Badge`、`K-026 Progress`），注意按 `docs/components.csv` 中的特性列（`forms`、`overlays`、`feedback`）评估模块组织而暂不做激进多 crate 拆包，继续保持无回声受控契约、跨样式重载运行时状态保留与诚实的跨平台证据记录。

本机仓库位于 `~/makepad-kit`，远端是 `futuping/makepad-kit` 的 `main`。不要用 `git reset` 覆盖用户未提交改动。

## 1. 五分钟定位

| 位置 | 接手时看什么 |
|---|---|
| [Cargo.toml](Cargo.toml) | Workspace 统一指定 Makepad Git URL 与精确 rev `15cf31c`，关闭上游默认特性 |
| [docs/compatibility.md](docs/compatibility.md) | v0.1 上游/工具链锁定、三大桌面与其他平台实测/待验证分列矩阵、12 组件默认与边界案例总表 |
| [crates/model/src/lib.rs](crates/model/src/lib.rs) | 纯 Rust 组件变体、尺寸、选项模型与像素度量（`Label*`、`IconSize`、`DividerOrientation`、`Button*`、`IconButton*`、`TextInput*`、`FieldMetrics`、`CheckBox*`、`Switch*`、`Select*`、`Tooltip*`、`DialogMetrics`），`#![forbid(unsafe_code)]` 且零 GUI 依赖 |
| [crates/kit/src/lib.rs](crates/kit/src/lib.rs) | 唯一常规入口、`prelude`、`kit_app_main!` 字体资产清单宏、脚本注册顺序及 13 项无头 `Cx` 单元测试（覆盖 `K-001`..`K-012`、`KitHost` 单宿主去重、超长下拉裁剪滚动、存量禁用项无回声回退、长提示折行与点击防粘滞、多模态叠加逐层 `Esc` 退栈、模态内鼠标点选下拉及跨 `Apply::Rebake` 样式重载状态保留） |
| [crates/kit/src/theme.rs](crates/kit/src/theme.rs) | Light / Dark 中性语义色（含 `separator`、`input_*`、`selection*`、`invalid_stroke`、`destructive_ring`、`switch_*`、`popover*`、`tooltip_*`、`scrim`）与 Geist 字重 |
| [crates/kit/src/components/label.rs](crates/kit/src/components/label.rs) | `K-001`：基于上游 `Label`，关闭 `ink_centered` 与抖动，保证中英文、省略长文案与空值共用同一排版基线 |
| [crates/kit/src/components/icon.rs](crates/kit/src/components/icon.rs) | `K-002`：`KitIcon` 与 `mod.kit.icons.*`（10 个 Lucide 图标），默认装饰态写入 `States::HIDDEN`，支持运行时 `set_a11y_name`，缺失或空 SVG 绘制圆角斜线占位框 |
| [crates/kit/src/components/divider.rs](crates/kit/src/components/divider.rs) | `K-003`：基于上游 `Divider`，顶点着色器将横竖主副轴吸附至整数设备像素（`>= 1px`），支持带文字分隔且在 `125%` 缩放不断裂 |
| [crates/kit/src/components/button.rs](crates/kit/src/components/button.rs) | `K-004`：基于 `ButtonFlat` 的六种变体与四种尺寸、Display P3 混色、圆角覆盖、图标色同步与 3px 焦点环 |
| [crates/kit/src/components/icon_button.rs](crates/kit/src/components/icon_button.rs) | `K-005`：派生自 `KitButton` 的五种表面与四种方框尺寸，继承 `ButtonRef`/`ButtonAction`、禁用焦点过滤与 `a11y_name` |
| [crates/kit/src/components/text_input.rs](crates/kit/src/components/text_input.rs) | `K-006`：封装上游 `TextInput` 的三种高度（`28/32/36`），拦截 IME 预编辑态回车误提交，以最小字符区间差量回写保护选区与撤销栈，跟踪异步字体加载代次刷新 `laidout_text` 缓存（修复 Web 端首帧初始文本空白），并在样式重载后保留 `enabled`/`invalid`/`required`/`is_read_only` |
| [crates/kit/src/components/check_box.rs](crates/kit/src/components/check_box.rs) | `K-007`：三态复选框（`Unchecked`、`Checked`、`Mixed`），暴露 `Role::CheckBox` 与 `Toggle::{Off, On, Mixed}`，支持长文案容器内折行、`Space` 切换、无回声回退及 `controlled: true` 受控拦截 |
| [crates/kit/src/components/switch.rs](crates/kit/src/components/switch.rs) | `K-008`：胶囊开关（`32×18` 与 `24×14` `KitSwitchSm`），暴露 `Role::Switch` 与 `Toggle::{Off, On}`，点击、拖拽、`Space`、`Enter` 一致并支持受控拒绝回退与 `label_before` 右对齐 |
| [crates/kit/src/components/field.rs](crates/kit/src/components/field.rs) | `K-009`：组合 `KitLabel`、必填星号、`KitTextInput`、辅助描述与多行错误提示，自动绑定 `labelled_by`/`described_by`/`error_message`/`REQUIRED`/`INVALID` 并支持左键点击标签聚焦输入框 |
| [crates/kit/src/components/select.rs](crates/kit/src/components/select.rs) | `K-010`：单选下拉触发器（`32px` `KitSelect` 与 `28px` `KitSelectSm`），单行省略不侵入箭头区，按稳定 `SelectOption.id` 保存值（重排不串位），`set_selected_id` 拦截禁用项而 `restore_selected_id` 支持表单取消回退至存量禁用项，重复选同项零冗余 `Changed` |
| [crates/kit/src/components/tooltip.rs](crates/kit/src/components/tooltip.rs) | `K-011`：透明提示包装器 `KitTooltip`，不覆盖锚点 `a11y_name`（写入 `description`），悬停或键盘聚焦唤出、鼠标点击释放后不粘滞焦点提示，贴边自动翻转内推，锚点隐藏或卸载当帧消失 |
| [crates/kit/src/components/dialog.rs](crates/kit/src/components/dialog.rs) | `K-012`：模态对话框 `KitDialog`（`Role::Dialog` + `States::MODAL`），严格从已注册 `NavStop` 选取初始焦点（避免 `KitField`/`KitDivider` 容器死锁 Tab），让位 IME 预编辑与内嵌下拉首次 `Esc`，支持多模态逐层 `Esc` 退栈、矮视口内容区限高滚动及与声明顺序无关的触发焦点恢复 |
| [crates/kit/src/components/host.rs](crates/kit/src/components/host.rs) | 每窗统一浮层宿主 `KitHost`（零布局占位 `Walk::empty()`），按 `Option<DrawPassId>` 隔离多窗状态并去重单菜单层 + 单提示层，使用 `hits_with_sweep_area` 兼容模态遮罩之上的鼠标/触控点选，支持超长下拉裁剪滚动与 `DrawText::layout` 多行折行提示 |
| [crates/kit/src/navigation.rs](crates/kit/src/navigation.rs) | 跨主题重载保留 `KitButton` 原型链识别，统一屏蔽禁用态 `KitButton`、`KitIconButton`、`KitTextInput`、`KitField`、`KitCheckBox`、`KitSwitch` 与 `KitSelect` 的 Tab 停靠并在动态禁用时释放焦点 |
| [apps/gallery/src/main.rs](apps/gallery/src/main.rs) · [story.rs](apps/gallery/src/story.rs) | 原生视觉基准画廊：四大分组、68 个稳定 Story ID（单元测试强制核对全部 12 个组件兼具 `<component>/default` 与边界案例）、常驻底栏 Inspector 与 M0 Button 冻结采样坐标 |
| [apps/gallery/src/web_shell](apps/gallery/src/web_shell/mod.rs) · [bin/makepad-kit-web.rs](apps/gallery/src/bin/makepad-kit-web.rs) | 完整复刻 `ui.shadcn.com` 三栏文档与组件门户的 Web/桌面双用壳层：顶栏导航、`⌘K` 搜索模态框、半圆对比度主题切换、左侧分组导航（Getting Started + 12 个独立组件文档页）、圆角预览+带行号可复制代码双层卡片、内嵌 `Workspace Settings` Blocks 页与右侧 `On This Page` 目录 |
| [tests/fixtures/kit-only](tests/fixtures/kit-only) | 独立 Cargo workspace：含 `main.rs`、`examples/navigation.rs`、`examples/captions.rs`、`examples/foundation.rs`、`examples/forms.rs`、`examples/overlays.rs` 与 v0.1 收官 `examples/settings.rs` |
| [tests/scenarios](tests/scenarios) | 隐藏原生窗口自动化：`button.py`（Gallery 68 案例目录与 49 节点焦点环）、`foundation.py`、`forms.py`、`overlays.py` 与 `settings.py`（均覆盖亮/暗主题与 `2×`、`1.25×` 缩放） |
| [scripts/build-web](scripts/build-web) · [.github/workflows/pages.yml](.github/workflows/pages.yml) | 单线程 WebAssembly / WebGL2 静态构建与 GitHub Pages 自动部署流水线（同时打包 `index.html` 组件画廊与 `settings.html` 工作区设置样例，无需 `COOP`/`COEP` 响应头） |
| [tests/visual](tests/visual/README.md) | 冻结的 `shadcn/ui Base` 浏览器参考图、采样坐标、比较器与离线锁定测试 |

## 2. v0.1 十二组件设计规格（shadcn/ui Base 对齐）

所有组件均对齐 `shadcn/ui Base` 计算样式，单位为逻辑像素（Makepad 字号换算 `1 CSS px = 0.75 pt`）：

| 组件 | 公开模板 (`mod.kit.*`) | 尺寸与字重 | 颜色映射 (`mod.kit.palette`) | 关键语义与边界契约 |
|---|---|---|---|---|
| **K-001 Label** | `KitLabel`、`KitLabelMuted`、`KitLabelCaption`、`KitLabelTitle` | `14px` Medium (500) / `14px` Regular (400) / `12px` Regular (400) / `16px` SemiBold (600)；`padding: 0`，`line_spacing: 1.0` | `foreground`（亮 `#000000` / 暗 `#fafafa`）、`muted`（亮 `#737373` / 暗 `#a1a1a1`） | `ink_centered: false` 使英文、中文回退、单行 `TextOverflow.Ellipsis` 长标题与空串 `""` 严格同基线；省略后语义树仍保留完整原文 |
| **K-002 Icon** | `KitIconXs` (`12`)、`KitIconSm` (`14`)、`KitIcon` (`16`)、`KitIconLg` (`20`)、`KitIconMuted` | 24×24 Lucide 描边图标（`stroke-width="2"`），共 10 个内置图标 | 默认 `foreground`，弱化 `muted`，占位描边 `muted` (`70%` 透明) | 无名时默认 `States::HIDDEN`；具名时暴露 `Role::Image`（支持 `set_a11y_name`）；缺失或空 SVG 保持 `size × size` 布局并绘制圆角斜线占位框 |
| **K-003 Divider** | `KitDivider`、`KitDividerVertical` | `1px` 细线（横向 `width: Fill`，纵向 `height: Fill`），可选 `12px` 行内文字（`spacing: 8`） | `separator`（亮 `#e5e5e5` / 暗 `rgba(255,255,255,0.10)`），文字 `muted` | 暴露 `Role::Separator`；顶点着色器按 `max(1, round(thickness * dpi)) / dpi` 对齐设备像素网格，横竖与带文字双段在 `1×`、`1.25×`、`2×` 均不断裂 |
| **K-004 Button** | `KitButton`、`Secondary`、`Outline`、`Ghost`、`Destructive`、`Link` 及 `Xs`/`Sm`/`Lg` | 高度 `24/28/32/36`，圆角 `8/8/10/10`，Geist Medium `12/12.8/14/14px` | 对齐 M0 冻结基准与 P3 危险色混色、3px `halo`；禁用 `0.5`（含前后缀图标） | 鼠标、`Space`、`Enter` 每次只触发一次，禁用零触发且被 Tab 过滤跳过 |
| **K-005 IconButton** | `KitIconButton`、`Secondary`、`Outline`、`Ghost`、`Destructive` 及 `Xs`/`Sm`/`Lg` | 方框 `24/28/32/36`，外圆角 `8/8/10/10`，内图标 `12/16/16/16` | 与 `KitButton` 五套表面、悬停及 3px 焦点光晕一致；禁用 `0.5` | 派生自 `KitButton`，复用 `ButtonRef`/`ButtonAction`；外包 `KitTooltip` 时提示文案绝不覆盖 `a11y_name` |
| **K-006 TextInput** | `KitTextInputSm` (`28`)、`KitTextInput` (`32`)、`KitTextInputLg` (`36`) | 高度 `28/32/36`，圆角 `8/10/10`，`padding_x: 10`，Geist Regular `12.8/14/14px` | 底 `input_bg`，描边 `input_stroke`→聚焦 `ring` + 3px `halo`；错误 `invalid_stroke` + 3px `destructive_ring` | 单一 `Role::TextField`；IME 预编辑期间拦截回车落词不误提交；最小字符差量无回声回写保留选区与撤销栈；禁用/只读拦截程序化 `undo`/`redo` |
| **K-007 CheckBox** | `KitCheckBox` | 方框 `16×16`（指示区 `14×14`），圆角 `4`，`1px` 描边，标签间距 `8`，Geist Medium `14px` | 未勾 `input_bg` + `input_stroke`；已勾/混合 `primary` + `primary_ink`；聚焦 3px `halo` | `Role::CheckBox` + `Toggle::{Off, On, Mixed}`；长文案在受限宽容器内自动折行；`Space` 与点击一致；支持无回声回退与 `controlled: true` |
| **K-008 Switch** | `KitSwitch` (`32×18`)、`KitSwitchSm` (`24×14`) | 胶囊 `32×18`（滑块 `16`）与 `24×14`（滑块 `12`），内边距 `1`，标签间距 `8` | 未开 `switch_off` + `switch_thumb_off`；已开 `primary` + `switch_thumb_on`；聚焦 3px `halo` | 独立 `Role::Switch` + `Toggle::{Off, On}`；点击、拖拽、`Space`、`Enter` 一致；受控拒绝零回声；`label_before: true` 右对齐胶囊不溢出 |
| **K-009 Field** | `KitField` | 纵向 `Flow::Down`（`spacing: 6`）；标签 `14px` Medium；输入区 `32px`；描述与错误 `14px` Regular | 标签 `foreground`，必填 `*` 与错误 `destructive_ink`，辅助描述 `muted` | 容器 `is_interactive() -> false`；自动绑定 `labelled_by`/`described_by`/`error_message`/`REQUIRED`/`INVALID`；左键点击标签聚焦输入框；长错误换行不挤压输入框 |
| **K-010 Select** | `KitSelect` (`32`)、`KitSelectSm` (`28`) | 触发器高度 `32/28`、圆角 `10/8`、内边距左 `10` 右 `8`、尾部 `16px` 下箭头；弹层圆角 `10`、内边距 `4`、选项高 `28` | 触发器同 `TextInput`；弹层 `popover` + `1px` `popover_stroke` + 阴影；高亮行 `popover_hover` + 勾号；禁用项 `0.5` | `Role::ComboBox` + `KitHost` `ListBox`/`Option`；按稳定 `SelectOption.id` 追踪选项；超视口菜单裁剪并支持滚轮与方向键/`Home`/`End` 自动滚入可视区；`restore_selected_id` 支持回退存量禁用业务值 |
| **K-011 Tooltip** | `KitTooltip`（`KitTooltipSide.{Top, Bottom, Left, Right}`） | 自适应多行气泡，内边距 `12×6`，圆角 `8`，锚点间距 `6`，视口边距 `4`，最大折行宽 `260`，Geist Regular `12px` | `tooltip_bg`（亮 `#000000` / 暗 `#fafafa`）+ `tooltip_ink`（亮 `#ffffff` / 暗 `#0a0a0a`） | 仅写入 `description` 不改锚点 `a11y_name`；`DrawText::layout` 精确多行折行；鼠标点击释放不粘滞焦点气泡；顶/底/左/右自动翻转内推；锚点隐藏或销毁当帧清除 |
| **K-012 Dialog** | `KitDialog` + 每窗 `KitHost` | 居中卡片默认宽 `420`（窄窗夹紧至 `pass_w - 32`，矮窗 `body` 自动限高滚动），圆角 `14`，内边距 `20`，右上 `28×28`（圆角 `8`）关闭按钮 | 遮罩 `scrim`，卡片 `popover` + `1px` `popover_stroke` + 模态阴影；危险确认复用 `KitButtonDestructive` | 零布局占位；仅聚焦真实注册 `NavStop`；`KitDialogRef::open` 在可变借用前捕获触发控件弱引用（无视 DSL 声明顺序与焦点重绘偏移）；让位 IME 预编辑与内嵌 `KitSelect` 首次 `Esc`；多模态逐层退栈；零点击穿透 |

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
direnv exec . scripts/build-web
```

手动体验原生窗口与独立消费者样例（含端到端工作区设置样例）：

```sh
direnv exec . cargo run --locked -p makepad-kit-gallery
direnv exec . cargo run --manifest-path tests/fixtures/kit-only/Cargo.toml --example settings --locked
direnv exec . cargo run --manifest-path tests/fixtures/kit-only/Cargo.toml --example foundation --locked
direnv exec . cargo run --manifest-path tests/fixtures/kit-only/Cargo.toml --example forms --locked
direnv exec . cargo run --manifest-path tests/fixtures/kit-only/Cargo.toml --example overlays --locked
direnv exec . cargo run --manifest-path tests/fixtures/kit-only/Cargo.toml --example navigation --locked
```

## 4. v0.1 收官技术验证结果与边界 · 2026-12-28

### 测试与视觉对比结果（Apple Silicon macOS 实测）

- **静态与单元测试**：`nix flake check --no-update-lock-file`、`cargo fmt`、`cargo clippy -- -D warnings`、**18 项工作区 Rust 测试**（`makepad-kit-model` 3 项、`makepad-kit-gallery` 2 项、`makepad-kit` 13 项无头 `Cx` 测试）、3 项离线视觉评分器锁定测试及 `kit-only` 全目标编译均通过。
- **既有 M0 Button 视觉基准（零退化，原始参考图与 `compare.py` 未做任何修改）**：
  - Gallery 原始 14 个采样框（`2×`）：**`132,967 / 133,376` 严格一致（`99.693%`）**，不一致像素 `409`（文字带 `150`、圆角 `259`、其他边 `0`，其中 `395` 个仅差 1 色阶），`MAE = 0.00247 / 255`，最大单通道差 `4`。
  - 独立消费者 22 个新文案框（`2×`）：**`237,281 / 237,904` 严格一致（`99.738%`）**，不一致像素 `623`（文字带 `221`、圆角 `402`、其他边 `0`，其中 `611` 个仅差 1 色阶），`MAE = 0.00219 / 255`，最大单通道差 `4`。
- **端到端设置样例与全套多倍率原生场景（`scripts/check-ui`）**：
  - `settings.py`（`860×700@2` 与 `860×700@1.25`，亮/暗双主题）：在一个真实“工作区设置”独立窗口内组合全部 12 个 v0.1 常驻组件与单一 `KitHost{}`。实测验证：正反向 15 节点页面 Tab 环跳过禁用按钮；只读 `KitTextInputSm` 免疫编辑；未勾选 SSO 前受控 `KitSwitch` 拒绝开启硬件 2FA；不合法句柄产生 `States::INVALID` 错误、在亮/暗主题重载后完整保留错误态与草稿文本并阻断保存；修改全部字段（含将 `KitSelect` 从存量禁用项 `eu-legacy` 改选至其他区域）后，在“放弃更改”模态框按 `Esc` 或点 `Keep editing` 均保留草稿且不改已提交值，点 `Discard changes` 将全部 10 个控件（含存量禁用项 `eu-legacy`）以 **`Echoes: 0`** 精确回退至已提交快照；在“确认保存”模态框内验证 4 节点模态 Tab 陷阱、鼠标点选模态内 `KitSelect` 选项、展开下拉后双层 `Esc` 退栈、`Keep editing`、右上角 `×` 与背景遮罩点击等**全部取消路径均使 `Committed#1` 业务快照 100% 零改动**，仅在点击 `Apply changes` 确认后推进至 `Committed#2`。
  - `button.py`（含 `gallery-full`、`navigation`、`captions`）、`foundation.py`（`2×`/`1.25×`）、`forms.py`（`2×`/`1.25×`）与 `overlays.py`（`2×`/`1.25×`）全部回归通过；`docs/gallery-light.png` 与 `docs/gallery-dark.png` 展示快照已从最新 `1120×800@2`（`2240×1600`）实测帧刷新并完成目检。

### 未验证与已知边界

详见 [docs/compatibility.md](docs/compatibility.md)：
1. **跨平台实机验证分列**：本机已完成 `aarch64-darwin`（macOS Metal）原生自动化与 `wasm32-unknown-unknown`（Chromium WebGL2 本机及 GitHub Pages 线上站点）构建、交互及截图目检；`x86_64-linux`（X11/Wayland）、`x86_64-pc-windows-msvc`（Win32/D3D11）、`x86_64-darwin`、Safari/Firefox 及移动平台保持**待验证**状态。
2. **系统输入法候选窗与辅助技术硬件走查**：操作系统级中文拼音候选浮窗实机输入及 VoiceOver / NVDA 读屏实机播报保持**待验证**（人工走查项）。
3. **Button `--strict` 零容差与超大规模列表**：Button `--strict` 仍报告 M0 既有单色阶边缘残差；下拉菜单当前采用内存夹紧裁剪滚动，百/万项虚拟列表留待 v0.2/v0.3。

## 5. 保持的架构约束

1. 应用根保持 `pub use makepad_kit::makepad_widgets;`。注册顺序固定为 `makepad_widgets::script_mod(vm)` → `makepad_kit::script_mod(vm)` → 应用自身脚本；每轮样式重载都重新注册，默认主题只在首次启动设置，切换主题使用 `set_base_theme` 加 `cx.request_style_reload()`，所有组件必须在 `apply.is_reload()` 时保留运行时状态。
2. 用 `mod.kit` 和 `Kit*` 隔离公开脚本命名；内置图标统一挂在 `mod.kit.icons.*`。每个 `Window` 的 `body` 末尾统一挂载一个 `KitHost{}`，由其集中承载该窗口唯一的下拉菜单层与工具提示层。
3. `KitButton` 与 `KitIconButton` 保持上游 `ButtonRef`/`ButtonAction` 协议；其余输入、开关、下拉与模态组件分别通过各自 `*Ref` 读取用户动作，程序化设值、选项重排与受控回退绝不派发回声动作。
4. 视觉组件只读取 `mod.kit.palette` 语义色，纯度量、选项规则与状态枚举放在 `makepad-kit-model`（`#![forbid(unsafe_code)]`，无 GUI/I/O/计时器依赖）。新增第三方资源必须附带明确来源与兼容许可证。
5. 上游固定在 Makepad `15cf31c3a0f67f762acf7c382b8322554b6415d3`，主库与 `tests/fixtures/kit-only` 各自维护锁文件，修改公开接口时必须同时验证独立消费者。

## 6. v0.1 分批完成记录与后续里程碑

| 批次 / 版本 | 状态 | 内容 | 验收要点 |
|---|---|---|---|
| v0.1 批次 A | **已完成** | `K-001 Label`、`K-002 Icon`、`K-003 Divider`、`K-005 IconButton`（保留 `K-004 Button`） | Gallery 分组与稳定 Story ID、Lucide ISC 许可、中英文与空值基线及长文案省略、`125%` 横竖分隔线连续性、装饰图标隐藏、缺失占位与 `IconButton` 名称不随提示覆盖 |
| v0.1 批次 B | **已完成** | `K-006 TextInput`、`K-009 Field` | 中文输入法候选回车不提交，外部回写保持光标选区与多步撤销且无回声动作，长错误文案向下换行不挤压 `32px` 输入框，标签与输入框建立 `labelled_by`/`described_by`/`error_message` 语义关系并支持点击标签聚焦 |
| v0.1 批次 C | **已完成** | `K-007 CheckBox`、`K-008 Switch` | 未勾/已勾/混合三态与独立 `Role::Switch` 语义、禁用态与正反向 Tab 跳过、`Space` 与点击/回车激活一致性、受控值拒绝与程序化回退无闪烁无回声 |
| v0.1 批次 D | **已完成** | `K-010 Select`、`K-011 Tooltip`、`K-012 Dialog` 和每窗 `KitHost` | 同一窗口只挂一套菜单和提示层；`Select` 重排保稳定 ID 且禁用项不可提交；`Tooltip` 贴边翻转、悬停或聚焦可看、锚点隐藏消失；`Dialog` 内 Tab 不外逸，菜单内按 `Esc` 先回 `Dialog` 内 `Select`、再按 `Esc` 关闭 `Dialog` 回到触发者，关闭无点击穿透 |
| v0.1 批次 E | **已完成** | 端到端设置样例、`docs/compatibility.md` 兼容表、全组件边界加固与展示快照刷新 | 12 个控件均有默认与边界案例，全部取消/校验失败路径绝不修改已提交业务值且零回声，跨主题重载保留运行时状态，三桌面验证证据分开如实记录 |
| v0.2 | 下一里程碑 | `K-013`..`K-026`（`TextArea`、`PasswordInput`、`NumberInput`、`RadioGroup`、`Slider`、`SearchInput`、`ComboBox`、`Form`、`Popover`、`ContextMenu`、`Toast`、`Alert`、`Badge`、`Progress`） | 按 `docs/components.csv` 分批推进 |
