# Contributing to Makepad Kit

Thank you for contributing to `makepad-kit`. Every change must preserve visual and behavioral parity with `shadcn/ui Base` (`base-nova`), zero-echo controlled state contracts, first-class CJK/Latin/Emoji text interaction, and clean multi-workspace Nix reproducibility.

---

## 1. Environment & Hygiene Rules

1. **Nix-Only Toolchain**:
   - Run all builds, lints, tests, Python scripts, and Wasm packaging inside the repository's locked Nix flake (`direnv exec . <cmd>` or `nix develop --no-update-lock-file --command <cmd>`).
   - Never use `rustup`, global `pip`/`npm`, `brew`, or `nix-rebuild` to work around project dependencies.
2. **Zero Hardcoded User Paths**:
   - Never commit or emit hardcoded `/Users/<username>/` paths in Rust source, Python scenarios, shell scripts, documentation, or Wasm data segments. Use repo-relative paths or `~` in documentation and `"$HOME/..."` / `os.path.expanduser("~")` in scripts.
3. **Rust Edition & Crate Boundaries**:
   - Workspace uses Rust `edition = "2021"` (do not use Rust 2024 `let` chains).
   - `crates/model` (`makepad-kit-model`) enforces `#![forbid(unsafe_code)]` and must remain 100% free of GUI, `Cx`, I/O, or system clock dependencies.
   - Keep `default = []` on `crates/kit` so minimal consumers pay only for the 12 resident primitives + `KitHost`.
   - Never restore the retired standalone desktop gallery (`26af2ed`); the three-column Web/native portal (`apps/gallery/src/web_shell/`) is the single showcase entry.

---

## 2. Visual & Behavioral Red Lines

1. **Frozen M0 Button Baselines**:
   - Never overwrite `tests/visual/shadcn-base.png`, `tests/visual/bounds.json`, `tests/visual/shadcn-captions.png`, `tests/visual/captions.json`, or relax thresholds in `tests/visual/compare.py`.
   - Resting-state exact RGB match rates on Apple Silicon (`2.0×`) must hold at **`99.693%`** (`132,967 / 133,376`) and **`99.738%`** (`237,281 / 237,904`).
2. **Layout Clipping, `:focus-visible` & Style Reloads**:
   - Controls with `3px` outer focus halos (`[-3..size+3]`) or drop shadows must set `clip_x: false, clip_y: false` on their outer wrapper; scrollable bodies (such as `KitDialog.body`) must reserve `4px` inset / `-4px` margin so bottom inputs never clip.
   - Respect `:focus-visible`: pointer clicks on buttons, checkboxes, switches, selects, and nav items must not show `3px` focus halos; keyboard `Tab` focus and focused text editors do.
   - Mirror runtime `bool` / enum / numeric state in `#[rust]` fields and restore them when `apply.is_reload()` is `true` so `cx.request_style_reload()` (Light/Dark toggle) never resets live state.
   - Programmatic setters (`set_text`, `sync_external_text`, `set_checked`, `set_selected_id`, `restore_selected_id`) must emit **zero** user `Changed` echo actions (`Echoes: 0`).

---

## 3. New Component Checklist (PR Template)

Copy this checklist into component pull requests:

```markdown
### Component Summary
- **Component ID & Name**: `K-XXX KitComponentName`
- **Cargo Feature**: `resident` / `forms` / `overlays` / `feedback` / `workbench` / `data` / `dock` / `graph` / `inspector` / `rich-text` / `adaptive` / `pickers` / `dropzone`
- **Default & Edge Case Keys**: `component-name/default`, `component-name/<edge-case>`

### Verification Checklist
- [ ] Pure state/metrics model & unit tests added in `crates/model` (`#![forbid(unsafe_code)]`)
- [ ] Widget, `Ref` / `WidgetExt`, `on_after_apply` reload preservation, `is_interactive()`, and `a11y_tree::Node` semantics implemented in `crates/kit`
- [ ] Feature gate tested solo (`--no-default-features --features <feat>`) and off (`--no-default-features`)
- [ ] Standalone consumer example added in `tests/fixtures/kit-only` + `2.0×` & `1.25×` Light/Dark scenario in `tests/scenarios/` (zero `[E]` log lines, screenshots visually inspected)
- [ ] Interactive page, copyable snippet, search keywords, and hash route wired in `apps/gallery/src/web_shell/catalog.rs`
- [ ] Reverse fault injection performed and reverted to prove tests catch regressions
- [ ] `docs/compatibility.md`, `docs/release-audit.md`, and `CHANGELOG.md` updated honestly
```

---

## 4. Monthly Upstream Makepad Revision Upgrade Runbook

Evaluate upstream Makepad updates deliberately (monthly cadence rather than chasing `HEAD` blindly), and execute every revision bump in a **dedicated standalone commit**:

1. Update the pinned `rev` in root `Cargo.toml` (`[workspace.dependencies] makepad-widgets`) and remove stale `target/tools/makepad.rev` so `scripts/check-ui` rebuilds a matching `makepad-remote` binary.
2. Refresh and review **all four** independent `Cargo.lock` files inside Nix:
   - Root `Cargo.lock`
   - `tests/fixtures/kit-only/Cargo.lock`
   - `tests/consumers/lite-settings/Cargo.lock`
   - `tests/consumers/studio-workspace/Cargo.lock`
3. Re-verify upstream-sensitive integration seams:
   - **`KitText` 2px color-atlas guard band** (`nix develop .#fonts --no-update-lock-file --command python3 scripts/build-button-font.py --check`) and M0 Button `99.693%` / `99.738%` parity.
   - **`crates/kit/src/navigation.rs`**: `CxNavTreeRc` stop masking, `KitButton` prototype tracking across `cx.request_style_reload()`, and multi-window `codeflow_parent_id` `sweep_lock` / `window_receives_keys` isolation.
   - **`scripts/build-web`**: Confirm all 5 Wasm binary hooks (`stub_desktop_only_wasm_hooks`) and the `a11y.js` / `web.js` DOM-to-Canvas text selection & IME patches still match upstream patterns cleanly, then test live CJK/Latin drag selection and `/settings.html` double-`Escape` in Chromium.
4. Run the full verification gate (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test --workspace`, consumer checks, `scripts/check-ui`, `scripts/build-web`, path hygiene, and `nix flake check --no-update-lock-file`). If an upstream regression cannot be resolved cleanly, revert only the upgrade branch without discarding unrelated work.
