#!/usr/bin/env python3
"""Generate src/xml/warning_schema.rs from wowless product XML schemas."""

from pathlib import Path

ROOT = Path.home() / "Repos/wowless/data/products"
OUT = Path(__file__).resolve().parents[1] / "src/xml/warning_schema.rs"

PRODUCTS = {
    "MAINLINE": "wow",
    "MAINLINE_PTR": "wowxptr",
    "FOREVER": "wowf",
    "CLASSIC": "wow_classic",
    "CLASSIC_ERA": "wow_classic_era",
    "ANNIVERSARY": "wow_anniversary",
}

SCRIPT_TYPE_PRODUCTS = {
    "MAINLINE": "wow",
    "MAINLINE_PTR": "wowxptr",
    "FOREVER": "wowf",
    "CLASSIC": "wow_classic",
    "CLASSIC_ERA": "wow_classic_era",
    "ANNIVERSARY": "wow_anniversary",
}


def runtime_config(product):
    runtime = False
    bare = false = duplicate = scripterror = create_frame_taint = False
    warners = []
    in_warners = False
    for line in (ROOT / product / "config.yaml").read_text().splitlines():
        if line == "runtime:":
            runtime = True
            continue
        if runtime and line and not line.startswith(" "):
            break
        if not runtime:
            continue
        if line.startswith("  ") and not line.startswith("    "):
            in_warners = line.strip() == "warners:"
            key, _, value = line.strip().partition(":")
            if key == "bareScriptWarning" and value.strip() == "true":
                bare = True
            elif key == "duplicatefileload" and value.strip() == "true":
                duplicate = True
            elif key == "scripterror" and value.strip() == "true":
                scripterror = True
            elif key == "createframetaint" and value.strip() == "true":
                create_frame_taint = True
        elif in_warners and line.startswith("    ") and line.strip().endswith(":"):
            warners.append(line.strip()[:-1])
    return bare, duplicate, scripterror, create_frame_taint, sorted(warners)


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
            value = line[len(prefix):].strip()
            return value
    return None


def direct_attrs(block):
    attrs = set()
    in_attrs = False
    for line in block:
        if line == "  attributes:":
            in_attrs = True
            continue
        if in_attrs:
            if line.startswith("    ") and not line.startswith("      ") and line.strip().endswith(":"):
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


def flatten(blocks):
    extends = {}
    sealed = {}
    virtual = {}
    roots = {}
    containment = {}
    direct_tags = {}
    direct_text = {}
    for tag, block in blocks.items():
        extends[tag] = field(block, 2, "extends")
        sealed[tag] = field(block, 2, "sealed") == "true"
        virtual[tag] = field(block, 2, "virtual") == "true"
        roots[tag] = field(block, 2, "root") == "true"
        containment[tag] = field(block, 2, "containmentwarnings") == "true"
        tags, text = contents_tags(block)
        direct_tags[tag] = tags
        direct_text[tag] = text
    out = {}
    for tag, block in blocks.items():
        if virtual[tag]:
            continue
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
        kids = []
        text = False
        cur = tag
        while True:
            text = text or direct_text[cur]
            kids.extend(direct_tags[cur])
            if not extends[cur]:
                break
            cur = extends[cur]
        attrs = set()
        warns_looping = False
        cur = tag
        while True:
            attrs |= direct_attrs(blocks[cur])
            cur_block = blocks[cur]
            in_attrs = False
            in_looping = False
            for line in cur_block:
                if line == "  attributes:":
                    in_attrs = True
                    continue
                if in_attrs:
                    if line.startswith("    ") and not line.startswith("      ") and line.strip().endswith(":"):
                        in_looping = line.strip()[:-1].lower() == "looping"
                    elif in_looping and "warnsoninvalid: true" in line:
                        warns_looping = True
                    elif line and not line.startswith("    "):
                        in_attrs = False
            if not extends[cur]:
                break
            cur = extends[cur]
        flags = []
        if roots[tag]:
            flags.append("R")
        if containment[tag]:
            flags.append("C")
        if text:
            flags.append("T")
        if "intrinsic" in attrs:
            flags.append("I")
        if "name" in attrs:
            flags.append("N")
        if warns_looping:
            flags.append("L")
        out[key] = (sup, kids, "".join(flags))
    return out


def encode(flat):
    rows = []
    for key in sorted(flat):
        sup, kids, flags = flat[key]
        rows.append(f"{key}|{','.join(sup)}|{','.join(kids)}|{flags}")
    return "\n".join(rows)


def main():
    parts = [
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
    for name, product in PRODUCTS.items():
        blocks = parse_blocks((ROOT / product / "xml.yaml").read_text())
        encoded = encode(flatten(blocks))
        assert '"#' not in encoded
        parts.append(f'const {name}_DATA: &str = r#"{encoded}"#;')
        parts.append("")
    parts += [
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
    for name in PRODUCTS:
        parts += [
            f"static {name}: OnceLock<XmlProductSchema> = OnceLock::new();",
            f"pub fn {name.lower()}() -> &'static XmlProductSchema {{",
            f"    {name}.get_or_init(|| parse({name}_DATA))",
            "}",
            "",
        ]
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
    parts += [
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
        '            (MAINLINE_SCRIPT_TYPES, MAINLINE_WARNERS, &MAINLINE_RUNTIME)',
        "        }",
        "        crate::client_profile::ClientProfile::Ptr => {",
        '            (MAINLINE_PTR_SCRIPT_TYPES, MAINLINE_PTR_WARNERS, &MAINLINE_PTR_RUNTIME)',
        "        }",
        "        crate::client_profile::ClientProfile::Wrath => {",
        '            (CLASSIC_SCRIPT_TYPES, CLASSIC_WARNERS, &CLASSIC_RUNTIME)',
        "        }",
        "        crate::client_profile::ClientProfile::Mists => {",
        '            (CLASSIC_SCRIPT_TYPES, CLASSIC_WARNERS, &CLASSIC_RUNTIME)',
        "        }",
        "        crate::client_profile::ClientProfile::Era => {",
        '            (CLASSIC_ERA_SCRIPT_TYPES, CLASSIC_ERA_WARNERS, &CLASSIC_ERA_RUNTIME)',
        "        }",
        "        crate::client_profile::ClientProfile::Anniversary => {",
        '            (ANNIVERSARY_SCRIPT_TYPES, ANNIVERSARY_WARNERS, &ANNIVERSARY_RUNTIME)',
        "        }",
        "        crate::client_profile::ClientProfile::WowForever => {",
        '            (FOREVER_SCRIPT_TYPES, FOREVER_WARNERS, &FOREVER_RUNTIME)',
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
    # remove trailing empty duplicates generated earlier? no
    for name in PRODUCTS:
        pass

    parts += [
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
    OUT.write_text("\n".join(parts))


if __name__ == "__main__":
    main()
