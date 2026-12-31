"""Freeze the bundled variable Inter font at the web UI's weights/optical sizes."""
import sys
import json
from pathlib import Path
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from fontTools import subset

directory = Path(sys.argv[1])
font = TTFont(directory / "font.ttf")
axes = {axis.axisTag for axis in font["fvar"].axes} if "fvar" in font else set()
metrics = {}


def save_face(instance, path):
    # Luma reads cmap, horizontal metrics, legacy kern and outlines, not layout tables.
    for tag in ("GDEF", "GPOS", "GSUB", "BASE", "vhea", "vmtx"):
        if tag in instance:
            del instance[tag]
    instance.save(path)


for weight in (350, 400, 450, 500, 550, 600, 650, 800):
    for display in (False, True):
        values = {"wght": weight} if "wght" in axes else {}
        if "opsz" in axes:
            values["opsz"] = 32 if display else 14
        instance = instantiateVariableFont(font, values, inplace=False) if axes else font
        save_face(instance, directory / f"font-{'display-' if display else ''}{weight}.ttf")
        units = instance["head"].unitsPerEm
        advances = instance["hmtx"].metrics
        metrics[f"{'display-' if display else ''}{weight}"] = {
            chr(codepoint): advances[glyph][0] / units
            for codepoint, glyph in instance.getBestCmap().items()
        }


def is_hebrew(codepoint):
    # Keep in sync with is_hebrew() in src/bidi.rs, which routes these to font-he.
    return 0x0590 <= codepoint <= 0x05FF or 0xFB1D <= codepoint <= 0xFB4F


def fallback(path, keep, family, prefix):
    font = TTFont(path)
    options = subset.Options()
    options.layout_features = []
    options.name_IDs = ["*"]
    subsetter = subset.Subsetter(options=options)
    subsetter.populate(unicodes=[codepoint for codepoint in font.getBestCmap() if keep(codepoint)])
    subsetter.subset(font)
    advances_by_weight = {}
    for weight in (400, 500):
        # Pin every other axis (Noto Sans Hebrew also has wdth) at its default.
        values = {axis.axisTag: axis.defaultValue for axis in font["fvar"].axes}
        values["wght"] = weight
        instance = instantiateVariableFont(font, values, inplace=False)
        # Derived subsets use their own family name while retaining copyright/license tables.
        style = "Regular" if weight == 400 else "Medium"
        for name_id, value in [(1, family), (2, style), (4, f"{family} {style}"),
                               (6, f"{family.replace(' ', '')}-{style}"), (16, family), (17, style)]:
            instance["name"].setName(value, name_id, 3, 1, 0x409)
        save_face(instance, directory / f"{prefix}-{weight}.ttf")
        units = instance["head"].unitsPerEm
        advances = instance["hmtx"].metrics
        advances_by_weight[weight] = {chr(cp): advances[glyph][0] / units
                                      for cp, glyph in instance.getBestCmap().items()}
    return advances_by_weight


def advance_ranges(advances):
    runs = []
    for char, width in sorted(advances.items()):
        if runs and ord(char) == ord(runs[-1][1]) + 1 and runs[-1][2] == width:
            runs[-1][1] = char
        else:
            runs.append([char, char, width])
    return runs


# Inter has no Hebrew; Hebrew comes from Noto Sans Hebrew.
hebrew = fallback(sys.argv[2], is_hebrew, "Luma HE", "font-he")
for weight in (400, 500):
    metrics[f"fallback-{weight}"] = advance_ranges(hebrew[weight])
(directory / "font-metrics.json").write_text(json.dumps(metrics, ensure_ascii=False, separators=(",", ":")), encoding="utf8")
