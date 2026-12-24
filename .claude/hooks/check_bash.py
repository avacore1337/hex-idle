"""Stops shell commands that break two rules from CLAUDE.md:

- Files in the project are edited with Edit and Write, not by scripts.
- Nobody skips the check before a commit.

Temporary files are free to change. It can't recognise everything, and when in
doubt, a command is allowed.
"""

import json
import re
import shlex
import sys

HEREDOC = re.compile(r"(?<!<)<<-?[ \t]*(['\"]?)(\w+)\1")
PROJECT_VARIABLE = re.compile(r"^\$\{?(PWD|HOME|CLAUDE_PROJECT_DIR)\b")
SCRIPT_WRITES = re.compile(
    r"""\.write_text\(|\.write_bytes\(|writeFileSync\(|open\([^)\n]*,\s*(mode=)?['"][wax]"""
)
SCRIPT_TEMPORARY = re.compile(r"/tmp/|scratchpad|environ|argv")
INTERPRETER = re.compile(r"^(.*/)?(python[\d.]*|node|perl|ruby)$")
IN_PLACE = {
    "sed": re.compile(r"^(-[nErsuz]*i|--in-place)"),
    "perl": re.compile(r"^-[pnlaw0-9]*i"),
}

EDIT = (
    "Use the Edit or Write tool to change project files, not {}. "
    "The owner asked for this. Temporary files in the scratchpad are fine."
)
SKIP = (
    "Don't skip the check before a commit. "
    "Run `cargo xtask verify`, fix what fails, and commit again."
)


def split_heredocs(command):
    """The command without the text of its heredocs, and those texts."""
    lines, bodies, waiting = [], [], []
    for line in command.split("\n"):
        if waiting:
            if line.strip() == waiting[0]:
                waiting.pop(0)
            else:
                bodies[-len(waiting)].append(line)
            continue
        lines.append(line)
        waiting = [match.group(2) for match in HEREDOC.finditer(line)]
        bodies.extend([] for _ in waiting)
    return "\n".join(lines), ["\n".join(body) for body in bodies]


def simple_commands(command):
    """Splits at ;, &&, | and line ends, but not inside quotes."""
    lexer = shlex.shlex(command.replace("\\\n", " "), posix=True, punctuation_chars=";&|()<>\n")
    lexer.whitespace = " \t\r"
    lexer.whitespace_split = True
    lexer.commenters = ""
    parts = [[]]
    for token in lexer:
        if token.strip(";&|()\n") == "":
            parts.append([])
        else:
            parts[-1].append(token)
    return [part for part in parts if part]


def split_redirects(words):
    """The words without redirects, the files written to, and if there is a heredoc."""
    kept, targets, heredoc = [], [], False
    words = iter(words)
    for word in words:
        if word.strip("<>&|") or not word:
            kept.append(word)
            continue
        target = next(words, "")
        if ">" in word and target:
            targets.append(target)
        heredoc = heredoc or word == "<<"
        if kept and kept[-1] in ("1", "2"):
            kept.pop()
    # Things in front of a command, such as `LANG=C`.
    while kept and (re.match(r"^\w+=", kept[0]) or kept[0] in ("env", "time", "exec", "command")):
        kept.pop(0)
    return kept, targets, heredoc


def is_temporary(path, inside):
    """`inside` says if the shell is in a temporary folder."""
    if path.startswith("$"):
        return not PROJECT_VARIABLE.match(path)
    if path.startswith(("/", "~")):
        return path.startswith(("/tmp/", "/dev/")) or path == "/tmp" or "scratchpad" in path
    return inside


def skips_check(words):
    """If this git command gets around the check before a commit."""
    rest = list(words[1:])
    while rest and rest[0].startswith("-"):
        option = rest.pop(0)
        if option in ("-C", "-c") and rest:
            if rest.pop(0).lower().startswith("core.hookspath="):
                return True
    if not rest:
        return False
    subcommand, *options = rest
    if subcommand == "config":
        lower = [option.lower() for option in options]
        if "core.hookspath" not in lower:
            return False
        value = options[lower.index("core.hookspath") + 1 :]
        return any("unset" in option for option in lower) or value not in ([], [".githooks"])
    if subcommand != "commit":
        return False
    options = iter(options)
    for option in options:
        if option == "--":
            break
        if option == "--no-verify":
            return True
        if not re.match(r"^-[a-zA-Z]", option):
            continue
        for at, flag in enumerate(option[1:], start=2):
            if flag == "n":
                return True
            # The rest is this flag's value, or the next word is.
            if flag in "mFCctuS":
                if flag in "mFCct" and at == len(option):
                    next(options, None)
                break
    return False


def edits_in_place(words, inside):
    """The name of the tool, if this is `sed -i` or `perl -i` on a project file."""
    if words[0] in ("xargs", "find"):
        at = next((i for i, word in enumerate(words) if word in IN_PLACE), None)
        if at is None:
            return None
        words = words[at:]
    tool = words[0]
    if tool not in IN_PLACE or not any(IN_PLACE[tool].match(word) for word in words[1:]):
        return None
    files, has_script = [], False
    rest = iter(words[1:])
    for word in rest:
        if re.match(r"^-\w*[ef]$", word):
            has_script = True
            next(rest, None)
        elif not word.startswith("-"):
            files.append(word)
    if not has_script:
        files = files[1:]
    if files and all(is_temporary(file, inside) for file in files):
        return None
    return tool


def problem(command):
    """Why this command isn't allowed, or None."""
    shell, bodies = split_heredocs(command)
    try:
        parts = simple_commands(shell)
    except ValueError:
        return None

    inside = False
    for part in parts:
        words, targets, heredoc = split_redirects(part)
        if not words:
            continue
        if words[0] == "cd":
            inside = len(words) > 1 and is_temporary(words[1], inside)
        if words[0] == "git" and skips_check(words):
            return SKIP
        if tool := edits_in_place(words, inside):
            return EDIT.format(f"`{tool} -i`")
        if words[0] == "tee":
            targets += [word for word in words[1:] if not word.startswith("-")]
        if heredoc and not all(is_temporary(target, inside) for target in targets):
            return EDIT.format("a heredoc")
        if INTERPRETER.match(words[0]) and not inside:
            scripts = bodies if heredoc else []
            scripts = scripts + [
                words[i + 1] for i, word in enumerate(words[:-1]) if word in ("-c", "-e")
            ]
            for script in scripts:
                if SCRIPT_WRITES.search(script) and not SCRIPT_TEMPORARY.search(script):
                    return EDIT.format("a script")
    return None


if __name__ == "__main__":
    reason = problem(json.load(sys.stdin).get("tool_input", {}).get("command", ""))
    if reason:
        print(reason, file=sys.stderr)
        sys.exit(2)
