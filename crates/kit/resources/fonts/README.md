# Geist 1.800

Copyright 2024 The Geist Project Authors. Distributed under the [SIL Open Font License 1.1](OFL.txt).

These files are static instances of the [Google Fonts Geist variable TTF](https://github.com/google/fonts/blob/87a44ad3d4535f7b3a5a715a08e8944f144afd06/ofl/geist/Geist%5Bwght%5D.ttf). The upstream TTF has SHA-256 `73894e0448cae90a92b6c2f8732b7bb9acb7b94c418bff559dad4a18e1de9659`.

The [shadcn Button reference](https://ui.shadcn.com/docs/components/base/button) used Geist Medium at 14 CSS pixels in the default size. At weights 400, 500 and 600, all printable ASCII glyphs in these TTF files matched the outlines and advances of the [reference Latin font](https://ui.shadcn.com/_next/static/immutable/media/605ce01b664af129-s.p.0zr6hhvz-h9nw.woff2). Rasterization and kerning can still vary across renderers.

To reproduce from a local copy of the upstream file, use Python with Nix-provided fontTools 4.66.0. Each output retains the source glyph coverage and naming metadata for its weight.

```python
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

for weight, style in [(400, "Regular"), (500, "Medium"), (600, "SemiBold")]:
    font = TTFont("Geist[wght].ttf", recalcTimestamp=False)
    static = instantiateVariableFont(font, {"wght": weight}, updateFontNames=True)
    static.save(f"Geist-{style}.ttf")
```

## KitText button strikes

`KitText-Medium.ttf` is a renamed, OFL-licensed derivative of the same locked Geist variable font. It is a private rendering resource for KitButton. Use the regular Geist files for system installation and other controls. The normal Makepad development environment needs no font compiler and the running app never uses the browser or the reference images.

[The generator](../../../../scripts/build-button-font.py) takes the original variable TTF, preserves fractional advances by expanding its design grid to 10,000 units/em before freezing weight 500, and asks CoreText for coverage at four horizontal quarter-pixel positions. It covers printable ASCII, Latin-1, punctuation and common ligatures. No strings, screenshots or measured button positions are inputs. The full outlines remain for other characters and sizes.

The private sbix strikes contain four **coverage** samples per pixel in RGBA order, at phases 0, ¼, ½ and ¾. The first two texels of each tile contain a format marker and the origin, baseline and em size in fifths. The [shader](../../src/components/button.rs) recognizes the marker, uses the actual glyph position, and applies the live foreground and theme. It leaves unrelated color glyphs alone. The two-pixel color-atlas guard band is an assumption of the [pinned Makepad rasterizer](https://github.com/makepad/makepad/blob/15cf31c3a0f67f762acf7c382b8322554b6415d3/libs/font_core/src/raster.rs). Check it on upgrades.

The masks cover 12px, 12.8px and 14px at 1×, 2× and 3×. Empty strikes adjacent to these sizes keep the vector path available. The fractional size uses a 13px nominal run scaled by 12.8/13. A non-matching scale can use vector outlines or interpolated coverage. The resource adds about 1.24 MiB to the checkout.

Maintainers on Apple Silicon can validate the artifact from the repository root.

```sh
nix develop .#fonts --no-update-lock-file --command python3 scripts/build-button-font.py --check
```

Omit `--check` only for an intentional rebuild, then review the visual tests. The font inputs and Python tools are locked. CoreText is provided by the host and can change between OS versions. The M0 check used macOS 27.0.1 and fontTools 4.66.0, producing SHA-256 `d87f43ccecddfbab10a10af876d445eb5d3255f5e584dbe71d995575baa91f56`.

## Google Noto Sans SC 3-tier CJK slices

`NotoSansSC-Tier0.ttf`, `NotoSansSC-Core.ttf`, and `NotoSansSC-Ext.ttf` are deterministic static weight-400 TrueType (`glyf`) slices of Google's [Noto Sans SC variable TTF](https://github.com/google/fonts/blob/87a44ad3d4535f7b3a5a715a08e8944f144afd06/ofl/notosanssc/NotoSansSC%5Bwght%5D.ttf) (upstream SHA-256 `a3041811a78c361b1de50f953c805e0244951c21c5bd412f7232ef0d899af0da`), distributed under the [SIL Open Font License 1.1](OFL.txt) (`(c) 2014-2021 Adobe, with Reserved Font Name 'Source'`).

To eliminate `.notdef` (`☒`) fallback flashes on cold or hard-refreshed (`Ctrl+Shift+R`) WebGL2 loads while pairing `Geist` with modern sans-serif CJK UI typography across Web and Native Desktop, [scripts/build-cjk-fonts.py](../../../../scripts/build-cjk-fonts.py) partitions all non-ASCII glyphs into three disjoint tiers with `hhea`/`OS/2` line-box metrics (`1005 / -295` @ `1000 upem`) aligned 1:1 to `Geist`:

- `NotoSansSC-Tier0.ttf` (`412,712` bytes, SHA-256 `13fc71dbecae9caa0210993299e1f50ee372ce7b1f404699bf5ea357b144760a`): Top ~1,850 highest-frequency Simplified & Traditional Chinese characters + full CJK punctuation, prefetched concurrently with WebAssembly startup.
- `NotoSansSC-Core.ttf` (`2,590,160` bytes, SHA-256 `ccd1720c573683fcced75e3a7dddf0656f738b0470fae158f0eecb2ba1d5c0ba`): Disjoint remainder of GB2312 L1+L2, Big5 Level-1 Common Traditional, Hiragana, Katakana, and Bopomofo.
- `NotoSansSC-Ext.ttf` (`7,453,620` bytes, SHA-256 `a7b7ec2fc6f41de53a6fd05dd10d5efd0eb17968204eb323a17895cc05310e3c`): Disjoint remainder of all 30,795 non-ASCII `Noto Sans SC` glyphs.

Validate reproducibly with:

```sh
nix develop .#fonts --no-update-lock-file --command python3 scripts/build-cjk-fonts.py --check
```
