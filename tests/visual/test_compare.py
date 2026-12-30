"""Offline tests for the visual scorer. No Makepad window is needed."""
import json
import unittest
from hashlib import sha256

from compare import HERE, measure, srgb, zone


class ComparisonTests(unittest.TestCase):
    def test_original_reference_and_rects_are_frozen(self):
        # M0 and the independent captions suite shipped before post-v0.1 additions.
        # Any change here requires explicit baseline review, never an automatic re-bless.
        for filename, expected in {
            "shadcn-base.png": "052035c9a818bdbe0d79eb22c7a5581d3d2ce242e1f3193ba872527f19562eba",
            "bounds.json": "5e3c13a83f5bf3692b42dcc30b3f823a106a5da6b6c8c20efec0fedf2a788e15",
            "shadcn-captions.png": "af2918b0fe2ac2ad44b79d6ee0da5bd99c3bf7135abcb538d486e799015526b7",
            "captions.json": "bdf5029d6afe89f126f549e6f89a1d5f6e671a9613355499261399266671e2eb",
        }.items():
            self.assertEqual(sha256((HERE / filename).read_bytes()).hexdigest(), expected)

    def test_every_reference_rectangle_counts_in_full(self):
        for stem, filename, count, expected_pixels in (
            ("base", "bounds.json", 7, 133376),
            ("captions", "captions.json", 11, 237904),
        ):
            reference = srgb(HERE / f"shadcn-{stem}.png")
            rects = json.loads((HERE / filename).read_text())
            self.assertEqual(set(rects), {"light", "dark"})
            self.assertEqual(set(rects["light"]), set(rects["dark"]))
            total = 0
            for group in rects.values():
                self.assertEqual(len(group), count)
                for box in group.values():
                    row = measure(reference, reference, box, box)
                    self.assertEqual(row["exact"], row["pixels"])
                    self.assertEqual(row["absolute_error"], 0)
                    self.assertEqual(row["peak"], 0)
                    total += row["pixels"]
            self.assertEqual(total, expected_pixels)

    def test_scorer_does_not_realign_or_ignore_the_edges(self):
        ref = srgb(HERE / "shadcn-base.png")
        box = json.loads((HERE / "bounds.json").read_text())["light"]["Default"]
        shifted = [box[0] + .5, *box[1:]]
        row = measure(ref, ref, box, shifted)
        self.assertLess(row["exact"], row["pixels"])
        bands = row["differences"]
        for key in ("text", "edge", "corner"):
            self.assertGreater(bands[key], 0)
        self.assertEqual(sum(bands[k] for k in ("text", "edge", "corner")),
                         row["pixels"] - row["exact"])
        self.assertEqual(zone(0, 0, 140, 64), "corner")
        self.assertEqual(zone(70, 31, 140, 64), "text")
        self.assertEqual(zone(70, 1, 140, 64), "edge")
