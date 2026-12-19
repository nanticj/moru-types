"""moru's part of a repository's .claude/settings.json (Claude Code's
shared project settings), as moru's sync writes it and check-moru.py reads
it: one definition of both.

JSON has no comments to mark a region with, so moru's part is told by its
commands: a matcher group under `hooks.<event>` is moru's when every hook
in it has a command starting with COMMAND, moru's own form of running
.moru/scripts/claude-hook.py; a hook of the repository's own that runs the
script another way (a wrapper around it) is the repository's. Every
release's commands start with COMMAND, so the groups an older release
wrote are still moru's when a release changes what follows it (the hook's
arguments), and a sync replaces them; a release that changes COMMAND
itself keeps recognising the start earlier releases wrote. Everything else
in the file is the repository's own and stays as it is; a sync puts moru's
groups first in each event and writes
the file back with two-space indentation, key order kept, unless the file
already holds that content (its own layout, or its own groups before
moru's: same_content). A group that mixes moru's hook with others is
refused, since it is neither moru's nor the repository's own. The region a
MANIFEST entry `.claude/settings.json#<name>` hashes is moru's groups
alone, in a canonical form (`region`), so an edit to them fails check-moru
and an edit elsewhere does not.
"""

import json
from typing import Any

FILE = ".claude/settings.json"
# The start of the command of every hook moru adds, which the settings
# template must use and by which moru's hooks are told: it first changes to
# the checkout CLAUDE_PROJECT_DIR names (why: claude-hook.py's docstring,
# *Trust*).
COMMAND = 'cd "${CLAUDE_PROJECT_DIR}" && "${CLAUDE_PROJECT_DIR}"/.moru/scripts/claude-hook.py '


class SettingsError(Exception):
    """A settings file whose `hooks` moru cannot merge into; the message
    says what is wrong."""


def parse(data: bytes) -> dict[str, Any]:
    """The settings object, with `hooks` (when present) an object of lists.

    # Errors
    SettingsError when the data is not such a JSON object.
    """
    try:
        settings = json.loads(data.decode("utf-8")) if data.strip() else {}
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise SettingsError(f"not valid JSON ({error})") from None
    if not isinstance(settings, dict):
        raise SettingsError("not a JSON object")
    hooks = settings.get("hooks", {})
    if not isinstance(hooks, dict) or not all(
        isinstance(groups, list) for groups in hooks.values()
    ):
        raise SettingsError("`hooks` is not an object of lists (event -> groups)")
    for event, groups in hooks.items():
        for group in groups:
            if has_moru(group) and not is_moru(group):
                raise SettingsError(
                    f"a {event} group holds moru's hook and hooks of its own; "
                    "move the repository's own hooks into a group of their own"
                )
    return settings


def runs_moru(hook: object) -> bool:
    """Whether a hook is moru's: its command starts with COMMAND."""
    return isinstance(hook, dict) and str(hook.get("command", "")).startswith(COMMAND)


def has_moru(group: object) -> bool:
    """Whether any hook of a matcher group is moru's."""
    hooks = group.get("hooks") if isinstance(group, dict) else None
    return isinstance(hooks, list) and any(runs_moru(hook) for hook in hooks)


def same_content(a: dict[str, Any], b: dict[str, Any]) -> bool:
    """Whether two settings hold the same: the same keys and values but
    `hooks`, and in each event the same moru groups and the same groups of
    the repository's own, each in its order, however the two interleave."""
    if {k: v for k, v in a.items() if k != "hooks"} != {
        k: v for k, v in b.items() if k != "hooks"
    }:
        return False

    def parts(settings: dict[str, Any]) -> dict[str, tuple[list[Any], list[Any]]]:
        return {
            event: (
                [g for g in groups if is_moru(g)],
                [g for g in groups if not is_moru(g)],
            )
            for event, groups in settings.get("hooks", {}).items()
            if groups
        }

    return parts(a) == parts(b)


def is_moru(group: object) -> bool:
    """Whether a matcher group is moru's: every hook in it, at least one,
    is moru's."""
    if not isinstance(group, dict):
        return False
    hooks = group.get("hooks")
    return (
        isinstance(hooks, list)
        and bool(hooks)
        and all(runs_moru(hook) for hook in hooks)
    )


def moru_groups(settings: dict[str, Any]) -> dict[str, list[Any]]:
    """moru's groups of each event that has any, in file order."""
    out: dict[str, list[Any]] = {}
    for event, groups in settings.get("hooks", {}).items():
        mine = [group for group in groups if is_moru(group)]
        if mine:
            out[event] = mine
    return out


def region(data: bytes) -> bytes:
    """moru's groups in a canonical form, the bytes a MANIFEST hashes; a file
    that cannot be read as settings yields a marker no sync writes, so its
    hash differs."""
    try:
        groups = moru_groups(parse(data))
    except SettingsError:
        return b"unreadable\n"
    return (json.dumps(groups, sort_keys=True, ensure_ascii=False) + "\n").encode()


def merge(data: bytes, template: bytes) -> bytes:
    """The settings with moru's groups replaced by the template's: each
    event's moru groups first, the repository's own after them, an event
    left with no group dropped.

    # Errors
    SettingsError when the data cannot be read as settings.
    """
    settings = parse(data)
    wanted = parse(template).get("hooks", {})
    hooks: dict[str, list[Any]] = {}
    for event, groups in settings.get("hooks", {}).items():
        hooks[event] = [group for group in groups if not is_moru(group)]
    for event, groups in wanted.items():
        hooks[event] = [*groups, *hooks.get(event, [])]
    settings["hooks"] = {event: groups for event, groups in hooks.items() if groups}
    return (json.dumps(settings, indent=2, ensure_ascii=False) + "\n").encode()
