# Makepad Kit 项目级 Agent 规范与经验手册 (AGENTS.md)

本文件提炼自 `makepad-kit` 从 M0 → v0.1 全量 12 组件收官、WebAssembly/WebGL2 构建与 GitHub Pages 部署、`ui.shadcn.com` 三栏门户复刻、焦点与浮层像素级对齐及中英文滑动多选性能优化的完整会话历史。在仓库内执行任何任务时，本文件与全局 `~/.nix/nix-darwin/dotfiles/agents/AGENTS.md` 共同作为常驻硬约束生效。

---

## 1. 用户核心诉求与质量红线

1. **像素级与交互级 `shadcn/ui Base` 完全一致（硬门禁 `>= 99.5%`）**
   - 所有组件的样式、字号、字重、圆角、1px 描边、内外边距、阴影（如 `Select` 弹层 `shadow-md`）、底栏托盘（如 `Dialog` 的 `bg-muted/50 border-t`）、指示箭头（如 `Tooltip` 的 `45°` 圆角菱形 SDF 并集）、过渡动效（如 `Switch` `140ms` 滑块过渡、`Tooltip`/`Select` `100ms` 展开淡入）及焦点可见性（`:focus-visible`）均须严格对齐官方 `ui.shadcn.com/docs/components/base/*`（`base-nova`），不得凭主观近似简化。
   - **M0 Button 冻结像素基准不可退化**：14 框精确一致率须保持 **`99.693%`**（`132,967 / 133,376`），22 框精确一致率须保持 **`99.738%`**（`237,281 / 237,904`）。**严禁**替换 `tests/visual/shadcn-base.png`、`tests/visual/shadcn-captions.png`，严禁放宽 `tests/visual/compare.py` 阈值，严禁改动 `tests/fixtures/kit-only/examples/navigation/main.rs` 与 `examples/captions.rs` 的 M0 按钮采样坐标。
2. **原生桌面库 + 唯一 Web（Wasm/WebGL2）展示门户双端同源与全球免配置访问**
   - 旧独立桌面画廊已按用户决策在 `26af2ed` 永久退役（严禁恢复）；统一维护完整复刻 `ui.shadcn.com` 的三栏文档与 Blocks 交互门户（`apps/gallery/src/web_shell/`，入口 `makepad-kit-web` 与 `makepad-kit-settings`），同时保留原生组件库能力、多倍率 `makepad-remote` 桌面窗口回归与独立外部消费者 `tests/fixtures/kit-only`。
   - Web 产物由 `scripts/build-web` 编译为单线程 Wasm（`--no-threads`，无需 `COOP`/`COEP` `SharedArrayBuffer` 响应头），可直接托管于 GitHub Pages（<https://futuping.github.io/makepad-kit/> 与 `/settings.html`）。
   - **远端推送边界**：仅在用户明确指示部署/上线/推送时执行 `git push origin main`，推送后必须等待 `.github/workflows/pages.yml` 成功并用 `ego-browser` 验收线上真实页面；纯本地开发或未获推送指示时只做本地验证与提交。
3. **中英文（CJK + Latin + Emoji）输入与交互的一等体验**
   - 文本输入与多选在纯中文、纯英文、中英混排、多码点 ZWJ Emoji、密码遮罩、只读复制与单行超长水平溢出场景下，必须保证 **60/120fps 实时跟手无延迟**（Web 实测 `p95 < 3ms`）与 **亚像素字形中点/词边界精准命中**，并保护中文 IME 预编辑态回车落词不误提交表单。
4. **独立谨慎闭环与强制收尾对抗性自省（`不要遗漏边界情况，不要埋下bug！最后还要反思有没有可能犯错？！`）**
   - 不以“首个切片跑通”或“最小 diff”充当完成；视觉改动必须用 `read_file` 打开渲染截图（含局部放大裁剪图）逐像素目检，绝不仅凭退出码或语义树文本报通过。
   - 交付前必须逐行审视 `git diff` 做**对抗性反思**：主动推敲浮层遮挡/点击穿透、坐标空间偏移、主题重载状态丢失、UTF-8/字素簇边界、焦点环死锁、窗口失焦/越界释放等极端路径。
   - 严守证据诚实原则：如实在 `docs/compatibility.md` 分列已实机执行的平台证据（如 `aarch64-darwin` 原生、`wasm32-unknown-unknown` Chromium WebGL2）与待验证项（Linux/Windows 原生桌面、Safari/Firefox、移动端软键盘、OS 读屏器与原生拼音候选浮窗），未实测绝不标“通过”。

---

## 2. 架构约束与环境铁律

1. **工具链与路径卫生**
   - 所有编译、测试、脚本与一次性命令必须通过 Nix 执行（优先 `direnv exec . <cmd>` 或 `nix develop --command <cmd>`；临时外部工具用 `nix shell --inputs-from "$HOME/.nix/nix-darwin" --no-update-lock-file ...`）。禁止使用 `rustup`、`brew`、全局 `pip`/`npm` 或 `nix-rebuild`。
   - **零用户路径硬编码**：严禁在源码、脚本、`ego-browser` 脚本、Shell 命令、提交说明或对话回复中出现 `/Users/<username>/`；文档使用 `~` 或仓库相对路径，Shell 使用 `"$HOME/..."`，Node.js 使用 `os.homedir()`。
2. **上游版本与 Rust 语言版本**
   - Makepad 锁定于 `rev = "15cf31c3a0f67f762acf7c382b8322554b6415d3"`（`default-features = false`），不得修改 `~/.cargo/git/checkouts` 下的上游源码。
   - Workspace 使用 **`edition = "2021"`**：**禁止使用 Rust 2024 的 `let` chains**（如 `if cond && let Some(x) = ...` 会编译失败，须写成嵌套 `if let`）。
   - 主工作区与独立消费者 `tests/fixtures/kit-only` 各自独立维护 `Cargo.lock`；修改 `makepad-kit` 公开模板或 Rust API 时必须同步验证 `kit-only`。
3. **模块职责、注册顺序与无回声受控契约**
   - `crates/model`（`makepad-kit-model`）：`#![forbid(unsafe_code)]`，存放纯度量、变体、选项稳定 ID 与状态机算法，严禁引入 GUI、I/O 或计时器依赖。
   - `crates/kit`（`makepad-kit`）：视觉组件只读 `mod.kit.palette` 语义色，内置图标挂在 `mod.kit.icons.*`；应用根须声明 `pub use makepad_kit::makepad_widgets;` 并使用 `kit_app_main!(App);`（确保 Web/移动端打包全部 4 套 `Geist`/`KitText` `.ttf` 字体）。
   - `AppMain::script_mod` 每次执行与重载的注册顺序固定为：`makepad_widgets::script_mod(vm)` → `makepad_kit::script_mod(vm)` → 应用自身脚本；每个 `Window` 的 `body` 末尾固定挂载唯一一个 `host := KitHost{}` 统一承载单菜单层与单提示层。
   - **零回声与取消零副作用**：所有程序化设值与回退接口（`set_text`/`sync_external_text`、`set_checked`/`set_state`、`set_options`/`set_selected_id`/`restore_selected_id`）不得触发用户 `Changed` 动作（`Echoes: 0`）；表单取消、`Esc`、右上角关闭、遮罩点击及校验失败绝不修改已提交业务快照。

---

## 3. 历史踩坑实录：错误根因与标准解法

### 3.1 Makepad 布局、默认裁剪、文字对齐与坐标空间陷阱

| 历史问题 / 报错现象 | 真实根因 | 标准解决方案 |
|---|---|---|
| **圆角胶囊/下拉框四角出现灰色直角三角残影**（侧边栏点击项、聚焦 `KitSelect`） | Makepad `Layout`（含 `View`、`RoundedView` 及自定义组件 `#[layout]`）默认 **`clip_x: true, clip_y: true`**。着色器向 `[-3 .. size+3]` 扩展绘制 `3px` 圆角焦点光晕时，控件自身 `[0 .. size]` 裁剪框切掉了四条直边外的光晕，仅剩圆角弧外与直角框之间的 4 个灰色三角。 | 凡带外扩光晕/外阴影的控件（`KitSelect`、`KitTextInput`、`WebNavButton` 等），外层 `Layout` 必须设 `clip_x: false, clip_y: false`。 |
| **圆角输入框底边描边或 `3px` 外阴影被水平一刀切平**（`KitDialog` 底部输入框） | `KitDialog` 的 `body` 为纵向滚动区（`clip_y: true`）且 `padding: 0`，紧贴底边的子控件外扩 `3px` 光晕越过 `body` 下沿被截断；紧凑 `View` 包装层同理。 | 非滚动布局容器统一使用 `FlowView = View{ clip_x: false clip_y: false }`；纵向滚动区（如 `KitDialog.body`）设置 `padding: Inset{top: 4.0 bottom: 4.0}` + `margin: Inset{top: -4.0 bottom: -4.0}`，保持原间距不变的同时留出 `4px` 光晕余量。 |
| **`Dialog` 内 `Select` 弹层选项文字偏上、与右侧 `✓` 不居中** | Makepad `Turtle` 在 `Flow::Right { wrap: true }`（`Flow::right_wrap()`）中将文本行作为 `RowAlignRole::Anchor` 钉在 `row_top (y = 0)`，导致固定 `28px` 行高的 `align.y = 0.5` 失效。 | 文本设 `ink_centered: false`，用 `DrawText::layout(..., Some(max_w), false, ...)` 显式单行测量后设置 `padding.top = ((row_h - text_h) * 0.5).max(0.0)` + `draw_walk_laidout`。同理，`Flow::Down` 下 `DrawText` 默认不折行，多行 `KitTooltip` 必须用 `DrawText::layout(..., Some(max_w), true, ...)`。 |
| **光标移到 `Top` 按钮时 `Tooltip` 先在顶部出现，下一帧瞬间闪到左侧** | 主三栏容器为 `height: Fill`（走 `DeferWalk`，晚于 `0×0` 的 `KitHost`）；`KitTooltip::draw_walk` 在父级 `align.x = 0.5` 容器执行 `end_turtle()` 居中平移**之前**把未居中的左侧坐标写进了 `anchor_rect`，第 2 帧动画重绘即跳到左侧；且带裁剪 `DrawList` 中 `Area::rect(cx)` 不含 `view_shift`。 | 禁止在 `draw_walk` 半途用未闭合 turtle 的坐标覆盖 `anchor_rect`，仅调 `KitHost::refresh_tooltip_area` 刷新 `Area`，由 `KitHost` 在整帧布局闭合后结合 `rect_union` + `draw_list_uniforms.view_shift` 统一解析真实屏幕坐标。 |
| **不可在居中/滚动容器内的子控件（如 `KitTextInput`）上加 `DrawList2d` (`new_batch: true`)** | 父级 `View` 的 `Align` 居中平移与 `scroll` 仅平移父自身 `DrawList` 内的 `AlignEntry` 顶点，不会递归平移子 `DrawList`，会导致子控件脱节错位。 | 保持常规内联绘制，通过按字符中点去重重绘与合并帧事件保证性能，不在叶子表单控件上新建子 `DrawList2d`。 |
| **`KitSwitch{ width: Fill, label_before: true }` 右侧胶囊冲出卡片右内边距 `24px`** | `cx.defer_walk_turtle(walk)` 仅对 `Size::Fill` 生效，传入 `Size::Fixed` 胶囊会直接返回 `None`。 | 先 `defer_walk_turtle(Walk::fill_fit())` 预留左侧弹性标签槽，再绘制固定宽胶囊，最后在回填闭包内绘制标签。 |
| **`E0609: no field ink_centered on TextStyle` & `1.25×` 分隔线断裂** | `ink_centered` 是 `Label` 组件的字段而非 `DrawText`/`TextStyle` 字段；`1px` 细线在分数 DPI 下易落入半像素导致断线。 | 仅在 `Label`/`DrawText` 自身属性层设置 `ink_centered: false`；`KitDivider` 顶点着色器按 `max(1.0, round(thickness * dpi)) / dpi` 对齐整数设备像素；内置 `24×24` Lucide SVG 保留透明 `<rect width="24" height="24" fill="none" stroke="none"/>` 防止 `DrawSvg` 紧缩内容包围盒。 |

### 3.2 `:focus-visible`、焦点陷阱、模态框与浮层 `sweep_lock` 陷阱

1. **鼠标点击出现多余焦点光晕（`:focus` vs `:focus-visible`）**
   - 官方 `shadcn/ui Base` 使用 `:focus-visible`：鼠标点击 `Button`、`IconButton`、`CheckBox`、`Switch`、`Select` 及导航项**不显示** `3px` 外光晕（`KitSelect` 展开菜单时也不得强制叠加 `expanded` 光晕）；仅键盘 `Tab` 聚焦上述控件，或点击/聚焦文本输入框（`KitTextInput`/`KitField`）时才渲染 `3px` 焦点环。统一通过 `crates/kit/src/navigation.rs` 的全局键盘/指针模态标志判定。
2. **`KitDialog` 首节点为 `KitField` / `KitDivider` / `KitTooltip` 时导致 `Tab` 死锁**
   - 上游 `Widget::is_interactive()` 默认返回 `true`，而 `NavControl` 要求当前 `cx.key_focus()` 必须命中已注册的 `NavStop`，一旦焦点落到非停靠容器 `Area`，`Tab`/`Shift+Tab` 永久早退失效。
   - **规范**：包装容器重写 `is_interactive() -> false`；`KitDialog` 开启时严格从 `CxDraw::nav_scope_stops(cx, draw_list_id)`（剔除 `navigation::unavailable_area_for`）中选取初始焦点，无可用停靠点时设 `Area::Empty`。
3. **`KitDialog` 声明在触发按钮之前时的 `RefCell` 重入崩溃与焦点恢复偏移**
   - 在 `KitDialog` 已 `borrow_mut()` 时查询 `tree.is_empty()` 或遍历 `WidgetTree` 会二次借用自身触发 `RefCell already mutably borrowed`；且弹窗重绘会改变后续兄弟控件的 `draw_item_id`。
   - **规范**：必须在 `KitDialogRef::open` 调用 `self.borrow_mut()` **之前**捕获触发控件 `WidgetWeakRef`（使用 `try_widget_uid()`），关闭时用弱引用配合 `refresh_area_after_redraws` 恢复焦点；隐藏或 `Drop` 时用 `alive_token` 自动清理模态栈顶与遮罩锁。
4. **模态框内点选 `KitSelect` 被遮罩拦截 & 浮层点击误清空下层 `KitTextInput` 选区**
   - `KitDialog` 遮罩与 `KitHost` 菜单背景均基于 `cx.sweep_lock` 拦截事件（不会提前标记 `MouseDownEvent.handled`）。
   - **规范**：`KitHost` 必须保持菜单 `backdrop_area` 锁在栈顶并用 `event.hits_with_sweep_area(cx, backdrop_area, backdrop_area)` 命中选项，防止底层 `KitDialog` 遮罩锁反客为主；同时 `KitTextInput` 在处理 `MouseDown` 前必须检查 `cx.sweep_lock_area().is_none()`（未实际捕获手指则恢复原选区），Web `a11y.js` 的 `focusTextAtPoint` 在存在打开的 `listbox` 时直接返回、存在 `modal` 时只匹配顶层模态框内部输入框。

### 3.3 脚本系统、主题样式重载与无头单元测试陷阱

1. **`cx.request_style_reload()` vs `cx.request_live_edit()`（亮/暗切换）与运行时状态保护**
   - Makepad `15cf31c` 中 `cx.request_style_reload()` 走 `Apply::ScriptReapply`，**不会**重新求值 `script_mod!` 顶层颜色表达式（`mod.web_palette` / `mod.kit.palette`）；动态切换亮/暗主题必须调用 `cx.request_live_edit()`（触发 `Apply::Rebake`）并在 `Event::LiveEdit` 时同步普通 `View` 的响应式显隐与列宽。
   - 同时 `apply.is_reload()`（含 `Apply::Rebake`）只自动保留 `String`/`ArcStringMut`，其余 `bool`、`f64`、枚举 `#[live]` 字段会被 DSL 模板默认值重置，且脚本重求值会创建新的 `KitButton` 原型对象。
   - **规范**：所有组件在 `on_after_apply` 中当 `apply.is_reload()` 为真时必须从 `#[rust] runtime_*` 镜像字段恢复状态（`visible` 须标 `#[visible]`）；`navigation.rs` 累积保留历次重载的 `KitButton` 原型对象；`KitSelect` 区分拦截禁用项的 `set_selected_id` 与允许表单取消回退至存量禁用项的 `restore_selected_id`。
2. **动态调色板颜色字节序错误**
   - 切勿用 `ScriptValue::from_color(u32::from_be(...))` 构造颜色（小端平台会反转 RGBA 导致粉红半透明偏色）；统一使用 `vm.eval(script! { use mod.pod.* ... #xRRGGBB / vec4(...) })`。
3. **Widget 派生宏与无头 `test_cx` 细节**
   - `#[derive(Script, Widget)]` 字段不可写 `pub(crate)`；需要 `ids!(parent.child)` 具名路径查找的复合控件（如 `KitField`）应手写 `impl WidgetNode` 访问具名槽位，严禁在 `draw_walk` 中调用 `cx.widget_tree_insert_child`。
   - `Selection` 无 `PartialEq`，按 `(anchor.index, cursor.index)` 比较；`Event::KeyFocus` 到达时 `cx.key_focus()` 已切换，须显式匹配 `Event::KeyFocus(kf)` 触发外框重绘；`View::handle_event` 默认逆序（`EventOrder::Up`），`KitHost` 先于 `KitSelect` 处理按键，需保留同键关闭防重开守卫。
   - 无头单测 `on_test_cx` 中：用 `cx.widget_tree().set_root_widget(root.clone())` 替代受主线程限制的 `set_ui_root`；`cx.set_key_focus` 后必须调用 `settle_focus`（`cx.action(()); cx.handle_actions();` + 分发 `Event::KeyFocus`）；走根布局用 `root.walk(cx)` 而非硬编码 `Walk::fill()`；断言是否触发重绘使用公开 API `cx.new_draw_event.will_redraw()`（`cx.need_redrawing()` 为私有）。

### 3.4 `KitTextInput` 中英文输入、IME 与滑动多选陷阱

1. **Web 端滑动多选卡顿/冻结与选区偏移 1～3+ 个汉字**
   - **根因**：上游 `a11y.js` 在 `<input>` 获焦后设 `pointer-events: auto` 截断画布鼠标事件，但浏览器 `<input>` 在 `mousemove` 拖拽全程**不触发 `"select"` 事件**（松手才触发 1 次），且透明 `<input>` 的 `0px` 内边距 + `Arial` 字宽与 WebGL2 渲染的 `11px` 内边距 + `Geist`/`LXGWWenKai` 完全不同；无选区按方向键移动光标也不触发 `"select"`。
   - **标准解法（`scripts/build-web`）**：将 `<canvas>` 设为 `pointer-events: none; aria-hidden="true"` 并将鼠标/滚轮/触控/拖放监听统一提升至 `window`（配合 `is_app_pointer_target` 与 `on_mouse_out` 的 `if (e.relatedTarget) return;` 守卫，以及 `on_mouse_down` 的 `e.preventDefault()` 阻止原生 `<input>` 抢占拖拽），同时将 `position: fixed` 的 `[data-makepad-a11y]` 嵌套在全视口透明 `[data-makepad-scroll-proxy]`（`opacity: 1; outline: none !important`，无 `aria-hidden`）内部，并由 `syncInteractiveScopes` 仅为当前活动模态/弹层作用域内的可见可交互控件开启 `pointer-events: auto`、按主视口几何边界与最浅语义深度精确绑定 `center_scroll`（既让 WebGL2 画布全程实时命中真实排版字形，又让 Vimium C `f` 链接提示点击任意标签/按钮后沿 DOM 祖先链无条件命中 `scrollProxy` 执行 `j/k/d/u/gg/G` 滚动，且彻底消除 `(0, 0)` 错误 `s` 提示）；在 `on_mouse_up` 的 `do_wasm_pump()` **之后**刷新 `_lastPointerUpAt`（`< 220ms` 去重守卫）防止 `LiveEdit` 等长耗时同步泵导致合成 `click` 双重触发开关；注册 `document` `"selectionchange"` 同步折叠光标移动；`mousedown`/`touchend` 调用带 `gestureFocus` 微任务保护的 `focusTextAtPoint`；`web.js` 将高频 `mousemove` 合并至每帧 `ToWasmAnimationFrame` 冲刷，并在窗口外松开主键移回时自动补发 `MouseUp`。
2. **原生与画布选区精准度及边界**
   - `KitTextInputInner` 固定 `selection_pad: 0.0`、`draw_selection.border_radius: 0.0`，并在范围多选（`anchor != cursor`）或 `is_read_only` 时通过 `show_caret = 0.0` 隐藏光标，折叠态绘制设备像素对齐的 `1px` 光标；`KitTextInputSm` 直接设 `font_size: #(SM.font_px * 0.75)` + `font_scale: 1.0`。
   - 预折叠非 `Shift` 的 `MouseDown` 消除上游 `touching_selection` 旧锚点残留（同时避免 `Shift+Click` 选区内收缩在 `MouseUp` 时被 `preserved_selection_cursor` 清空）；单击按字形中点舍入，双击按字符盒 `[x0, x1)` 包含判定并用 `word_bounds_for_char_start` 兼容单字汉字与词首边界，保持左右双向按词拖选锚点对称；密码框通过 `SET_TEXT_SELECTION` 按字素簇单次原子映射，双击全选遮罩防止泄露口令内部空格分词；超长单行越界拖拽由 `NextFrame` 驱动双向平滑滚动；`set_text_reset` 与失捕时立即清理拖拽状态并对 `word_drag_origin` 做长度夹紧。
3. **IME 内联拼音预编辑、回车保护、无损回写与 Web 异步字体缓存刷新**
   - 上游 `a11y.js` 的透明 `<input>` 层为 `opacity: 0` 且在 `composing` 期间早退不向 Wasm 发送预编辑文本，导致浏览器虽弹出系统候选框但输入框内看不见拼音（如 `ha'ha'ha`）与下划线；必须在 `a11y.js` 监听 `compositionstart`/`compositionupdate`/`compositionend`，将预编辑片段通过 `ToWasmTextInput({ was_paste: false, replace_last: true, input: preedit })` 实时流式送入 Wasm（配合 `KitTextInputInner`/`KitTextAreaInner` 设备像素对齐 `1px` `draw_composition_underline`），并在跨控件点击前（`finishCompositionsBeforePointer`）有序结算进行中的组词。
   - `is_composing()`（或同 `redraw_id` 刚提交合成帧）拦截 `ReturnKey`/`NumpadEnter` 原地落词；`sync_external_text` 计算最小 UTF-8 字符差量经 `capture_actions` + `replace_range` 无回声更新以保留选区和撤销栈；`draw_walk` 监听 `(font_family_generation, script_resource_generation)` 变化刷新 `laidout_text`，杜绝 Web 异步 `.ttf` 加载完成前首帧缓存导致初始文本空白。

### 3.5 WebAssembly 构建、120fps 轻量滚动与静态托管陷阱 (`scripts/build-web`)

1. **Web 端 120Hz 滚动掉帧沉重与 macOS 滚轮误判（`gpu_watchdog_hold` `gl.fenceSync` 阻塞 + Blink `wheelDeltaY = -3 * deltaY` 陷阱 + 视口滚动死区）**
   - **根因**：① 上游 `web.js` 每帧调用 `gl.fenceSync` + `gl.flush()` 限制 `MAX_FRAMES_IN_FLIGHT = 3`，在 Chromium/ANGLE 跨进程 GPU 管线下同步围栏延迟 3～5 帧才返回，导致 55%～80% 的 `requestAnimationFrame` 滚动帧被 `gpu_watchdog_hold()` 丢弃；② macOS Chromium Blink 对所有像素模式滚轮恒合成 `wheelDeltaY = -3 * deltaY`，导致上游 `|deltaY / wheelDeltaY| === 1/3` 启发式将 macOS 物理鼠标滚轮 100% 误判为触控板，丢失平滑插值与滚轮加速度；③ `a11y.js` `isText` 误用 `Boolean(node.text)` 把静态 `Label` 全建为 `<input>`；④ 右侧 `248px` 目录栏与 `58px` 顶栏非 `center_scroll` 子节点造成滚动死区。
   - **标准解法**：非 `gl_checks` 生产构建旁路 `gpu_watchdog_hold`/`gpu_watchdog_submit`（`held_frames === 0`）；基于手势起手微增量/双轴/分数像素状态机区分触控板与物理滚轮，遵循 Apple HIG 实现触控板低速 1:1 锁定 + 快划平滑速度增益（最高 `1.56×`）、物理滚轮单格保底步幅 + 连续同向渐进加速（最高 `2.8×`）+ 首帧即时起速指数滑行（`1 - exp(-dt / 24ms)`）、胶囊悬浮滚动条（`fling_decel: 0.998`）、右栏/顶栏未处理纵向滚动自动转发至 `center_scroll` 以及 `PageUp/PageDown/Space/Home/End/⌘↑/⌘↓` 键盘平滑滚动；`isText` 改用 `this.supports(node, "set_text_selection")`，可交互节点每帧实时同步坐标而静态节点经 `deferredPos` 延后更新。
2. **Wasm 平台缺失文件系统/系统时钟与 `32 KiB` 栈误判**
   - `scripts/build-web` 中的 `stub_desktop_only_wasm_hooks` 在 `wasm-opt` 前精确替换 5 处符号：将 `LiveAnnotate::ensure_app_watcher` 与 `<ScreenCap as Widget>::handle_event` 置为空操作（规避 `std::env::temp_dir()` panic），将 `SystemTime::now` / `Instant::now` / `inspect_registry::now_ms` 置零（注意 `-Zlocation-detail=none` 下 LLVM ICF 会合并 `SystemTime::now` 与 `Instant::now`，匹配规则须保持 `optional=True`），并将 `makepad_stack_budget::remaining_stack_bytes` 适配至 `--stack-first` 的 `1 MiB` 影子栈 `[1, 1048576]`。
3. **Binaryen 实验特性不兼容与构建机路径脱敏**
   - 严禁使用 `cargo-makepad --wasm-opt`（Binaryen 133+ 的 `--all-features` 会输出 `0x7f` 紧凑导入段导致浏览器报 `Invalid import kind 127`）；统一由 `scripts/build-web` 显式启用标准 Wasm 特性执行 `wasm-opt -Oz`。
   - **严禁**通过 `CARGO_ENCODED_RUSTFLAGS=--remap-path-prefix` 重映射路径（会破坏 `cargo-makepad` 按源码路径查找磁盘 `.ttf` 字体资产）；改在 Wasm Data 段将 `$HOME/` 等长替换为 `~////...` 并做构建后零 `$HOME` 字节断言；同时屏蔽静态站点不支持的 `/api/crash` 与 `/$report_error` 请求。
   - 多二进制复用同一源文件（如 `makepad-kit-settings`）时，直接在 `Cargo.toml` 的 `[[bin]] path = ...` 指向目标文件，不要用 `include!(...)` 包装带 `//!` 顶部文档注释的源码（会报 `E0753`）。
4. **预览卡片上下圆角曲率不一致、代码块复制与浏览器原生 `⌘F` 页内搜索偏移陷阱**
   - **上下圆角曲率不一致根因**：Makepad 内置 `RoundedView` 的 `Sdf2d::box` 圆角弧宽约为欧氏圆弧 `~2×`，与自定义欧氏圆弧 `PreviewStage` 上下拼接时曲率明显不对称，且内外双层 `border` 在暗色半透明描边下会二次叠加 alpha。**解法**：统一使用设备像素吸附的单通道欧氏圆弧着色器 `DrawKitEuclideanBox`（`ShowcaseFigure` `18px` `top_stage_mode: 0.0` 外框 + `PreviewStage` `top_stage_mode: 1.0` 内顶面与单条 `1px` 底分隔线，`CodeBox` `16px`，`KitCard` `14px`）。
   - **代码块可拖选与纯源码复制**：所有 `CodeTray`、`CodeBox` 与 `KitCodeBlock` 统一由 `KitCodeContainer` 承载，`CodeNums` 设 `selectable: false`、`CodeBody` 设 `selectable: true`，支持字符拖选、双击选词、三击选行、`⌘A`/`⌘C`（Web `document` `"copy"` 转发 `ToWasmTextCopy`）与右上角 `[Copy] -> [✓]` 一键复制按钮（严格排除左侧行号列）。
   - **浏览器 `⌘F` 页内搜索高亮错位与字号错误根因**：上游 `a11y.js` 静态节点使用默认 `16px Times New Roman` + `white-space: normal`（把代码块换行折叠到同一行、`30px H1` 缩成 `16px`），隐藏页节点保留 `textContent` 产生幽灵命中，`16×16` 方形图标按钮写入 `node.name` 导致 `"Remove tag"` 的 `"tag"` 折行悬空在按钮下方，`<input>` 硬编码 `0 11px` 内边距导致 `KitTagInput` 内 `0px` 内边距的 `"Add tag..."` 右偏 `11px`。**解法**：在 `[data-makepad-a11y-style]` 注册打包的 `MakepadGeist` 与 `MakepadMono` `@font-face`，`renderStaticText` 按 `node.text.lines` 逐行生成 `white-space: pre` `<span>` 并按精确 TTF `hhea` 度量比（Geist `1.300000`、LiberationMono `1.1328125`）反推 `fontPx = line.rect.h / ratio`，隐藏/零面积/`CodeNums`/方形纯图标按钮清空 DOM 文本，`<input>` 由 `node.text.lines[0].rect` 动态推导内边距与字号，并在 `⌘F`/`window blur` 时立即冲刷 `deferredPos`、将 `[data-makepad-a11y]` 搜索跳转的 `scrollTop` 转发至 `scrollProxy`。
5. **点击左侧导航切换组件或同窗存在动画控件（如 `Spinner`）时上下滚动一次后无法继续滚动陷阱（`CxScrollLatch` 跨栏/越界锁死 + 上游 `ViewOptimize::DrawList` 缓存命中 `scroll_bars.area` 失步 + 静止光标下内嵌大列表滑入抢滚 + `view_shift` 坐标失步 + 2D 画布抢滚）**
   - **根因**：① Web `ToWasmScroll` 恒走 `ScrollPhase::None`（`WHEEL_LATCH_TIMEOUT = 500ms`，`MouseMove` 需静置 `> 100ms` 才释放），而 `wheel_glide` 在滚轮停手后持续 `~250ms` 每帧刷新 `wheel_time`，导致光标在左栏与正文间移位、隐藏旧页内嵌滚动容器（`owner.is_valid` 仍为真）或内嵌滚动容器触顶/触底后，`CxScrollLatch` 在 `< 750ms` 连续尝试下无限续期死锁；② 上游 `view.rs:2038` 中 `ScrollYView`（`optimize: ViewOptimize::DrawList`，如 `left_sidebar_scroll`）在兄弟控件（如 `KitSpinner` `NextFrame` 旋转动画、按钮悬停或正文重绘）单独重绘的帧命中 `is_not_redrawing()` 缓存分支时，调用 `cx.walk_turtle_with_area(&mut self.area, walk)` 将 `CxScrollLatch.owners`（及 `View::area()`）改写为父窗口根 `DrawListId`，却未调用 `scroll_bars.set_area(self.area)`，导致后续滚轮判定 `*owner == scroll_bars.area` 恒假并续期死锁；③ 正文滚动将 2,000～10,000 行 `KitTreeView`/`KitVirtualList`/`KitDataGrid` 滑入静止光标下方后，后续上下滚轮被大列表内部 `360,000px` 视口吞没导致页面卡住不动；④ `center_scroll`（`new_batch: true`）滚动仅更新 GPU `view_shift` 不重走子控件 `draw_walk`，`KitVirtualList`/`KitDataGrid` 若用未平移 `rect` 命中或水平微偏移置 `handled_y = true` 会吞掉纵向滚动；⑤ 文档流内嵌 2D 画布默认 `wheel_pan_enabled: true` 在滚入光标下后无条件拦截纵向滚动；⑥ DOM `scrollProxy.scrollTop = curScroll` 触发异步 `"scroll"` 事件误清空 `wheel_glide`，且 `this.nodes` 惰性插入顺序会令 `KitForm.body` 覆盖 `center_scroll` 绑定。
   - **标准解法**：在 `ui.handle_event` 前调用 `PortalState::prepare_event` 直接比对 `owner.draw_list_id()` 与 `left_sidebar_scroll`/`center_scroll` 自身的 `View::draw_list_id()`，按跨栏、切页、`DrawList` 缓存命中失步、内嵌容器与 `> 160ms` 静置经 `same_sweep_owner` 守卫即时释放过期 `CxScrollLatch`，并在 `center_scroll` 发生滚动后锁定静止光标的纵向页面滚动权（`stationary_center_scroll_lock`，直至用户停滚后主动移鼠 `> 3px`、大幅移鼠 `> 24px` 或点击内嵌控件才移交内层滚动）；`web.js` 跨栏/大位移/`hashchange` 同步清空 `wheel_glide`，`a11y.js` 按 `this.root` 直接子节点顺序绑定最后一个主视口纵向滚动条为 `center_scroll` 并用 `_expectedProxyTop` 过滤程序化异步 `"scroll"`；`KitTreeView`/`KitVirtualList`/`KitDataGrid` 统一基于 `clipped_rect` + `resolved_area_rect` `local_point` 命中且仅在对应轴真实位移时置 `handled_y`/`handled_x`；文档内嵌 `KitCanvasViewport`/`KitNodeGraph` 启用 `wheel_pan_only_when_focused: true`。
6. **WebGL2 `KHR_parallel_shader_compile` 异步链接导致首次展开 `Select` 等浮层短暂裸字无背景卡片陷阱**
   - **根因**：浏览器启用 `KHR_parallel_shader_compile` 后，WebGL2 着色器仅在首次发出绘制调用时入队后台编译，编译完成前 `web_gl.js` 直接丢弃对应 `FromWasmDrawCall`（`if (shader.pending) return`）。由于 `DrawText` 在首帧已编译完毕，而 `KitHost` 的 `draw_menu_surface` / `draw_menu_item` 等浮层着色器直到用户首次点开下拉框才触发编译，若此前连续浏览大量组件页占满 ANGLE 编译队列，会出现约 `100～200ms` 选项文字裸露在底层代码框上而无白色弹层卡片、高亮条和勾选符的闪烁帧。
   - **标准解法**：在 `KitHost::draw_walk`（`target_arch = "wasm32"`）首帧及每次 `LiveEdit` 主题重载后，于屏外 `(-256, -256)` 以 `open_t = 0.0` 预热 `draw_menu_surface`、`draw_menu_item`、`draw_context_item`、`draw_tip_surface` 与 `draw_menu_scrollbar`，确保所有浮层在用户首次交互第 0 帧即完整渲染。
7. **`Ctrl+Shift+R` 强刷后首次输入汉字短暂显示交叉矩形（`.notdef` `☒`）再变汉字陷阱**
   - **根因**：① 门户首屏改为纯英文后，启动阶段不再触发 `LazyFontFamily::Cjk`；② 上游默认中文字体为单文件 `19.1 MB` 手写楷体 `LXGWWenKaiRegular.ttf`，不仅与 `shadcn/ui` 的 `Geist` 无衬线风格不搭，且直到首个汉字 `compositionend` 上屏字形缺失时才首次发起 XHR 下载；③ `Ctrl+Shift+R` 绕过浏览器 HTTP 缓存（叠加 GitHub Pages `max-age=600`），下载期间 Wasm 只能回退渲染 `Geist` 的 `glyph 0`（交叉矩形 `☒`）。
   - **标准解法**：统一采用 **Google `Noto Sans SC`（SIL OFL 1.1 现代无衬线黑体，`hhea` `1005/-295` 1:1 对齐 `Geist` 零基线偏移）** 并由 `scripts/build-cjk-fonts.py` 切分为三层无重叠静态 `.ttf`（`NotoSansSC-Tier0.ttf` `~280 KiB` gzipped 高频字+全标点、`NotoSansSC-Core.ttf` `~1.5 MiB` gzipped 简繁常用全集、`NotoSansSC-Ext.ttf` 罕用扩展全集）；`web.js` 基于构建期 SHA-256 清单通过 `window.caches`（`CacheStorage`，不受 `Ctrl+Shift+R` 清除且版本变更自动淘汰）持久化缓存全部静态资源，在模块加载 `t = 0ms` 与 Wasm 下载编译并发预取 `Tier0`，配合分级瀑布队列与 `KitHost` 第 1 帧后台 `FontFace` / `rustybuzz` 塑形计划预热，确保首次及强刷后汉字上屏第 0 帧即无损渲染。
8. **全站除 `[Copy]` 代码框外均无法划词复制与右键菜单被全局拦截陷阱**
   - **根因**：① `full_canvas.css` 设 `* { user-select: none }` 且 `web.js` `on_mouse_down` 调 `e.preventDefault()`、`on_contextmenu` 无条件拦截全部右键菜单；② 上游 `Label`（`selectable: true`）与 `View` 仅实现被动 `WidgetNode::selection_*` 接口，自身不处理鼠标选区事件，此前全站仅 `KitCodeContainer`（带 `[Copy]` 按钮的代码块）实现了选区宿主，且 `Label` 默认 `draw_selection.color` 在亮色白底上近乎透明；③ 大量自定义 `DrawText` / `WidgetNode` 组件未接入 `selection_*`，且 `PortalScrollBar` 默认开启鼠标左键拖拽滚动（`can_mouse_drag_scroll() == true`）。
   - **标准解法与五大硬约束**：由 `crates/kit/src/selection.rs`（`DocumentSelectionController` + `LaidoutSpanGroup` + `SelectableHostScope` + `collect_active_overlay_selection_regions`）统一承载全站三栏与活动模态/浮层的跨组件字符拖选、`Shift+Click`、双击选词（含单字汉字与 ZWJ Emoji）、三击选行、边缘平滑自动滚屏、`⌘A`/`⌘C`/`Esc` 与 `Event::TextCopy`，并在启动时设 `cx.set_mouse_drag_scrolling(false)`；`a11y.js` 在 `scrollProxy` 内维护 `user-select: text` 的透明 `[data-makepad-selection-mirror]` 同步 `window.getSelection()`（保持 `activeElement === scrollProxy` 不干扰 Vimium C，且在 `⌘F` 时自动清空避免重复命中），`on_contextmenu` 仅在打开自定义菜单或命中 `KitContextMenu` / 非按钮 `show_menu` 触发区时拦截，其余全站放行浏览器原生右键 `Copy`。**五大边界约束**：① `Window` 根视图、模态 `scrim` 以及开启 `drag_scrolling: true` 的 `ScrollYView`（即使 `cx.set_mouse_drag_scrolling(false)` 已禁掉鼠标拖滚，`ScrollBar::handle_scroll_event` 仍会对 `scroll_area` 调 `hits`）均会在无内层交互控件消费时将 `me.handled` 设为容器背景 `Area`，且 `new_batch: true`（`ViewOptimize::DrawList`）容器在后续兄弟 `DrawList`（如 `KitHost`）单独重绘命中 `is_not_redrawing()` 时会将 `view.area()` 改写到父 `DrawList` 而保留内层 `scroll_bars.area`（`view.draw_bg.area()` 或该 `DrawList` 末尾 `rect_id == rect_areas.len() - 1`），宿主须在 `handled_allowed_for_spec` 中通过 `view_owns_container_area` 同步放行上述全部容器背景 `Area`（严格排除滚动条滑块 `bar_area` 与真实交互按钮）；② 任何组件调用 `cx.has_key_focus(area)` 前必须先校验 `!area.is_empty()`（防止未绘制隐藏页组件与 `Area::Empty` 空焦点误匹配劫持 `Event::TextCopy` 或快捷键）；③ 多字形 `Label` 的 `clipped_rect` 仅覆盖首字形，包围盒命中必须用 `clipped_rect_union`；④ `width: Fill` 折行 `Label` 的 `laid.rect` 窄于外层 `area.rect`，落入右侧折行余白时须通过 `snap_point_into_containing_label_ink` 吸附至该行真实行尾，防止上游 `View` 回退跳至段落字节 `0`；⑤ 静态文本选区必须保持 `cx.key_focus() == Area::Empty`，切勿将非 `NavStop` 容器 `View` 设为焦点以免锁死 `NavControl` `Tab` 遍历。

### 3.6 自动化验证工具 (`ego-browser`、`makepad-remote`、`gh`) 规范

1. **`ego-browser` 实测规范**
   - 上下文压缩后或首次使用前必须先读 `SKILL.md` 并运行 `ego-browser skill`；以独立命令 `ego-browser nodejs -e '...'` 调用；任务结束时在单独轮次调用 `await task.finish({ keep: [] })` 关闭 TaskSpace（并及时终止本地临时 HTTP 服务后台任务）。
   - `ego-browser` 非 Playwright：无 `setViewportSize` / `locator()` / `getByRole()`；先调 `page.cdp("Emulation.clearDeviceMetricsOverride")` 保持原生 Retina 分辨率，等待 `!document.querySelector(".canvas_loader")` 后再交互。
   - `DOMRect` 的 `left/top/width/height` 位于原型链上，`page.evaluate` 返回前必须手写 `{ x: r.left, y: r.top, w: r.width, h: r.height }`，否则跨进程 JSON 序列化为空对象会导致点击坐标 `NaN` 报错。
   - 同一坐标点击聚焦后再测试单击拖拽（`tap_count = 1`），中间必须 `sleep(650)`（`> 500ms`），否则会误触发 Makepad 的双击按词拖拽（`tap_count = 2`）。
2. **`makepad-remote` 与临时脚本**
   - `makepad-remote ui json=1` 返回的 `node["text"]` 为 `str`、`node["states"]` 为逗号分隔字符串；`--virtual-clock` 下测试 `TextInput` 需开启 `MAKEPAD_A11Y="1"`，而 `button.py` / `foundation.py` 保持默认按需模式。
   - Nix 开发壳 Python 预装 `Pillow`（无 `numpy`），图像裁剪分析使用 `PIL.Image` 或标准库 `zlib` + `struct`。
3. **GitHub Actions 查询**
   - `gh run list --commit` 必须传 **40 位完整 SHA** `$(git rev-parse HEAD)`（短 SHA 查不到记录），且需区分 `--workflow pages.yml` 与 `Desktop` 工作流。

---

## 4. 交付前标准验证清单

每次完成组件或 Web 变更后，按影响范围在 Nix 环境中执行以下门禁：

```sh
# 1. 格式、Clippy 零警告、全工作区单元测试与独立消费者编译
direnv exec . cargo fmt --all -- --check
direnv exec . cargo fmt --manifest-path tests/fixtures/kit-only/Cargo.toml -- --check
direnv exec . cargo clippy --workspace --all-targets --locked -- -D warnings
direnv exec . cargo test --workspace --locked
direnv exec . cargo check --manifest-path tests/fixtures/kit-only/Cargo.toml --all-targets --locked

# 2. 视觉比较器离线单测与全量多倍率原生 UI / M0 像素一致性回归 (99.693% / 99.738%)
direnv exec . python3 -m unittest discover -s tests/visual -v
direnv exec . scripts/check-ui

# 3. 涉及 Web / 交互 / 渲染变更时构建静态 Wasm 包并用 ego-browser 实测 + 截图目检
direnv exec . scripts/build-web

# 4. 冻结基准未改动、零本地用户路径泄漏与洁净树 Nix Flake 校验
git diff --exit-code tests/visual/shadcn-base.png tests/visual/shadcn-captions.png tests/visual/compare.py
direnv exec . python3 -c '
import os, pathlib, subprocess
home = os.environ["HOME"]
for f in subprocess.check_output(["git", "ls-files"]).decode().splitlines():
    p = pathlib.Path(f)
    if p.is_file() and home.encode() in p.read_bytes():
        raise SystemExit(f"HOME path leaked in {f}")
print("Path hygiene: PASS")
'
nix flake check --no-update-lock-file
```
