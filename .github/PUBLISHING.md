# Checks and publishing on GitHub

`workflows/publish.yml` runs `cargo xtask verify` on every push, and publishes what passes to the branch `gh-pages`, which GitHub Pages serves:

| Branch | Address |
|---|---|
| `main` | https://avacore1337.github.io/hex-idle/ |
| any other | `https://avacore1337.github.io/hex-idle/preview/<branch>/` |

- It takes five to seven minutes, and up to a minute more before Pages shows the new files. The browser may keep an old page for ten minutes.
- If a check fails, nothing is published and the page stays as it was.
- A branch needs this workflow in it. Older ones get a preview once `main` is merged into them.
- Each preview has its own saved game and settings (`web/src/storage.ts`). They stay in the browser after the branch is gone.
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
