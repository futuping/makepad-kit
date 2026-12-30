# Bundled Lucide Icons

These 24×24 stroke icons come from [Lucide](https://github.com/lucide-icons/lucide) (`stroke-width="2"`, round caps and joins), the same icon set used by [shadcn/ui Base](https://ui.shadcn.com/docs/components/base/button). They are distributed under the [ISC License](LICENSE-lucide).

| Handle (`mod.kit.icons.*`) | File | Lucide name |
|---|---|---|
| `mod.kit.icons.plus` | `plus.svg` | `plus` |
| `mod.kit.icons.minus` | `minus.svg` | `minus` |
| `mod.kit.icons.check` | `check.svg` | `check` |
| `mod.kit.icons.chevron_down` | `chevron-down.svg` | `chevron-down` |
| `mod.kit.icons.chevron_left` | `chevron-left.svg` | `chevron-left` |
| `mod.kit.icons.chevron_right` | `chevron-right.svg` | `chevron-right` |
| `mod.kit.icons.ellipsis` | `ellipsis.svg` | `ellipsis` |
| `mod.kit.icons.arrow_up_down` | `arrow-up-down.svg` | `arrow-up-down` |
| `mod.kit.icons.file` | `file.svg` | `file` |
| `mod.kit.icons.folder` | `folder.svg` | `folder` |
| `mod.kit.icons.folder_open` | `folder-open.svg` | `folder-open` |
| `mod.kit.icons.panel_left` | `panel-left.svg` | `panel-left` |
| `mod.kit.icons.search` | `search.svg` | `search` |
| `mod.kit.icons.settings` | `settings.svg` | `settings` |
| `mod.kit.icons.trash` | `trash.svg` | `trash-2` |
| `mod.kit.icons.close` | `x.svg` | `x` |
| `mod.kit.icons.copy` | `copy.svg` | `copy` |
| `mod.kit.icons.info` | `info.svg` | `info` |
| `mod.kit.icons.circle_check` | `circle-check.svg` | `circle-check` |
| `mod.kit.icons.triangle_alert` | `triangle-alert.svg` | `triangle-alert` |
| `mod.kit.icons.circle_alert` | `circle-alert.svg` | `circle-alert` |
| `mod.kit.icons.eye` | `eye.svg` | `eye` |
| `mod.kit.icons.eye_off` | `eye-off.svg` | `eye-off` |
| `mod.kit.icons.maximize` | `maximize.svg` | `maximize` |
| `mod.kit.icons.scan` | `scan.svg` | `focus` |
| `mod.kit.icons.rotate_ccw` | `rotate-ccw.svg` | `rotate-ccw` |
| `mod.kit.icons.calendar` | `calendar.svg` | `calendar` |
| `mod.kit.icons.clock` | `clock.svg` | `clock` |
| `mod.kit.icons.upload` | `upload.svg` | `upload` |

## ViewBox framing note

Makepad's `DrawSvg` normalizes geometry by its computed shape bounding box rather than the `<svg viewBox>` alone. Each bundled file therefore includes a non-rendering `<rect width="24" height="24" fill="none" stroke="none"/>` so narrow or compact marks (such as `chevron-right` or `check`) preserve Lucide's 24×24 optical padding and consistent stroke weight across `12px`, `14px`, `16px` and `20px` slots.
