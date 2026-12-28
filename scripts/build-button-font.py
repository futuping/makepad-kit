"""Create the optional CoreText coverage strikes for Kit's native text shader.

Run on macOS with: nix develop .#fonts --command python3 scripts/build-button-font.py
No web page, reference image, screenshot, UI text or component coordinates are inputs.
"""

import argparse
from contextlib import ExitStack
from ctypes import (
    CDLL, Structure, byref, c_bool, c_char_p, c_double, c_int, c_size_t,
    c_uint, c_uint32, c_ushort, c_void_p, memset, sizeof,
)
from hashlib import sha256
from io import BytesIO
from math import ceil
import os
from pathlib import Path

from fontTools.ttLib import TTFont, newTable
from fontTools.ttLib.scaleUpem import scale_upem
from fontTools.ttLib.tables.sbixGlyph import Glyph
from fontTools.ttLib.tables.sbixStrike import Strike
from fontTools.varLib.instancer import instantiateVariableFont
from PIL import Image

FACE = Path(__file__).resolve().parents[1] / "crates/kit/resources/fonts/KitText-Medium.ttf"
DIGEST = "73894e0448cae90a92b6c2f8732b7bb9acb7b94c418bff559dad4a18e1de9659"
STRIKES = (12, 12.8, 14, 24, 25.6, 28, 36, 38.4, 42)
# In the first transparent texel, outside the drawable glyph. The shader
# distinguishes these four-plane masks from ordinary color emoji.
TAG = bytes((0x61, 0x67, 0xCD, 0))


class Point(Structure):
    _fields_ = [("x", c_double), ("y", c_double)]


def framework(name):
    return CDLL(f"/System/Library/Frameworks/{name}.framework/{name}")


def bind(lib, name, result, *args):
    f = getattr(lib, name)
    f.argtypes = args
    f.restype = result
    return f


class Rasterizer:
    def __init__(self, stack, source):
        cf = framework("CoreFoundation")
        cg = framework("CoreGraphics")
        ct = framework("CoreText")
        release = bind(cf, "CFRelease", None, c_void_p)

        def create(lib, name, types, *args):
            value = bind(lib, name, c_void_p, *types)(*args)
            if not value:
                raise RuntimeError(f"{name} failed")
            stack.callback(release, value)
            return value

        self.create = create
        self.cg, self.ct = cg, ct
        data = create(cf, "CFDataCreate", [c_void_p, c_char_p, c_size_t], None, source, len(source))
        provider = create(cg, "CGDataProviderCreateWithCFData", [c_void_p], data)
        face = create(cg, "CGFontCreateWithDataProvider", [c_void_p], provider)
        raw = create(ct, "CTFontCreateWithGraphicsFont",
                     [c_void_p, c_double, c_void_p, c_void_p], face, 14., None, None)
        desc = create(ct, "CTFontCopyFontDescriptor", [c_void_p], raw)
        axis = c_int(int.from_bytes(b"wght", "big"))
        tag = create(cf, "CFNumberCreate", [c_void_p, c_int, c_void_p], None, 3, byref(axis))
        self.descriptor = create(ct, "CTFontDescriptorCreateCopyWithVariation",
                                 [c_void_p, c_void_p, c_double], desc, tag, 500.)
        self.buffers = []  # Keep backing memory alive until CoreGraphics releases the contexts.
        self.rgb = create(cg, "CGColorSpaceCreateDeviceRGB", [])
        self.draw = bind(ct, "CTFontDrawGlyphs", None, c_void_p, c_void_p, c_void_p, c_size_t, c_void_p)

    def strike(self, ppem):
        # Keep four samples per texel, one for each horizontal quarter-pixel phase.
        # Height distinguishes different strikes even for narrow glyphs in the atlas.
        self.font = self.create(self.ct, "CTFontCreateWithFontDescriptor",
                                [c_void_p, c_double, c_void_p], self.descriptor, ppem, None)
        self.ppem = ppem
        self.width = ceil(3 * ppem) + 12
        self.height = ceil(1.6 * ppem) + 8
        self.left = ceil(0.35 * ppem) + 3
        self.baseline = self.height - ceil(0.4 * ppem) - 4
        self.raw = (c_uint32 * (self.width * self.height))()
        self.buffers.append(self.raw)
        self.context = self.create(
            self.cg, "CGBitmapContextCreate",
            [c_void_p, c_size_t, c_size_t, c_size_t, c_size_t, c_void_p, c_uint],
            self.raw, self.width, self.height, 8, self.width * 4, self.rgb, 0x2006,
        )
        for setting, flag in (
            ("AllowsFontSubpixelQuantization", False), ("ShouldSubpixelQuantizeFonts", False),
            ("AllowsFontSubpixelPositioning", True), ("ShouldSubpixelPositionFonts", True),
            ("ShouldAntialias", True), ("ShouldSmoothFonts", False),
        ):
            bind(self.cg, "CGContextSet" + setting, None, c_void_p, c_bool)(self.context, flag)
        bind(self.cg, "CGContextSetGrayFillColor", None, c_void_p, c_double, c_double)(
            self.context, 0., 1.
        )

    def glyph(self, name, gid):
        glyph = c_ushort(gid)
        tile = bytearray(self.width * self.height * 4)
        for phase in range(4):
            memset(self.raw, 255, sizeof(self.raw))
            point = Point(self.left + phase / 4, self.height - self.baseline)
            self.draw(self.font, byref(glyph), byref(point), 1, self.context)
            # Native BGRA pixels are opaque grayscale, rendered black on white.
            tile[phase::4] = bytes(255 - value for value in bytes(self.raw)[0::4])
        # Crop only the scratch space around this glyph, preserving integer
        # bearings and two pixels of guard space around its coverage.
        image = Image.frombytes("RGBA", (self.width, self.height), bytes(tile))
        bounds = image.getbbox(alpha_only=False)
        if not bounds:
            return None
        first, top, last, bottom = bounds
        if first == 0 or last == self.width or top == 0 or bottom == self.height:
            raise ValueError(f"{name} reaches rasterizer boundary")
        left, right = max(0, first - 2), min(self.width, last + 2)
        image = image.crop((left, 0, right, self.height))
        image.putpixel((0, 0), tuple(TAG))
        # Signed origin, baseline, and ppem in fifths. Restore fractional
        # strikes (e.g. 12.8px at 2x) after the integer sbix size lookup.
        image.putpixel((1, 0), (128 + self.left - left, self.baseline, round(self.ppem * 5), 0))
        png = BytesIO()
        image.save(png, format="PNG", compress_level=9)
        return Glyph(glyphName=name, graphicType="png ", imageData=png.getvalue(),
                     originOffsetX=left - self.left, originOffsetY=self.baseline - self.height)


def generate(source):
    if sha256(source).hexdigest() != DIGEST:
        raise ValueError("Unexpected Geist version")
    face = TTFont(BytesIO(source), recalcTimestamp=False)
    # Preserve sub-unit design metrics while freezing the weight axis.
    scale_upem(face, 10000)
    face = instantiateVariableFont(face, {"wght": 500}, updateFontNames=True)
    for item in face["name"].names:
        if item.nameID in (1, 3, 4, 6, 16, 21, 25):
            item.string = item.toUnicode().replace("Geist", "KitText").encode(item.getEncoding())
    cmap = face.getBestCmap()
    names = {name for char, name in cmap.items()
             if 0x21 <= char <= 0x7e or 0xa1 <= char <= 0xff or 0x2010 <= char <= 0x203a}
    # Shaping can replace ASCII sequences with an unmapped glyph, e.g. fi or fl.
    for lookup in face["GSUB"].table.LookupList.Lookup:
        if lookup.LookupType == 4:
            for sub in lookup.SubTable:
                for lead, rules in sub.ligatures.items():
                    for rule in rules:
                        if lead in names and set(rule.Component) <= names:
                            names.add(rule.LigGlyph)
    table = face["sbix"] = newTable("sbix")
    # Kit sizes select ceil(ppem) at 1x, 2x and 3x. The pinned ttf-parser
    # selects the next larger strike for unlisted sizes and clamps at
    # the extremes. Empty neighbors retain vector fallback.
    for size in STRIKES:
        for ppem in (ceil(size) - 1, ceil(size) + 1):
            table.strikes[ppem] = Strike(ppem=ppem)
    with ExitStack() as stack:
        renderer = Rasterizer(stack, source)
        for size in STRIKES:
            renderer.strike(size)
            strike = table.strikes[ceil(size)] = Strike(ppem=ceil(size))
            for name in sorted(names):
                if mask := renderer.glyph(name, face.getGlyphID(name)):
                    strike.glyphs[name] = mask
    out = BytesIO()
    face.save(out)
    result = out.getvalue()
    check = TTFont(BytesIO(result))
    assert check.getBestCmap() == cmap
    for size in STRIKES:
        assert check["sbix"].strikes[ceil(size)].glyphs["A"].graphicType == "png "
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Compare with the checked-in font")
    args = parser.parse_args()
    generated = generate(Path(os.environ["GEIST_SOURCE"]).read_bytes())
    print(FACE.name, len(generated), sha256(generated).hexdigest())
    if args.check:
        if generated != FACE.read_bytes():
            raise SystemExit("Different strikes. Check the CoreText version and inspect before replacing.")
    else:
        FACE.write_bytes(generated)
