#!/usr/bin/env python3
"""Generate src/xml/warning_schema.rs from wowless product XML schemas."""

from pathlib import Path

ROOT = Path.home() / "Repos/wowless/data/products"
OUT = Path(__file__).resolve().parents[1] / "src/xml/warning_schema.rs"

PRODUCTS = {
    "MAINLINE": "wow",
    "MAINLINE_PTR": "wowt",
    "FOREVER": "wowf",
    "CLASSIC": "wow_classic",
    "CLASSIC_ERA": "wow_classic_era",
    "ANNIVERSARY": "wow_anniversary",
}

SCRIPT_TYPE_PRODUCTS = {
    "MAINLINE": "wow",
    "MAINLINE_PTR": "wowt",
    "FOREVER": "wowf",
    "CLASSIC": "wow_classic",
    "CLASSIC_ERA": "wow_classic_era",
    "ANNIVERSARY": "wow_anniversary",
}


def runtime_lines(lines):
    active = False
    result = []
    for line in lines:
        if line == "runtime:":
            active = True
            continue
        if active and line and not line.startswith(" "):
            break
        if active:
            result.append(line)
    return result


def runtime_flag(lines, key):
    for line in lines:
        if line.startswith("  ") and not line.startswith("    "):
            name, _, value = line.strip().partition(":")
            if name == key:
                return value.strip() == "true"
    return False


def runtime_warners(lines):
    warners = []
    in_warners = False
    for line in lines:
        if line.startswith("  ") and not line.startswith("    "):
            in_warners = line.strip() == "warners:"
        elif in_warners and line.startswith("    ") and line.strip().endswith(":"):
            warners.append(line.strip()[:-1])
    return sorted(warners)


def runtime_config(product):
    lines = runtime_lines((ROOT / product / "config.yaml").read_text().splitlines())
    flags = [
        runtime_flag(lines, key)
        for key in (
            "bareScriptWarning",
            "duplicatefileload",
            "scripterror",
            "createframetaint",
        )
    ]
    return flags[0], flags[1], flags[2], flags[3], runtime_warners(lines)


def script_types(product):
    return [
        line[:-1]
        for line in (ROOT / product / "scripttypes.yaml").read_text().splitlines()
        if line and not line.startswith(" ")
    ]


def parse_blocks(text):
    lines = text.splitlines()
    blocks = {}
    i = 0
    while i < len(lines):
        line = lines[i]
        if line and not line.startswith(" ") and line.endswith(":"):
            tag = line[:-1]
            body = []
            i += 1
            while i < len(lines) and (not lines[i] or lines[i].startswith(" ")):
                body.append(lines[i])
                i += 1
            blocks[tag] = body
        else:
            i += 1
    return blocks


def field(block, indent, name):
    prefix = " " * indent + name + ":"
    for line in block:
        if line.startswith(prefix):
            return line[len(prefix) :].strip()
    return None


def direct_attrs(block):
    attrs = set()
    in_attrs = False
    for line in block:
        if line == "  attributes:":
            in_attrs = True
            continue
        if in_attrs:
            if (
                line.startswith("    ")
                and not line.startswith("      ")
                and line.strip().endswith(":")
            ):
                attrs.add(line.strip()[:-1].lower())
            elif line and not line.startswith("    "):
                break
    return attrs


def contents_tags(block):
    tags = []
    in_tags = False
    for line in block:
        if line == "  contents: text":
            return tags, True
        if line == "  contents:" or line == "  contents: tags:":
            in_tags = True
            continue
        if in_tags:
            if line == "    tags:":
                continue
            if line.startswith("      ") and line.strip().endswith(":"):
                tags.append(line.strip()[:-1].lower())
            elif line and not line.startswith("      "):
                in_tags = False
    return tags, False


def flatten_tables(blocks):
    return {
        "extends": {tag: field(block, 2, "extends") for tag, block in blocks.items()},
        "sealed": {
            tag: field(block, 2, "sealed") == "true" for tag, block in blocks.items()
        },
        "virtual": {
            tag: field(block, 2, "virtual") == "true" for tag, block in blocks.items()
        },
        "roots": {tag: field(block, 2, "root") == "true" for tag, block in blocks.items()},
        "containment": {
            tag: field(block, 2, "containmentwarnings") == "true"
            for tag, block in blocks.items()
        },
        "direct_tags": {tag: contents_tags(block)[0] for tag, block in blocks.items()},
        "direct_text": {tag: contents_tags(block)[1] for tag, block in blocks.items()},
    }


def supertype_list(tag, extends, sealed):
    key = tag.lower()
    sup = [key]
    climbing = not sealed[tag]
    cur = tag
    while extends[cur]:
        nxt = extends[cur]
        if climbing:
            sup.append(nxt.lower())
        cur = nxt
        climbing = climbing and not sealed[cur]
    return sup


def content_list(tag, tables):
    kids = []
    text = False
    cur = tag
    while True:
        text = text or tables["direct_text"][cur]
        kids.extend(tables["direct_tags"][cur])
        if not tables["extends"][cur]:
            break
        cur = tables["extends"][cur]
    return kids, text


def looping_attr_warned(block):
    in_attrs = False
    in_looping = False
    for line in block:
        if line == "  attributes:":
            in_attrs = True
            continue
        if not in_attrs:
            continue
        if (
            line.startswith("    ")
            and not line.startswith("      ")
            and line.strip().endswith(":")
        ):
            in_looping = line.strip()[:-1].lower() == "looping"
        elif in_looping and "warnsoninvalid: true" in line:
            return True
        elif line and not line.startswith("    "):
            in_attrs = False
    return False


def attribute_info(tag, blocks, extends):
    attrs = set()
    warns_looping = False
    cur = tag
    while True:
        attrs |= direct_attrs(blocks[cur])
        warns_looping = warns_looping or looping_attr_warned(blocks[cur])
        if not extends[cur]:
            break
        cur = extends[cur]
    return attrs, warns_looping


def tag_flags(tag, tables, attrs, warns_looping, text):
    flags = []
    if tables["roots"][tag]:
        flags.append("R")
    if tables["containment"][tag]:
        flags.append("C")
    if text:
        flags.append("T")
    if "intrinsic" in attrs:
        flags.append("I")
    if "name" in attrs:
        flags.append("N")
    if warns_looping:
        flags.append("L")
    return "".join(flags)


def flatten(blocks):
    tables = flatten_tables(blocks)
    out = {}
    for tag in blocks:
        if tables["virtual"][tag]:
            continue
        sup = supertype_list(tag, tables["extends"], tables["sealed"])
        kids, text = content_list(tag, tables)
        attrs, warns_looping = attribute_info(tag, blocks, tables["extends"])
        flags = tag_flags(tag, tables, attrs, warns_looping, text)
        out[tag.lower()] = (sup, kids, flags)
    return out


def encode(flat):
    rows = []
    for key in sorted(flat):
        sup, kids, flags = flat[key]
        rows.append(f"{key}|{','.join(sup)}|{','.join(kids)}|{flags}")
    return "\n".join(rows)


def header_schema_parts():
    return [
        "//! Generated XML warning schema. Source: wowless product xml.yaml.",
        "//! Regenerate with tools/gen_xml_warning_schema.py.",
        "",
        "use std::collections::HashMap;",
        "use std::sync::OnceLock;",
        "",
        "#[derive(Clone, Debug)]",
        "pub struct XmlTagSchema {",
        "    pub supertypes: Vec<&'static str>,",
        "    pub children: Vec<&'static str>,",
        "    pub root: bool,",
        "    pub containment_warnings: bool,",
        "    pub has_intrinsic_attr: bool,",
        "    pub has_name_attr: bool,",
        "    pub warns_looping: bool,",
        "}",
        "",
    ]


def header_access_parts():
    return [
        "#[derive(Debug)]",
        "pub struct XmlProductSchema {",
        "    pub tags: HashMap<&'static str, XmlTagSchema>,",
        "}",
        "",
        "impl XmlProductSchema {",
        "    pub fn tag(&self, name: &str) -> Option<&XmlTagSchema> {",
        "        let lower = name.to_ascii_lowercase();",
        "        self.tags.get(lower.as_str())",
        "    }",
        "}",
        "",
    ]


def schema_data_parts():
    parts = []
    for name, product in PRODUCTS.items():
        blocks = parse_blocks((ROOT / product / "xml.yaml").read_text())
        encoded = encode(flatten(blocks))
        assert '"#' not in encoded
        parts.append(f'const {name}_DATA: &str = r#"{encoded}"#;')
        parts.append("")
    return parts


def schema_parse_parts():
    return [
        "fn parse(data: &'static str) -> XmlProductSchema {",
        "    let mut tags = HashMap::new();",
        "    for line in data.lines() {",
        "        let mut fields = line.split('|');",
        "        let Some(name) = fields.next() else { continue };",
        "        let supertypes = fields.next().unwrap_or(\"\");",
        "        let children = fields.next().unwrap_or(\"\");",
        "        let flags = fields.next().unwrap_or(\"\");",
        "        tags.insert(",
        "            name,",
        "            XmlTagSchema {",
        "                supertypes: supertypes.split(',').filter(|s| !s.is_empty()).collect(),",
        "                children: children.split(',').filter(|s| !s.is_empty()).collect(),",
        "                root: flags.contains('R'),",
        "                containment_warnings: flags.contains('C'),",
        "                has_intrinsic_attr: flags.contains('I'),",
        "                has_name_attr: flags.contains('N'),",
        "                warns_looping: flags.contains('L'),",
        "            },",
        "        );",
        "    }",
        "    XmlProductSchema { tags }",
        "}",
        "",
    ]


def schema_accessor_parts():
    parts = []
    for name in PRODUCTS:
        parts += [
            f"static {name}: OnceLock<XmlProductSchema> = OnceLock::new();",
            f"pub fn {name.lower()}() -> &'static XmlProductSchema {{",
            f"    {name}.get_or_init(|| parse({name}_DATA))",
            "}",
            "",
        ]
    return parts


def runtime_constant_parts():
    parts = []
    for name, product in SCRIPT_TYPE_PRODUCTS.items():
        types = ",".join(script_types(product))
        bare, duplicate, scripterror, create_frame_taint, warners = runtime_config(product)
        warners_text = ",".join(warners)
        parts += [
            f'const {name}_SCRIPT_TYPES: &str = "{types}";',
            f'const {name}_WARNERS: &str = "{warners_text}";',
            f"const {name}_RUNTIME: ProductRuntime = ProductRuntime {{",
            f"    bare_script_warning: {str(bare).lower()},",
            f"    duplicate_file_load: {str(duplicate).lower()},",
            f"    script_error: {str(scripterror).lower()},",
            f"    create_frame_taint: {str(create_frame_taint).lower()},",
            "};",
            "",
        ]
    return parts


def profile_api_parts():
    return [
        "pub struct ProductRuntime {",
        "    pub bare_script_warning: bool,",
        "    pub duplicate_file_load: bool,",
        "    pub script_error: bool,",
        "    pub create_frame_taint: bool,",
        "}",
        "",
        "fn active_variant() -> (&'static str, &'static str, &'static ProductRuntime) {",
        "    match crate::client_profile::ACTIVE {",
        "        crate::client_profile::ClientProfile::Retail => {",
        "            (MAINLINE_SCRIPT_TYPES, MAINLINE_WARNERS, &MAINLINE_RUNTIME)",
        "        }",
        "        crate::client_profile::ClientProfile::Ptr => {",
        "            (MAINLINE_PTR_SCRIPT_TYPES, MAINLINE_PTR_WARNERS, &MAINLINE_PTR_RUNTIME)",
        "        }",
        "        crate::client_profile::ClientProfile::Wrath => {",
        "            (CLASSIC_SCRIPT_TYPES, CLASSIC_WARNERS, &CLASSIC_RUNTIME)",
        "        }",
        "        crate::client_profile::ClientProfile::Mists => {",
        "            (CLASSIC_SCRIPT_TYPES, CLASSIC_WARNERS, &CLASSIC_RUNTIME)",
        "        }",
    ]


def profile_api_tail_parts():
    return [
        "        crate::client_profile::ClientProfile::Era => {",
        "            (CLASSIC_ERA_SCRIPT_TYPES, CLASSIC_ERA_WARNERS, &CLASSIC_ERA_RUNTIME)",
        "        }",
        "        crate::client_profile::ClientProfile::Anniversary => {",
        "            (ANNIVERSARY_SCRIPT_TYPES, ANNIVERSARY_WARNERS, &ANNIVERSARY_RUNTIME)",
        "        }",
        "        crate::client_profile::ClientProfile::WowForever => {",
        "            (FOREVER_SCRIPT_TYPES, FOREVER_WARNERS, &FOREVER_RUNTIME)",
        "        }",
        "    }",
        "}",
        "",
        "pub fn runtime() -> &'static ProductRuntime {",
        "    active_variant().2",
        "}",
        "",
        "pub fn has_script_type(name: &str) -> bool {",
        "    active_variant().0.split(',').any(|entry| entry == name)",
        "}",
        "",
        "pub fn warns_unknown_type(name: &str) -> bool {",
        "    let lower = name.to_ascii_lowercase();",
        "    active_variant().1.split(',').any(|entry| entry == lower)",
        "}",
        "",
    ]


def active_schema_parts():
    return [
        "pub fn active() -> &'static XmlProductSchema {",
        "    match crate::client_profile::ACTIVE {",
        "        crate::client_profile::ClientProfile::Retail => mainline(),",
        "        crate::client_profile::ClientProfile::Ptr => mainline_ptr(),",
        "        crate::client_profile::ClientProfile::Wrath => classic(),",
        "        crate::client_profile::ClientProfile::Mists => classic(),",
        "        crate::client_profile::ClientProfile::Era => classic_era(),",
        "        crate::client_profile::ClientProfile::Anniversary => anniversary(),",
        "        crate::client_profile::ClientProfile::WowForever => forever(),",
        "    }",
        "}",
        "",
    ]


def main():
    parts = header_schema_parts()
    parts += header_access_parts()
    parts += schema_data_parts()
    parts += schema_parse_parts()
    parts += schema_accessor_parts()
    parts += runtime_constant_parts()
    parts += profile_api_parts()
    parts += profile_api_tail_parts()
    parts += active_schema_parts()
    OUT.write_text("\n".join(parts))


if __name__ == "__main__":
    main()
