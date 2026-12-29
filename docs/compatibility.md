# Makepad Kit · 平台与上游兼容矩阵

本文档记录 `makepad-kit` 常驻组件（`K-001`..`K-012`、每窗浮层宿主 `KitHost`、端到端 `settings` 样例）及可选组件特性（`forms`：`K-013 KitTextArea`、`K-014 KitPasswordInput`、`K-015 KitNumberInput`、`K-016 KitRadioGroup`、`K-017 KitSlider`、`K-018 KitSearchInput`、`K-019 KitComboBox`、`K-020 KitForm`；`overlays`：`K-021 KitPopover`、`K-022 KitContextMenu` 等）的上游版本锁定、资源许可、默认/边界案例覆盖以及**分平台实测与待验证边界**。

> **证据原则**：仅将已在本机实际执行并取得日志、语义树或像素证据的项目标为**通过**；未在对应操作系统图形会话或辅助技术硬件上实测的项目一律如实标为**待验证**，绝不将跨平台配置声明或上游理论支持混报为已通过。技术验证结论不等同于用户最终验收。

---

## 1. 上游与工具链锁定基线

| 维度 | 锁定版本 / 精确标识 | 约束与验证方式 |
|---|---|---|
| **上游 Makepad** | `https://github.com/makepad/makepad` · rev `15cf31c3a0f67f762acf7c382b8322554b6415d3` | Workspace `Cargo.toml` 与独立消费者 `tests/fixtures/kit-only/Cargo.lock` 同步固定；关闭上游默认特性（`default-features = false`） |
| **自动化与打包工具** | `makepad-remote` · `cargo-makepad`（同源 rev `15cf31c3a0f67f762acf7c382b8322554b6415d3`） | 由 `scripts/check-ui` 与 `scripts/build-web` 按锁定 rev 安装在本地 `target/tools/bin/`，不污染全局环境 |
| **Rust 与 Wasm 工具链** | `rustc 1.101.0 (4fe83d837 2026-12-22)` · `cargo 1.101.0` · `binaryen 133 (wasm-opt)` | 由仓库 `flake.nix` + `flake.lock`（`oxalica/rust-overlay` + `pkgs.binaryen`）提供，含 `clippy`、`rustfmt`、`rust-src` 与单线程 WebAssembly 体积优化 |
| **视觉与场景脚本运行时** | `Python 3.14.11` + `Pillow`（含 `ImageCms` ICC→sRGB 色彩转换） | 由仓库 Nix devShell 提供，执行离线视觉基准锁定测试与多倍率原生窗口自动化 |
| **纯模型层安全边界** | `makepad-kit-model`（`#![forbid(unsafe_code)]`） | 纯 Rust 度量、变体枚举与 `SelectOption` 规则，零 GUI / I/O / 计时器依赖 |
| **代码与内置资源许可** | 原创代码 `MIT OR Apache-2.0`；`Geist`（`KitText`）`SIL OFL 1.1`；13 个 `Lucide` 图标 `ISC`；`shadcn/ui Base` 视觉参考 `MIT` | 许可证全文随仓保存在 `LICENSE-MIT`、`LICENSE-APACHE`、`crates/kit/resources/fonts/OFL.txt`、`crates/kit/resources/icons/LICENSE-lucide` 与 `tests/visual/LICENSE-shadcn` |

---

## 2. 三桌面与其他平台验证矩阵（分开记录）

v0.1 面向三大桌面平台设计（Apple Silicon / Intel macOS、Linux X11/Wayland、Windows Win32/D3D11）。各平台实际执行证据与未验证边界严格分列如下：

| 平台与图形后端 | 环境声明状态 | 当前状态 | 已执行实测证据（2026-12-28 至 29 UTC） | 未验证边界与实机复核命令 |
|---|---|---|---|---|
| **macOS 桌面**<br>`aarch64-darwin`（Apple Silicon · Cocoa / Metal） | 原生组件库、独立消费者与测试窗口 | **通过**（自动化）<br>**待验证**（真实 IME 与 VoiceOver） | Nix、fmt、Clippy、20 项工作区单测（Kit 15、model 3、门户 2）、独立 `navigation` 1 项、离线比较器 3 项。`scripts/check-ui` 运行 `navigation` 与 `captions`、双倍率的 `foundation`、`forms`、`overlays` 和 `settings`。两套 Button 一致率为 **99.693%** 与 **99.738%** | 用 `direnv exec . cargo run --locked --manifest-path tests/fixtures/kit-only/Cargo.toml --example settings` 检查系统拼音、键盘与 VoiceOver |
| **Linux 桌面**<br>`x86_64-linux`（X11 / Wayland · OpenGL / EGL / Vulkan） | `flake.nix` 已声明 `x86_64-linux` 工具链、图形/音频动态库（`libx11`、`libxkbcommon`、`wayland`、`libGL`、`vulkan-loader`、`alsa-lib`）与 `-rpath` | **待验证**（尚未在 Linux 实机图形会话编译与运行） | 仅完成跨平台代码级审查（无平台硬编码路径，编辑快捷键按 `cfg!(target_vendor = "apple")` 区分 `Cmd` 与 `Ctrl`）；**未**在本机 macOS 上交叉编译或运行 X11/Wayland 窗口 | 需在具备活动 X11 或 Wayland 桌面会话的 `x86_64-linux` 机器执行：<br>`nix flake check --no-update-lock-file`<br>`nix develop --command cargo test --workspace --locked`<br>`nix develop --command scripts/check-ui` |
| **Windows 桌面**<br>`x86_64-pc-windows-msvc`（Win32 · Direct3D 11） | 仓库 `flake.nix` 仅面向 macOS 与 Linux；Windows 需使用原生 Rust `1.101.0` MSVC 工具链与 Python 3 + Pillow | **待验证**（尚未在 Windows 实机编译、着色器校验与截图对比） | 仅完成代码级可移植性审查（纯 Rust 模型层、HLSL/Metal/GLSL 共用 Makepad 着色器子集、`Ctrl+Z`/`Ctrl+Shift+Z` 历史快捷键适配）；**未**执行 MSVC 编译、D3D11 着色器编译及 Win32 `125%` DPI 实机窗口测试 | 需在 Windows 10/11 图形桌面会话执行：<br>`cargo test --workspace --locked`<br>`cargo clippy --workspace --all-targets --locked -- -D warnings`<br>`cargo check --manifest-path tests/fixtures/kit-only/Cargo.toml --all-targets --locked`<br>`python scripts/check-ui`（及 NVDA 读屏人工走查） |
| **macOS Intel**<br>`x86_64-darwin` | 未列入当前 `flake.nix` `forSystems` | **待验证** | 未在 Intel Mac 实机执行 | 如需支持，扩展 `flake.nix` `forSystems` 并在实机运行 `scripts/check-ui` |
| **Web 浏览器**<br>`wasm32-unknown-unknown`（单线程 Wasm · WebGL2） | `scripts/build-web` + `.github/workflows/pages.yml`（免 `COOP`/`COEP` 头，复刻 `ui.shadcn.com` 三栏文档与组件门户，自动部署 GitHub Pages：<https://futuping.github.io/makepad-kit/> 与 `/settings.html`） | **通过**（Chromium 实测构建、渲染、ARIA 语义树与交互验证）<br>**待验证**（Safari / Firefox 桌面及移动端虚拟键盘实机走查） | 1. `direnv exec . scripts/build-web` 构建 `makepad-kit-web`（`ui.shadcn.com` 风格三栏文档门户：顶栏 `⌘K` 搜索、半圆主题切换、左侧 15 页导航、预览+带行号代码双层卡片、右侧 `On This Page` 目录）与 `makepad-kit-settings`（直达 `Workspace Settings` Blocks 页）单线程 Release Wasm 包（含 `kit_app_main!` 声明的 4 套 Geist/`KitText` 字体与 10 个 Lucide 图标，零 `$HOME` 路径残留）<br>2. 修复 `KitTextInput` 在 Web 异步字体加载完成后的 `laidout_text` 代次失效重排，以及上游桌面端 `LiveAnnotate`/`ScreenCap`、`makepad_stack_budget` 1 MiB 影子栈与诊断时间戳在 `wasm32-unknown-unknown` 上的兼容适配<br>3. 在 `ego-browser`（Chromium WebGL 2.0）对本机 `/makepad-kit/`、`/makepad-kit/settings/` 及线上 GitHub Pages 进行真实加载、亮/暗主题切换、左侧组件页导航、`⌘K` 搜索模态框、Blocks 表单交互、ARIA DOM 快照与高清截图目检，零 Wasm 崩溃、零 HTTP 4xx/5xx。<br>12 月 29 日另以清理后的本地构建复验两入口、明暗切换、混排输入、模态内两次 Esc 与取消零回声。两个 Wasm 文件与清理前逐字节相同，未重新部署 | Safari / Firefox 跨内核字体渲染及手机/平板触控软键盘实机走查：<br>`nix develop --command ./scripts/build-web`<br>或直接访问 <https://futuping.github.io/makepad-kit/> |
| **移动端原生**<br>`iOS` · `Android` | 未配置移动签名与真机自动化门禁（已通过 `kit_app_main!` 声明打包字体清单） | **待验证** | 未执行真机/模拟器编译与触控测试 | 后续里程碑接入安全区、触控手势与移动虚拟键盘验证后再单独评估 |

---

## 3. 组件页面和独立回归用例

展示和文档共用 [Web 门户](../apps/gallery/src/web_shell/mod.rs)。[目录](../apps/gallery/src/web_shell/catalog.rs) 的测试检查 12 个组件页、Settings 分区、页面顺序、导航绑定唯一性和代码片段。下表的默认 ID 是 [组件规划](components.csv) 中的稳定用例键，供测试与文档对照，不代表线上路由。边界列描述实际回归目标。原生界面只用于独立消费验证，见 [场景脚本](../tests/scenarios) 和 [测试工程](../tests/fixtures/kit-only)。

| 编号 | 组件 | 公开模板 | 规划默认 ID | 回归重点 | 无头单测 | 原生场景 |
|---|---|---|---|---|---|---|
| **K-001** | **Label** | `KitLabel`、`KitLabelMuted`、`KitLabelCaption`、`KitLabelTitle` | `label/default` | 中英文混排及空值同基线、长标题省略且可读全名 | `label_baselines_align_across_scripts_and_ellipsis_keeps_full_name` | `foundation.py`、`settings.py`（底栏单行省略保完整提交快照） |
| **K-002** | **Icon** | `KitIconXs`、`KitIconSm`、`KitIcon`、`KitIconLg`、`KitIconMuted` 及 `mod.kit.icons.*` | `icon/default` | 具名图标、纯装饰图标和缺图占位 | `decorative_icons_hide_named_icons_expose_image_and_missing_keeps_slot` | `foundation.py`、`settings.py`（装饰图标隐藏 + 同步状态图标动态更新 `a11y_name`） |
| **K-003** | **Divider** | `KitDivider`、`KitDividerVertical` | `divider/default` | 带文字横线、竖线与分数 DPI 像素吸附 | `dividers_and_icon_buttons_preserve_semantics_and_navigation_prototype` | `foundation.py`、`overlays.py`、`settings.py`（`2×` 与 `1.25×` 连续不断裂） |
| **K-004** | **Button** | `KitButton` + `Secondary`/`Outline`/`Ghost`/`Destructive`/`Link` + `Xs`/`Sm`/`Lg` | `button/default` | 六变体与四高度、禁用焦点、重复激活、主题重载 | `templates_are_unique_and_namespaced`、`theme_reload_preserves_runtime_flags_and_kit_button_navigation_recognition` | `button.py` + `tests/visual/compare.py`（`99.693%` / `99.738%` 冻结基准）（驱动 navigation 与 captions）、`settings.py` |
| **K-005** | **IconButton** | `KitIconButton` + `Secondary`/`Outline`/`Ghost`/`Destructive` + `Xs`/`Sm`/`Lg` | `icon-button/default` | 提示不覆盖可读名称、禁用不可触发、方框尺寸 | `dividers_and_icon_buttons_preserve_semantics_and_navigation_prototype` | `foundation.py`、`overlays.py`、`settings.py`（复制 ID / 主题切换按钮点击后不残留焦点提示） |
| **K-006** | **TextInput** | `KitTextInputSm`、`KitTextInput`、`KitTextInputLg` | `text-input/default` | 只读、错误、禁用、IME 与中英混排拖选 | `text_input_ime_enter_does_not_submit_and_external_write_preserves_selection_and_undo`、`theme_reload_preserves_runtime_flags_*` | `forms.py`、`settings.py`（只读 Workspace ID 免疫编辑输入） |
| **K-007** | **CheckBox** | `KitCheckBox` | `check-box/default` | 已选、混合、禁用、拒绝回退 | `check_box_and_switch_expose_toggle_semantics_space_activation_and_controlled_rollback`、`theme_reload_preserves_runtime_flags_*` | `forms.py`、`settings.py`（父子三态联动与放弃更改精确回退 `Mixed`） |
| **K-008** | **Switch** | `KitSwitch`、`KitSwitchSm` | `switch/default` | 小号、标签在前、禁用与拒绝回退 | `check_box_and_switch_expose_toggle_semantics_space_activation_and_controlled_rollback`、`long_tooltip_wraps_*` | `forms.py`、`settings.py`（未勾选 SSO 前受控拒绝开启硬件 2FA 且零回声） |
| **K-009** | **Field** | `KitField` | `field/default` | 必填、错误折行与关联、禁用 | `field_associates_label_required_and_multiline_error_without_shrinking_input`、`dialog_with_field_and_stacked_modals_*` | `forms.py`、`settings.py`（必填校验阻断保存、聚焦首个错误字段、脏态/错误态跨亮暗重载保留） |
| **K-010** | **Select** | `KitSelect`、`KitSelectSm` | `select/default` | 稳定 ID 重排、禁用历史值恢复、取消返回焦点 | `select_preserves_stable_id_on_reorder_rejects_disabled_commits_and_cancels_on_escape`、`tall_select_menu_clips_and_scrolls_and_grandfathered_rollback_stays_echo_free` | `overlays.py`、`settings.py`（禁用项不可手动提交，取消时通过 `restore_selected_id` 无回声回退至存量禁用项 `eu-legacy`） |
| **K-011** | **Tooltip** | `KitTooltip`（`KitTooltipSide.{Top, Bottom, Left, Right}`） | `tooltip/default` | 贴边翻转、延迟居中、焦点触发与卸载 | `tooltip_flips_at_edges_shows_on_hover_or_focus_and_hides_when_anchor_disappears`、`long_tooltip_wraps_within_max_width_and_pointer_click_does_not_stick_focus_tooltip` | `foundation.py`、`overlays.py`、`settings.py` |
| **K-012** | **Dialog** | `KitDialog` | `dialog/default` | 模态焦点环、危险操作、嵌套菜单、按层取消 | `dialog_traps_focus_unwinds_select_menu_before_dialog_on_escape_and_blocks_click_through`、`dialog_with_field_and_stacked_modals_focuses_real_nav_stop_and_unwinds_one_level_per_escape` | `overlays.py`、`settings.py`（模态内鼠标点选 `KitSelect`、双层 `Esc`、`Keep editing`、`×`、遮罩点击均绝不篡改已提交业务值） |
| **K-013** | **TextArea** (`forms`) | `KitTextArea` | `text-area/default` | 多行软折行、拼音组词回车不提交/不插换行、普通回车换行、`Cmd/Ctrl+Enter` 单次提交防连发、末尾空行与纵向越界自动滚动、外部差量回写与主题重载保选区/撤销 | `textarea_enter_respects_ime_newline_shortcut_repeat_and_readonly`、`text_area_ime_newline_shortcut_multiline_drag_autoscroll_and_theme_reload` | `advanced_forms.py`（`2×` 与 `1.25×` 明暗双主题 + Web `#textarea` 真实浏览器交互） |
| **K-014** | **PasswordInput** (`forms`) | `KitPasswordInput` | `password-input/default` | 默认字素簇掩码、具名显隐切换（`Show password` / `Hide password`）保留中英空格与多码点 ZWJ Emoji 选区及输入框焦点、双击遮罩防泄露内部分词、失焦/隐藏自动重掩码、日志/事件/语义/截图零明文泄露 | `password_and_search_metrics_and_ime_tracker_invariants`、`password_input_preserves_selection_and_focus_without_leaking_and_search_input_gates_ime` | `advanced_forms.py`（含产物文件零明文断言 + Web `#password-input` 真实交互） |
| **K-015** | **NumberInput** (`forms`) | `KitNumberInput` | `number-input/default` | 十进制定点无漂移步进（`0.1` 连加 10 次精确显示 `1`）、编辑草稿 `draft` 与确认值分离（允许 `-`、`0.`）、超界/非有限值阻断、`Esc`/受控拒绝回退、滚轮免误触、`Role::SpinButton` + `RangeValue` | `number_input_fixed_point_ten_tenths_partial_drafts_bounds_and_controlled_reject`、`number_input_radio_group_and_slider_*` | `advanced_forms.py` + Web `#number-input` |
| **K-016** | **RadioGroup** (`forms`) | `KitRadioGroup`、`KitRadioGroupHorizontal` | `radio-group/default` | 单一游走 `Tab` 停靠点、方向键循环跳过禁用项、全禁用零停靠无死循环、同名不同稳定 ID、删除当前选中项零回声回退 | `radio_group_roving_tab_stop_wraps_skipping_disabled_and_halts_when_all_disabled`、`number_input_radio_group_and_slider_*` | `advanced_forms.py` + Web `#radio-group` |
| **K-017** | **Slider** (`forms`) | `KitSlider` | `slider/default` | 轨道/滑块/`Role::Slider` 共享定点量化、连续 100 次移动仅释放时单笔提交、越界夹紧、`Esc`/失捕/模态内按层取消恢复原值、零宽与相等上下界无 `NaN` | `slider_quantization_hundred_moves_single_commit_escape_cancel_and_degenerate_bounds`、`number_input_radio_group_and_slider_*` | `advanced_forms.py` + Web `#slider` |
| **K-018** | **SearchInput** (`forms`) | `KitSearchInput` | `search-input/default` | `Role::SearchField` + 装饰前导搜索图标隐藏、IME 预编辑抑制 `Query`、确认落词单次触发、清空按钮与独立 `Esc` 保持焦点并递增 `epoch` 使旧异步响应失效、模态框内 `Esc` 按层退回、空态无重复动作 | `password_and_search_metrics_and_ime_tracker_invariants`、`password_input_preserves_selection_and_focus_without_leaking_and_search_input_gates_ime` | `advanced_forms.py`（`2×` 与 `1.25×` 明暗双主题 + Web `#search-input` 真实交互） |
| **K-019** | **ComboBox** (`forms`) | `KitComboBox` | `combo-box/default` | 与常驻 `KitHost` 协作且不依赖 `overlays`，严格分离 `selected_id`/`highlighted_id`/查询草稿/`(instance_epoch, query_seq)` 结果代次，同名项（`u7`/`u9` `"Lee"`）稳定 ID 与 `SELECTED`/`FOCUSED` 语义区分，重复 ID 拒收，乱序 `B` 先于 `A` 丢弃迟到结果与错误，按下与释放间行重排防误选，受控拒绝与存量禁用项零回声回退，加载/空/错误+`"Retry"` 按钮，清空/重开会话隔离，模态内 IME 三步 `Esc` | `combobox_six_mandatory_async_race_duplicate_id_row_swap_reject_and_ime_escape_sequences`、`combobox_async_race_duplicate_names_row_swap_reject_retry_and_modal_ime_escape` | `advanced_forms.py`（`2×` 与 `1.25×` 明暗双主题 + Web `#combobox` 真实交互） |
| **K-020** | **Form** (`forms`) | `KitForm`、`KitFormErrorLabel` | `form/default` | 字段注册与 `dirty`/`touched` 追踪，按视觉/Tab 焦点顺序双向自动滚入视口并聚焦首个无效字段，连按回车与双击保存单次在途提交防重入锁（`States::BUSY`），服务端失败保留 100% 草稿并展示 `Role::Alert` 横幅与字段错误（`server_error` 不被获焦/失焦覆盖），迟到旧响应隔离，含存量禁用项（`eu-legacy`/`u-legacy`）的零回声取消回退，以及嵌套 `KitDialog` 内直接子槽位无碰撞 | `form_state_tracks_dirty_touched_focus_order_first_invalid_single_inflight_stale_and_rollback`、`form_scrolls_offscreen_first_invalid_in_focus_order_locks_inflight_preserves_draft_and_rolls_back_zero_echo` | `advanced_forms.py`（`2×` 与 `1.25×` 明暗双主题 + Web `#form` 真实交互） |
| **K-021** | **Popover** (`overlays`) | `KitPopover`（12 项 `KitPopoverPlacement`） | `popover/default` | 共享 `KitHost` 锚点翻转与视口夹紧、实时缩窗与滚轮滚动跟随（浮层移入静止光标下不截断外层滚动）、滚出裁剪视口自动 `AnchorScrolledOut`、祖先隐藏/卸载自动 `AnchorUnmounted` 并释放 `sweep_lock`、首个可用 `NavStop` 进入与 `Escape` 焦点返回、外点关闭零穿透且下一击正常命中 | `popover_four_corners_scroll_resize_unmount_focus_restore_and_click_away_non_penetration` | `advanced_overlays.py`（`2×` 与 `1.25×` 明暗双主题 + Web `#popover` 真实交互） |
| **K-022** | **ContextMenu** (`overlays`) | `KitContextMenu` | `context-menu/default` | 右键指针、`Shift+F10`/`Ctrl+Enter`、触控长按 `480ms` 与无障碍 `SHOW_MENU` 触发，稳定 `(target_id, command_id)` 载荷且零 `workbench` 反向依赖，禁用项/分隔符跳过，多级子菜单 `ArrowRight`/`ArrowLeft` 与逐层 `Escape` 退回，跨目标直接右键切换零旧目标复用，单次会话防重复执行 | `switching_targets_never_reuses_previous_target_and_blocks_double_fire`、`submenu_arrows_and_escape_unwind_strictly_one_level_per_press`、`context_menu_submenu_arrows_escape_stack_target_switch_and_single_invoke` | `advanced_overlays.py`（`2×` 与 `1.25×` 明暗双主题 + Web `#context-menu` 真实交互） |
| **宿主** | **KitHost** | `KitHost` | 挂载于各 `Window.body` 末尾 | 每窗按 `DrawPassId` 自动去重单菜单层 + 单提示层 + 锚定浮层栈与卸载看门狗，弹层超长裁剪滚动与无障碍 `ListBox`/`Option`/`Menu`/`MenuItem`/`Tooltip` 暴露 | `tooltip_flips_at_edges_*`、`tall_select_menu_clips_and_scrolls_*`、`dialog_traps_focus_*`、`popover_four_corners_*`、`context_menu_submenu_*` | `foundation.py`、`forms.py`、`advanced_forms.py`、`overlays.py`、`advanced_overlays.py`、`settings.py` |

---

## 4. 已知限制与后续演进边界（面向 v0.2+）

1. **Button 零容差模式（`--strict`）与非 Button 像素参考图**：
   - `tests/visual/compare.py` 默认回归门禁（`>= 99%` 严格一致、`MAE <= 0.1/255`）持续通过；`--strict` 零容差模式仍如实报告 M0 既有的 `409` / `623` 个边缘单色阶为主残差（源自 CoreText / Slug 亚像素光栅化与 translucent outline 四采样内裁剪差异）。
   - `K-001`..`K-003` 与 `K-005`..`K-012` 通过 `shadcn/ui Base` 计算样式令牌、几何尺寸断言、无障碍语义树与多倍率实测截图目检把关，暂未单列浏览器逐像素 PNG 对比套件。
2. **下拉弹层虚拟化**：
   - `KitHost` 已支持超视口下拉列表（`KitSelect` / `KitComboBox`）的高度夹紧、可视圆角滚动条滑块、`Event::Scroll` 滚轮滚动与键盘上下键/`Home`/`End` 自动滚入可视区；万项级虚拟列表适配将在 `v0.3 B3/B6`（`K-034 VirtualList`）以可选适配接入，防止 `forms` 独开时引入大表格依赖。
3. **跨平台与辅助技术实机签收**：
   - Linux（X11/Wayland）、Windows（Win32/D3D11）图形会话自动化，Safari / Firefox / 移动端浏览器触控软键盘，以及 macOS/Windows 系统输入法候选窗、VoiceOver/NVDA 读屏实机走查保持 `待验证` 状态，待具备对应宿主机环境时按第 2 节命令逐项补齐实测记录。
