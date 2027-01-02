"""The duration of a spell in a text (`$d`) and its form, with the rules of the client.

VERIFIED on Retail, PTR, Forever and Mists (clean room answer 394). INFERRED on Wrath, Era and Anniversary: the rules
of Mists. src/spell_description_resolver/duration_text.rs has the same form; both tests read
tests/data/spell_duration_texts.tsv.
"""

import re
import struct
from decimal import ROUND_HALF_UP, Decimal
from pathlib import Path

STRINGS = Path(__file__).resolve().parent.parent / "crates/sim-data-profile/data/blizzard"
# As in crates/sim-data-profile/src/lib.rs.
STRING_FILES = {
    "retail": "global_strings_retail.rs",
    "ptr": "global_strings_ptr.rs",
    "wowforever": "global_strings_wowforever.rs",
    "mists": "global_strings_mists.rs",
    "wrath": "global_strings_wrath.rs",
    "era": "global_strings_classic.rs",
}
UNITS = ((86400, "DAYS"), (3600, "HOURS"), (60, "MIN"), (1, "SEC"))
# The clients whose duration depends on the combo points of the cost, and not on the level.
COMBO_POINT_CLIENTS = {"retail", "ptr", "wowforever"}
COMBO_POINTS = "4"
MOST_COMBO_POINTS = 5
PASSIVE = (0, 0x40)


def has(misc, attribute):
    word, bit = attribute
    return bool(misc) and bool(int(misc[f"Attributes_{word}"]) & bit)


def single(value):
    """The nearest 32-bit float."""
    return struct.unpack("f", struct.pack("f", value))[0]


def shortest(value):
    """The shortest decimal text that gives the same 32-bit float."""
    texts = (f"{value:.{digits}g}" for digits in range(1, 10))
    return next(text for text in texts if single(float(text)) == value)


class DurationForms:
    """The global strings of one client for a duration."""

    def __init__(self, client):
        text = (STRINGS / STRING_FILES[client]).read_text()
        self.strings = dict(re.findall(r'"((?:INT_)?SPELL_DURATION_[A-Z_]+)"(?: =>|,) "([^"]*)"', text))

    def text(self, milliseconds):
        if milliseconds <= 0:
            return self.strings["SPELL_DURATION_UNTIL_CANCELLED"]
        seconds = single(single(milliseconds) * single(0.001))
        unit, name = next((unit for unit in UNITS if seconds >= unit[0]), UNITS[-1])
        count = single(seconds / unit)
        if count % 1 < 0.01:
            return self.whole_text(int(milliseconds) // 1000)
        form = self.strings[f"SPELL_DURATION_{name}"]
        decimals = int(re.search(r"%\.(\d)f", form)[1])
        rounded = Decimal(shortest(count)).quantize(Decimal(1).scaleb(-decimals), ROUND_HALF_UP)
        return form.replace(f"%.{decimals}f", str(rounded))

    def whole_text(self, seconds):
        unit, name = next((unit for unit in UNITS if seconds >= unit[0]), UNITS[-1])
        return self.strings[f"INT_SPELL_DURATION_{name}"].replace("%d", str(seconds // unit))


class SpellDurations:
    """The durations that the texts of one client show, before talents and haste."""

    def __init__(self, tables, misc):
        self.has_combo_points = tables.client in COMBO_POINT_CLIENTS
        self.rows = tables.by_id("SpellDuration")
        self.misc = misc
        self.forms = DurationForms(tables.client)
        self.combo_costs = combo_costs(tables) if self.has_combo_points else {}

    def row(self, spell):
        misc = self.misc.get(spell)
        return self.rows.get(int(misc["DurationIndex"])) if misc else None

    def milliseconds(self, spell):
        """-1 for a passive spell, 0 for a spell without a duration."""
        if has(self.misc.get(spell), PASSIVE):
            return -1
        row = self.row(spell)
        if row is None:
            return 0
        shown, most = int(row["Duration"]), int(row["MaxDuration"])
        if spell in self.combo_costs:
            shown = min(shown, most) + self.combo_costs[spell] * int(row["DurationPerResource"])
        return min(shown, most)

    def text(self, spell):
        return self.forms.text(self.milliseconds(spell))


def combo_costs(tables):
    """The combo points that the text of a spell uses, also when the player has none: its smallest and its optional
    cost, at most the base maximum."""
    rows = (row for row in tables.rows("SpellPower") if row["PowerType"] == COMBO_POINTS)
    return {
        int(row["SpellID"]): min(int(row["ManaCost"]) + int(row["OptionalCost"]), MOST_COMBO_POINTS) for row in rows
    }
