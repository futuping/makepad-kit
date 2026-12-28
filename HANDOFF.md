# Makepad Kit · v0.1 批次 C 开发交接

**接手入口**　[公开仓库](https://github.com/futuping/makepad-kit) · [组件清单](docs/components.csv) · [视觉基准说明](tests/visual/README.md) · [字体说明](crates/kit/resources/fonts/README.md) · [图标说明](crates/kit/resources/icons/README.md)

## 给下一轮开发的任务（v0.1 批次 D）

> 在 `~/makepad-kit` 的现有工作区继续推进 v0.1 批次 D。先阅读 `HANDOFF.md`、`README.md`、`tests/visual/README.md` 和 `docs/components.csv`，检查当前 Git 分支与工作树改动，运行 `nix flake check --no-update-lock-file`、工作区测试和 `direnv exec . scripts/check-ui`，确认 M0 + 批次 A + 批次 B + 批次 C（`K-001`..`K-009`）的所有测试、两套 Button 视觉基准（`99.693%` / `99.738%`）及 `2×`、`1.25×` 场景通过。不要替换原始浏览器参考图或放宽比较规则。下一批只实现 v0.1 批次 D 的 **`K-010 Select`**、**`K-011 Tooltip`**、**`K-012 Dialog`** 以及统一的每窗浮层宿主 **`KitHost`**，保留现有 `K-001`..`K-009` 的公开模板、动作与回归断言。按 `shadcn/ui Base` 的 Select / Tooltip / Dialog 页面选定并记录尺寸、颜色、圆角、阴影/描边与焦点环后再编码。重点验证同一窗口只挂一套菜单与提示层（`KitHost`）；`Select` 选项重排后保持稳定选中 ID、不支持的禁用选项不可提交；`Tooltip` 贴边翻转、悬停或键盘聚焦可查看、锚点销毁时消失；`Dialog` 内 Tab 焦点不外逸，在 Dialog 内打开 Select 菜单时首次按 `Esc` 仅关闭菜单并回到 Select、再次按 `Esc` 关闭 Dialog 并回到触发按钮，关闭后无点击穿透。同步扩展 Gallery 分组案例、`tests/fixtures/kit-only` 独立消费者与自动化回归断言，完成后报告修改范围、测试结果、截图对比与未解决差异并更新本交接文档。暂缓节点图、数据库和大规模拆包。

本机仓库位于 `~/makepad-kit`，远端是 `futuping/makepad-kit` 的 `main`。不要用 `git reset` 覆盖用户未提交改动。

## 1. 五分钟定位

| 位置 | 接手时看什么 |
|---|---|
| [Cargo.toml](Cargo.toml) | Workspace 统一指定 Makepad Git URL 与精确 rev `15cf31c`，关闭上游默认特性 |
| [crates/model/src/lib.rs](crates/model/src/lib.rs) | 纯 Rust 组件变体、尺寸与像素度量（`LabelVariant`、`IconSize`、`DividerOrientation`、`Button*`、`IconButton*`、`TextInput*`、`FieldMetrics`、`CheckBox*`、`Switch*`），无 GUI 依赖 |
| [crates/kit/src/lib.rs](crates/kit/src/lib.rs) | 唯一常规入口、`prelude`、脚本注册顺序及 6 项无头 `Cx` 排版、图标、分隔线、输入法候选回车、表单字段与复选框/开关语义单元测试 |
| [crates/kit/src/theme.rs](crates/kit/src/theme.rs) | Light / Dark 中性语义色（含 `separator`、`input_*`、`selection*`、`invalid_stroke`、`destructive_ring`、`switch_*`）与 Geist 字重 |
| [crates/kit/src/components/label.rs](crates/kit/src/components/label.rs) | `K-001`：基于上游 `Label`，关闭 `ink_centered` 与抖动，保证中英文、省略长文案与空值共用同一排版基线 |
| [crates/kit/src/components/icon.rs](crates/kit/src/components/icon.rs) | `K-002`：`KitIcon` 与 `mod.kit.icons.*`，默认装饰态写入 `States::HIDDEN`，缺失或空 SVG 保持尺寸并绘制圆角斜线占位框 |
| [crates/kit/src/components/divider.rs](crates/kit/src/components/divider.rs) | `K-003`：基于上游 `Divider`，顶点着色器将横竖主副轴吸附至整数设备像素（`>= 1px`），支持带文字分隔且在 `125%` 缩放不断裂 |
| [crates/kit/src/components/button.rs](crates/kit/src/components/button.rs) | `K-004`：基于 `ButtonFlat` 的六种变体与四种尺寸、Display P3 混色、圆角覆盖与 3px 焦点环 |
| [crates/kit/src/components/icon_button.rs](crates/kit/src/components/icon_button.rs) | `K-005`：派生自 `KitButton` 的五种表面与四种方框尺寸，继承 `ButtonRef`/`ButtonAction`、禁用焦点过滤与 `a11y_name` |
| [crates/kit/src/components/text_input.rs](crates/kit/src/components/text_input.rs) | `K-006`：封装上游 `TextInput` 的三种高度（`28/32/36`），拦截 IME 预编辑态回车误提交，并以最小字符区间差量回写保护选区与撤销栈 |
| [crates/kit/src/components/check_box.rs](crates/kit/src/components/check_box.rs) | `K-007`：三态复选框（`Unchecked`、`Checked`、`Mixed`），暴露 `Role::CheckBox` 与 `Toggle::{Off, On, Mixed}`，支持 `Space` 切换、无回声 `set_state`/`set_checked` 回退及 `controlled: true` 受控拦截 |
| [crates/kit/src/components/switch.rs](crates/kit/src/components/switch.rs) | `K-008`：胶囊开关（`32×18` 默认与 `24×14` `KitSwitchSm`），暴露 `Role::Switch` 与 `Toggle::{Off, On}`，点击、拖拽、`Space`、`Enter` 行为一致并支持受控拒绝回退与 `label_before` 右对齐布局 |
| [crates/kit/src/components/field.rs](crates/kit/src/components/field.rs) | `K-009`：组合 `KitLabel`、必填星号、`KitTextInput`、辅助描述与多行错误提示，自动绑定 `labelled_by`/`described_by`/`error_message`/`REQUIRED`/`INVALID` 并支持点击标签聚焦输入框 |
| [crates/kit/src/navigation.rs](crates/kit/src/navigation.rs) | 统一识别禁用态 `KitButton`、`KitIconButton`、`KitTextInput`、`KitCheckBox` 与 `KitSwitch`，在 Tab / Shift+Tab 中屏蔽禁用停靠点并在动态禁用时释放焦点 |
| [crates/kit/resources/icons](crates/kit/resources/icons/README.md) | 随库提供的 9 个 ISC 许可 Lucide 24×24 图标，内含非渲染 24×24 外框以保持 `DrawSvg` 光学边距一致 |
| [apps/gallery/src/main.rs](apps/gallery/src/main.rs) · [story.rs](apps/gallery/src/story.rs) | `Foundation & Actions`、`Layout & Containers` 与 `Inputs & Forms` 三大分组、58 个稳定 Story ID、常驻底栏 Inspector、`Next story` 巡检与 `OverlayLayers` |
| [tests/fixtures/kit-only](tests/fixtures/kit-only) | 独立 Cargo workspace：含 `main.rs`、`examples/navigation.rs`、`examples/captions.rs`、批次 A `examples/foundation.rs` 与批次 B+C `examples/forms.rs` |
| [tests/scenarios/button.py](tests/scenarios/button.py) · [foundation.py](tests/scenarios/foundation.py) · [forms.py](tests/scenarios/forms.py) | 隐藏原生窗口自动化：覆盖 Gallery 58 案例目录与 40 节点全焦点环，以及 `foundation`、`forms` 在 `2×` 与 `1.25×` 下的语义、交互回退与像素断言 |
| [tests/visual](tests/visual/README.md) | 冻结的 `shadcn/ui Base` 浏览器参考图、采样坐标、比较器与离线锁定测试 |
| [docs/components.csv](docs/components.csv) | 10 类、56 个分期目标与 8 个候选；当前已完成 `K-001`..`K-009` |

## 2. 批次 A + B + C 视觉参照与设计记录（shadcn/ui Base）

所有新增组件均对齐 `shadcn/ui Base`（`button`、`label`、`separator`、`input`、`field`、`checkbox`、`switch` 页面实测计算样式），单位为逻辑像素（Makepad 字号换算 `1 CSS px = 0.75 pt`）：

| 组件 | 公开模板 (`mod.kit.*`) | 尺寸与字重 | 颜色映射 (`mod.kit.palette`) | 关键语义与边界处理 |
|---|---|---|---|---|
| **K-001 Label** | `KitLabel`、`KitLabelMuted`、`KitLabelCaption`、`KitLabelTitle` | `14px` Medium (500) / `14px` Regular (400) / `12px` Regular (400) / `16px` SemiBold (600)；`padding: 0`，`line_spacing: 1.0` | `foreground`（亮 `#000000` / 暗 `#fafafa`）、`muted`（亮 `#737373` / 暗 `#a1a1a1`） | `ink_centered: false` 使英文、中文回退（`lxgw_wenkai_regular`）、单行 `TextOverflow.Ellipsis` 长标题与空串 `""` 严格落在同一基线；省略后 `node.name` 与 `node.text` 仍暴露完整原文 |
| **K-002 Icon** | `KitIconXs` (`12`)、`KitIconSm` (`14`)、`KitIcon` (`16`)、`KitIconLg` (`20`)、`KitIconMuted` | 24×24 Lucide 描边图标（`stroke-width="2"`，圆头圆角），`clip_x/y: false` | 默认 `foreground`，弱化 `muted`，占位描边 `muted` (`70%` 透明) | `a11y_name` 与 `a11y.label` 均为空时默认标记 `States::HIDDEN`（零额外读屏或键盘焦点）；具名时暴露 `Role::Image`；缺失或空 SVG 保持 `size × size` 布局并绘制圆角斜线占位框 |
| **K-003 Divider** | `KitDivider`、`KitDividerVertical` | `1px` 细线（横向 `width: Fill`，纵向 `height: Fill`），`padding: 0`，可选 `12px` 行内文字（`spacing: 8`） | `separator`（亮 `#e5e5e5` / 暗 `rgba(255,255,255,0.10)`），文字 `muted` | 暴露 `Role::Separator`；顶点着色器按 `max(1, round(thickness * dpi)) / dpi` 对齐设备像素网格，横竖与带文字双段在 `1×`、`1.25×`、`2×` 均不断裂 |
| **K-005 IconButton** | `KitIconButton`、`Secondary`、`Outline`、`Ghost`、`Destructive` 及 `Xs` (`24`)、`Sm` (`28`)、`Lg` (`36`) | 方框 `24/28/32/36`，外圆角 `8/8/10/10`，内图标 `12/16/16/16`；`padding: 0`，`text: ""` | 与 `KitButton` 五套表面、悬停、P3 危险色及 3px 焦点光晕一致；禁用图标 `opacity: 0.5` | 派生自 `KitButton`，自动复用 `ButtonRef`、`ButtonAction` 与禁用 Tab 过滤；由 `a11y_name` 提供可读按钮名称，外包 `Tip{ text: "..." }` 时提示文案不会覆盖按钮 `name` |
| **K-006 TextInput** | `KitTextInputSm` (`28`)、`KitTextInput` (`32`)、`KitTextInputLg` (`36`) | 高度 `28/32/36`，外圆角 `8/10/10`，`padding_x: 10`（含 1px 边框共 `11`），Geist Regular `12.8/14/14px` | 背景 `input_bg`（亮透明 / 暗 `rgba(255,255,255,0.043)`），禁用底 `input_disabled_bg`（整体 `0.5` 衰减），描边 `input_stroke`→聚焦 `ring` + 3px `halo`；错误态 `invalid_stroke` + 3px `destructive_ring`，选区 `selection` / `selection_unfocused` | 内嵌 `#[area] inner: TextInput` 输出单一 `Role::TextField` 节点；预编辑期间拦截 `ReturnKey`/`NumpadEnter` 原地落词不误提交；`set_text`/`sync_external_text` 以最小 UTF-8 字符区间差量无回声回写，完整保留选区与多步撤销栈 |
| **K-007 CheckBox** | `KitCheckBox` | 方框 `16×16`（指示区 `14×14`），圆角 `4`，`1px` 描边，行内标签间距 `8`，Geist Medium `14px` | 未勾底 `input_bg` + 描边 `input_stroke`；已勾与混合态底/边 `primary`（亮 `#000000` / 暗 `#e5e5e5`）+ 矢量勾号/横杠 `primary_ink`（亮 `#fafafa` / 暗 `#171717`）；聚焦 3px `halo` + `ring`；错误 `invalid_stroke` + 3px `destructive_ring`；禁用 `0.5` 衰减 | 暴露 `Role::CheckBox` 与 `Toggle::{Off, On, Mixed}`；点击整行（方框或标签）与 `Space` 键走同一切换路径（`Mixed → Checked`）；`set_state`/`set_checked` 无回声即时回退（避免上游 `Animator` 缓动早退残留），并支持 `controlled: true` 严格受控模式；禁用态清空 `Actions` 并跳过 Tab |
| **K-008 Switch** | `KitSwitch` (`32×18`)、`KitSwitchSm` (`24×14`) | 胶囊轨道 `32×18`（圆滑块 `16×16`，内边距 `1`，行程 `14`）与 `24×14`（圆滑块 `12×12`，内边距 `1`，行程 `10`）；标签间距 `8`，Geist Medium `14px` | 未开轨道 `switch_off`（亮 `#e5e5e5` / 暗 `rgba(255,255,255,0.12)`）+ 滑块 `switch_thumb_off`（亮 `#ffffff` / 暗 `#fafafa`）；已开轨道 `primary` + 滑块 `switch_thumb_on`（亮 `#ffffff` / 暗 `#171717`）；聚焦 `ring` + 3px 胶囊 `halo`；错误 `invalid_stroke` + 3px `destructive_ring`；禁用 `0.5` 衰减 | 暴露独立 `Role::Switch`（修复上游 `Toggle` 误报 `Role::CheckBox`）与 `Toggle::{Off, On}`；点击、水平滑块拖拽、`Space`、`ReturnKey`/`NumpadEnter` 与无障碍 `TOGGLE` 统一请求路径，受控拒绝（`controlled: true`）或 `set_checked` 回退立刻复位不闪烁、无回声；`label_before: true` + `width: Fill` 通过 `defer_walk_turtle(Walk::fill_fit())` 精确右对齐胶囊 |
| **K-009 Field** | `KitField` | 纵向 `Flow::Down`（`spacing: 6`）；标签行 `14px` Medium（星号间距 `4`）；输入区固定 `32px`；描述与错误文案 `14px` Regular（`line_spacing: 1.35`，`width: Fill` 自动换行） | 标签 `foreground`，必填 `*` 与错误文案 `destructive_ink`，辅助描述 `muted` | 实现具名 `WidgetNode::children`（支持 `ids!(my_field.input)` 查找）；将标签、描述、错误 `NodeId` 写入输入框 `labelled_by`/`described_by`/`error_message`，联动 `REQUIRED` 与 `INVALID`；点击标签聚焦输入框；长错误向下折行不挤压 `32px` 输入框 |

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
```

## 4. 当前验收结果与未解决差异 · 2026-12-28

### 测试与视觉对比结果

- **静态与单元测试**：`nix flake check`、`cargo fmt`、`cargo clippy -- -D warnings`、10 项工作区 Rust 测试（含 `crates/kit` 6 项无头 `Cx` 测试：多语种基线与省略语义、装饰/缺失图标、分隔线与 `IconButton` 原型链、`KitTextInput` 拼音预编辑回车拦截与受控回写保留选区及三步撤销栈、`KitField` 标签/描述/错误语义关联与多行中文错误不挤压 `32px` 输入框、`KitCheckBox`/`KitSwitch` 的 `Role::CheckBox`/`Role::Switch` 三态语义、`Space`/`Enter` 激活、受控回退及 `label_before` 右对齐胶囊边界测试）、3 项离线视觉评分器锁定测试及 `kit-only` 全目标编译均通过。
- **既有 M0 Button 视觉基准（零退化）**：
  - Gallery 原始 14 个采样框（`2×`）：**`132,967 / 133,376` 严格一致（`99.693%`）**，不一致像素 `409`（文字带 `150`、圆角 `259`、其他边 `0`，其中 `395` 个仅差 1 色阶），`MAE = 0.00247 / 255`，最大单通道差 `4`。
  - 独立消费者 22 个新文案框（`2×`）：**`237,281 / 237,904` 严格一致（`99.738%`）**，不一致像素 `623`（文字带 `221`、圆角 `402`、其他边 `0`，其中 `611` 个仅差 1 色阶），`MAE = 0.00219 / 255`，最大单通道差 `4`。
- **批次 A + B + C 原生场景与多倍率回归（`scripts/check-ui`）**：
  - Gallery（`1120×800@2` 与全画布 `1120×3020@2`）：亮/暗主题切换无着色器或脚本错误；Inspector 完整巡检全部 58 个稳定 Story ID 与 3 个分组（含 `Inputs & Forms` 下 6 个 `text-input/*`、4 个 `field/*`、5 个 `check-box/*` 与 5 个 `switch/*`）；正反向 Tab 环完整遍历 40 个可用控件并严格跳过禁用的 `KitButton`、`KitIconButton`、`KitTextInput`、`KitField`、`KitCheckBox` 与 `KitSwitch`。
  - `kit-only` 独立消费者 `foundation`（`760×560@2` 与 `760×560@1.25`，亮/暗双主题）：持续通过 `Label`、`Icon`、`Divider`、`IconButton` 全部语义与像素连续性断言。
  - `kit-only` 独立消费者 `forms`（`780×740@2` 与 `780×740@1.25`，亮/暗双主题）：在保持批次 B 全部 `TextInput` 与 `Field` 断言的基础上，验证 `KitCheckBox` 三态（`toggle="off" | "on" | "mixed"`）与 `KitSwitch`（`role="switch"`、`32×18` 与 `24×14`）像素渲染可见性；混合态点击转为 `on`、`Space` 正反切换；非受控复选框被应用 `set_checked(cx, true)` 拒绝取消勾选后状态即时回退为 `on` 且无回声动作；`KitSwitch` 点击、`Space`、`ReturnKey` 行为一致；`controlled: true` 开关在前置条件未满足时对点击、`Space`、`ReturnKey` 均保持 `off` 原值，勾选前置复选框后正常接纳开关切换；禁用态复选框与开关拒绝点击聚焦并在 20 节点正反向 Tab 环中被完整跳过。

### 未解决差异与验证边界

- **Button 严格零误差模式（`--strict`）**：与 M0 相同，两套参考图在 `--strict` 下仍报告上述 `409` / `623` 个单色阶为主的边缘残差。批次 A/B/C 新增组件尚未建立独立浏览器逐像素 PNG 对比基准（当前通过计算样式令牌对齐、几何尺寸、语义树与实测像素墨迹/色彩断言验证）。
- **操作系统级输入法候选窗与读屏实机边界**：`makepad-remote` 的 `text` 指令在协议层直接注入已提交文本（`replace_last: false`），无法唤起 macOS AppKit 原生拼音候选浮窗；当前通过无头 `replace_last: true` 单元测试与 `forms` 预编辑触发器覆盖 `ReturnKey` 拦截路径，系统输入法候选框实机敲击与 VoiceOver / NVDA 读屏播报（含 `mixed` 与 `switch` 角色朗读）仍需人工走查。
- **跨平台与浮层焦点边界**：原生窗口场景在本机 Apple Silicon macOS（Rust 1.101.0）执行；Windows、Linux 桌面会话、Web、iOS、Android 尚未逐平台实机截图。`navigation.rs` 在批次 D 接入 `Select`、`Tooltip`、`Dialog` 与每窗 `KitHost` 时需重点验证模态焦点陷阱及多层 `Esc` 退栈顺序。

## 5. 保持的架构约束

1. 应用根保持 `pub use makepad_kit::makepad_widgets;`。注册顺序固定为 `makepad_widgets::script_mod(vm)` → `makepad_kit::script_mod(vm)` → 应用自身脚本；每轮样式重载都重新注册，默认主题只在首次启动设置，切换主题使用 `set_base_theme` 加 `cx.request_style_reload()`。
2. 用 `mod.kit` 和 `Kit*` 隔离公开脚本命名；内置图标统一挂在 `mod.kit.icons.*`。`KitButton` 与 `KitIconButton` 保持上游 `ButtonRef`、`ButtonAction` 协议；`KitTextInput`、`KitField`、`KitCheckBox` 与 `KitSwitch` 分别复用上游 `TextInputAction` 与 `CheckBoxAction`（通过对应 `*Ref::changed` 读取），且程序化设值/回退绝不派发回声动作。
3. 视觉组件只读取 `mod.kit.palette` 语义色，纯度量与状态枚举放在 `makepad-kit-model`。新增字体、图标等第三方资源必须附带明确来源与兼容许可证（当前 Geist 为 SIL OFL 1.1，Lucide 图标为 ISC）。
4. 依赖方向保持 `Gallery → Kit → model / makepad-widgets`，`model` 严禁引入 GUI、I/O 或计时器。主库与 `tests/fixtures/kit-only` 各自维护锁文件，修改公开接口时必须同时验证独立消费者。
5. 上游固定在 Makepad `15cf31c3a0f67f762acf7c382b8322554b6415d3`，不要混用旧版 crates.io API。窗口级浮层当前通过上游 `OverlayLayers{}` 挂载 `TipLayer`，下一批（批次 D）将统一收敛为每窗 `KitHost`。

## 6. 到 v0.1 的分批进度

| 批次 | 状态 | 内容 | 合并前验证要点 |
|---|---|---|---|
| A | **已完成** | `K-001 Label`、`K-002 Icon`、`K-003 Divider`、`K-005 IconButton`（保留 `K-004 Button`） | Gallery 分组与 38 个稳定 Story ID、Lucide ISC 许可、中英文与空值基线及长文案省略、`125%` 横竖分隔线连续性、装饰图标隐藏、缺失占位与 `IconButton` 名称不随提示覆盖 |
| B | **已完成** | `K-006 TextInput`、`K-009 Field` | 中文输入法候选回车不提交，外部回写保持光标选区与多步撤销且无回声动作，长错误文案向下换行不挤压 `32px` 输入框，标签与输入框建立 `labelled_by`/`described_by`/`error_message` 语义关系并支持点击标签聚焦 |
| C | **已完成** | `K-007 CheckBox`、`K-008 Switch` | 未勾/已勾/混合三态与独立 `Role::Switch` 语义、禁用态与正反向 Tab 跳过、`Space` 与点击/回车激活一致性、受控值拒绝与程序化回退无闪烁无回声 |
| D | 下一批 | `K-010 Select`、`K-011 Tooltip`、`K-012 Dialog` 和每窗 `KitHost` | 同一窗口只挂一套菜单和提示层；菜单内按 Esc 回到 Dialog，再按 Esc 回到触发者，无点击穿透 |
| E | 待开始 | 设置样例与兼容表 | 12 个控件均有默认和边界案例，取消不改业务值，三桌面验证证据分开记录 |
