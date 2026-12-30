# Makepad Kit 版本演进、两轮升级演练与迁移指南 (`docs/migration.md`)

本指南对应 [HANDOFF.md](../HANDOFF.md) 第 13 节 `R1` 工作包：基于三个真实存在的历史 Git 快照 **`A` (`ad5fe82` · v0.1)** → **`B` (`22f0349` · v0.3)** → **`C` (`HEAD` · v0.5 + Q + X1–X3)**，完整记录两轮外部消费工程状态保存、升级、数据迁移、重启与回退演练，以及前后的 Rust 类型、`prelude`、DSL 名称与属性、插槽、`Action` 语义、Cargo 特性、主题令牌、静态资源与持久化格式变化。

---

## 1. 三个实测快照与演练范围

| 快照代号 | 真实 Git 提交 | 对应里程碑 | 组件覆盖与特性范围 |
|---|---|---|---|
| **Snapshot `A`** | `ad5fe82`（同源 `0492647` / `26af2ed`） | `v0.1` 常驻基线 | 12 项常驻组件（`K-001`..`K-012`）+ `KitHost`，`default = []`，无可选特性 |
| **Snapshot `B`** | `22f0349` | `v0.2` + `v0.3` 收官（`B6`） | 累计 40 项组件，新增 `forms`、`overlays`、`feedback`、`workbench`、`data`、`dock`（`DockState` `schema: 1` JSON 持久化） |
| **Snapshot `C`** | 当前 `main`（`fec512f` 及后续 `R1`/`R2`） | `v0.4` + `v0.5` + `X1–X3` + `Q` | 全部 56 项计划组件 + 8 项默认关闭的 `candidates` 隔离实验，新增 `graph`（实验）、`inspector`、`rich-text`、`adaptive`、`pickers`、`dropzone` |

> **核心兼容性事实**：从 `A` (`ad5fe82`) 到 `B` (`22f0349`) 再到 `C`，**12 项常驻组件、`KitHost`、`kit_app_main!`、`KIT_FONT_ASSETS` 及既有 `mod.kit.palette` 语义色保持 100% 向后兼容（零破坏性删除或重命名）**；默认 `default = []` 构建始终不拉入可选工作台、数据网格、图画布或候选实验依赖。

---

## 2. 更新前后完整接口与资产对照表 (`A -> B` 与 `B -> C`)

### 2.1 导入路径、注册顺序与打包宏（三代恒定）

- **应用根导入**：`pub use makepad_kit::makepad_widgets;` + `use makepad_kit::prelude::*;` + `kit_app_main!(App);`
- **`AppMain::script_mod` 注册顺序**：`makepad_widgets::script_mod(vm)` → `makepad_kit::script_mod(vm)` → `self::script_mod(vm)`
- **DSL 命名空间与窗口浮层宿主**：`use mod.kit.*`，每个 `Window` 的 `body` 末尾挂载唯一 `host := KitHost{}`。

### 2.2 Cargo 特性变化

| 演进轮次 | 原特性集 | 新增可选特性（`default = []` 不变） | 依赖传递说明 |
|---|---|---|---|
| **`A -> B`** | `default = []` | `forms`, `overlays`, `feedback`, `workbench`, `data`, `dock` | `dock` 自动启用 `workbench`；`forms` 独开即可使用万项虚拟窗口 `KitComboBox`（不强制依赖 `data`） |
| **`B -> C`** | 上述 6 项 | `graph`（实验）, `inspector`, `rich-text`, `adaptive`, `pickers`, `dropzone`, `candidates`（候选实验） | `inspector` 自动启用 `forms` + `workbench`；`graph` 与 `candidates` 默认关闭，最小消费者零图引擎/零候选符号 |

### 2.3 Rust 类型、`prelude`、DSL 模板、部件插槽与 `Action` 语义对照

| 维度 | Snapshot `A` (`ad5fe82`) | Snapshot `B` (`22f0349`) 变更与新增 | Snapshot `C` (`HEAD`) 变更与新增 |
|---|---|---|---|
| **常驻 Rust `Ref` / `prelude`** | `KitLabel`, `KitIcon`, `KitDivider`, `ButtonRef`, `KitTextInputRef`, `KitCheckBoxRef`, `KitSwitchRef`, `KitFieldRef`, `KitSelectRef`, `KitTooltipRef`, `KitDialogRef`, `KitHostRef` | 全部保留；按特性在 `prelude` 条件导出 `KitTextAreaRef`、`KitPasswordInputRef`、`KitNumberInputRef`、`KitRadioGroupRef`、`KitSliderRef`、`KitSearchInputRef`、`KitComboBoxRef`、`KitFormRef`、`KitPopoverRef`、`KitContextMenuRef`、`KitToastRef`、`KitAlertRef`、`KitBadgeRef`、`KitProgressRef`、`KitEmptyStateRef`、`CommandRegistry`、`KitToolbarRef`、`KitTabsRef`、`KitSidebarRef`、`KitSplitPaneRef`、`KitCommandPaletteRef`、`KitShortcutRecorderRef`、`KitBreadcrumbRef`、`KitVirtualListRef`、`KitTreeViewRef`、`KitTableRef`、`KitDataGridRef`、`KitPaginationRef`、`KitDockLayoutRef`/`DockState` | 全部保留；按特性新增 `KitCanvasViewportRef`、`KitNodeGraphRef`、`KitMiniMapRef`、`KitGraphControlsRef`（`graph`），`KitInlineRenameRef`（`workbench`），`KitPropertyGridRef`、`KitInspectorPanelRef`（`inspector`），`KitMarkdownViewRef`（`rich-text`），`KitDrawerRef`、`KitNavigationStackRef`（`adaptive`），`KitDatePickerRef`、`KitTimePickerRef`、`KitColorPickerRef`、`KitTagInputRef`（`pickers`），`KitSkeletonRef`/`KitSkeletonRegionRef`（`feedback`），`KitFileDropRef`（`dropzone`），以及宿主持有纯状态机 `GraphStudioWorkspace`、`AdaptiveWorkspaceModel` |
| **DSL 模板与属性** | `KitButton*`, `KitIconButton*`, `KitLabel*`, `KitIcon*`, `KitDivider*`, `KitTextInput*` (`empty_text`), `KitField` (`label`, `required`, `description`, `error`), `KitCheckBox`, `KitSwitch` (`label_before`), `KitSelect*`, `KitTooltip` (`placement`), `KitDialog` (`confirm_text`, `cancel_text`) | 常驻模板与属性零破坏；新增 28 个 `Kit*` 模板 | 常驻与 `B` 模板零破坏；`NavigationStackState::set_registered_routes` 在自定义 `page_0_key` 时自动同步根路由键；新增 16 个计划 `Kit*` 模板（累计 56 项组件） |
| **部件插槽 (`Slots`)** | `KitField.input`, `KitDialog.card.body` | `KitDialog` 内部改用 `card_direct_child` 精确直属子节点查找避免深层重名冲突；新增 `KitPopover.content`、`KitForm.body`、`KitDockLayout.panel_0..panel_5`（`Event::Startup` 首帧前即可通过 `ids!(...)` 访问） | 新增 `KitDrawer.sheet.body`、`KitSkeletonRegion.{skeleton_slot, content_slot}`、`KitFileDrop.drop_box.nested_slot`（采用 `own_child` 直属槽位隔离，外层落点绝不污染嵌套内层 `reject_lbl`） |
| **`Action` 与零回声语义** | 单次用户动作产生单次意图；`set_text` / `set_checked` / `set_selected_id` / `restore_selected_id` 零 `Changed` 回声（`Echoes: 0`） | 延续零回声契约：`KitSlider` 连续移动发 `Preview`、松手仅 `1` 次 `Commit`；工具栏/右键菜单/命令面板/快捷键统一发出 `CommandInvoke(command_id, target_id, window_id)`；跨系统窗口 `sweep_lock` 与 `Escape` 按窗口隔离 | 延续零回声契约：`KitNodeGraph` 100 次拖动仅 `1` 次 `GraphMoveCommit`；`KitFileDrop` 拖放与按钮选择器共用 `FileIntakeIntent`；`pass_id_for_area` 沿 `codeflow_parent_id` 回溯 `Overlay` 子 `DrawList`，且 `KitDialog`/`KitDrawer` 校验 `window_receives_keys` 并向内层打开的 `Picker` 弹层按层让渡 `Escape` |
| **主题令牌 (`mod.kit.palette`)** | `surface`, `foreground`, `muted`, `border`, `separator`, `ring`, `halo`, `primary*`, `secondary*`, `outline*`, `input_*`, `selection*`, `invalid_stroke`, `switch_*`, `popover*`, `tooltip_*`, `scrim`, `destructive*` | 全部保留；新增 `card`, `card_stroke`, `info_{ink,bg,stroke}`, `success_{ink,bg,stroke}`, `warning_{ink,bg,stroke}` 及 `mod.kit.{regular,medium,semibold}` 的 `symbols` 字体回退 | 与 `B` **100% 一致**（零删改） |
| **静态资源 (`KIT_FONT_ASSETS` & `mod.kit.icons`)** | 4 套字体（`Geist-Regular/Medium/SemiBold.ttf` + `KitText-Medium.ttf`）；10 枚 Lucide 图标（`plus`, `check`, `chevron_down`, `chevron_right`, `search`, `settings`, `trash`, `close`, `copy`, `info`） | 4 套字体不变；图标扩充至 **23 枚**（新增 `minus`, `chevron_left`, `ellipsis`, `arrow_up_down`, `file`, `folder`, `folder_open`, `panel_left`, `circle_check`, `triangle_alert`, `circle_alert`, `eye`, `eye_off`） | 4 套字体不变；图标扩充至 **29 枚**（新增 `maximize`, `scan`, `rotate_ccw`, `calendar`, `clock`, `upload`） |
| **持久化格式** | 应用自有键值/业务快照（`SelectOption::id` 稳定键，含已禁用历史值 `eu-legacy`） | 新增 `DockState` JSON **`schema: 1`**（仅持久化面板稳定键、`axis`、`ratio` 与 `active`，严禁持久化 `WidgetRef`/`Area`/PID/行号；支持旧 `schema: 0` 迁移与缺失插件降级恢复） | `DockState` 保持 `schema: 1` 双向兼容；新增 `GraphStudioWorkspace::canonical_serialize` 与自适应草稿稳定 `entity_id` / 路由栈锚点恢复协议 |

---

## 3. 两轮真实快照升级与回退演练记录 (`A -> B` & `B -> C`)

在 `$TMPDIR` 隔离工作树中检出真实历史提交 `ad5fe82`（`A`）、`22f0349`（`B`）与当前工作区（`C`），对独立持锁消费者按“旧版运行落盘 → 升级依赖与代码 → 迁移状态 → 重启验证 → 导出/回退旧版运行”完整执行两轮演练（持久化回归亦已固化于 [tests/consumers/lite-settings](../tests/consumers/lite-settings/src/main.rs) 与 [tests/consumers/studio-workspace](../tests/consumers/studio-workspace/src/main.rs)）。

### 第一轮演练：`A` (`ad5fe82` · v0.1) → `B` (`22f0349` · v0.3)

1. **旧版运行保存状态（`A`）**：仅依赖常驻 `makepad-kit`（`default-features = false`），校验 `KIT_FONT_ASSETS.len() == 4`，通过 `restore_selected_id(cx, "eu-legacy")` 写入并保存 `schema=1` 快照（`slug=acme-v1`, `region=eu-legacy`, `daily_backups=true`）。
2. **需手改的文件（`A -> B`）**：
   - `Cargo.toml`：若仅使用常驻 12 组件，**无需修改任何代码或配置**即可直接编译运行；若接入 `v0.2`/`v0.3` 新控件，在 `makepad-kit` 依赖中按需开启特性：
     ```toml
     # Before (Snapshot A · v0.1)
     makepad-kit = { git = "https://github.com/futuping/makepad-kit.git", rev = "ad5fe82...", default-features = false }

     # After (Snapshot B · v0.3 — enable only the families your app uses)
     makepad-kit = { git = "https://github.com/futuping/makepad-kit.git", rev = "22f0349...", default-features = false, features = ["forms", "feedback", "dock"] }
     ```
   - `src/main.rs`：读取旧 `schema=1` 快照时为新增 `quota_gb` 填充默认值，并用 `capture_actions` 验证 `restore_selected_id("eu-legacy")` + `set_value(Some(512.0))` 产生 **`0` 条回声 Action**，同时用 `DockState::to_json_pretty()` 落盘 `schema: 1` 布局（含插件面板 `profiler_plugin`）。
3. **重启与回退验证**：`B` 二进制重启加载 `schema=2` 与 `DockState`（`!rep.degraded`）；导出 `schema=1` 回退文件切回 `A` (`ad5fe82`) 二进制仍能无损恢复 `eu-legacy`。

### 第二轮演练：`B` (`22f0349` · v0.3) → `C` (`HEAD` · v0.5 + Q)

1. **需手改的文件（`B -> C`）**：
   - `Cargo.toml`：保持原有 `forms`/`feedback`/`dock` 的消费者**零源码改动直接兼容**；如需接入图画布、自适应抽屉、日期/颜色选择器与文件导入，按需追加特性：
     ```toml
     # After (Snapshot C · v0.5)
     makepad-kit = { path = "../makepad-kit/crates/kit", default-features = false, features = [
         "forms", "feedback", "dock", "graph", "adaptive", "pickers", "dropzone"
     ] }
     ```
   - `src/main.rs`（最短迁移与缺失插件恢复示例）：
     ```rust
     // Load a v0.3 (Snapshot B) Dock layout after uninstalling `profiler_plugin` in v0.5 (Snapshot C):
     let mut dock = DockState::new(
         vec![
             DockPanelSpec::new("files", "Explorer"),
             DockPanelSpec::new("editor", "Workspace").pinned_primary(),
         ],
         "editor",
         DockNode::tabs(vec!["editor"], "editor"),
     );
     let report = dock.restore_from_json(&saved_v03_dock_json);
     // Stage 3..6 automatically strips `profiler_plugin`, keeps `editor` visible, and preserves raw JSON:
     assert!(report.missing_panels.contains(&"profiler_plugin".to_owned()));
     ```
2. **重启与回退验证**：`C` 迁移后落盘清洗后的 `schema: 1` Dock JSON 与 `schema=3`（含 `record_id=R812`），二次重启 `rep.degraded == false`；将该清洗后的 `schema: 1` Dock JSON 回退交由 `B` (`22f0349`) 二进制加载同样 `rep.degraded == false` 一次通过。
