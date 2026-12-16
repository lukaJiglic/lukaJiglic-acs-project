"""The T0 rule toggles on the Python side (spec 036 part 2).

Plain constants and functions, with no need of the built engine module:

- the toggles a rules plan draws, and every toggle's letters and Default letter;
- `trained_rules`: the rule values a run's plan can draw (reading 14);
- the text form of a value list, `S6=b,S14=ab,...`, as a weight file's metadata holds it;
- `model_rules`: the two lists of a weight file, the Default where a file has none.

The letters follow the engine (`src/engine/src/rules.rs`); a test checks them against
`tarok_env.RULE_TOGGLES` and `tarok_env.rules_text()`.
"""

from __future__ import annotations

# The toggles a rules plan may draw. The switch S6 is drawn apart, by switch_share (spec 037). S41
# (who writes pagat ultimo, spec 041) is not drawn: the network's input does not show it.
SCORING_TOGGLES = ("S15", "S22", "S25", "S26", "S28", "S29", "S31", "S32", "S33")
PLAY_TOGGLES = ("S14", "S18", "S40")
# Every T0 toggle in the order of the engine's text form, and each toggle's letters and Default
# letter (`Rules::DEFAULT`, D44).
RULE_TOGGLES = ("S6", "S14", "S15", "S18", "S22", "S25", "S26", "S28", "S29", "S31", "S32", "S33", "S40", "S41")
RULE_LETTERS = {toggle: ("abc" if toggle == "S32" else "ab") for toggle in RULE_TOGGLES}
DEFAULT_LETTERS = {toggle: ("b" if toggle in ("S6", "S28", "S41") else "a") for toggle in RULE_TOGGLES}

# The metadata keys of a weight file (spec 036, criterion 15).
TRAINED_KEY = "trained_rules"
MEASURED_KEY = "measured_rules"


def plan_is_default(rules: dict) -> bool:
    """True when a rules plan plays the Default in every run: as `RulesPlan::is_default`. A plan
    without switch_share (from before spec 037) never turns the switch on."""
    switch = rules.get("switch_share", 0.0)
    return rules["default_share"] >= 1.0 or (not rules["toggles"] and switch <= 0.0)


def default_rules() -> dict:
    """The Default only: toggle -> [its Default letter]."""
    return {toggle: [DEFAULT_LETTERS[toggle]] for toggle in RULE_TOGGLES}


def rules_before_s41() -> dict:
    """What a weight file without rule lists was trained on: the Default of before engine 0.7.0,
    where the side wrote pagat ultimo (spec 041)."""
    return {**default_rules(), "S41": ["a"]}


def trained_rules(rules: dict) -> dict:
    """The rule values a run's plan can draw (reading 14): toggle -> letters.

    Every toggle holds its Default letter. A drawn scoring toggle holds all its letters; a drawn
    play toggle its other letter too when play_share is above 0. A plan that is the Default in
    every run holds the Default only.
    """
    values = default_rules()
    if plan_is_default(rules):
        return values
    for toggle in rules["toggles"]:
        if toggle in SCORING_TOGGLES or rules["play_share"] > 0.0:
            values[toggle] = list(RULE_LETTERS[toggle])
    if rules.get("switch_share", 0.0) > 0.0:  # spec 037: the switch on in some runs
        values["S6"] = list(RULE_LETTERS["S6"])
    return values


def merged(*lists: dict) -> dict:
    """The union of value lists, each toggle's letters in letter order."""
    values = {toggle: set() for toggle in RULE_TOGGLES}
    for value_list in lists:
        for toggle, letters in value_list.items():
            values[toggle].update(letters)
    return {toggle: sorted(letters) for toggle, letters in values.items()}


def to_text(values: dict) -> str:
    """A value list as text: `S6=b,S14=ab,...`, every toggle in RULE_TOGGLES order."""
    return ",".join(f"{toggle}={''.join(sorted(values[toggle]))}" for toggle in RULE_TOGGLES)


def from_text(text: str) -> dict:
    """The value list of `to_text`. Raises ValueError for an unknown toggle or letter, or a missing
    toggle. Only S41 may be missing: the list is then from before spec 041, the side's rule."""
    values = {}
    for item in text.split(","):
        toggle, sep, letters = item.strip().partition("=")
        if not sep or toggle not in RULE_TOGGLES:
            raise ValueError(f"cannot read the rule item {item!r}")
        if not letters or any(letter not in RULE_LETTERS[toggle] for letter in letters):
            raise ValueError(f"rule toggle {toggle} has no value {letters!r}")
        values[toggle] = sorted(letters)
    values.setdefault("S41", ["a"])
    missing = [toggle for toggle in RULE_TOGGLES if toggle not in values]
    if missing:
        raise ValueError(f"the rule list has no {', '.join(missing)}")
    return values


def model_rules(meta: dict) -> tuple:
    """(trained_rules, measured_rules) of a weight file's metadata or a checkpoint (spec 036,
    criterion 15). A file from before spec 036 has neither: both are the Default of that time; a
    list without S41 is from before spec 041."""
    lists = []
    for key in (TRAINED_KEY, MEASURED_KEY):
        value = meta.get(key)
        if value is None:
            lists.append(rules_before_s41())
        elif isinstance(value, str):
            lists.append(from_text(value))
        else:
            known = {"S41": ["a"], **value}
            lists.append({toggle: sorted(known[toggle]) for toggle in RULE_TOGGLES})
    return tuple(lists)
