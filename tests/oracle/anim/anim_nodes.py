"""Reads the animation set files of the install (the `m_Transitions`, blend times and conditions of every node) for the oracle checks of
spec/render/animation-state.md AS11, AS13, AS14 and AS30 to AS36.

    nodes_by_state("player") -> {state folder (lower case): [Node, ...]} in selection order (AS11)

Own code, standard library only. `x_include`, `x_extends` and `x_name` are resolved by `tools/oracle/pzxml_inherit.py` (spec/data/anim-sets.md
X1 to X6); a parent file named with another letter case than the file on disk is found by a case-insensitive lookup (the shipped files rely on
it). The install is read through `.local/config.toml`.
"""
import collections
import copy
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzmodel_read  # noqa: E402
import pzxml_inherit  # noqa: E402

UNSET = None            # a blend time the file does not give


def _find_ci(path):
    path = Path(path)
    if path.exists():
        return path
    for sibling in path.parent.iterdir():
        if sibling.name.lower() == path.name.lower():
            return sibling
    raise FileNotFoundError(path)


def parse_resolved(path):
    """The file with `x_include` and `x_extends` applied (pzxml_inherit rules), parents found case-insensitively."""
    path = _find_ci(path)
    root = ET.parse(path).getroot()
    include = (root.get("x_include") or "").strip()
    if include:
        included = parse_resolved(path.parent / include)
        if included.tag == root.tag:
            merged = copy.deepcopy(root)
            for i, child in enumerate(list(included)):
                merged.insert(i, copy.deepcopy(child))
            root = merged
    parent = (root.get("x_extends") or "").strip()
    return pzxml_inherit.resolve(root, parse_resolved(path.parent / parent)) if parent else root


def text(element, tag, default=None):
    child = element.find(tag)
    return child.text.strip() if child is not None and child.text and child.text.strip() else default


def number(value, default=UNSET):
    try:
        return float(value)
    except (TypeError, ValueError):
        return default


class Condition:
    def __init__(self, element):
        self.name = (text(element, "m_Name") or "").lower()
        self.type = text(element, "m_Type") or "STRING"
        if self.type in ("", "2", "3"):
            self.type = "STRING"        # AS11: an invalid type text is read as STRING
        self.value = text(element, "m_Value") or ""

    def row(self):
        return (self.name, self.type, self.value)


class Entry:
    """One `m_Transitions` element: an entry of a node's transition list (AS14)."""

    def __init__(self, element):
        self.target = text(element, "m_Target") or ""
        self.clip = text(element, "m_AnimName")
        self.blend_in = number(text(element, "m_blendInTime"))
        self.blend_out = number(text(element, "m_blendOutTime"))
        self.speed = number(text(element, "m_speedScale"))
        self.conditions = [Condition(c) for c in element.findall("m_Conditions")]


class Node:
    def __init__(self, state, element, file_stem):
        self.state, self.file = state, file_stem
        self.name = text(element, "m_Name")
        self.clip = text(element, "m_AnimName")
        self.blend_time = number(text(element, "m_BlendTime"), 0.0)
        self.blend_out_time = number(text(element, "m_BlendOutTime"), -1.0)
        self.priority = int(number(text(element, "m_ConditionPriority"), 0))
        self.conditions = [Condition(c) for c in element.findall("m_Conditions")]
        self.entries = [Entry(e) for e in element.findall("m_Transitions")]
        self.blend_clips = [text(b, "m_AnimName") for b in element.findall("m_2DBlends")]
        self.alternate_clips = [text(a, "m_AnimName") for a in element.findall("m_AlternateAnims")]
        self.abstract = not (self.clip or self.blend_clips or self.alternate_clips)
        self.track_count = len(self.blend_clips) or 1
        self.clips = set(self.blend_clips) or {self.clip}
        self.exit_entry = next((e for e in reversed(self.entries) if not e.target), None)

    def own_blend_out_time(self):
        """AS13: the node's own fall time: its target-less entry's blend-out time, else `m_BlendOutTime` when 0 or more, else `m_BlendTime`."""
        if self.exit_entry is not None and self.exit_entry.blend_out is not UNSET:
            return self.exit_entry.blend_out
        return self.blend_out_time if self.blend_out_time >= 0.0 else self.blend_time


def nodes_by_state(set_name="player", media=None):
    base = (media or pzmodel_read.install_media()) / "AnimSets" / set_name
    states = collections.defaultdict(list)
    for path in sorted(base.rglob("*.xml")):
        element = parse_resolved(path)
        if element.tag != "animNode":
            continue
        node = Node(path.parent.name.lower(), element, path.stem)
        if not node.abstract:
            states[node.state].append(node)
    for nodes in states.values():
        nodes.sort(key=lambda n: (-n.priority, -len(n.conditions)))          # stable: file order inside equal groups (AS11)
    return states


# ----------------------------------------------------------------------------------------------- conditions (AS11)
def _float(value, default=0.0):
    number_value = number(value)
    return default if number_value is None else number_value


def condition_passes(condition, variables, source, target, ignore=()):
    if condition.name in ignore:
        return True
    value = condition.value.replace("$this", source).replace("$source", source).replace("$target", target)
    actual = variables.get(condition.name)
    kind = condition.type
    if kind == "OR":
        return False
    if actual is None:
        if kind == "STRING":
            return value == ""
        if kind == "STRNEQ":
            return value != ""
        if kind == "BOOL":
            return value.lower() != "true"
        return False
    if kind == "STRING":
        return value.lower() == str(actual).lower()
    if kind == "STRNEQ":
        return value.lower() != str(actual).lower()
    if kind == "BOOL":
        return (str(actual).lower() == "true") == (value.lower() == "true")
    have, want = _float(actual), _float(value)
    return {"EQU": have == want, "NEQ": have != want, "LESS": have < want, "GTR": have > want,
            "ABSLESS": abs(have) < want, "ABSGTR": abs(have) > want}.get(kind, False)


def conditions_pass(conditions, variables, source, target="", ignore=()):
    """AS11: groups split by OR entries; the list passes when one group passes."""
    valid = True
    for condition in conditions:
        if condition.type == "OR":
            if valid:
                break
            valid = True
        else:
            valid = valid and condition_passes(condition, variables, source, target, ignore)
    return valid


def passing_nodes(nodes, variables, ignore=()):
    """AS11: the nodes of one state that are active."""
    chosen, best = [], None
    for node in nodes:
        if best is not None and (best.priority, len(best.conditions)) > (node.priority, len(node.conditions)):
            break
        if conditions_pass(node.conditions, variables, node.name, ignore=ignore):
            best = node
            chosen.append(node)
    return chosen


def find_entry(old, new, variables):
    """AS14: the first entry of `old` whose target is `new`'s name (ignoring case) and whose conditions pass."""
    for entry in old.entries:
        if entry.target.lower() == new.name.lower() and conditions_pass(entry.conditions, variables, old.name, new.name):
            return entry
    return None
