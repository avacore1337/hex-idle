# Checks and publishing on GitHub

`workflows/publish.yml` runs `cargo xtask verify` on every push, and publishes the game to the branch `gh-pages`, which GitHub Pages serves:

| Branch | Address | When |
|---|---|---|
| `main`, the real game without cheats | https://avacore1337.github.io/hex-idle/ | after every check has passed |
| `main` with the dev menu | https://avacore1337.github.io/hex-idle/dev/ | at the same time. It has the same saved game |
| any other | `https://avacore1337.github.io/hex-idle/preview/<branch>/` | right away, next to the checks |

- Previews have the dev menu. `npm run real` in `web/` builds the real game on your own computer, in `web/dist-real/`.
- The two halves of the checks run on two computers, as `cargo xtask verify rust` and `cargo xtask verify web`.
- Pages needs up to a minute more to show the new files. The browser may keep an old page for ten minutes.
- If a check fails on `main`, nothing is published and the page stays as it was. A preview may have bugs that the checks find later.
- A branch needs this workflow in it. Older ones get a preview once `main` is merged into them.
- Each preview has its own saved game and settings (`web/src/storage.ts`). They stay in the browser after the branch is gone.
- A preview opens with the preset in `web/start.mjs`, if that names its branch. That replaces the saved game there once, and again when the preset changes. `main` never does this.
- Every publish also removes the previews of deleted branches. Once the workflow is on `main`, deleting a branch does that right away.
- Folders on `gh-pages` outside `preview/` that were made by hand are left alone.

## How did a run go?

In a browser: https://github.com/avacore1337/hex-idle/actions. Without signing in, for one commit:

```text
curl -s "https://api.github.com/repos/avacore1337/hex-idle/actions/runs?event=push&head_sha=$(git rev-parse HEAD)"
```

Look at `status` and `conclusion`. The `jobs_url` in there lists each step. `check-runs/<id of the job>/annotations` has the result of each check and the first errors. The full log needs a signed-in browser. The API allows 60 requests an hour, so ask once a minute at most.

## Updating tools

`install-tools.sh` has wasm-pack, wasm-bindgen and wasm-opt with their versions and checksums. When wasm-bindgen changes in `Cargo.lock`, the run fails and says to change it there too. Take the new checksum from the release page on GitHub.
