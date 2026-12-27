"""Conditions `$?s12[yes][no]` and variables `$<name>` of the spell texts, for gen_item_effect_texts.py.

The generated text marks a condition that the simulator can test as `$#?s12&!a5[yes][no]`; branches can
contain marks. `src/spell_description_resolver/conditions.rs` selects the branch.
"""

import re

MARK = "$#?"
# The conditions that can be true in the simulator, and `!`. A condition with none of them, such as `pc12`, is false
# and has no mark.
TESTABLE = re.compile(r"!|(?<![a-z])(?:[acslqv]\d|diff\d|fac|ml|pl|owb)", re.I)
DEFINITION = re.compile(r"^\$(\w+)=(.*?)(?=^\$\w+=|\Z)", re.M | re.S)
VARIABLE = re.compile(r"\$<(\w+)>")
EXPRESSION = re.compile(r"\$\{([^}]*)\}")
DEFINED_VALUE = re.compile(EXPRESSION.pattern + r"(?:\.\d)?")
PAIR = re.compile(r"([^\[]*)\[([^\]]*)\]")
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
    """`$?a[x]?b[y][z] rest` as [("a", "x"), ("b", "y"), (None, "z")] and " rest". VERIFIED (answer 373): the next
    brackets count, anywhere in the text, and what is between two pairs is dropped. Only a `?` directly behind a `]`
    is another condition. Without all pairs there is no branch, and only `$?` and the spaces behind it go away."""
    branches, rest = [], text[1:]
    while True:
        is_last = not rest.startswith("?")
        found = PAIR.match(rest)
        if not found:
            return [], text[2:].lstrip(" ")
        branches.append((None if is_last else found[1][1:], found[2]))
        rest = rest[found.end() :]
        if is_last:
            return branches, rest


def last_branches(text):
    """`text` with the last branch of each condition."""
    start = text.find("$?")
    if start < 0:
        return text
    branches, rest = read_condition(text[start:])
    last = last_branches(branches[-1][1]) if branches else ""
    return text[:start] + last + last_branches(rest)


def mark_conditions(text):
    """A condition without a mark is false, and the last branch is used if no other one is."""
    start = text.find("$?")
    if start < 0:
        return text
    branches, rest = read_condition(text[start:])
    if not branches:
        return text[:start] + mark_conditions(rest)
    is_marked = [bool(name and TESTABLE.search(name)) for name, _ in branches]
    result = "" if is_marked[-1] else mark_conditions(branches.pop()[1])
    for (name, branch), marked in reversed(list(zip(branches, is_marked))):
        if marked:
            result = f"{MARK}{re.sub(r'[^\w&|!()<>=.,]', '', name)}[{mark_conditions(branch)}][{result}]"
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

    def expand(self, spell, text, read_conditions):
        """`text` with its definitions. A condition of a definition is in that definition only."""
        if "$<" not in text:
            return text
        known = {name: read_conditions(value.strip()) for name, value in DEFINITION.findall(self.texts.get(spell, ""))}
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
