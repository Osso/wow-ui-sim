#!/usr/bin/env python3
"""Write overhang.ttf: box glyphs whose ink is wider or narrower than the advance.

Units per em 1000, every advance 500. Ink x ranges: n 50..450, f 100..900, j -300..450.
"""
import struct
from pathlib import Path

UPEM, ADVANCE, TOP = 1000, 500, 700
INK = {"n": (50, 450), "f": (100, 900), "j": (-300, 450)}
GLYPHS = [None, " ", "f", "j", "n"]


def box(x0, x1):
    header = struct.pack(">hhhhh", 1, x0, 0, x1, TOP)
    points = struct.pack(">HH4B", 3, 0, 1, 1, 1, 1)
    xs = struct.pack(">4h", x0, 0, x1 - x0, 0)
    ys = struct.pack(">4h", 0, TOP, 0, -TOP)
    data = header + points + xs + ys
    return data + b"\0" * (-len(data) % 4)


def names():
    records = [(1, "Issue89 Overhang"), (2, "Regular"), (4, "Issue89 Overhang"), (6, "Issue89Overhang")]
    strings, entries = b"", b""
    for name_id, text in records:
        raw = text.encode("utf-16-be")
        entries += struct.pack(">6H", 3, 1, 0x409, name_id, len(raw), len(strings))
        strings += raw
    return struct.pack(">3H", 0, len(records), 6 + len(entries)) + entries + strings


def cmap():
    codes = [ord(glyph) for glyph in GLYPHS[1:]] + [0xFFFF]
    deltas = [(index + 1 - code) % 65536 for index, code in enumerate(codes[:-1])] + [1]
    count = len(codes)
    search = 2 ** (count.bit_length() - 1) * 2
    body = struct.pack(">4H", count * 2, search, count.bit_length() - 1, count * 2 - search)
    body += struct.pack(f">{count}H", *codes) + b"\0\0" + struct.pack(f">{count}H", *codes)
    body += struct.pack(f">{count}H", *deltas) + b"\0\0" * count
    table = struct.pack(">3H", 4, 6 + len(body), 0) + body
    return struct.pack(">HHHHL", 0, 1, 3, 1, 12) + table


def tables():
    shapes = [box(*INK[glyph]) if glyph in INK else b"" for glyph in GLYPHS]
    offsets = [sum(map(len, shapes[:index])) for index in range(len(shapes) + 1)]
    bearings = [INK.get(glyph, (0, 0))[0] for glyph in GLYPHS]
    count = len(GLYPHS)
    os2 = struct.pack(">HhHHH11h", 4, ADVANCE, 400, 5, 0, *[0] * 11) + b"\0" * 10
    os2 += struct.pack(">4L", 1, 0, 0, 0) + b"TEST"
    os2 += struct.pack(">3H5H", 0x40, 32, 110, 800, 65336, 0, 800, 200)
    os2 += struct.pack(">2L2h3H", 1, 0, 500, 700, 0, 32, 1)
    return {
        b"OS/2": os2,
        b"cmap": cmap(),
        b"glyf": b"".join(shapes),
        b"head": struct.pack(">LLLLHHQQ4hHHhhh", 0x10000, 0x10000, 0, 0x5F0F3CF5, 0, UPEM, 0, 0,
                             -300, 0, 900, TOP, 0, 8, 2, 1, 0),
        b"hhea": struct.pack(">LhhhHhhhhhh4hhH", 0x10000, 800, -200, 0, ADVANCE, -300, -400, 900,
                             1, 0, 0, 0, 0, 0, 0, 0, count),
        b"hmtx": b"".join(struct.pack(">Hh", ADVANCE, bearing) for bearing in bearings),
        b"loca": struct.pack(f">{len(offsets)}L", *offsets),
        b"maxp": struct.pack(">L14H", 0x10000, count, 4, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0),
        b"name": names(),
        b"post": struct.pack(">LLhhLLLLL", 0x30000, 0, 0, 0, 0, 0, 0, 0, 0),
    }


def checksum(data):
    padded = data + b"\0" * (-len(data) % 4)
    return sum(struct.unpack(f">{len(padded) // 4}L", padded)) & 0xFFFFFFFF


def font():
    parts = tables()
    power = len(parts).bit_length() - 1
    search = 2**power * 16
    header = struct.pack(">LHHHH", 0x10000, len(parts), search, power, len(parts) * 16 - search)
    offset, directory, body = 12 + 16 * len(parts), b"", b""
    for tag, data in sorted(parts.items()):
        directory += tag + struct.pack(">3L", checksum(data), offset + len(body), len(data))
        body += data + b"\0" * (-len(data) % 4)
    return header + directory + body


if __name__ == "__main__":
    Path(__file__).with_name("overhang.ttf").write_bytes(font())
