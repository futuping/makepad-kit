# Makepad Kit · v0.1 批次 D 开发交接

**接手入口**　[公开仓库](https://github.com/futuping/makepad-kit) · [组件清单](docs/components.csv) · [视觉基准说明](tests/visual/README.md) · [字体说明](crates/kit/resources/fonts/README.md) · [图标说明](crates/kit/resources/icons/README.md)

## 给下一轮开发的任务（v0.1 批次 E：设置样例与兼容表）

> 在 `~/makepad-kit` 的现有工作区继续推进 v0.1 批次 E（v0.1 收官）。先阅读 `HANDOFF.md`、`README.md`、`tests/visual/README.md` 和 `docs/components.csv`，检查当前 Git 分支与工作树改动，运行 `nix flake check --no-update-lock-file`、工作区测试和 `direnv exec . scripts/check-ui`，确认 M0 + 批次 A + 批次 B + 批次 C + 批次 D（`K-001`..`K-012` 与 `KitHost`）的全部测试、两套 Button 视觉基准（`99.693%` / `99.738%`）及 `2×`、`1.25×` 场景通过。不要替换原始浏览器参考图或放宽比较规则。下一批完成 v0.1 批次 E 的**端到端设置样例（Settings Example）与平台/上游兼容表**：使用已交付的 12 个常驻组件（`Label`、`Icon`、`Divider`、`Button`、`IconButton`、`TextInput`、`CheckBox`、`Switch`、`Field`、`Select`、`Tooltip`、`Dialog` 及每窗 `KitHost`）构建完整的可编辑设置流（含脏状态检测、表单校验、受控开关/复选框回退、下拉选择、确认/放弃更改模态框，验证**取消操作绝不修改已提交业务值**）；核对 12 个控件均具备默认与边界案例及自动化回归覆盖；整理 v0.1 兼容矩阵（将本机实测证据与 Windows、Linux 桌面会话及其他目标平台的待实机验证项如实分开记录，绝不混报为已通过）；刷新 `docs/gallery-light.png` 与 `docs/gallery-dark.png` 展示快照（不触碰 `tests/visual/*.png` 冻结基准），完成后报告修改范围、测试结果、截图检查与剩余边界并更新本交接文档。暂缓节点图、数据库和大规模拆包。

本机仓库位于 `~/makepad-kit`，远端是 `futuping/makepad-kit` 的 `main`。不要用 `git reset` 覆盖用户未提交改动。

## 1. 五分钟定位

| 位置 | 接手时看什么 |
|---|---|
| [Cargo.toml](Cargo.toml) | Workspace 统一指定 Makepad Git URL 与精确 rev `15cf31c`，关闭上游默认特性 |
| [crates/model/src/lib.rs](crates/model/src/lib.rs) | 纯 Rust 组件变体、尺寸、选项模型与像素度量（`Label*`、`IconSize`、`DividerOrientation`、`Button*`、`IconButton*`、`TextInput*`、`FieldMetrics`、`CheckBox*`、`Switch*`、`Select*`、`Tooltip*`、`DialogMetrics`），无 GUI 依赖 |
| [crates/kit/src/lib.rs](crates/kit/src/lib.rs) | 唯一常规入口、`prelude`、脚本注册顺序及 9 项无头 `Cx` 单元测试（覆盖 `K-001`..`K-012` 与 `KitHost` 每窗去重、选项重排、贴边翻转、锚点隐藏、模态焦点陷阱、双层 `Esc` 退栈及防点击穿透） |
| [crates/kit/src/theme.rs](crates/kit/src/theme.rs) | Light / Dark 中性语义色（含 `separator`、`input_*`、`selection*`、`invalid_stroke`、`destructive_ring`、`switch_*`、`popover*`、`tooltip_*`、`scrim`）与 Geist 字重 |
| [crates/kit/src/components/label.rs](crates/kit/src/components/label.rs) | `K-001`：基于上游 `Label`，关闭 `ink_centered` 与抖动，保证中英文、省略长文案与空值共用同一排版基线 |
| [crates/kit/src/components/icon.rs](crates/kit/src/components/icon.rs) | `K-002`：`KitIcon` 与 `mod.kit.icons.*`（10 个 Lucide 图标），默认装饰态写入 `States::HIDDEN`，缺失或空 SVG 绘制圆角斜线占位框 |
| [crates/kit/src/components/divider.rs](crates/kit/src/components/divider.rs) | `K-003`：基于上游 `Divider`，顶点着色器将横竖主副轴吸附至整数设备像素（`>= 1px`），支持带文字分隔且在 `125%` 缩放不断裂 |
| [crates/kit/src/components/button.rs](crates/kit/src/components/button.rs) | `K-004`：基于 `ButtonFlat` 的六种变体与四种尺寸、Display P3 混色、圆角覆盖与 3px 焦点环 |
| [crates/kit/src/components/icon_button.rs](crates/kit/src/components/icon_button.rs) | `K-005`：派生自 `KitButton` 的五种表面与四种方框尺寸，继承 `ButtonRef`/`ButtonAction`、禁用焦点过滤与 `a11y_name` |
| [crates/kit/src/components/text_input.rs](crates/kit/src/components/text_input.rs) | `K-006`：封装上游 `TextInput` 的三种高度（`28/32/36`），拦截 IME 预编辑态回车误提交，并以最小字符区间差量回写保护选区与撤销栈 |
| [crates/kit/src/components/check_box.rs](crates/kit/src/components/check_box.rs) | `K-007`：三态复选框（`Unchecked`、`Checked`、`Mixed`），暴露 `Role::CheckBox` 与 `Toggle::{Off, On, Mixed}`，支持 `Space` 切换、无回声回退及 `controlled: true` 受控拦截 |
| [crates/kit/src/components/switch.rs](crates/kit/src/components/switch.rs) | `K-008`：胶囊开关（`32×18` 与 `24×14` `KitSwitchSm`），暴露 `Role::Switch` 与 `Toggle::{Off, On}`，点击、拖拽、`Space`、`Enter` 一致并支持受控拒绝回退与 `label_before` 右对齐 |
| [crates/kit/src/components/field.rs](crates/kit/src/components/field.rs) | `K-009`：组合 `KitLabel`、必填星号、`KitTextInput`、辅助描述与多行错误提示，自动绑定 `labelled_by`/`described_by`/`error_message`/`REQUIRED`/`INVALID` 并支持点击标签聚焦输入框 |
| [crates/kit/src/components/select.rs](crates/kit/src/components/select.rs) | `K-010`：单选下拉触发器（`32px` `KitSelect` 与 `28px` `KitSelectSm`），暴露 `Role::ComboBox`，以稳定选项 `id` 保存与提交值（重排不串位），拦截禁用项提交，`Esc` 取消并归还焦点 |
| [crates/kit/src/components/tooltip.rs](crates/kit/src/components/tooltip.rs) | `K-011`：透明提示包装器 `KitTooltip`，不覆盖锚点 `a11y_name`（写入 `description`），悬停或键盘聚焦均可唤出，贴近视口边缘自动翻转并内推，锚点隐藏或卸载时立即消失 |
| [crates/kit/src/components/dialog.rs](crates/kit/src/components/dialog.rs) | `K-012`：模态对话框 `KitDialog`（`Role::Dialog` + `States::MODAL`），通过 `CxDraw::set_nav_trap` 锁定模态内 Tab 循环，让位内嵌菜单首次 `Esc`，关闭后精确恢复触发控件焦点且无点击穿透 |
| [crates/kit/src/components/host.rs](crates/kit/src/components/host.rs) | 每窗统一浮层宿主 `KitHost`（零布局占位 `Walk::empty()`），按 `DrawPassId` 去重确保同一窗口只挂一套菜单层与提示层，使用 `begin_overlay_last` 置于 `KitDialog` 之上并通过 `semantics_parts` 暴露 `ListBox`/`Option`/`Tooltip` |
| [crates/kit/src/navigation.rs](crates/kit/src/navigation.rs) | 统一识别禁用态 `KitButton`、`KitIconButton`、`KitTextInput`、`KitCheckBox`、`KitSwitch` 与 `KitSelect`，在页面及模态陷阱内的 Tab / Shift+Tab 中屏蔽禁用停靠点并在动态禁用时释放焦点 |
| [apps/gallery/src/main.rs](apps/gallery/src/main.rs) · [story.rs](apps/gallery/src/story.rs) | `Foundation & Actions`、`Layout & Containers`、`Inputs & Forms`、`Overlays & Menus` 四大分组、68 个稳定 Story ID、常驻底栏 Inspector 与每窗单一 `KitHost` |
| [tests/fixtures/kit-only](tests/fixtures/kit-only) | 独立 Cargo workspace：含 `main.rs`、`examples/navigation.rs`、`examples/captions.rs`、`examples/foundation.rs`、`examples/forms.rs` 与批次 D `examples/overlays.rs` |
| [tests/scenarios](tests/scenarios) | 隐藏原生窗口自动化：`button.py`（Gallery 68 案例目录与 49 节点焦点环）、`foundation.py`、`forms.py` 与 `overlays.py`（均覆盖亮/暗主题与 `2×`、`1.25×` 缩放） |
| [tests/visual](tests/visual/README.md) | 冻结的 `shadcn/ui Base` 浏览器参考图、采样坐标、比较器与离线锁定测试 |
| [docs/components.csv](docs/components.csv) | 10 类、56 个分期目标与 8 个候选；当前已完成 v0.1 全部 12 个组件（`K-001`..`K-012`）与每窗 `KitHost` |

## 2. 批次 A + B + C + D 视觉参照与设计记录（shadcn/ui Base）

所有组件均对齐 `shadcn/ui Base`（`button`、`label`、`separator`、`input`、`field`、`checkbox`、`switch`、`select`、`tooltip`、`dialog` 页面实测计算样式），单位为逻辑像素（Makepad 字号换算 `1 CSS px = 0.75 pt`）：

| 组件 | 公开模板 (`mod.kit.*`) | 尺寸与字重 | 颜色映射 (`mod.kit.palette`) | 关键语义与边界处理 |
|---|---|---|---|---|
| **K-001 Label** | `KitLabel`、`KitLabelMuted`、`KitLabelCaption`、`KitLabelTitle` | `14px` Medium (500) / `14px` Regular (400) / `12px` Regular (400) / `16px` SemiBold (600)；`padding: 0`，`line_spacing: 1.0` | `foreground`（亮 `#000000` / 暗 `#fafafa`）、`muted`（亮 `#737373` / 暗 `#a1a1a1`） | `ink_centered: false` 使英文、中文回退（`lxgw_wenkai_regular`）、单行 `TextOverflow.Ellipsis` 长标题与空串 `""` 严格落在同一基线；省略后仍暴露完整原文 |
| **K-002 Icon** | `KitIconXs` (`12`)、`KitIconSm` (`14`)、`KitIcon` (`16`)、`KitIconLg` (`20`)、`KitIconMuted` | 24×24 Lucide 描边图标（`stroke-width="2"`），共 10 个内置图标（含 `chevron_down`） | 默认 `foreground`，弱化 `muted`，占位描边 `muted` (`70%` 透明) | 无名时默认 `States::HIDDEN`（零额外读屏或键盘焦点）；具名时暴露 `Role::Image`；缺失或空 SVG 保持 `size × size` 布局并绘制圆角斜线占位框 |
| **K-003 Divider** | `KitDivider`、`KitDividerVertical` | `1px` 细线（横向 `width: Fill`，纵向 `height: Fill`），可选 `12px` 行内文字（`spacing: 8`） | `separator`（亮 `#e5e5e5` / 暗 `rgba(255,255,255,0.10)`），文字 `muted` | 暴露 `Role::Separator`；顶点着色器按 `max(1, round(thickness * dpi)) / dpi` 对齐设备像素网格，横竖与带文字双段在 `1×`、`1.25×`、`2×` 均不断裂 |
| **K-005 IconButton** | `KitIconButton`、`Secondary`、`Outline`、`Ghost`、`Destructive` 及 `Xs` (`24`)、`Sm` (`28`)、`Lg` (`36`) | 方框 `24/28/32/36`，外圆角 `8/8/10/10`，内图标 `12/16/16/16` | 与 `KitButton` 五套表面、悬停、P3 危险色及 3px 焦点光晕一致；禁用 `0.5` | 派生自 `KitButton`，自动复用 `ButtonRef`、`ButtonAction` 与禁用 Tab 过滤；外包 `KitTooltip` 时提示文案不会覆盖按钮 `a11y_name` |
| **K-006 TextInput** | `KitTextInputSm` (`28`)、`KitTextInput` (`32`)、`KitTextInputLg` (`36`) | 高度 `28/32/36`，圆角 `8/10/10`，`padding_x: 10`，Geist Regular `12.8/14/14px` | 底 `input_bg`，描边 `input_stroke`→聚焦 `ring` + 3px `halo`；错误 `invalid_stroke` + 3px `destructive_ring` | 输出单一 `Role::TextField` 节点；预编辑期间拦截回车原地落词不误提交；`set_text`/`sync_external_text` 以最小字符差量无回声回写并保留选区与撤销栈 |
| **K-007 CheckBox** | `KitCheckBox` | 方框 `16×16`（指示区 `14×14`），圆角 `4`，`1px` 描边，标签间距 `8`，Geist Medium `14px` | 未勾 `input_bg` + `input_stroke`；已勾/混合 `primary` + `primary_ink`；聚焦 3px `halo` | 暴露 `Role::CheckBox` 与 `Toggle::{Off, On, Mixed}`；整行点击与 `Space` 一致（`Mixed → Checked`）；支持无回声回退与 `controlled: true` |
| **K-008 Switch** | `KitSwitch` (`32×18`)、`KitSwitchSm` (`24×14`) | 胶囊 `32×18`（滑块 `16`）与 `24×14`（滑块 `12`），内边距 `1`，标签间距 `8` | 未开 `switch_off` + `switch_thumb_off`；已开 `primary` + `switch_thumb_on`；聚焦 3px `halo` | 暴露独立 `Role::Switch` 与 `Toggle::{Off, On}`；点击、拖拽、`Space`、`Enter` 一致，受控拒绝即时复位；`label_before: true` 右对齐胶囊 |
| **K-009 Field** | `KitField` | 纵向 `Flow::Down`（`spacing: 6`）；标签 `14px` Medium；输入区 `32px`；描述与错误 `14px` Regular | 标签 `foreground`，必填 `*` 与错误 `destructive_ink`，辅助描述 `muted` | 具名 `WidgetNode::children`；自动绑定 `labelled_by`/`described_by`/`error_message`/`REQUIRED`/`INVALID`；点击标签聚焦输入框；长错误换行不挤压输入框 |
| **K-010 Select** | `KitSelect` (`32`)、`KitSelectSm` (`28`) | 触发器高度 `32/28`、圆角 `10/8`、内边距左 `10` 右 `8`、尾部 `16px` 下箭头；弹层圆角 `10`、内边距 `4`、最小宽 `max(anchor, 144)`；选项高 `28`、圆角 `8`、Geist Regular `14px` | 触发器与 `TextInput` 一致（`input_bg`、`input_stroke`、聚焦 3px `halo`、错误 `invalid_stroke`）；弹层 `popover`（亮 `#ffffff` / 暗 `#171717`）+ `1px` `popover_stroke` + 柔和阴影；高亮行 `popover_hover`（亮 `#f5f5f5` / 暗 `#262626`）+ 右侧勾号；禁用项 `0.5` 衰减 | 触发器暴露 `Role::ComboBox`（`HAS_POPUP`、`EXPANDED`/`COLLAPSED`、`value` 为选中标签），展开时由 `KitHost` 暴露 `Role::ListBox` 与 `Role::Option`；按稳定 `SelectOption.id` 追踪选项，`set_options` 重排后保持原选中 ID 且无回声；禁用项点击、键盘跳过与 `set_selected_id` 均不可提交；`Esc` 关闭菜单不改值并将焦点归还触发器 |
| **K-011 Tooltip** | `KitTooltip`（`KitTooltipSide.{Top, Bottom, Left, Right}`） | 自适应气泡，内边距 `12×6`，圆角 `8`，锚点间距 `6`，视口安全边距 `4`，最大折行宽 `260`，Geist Regular `12px` | 反色高对比表面：`tooltip_bg`（亮 `#000000` / 暗 `#fafafa`）+ `tooltip_ink`（亮 `#ffffff` / 暗 `#0a0a0a`） | 透明转发子节点 `Walk` 与 `Area`，自身 `semantics` 仅写入 `description` 绝不篡改锚点 `a11y_name`；悬停或键盘聚焦均可唤出（被上层 `sweep_lock` 遮挡时不误触）；通过 `place_overlay` 在顶/底/左/右边缘自动翻转并内推；锚点失焦/移出、隐藏（`set_visible(false)`）或销毁卸载时当帧立即清除 |
| **K-012 Dialog** | `KitDialog` + 每窗 `KitHost` | 居中卡片默认宽 `420`（窄窗自动夹紧至 `pass_w - 32`），圆角 `14`，内边距 `20`，间距 `16`，右上 `28×28` 关闭图标按钮，标题 `16px` SemiBold，描述 `14px` Regular，底栏按钮间距 `8` | 遮罩 `scrim`（亮 `rgba(0,0,0,0.36)` / 暗 `rgba(0,0,0,0.58)`），卡片 `popover` + `1px` `popover_stroke` + 模态阴影；危险确认按钮复用 `KitButtonDestructive` | `Walk::empty()` 零布局占位；开启时在自身 `DrawList2d`（`OverlayTier::Popup`）启用 `CxDraw::set_nav_trap`，配合 `navigation.rs` 使正反向 Tab 严格限制在模态内可用控件；`KitHost` 使用 `begin_overlay_last` 绘制在 `KitDialog` 之上，在模态内展开 `KitSelect` 时首次 `Esc` 仅关闭下拉菜单并回到模态内 `KitSelect`，再次 `Esc` 才关闭 `KitDialog` 并通过 `refresh_area_after_redraws` 恢复触发按钮焦点；遮罩与关闭手势全程持有 `sweep_lock`，零点击穿透 |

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
direnv exec . cargo run --manifest-path tests/fixtures/kit-only/Cargo.toml --example forms --locked
direnv exec . cargo run --manifest-path tests/fixtures/kit-only/Cargo.toml --example overlays --locked
```

## 4. 当前验收结果与未解决差异 · 2026-12-28

### 测试与视觉对比结果

- **静态与单元测试**：`nix flake check`、`cargo fmt`、`cargo clippy -- -D warnings`、14 项工作区 Rust 测试（`makepad-kit-model` 3 项、`makepad-kit-gallery` 2 项、`makepad-kit` 9 项无头 `Cx` 测试：在批次 A–C 6 项基础上新增 `KitSelect` 重排保 ID / 禁用项拒提交 / `Esc` 取消归还焦点、`KitHost` 每窗单宿主去重与 `KitTooltip` 顶/底/右三边贴边翻转 + 悬停/键盘聚焦唤出 + 锚点隐藏当帧消失、`KitDialog` 模态 Tab 陷阱 + 内嵌 `KitSelect` 双层 `Esc` 退栈 + 遮罩关闭零点击穿透）、3 项离线视觉评分器锁定测试及 `kit-only` 全目标编译均通过。
- **既有 M0 Button 视觉基准（零退化）**：
  - Gallery 原始 14 个采样框（`2×`）：**`132,967 / 133,376` 严格一致（`99.693%`）**，不一致像素 `409`（文字带 `150`、圆角 `259`、其他边 `0`，其中 `395` 个仅差 1 色阶），`MAE = 0.00247 / 255`，最大单通道差 `4`。
  - 独立消费者 22 个新文案框（`2×`）：**`237,281 / 237,904` 严格一致（`99.738%`）**，不一致像素 `623`（文字带 `221`、圆角 `402`、其他边 `0`，其中 `611` 个仅差 1 色阶），`MAE = 0.00219 / 255`，最大单通道差 `4`。
- **批次 A + B + C + D 原生场景与多倍率回归（`scripts/check-ui`）**：
  - Gallery（`1120×800@2` 与全画布 `1120×3620@2`）：收敛至每窗单一 `KitHost{}`；亮/暗主题切换无着色器或脚本错误；Inspector 完整巡检全部 68 个稳定 Story ID 与 4 个分组（含 `Inputs & Forms` 下 `select/*` 与 `Overlays & Menus` 下 `tooltip/*`、`dialog/*`）；正反向 Tab 环完整遍历背景页全部 49 个可用控件并严格跳过禁用态 `KitButton`、`KitIconButton`、`KitTextInput`、`KitField`、`KitCheckBox`、`KitSwitch` 与 `KitSelect`，且未打开的 `KitDialog` 内部控件绝不泄漏至背景焦点环或可见语义树。
  - `kit-only` 独立消费者 `foundation`（`760×560@2` 与 `760×560@1.25`）与 `forms`（`780×740@2` 与 `780×740@1.25`）：全部迁移至 `KitHost{}` 与 `KitTooltip{}`，亮/暗双主题持续通过全部语义、交互回退与像素断言。
  - `kit-only` 独立消费者 `overlays`（`780×560@2` 与 `780×560@1.25`，亮/暗双主题）：实测验证未激活时 `KitHost` 与关闭的 `KitDialog` 不泄漏 `dialog`/`list_box`/`option`/命名 `tooltip` 节点；禁用态 `KitSelect` 拒绝点击聚焦并在 11 节点页面正反向 Tab 环中被跳过；展开 `KitSelect` 点击禁用项保持菜单不关闭且原值不变，点击可用项提交后执行选项逆序+前置插入重排仍保持 `eu-central` 稳定 ID，重开按 `Esc` 关闭菜单不改值且焦点回到 `KitSelect`；顶部、右侧、底部锚点悬停或键盘聚焦均触发 `KitTooltip` 向视口内翻转且不覆盖 `IconButton` 的 `a11y_name`，聚焦状态下隐藏锚点后气泡当帧消失；打开 `KitDialog` 后正反向 Tab 严格锁定在模态内 5 个可用停靠点（跳过模态内禁用按钮且不外逸至背景页），展开模态内 `KitSelect` 后首次 `Esc` 仅关闭下拉列表并回到模态内 `KitSelect`、第二次 `Esc` 关闭 `KitDialog` 并回到 `"Open dialog"` 按钮，重开后在背景 `"Underneath trap"` 按钮正上方的遮罩区点击关闭模态框，`Trap clicks` 保持为 `0`（零点击穿透）。

### 未解决差异与验证边界

- **Button 严格零误差模式（`--strict`）**：与 M0 相同，两套参考图在 `--strict` 下仍报告上述 `409` / `623` 个单色阶为主的边缘残差。批次 A–D 新增组件尚未建立独立浏览器逐像素 PNG 对比基准（当前通过 `shadcn/ui Base` 计算样式令牌对齐、几何尺寸、语义树与实测像素/截图目检验证）。
- **超长下拉列表滚动与多窗口并发边界**：当前 `KitSelect` 弹层针对常规设置项列表采用单屏夹紧布局，尚未接入百项级内部虚拟滚动条；`KitHost` 已实现按 `DrawPassId` 的每窗单宿主去重，多原生顶层 `Window` 同时打开独立菜单的跨窗并发交互尚未在单测外建立多窗进程回归脚本。
- **操作系统级输入法候选窗、读屏与跨平台实机边界**：系统原生拼音候选窗实机敲击及 VoiceOver / NVDA 对 `ComboBox`、`ListBox`、`Tooltip`、`Dialog`（`MODAL`）的实机播报仍需人工走查；原生窗口场景当前在本机 Apple Silicon macOS（Rust 1.101.0）执行，Windows、Linux 桌面会话、Web、iOS、Android 尚未逐平台实机截图（将在批次 E 兼容表中分列记录）。

## 5. 保持的架构约束

1. 应用根保持 `pub use makepad_kit::makepad_widgets;`。注册顺序固定为 `makepad_widgets::script_mod(vm)` → `makepad_kit::script_mod(vm)` → 应用自身脚本；每轮样式重载都重新注册，默认主题只在首次启动设置，切换主题使用 `set_base_theme` 加 `cx.request_style_reload()`。
2. 用 `mod.kit` 和 `Kit*` 隔离公开脚本命名；内置图标统一挂在 `mod.kit.icons.*`。每个 `Window` 的 `body` 末尾统一挂载一个 `KitHost{}`（替代上游 `OverlayLayers{}`），由其集中承载该窗口唯一的下拉菜单层与工具提示层。
3. `KitButton` 与 `KitIconButton` 保持上游 `ButtonRef`/`ButtonAction` 协议；`KitTextInput`/`KitField`、`KitCheckBox`/`KitSwitch`、`KitSelect` 与 `KitDialog` 分别通过各自 `*Ref` 读取用户动作，程序化设值、选项重排与受控回退绝不派发回声动作。
4. 视觉组件只读取 `mod.kit.palette` 语义色，纯度量、选项重排/禁用规则与状态枚举放在 `makepad-kit-model`（`#![forbid(unsafe_code)]`，无 GUI/I/O/计时器依赖）。新增第三方资源必须附带明确来源与兼容许可证（Geist 为 SIL OFL 1.1，Lucide 图标为 ISC）。
5. 上游固定在 Makepad `15cf31c3a0f67f762acf7c382b8322554b6415d3`，主库与 `tests/fixtures/kit-only` 各自维护锁文件，修改公开接口时必须同时验证独立消费者。

## 6. 到 v0.1 的分批进度

| 批次 | 状态 | 内容 | 合并前验证要点 |
|---|---|---|---|
| A | **已完成** | `K-001 Label`、`K-002 Icon`、`K-003 Divider`、`K-005 IconButton`（保留 `K-004 Button`） | Gallery 分组与稳定 Story ID、Lucide ISC 许可、中英文与空值基线及长文案省略、`125%` 横竖分隔线连续性、装饰图标隐藏、缺失占位与 `IconButton` 名称不随提示覆盖 |
| B | **已完成** | `K-006 TextInput`、`K-009 Field` | 中文输入法候选回车不提交，外部回写保持光标选区与多步撤销且无回声动作，长错误文案向下换行不挤压 `32px` 输入框，标签与输入框建立 `labelled_by`/`described_by`/`error_message` 语义关系并支持点击标签聚焦 |
| C | **已完成** | `K-007 CheckBox`、`K-008 Switch` | 未勾/已勾/混合三态与独立 `Role::Switch` 语义、禁用态与正反向 Tab 跳过、`Space` 与点击/回车激活一致性、受控值拒绝与程序化回退无闪烁无回声 |
| D | **已完成** | `K-010 Select`、`K-011 Tooltip`、`K-012 Dialog` 和每窗 `KitHost` | 同一窗口只挂一套菜单和提示层；`Select` 重排保稳定 ID 且禁用项不可提交；`Tooltip` 贴边翻转、悬停或聚焦可看、锚点隐藏消失；`Dialog` 内 Tab 不外逸，菜单内按 `Esc` 先回 `Dialog` 内 `Select`、再按 `Esc` 关闭 `Dialog` 回到触发者，关闭无点击穿透 |
| E | 下一批 | 设置样例与兼容表 | 12 个控件均有默认和边界案例，取消不改业务值，三桌面验证证据分开记录 |
