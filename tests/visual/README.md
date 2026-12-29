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
