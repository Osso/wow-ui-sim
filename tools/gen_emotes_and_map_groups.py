#!/usr/bin/env python3
"""Write data/blizzard/emote_texts/CLIENT.tsv and data/blizzard/ui_map_groups/CLIENT.tsv from the CSV tables of one client build.

Usage: gen_emotes_and_map_groups.py CLIENT CSV_DIR SOURCE

CSV_DIR has EmotesText.csv, EmotesTextData.csv and, when the client has map groups, UiMapGroupMember.csv: the output of
tools/db2_csv.py, or the wago.tools export. SOURCE is the text for the header: build and origin.

An emote text row is what the player sees of his own emote: TOKEN, text without a target, text with a target (%s).
RelationshipFlags of EmotesTextData: 1 the viewer is the target, 2 the viewer is the sender, 4 there is no target, 8 a
text for a female sender. A map group row is GROUP, MAP, FLOOR, HEIGHT, NAME.
"""
import csv
import hashlib
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SENDER, SENDER_ALONE = 2, 6


def read(path, used):
    data = path.read_bytes()
    used[path.stem] = hashlib.sha256(data).hexdigest()
    return list(csv.DictReader(data.decode("utf-8-sig").splitlines(True)))


def write(folder, client, title, source, used, rows):
    lines = [f"# {title}", f"# {source}", *(f"# {name} sha256 {digest}" for name, digest in sorted(used.items()))]
    for row in rows:
        fields = [str(field) for field in row]
        if any("\t" in field or "\n" in field for field in fields):
            raise ValueError(f"separator in {row}")
        lines.append("\t".join(fields))
    path = ROOT / "data/blizzard" / folder / f"{client}.tsv"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(path.relative_to(ROOT), len(rows))


def emote_rows(tables, used):
    texts = {}
    for row in read(tables / "EmotesTextData.csv", used):
        key = (row["EmotesTextID"], int(row["RelationshipFlags"]))
        if key[1] in (SENDER, SENDER_ALONE) and texts.setdefault(key, row["Text_lang"]) != row["Text_lang"]:
            raise ValueError(f"two texts for {key}")
    emotes = sorted(read(tables / "EmotesText.csv", used), key=lambda row: row["Name"])
    return [(row["Name"], texts.get((row["ID"], SENDER_ALONE), ""), texts.get((row["ID"], SENDER), "")) for row in emotes]


def group_rows(tables, used):
    members = read(tables / "UiMapGroupMember.csv", used)
    rows = [(int(row["UiMapGroupID"]), int(row["UiMapID"]), int(row["FloorIndex"]), int(row["RelativeHeightIndex"]),
             row["Name_lang"]) for row in members]
    return sorted(rows)


def main():
    if len(sys.argv) != 4 or sys.argv[1] in ("-h", "--help"):
        print(__doc__)
        return 0 if sys.argv[1:] in (["-h"], ["--help"]) else 2
    client, tables, source = sys.argv[1], Path(sys.argv[2]), sys.argv[3]
    used = {}
    write("emote_texts", client, "Texts of the emotes of the player", source, used, emote_rows(tables, used))
    if (tables / "UiMapGroupMember.csv").exists():
        used = {}
        rows = group_rows(tables, used)
        if rows:
            write("ui_map_groups", client, "Members of the map groups", source, used, rows)
    return 0


if __name__ == "__main__":
    sys.exit(main())
