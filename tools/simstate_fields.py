#!/usr/bin/env python3
"""Emit the cfg-aware SimState field table with defining modules and owner layers."""

import argparse
import glob
import os
import re
from collections import Counter, defaultdict

DEF_RE = re.compile(
    r"^\s*(?:pub(?:\s*\([^)]*\))?\s+)?(struct|enum|union|type|trait|const|static)\s+([A-Za-z_][A-Za-z0-9_]*)",
    re.M,
)
PRIMITIVES = {
    "bool", "char", "str", "u8", "u16", "u32", "u64", "u128", "usize",
    "i8", "i16", "i32", "i64", "i128", "isize", "f32", "f64",
}
KEYWORDS = {"dyn", "mut", "const", "impl", "Self", "where"}
STD_PATHS = {
    "Vec": "std::vec::Vec", "String": "std::string::String",
    "Option": "core::option::Option", "Result": "core::result::Result",
    "HashMap": "std::collections::HashMap", "HashSet": "std::collections::HashSet",
    "VecDeque": "std::collections::VecDeque", "BTreeMap": "std::collections::BTreeMap",
    "BTreeSet": "std::collections::BTreeSet", "Box": "std::boxed::Box",
    "Rc": "std::rc::Rc", "Arc": "std::sync::Arc", "RefCell": "core::cell::RefCell",
    "Cell": "core::cell::Cell", "Instant": "std::time::Instant",
    "PathBuf": "std::path::PathBuf", "Path": "std::path::Path",
    "Duration": "std::time::Duration", "Ordering": "core::cmp::Ordering",
    "Range": "core::ops::Range", "Cow": "std::borrow::Cow",
    "PhantomData": "core::marker::PhantomData", "Weak": "std::rc::Weak",
}


def find_struct_body(src):
    start = src.index("pub struct SimState")
    open_brace = src.index("{", start)
    depth = 1
    i = open_brace + 1
    while i < len(src) and depth:
        if src.startswith("//", i):
            nl = src.find("\n", i)
            i = nl if nl != -1 else len(src)
            continue
        if src.startswith("/*", i):
            i = skip_block_comment(src, i)
            continue
        c = src[i]
        if c == '"':
            i = skip_string(src, i)
            continue
        if c == "'":
            i = skip_char_literal(src, i)
            continue
        if c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return src[open_brace + 1 : i]
        i += 1
    raise ValueError("unterminated SimState struct")


def skip_block_comment(src, i):
    depth = 1
    i += 2
    while i < len(src) and depth:
        if src.startswith("/*", i):
            depth += 1
            i += 2
        elif src.startswith("*/", i):
            depth -= 1
            i += 2
        else:
            i += 1
    return i


def skip_char_literal(src, i):
    if i + 2 < len(src) and src[i + 1] == "\\":
        end = src.find("'", i + 2)
        return end + 1 if end != -1 else len(src)
    if i + 2 < len(src) and src[i + 2] == "'":
        return i + 3
    return i + 1


def strip_comments(src):
    out = []
    i = 0
    while i < len(src):
        if src.startswith("//", i):
            nl = src.find("\n", i)
            i = nl if nl != -1 else len(src)
            continue
        if src.startswith("/*", i):
            i = skip_block_comment(src, i)
            out.append(" ")
            continue
        if src[i] == '"':
            end = skip_string(src, i)
            out.append(src[i:end])
            i = end
            continue
        out.append(src[i])
        i += 1
    return "".join(out)


def skip_string(src, i):
    j = i + 1
    while j < len(src):
        if src[j] == "\\":
            j += 2
            continue
        if src[j] == '"':
            return j + 1
        j += 1
    return len(src)


def skip_attr(src, i):
    depth = 0
    j = i
    while j < len(src):
        c = src[j]
        if c == '"':
            j = skip_string(src, j)
            continue
        if c == "[":
            depth += 1
        elif c == "]":
            depth -= 1
            if depth == 0:
                return j + 1
        j += 1
    raise ValueError("unterminated attribute")


def parse_fields(src):
    body = strip_comments(find_struct_body(src))
    fields = []
    i = 0
    while True:
        i = skip_ws(body, i)
        if i >= len(body):
            break
        attrs, i = parse_attrs(body, i)
        i = skip_ws(body, i)
        if i >= len(body):
            break
        vis, i = parse_visibility(body, i)
        name, i = parse_field_name(body, i)
        i = skip_ws(body, i)
        expect_colon(body, i)
        type_text, i = parse_type_until_comma(body, i + 1)
        fields.append({"attrs": attrs, "vis": vis, "name": name, "type": normalize(type_text)})
        if i < len(body) and body[i] == ",":
            i += 1
    return fields


def skip_ws(text, i):
    while i < len(text) and text[i].isspace():
        i += 1
    return i


def parse_attrs(text, i):
    attrs = []
    while True:
        i = skip_ws(text, i)
        if i < len(text) and text[i] == "#":
            j = skip_ws(text, i + 1)
            if j < len(text) and text[j] == "[":
                end = skip_attr(text, j)
                attrs.append(normalize(text[j + 1 : end - 1]))
                i = end
                continue
        return attrs, i


def parse_visibility(text, i):
    match = re.match(r"(?:pub(?:\s*\([^)]*\))?\s+)?", text[i:])
    return match.group(0).strip(), i + match.end()


def parse_field_name(text, i):
    match = re.match(r"([A-Za-z_][A-Za-z0-9_]*)", text[i:])
    if not match:
        raise ValueError(f"expected field name near {text[i:i + 80]!r}")
    return match.group(1), i + match.end()


def expect_colon(text, i):
    if i >= len(text) or text[i] != ":":
        raise ValueError(f"expected colon near {text[i:i + 80]!r}")


def parse_type_until_comma(text, i):
    start = i
    depth = {"(": 0, "[": 0, "{": 0, "<": 0}
    while i < len(text):
        c = text[i]
        if c == '"':
            i = skip_string(text, i)
            continue
        if c in depth:
            depth[c] += 1
        elif c in ")]}":
            depth[{")": "(", "]": "[", "}": "{"}[c]] -= 1
        elif c == ">" and not (i > 0 and text[i - 1] == "-"):
            depth["<"] = max(0, depth["<"] - 1)
        elif c == "," and all(v == 0 for v in depth.values()):
            break
        i += 1
    return text[start:i].strip(), i


def normalize(text):
    return " ".join(text.split())


def collect_defs(root):
    defs = defaultdict(list)
    for base in ("src", "crates"):
        base_path = os.path.join(root, base)
        for dirpath, dirnames, filenames in os.walk(base_path):
            dirnames[:] = [d for d in dirnames if d not in ("target", ".git")]
            for filename in filenames:
                if filename.endswith(".rs"):
                    collect_file_defs(root, os.path.join(dirpath, filename), defs)
    return defs


def collect_file_defs(root, filepath, defs):
    rel = os.path.relpath(filepath, root)
    try:
        text = open(filepath, encoding="utf-8", errors="ignore").read()
    except OSError:
        return
    clean = strip_comments(text)
    for match in DEF_RE.finditer(clean):
        line = text.count("\n", 0, match.start()) + 1
        defs[match.group(2)].append({"rel": rel, "line": line, "kind": match.group(1)})
    return


# The parts of the simulator core have one module tree: `sim_base::x` and `crate::x` are the same path.
CORE_PART = re.compile(r"^crates/sim-(?:base|system|combat|loading|items|social|frames|quests|housing)/")
CORE_NAME = re.compile(r"\bsim_(?:base|system|combat|loading|items|social|frames|quests|housing)::")


def core_places(root, rel):
    """Each place of a path `src/...` in the parts of the core."""
    parts = sorted(glob.glob(os.path.join(root, "crates", "sim-*", rel)))
    found = [path for path in parts if CORE_PART.match(os.path.relpath(path, root))]
    return found + [os.path.join(root, rel)]


def read_code(path):
    return CORE_NAME.sub("crate::", strip_comments(open(path, encoding="utf-8", errors="ignore").read()))


def module_path(rel):
    rel = CORE_PART.sub("", rel)
    if rel.startswith("src/"):
        prefix, rest = "crate::", rel[4:]
    elif rel.startswith("crates/"):
        parts = rel.split("/", 3)
        prefix = parts[1].replace("-", "_") + "::"
        rest = parts[3] if len(parts) > 3 else ""
    else:
        prefix, rest = "", rel
    rest = re.sub(r"/mod\.rs$", "", rest)
    rest = re.sub(r"\.rs$", "", rest)
    parts = [p for p in rest.split("/") if p and p not in ("lib", "core_lib")]
    return (prefix + "::".join(parts)).rstrip(":")


def owner_layer(rel):
    rel = CORE_PART.sub("", rel)
    path = "/" + rel
    if "/lua_api/state_types/" in path:
        return "core/state_types"
    if rel.startswith("src/c_api/"):
        return "c_api"
    if rel.startswith("src/lua_api/globals/real/"):
        return "lua_api::globals::real"
    if rel.startswith("src/lua_api/workarounds/"):
        return "workarounds"
    if rel.startswith("src/widget/") or rel.startswith("crates/sim-widget/"):
        return "widget"
    return "other"


def collect_imports(root, defs):
    ctx = {"imports": {}, "aliases": {}, "globs": []}
    rels = ("src/lua_api/state.rs", "src/lua_api/state/sim_state.rs", "src/lua_api/state_types/mod.rs")
    for rel in rels:
        for path in filter(os.path.exists, core_places(root, rel)):
            for stmt in re.findall(r"(?:pub\s+)?use\s+[^;]+;", read_code(path), re.S):
                parse_use_statement(stmt, module_path(rel), ctx)
    for base in ("src/c_api", "src/lua_api/globals/real", "src/lua_api/state_types"):
        for place in core_places(root, base):
            for dirpath, _, filenames in os.walk(place):
                for filename in filenames:
                    if filename.endswith(".rs"):
                        collect_reexport_file(root, os.path.join(dirpath, filename), ctx)
    expand_globs(defs, ctx)
    expand_reexport_globs(defs, ctx)
    return ctx


def collect_reexport_file(root, filepath, ctx):
    rel = os.path.relpath(filepath, root)
    text = read_code(filepath)
    pattern = r"pub(?:\s*\([^)]*\))?\s+use\s+[^;]+;"
    for stmt in re.findall(pattern, text, re.S):
        parse_use_statement(stmt, module_path(rel), ctx)


def parse_use_statement(stmt, current_mod, ctx):
    body = normalize(re.sub(r"^(?:pub(?:\s*\([^)]*\))?\s+)?use\s+", "", stmt.strip(), flags=re.S).rstrip(";"))
    if "{" in body:
        head, tail = body.split("{", 1)
        base = resolve_use_path(head.strip().rstrip(":").strip(), current_mod)
        if not base:
            return
        for item in split_top_level(tail.rsplit("}", 1)[0]):
            register_use_item(item, base, current_mod, ctx)
        return
    register_use_item(body, None, current_mod, ctx)


def split_top_level(text):
    parts = []
    depth = 0
    start = 0
    for i, c in enumerate(text):
        if c in "{([<":
            depth += 1
        elif c in "})]>":
            depth = max(0, depth - 1)
        elif c == "," and depth == 0:
            parts.append(text[start:i].strip())
            start = i + 1
    if text[start:].strip():
        parts.append(text[start:].strip())
    return parts


def register_use_item(item, base, current_mod, ctx):
    item = item.strip()
    if not item or item == "*" or item.endswith("::*"):
        path = base if base is not None else resolve_use_path(item[:-1].rstrip(":"), current_mod)
        if path:
            ctx["globs"].append((current_mod, path))
        return
    target_text = item if base is None else base + "::" + item
    parts = target_text.split(" as ")
    target = resolve_use_path(parts[0].strip(), current_mod)
    if not target:
        return
    alias = parts[1].strip() if len(parts) > 1 else parts[0].strip().split("::")[-1]
    if alias == "self":
        alias = target.split("::")[-1]
    ctx["imports"].setdefault(alias, target)
    if target != current_mod + "::" + alias:
        ctx["aliases"][current_mod + "::" + alias] = target


def resolve_use_path(path, current_mod):
    if path.startswith("crate::"):
        return path
    if path.startswith("super::"):
        return resolve_super_path(path, current_mod)
    if path.startswith(("std::", "core::", "alloc::")):
        return path
    if path in ("self", "crate"):
        return current_mod
    return current_mod + "::" + path


def expand_globs(defs, ctx):
    for _, base in ctx["globs"]:
        for name, candidates in defs.items():
            for item in candidates:
                if module_path(item["rel"]) == base:
                    ctx["imports"].setdefault(name, base + "::" + name)
                    break


def expand_reexport_globs(defs, ctx):
    changed = True
    while changed:
        changed = False
        for src_mod, dst_mod in ctx["globs"]:
            changed = add_glob_aliases(defs, ctx, src_mod, dst_mod) or changed


def add_glob_aliases(defs, ctx, src_mod, dst_mod):
    changed = False
    for key, value in list(ctx["aliases"].items()):
        if key.rsplit("::", 1)[0] != dst_mod:
            continue
        alias = src_mod + "::" + key.rsplit("::", 1)[1]
        if alias not in ctx["aliases"]:
            ctx["aliases"][alias] = value
            changed = True
    for name, candidates in defs.items():
        if any(module_path(item["rel"]) == dst_mod for item in candidates):
            alias = src_mod + "::" + name
            if alias not in ctx["aliases"]:
                ctx["aliases"][alias] = dst_mod + "::" + name
                changed = True
    return changed


def resolve_super_path(path, current_mod):
    parts = current_mod.split("::")
    rest = path
    while rest.startswith("super::"):
        parts = parts[:-1]
        rest = rest[7:]
    return "::".join(parts + ([rest] if rest else []))


def extract_ident_paths(type_text):
    return re.findall(r"(?:[A-Za-z_][A-Za-z0-9_]*::)*[A-Za-z_][A-Za-z0-9_]*", type_text)


def is_skippable(token):
    base = token.split("::")[-1]
    return base in PRIMITIVES or base in KEYWORDS


def follow_alias(token, aliases):
    seen = set()
    while token in aliases and token not in seen:
        seen.add(token)
        token = aliases[token]
    return token


def resolve_token(token, defs, ctx, current_mod):
    if token.startswith("crate::"):
        return resolve_crate_path(token, defs, ctx), None
    if token.startswith("super::"):
        full = resolve_super_path(token, current_mod)
        return resolve_crate_path(full, defs, ctx), None
    if token.startswith(("std::", "core::", "alloc::")):
        return [{"path": token, "rel": None, "layer": "other"}], None
    base = token.split("::")[-1]
    if "::" not in token and base in ctx["imports"]:
        return resolve_crate_path(ctx["imports"][base], defs, ctx), None
    candidates = defs.get(base, [])
    if len(candidates) == 1:
        item = candidates[0]
        path = module_path(item["rel"]) + "::" + base
        return [{"path": path, "rel": item["rel"], "layer": owner_layer(item["rel"])}], None
    if len(candidates) > 1:
        return [], f"ambiguous:{base}"
    if base in STD_PATHS:
        return [{"path": STD_PATHS[base], "rel": None, "layer": "other"}], None
    if "::" in token:
        return [{"path": token, "rel": None, "layer": "other"}], None
    return [], f"unresolved:{token}"


def resolve_crate_path(token, defs, ctx):
    token = follow_alias(token, ctx["aliases"])
    base = token.split("::")[-1]
    module = token.rsplit("::", 1)[0] if "::" in token else ""
    candidates = defs.get(base, [])
    for item in candidates:
        if module_path(item["rel"]) == module:
            return [{"path": token, "rel": item["rel"], "layer": owner_layer(item["rel"])}]
    if len(candidates) == 1:
        item = candidates[0]
        path = module_path(item["rel"]) + "::" + base
        return [{"path": path, "rel": item["rel"], "layer": owner_layer(item["rel"])}]
    return [{"path": token, "rel": None, "layer": "other"}]


def resolve_field(field, defs, ctx):
    resolved = []
    local_paths = []
    other_paths = []
    for token in extract_ident_paths(field["type"]):
        if is_skippable(token):
            continue
        base = token.split("::")[-1]
        if not (base[:1].isupper() or "::" in token):
            continue
        items, issue = resolve_token(token, defs, ctx, "crate::lua_api::state::sim_state")
        if issue:
            field.setdefault("issues", []).append(issue)
        for item in items:
            if item["rel"] is not None:
                if item["path"] not in local_paths:
                    local_paths.append(item["path"])
                    resolved.append(item)
            elif item["path"] not in other_paths:
                other_paths.append(item["path"])
                resolved.append(item)
    field["resolved"] = resolved
    field["local_paths"] = local_paths
    field["other_paths"] = other_paths


def escape_cell(text):
    return text.replace("|", "\\|")


def format_row(field):
    local = field["local_paths"]
    paths = local if local else field["other_paths"][:1]
    if not paths:
        paths = ["std"]
    layers = []
    for item in field["resolved"]:
        if item["rel"] is not None and item["layer"] not in layers:
            layers.append(item["layer"])
    if not layers:
        layers = ["other"]
    cfg = [a for a in field["attrs"] if a.startswith("cfg(")]
    cfg_text = "<br>".join(f"`{escape_cell(c)}`" for c in cfg) if cfg else "always"
    return (
        f"| `{field['name']}` | `{escape_cell(field['type'])}` | "
        f"`{escape_cell('<br>'.join(paths))}` | {escape_cell(', '.join(layers))} | {cfg_text} |"
    )


def summarize_fields(fields):
    counts = Counter()
    layer_counts = Counter()
    issues = Counter()
    for field in fields:
        layers = []
        for item in field["resolved"]:
            if item["rel"] is not None and item["layer"] not in layers:
                layers.append(item["layer"])
        for layer in layers or ["other"]:
            layer_counts[layer] += 1
        for issue in field.get("issues", []):
            issues[issue] += 1
        cfg = [a for a in field["attrs"] if a.startswith("cfg(")]
        counts["cfg_gated" if cfg else "unconditional"] += 1
    return counts, layer_counts, issues


def render_markdown(root, fields):
    counts, layer_counts, issues = summarize_fields(fields)
    lines = [
        "# SimState field table",
        "",
        "Generated by `tools/simstate_fields.py` from `src/lua_api/state/sim_state.rs`.",
        "",
        f"- Total fields: **{len(fields)}**",
        f"- Unconditional fields: **{counts['unconditional']}**",
        f"- cfg-gated fields: **{counts['cfg_gated']}**",
        "- Owner layer counts (fields can reference more than one layer): "
        + ", ".join(f"`{k}`={v}" for k, v in sorted(layer_counts.items())),
        "- Resolution issues: " + (", ".join(f"{k}={v}" for k, v in sorted(issues.items())) or "none"),
        "",
        "| Field | Type | Defining module path | Owner layer | cfg |",
        "|---|---|---|---|---|",
    ]
    lines.extend(format_row(field) for field in fields)
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", default=os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    parser.add_argument("--out", default="-")
    args = parser.parse_args()
    places = filter(os.path.exists, core_places(args.root, "src/lua_api/state/sim_state.rs"))
    sources = (open(place, encoding="utf-8").read() for place in places)
    fields = parse_fields(next(source for source in sources if "pub struct SimState" in source))
    defs = collect_defs(args.root)
    ctx = collect_imports(args.root, defs)
    for field in fields:
        resolve_field(field, defs, ctx)
    markdown = render_markdown(args.root, fields)
    if args.out == "-":
        print(markdown, end="")
    else:
        os.makedirs(os.path.dirname(args.out), exist_ok=True)
        open(args.out, "w", encoding="utf-8").write(markdown)


if __name__ == "__main__":
    main()
