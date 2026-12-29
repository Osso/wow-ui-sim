#!/usr/bin/env python3
"""Write the self-made test fonts: every glyph with ink is a box.

Units per em 1000, ascender 800, descender -200.
- overhang.ttf: ink wider or narrower than the advance.
- ascii.ttf: ASCII and e acute. The dot and the space are half as wide as the letters, and the
  ink of `gjpqy,` ends below the descender.
- kern.ttf: advances with a fraction at 10 px, and a `kern` table.
"""
import struct
from dataclasses import dataclass, field
from pathlib import Path

UPEM, ADVANCE = 1000, 500


@dataclass
class Face:
    family: str
    # Character: (advance, None or the ink box x0, y0, x1, y1).
    glyphs: dict
    # (left, right): the pair value of the `kern` table; no table without pairs.
    kerning: dict = field(default_factory=dict)

    def advances(self):
        return [ADVANCE, *(advance for advance, _ in self.glyphs.values())]

    def inks(self):
        return [None, *(ink for _, ink in self.glyphs.values())]


def ascii_glyph(char):
    if char == " ":
        return (250, None)
    if char == ".":
        return (250, (50, 0, 200, 100))
    return (ADVANCE, (50, -300 if char in "gjpqy," else 0, 450, 700))


OVERHANG = Face("Issue89 Overhang", {
    " ": (ADVANCE, None),
    "f": (ADVANCE, (100, 0, 900, 700)),
    "j": (ADVANCE, (-300, 0, 450, 700)),
    "n": (ADVANCE, (50, 0, 450, 700)),
})
ASCII = Face("Test Ascii", {char: ascii_glyph(char) for char in [*map(chr, range(32, 127)), "\u00e9"]})

KERN = Face("Test Kern", {
    " ": (300, None),
    "A": (740, (50, 0, 700, 700)),
    "V": (700, (0, 0, 700, 700)),
}, {("A", "A"): 90, ("A", "V"): -60, ("V", "A"): -120})


def box(x0, y0, x1, y1):
    header = struct.pack(">hhhhh", 1, x0, y0, x1, y1)
    points = struct.pack(">HH4B", 3, 0, 1, 1, 1, 1)
    xs = struct.pack(">4h", x0, 0, x1 - x0, 0)
    ys = struct.pack(">4h", y0, y1 - y0, 0, y0 - y1)
    data = header + points + xs + ys
    return data + b"\0" * (-len(data) % 4)


def names(family):
    records = [(1, family), (2, "Regular"), (4, family), (6, family.replace(" ", ""))]
    strings, entries = b"", b""
    for name_id, text in records:
        raw = text.encode("utf-16-be")
        entries += struct.pack(">6H", 3, 1, 0x409, name_id, len(raw), len(strings))
        strings += raw
    return struct.pack(">3H", 0, len(records), 6 + len(entries)) + entries + strings


def cmap(chars):
    codes = [ord(char) for char in chars] + [0xFFFF]
    deltas = [(index + 1 - code) % 65536 for index, code in enumerate(codes[:-1])] + [1]
    count = len(codes)
    search = 2 ** (count.bit_length() - 1) * 2
    body = struct.pack(">4H", count * 2, search, count.bit_length() - 1, count * 2 - search)
    body += struct.pack(f">{count}H", *codes) + b"\0\0" + struct.pack(f">{count}H", *codes)
    body += struct.pack(f">{count}H", *deltas) + b"\0\0" * count
    table = struct.pack(">3H", 4, 6 + len(body), 0) + body
    return struct.pack(">HHHHL", 0, 1, 3, 1, 12) + table


def kern(face):
    indices = {char: index + 1 for index, char in enumerate(face.glyphs)}
    pairs = sorted((indices[left], indices[right], value)
                   for (left, right), value in face.kerning.items())
    power = len(pairs).bit_length() - 1
    search = 2**power * 6
    body = struct.pack(">4H", len(pairs), search, power, len(pairs) * 6 - search)
    body += b"".join(struct.pack(">HHh", *pair) for pair in pairs)
    return struct.pack(">5H", 0, 1, 0, 6 + len(body), 1) + body


def tables(face):
    advances, inks = face.advances(), face.inks()
    shapes = [box(*ink) if ink else b"" for ink in inks]
    offsets = [sum(map(len, shapes[:index])) for index in range(len(shapes) + 1)]
    bearings = [ink[0] if ink else 0 for ink in inks]
    x_min, y_min = (min(ink[at] for ink in inks if ink) for at in (0, 1))
    x_max, y_max = (max(ink[at] for ink in inks if ink) for at in (2, 3))
    right = min(advance - ink[2] for advance, ink in zip(advances, inks) if ink)
    count = len(inks)
    os2 = struct.pack(">HhHHH11h", 4, ADVANCE, 400, 5, 0, *[0] * 11) + b"\0" * 10
    os2 += struct.pack(">4L", 1, 0, 0, 0) + b"TEST"
    os2 += struct.pack(">3H5H", 0x40, 32, max(map(ord, face.glyphs)), 800, 65336, 0, 800, 200)
    os2 += struct.pack(">2L2h3H", 1, 0, 500, 700, 0, 32, 1)
    parts = {
        b"OS/2": os2,
        b"cmap": cmap(face.glyphs),
        b"glyf": b"".join(shapes),
        b"head": struct.pack(">LLLLHHQQ4hHHhhh", 0x10000, 0x10000, 0, 0x5F0F3CF5, 0, UPEM, 0, 0,
                             x_min, y_min, x_max, y_max, 0, 8, 2, 1, 0),
        b"hhea": struct.pack(">LhhhHhhhhhh4hhH", 0x10000, 800, -200, 0, max(advances), x_min,
                             right, x_max, 1, 0, 0, 0, 0, 0, 0, 0, count),
        b"hmtx": b"".join(struct.pack(">Hh", *metrics) for metrics in zip(advances, bearings)),
        b"loca": struct.pack(f">{len(offsets)}L", *offsets),
        b"maxp": struct.pack(">L14H", 0x10000, count, 4, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0),
        b"name": names(face.family),
        b"post": struct.pack(">LLhhLLLLL", 0x30000, 0, 0, 0, 0, 0, 0, 0, 0),
    }
    if face.kerning:
        parts[b"kern"] = kern(face)
    return parts


def checksum(data):
    padded = data + b"\0" * (-len(data) % 4)
    return sum(struct.unpack(f">{len(padded) // 4}L", padded)) & 0xFFFFFFFF


def font(face):
    parts = tables(face)
    power = len(parts).bit_length() - 1
    search = 2**power * 16
    header = struct.pack(">LHHHH", 0x10000, len(parts), search, power, len(parts) * 16 - search)
    offset, directory, body = 12 + 16 * len(parts), b"", b""
    for tag, data in sorted(parts.items()):
        directory += tag + struct.pack(">3L", checksum(data), offset + len(body), len(data))
        body += data + b"\0" * (-len(data) % 4)
    return header + directory + body


if __name__ == "__main__":
    for name, face in (("overhang.ttf", OVERHANG), ("ascii.ttf", ASCII), ("kern.ttf", KERN)):
        Path(__file__).with_name(name).write_bytes(font(face))
