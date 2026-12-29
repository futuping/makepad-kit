# Makepad Kit · v0.1 平台与上游兼容矩阵

本文档记录 `makepad-kit` **v0.1**（`K-001`..`K-012` 常驻组件、每窗浮层宿主 `KitHost` 与端到端 `settings` 样例）的上游版本锁定、资源许可、12 组件默认/边界案例覆盖以及**分平台实测与待验证边界**。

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
| **代码与内置资源许可** | 原创代码 `MIT OR Apache-2.0`；`Geist`（`KitText`）`SIL OFL 1.1`；10 个 `Lucide` 图标 `ISC`；`shadcn/ui Base` 视觉参考 `MIT` | 许可证全文随仓保存在 `LICENSE-MIT`、`LICENSE-APACHE`、`crates/kit/resources/fonts/OFL.txt`、`crates/kit/resources/icons/LICENSE-lucide` 与 `tests/visual/LICENSE-shadcn` |

---

## 2. 三桌面与其他平台验证矩阵（分开记录）

v0.1 面向三大桌面平台设计（Apple Silicon / Intel macOS、Linux X11/Wayland、Windows Win32/D3D11）。各平台实际执行证据与未验证边界严格分列如下：

| 平台与图形后端 | 环境声明状态 | 当前状态 | 已执行实测证据（2026-12-28） | 未验证边界与实机复核命令 |
|---|---|---|---|---|
| **macOS 桌面**<br>`aarch64-darwin`（Apple Silicon · Cocoa / Metal） | `flake.nix` 原生锁定 `devShells.aarch64-darwin.default` 与 `checks.aarch64-darwin.stable-toolchain` | **通过**（本机自动化技术验证）<br>**待验证**（系统原生输入法候选窗与 VoiceOver 人工实机走查） | 1. `nix flake check --no-update-lock-file` 通过<br>2. `cargo clippy --workspace --all-targets --locked -- -D warnings` 零警告<br>3. `cargo test --workspace --locked` 18 项单元测试（`model` 3 + `kit` 13 + `gallery` 2）通过<br>4. `tests/visual` 3 项比较器离线锁定测试通过；M0 Button 两套冻结基准精确保持 **`99.693%`**（`132,967 / 133,376`，差 `409`）与 **`99.738%`**（`237,281 / 237,904`，差 `623`）<br>5. `scripts/check-ui` 全部原生窗口场景（`button`、`gallery-full`、`navigation`、`captions`，以及 `foundation`、`forms`、`overlays`、`settings` 的 `2×` 与 `1.25×` 亮/暗双主题）实测渲染、语义树、焦点环与截图目检通过 | 系统级中文拼音候选浮窗实机敲击、macOS VoiceOver 读屏逐控件实机播报需人工走查：<br>`direnv exec . cargo run --locked -p makepad-kit-gallery`<br>`direnv exec . cargo run --manifest-path tests/fixtures/kit-only/Cargo.toml --example settings --locked` |
| **Linux 桌面**<br>`x86_64-linux`（X11 / Wayland · OpenGL / EGL / Vulkan） | `flake.nix` 已声明 `x86_64-linux` 工具链、图形/音频动态库（`libx11`、`libxkbcommon`、`wayland`、`libGL`、`vulkan-loader`、`alsa-lib`）与 `-rpath` | **待验证**（尚未在 Linux 实机图形会话编译与运行） | 仅完成跨平台代码级审查（无平台硬编码路径，编辑快捷键按 `cfg!(target_vendor = "apple")` 区分 `Cmd` 与 `Ctrl`）；**未**在本机 macOS 上交叉编译或运行 X11/Wayland 窗口 | 需在具备活动 X11 或 Wayland 桌面会话的 `x86_64-linux` 机器执行：<br>`nix flake check --no-update-lock-file`<br>`nix develop --command cargo test --workspace --locked`<br>`nix develop --command scripts/check-ui` |
| **Windows 桌面**<br>`x86_64-pc-windows-msvc`（Win32 · Direct3D 11） | 仓库 `flake.nix` 仅面向 macOS 与 Linux；Windows 需使用原生 Rust `1.101.0` MSVC 工具链与 Python 3 + Pillow | **待验证**（尚未在 Windows 实机编译、着色器校验与截图对比） | 仅完成代码级可移植性审查（纯 Rust 模型层、HLSL/Metal/GLSL 共用 Makepad 着色器子集、`Ctrl+Z`/`Ctrl+Shift+Z` 历史快捷键适配）；**未**执行 MSVC 编译、D3D11 着色器编译及 Win32 `125%` DPI 实机窗口测试 | 需在 Windows 10/11 图形桌面会话执行：<br>`cargo test --workspace --locked`<br>`cargo clippy --workspace --all-targets --locked -- -D warnings`<br>`cargo check --manifest-path tests/fixtures/kit-only/Cargo.toml --all-targets --locked`<br>`python scripts/check-ui`（及 NVDA 读屏人工走查） |
| **macOS Intel**<br>`x86_64-darwin` | 未列入当前 `flake.nix` `forSystems` | **待验证** | 未在 Intel Mac 实机执行 | 如需支持，扩展 `flake.nix` `forSystems` 并在实机运行 `scripts/check-ui` |
| **Web 浏览器**<br>`wasm32-unknown-unknown`（单线程 Wasm · WebGL2） | `scripts/build-web` + `.github/workflows/pages.yml`（免 `COOP`/`COEP` 头，复刻 `ui.shadcn.com` 三栏文档与组件门户，自动部署 GitHub Pages：<https://futuping.github.io/makepad-kit/> 与 `/settings.html`） | **通过**（Chromium 实测构建、渲染、ARIA 语义树与交互验证）<br>**待验证**（Safari / Firefox 桌面及移动端虚拟键盘实机走查） | 1. `direnv exec . scripts/build-web` 构建 `makepad-kit-web`（`ui.shadcn.com` 风格三栏文档门户：顶栏 `⌘K` 搜索、半圆主题切换、左侧 15 页导航、预览+带行号代码双层卡片、右侧 `On This Page` 目录）与 `makepad-kit-settings`（直达 `Workspace Settings` Blocks 页）单线程 Release Wasm 包（含 `kit_app_main!` 声明的 4 套 Geist/`KitText` 字体与 10 个 Lucide 图标，零 `$HOME` 路径残留）<br>2. 修复 `KitTextInput` 在 Web 异步字体加载完成后的 `laidout_text` 代次失效重排，以及上游桌面端 `LiveAnnotate`/`ScreenCap`、`makepad_stack_budget` 1 MiB 影子栈与诊断时间戳在 `wasm32-unknown-unknown` 上的兼容适配<br>3. 在 `ego-browser`（Chromium WebGL 2.0）对本机 `/makepad-kit/`、`/makepad-kit/settings/` 及线上 GitHub Pages 进行真实加载、亮/暗主题切换、左侧组件页导航、`⌘K` 搜索模态框、Blocks 表单交互、ARIA DOM 快照与高清截图目检，零 Wasm 崩溃、零 HTTP 4xx/5xx | Safari / Firefox 跨内核字体渲染及手机/平板触控软键盘实机走查：<br>`nix develop --command ./scripts/build-web`<br>或直接访问 <https://futuping.github.io/makepad-kit/> |
| **移动端原生**<br>`iOS` · `Android` | 未配置移动签名与真机自动化门禁（已通过 `kit_app_main!` 声明打包字体清单） | **待验证** | 未执行真机/模拟器编译与触控测试 | 后续里程碑接入安全区、触控手势与移动虚拟键盘验证后再单独评估 |

---

## 3. v0.1 十二组件与 `KitHost` 默认/边界覆盖总表

`apps/gallery/src/story.rs` 的单元测试 `unique_story_ids_and_complete_variant_coverage` 强制校验全部 12 个组件同时具备 `<component>/default` 默认案例与至少 1 个边界案例（共 4 大分组、68 个稳定 Story ID）：

| 编号 | 组件 | 公开模板 (`mod.kit.*`) | 默认 Story ID | Gallery 边界 Story ID | 无头单测 (`crates/kit` & `model`) | 原生多倍率场景 (`2×` & `1.25×`) |
|---|---|---|---|---|---|---|
| **K-001** | **Label** | `KitLabel`、`KitLabelMuted`、`KitLabelCaption`、`KitLabelTitle` | `label/default` | `label/muted`、`label/caption`、`label/title`、`label/baseline`（英/中/混排/空串同基线）、`label/ellipsis`（单行省略保完整读屏名） | `label_baselines_align_across_scripts_and_ellipsis_keeps_full_name` | `button.py`、`foundation.py`、`settings.py`（底栏单行省略保完整提交快照） |
| **K-002** | **Icon** | `KitIconXs`、`KitIconSm`、`KitIcon`、`KitIconLg`、`KitIconMuted` 及 `mod.kit.icons.*` | `icon/default` | `icon/muted`、`icon/xs`、`icon/sm`、`icon/lg`、`icon/named`（具名 `Role::Image`）、`icon/missing`（缺失 SVG 斜线占位框） | `decorative_icons_hide_named_icons_expose_image_and_missing_keeps_slot` | `button.py`、`foundation.py`、`settings.py`（装饰图标隐藏 + 同步状态图标动态更新 `a11y_name`） |
| **K-003** | **Divider** | `KitDivider`、`KitDividerVertical` | `divider/default` | `divider/labelled`（`OR · 或` 双段带标题）、`divider/vertical`（纵向像素吸附细线） | `dividers_and_icon_buttons_preserve_semantics_and_navigation_prototype` | `button.py`、`foundation.py`、`overlays.py`、`settings.py`（`2×` 与 `1.25×` 连续不断裂） |
| **K-004** | **Button** | `KitButton` + `Secondary`/`Outline`/`Ghost`/`Destructive`/`Link` + `Xs`/`Sm`/`Lg` | `button/default` | `button/secondary`、`button/outline`、`button/ghost`、`button/destructive`、`button/link`、`button/xs`、`button/sm`、`button/md`、`button/lg`、`button/disabled` | `templates_are_unique_and_namespaced`、`theme_reload_preserves_runtime_flags_and_kit_button_navigation_recognition` | `button.py` + `tests/visual/compare.py`（`99.693%` / `99.738%` 冻结基准）、`navigation.py`、`settings.py` |
| **K-005** | **IconButton** | `KitIconButton` + `Secondary`/`Outline`/`Ghost`/`Destructive` + `Xs`/`Sm`/`Lg` | `icon-button/default` | `icon-button/secondary`、`outline`、`ghost`、`destructive`、`xs`、`sm`、`md`、`lg`、`icon-button/tipped`（带提示不覆盖 `a11y_name`）、`icon-button/disabled` | `dividers_and_icon_buttons_preserve_semantics_and_navigation_prototype` | `button.py`、`foundation.py`、`overlays.py`、`settings.py`（复制 ID / 主题切换按钮点击后不残留焦点提示） |
| **K-006** | **TextInput** | `KitTextInputSm`、`KitTextInput`、`KitTextInputLg` | `text-input/default` | `text-input/sm`、`text-input/lg`、`text-input/invalid`、`text-input/read-only`、`text-input/disabled` | `text_input_ime_enter_does_not_submit_and_external_write_preserves_selection_and_undo`、`theme_reload_preserves_runtime_flags_*` | `button.py`、`forms.py`、`settings.py`（只读 Workspace ID 免疫编辑输入） |
| **K-007** | **CheckBox** | `KitCheckBox` | `check-box/default` | `check-box/checked`、`check-box/mixed`（三态）、`check-box/controlled`（受控回退）、`check-box/disabled` | `check_box_and_switch_expose_toggle_semantics_space_activation_and_controlled_rollback`、`theme_reload_preserves_runtime_flags_*` | `button.py`、`forms.py`、`settings.py`（父子三态联动与放弃更改精确回退 `Mixed`） |
| **K-008** | **Switch** | `KitSwitch`、`KitSwitchSm` | `switch/default` | `switch/checked`（`label_before: true` 右对齐胶囊）、`switch/sm`、`switch/controlled`（受控拒绝）、`switch/disabled` | `check_box_and_switch_expose_toggle_semantics_space_activation_and_controlled_rollback`、`long_tooltip_wraps_*` | `button.py`、`forms.py`、`settings.py`（未勾选 SSO 前受控拒绝开启硬件 2FA 且零回声） |
| **K-009** | **Field** | `KitField` | `field/default` | `field/required`（受控规范化）、`field/error`（长中文错误换行不挤压 32px 输入框）、`field/disabled` | `field_associates_label_required_and_multiline_error_without_shrinking_input`、`dialog_with_field_and_stacked_modals_*` | `button.py`、`forms.py`、`settings.py`（必填校验阻断保存、聚焦首个错误字段、脏态/错误态跨亮暗重载保留） |
| **K-010** | **Select** | `KitSelect`、`KitSelectSm` | `select/default` | `select/reorder`（选项重排保稳定 ID）、`select/sm`、`select/invalid`、`select/disabled` | `select_preserves_stable_id_on_reorder_rejects_disabled_commits_and_cancels_on_escape`、`tall_select_menu_clips_and_scrolls_and_grandfathered_rollback_stays_echo_free` | `button.py`、`overlays.py`、`settings.py`（禁用项不可手动提交，取消时通过 `restore_selected_id` 无回声回退至存量禁用项 `eu-legacy`） |
| **K-011** | **Tooltip** | `KitTooltip`（`KitTooltipSide.{Top, Bottom, Left, Right}`） | `tooltip/default` | `tooltip/bottom`（底边上翻）、`tooltip/side`（侧边翻转/内推）、`icon-button/tipped` | `tooltip_flips_at_edges_shows_on_hover_or_focus_and_hides_when_anchor_disappears`、`long_tooltip_wraps_within_max_width_and_pointer_click_does_not_stick_focus_tooltip` | `button.py`、`foundation.py`、`overlays.py`、`settings.py` |
| **K-012** | **Dialog** | `KitDialog` | `dialog/default` | `dialog/destructive`（危险确认模态框） | `dialog_traps_focus_unwinds_select_menu_before_dialog_on_escape_and_blocks_click_through`、`dialog_with_field_and_stacked_modals_focuses_real_nav_stop_and_unwinds_one_level_per_escape` | `button.py`、`overlays.py`、`settings.py`（模态内鼠标点选 `KitSelect`、双层 `Esc`、`Keep editing`、`×`、遮罩点击均绝不篡改已提交业务值） |
| **宿主** | **KitHost** | `KitHost` | 挂载于各 `Window.body` 末尾 | 每窗按 `DrawPassId` 自动去重单菜单层 + 单提示层，弹层超长裁剪滚动与无障碍 `ListBox`/`Option`/`Tooltip` 暴露 | `tooltip_flips_at_edges_*`、`tall_select_menu_clips_and_scrolls_*`、`dialog_traps_focus_*` | `button.py`、`foundation.py`、`forms.py`、`overlays.py`、`settings.py` |

---

## 4. 已知限制与后续演进边界（面向 v0.2+）

1. **Button 零容差模式（`--strict`）与非 Button 像素参考图**：
   - `tests/visual/compare.py` 默认回归门禁（`>= 99%` 严格一致、`MAE <= 0.1/255`）持续通过；`--strict` 零容差模式仍如实报告 M0 既有的 `409` / `623` 个边缘单色阶为主残差（源自 CoreText / Slug 亚像素光栅化与 translucent outline 四采样内裁剪差异）。
   - `K-001`..`K-003` 与 `K-005`..`K-012` 通过 `shadcn/ui Base` 计算样式令牌、几何尺寸断言、无障碍语义树与多倍率实测截图目检把关，暂未单列浏览器逐像素 PNG 对比套件。
2. **下拉弹层滚动指示与虚拟化**：
   - `KitHost` 已支持超视口下拉列表的高度夹紧、`Event::Scroll` 滚轮滚动与键盘上下键/`Home`/`End` 自动滚入可视区，但尚未绘制可视滚动条滑块或接入万项级虚拟列表（将在 `v0.2 K-019 ComboBox` / `v0.3 K-034 VirtualList` 演进）。
3. **跨平台与辅助技术实机签收**：
   - Linux（X11/Wayland）、Windows（Win32/D3D11）图形会话自动化，Safari / Firefox / 移动端浏览器触控软键盘，以及 macOS/Windows 系统输入法候选窗、VoiceOver/NVDA 读屏实机走查保持 `待验证` 状态，待具备对应宿主机环境时按第 2 节命令逐项补齐实测记录。
