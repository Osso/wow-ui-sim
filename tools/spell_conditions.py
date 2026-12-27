"""Conditions `$?s12[yes][no]` and variables `$<name>` of the spell texts, for gen_item_effect_texts.py.

The generated text marks a condition that the simulator can test as `$#?s12&!a5[yes][no]`; branches can
contain marks. `src/spell_description_resolver/level_amounts.rs` selects the branch.
"""

import re

MARK = "$#?"
# A known spell or an aura. The other conditions (`c`, `pc`, `q`, `$PL<10`, ...) have no mark.
ATOM = r"\$?\??!?[as]\d+"
CONDITION = re.compile(rf"\(?{ATOM}(?:[&|]{ATOM})*\)?")
DEFINITION = re.compile(r"^\$(\w+)=(.*?)(?=^\$\w+=|\Z)", re.M | re.S)
VARIABLE = re.compile(r"\$<(\w+)>")
EXPRESSION = re.compile(r"\$\{([^}]*)\}")
DEFINED_VALUE = re.compile(EXPRESSION.pattern + r"(?:\.\d)?")
INNER_CONDITION = re.compile(re.escape(MARK) + r"[^\[]*\[([^\[\]]*)\]\[([^\[\]]*)\]")


def branch_end(text, start):
    """The place behind the bracket that closes the one at `start`."""
    depth = 0
    for place in range(start, len(text)):
        depth += {"[": 1, "]": -1}.get(text[place], 0)
        if depth == 0:
            return place + 1
    raise ValueError(text)


def read_condition(text):
    """`$?a[x]?b[y][z] rest` as [("a", "x"), ("b", "y"), (None, "z")] and " rest"."""
    branches, rest = [], text[1:]
    while found := re.match(r"\?([^\[]*)\[", rest):
        end = branch_end(rest, found.end() - 1)
        branches.append((found[1], rest[found.end() : end - 1]))
        rest = rest[end:]
    if branches and rest.startswith("["):
        end = branch_end(rest, 0)
        return [*branches, (None, rest[1 : end - 1])], rest[end:]
    return branches, rest


def mark_conditions(text):
    """A condition without a mark is false, and the last branch is used if no other one is."""
    start = text.find("$?")
    if start < 0:
        return text
    branches, rest = read_condition(text[start:])
    if not branches:
        return text
    is_marked = [bool(name and CONDITION.fullmatch(name.strip())) for name, _ in branches]
    result = "" if is_marked[-1] else mark_conditions(branches.pop()[1])
    for (name, branch), marked in reversed(list(zip(branches, is_marked))):
        if marked:
            result = f"{MARK}{re.sub(r'[^as0-9&|!]', '', name)}[{mark_conditions(branch)}][{result}]"
    return text[:start] + result + mark_conditions(rest)


def variants(text):
    """`text` for each choice of the branches of its marks."""
    found = INNER_CONDITION.search(text)
    if not found:
        return [text]
    return [
        variant
        for branch in found.groups()
        for variant in variants(text[: found.start()] + branch + text[found.end() :])
    ]


class Variables:
    """The variables `$<name>` of the spells of one client."""

    def __init__(self, tables):
        texts = {int(row["ID"]): row["Variables"] for row in tables.rows("SpellDescriptionVariables")}
        self.texts = {
            int(row["SpellID"]): texts.get(int(row["SpellDescriptionVariablesID"]), "")
            for row in tables.rows("SpellXDescriptionVariables")
        }

    def expand(self, spell, text):
        if "$<" not in text:
            return text
        known = {name: value.strip() for name, value in DEFINITION.findall(self.texts.get(spell, ""))}
        text = EXPRESSION.sub(lambda m: "${" + self.inline(known, m[1]) + "}", text)
        whole = lambda m: "${" + self.inline(known, m[0]) + "}" if m[1] in known else m[0]
        return re.sub(r"\$\{[^}]*\}|" + VARIABLE.pattern, lambda m: whole(m) if m[1] else m[0], text)

    def inline(self, known, text, depth=0):
        """`text` for `${...}`, with the definitions in the place of the names. The decimals of a
        definition, `${...}.1`, are only for its own text (INFERRED)."""
        text = DEFINED_VALUE.sub(r"(\1)", text)
        if depth > 12:
            return text
        value = lambda m: self.inline(known, known[m[1]], depth + 1) if m[1] in known else m[0]
        return VARIABLE.sub(value, text)
