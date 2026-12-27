#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["pyyaml"]
# ///
"""Generate the native method and script lists of each widget type from pinned wowless product data.

The clone must contain both revisions; its checkout does not matter. Wrath has no
wowless product, so it has no list.
"""
import argparse
import csv
import json
import subprocess
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[1]
OUT_DIR = ROOT / "crates" / "sim-data-profile" / "data"
CORRECTIONS = OUT_DIR / "widget_method_corrections.tsv"
REVISION = "74352f0cca5771652346baf862081ec87ebbe129"
# The capture of the Classic builds of the UI files: Mists 70268 and Era 70003.
CLASSIC_UI_REVISION = "3f355e4de3b285280555d8f2d140e9b508cf1c2c"
PRODUCTS = {
    "retail": ("wow", REVISION),
    "ptr": ("wowt", REVISION),
    "wowforever": ("wowf", REVISION),
    "mists": ("wow_classic", CLASSIC_UI_REVISION),
    "era": ("wow_classic_era", CLASSIC_UI_REVISION),
}


def product_yaml(repo, product, revision, name):
    source = f"{revision}:data/products/{product}/{name}"
    command = ["git", "-C", str(repo), "show", source]
    return yaml.safe_load(subprocess.run(command, check=True, stdout=subprocess.PIPE).stdout)


def read_widgets(repo, product, revision):
    objects = product_yaml(repo, product, revision, "uiobjects.yaml")
    return {
        name: {
            "parents": sorted(entry["inherits"] or {}),
            "methods": set(entry["methods"] or {}),
            "scripts": sorted(entry.get("scripts") or {}),
        }
        for name, entry in objects.items()
    }


def read_corrections():
    with CORRECTIONS.open(encoding="utf-8", newline="") as file:
        rows = list(csv.DictReader(file, delimiter="\t"))
    for row in rows:
        if row["profile"] not in PRODUCTS or not row["source"]:
            raise ValueError(f"unusable correction {row}")
    return rows


def remove_corrected(profile, widgets, corrections):
    for row in corrections:
        if row["profile"] != profile:
            continue
        methods = widgets[row["widget"]]["methods"]
        if row["remove"] not in methods:
            raise ValueError(f"stale correction {row}")
        methods.remove(row["remove"])


def rust_list(names):
    return "&[" + ", ".join(json.dumps(name) for name in names) + "]"


def render(profile, product, revision, build, widgets):
    lines = [
        f"//! Native widget methods and scripts for {profile}, product {product}.",
        f"//! Source: wowless {revision},",
        f"//! data/products/{product}/uiobjects.yaml, client build {build['version']}.{build['build']},",
        "//! without the rows of widget_method_corrections.tsv.",
        "//! Regenerate with `uv run tools/gen_widget_methods.py`.",
        "",
        "use crate::native_widget::NativeWidget;",
        "",
        "#[rustfmt::skip]",
        "pub static WIDGETS: &[NativeWidget] = &[",
    ]
    for name, widget in sorted(widgets.items()):
        parents = rust_list(widget["parents"])
        methods = rust_list(sorted(widget["methods"]))
        scripts = rust_list(widget["scripts"])
        lines.append(
            f"    NativeWidget {{ name: {json.dumps(name)}, parents: {parents}, "
            f"methods: {methods}, scripts: {scripts} }},"
        )
    return "\n".join([*lines, "];", ""])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--wowless",
        type=Path,
        default=Path.home() / "Repos" / "wowless",
        help="wowless clone (default: %(default)s)",
    )
    args = parser.parse_args()
    corrections = read_corrections()
    for profile, (product, revision) in PRODUCTS.items():
        widgets = read_widgets(args.wowless, product, revision)
        remove_corrected(profile, widgets, corrections)
        build = product_yaml(args.wowless, product, revision, "build.yaml")
        path = OUT_DIR / f"widget_methods_{profile}.rs"
        path.write_text(render(profile, product, revision, build, widgets), encoding="utf-8")
        count = sum(len(widget["methods"]) for widget in widgets.values())
        print(f"wrote {path} ({len(widgets)} widgets, {count} methods)")


if __name__ == "__main__":
    main()
