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
