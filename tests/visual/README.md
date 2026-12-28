# Button visual reference

The baseline is the [shadcn/ui Base Button page](https://ui.shadcn.com/docs/components/base/button), sampled on 2026-12-28 with the site's default Geist / neutral styling. See [shadcn's MIT license](LICENSE-shadcn) and the [Geist provenance and license](../../crates/kit/resources/fonts/README.md).

![Reference button strip](shadcn-base.png)

## What is being compared?

The 912 × 128 CSS pixel strip is an unscaled browser capture at device scale 2. It uses the live example buttons' classes, with the labels changed to match the Gallery. Its light and dark rows each use the site's background and foreground variables. Each sample is centered in a fixed cell. From left to right the logical cell widths are 80, 104, 80, 72, 110, 62, 90, 92, 66, 78 and 70. Both rows are 64 high. Transitions were disabled for this capture. The last four controls illustrate outline sizes. The Gallery uses filled sizes, so those four are checked for height and activation separately.

The [bounds file](bounds.json) stores the browser bounding rectangles for the six text variants plus Disabled in both appearances. The native bounds come from Makepad semantics. Each comparison takes the same rectangular sample centered on its own control, rounding once to physical pixels. Embedded ICC profiles are transformed to sRGB. Untagged Makepad pixels are treated as sRGB. There is no rescaling, offset search, exclusion mask or per-channel tolerance in the exact percentage. Transparent border space is included. This is a resting-state comparison of 14 button boxes, not a whole-window similarity metric.

## Run

```sh
direnv exec . scripts/check-ui
direnv exec . python3 tests/visual/compare.py --strict
```

The first command builds a project-local Remote CLI and launches a temporary hidden Gallery on a graphical desktop. Each run writes two screenshots, semantic trees, logs and comparison results under `target/scenarios/button-*/`. The second command uses the most recent complete capture. Pass its directory explicitly to compare another run.

The standard regression guard checks each region for ≤ 0.25 logical pixel size error, equal dominant fill, ≥ 88% exact RGB pixels and mean absolute channel error ≤ 5/255. Strict mode requires every sampled RGB triple to match and is **expected to fail** at M0. With a different renderer, diagnose discrepancies before revising any baseline. Never regenerate the upstream reference from native output.

### M0 measurement on Apple Silicon

Across 133,376 sampled pixels, 124,131 matched exactly (93.068%). Mean absolute RGB channel error was 1.496/255. Maximum box width difference was 0.021 logical pixels. The most visible remaining differences are in glyph rasterization, fractional placement, and corner coverage. Hover, focus, active, icon buttons, arbitrary backgrounds, alternate fonts and other displays are outside this measurement.
