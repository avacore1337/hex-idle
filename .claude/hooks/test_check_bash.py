import unittest

from check_bash import problem

STOPPED = [
    "sed -i 's/a/b/' DESIGN.md",
    "cd web && sed -i.bak -e 's/a/b/' src/App.vue",
    "sed -Ei 's/a/b/' data/costs.toml",
    "grep -l a -r src | xargs sed -i 's/a/b/'",
    "perl -pi -e 's/a/b/' data/costs.toml",
    "cat > data/new.toml <<'E'\nx = 1\nE",
    "cat <<E >> FEEDBACK.md\ntext\nE",
    "tee web/src/a.ts <<E\ntext\nE",
    "python3 - <<'E'\np='DESIGN.md';s=open(p).read()\nopen(p,'w').write(s)\nE",
    "python3 -c \"import pathlib; pathlib.Path('a').write_text('b')\"",
    "git commit --no-verify -m 'x'",
    "git commit -nm x",
    "git -C ../work commit -am x -n",
    "git config core.hooksPath /dev/null",
    "git -c core.hooksPath=/dev/null commit -m x",
]

ALLOWED = [
    "sed -n 1,20p DESIGN.md",
    "sed -i 's/a/b/' /tmp/x/notes.txt",
    "S=/tmp/x; sed -i 's/a/b/' $S/notes.txt",
    "sed -i 's/a/b/' \"$S/notes.txt\"",
    "cat > $S/run.sh <<'E'\nsed -i 's/a/b/' x\nE",
    "grep -rn 'sed -i' docs",
    "cargo xtask verify > /tmp/x/v.txt 2>&1",
    "cargo xtask verify > out.txt",
    "python3 - <<'E'\nprint(open('DESIGN.md').read())\nE",
    "python3 - <<'E'\nopen('/tmp/x/a','w').write('b')\nE",
    "git commit -m 'never use --no-verify or sed -i'",
    "git commit -F - <<'E'\nDon't use sed -i, or cat > x\nE",
    "git commit -am 'a new thing'",
    "git config core.hooksPath .githooks",
    "git config --get core.hooksPath",
    "git log -n 3; git status",
    "echo \"it's fine",
    "",
]


class CheckBash(unittest.TestCase):
    def test_stopped(self):
        for command in STOPPED:
            with self.subTest(command):
                self.assertIsNotNone(problem(command))

    def test_allowed(self):
        for command in ALLOWED:
            with self.subTest(command):
                self.assertIsNone(problem(command))


if __name__ == "__main__":
    unittest.main()
