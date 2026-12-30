# Button visual checks

The reference is [shadcn/ui Base Button](https://ui.shadcn.com/docs/components/base/button), captured with Chromium 160 on macOS on 2026-12-28. Both captures use the site's Geist type, neutral palette and a device scale of 2. See [shadcn's MIT license](LICENSE-shadcn) and [Geist, KitText and the OFL](../../crates/kit/resources/fonts/README.md).

## Run

```sh
direnv exec . scripts/check-ui
direnv exec . python3 tests/visual/compare.py --strict
direnv exec . python3 tests/visual/compare.py --captions --strict
direnv exec . python3 -m unittest discover -s tests/visual
```

The first command builds the independent `kit-only` examples and a project-local Remote CLI. The [keyboard fixture](../fixtures/kit-only/examples/navigation/main.rs) renders the original M0 sample positions, checks activation and walks both directions through disabled controls. The [captions fixture](../fixtures/kit-only/examples/captions.rs) checks different labels in a separate layout. The runner launches hidden windows in a graphical session and saves captures, semantic trees, logs and `comparison.json` under `target/scenarios/button-*` and `target/scenarios/captions-*`. Supply a specific capture directory to the comparator to avoid picking the latest complete one. The frozen comparator retains the historical output label `Gallery` for the first dataset.

The original per-rectangle limits remain in force. Each region requires ≤ 0.25 logical pixel size error, equal dominant fill, ≥ 88% exact RGB pixels and mean absolute channel error ≤ 5/255. Each suite now also requires **≥ 99% exact overall and MAE ≤ 0.1/255**. Strict mode still requires every sampled RGB triple to match. Both suites currently pass regression mode and fail strict mode.

### Frozen M0 Button baseline

![Original reference](shadcn-base.png)

The original PNG and [bounds](bounds.json) are byte-for-byte unchanged from [the first M0](https://github.com/futuping/makepad-kit/tree/f02b1a4/tests/visual). The offline tests pin both SHA-256 digests. The 912 × 128 CSS pixel strip uses the live example classes with labels matching the M0 samples. Its light and dark rows each use the site's background and foreground. Each sample is centered in a fixed cell. From left to right the logical widths are 80, 104, 80, 72, 110, 62, 90, 92, 66, 78 and 70. Both rows are 64 high. Transitions were disabled. The first seven cells in each row match the six variants plus Disabled. The final four are outline sizes and excluded exactly as in the previous baseline. The extra suite below tests the filled sizes.

### Independent consumer and new captions

![Independent caption reference](shadcn-captions.png)

The [consumer](../fixtures/kit-only/examples/captions.rs) uses normal Makepad layout with no shared layout helper. The browser reference uses a 704px-wide grid, four 176px columns, 64px rows and 20px left inset. The first six instances use the six Base variant classes, followed by a disabled primary button and four filled sizes. The XS and SM size recipes replace the variant's radius with the upstream 8px rule. Verify computed radius, height, font size and 500 weight before taking a fresh reference. [Eleven boxes](captions.json) per theme include multi-word captions, a ligature, an ellipsis and a fractional type size. This set helped identify and correct the XS baseline and SM sampling issues, so treat it as a second regression fixture, not a blind holdout.

## Scoring

Centers come from DOM rectangles and Makepad's semantic tree. Each sample uses the browser rectangle's full width and height, rounding to the nearest device pixel once. Embedded ICC profiles are transformed to sRGB. Untagged Makepad pixels are treated as sRGB. There is no rescaling, search for a better offset, exclusion mask or channel tolerance in the exact rate. Transparent border space and flat fills count. The score describes the specified resting-state crops only.

For diagnostics only, the center band starts 18 physical pixels from each side and 9 from the top and bottom. Remaining pixels within 21 pixels of both a vertical and horizontal edge count as corner regions. The rest count as other edges. These are geometric bands, not perfect glyph segmentation. Every pixel belongs to exactly one band. A one-level difference means no channel differs by more than one byte value.

## Results on Apple Silicon

| Capture | RGB exact | Mismatches | Channel MAE / 255 | Largest channel delta |
|---|---:|---:|---:|---:|
| Original M0 before | 124,131 / 133,376 (93.068%) | 9,245 | 1.49630 | 142 |
| M0 after, light | 66,529 / 66,688 (99.762%) | 159 | 0.00215 | 1 |
| M0 after, dark | 66,438 / 66,688 (99.625%) | 250 | 0.00278 | 4 |
| M0 after, both | 132,967 / 133,376 (99.693%) | 409 | 0.00247 | 4 |
| New captions, both | 237,281 / 237,904 (99.738%) | 623 | 0.00219 | 4 |

The maximum logical size error in either new suite was below 0.007px. On the original suite, 395 of the 409 remaining differences are a single digital level. 150 fall in the text band, 259 near rounded corners, zero on other edges. The largest residuals are on the inner clip of the translucent dark outline. The earlier counts were 8,686, 537 and 22 respectively. The independent suite has 221 text-band differences and 402 corner differences. These results do not guarantee exact rendering at every scale, font, background or interaction state.

## Implementation notes

- Independent [test cells](../fixtures/kit-only/examples/navigation/cell.rs) use fixed-point centering. A change in one caption's advance no longer shifts every subsequent label.
- The font generator derives reusable per-glyph coverage from the original variable typeface. The Kit shader selects a quarter-device-pixel phase on the fly. [Skia's glyph key](https://github.com/google/skia/blob/main/src/core/SkGlyph.h) and [CoreText scaler](https://github.com/google/skia/blob/main/src/ports/SkScalerContext_mac_ct.cpp) explain the relevant quantization and rasterizer controls. Makepad still shapes text, draws the controls and handles actions.
- Preserve fractional foreground values until blending. The destructive tint composites in encoded Display P3, then converts to sRGB. The matrix uses the P3 and sRGB ICC D50 colorants. Disabled controls fade a quantized text layer. The palette targets neutral surfaces.
- The local gradient of the circle equation estimates edge coverage. The translucent outline uses a separate four-sample inner clip. Compare [Skia's analytic rounded rectangle](https://github.com/google/skia/blob/main/src/sksl/sksl_graphite_frag.sksl). Different GPU paths can round or cover these edges differently.
- The normal build only needs the checked-in font. It never reads the test directories. Use [the font reproducibility check](../../crates/kit/resources/fonts/README.md) after a resource update. On renderer changes, inspect differences before considering a baseline change. Never generate browser references from native output.

## Resident component reference & multi-DPI audit (`Q` · `K-001`..`K-012`)

Both frozen Button pairs (`shadcn-base.png` + `bounds.json` and `shadcn-captions.png` + `captions.json`) are locked by SHA-256 in [test_compare.py](test_compare.py). The remaining 11 resident controls (`K-001`..`K-003` and `K-005`..`K-012`) are audited against official `ui.shadcn.com/docs/components/base/*` (`base-nova`, Geist 400/500/600, neutral palette) across Light (`#FFFFFF`) & Dark (`#0A0A0A`) themes, `2.0×` & `1.25×` fractional scaling, `320px` narrow windows with long CJK/German/English copy, and dual native OS windows via [foundation.py](../scenarios/foundation.py), [forms.py](../scenarios/forms.py), [overlays.py](../scenarios/overlays.py), and [resident_audit_q.py](../scenarios/resident_audit_q.py).

| Group & Components | Reference & Computed Tokens (`shadcn/ui Base` `base-nova`) | Sampled Pixel, Fractional-DPI & Interaction Checks | Scope & Remaining Gaps |
|---|---|---|---|
| **Group 1**<br>`K-001 Label`<br>`K-002 Icon`<br>`K-003 Divider`<br>`K-005 IconButton` | `Label`: Default `14px/500`, Muted `14px/400` (`#737373` / `#A1A1A1`), Caption `12px/400`, Title `16px/600`.<br>`Icon`: `12/14/16/20px` square over `24×24` Lucide viewBox.<br>`Divider`: `1px` (`#E5E5E5` Light / `rgba(255,255,255,0.10)` Dark), vertex-snapped `max(1, round(thickness * dpi)) / dpi`.<br>`IconButton`: `24/28/32/36px` square, `8/8/10/10px` radius, `12/16/16/16px` icon, `:focus-visible` `3px` halo (`[-3..size+3]`). | `foundation.py` + `resident_audit_q.py` (`2.0×` & `1.25×`, Light & Dark): EN/ZH/mixed/empty shared baseline (`Δy ≤ 0.02px`), ellipsis full `a11y` preservation, decorative icon pruning, unbroken horizontal/vertical/labelled `Divider` scanlines (`best == span` at `1.25×`), pointer-click **`0`** outer halo pixels vs keyboard `Tab` symmetric `3px` outer halo across all 4 straight edges. | Computed-token + pixel-band + semantic parity verified on Apple Silicon Metal (`2.0×`/`1.25×`); no separate frozen Chromium PNG strip checked into `tests/visual/`. |
| **Group 2**<br>`K-006 TextInput`<br>`K-009 Field`<br>`K-007 CheckBox`<br>`K-008 Switch` | `TextInput`: `28/32/36px` height, `8/10/10px` radius, `1px` stroke (`#E5E5E5` / `rgba(255,255,255,0.15)`), `3px` focus/invalid halo (`#A1A1A180` / `#E7000B33`).<br>`Field`: vertical stack (`6px` spacing), `14px/500` label + red `*`, `32px` input, wrapped description/error.<br>`CheckBox`: `16×16px`, `4px` radius (`Off`/`On`/`Mixed`).<br>`Switch`: `32×18px` & `24×14px` pill, `~140ms` thumb tween, `label_before` deferred slot. | `forms.py` + `resident_audit_q.py` (`2.0×` & `1.25×`, Light & Dark + `320px` narrow resize): exact `28/32/36px` box heights, red destructive border/halo pixel verification, `320px` multi-line CJK/German `Field` error wrapping without shrinking `32px` input or overflowing `x + w ≤ 320px`, `KitSwitch{ width: Fill, label_before: true }` right-aligned capsule zero overflow. | Subpixel CJK/Latin drag selection & IME Enter verified on Apple Silicon + Chromium WebGL2; Linux/Windows native rasterizers pending host hardware. |
| **Group 3**<br>`K-010 Select`<br>`K-011 Tooltip`<br>`K-012 Dialog`<br>+ `KitHost` | `Select`: `32/28px` trigger, `4px` popup padding, `28px` option row (`ink_centered: false` vertical centering), `shadow-md` outer drop shadow.<br>`Tooltip`: `12×6px` inset, `≤ 260px` wrap, `6px` gap, `#000000` Light / `#FAFAFA` Dark fill + `45°` rounded diamond SDF arrow.<br>`Dialog`: `420px` width (`14px` radius), `bg-muted/50 border-t` (`60px`) footer tray, `4px/-4px` scroll-body halo allowance. | `overlays.py` + `resident_audit_q.py` (`2.0×` & `1.25×`, Light & Dark, **2 native OS windows**): measurable `Select` `shadow-md` alpha pixels outside popup bottom border; `Tooltip` reveal frame vs settled frame **`0.0px`** coordinate drift & `≤ 260px` multi-line wrap; `Dialog` bottom `KitTextInput` unclipped `3px` bottom focus halo above footer tray; dual-window `pass_id_for_area` (`codeflow_parent_id`) `sweep_lock` & `window_receives_keys` `Escape` isolation between `win_a` and `win_b`. | Verified on Apple Silicon Metal (`2.0×`/`1.25×`) & single-window Chromium WebGL2; multi-monitor mixed-DPI Win32/Wayland pending host hardware. |
