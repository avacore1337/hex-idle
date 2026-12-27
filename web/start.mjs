// The preset that a branch opens with, from `data/dev/presets.toml`, so that
// nobody has to pick it in the dev menu to see what is new. It replaces the
// stored game once, and again when this changes. On localhost all branches share
// one stored game, so there it also does when you switch between them. Only the branch named here
// uses it, and `main` never does, so it can stay after a merge.
export const start = { branch: "store-tooltip", preset: "first_warehouse" }
