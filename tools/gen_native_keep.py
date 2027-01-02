#!/usr/bin/env python3
"""Generate the keep lists of the native-name gate for Retail, PTR and Forever.

The gate drops each published function that is not in the wowless list of the client
(`api_profile_<client>.rs`). A keep list names the exceptions, each with its reason: a
stock Lua file defines or calls the name, the API documentation declares it, or the census of
native registrations (Retail 70688) has it. `NOT_REGISTERED` and `SCREENS` correct these sources.
Without `--published`, the names of the present lists are examined again. A new name comes from
`--published DIR`: `DIR/CLIENT.txt` has one published function per line (`Name` or `C_X.Name`).
Sources of the reasons: the Blizzard UI cache and `data/project/secure-publication`.
"""
# The present lists came from these dumps, which are not in the repository (SHA-256):
#   retail.txt      eee08ca60e9a60af432caaeace399a9a0d0e73acef4fc8ae6ae07a6b8248958d
#   ptr.txt         85848c00671b22c071c31f73612c37bf81d15a899261b8ea24057629c807b5ad
#   wowforever.txt  4abb55cd994a42e58ec340b372a2eec42e048aa7c5b05f0721fbe415e1a39444
import argparse
import csv
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "crates/sim-data-profile/data/project"
PROFILES = ROOT / "crates/sim-data-profile/data/third-party/wowless"
CENSUS = ROOT / "data/project/secure-publication/retail-12-1-5-70688.csv"
# Where the client registers a name that wowless does not list, from clean room answer 724:
# `G` on the login and character screens, `W` in the game, `B` on both, `N` nowhere.
# The PTR was not examined. INFERRED: as Retail, except a name that its stock code uses on the
# character screens (`G`) or defines itself (`N`). `GetSuperDistrictInfo`: answer R32.
# Retail `AbandonSkill`: build 70688 does not register it, but the list of build 70783 has it and
# the stock dialog calls it (GameDialogDefs.lua:1015).
SCREENS = ROOT / "data/project/native-screens.csv"
REGISTRATIONS = {"G": "Glue", "W": "Game", "B": "Both"}
CLIENTS = ("retail", "ptr", "wowforever")
GAME_TYPES = {
    "retail": {"mainline", "standard"},
    "ptr": {"mainline", "standard"},
    "wowforever": {"camelot", "mainline"},
}
GAME = {"retail": "Standard", "ptr": "Standard", "wowforever": "Camelot"}
FAMILY = "Mainline"
# Names that start with `__` are internal to the simulator and need no entry.
TOOLS = {"A_Print": "simulator tool"}
# The Retail list is of a later build; the wowless list of build 70783 (10b4a6c1) has these.
BUILD_NAMES = {
    "retail": dict.fromkeys(
        (
            "AbandonSkill",
            "BNSetBlocked",
            "C_CatalogShop.ConfirmHousingPurchase",
            "C_PaperDollInfo.CanCursorCanGoInSlot",
            "C_TransmogOutfitInfo.GetWeaponOptionsForSlot",
            "C_TransmogOutfitInfo.SetViewedWeaponOptionForSlot",
        ),
        "wowless list of build 70783",
    ),
    # VERIFIED (clean room answer R32): PTR registers it in the game and on Glue.
    "ptr": {"C_DistrictUtils.GetSuperDistrictInfo": "registered in the PTR image"},
}

# The client does not register these, although a stock file uses them or the census has a row.
# Source: clean room answer 311. The first name is INFERRED: no image of the three clients has the
# name of its table. The others are VERIFIED.
# The census rows of `C_CombatLog` belong to `C_CombatLogSecure`.
NOT_REGISTERED = {
    "C_ArtifactRelicForgeUI.IsAtForge",
    "C_CombatLog.AddEventFilter",
    "C_CombatLog.ClearEventFilters",
    "C_CombatLog.GetCurrentEntryInfo",
    "C_CombatLog.GetCurrentEventInfo",
    "C_CombatLog.GetEntryCount",
    "C_CombatLog.SeekToNewestEntry",
    "C_CombatLog.SeekToPreviousEntry",
    "C_CombatLog.ShouldShowCurrentEntry",
    # Only the generated documentation has it, no stock file calls it. VERIFIED absent
    # (Retail 70688, Forever 70707): docs/specs/combat-log-retire-workarounds-93.md.
    "C_CombatLogInternal.GetCurrentEventInfo",
    "C_ReportSystem.InitiateReportPlayer",
    "C_ReportSystem.SendReportPlayer",
}

TOKEN = re.compile(r"(?<![\w.:])(?:_G\.)?([A-Za-z_]\w*(?:\.[A-Za-z_]\w*)?)")
# `AddTooltipDataAccessor(mixin, "SetX", "GetX")` calls `C_TooltipInfo.GetX` (TooltipDataHandler.lua).
TOOLTIP_ACCESSOR = re.compile(r'\bAddTooltipDataAccessor\([\w.]+,\s*"\w+",\s*"(\w+)"\)')
LUA_STRING = re.compile(r"\"(?:\\.|[^\"\\])*\"|'(?:\\.|[^'\\])*'")


def candidate_names(client, out, published):
    """The names of the present keep list, plus the names of a program dump if there is one."""
    present = out / f"native_keep_{client}.rs"
    text = present.read_text() if present.exists() else ""
    names = set(re.findall(r'^    \("([\w.]+)",', text, re.M))
    if published:
        names |= set((published / f"{client}.txt").read_text().split())
    return {name for name in names if not name.startswith("__")}


def words_of(text):
    return {word for word in re.split(r"[,\s]+", text.strip().lower()) if word}


def is_selected(text, client):
    """Whether the game-type conditions of a TOC line or header accept the client."""
    for kind in ("AllowLoad", "ExcludeLoad"):
        for match in re.finditer(kind + r"GameType:?\s*([^\]\n]+)", text):
            hit = bool(GAME_TYPES[client] & words_of(match[1]))
            if hit != (kind == "AllowLoad"):
                return False
    return True


def resolve(base, relative):
    """The file below `base`; the case of each part can differ."""
    path = base
    for part in relative.replace("\\", "/").split("/"):
        if part in ("", "."):
            continue
        child = path.parent if part == ".." else path / part
        if not child.exists():
            if not path.is_dir():
                return None
            entries = (entry for entry in path.iterdir() if entry.name.lower() == part.lower())
            child = next(entries, None)
            if child is None:
                return None
        path = child
    return path


def toc_of(folder, client):
    names = [f"{folder.name}{sep}{kind}.toc" for kind in (GAME[client], FAMILY) for sep in "_-"]
    paths = (folder / name for name in [*names, f"{folder.name}.toc"])
    return next((path for path in paths if path.exists()), None)


def toc_files(folder, client):
    toc = toc_of(folder, client)
    if toc is None:
        return
    lines = toc.read_text(errors="replace").splitlines()
    # A `## Dep:` line can have its own condition; that one is not a condition of the add-on.
    conditions = [line for line in lines if re.match(r"##\s*(Allow|Exclude)LoadGameType\s*:", line)]
    if not is_selected("\n".join(conditions), client):
        return
    for line in lines:
        if not line.strip() or line.startswith("#") or not is_selected(line, client):
            continue
        # Conditions and tags such as `[Bootstrap]` come after the file name.
        name = re.sub(r"(\s+\[[^\]]*\])+\s*$", "", line).strip()
        name = name.replace("[Family]", FAMILY).replace("[Game]", GAME[client])
        yield folder, name.replace("[TextLocale]", "enUS")


def stock_files(addons, client):
    """Each Lua and XML file that the TOC files of the client select, glue included."""
    folders = sorted(entry for entry in addons.iterdir() if entry.is_dir())
    queue = [entry for folder in folders for entry in toc_files(folder, client)]
    seen = set()
    while queue:
        base, name = queue.pop(0)
        path = resolve(base, name)
        if path is None or path in seen or not path.is_file():
            continue
        seen.add(path)
        yield path
        if path.suffix.lower() == ".xml":
            includes = r"<(?:Script|Include)\s+file=\"([^\"]+)\""
            text = path.read_text(errors="replace")
            queue += [(path.parent, include) for include in re.findall(includes, text)]


def blank_lines(match):
    return "\n" * match[0].count("\n")


def without_comments(path, text):
    if path.suffix.lower() == ".xml":
        return xml_code(re.sub(r"<!--.*?-->", blank_lines, text, flags=re.S))
    text = re.sub(r"--\[\[.*?\]\]", blank_lines, text, flags=re.S)
    return re.sub(r"--[^\n]*", "", text)


def xml_code(text):
    """Script bodies, `function` attributes and global key values; line numbers stay."""
    def code_of(match):
        tag = match[0]
        names = re.findall(r"\bfunction=\"([^\"]+)\"", tag)
        if 'type="global"' in tag:
            names += re.findall(r"\bvalue=\"([^\"]+)\"", tag)
        return " ".join(names) + blank_lines(match)
    return re.sub(r"<[^>]*>", code_of, text)


def file_locals(text):
    """Parameter and local names; `local X = X` still means the global."""
    groups = re.findall(r"\bfunction\s+(?:[\w.:]+)?\s*\(([^)]*)\)", text)
    groups += re.findall(r"\blocal\s+(?:function\s+)?([\w, ]+)", text)
    names = {name for group in groups for name in re.findall(r"\w+", group)}
    return names - set(re.findall(r"\blocal\s+(\w+)\s*=\s*(?:_G\.)?\1\b", text))


# In-game stock uses that do not need the name: the real client does not have it there.
UNNEEDED_USES = {
    "C_AzeriteEmpoweredItem.CloseAzeriteEmpoweredItemRespec": "optional field of UIPanelWindows",
    "C_Debug.PrintToDebugWindow": "nil check in InterfaceUtil.lua",
    "C_Debug.ViewInDebugWindow": "nil check in InterfaceUtil.lua",
    "GetContainerItemID": "Blizzard_BoostTutorial, only in the boost tutorial scenario",
    "GetContainerItemInfo": "Blizzard_BoostTutorial, only in the boost tutorial scenario",
    "GetContainerNumSlots": "Blizzard_BoostTutorial, only in the boost tutorial scenario",
    "GetNumQuestLogEntries": "GameDialogDefs.lua takes C_QuestLog.GetNumQuestLogEntries",
    "GetQuestLogIndexByID": "TutorialFrame.lua takes C_QuestLog.GetLogIndexForQuestID",
}


def is_definition(name, line):
    escaped = re.escape(name)
    function = r"\s*function\s+" + escaped + r"\s*\("
    assignment = r"(_G\.)?" + escaped + r"\s*=[^=]"
    return bool(re.match(function, line) or re.match(assignment, line))


def names_in(path):
    """Yields (name, line number, is definition) for the global names of a stock file."""
    text = path.read_text(errors="replace")
    local = file_locals(text)
    is_lua = path.suffix.lower() == ".lua"
    for number, line in enumerate(without_comments(path, text).splitlines(), 1):
        if is_lua:
            for match in TOOLTIP_ACCESSOR.finditer(line):
                yield f"C_TooltipInfo.{match[1]}", number, False
            line = LUA_STRING.sub('""', line)
        for match in TOKEN.finditer(line):
            name = match[1]
            if name.split(".")[0] in local:
                continue
            defined = is_definition(name, line)
            is_table_key = re.match(r"\s*=[^=]", line[match.end():]) and not defined
            if not is_table_key:
                yield name, number, defined
                yield name.split(".")[0], number, is_definition(name.split(".")[0], line)


def stock_reasons(addons, client, wanted):
    """The first definition of each wanted name, else its first use."""
    found = {}
    for path in stock_files(addons, client):
        if "APIDocumentation" in str(path):
            continue
        for name, number, defined in names_in(path):
            if name in UNNEEDED_USES and not defined:
                continue
            if not wanted(name) or (name in found and (found[name][0] or not defined)):
                continue
            found[name] = (defined, f"{path.relative_to(addons)}:{number}")
    kinds = {True: "stock definition", False: "stock use"}
    return {name: f"{kinds[defined]}: {place}" for name, (defined, place) in found.items()}


def documented_reasons(addons, wanted):
    function = r"^\t\t\tName = \"(\w+)\",\s*\n\t\t\tType = \"Function\""
    found = {}
    for path in sorted(addons.glob("Blizzard_APIDocumentation*/**/*.lua")):
        text = path.read_text(errors="replace")
        if re.search(r"^\tType = \"ScriptObject\"", text, re.M):
            continue
        namespace = re.search(r"^\tNamespace = \"(\w+)\"", text, re.M)
        prefix = namespace[1] + "." if namespace else ""
        for match in re.finditer(function, text, re.M):
            if wanted(prefix + match[1]):
                line = text.count("\n", 0, match.start()) + 1
                found[prefix + match[1]] = f"documented: {path.relative_to(addons)}:{line}"
    return found


def registered_reasons(wanted):
    """Names that the client image registers for the game, although no wowless list has them.

    The names of `BUILD_NAMES` are out: a wowless list can show these, so their absence from
    the list of a client is evidence.
    """
    found = {}
    with CENSUS.open() as file:
        for row in csv.DictReader(file):
            name = f"{row['namespace']}.{row['member']}".removeprefix("_G.")
            is_public = int(row["flag"]) & 1 and row["context"] != "Glue"
            if row["evidence"] != "VERIFIED" or not is_public or not wanted(name):
                continue
            if name not in BUILD_NAMES["retail"]:
                found[name] = "registered in the Retail image, build 70688"
    return found


def declared_names(client):
    text = (PROFILES / f"api_profile_{client}.rs").read_text()
    return set(re.findall(r'"([\w.]+)"', text.split("API_NAMES")[1].split("];")[0]))


def screens_of(client):
    with SCREENS.open() as file:
        return {row["name"]: row[client] for row in csv.DictReader(file)}


def render(reasons, screens):
    lines = [
        "//! Generated by tools/gen_native_keep.py. Do not edit by hand.",
        "//! Published functions that are not in the wowless list but stay, with the reason.",
        "",
        "use crate::native_registration::Registration::{self, *};",
        "",
        "#[rustfmt::skip]",
        "pub static KEEP_NAMES: &[(&str, Registration, &str)] = &[",
    ]
    for name, reason in sorted(reasons.items()):
        registration = REGISTRATIONS.get(screens.get(name), "Unverified")
        lines.append(f'    ("{name}", {registration}, "{reason}"),')
    lines += ["];", ""]
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    default_cache = Path.home() / ".cache/wow-ui-sim/blizzard-ui"
    parser.add_argument("--ui-cache", type=Path, default=default_cache)
    parser.add_argument("--published", type=Path)
    parser.add_argument("--out", type=Path, default=DATA)
    args = parser.parse_args()
    for client in CLIENTS:
        names = candidate_names(client, args.out, args.published) - declared_names(client)
        screens = screens_of(client)
        names -= NOT_REGISTERED | {name for name, screen in screens.items() if screen == "N"}
        wanted = names.__contains__
        addons = args.ui_cache / client / "AddOns"
        reasons = registered_reasons(wanted)
        reasons |= documented_reasons(addons, wanted)
        reasons |= stock_reasons(addons, client, wanted) | TOOLS
        reasons |= BUILD_NAMES.get(client, {})
        (args.out / f"native_keep_{client}.rs").write_text(render(reasons, screens))
        print(client, len(reasons))


if __name__ == "__main__":
    main()
