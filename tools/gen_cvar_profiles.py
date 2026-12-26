#!/usr/bin/env python3
"""Generate per-profile CVar defaults and flags from pinned wowless product data, and the name list.

Reads each revision in PRODUCTS from the git history of a wowless clone. The
clone needs its history; its checkout does not matter. Standard library only.
The name list has the CVars of all clients: the products, src/cvars.yaml and the
client blocks of src/cvars.rs.
"""
import argparse
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_REPO = Path.home() / "Repos/wowless"
OUT_DIR = ROOT / "crates" / "sim-data-profile" / "data"
SIMULATOR_CVARS = ROOT / "src" / "cvars.rs"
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


def git(repo, *arguments):
    return subprocess.run(["git", "-C", str(repo), *arguments], capture_output=True, encoding="utf-8")


def require_history(repo):
    """Stop before any output when the clone lacks a pinned revision."""
    shallow = git(repo, "rev-parse", "--is-shallow-repository")
    if shallow.returncode != 0:
        raise SystemExit(f"error: {repo} is not a git clone: {shallow.stderr.strip()}")
    revisions = dict.fromkeys(commit for _, _, commit in PRODUCTS)
    missing = [commit for commit in revisions if git(repo, "cat-file", "-e", f"{commit}^{{commit}}").returncode != 0]
    if not missing:
        return
    command = f"git -C {repo} fetch" + (" --unshallow" if shallow.stdout.strip() == "true" else "")
    kind = "is a shallow clone and" if "--unshallow" in command else "is out of date:"
    raise SystemExit(f"error: {repo} {kind} lacks {', '.join(missing)}\nrun: {command}")


def product_file(repo, commit, product, name):
    source = f"{commit}:data/products/{product}/{name}"
    result = git(repo, "show", source)
    if result.returncode != 0:
        raise SystemExit(f"error: {repo}: {result.stderr.strip()}")
    return result.stdout


def capture_build(repo, commit, product):
    fields = {}
    for line in product_file(repo, commit, product, "build.yaml").splitlines():
        key, _, value = line.partition(":")
        fields[key] = value.strip().strip("'")
    return f"{fields['version']}.{fields['build']}"


def render(repo, profile, product, commit):
    data = parse_cvars(f"{product}/cvars.yaml", product_file(repo, commit, product, "cvars.yaml"))
    lines = [
        f"//! Native CVar defaults and flags for {profile}, product {product}.",
        f"//! Source: wowless {commit},",
        f"//! data/products/{product}/cvars.yaml, client build {capture_build(repo, commit, product)}.",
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
    return data


def simulator_names(source):
    """The names in the client blocks of cvars.rs: the first string of a pair and each string of a list."""
    start = source.index("fn server_mirrored_store_defaults")
    blocks = source[start : source.index("#[cfg(test)]\nmod ", start)]
    lists = " ".join(re.findall(r"for name in \[([^\]]*)\]", blocks))
    first = re.findall(r'(?:^\s*|\(|let name = )"([A-Za-z_]\w*)"', blocks, re.MULTILINE)
    return first + re.findall(r'"(\w+)"', lists)


def render_names(products):
    yaml = SIMULATOR_CVARS.with_suffix(".yaml")
    names = {*parse_cvar_keys(yaml.read_text()), *simulator_names(SIMULATOR_CVARS.read_text())}
    names = sorted({name.lower() for name in names.union(*products)})
    lines = [
        "//! The lower-case names of the built-in CVars of all clients: the `cvar_profile_*` tables,",
        "//! `src/cvars.yaml` and the client blocks of `src/cvars.rs`.",
        "//! Regenerate with `python3 tools/gen_cvar_profiles.py`.",
        "",
        "#[rustfmt::skip]",
        f"pub static CVAR_NAMES: [&str; {len(names)}] = [",
        *(f"    {rust_string(name)}," for name in names),
        "];",
        "",
    ]
    path = OUT_DIR / "cvar_names.rs"
    path.write_text("\n".join(lines))
    print(f"wrote {path} ({len(names)} names)")


def parse_cvar_keys(text):
    """The keys of src/cvars.yaml, which has one `name: value` on each line."""
    lines = (line for line in text.splitlines() if line.strip() and not line.startswith(("#", " ")))
    return [line.partition(":")[0].strip("\"'") for line in lines]


def parse_args():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument(
        "wowless_repo",
        nargs="?",
        type=Path,
        default=DEFAULT_REPO,
        help="wowless clone with history, not a shallow clone (default: %(default)s)",
    )
    return parser.parse_args()


def main():
    repo = parse_args().wowless_repo
    require_history(repo)
    render_names([render(repo, *product) for product in PRODUCTS])


if __name__ == "__main__":
    main()
