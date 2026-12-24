#!/usr/bin/env python3
"""Generate per-profile CVar defaults and flags from pinned wowless product data.

Usage: python3 tools/gen_cvar_profiles.py [WOWLESS_REPO]
Default repo path is ~/Repos/wowless (honoring HOME). Standard library only.
The clone must contain each revision in PRODUCTS; its checkout does not matter.
"""
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REPO = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(os.path.expanduser("~/Repos/wowless"))
OUT_DIR = ROOT / "crates" / "sim-data-profile" / "data"
REVISION = "74352f0cca5771652346baf862081ec87ebbe129"
# The last capture of product `wow` before it moved from 12.1.5 to 12.1.7.
RETAIL_12_1_5_REVISION = "10b4a6c1b19c05ca0e0742b8d904038bcf001b67"
# The capture of the Classic builds of the UI files: Mists 70268 and Era 70003.
CLASSIC_UI_REVISION = "3f355e4de3b285280555d8f2d140e9b508cf1c2c"
PRODUCTS = (
    ("retail", "wow", RETAIL_12_1_5_REVISION),
    ("ptr", "wowt", REVISION),
    ("wowforever", "wowf", REVISION),
    ("mists", "wow_classic", CLASSIC_UI_REVISION),
    ("era", "wow_classic_era", CLASSIC_UI_REVISION),
)
FLAG_BITS = {"account": 1, "character": 2, "locked": 4, "secure": 8, "readonly": 16}


def unquote(value, path, number):
    if value.startswith("'"):
        if len(value) < 2 or not value.endswith("'"):
            raise ValueError(f"{path}:{number}: unterminated single-quoted scalar")
        return value[1:-1].replace("''", "'")
    if value.startswith('"'):
        if len(value) < 2 or not value.endswith('"'):
            raise ValueError(f"{path}:{number}: unterminated double-quoted scalar")
        body = value[1:-1]
        out = []
        index = 0
        while index < len(body):
            char = body[index]
            if char != "\\":
                out.append(char)
                index += 1
                continue
            if index + 1 >= len(body):
                raise ValueError(f"{path}:{number}: trailing backslash")
            escape = body[index + 1]
            if escape == "x" and index + 3 < len(body) + 1:
                out.append(chr(int(body[index + 2 : index + 4], 16)))
                index += 4
            elif escape == "n":
                out.append("\n")
                index += 2
            elif escape == "r":
                out.append("\r")
                index += 2
            elif escape == "t":
                out.append("\t")
                index += 2
            elif escape in ('"', "\\"):
                out.append(escape)
                index += 2
            else:
                raise ValueError(f"{path}:{number}: unsupported escape \\{escape}")
        return "".join(out)
    return value


def parse_cvars(path, text):
    cvars = {}
    current = None
    for number, line in enumerate(text.splitlines(), 1):
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        if not line[0].isspace():
            if not line.rstrip().endswith(":"):
                raise ValueError(f"{path}:{number}: unsupported line {line!r}")
            current = line.rstrip()[:-1].strip()
            if current in cvars:
                raise ValueError(f"{path}:{number}: duplicate CVar {current}")
            cvars[current] = {"flags": 0, "default": None}
        elif line.startswith("  ") and not line.startswith("   "):
            if current is None:
                raise ValueError(f"{path}:{number}: field outside CVar")
            key, separator, raw = line.strip().partition(":")
            value = raw.strip()
            if not separator:
                raise ValueError(f"{path}:{number}: missing separator")
            if key == "default":
                cvars[current]["default"] = unquote(value, path, number)
            elif key in FLAG_BITS:
                if value != "true":
                    raise ValueError(f"{path}:{number}: unsupported flag value {value!r}")
                cvars[current]["flags"] |= FLAG_BITS[key]
            else:
                raise ValueError(f"{path}:{number}: unsupported field {key!r}")
    return cvars


def rust_string(value):
    out = ['"']
    for char in value:
        if char == "\\":
            out.append("\\\\")
        elif char == '"':
            out.append('\\"')
        elif char == "\n":
            out.append("\\n")
        elif char == "\r":
            out.append("\\r")
        elif char == "\t":
            out.append("\\t")
        elif ord(char) < 0x20 or ord(char) == 0x7f:
            out.append(f"\\x{ord(char):02x}")
        else:
            out.append(char)
    out.append('"')
    return "".join(out)


def product_file(commit, product, name):
    source = f"{commit}:data/products/{product}/{name}"
    command = ["git", "-C", str(REPO), "show", source]
    return subprocess.run(command, check=True, stdout=subprocess.PIPE, encoding="utf-8").stdout


def capture_build(commit, product):
    fields = {}
    for line in product_file(commit, product, "build.yaml").splitlines():
        key, _, value = line.partition(":")
        fields[key] = value.strip().strip("'")
    return f"{fields['version']}.{fields['build']}"


def render(profile, product, commit):
    data = parse_cvars(f"{product}/cvars.yaml", product_file(commit, product, "cvars.yaml"))
    lines = [
        f"//! Native CVar defaults and flags for {profile}, product {product}.",
        f"//! Source: wowless {commit},",
        f"//! data/products/{product}/cvars.yaml, client build {capture_build(commit, product)}.",
        "//! Regenerate with `python3 tools/gen_cvar_profiles.py`.",
        "",
        "#[rustfmt::skip]",
        "pub static CVARS: phf::Map<&'static str, crate::CvarProfile> = phf::phf_map! {",
    ]
    for name in sorted(data):
        entry = data[name]
        default = "None" if entry["default"] is None else f"Some({rust_string(entry['default'])})"
        flags = entry["flags"]
        lines.append(
            f"    {rust_string(name)} => crate::CvarProfile {{ default: {default}, flags: {flags} }},"
        )
    lines += ["};", ""]
    path = OUT_DIR / f"cvar_profile_{profile}.rs"
    path.write_text("\n".join(lines))
    print(f"wrote {path} ({len(data)} entries)")


def main():
    for profile, product, commit in PRODUCTS:
        render(profile, product, commit)


if __name__ == "__main__":
    main()
