# Makepad Kit

A community UI kit for [Makepad](https://github.com/makepad/makepad), written in Rust. Building on the M0 Button baseline, v0.1 Batches A–C ship `KitLabel`, `KitIcon`, `KitDivider`, `KitButton`, `KitIconButton`, `KitTextInput`, `KitCheckBox`, `KitSwitch` and `KitField` with light and dark palettes inspired by [shadcn/ui Base](https://ui.shadcn.com/docs/components/base/button).

[Run the Gallery](#run-the-gallery) · [Minimal consumer](tests/fixtures/kit-only/src/main.rs) · [Foundation consumer](tests/fixtures/kit-only/examples/foundation.rs) · [Forms consumer](tests/fixtures/kit-only/examples/forms.rs) · [Visual checks](tests/visual/README.md) · [路线与开发交接](HANDOFF.md)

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

With direnv, review `.envrc` and the flake, run `direnv allow .`, then use `direnv exec . cargo run --locked`. Scroll through the **Foundation & Actions**, **Layout & Containers** and **Inputs & Forms** groups, interact with any button, input, field, checkbox or switch, or step with **Next story** to inspect its stable Story ID and copyable Makepad script. Try Tab, Shift+Tab, Space, Enter, Dark / Light and Reset.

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

In the app's `AppMain::script_mod`, register the upstream widgets, then the Kit, then your own templates on every pass.

```rust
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
```

`KitButton` and `KitIconButton` derive from Makepad’s `ButtonFlat` and preserve its native action API (`self.ui.button(cx, ids!(save)).clicked(actions)`). `KitTextInput` and `KitField` expose `changed(actions)` and `returned(actions)` over `TextInputAction`, guard IME candidate `Enter` from premature submission, and preserve selection and undo history across `set_text` / `sync_external_text` write-backs. `KitCheckBox` and `KitSwitch` expose `changed(actions) -> Option<bool>` over `CheckBoxAction`, report distinct `Role::CheckBox` (`Toggle::{Off, On, Mixed}`) and `Role::Switch` (`Toggle::{Off, On}`) semantics, and support both echo-free programmatic rollback and `controlled: true` value gating. Kit registration installs a [keyboard navigation filter](crates/kit/src/navigation.rs) that skips disabled Kit controls on Tab and Shift+Tab.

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

See [theme mapping](crates/kit/src/theme.rs), [component modules](crates/kit/src/components), [KitText font strikes](crates/kit/resources/fonts/README.md) and [bundled Lucide icons](crates/kit/resources/icons/README.md). The [Button measurement protocol](tests/visual/README.md) documents 99.693% exact RGB matches on the original 14 resting-state regions and 99.738% on 22 independent ones at 2× on Apple Silicon.

## Verify

```sh
nix flake check --no-update-lock-file
nix develop --command cargo test --workspace --locked
nix develop --command cargo clippy --workspace --all-targets --locked -- -D warnings
nix develop --command cargo run --locked --manifest-path tests/fixtures/kit-only/Cargo.toml --example foundation
nix develop --command cargo run --locked --manifest-path tests/fixtures/kit-only/Cargo.toml --example forms
nix develop --command python3 -m unittest discover -s tests/visual
nix develop --command scripts/check-ui
```

Close interactive samples to continue. `scripts/check-ui` installs the matching Makepad Remote CLI under `target/tools` only and exercises the Gallery, full-canvas theme renders, isolated focus navigation, independent button captions, and the standalone `foundation` and `forms` consumers at both `2×` and `1.25×` scaling.

## Scope and licensing

[Component backlog](docs/components.csv) tracks staged targets. Batches A, B and C (`K-001` through `K-009`) are implemented; `K-010` through `K-012` and v0.2+ remain planned. Original code is available under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). [Geist](crates/kit/resources/fonts/OFL.txt) is covered by SIL OFL 1.1. Bundled icons from [Lucide](crates/kit/resources/icons/LICENSE-lucide) are ISC-licensed. The [reference UI](tests/visual/LICENSE-shadcn) is MIT-licensed.
