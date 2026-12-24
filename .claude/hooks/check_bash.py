"""Stops shell commands that break two rules from CLAUDE.md:

- Files in the project are edited with Edit and Write, not by scripts.
- Nobody skips the check before a commit.

Temporary files are free to change. When in doubt, a command is allowed.
"""

import json
import re
import shlex
import sys

HEREDOC = re.compile(r"(?<!<)<<-?[ \t]*(['\"]?)(\w+)\1")
TEMPORARY = re.compile(r"^(/tmp/|/dev/|\$\{?(S|TMPDIR|CLAUDE_JOB_DIR)\b)|scratchpad")
SCRIPT_WRITES = re.compile(
    r"""\.write_text\(|\.write_bytes\(|writeFileSync\(|open\([^)\n]*,\s*(mode=)?['"][wax]"""
)
SCRIPT_TEMPORARY = re.compile(r"/tmp/|scratchpad|environ|argv")
INTERPRETER = re.compile(r"^(.*/)?(python[\d.]*|node|perl|ruby)$")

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
    lexer = shlex.shlex(command, posix=True, punctuation_chars=";&|()<>\n")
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


def is_temporary(path):
    return bool(TEMPORARY.search(path))


def problem(command):
    """Why this command isn't allowed, or None."""
    shell, bodies = split_heredocs(command)
    try:
        parts = simple_commands(shell)
    except ValueError:
        return None

    for words in parts:
        if "git" in words and "commit" in words[words.index("git") :]:
            options = words[words.index("commit") :]
            # -n is short for --no-verify, also inside something like -nm.
            short = any(re.match(r"^-[a-zA-Z]*n", o) and not o.startswith("-m") for o in options)
            if "--no-verify" in options or short:
                return SKIP
        if any("core.hookspath" in word.lower() for word in words) and "--get" not in words:
            if ".githooks" not in words:
                return SKIP

        for tool in ("sed", "perl"):
            if tool not in words:
                continue
            rest = words[words.index(tool) + 1 :]
            in_place = any(re.match(r"^(-[a-zA-Z]*i|--in-place)", word) for word in rest)
            if in_place and not any(is_temporary(word) for word in rest):
                return EDIT.format(f"`{tool} -i`")

        if "<<" in words or "<<-" in words:
            targets = [words[i + 1] for i, word in enumerate(words[:-1]) if word in (">", ">>")]
            if "tee" in words:
                after = words[words.index("tee") + 1 :]
                targets += [word for word in after[:2] if not word.startswith(("-", "<", ">"))][:1]
            if any(not is_temporary(target) for target in targets):
                return EDIT.format("a heredoc")

        if any(INTERPRETER.match(word) for word in words):
            scripts = list(bodies)
            scripts += [words[i + 1] for i, word in enumerate(words[:-1]) if word in ("-c", "-e")]
            for script in scripts:
                if SCRIPT_WRITES.search(script) and not SCRIPT_TEMPORARY.search(script):
                    return EDIT.format("a script")
    return None


if __name__ == "__main__":
    reason = problem(json.load(sys.stdin).get("tool_input", {}).get("command", ""))
    if reason:
        print(reason, file=sys.stderr)
        sys.exit(2)
