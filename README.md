# Makepad Kit

A community UI kit for [Makepad](https://github.com/makepad/makepad), written in Rust. M0 ships a live native Button gallery, six text variants, four sizes and light and dark palettes inspired by [shadcn/ui Base](https://ui.shadcn.com/docs/components/base/button).

[Run the Gallery](#run-the-gallery) · [Minimal consumer](tests/fixtures/kit-only/src/main.rs) · [Visual checks](tests/visual/README.md) · [路线与开发交接](HANDOFF.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/gallery-dark.png">
  <img alt="Native Makepad Kit Gallery showing button variants, sizes and the script inspector" src="docs/gallery-light.png" width="100%">
</picture>

## Run the Gallery

The locked Nix development shell targets Apple Silicon macOS and x86-64 Linux. Native UI tests require an active desktop session. This repository is a development preview pinned to [Makepad 15cf31c](https://github.com/makepad/makepad/tree/15cf31c3a0f67f762acf7c382b8322554b6415d3).

```sh
git clone https://github.com/futuping/makepad-kit.git
cd makepad-kit
nix develop --command cargo run --locked -p makepad-kit-gallery
```

With direnv, review `.envrc` and the flake, run `direnv allow .`, then use `direnv exec . cargo run --locked`. Select a button to see its Story ID, copyable Makepad script and click count. Try Tab, Space, Enter, Dark / Light and Reset.

## Use a button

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

In `script_mod!`, import `use mod.kit.*` alongside `use mod.prelude.widgets.*`. Place these recipes under a view.

```text
save := KitButton{text: "Save"}
KitButtonSecondary{text: "Later"}
KitButtonOutline{text: "Cancel"}
KitButtonGhost{text: "Close"}
KitButtonDestructive{text: "Delete"}
KitButtonLink{text: "Details"}
KitButton{text: "Disabled" enabled: false}
```

These templates derive from Makepad's `ButtonFlat` and keep its action and focus semantics. Handle the existing `self.ui.button(cx, ids!(save)).clicked(actions)` in your app. Link styling still emits a button click. The host decides what to open.

| Recipe | Height | Text | Corner radius |
| --- | ---: | ---: | ---: |
| KitButtonXs | 24 | 12 | 8 |
| KitButtonSm | 28 | 12.8 | 8 |
| KitButton | 32 | 14 | 10 |
| KitButtonLg | 36 | 14 | 10 |

All dimensions are logical pixels. The three size shortcuts apply to the default variant. The Gallery's other variants use the default size. See [theme mapping](crates/kit/src/theme.rs) and [Button recipes](crates/kit/src/components/button.rs). Native glyph rendering can differ from browser output. The [measurement protocol](tests/visual/README.md) explains the exact comparison and its limits.

## Verify

```sh
nix flake check --no-update-lock-file
nix develop --command cargo test --workspace --locked
nix develop --command cargo clippy --workspace --all-targets --locked -- -D warnings
nix develop --command cargo run --locked --manifest-path tests/fixtures/kit-only/Cargo.toml
nix develop --command scripts/check-ui
```

Close the isolated sample to continue. The UI check installs the matching Makepad Remote CLI under `target/tools` only. It uses a local app socket and does not require a separate server.

## Scope and licensing

[Component backlog](docs/components.csv) lists proposed work. Only Button has reached M0. This is an independent project. Original code is available under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). [Geist](crates/kit/resources/fonts/OFL.txt) is covered by SIL OFL 1.1. The [reference UI](tests/visual/LICENSE-shadcn) is MIT-licensed.
