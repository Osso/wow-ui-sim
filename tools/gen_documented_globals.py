#!/usr/bin/env python3
"""Generate the documented `Enum` and `Constants` tables of Retail, PTR and Forever.

Source: `Blizzard_APIDocumentationGenerated` of each client, from the Blizzard UI cache.
A client gets only what its own documentation has.

The documentation writes 0 for some constants whose C++ value is not a literal
(all of `Constants.UICharacterClasses`, the weapon masks). A documented 0 is
published only when the wowless capture of the client also has 0. A constant that
names a client-internal symbol (`NUM_BAG_SLOTS`) is left out too. The tool prints
every constant that it leaves out.
"""
import argparse
import operator
import re
from pathlib import Path

from gen_classic_enums import build_label, documented, documented_files, row

PRODUCTS = {"retail": "wow", "ptr": "wowt", "wowforever": "wowf"}
OUTPUT = Path(__file__).resolve().parent.parent / "crates/sim-data-profile/data"

CONSTANT_TABLE = re.compile(r'Name = "(\w+)",\s*Type = "Constants",\s*Values\s*=\s*\{(.*?)\n\s*\},\s*\n\s*\},', re.S)
CONSTANT = re.compile(r'\{ Name = "(\w+)", Type = "(\w+)", Value = (.*?)(?:, Documentation = .*)? \},?$', re.M)
CAPTURED_ZERO = re.compile(r"    ['\"]?(\w+)['\"]?: 0")
STRING_TYPES = ("cstring", "string")
OPERATORS = {"+": operator.add, "-": operator.sub, "*": operator.mul}


def documented_constants(addons):
    """Table name -> {constant name: (type, Lua expression)}."""
    tables = {}
    for path in documented_files(addons / "Blizzard_APIDocumentationGenerated"):
        text = path.read_text(errors="replace")
        found = CONSTANT_TABLE.findall(text)
        if len(found) != text.count('Type = "Constants"'):
            raise SystemExit(f"parse mismatch in {path}")
        for name, body in found:
            values = {key: (kind, value) for key, kind, value in CONSTANT.findall(body)}
            if len(values) != body.count("Value = "):
                raise SystemExit(f"parse mismatch in {path}: {name}")
            if tables.setdefault(name, values) != values:
                raise SystemExit(f"two definitions of {name}, one in {path}")
    return tables


def captured_zeros(path):
    """`Table.Constant` names that are 0 in the `Constants` section of a wowless globals.yaml."""
    zeros, table = set(), None
    section = path.read_text().split("Constants:\n", 1)[1]
    for line in section.splitlines():
        if not line.startswith(" "):
            break
        if match := re.fullmatch(r"  (\w+):", line):
            table = match[1]
        elif match := CAPTURED_ZERO.fullmatch(line):
            zeros.add(f"{table}.{match[1]}")
    return zeros


class Resolver:
    def __init__(self, constants, enums, zeros):
        self.constants, self.enums, self.zeros = constants, enums, zeros

    def constant(self, table, name):
        """The value, or None when the documentation does not give it."""
        if name not in self.constants.get(table, {}):
            return None
        kind, text = self.constants[table][name]
        value = self.quoted(kind, text.strip('"')) if text.startswith('"') else self.expression(text)
        is_zero = value == 0 and not isinstance(value, bool)
        if is_zero and f"{table}.{name}" not in self.zeros:
            return None
        return value

    def quoted(self, kind, text):
        """A string, or the member name of an enum."""
        if kind in STRING_TYPES:
            return text
        values, _ = self.enums.get(kind, ({}, {}))
        return values.get(text)

    def expression(self, text):
        first, *rest = text.split()
        signs = rest[::2]
        if "*" in signs and set(signs) != {"*"}:
            raise SystemExit(f"operator precedence is not supported: {text}")
        value = self.term(first)
        for sign, term in zip(signs, rest[1::2], strict=True):
            right = self.term(term)
            if value is None or right is None:
                return None
            value = OPERATORS[sign](value, right)
        return value

    def term(self, text):
        if text in ("true", "false"):
            return text == "true"
        if re.fullmatch(r"-?0x[0-9A-Fa-f]+|-?\d+", text):
            return int(text, 0)
        if re.fullmatch(r"-?\d*\.\d+", text):
            return float(text)
        if match := re.fullmatch(r"Constants\.(\w+)\.(\w+)", text):
            return self.constant(*match.groups())
        if match := re.fullmatch(r"Enum\.(\w+?)(Meta)?\.(\w+)", text):
            values, meta = self.enums[match[1]]
            return (meta if match[2] else values)[match[3]]
        if re.fullmatch(r"[A-Z][A-Z_]+", text):
            return None
        raise SystemExit(f"unknown constant expression: {text}")


def resolved_constants(constants, resolver):
    resolved, omitted = {}, []
    for table, names in sorted(constants.items()):
        for name in names:
            value = resolver.constant(table, name)
            if value is None:
                omitted.append(f"{table}.{name}")
            else:
                resolved.setdefault(table, {})[name] = value
    return resolved, omitted


def rust_constant(value):
    if isinstance(value, bool):
        return f"Bool({str(value).lower()})"
    if isinstance(value, str):
        return f'Str("{value}")'
    return f"Num({float(value)!r})"


def constant_row(table, values):
    members = ", ".join(f'("{name}", {rust_constant(value)})' for name, value in values.items())
    return f'    ("{table}", &[{members}]),'


def enum_rows(enums, names):
    for name in sorted(names):
        values, meta = enums[name]
        yield row(name, values)
        yield row(f"{name}Meta", meta)


def header(builds):
    return [
        "// Generated by tools/gen_documented_globals.py. Do not edit by hand.",
        f"// Documentation: {', '.join(builds)}.",
        "",
        "#[rustfmt::skip]",
    ]


def write(name, lines):
    (OUTPUT / name).write_text("\n".join([*lines, ""]))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cache", type=Path, default=Path.home() / ".cache/wow-ui-sim/blizzard-ui")
    parser.add_argument("--wowless", type=Path, default=Path.home() / "Repos/wowless")
    args = parser.parse_args()

    enums = {client: documented(args.cache / client / "AddOns") for client in PRODUCTS}
    builds = {client: build_label(args.cache, client) for client in PRODUCTS}
    first, *others = enums.values()
    shared = {name for name in first if all(other.get(name) == first[name] for other in others)}
    write("documented_enums_shared.rs", [
        *header(builds.values()),
        "pub static SHARED_ENUMS: &[crate::EnumTable<i64>] = &[",
        *enum_rows(first, shared),
        "];",
    ])
    for client, product in PRODUCTS.items():
        constants = documented_constants(args.cache / client / "AddOns")
        zeros = captured_zeros(args.wowless / "data/products" / product / "globals.yaml")
        resolved, omitted = resolved_constants(constants, Resolver(constants, enums[client], zeros))
        write(f"documented_globals_{client}.rs", [
            *header([builds[client]])[:-1],
            "use crate::Constant::{self, Bool, Num, Str};",
            "",
            '#[path = "documented_enums_shared.rs"]',
            "mod shared;",
            "pub use shared::SHARED_ENUMS;",
            "",
            "#[rustfmt::skip]",
            "pub static CLIENT_ENUMS: &[crate::EnumTable<i64>] = &[",
            *enum_rows(enums[client], enums[client].keys() - shared),
            "];",
            "",
            "#[rustfmt::skip]",
            "pub static CONSTANTS: &[crate::EnumTable<Constant>] = &[",
            *(constant_row(table, values) for table, values in resolved.items()),
            "];",
        ])
        print(f"{client}: {len(enums[client])} enums, {sum(map(len, resolved.values()))} constants")
        print(f"  left out: {' '.join(omitted)}")


if __name__ == "__main__":
    main()
