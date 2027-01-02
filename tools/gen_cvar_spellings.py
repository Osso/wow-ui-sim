#!/usr/bin/env python3
"""Write data/third-party/wowless/cvars-info/spellings.txt: the client spelling of CVars.

The CVar captures have lower-case names only. This list gives the spelling of each captured name
that crates/sim-base/src/cvars.yaml does not have. Sources, the first one wins: the patch pages in
data/third-party/warcraft-wiki/patch-api/sources, then quoted names, then other names
in the stock Lua files of Retail, PTR and Forever.
"""

import argparse
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CLIENTS = ("retail", "ptr", "wowforever")
OUTPUT = ROOT / "data/third-party/wowless/cvars-info/spellings.txt"
STOCK = Path.home() / ".cache/wow-ui-sim/blizzard-ui"


def captured_names():
    names = set()
    for client in CLIENTS:
        text = (ROOT / f"crates/sim-data-profile/data/third-party/wowless/cvar_profile_{client}.rs").read_text()
        names |= set(re.findall(r'^    "([^"]+)" =>', text, re.M))
    yaml = (ROOT / "crates/sim-base/src/cvars.yaml").read_text()
    spelled = re.findall(r"^['\"]?([\w.-]+)['\"]?:", yaml, re.M)
    return names - {name.lower() for name in spelled}


def source_texts():
    for page in sorted((ROOT / "data/third-party/warcraft-wiki/patch-api/sources").glob("*.wikitext")):
        yield re.findall(r"[\w.-]+", page.read_text())
    for pattern in (r"""["']([\w.-]+)["']""", r"\w+"):
        for client in CLIENTS:
            for path in sorted((STOCK / client / "AddOns").rglob("*.lua")):
                yield re.findall(pattern, path.read_text(errors="replace"))


def spellings():
    wanted, found = captured_names(), {}
    for words in source_texts():
        for word in words:
            key = word.lower()
            if key in wanted and word != key:
                found.setdefault(key, word)
    return wanted, found


def main():
    argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    ).parse_args()
    wanted, found = spellings()
    OUTPUT.write_text("".join(f"{found[key]}\n" for key in sorted(found)))
    print(f"{len(found)} of {len(wanted)} names; without a spelling: {sorted(wanted - set(found))}")


if __name__ == "__main__":
    main()
