# Makepad Kit

A community UI kit for [Makepad](https://github.com/makepad/makepad), written in Rust. Building on the M0 Button baseline, **v0.1** ships all 12 resident controls (`KitLabel`, `KitIcon`, `KitDivider`, `KitButton`, `KitIconButton`, `KitTextInput`, `KitCheckBox`, `KitSwitch`, `KitField`, `KitSelect`, `KitTooltip`, `KitDialog`), the per-window `KitHost` overlay host, an end-to-end [Workspace Settings sample](tests/fixtures/kit-only/examples/settings.rs) and the [v0.1 compatibility matrix](docs/compatibility.md), with light and dark palettes aligned to [shadcn/ui Base](https://ui.shadcn.com/docs/components/base/button).

[**Live Web Gallery**](https://futuping.github.io/makepad-kit/) · [**Live Settings Demo**](https://futuping.github.io/makepad-kit/settings.html) · [Run locally](#run-the-gallery) · [Build for Web](#build-for-the-web) · [Settings sample](tests/fixtures/kit-only/examples/settings.rs) · [Minimal consumer](tests/fixtures/kit-only/src/main.rs) · [Foundation consumer](tests/fixtures/kit-only/examples/foundation.rs) · [Forms consumer](tests/fixtures/kit-only/examples/forms.rs) · [Overlays consumer](tests/fixtures/kit-only/examples/overlays.rs) · [Compatibility](docs/compatibility.md) · [Visual checks](tests/visual/README.md) · [路线与开发交接](HANDOFF.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/gallery-dark.png">
  <img alt="Native Makepad Kit Gallery showing grouped components, variants, sizes and the docked script inspector" src="docs/gallery-light.png" width="100%">
</picture>

## Run the Gallery

The locked Nix development shell targets Apple Silicon macOS and x86-64 Linux. Native UI tests require an active desktop session. This repository is a development preview pinned to [Makepad 15cf31c](https://github.com/makepad/makepad/tree/15cf31c3a0f67f762acf7c382b8322554b6415d3).

```sh
git clone https://github.com/futuping/makepad-kit.git
cd makepad-kit
nix develop --command cargo run --locked -p makepad-kit-gallery
```

With direnv, review `.envrc` and the flake, run `direnv allow .`, then use `direnv exec . cargo run --locked`. Scroll through the **Foundation & Actions**, **Layout & Containers**, **Inputs & Forms** and **Overlays & Menus** groups, interact with any control, tooltip or modal dialog, or step with **Next story** to inspect all 68 stable Story IDs and copyable Makepad script snippets. Try Tab, Shift+Tab, Space, Enter, Escape, Dark / Light and Reset.

## Build for the Web

Try the deployed `shadcn/ui`-style WebGL2 / WebAssembly documentation & component portal directly in your browser without installing Rust or Nix:

- **shadcn/ui Documentation & Component Portal** (three-column `ui.shadcn.com` shell with `⌘K` search dialog, Getting Started guides, 12 dedicated interactive component pages with numbered copyable DSL trays, Light/Dark contrast toggle & `On This Page` rail): <https://futuping.github.io/makepad-kit/>
- **Workspace Settings Block** (deep-linked onto the end-to-end interactive `workspace-settings-01` block with validation, controlled switches, grandfathered select rollback & modal confirmation): <https://futuping.github.io/makepad-kit/settings.html>

You can also run the full Web portal natively on desktop with `nix develop --command cargo run --locked -p makepad-kit-gallery --bin makepad-kit-web`. To build the static Web distribution locally under `target/web-dist` (single-threaded Wasm requiring no `COOP`/`COEP` `SharedArrayBuffer` headers, deployable to GitHub Pages or any static CDN):

```sh
nix develop --command ./scripts/build-web
nix develop --command python3 -m http.server 8080 --directory target/web-dist
```

Pushes to `main` automatically build and deploy `target/web-dist` through [`.github/workflows/pages.yml`](.github/workflows/pages.yml).

## Use the components

The [external consumer](tests/fixtures/kit-only) depends only on `makepad-kit`. In a sibling workspace use a path dependency. For a remote dependency, pin the tested Git revision. There is no crates.io release yet.

```toml
[dependencies]
makepad-kit = { path = "../makepad-kit/crates/kit", default-features = false }
```

Expose the Makepad crate at the app root for macro expansion.

```rust
pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;
```

In the app's `AppMain::script_mod`, register the upstream widgets, then the Kit, then your own templates on every pass, and invoke `kit_app_main!(App);` so `cargo-makepad` packages all four Geist / `KitText` font assets for Web and mobile bundles.

```rust
kit_app_main!(App);

fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
    makepad_widgets::script_mod(vm);
    makepad_kit::script_mod(vm);
    self::script_mod(vm)
}
```

In `script_mod!`, import `use mod.kit.*` alongside `use mod.prelude.widgets.*`.

```text
// K-001 Label: shared baseline across Latin, CJK fallback and empty strings
KitLabelTitle{text: "Workspace Settings"}
KitLabel{text: "Email address"}
KitLabelMuted{text: "Used for workspace alerts."}
KitLabelCaption{text: "Updated 2m ago"}

// K-002 Icon: decorative by default (hidden from a11y); missing SVGs render a placeholder
KitIcon{draw_icon.svg: mod.kit.icons.settings}
KitIcon{a11y_name: "Sync verified" draw_icon.svg: mod.kit.icons.check}

// K-003 Divider: device-pixel-snapped 1px horizontal, labelled and vertical separators
KitDivider{}
KitDivider{text: "OR"}
KitDividerVertical{}

// K-004 Button & K-005 IconButton: native ButtonRef / ButtonAction + disabled Tab skip
save := KitButton{text: "Save"}
KitButtonSecondary{text: "Later"}
KitButtonOutline{text: "Cancel"}
KitButtonGhost{text: "Close"}
KitButtonDestructive{text: "Delete"}
KitButtonLink{text: "Details"}
add := KitIconButtonOutline{a11y_name: "Add item" draw_icon.svg: mod.kit.icons.plus}

// K-006 TextInput & K-009 Field: IME-safe Enter, selection/undo-preserving write-backs & a11y wiring
email := KitTextInput{a11y_name: "Email" empty_text: "name@example.com"}
slug := KitField{
    label: "Workspace slug"
    placeholder: "acme-design"
    required: true
    description: "Shown in public workspace URLs."
}

// K-007 CheckBox & K-008 Switch: tri-state / Role::Switch semantics & controlled rollback
terms := KitCheckBox{text: "Accept terms"}
all_scopes := KitCheckBox{text: "Select all scopes" indeterminate: true}
backups := KitSwitch{width: Fill text: "Automatic backups" checked: true label_before: true}

// K-010 Select, K-011 Tooltip, K-012 Dialog & per-window KitHost (mount once at end of Window.body)
region := KitSelect{
    a11y_name: "Deployment region"
    option_ids: ["us-east", "gov-locked", "eu-central"]
    options: ["US East", "GovCloud (Unsupported)", "EU Central"]
    disabled_ids: ["gov-locked"]
    selected_id: "us-east"
}
KitTooltip{
    text: "Revealed on hover or keyboard focus"
    placement: KitTooltipSide.Top
    search_btn := KitIconButtonOutline{a11y_name: "Search" draw_icon.svg: mod.kit.icons.search}
}
rollout_dialog := KitDialog{
    title: "Confirm rollout"
    description: "Review target region before applying."
    confirm_text: "Apply"
    cancel_text: "Cancel"
}
host := KitHost{}
```

`KitButton` and `KitIconButton` derive from Makepad’s `ButtonFlat` and preserve its native action API (`self.ui.button(cx, ids!(save)).clicked(actions)`). `KitTextInput` and `KitField` expose `changed(actions)` and `returned(actions)` over `TextInputAction`, guard IME candidate `Enter` from premature submission, and preserve selection and undo history across `set_text` / `sync_external_text` write-backs. `KitCheckBox` and `KitSwitch` expose `changed(actions) -> Option<bool>` over `CheckBoxAction`, report distinct `Role::CheckBox` (`Toggle::{Off, On, Mixed}`) and `Role::Switch` (`Toggle::{Off, On}`) semantics, and support both echo-free programmatic rollback and `controlled: true` value gating. `KitSelect` tracks options by stable `SelectOption::id` across reordering (`changed(actions) -> Option<String>`), blocks disabled options from committing (`set_selected_id` rejects disabled IDs while `restore_selected_id` restores saved grandfathered values without echo actions), clips and scrolls tall option lists inside short viewports, and cancels on `Escape` while restoring trigger focus. `KitTooltip` reveals on pointer hover or keyboard focus with multi-line layout, automatic viewport edge flipping and immediate dismissal when its anchor hides or unmounts, without overwriting the anchor's `a11y_name`. `KitDialog` traps Tab focus on registered `NavStop` controls inside the modal, yields `Escape` to active IME preedit and open `KitSelect` menus before unwinding one modal per `Escape`, restores opener focus regardless of DSL declaration order, and prevents backdrop click-through. All runtime flags survive `cx.request_style_reload()` theme switches. Mount `KitHost{}` once as the last child of each `Window`'s `body` to host the window's single popup-menu layer and single tooltip layer. Kit registration installs a [keyboard navigation filter](crates/kit/src/navigation.rs) that skips disabled Kit controls on Tab and Shift+Tab.

| Recipe family | Sizes (logical px) | Typography / Icon | Corner radius |
| --- | --- | --- | --- |
| `KitButtonXs` / `Sm` / `KitButton` / `Lg` | Height `24` / `28` / `32` / `36` | Geist Medium `12` / `12.8` / `14` / `14` | `8` / `8` / `10` / `10` |
| `KitIconButtonXs` / `Sm` / `KitIconButton` / `Lg` | Square `24` / `28` / `32` / `36` | Icon `12` / `16` / `16` / `16` | `8` / `8` / `10` / `10` |
| `KitLabelCaption` / `KitLabel` / `Muted` / `Title` | `Fit` (`line_spacing: 1.0`) | Geist `12` (400) / `14` (500) / `14` (400) / `16` (600) | — |
| `KitIconXs` / `Sm` / `KitIcon` / `Lg` | Square `12` / `14` / `16` / `20` | 24×24 Lucide stroke (`stroke-width="2"`) | — |
| `KitDivider` / `KitDividerVertical` | `1px` hairline (`Fill` along axis) | Optional `12px` Geist Regular inline caption | — |
| `KitTextInputSm` / `KitTextInput` / `Lg` | Height `28` / `32` / `36` (`Fill` width) | Geist Regular `12.8` / `14` / `14` | `8` / `10` / `10` |
| `KitCheckBox` | `16×16` box (`14×14` mark, `8px` gap) | Geist Medium `14` | `4` |
| `KitSwitchSm` / `KitSwitch` | `24×14` (`12` thumb) / `32×18` (`16` thumb) | Geist Medium `14` (`8px` gap) | Pill (`7` / `9`) |
| `KitField` | `Fill` × `Fit` (`6px` vertical gap) | `14px` Medium label + `32px` input + `14px` Regular description/error | `10` (input) |
| `KitSelectSm` / `KitSelect` | Trigger `28` / `32`; item `28` (`4px` popup pad) | Geist Regular `12.8` / `14` + `16px` chevron | `8` / `10` (popup `10`, item `8`) |
| `KitTooltip` | `Fit` (`12×6` pad, `6px` gap, max `260px`) | Geist Regular `12` | `8` |
| `KitDialog` + `KitHost` | Card `420` (`20px` pad, `16px` gap); host `0×0` | `16px` SemiBold title + `14px` Regular description | `14` |

See [theme mapping](crates/kit/src/theme.rs), [component modules](crates/kit/src/components), [KitText font strikes](crates/kit/resources/fonts/README.md) and [bundled Lucide icons](crates/kit/resources/icons/README.md). The [Button measurement protocol](tests/visual/README.md) documents 99.693% exact RGB matches on the original 14 resting-state regions and 99.738% on 22 independent ones at 2× on Apple Silicon.

## Verify

```sh
nix flake check --no-update-lock-file
nix develop --command cargo test --workspace --locked
nix develop --command cargo clippy --workspace --all-targets --locked -- -D warnings
nix develop --command cargo run --locked --manifest-path tests/fixtures/kit-only/Cargo.toml --example foundation
nix develop --command cargo run --locked --manifest-path tests/fixtures/kit-only/Cargo.toml --example forms
nix develop --command cargo run --locked --manifest-path tests/fixtures/kit-only/Cargo.toml --example overlays
nix develop --command cargo run --locked --manifest-path tests/fixtures/kit-only/Cargo.toml --example settings
nix develop --command python3 -m unittest discover -s tests/visual
nix develop --command scripts/check-ui
```

Close interactive samples to continue. `scripts/check-ui` installs the matching Makepad Remote CLI under `target/tools` only and exercises the Gallery, full-canvas theme renders, isolated focus navigation, independent button captions, and the standalone `foundation`, `forms`, `overlays` and `settings` consumers at both `2×` and `1.25×` scaling.

## Scope and licensing

[Component backlog](docs/components.csv) tracks staged targets and [compatibility matrix](docs/compatibility.md) separates verified Apple Silicon macOS native and WebAssembly (`wasm32-unknown-unknown` / WebGL2) evidence from pending Linux, Windows and mobile hardware checks. Milestone **v0.1** (Batches A–E: `K-001` through `K-012`, per-window `KitHost`, end-to-end settings sample, Web distribution and compatibility table) is complete; v0.2+ (`K-013`+) remains planned. Original code is available under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). [Geist](crates/kit/resources/fonts/OFL.txt) is covered by SIL OFL 1.1. Bundled icons from [Lucide](crates/kit/resources/icons/LICENSE-lucide) are ISC-licensed. The [reference UI](tests/visual/LICENSE-shadcn) is MIT-licensed.
