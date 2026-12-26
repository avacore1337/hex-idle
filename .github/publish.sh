#!/bin/bash
# Publishes a build of the game on GitHub Pages, which serves the branch
# `gh-pages`: `main` at the top, any other branch in preview/<branch>/. Also
# removes the previews of branches that no longer exist.
#
# publish.sh <checkout of gh-pages> [<build> <branch> <commit>]
#
# Without a build it only removes old previews.
set -euo pipefail

cd "$1"
build=${2:+$(realpath "$OLDPWD/$2")}
branch=${3:-}
commit=${4:-}

for attempt in 1 2 3 4 5; do
  # Other branches publish at the same time, so start from the newest each time.
  git fetch --quiet --depth 1 origin gh-pages
  git reset --quiet --hard FETCH_HEAD
  git clean --quiet -fdx
  # Lines of "<commit><tab>refs/heads/<branch>".
  heads=$(git ls-remote --heads origin)
  branches=$(cut -f 2 <<<"$heads")
  message="Remove previews of deleted branches"

  while IFS= read -r page; do
    old=$(dirname "${page#preview/}")
    if ! grep -Fxq -- "refs/heads/$old" <<<"$branches"; then
      echo "removing the preview of $old"
      rm -rf "preview/$old"
    fi
  done < <(git ls-files -z -- 'preview/*/index.html' | tr '\0' '\n')

  if [ -z "$build" ]; then
    :
  elif ! grep -Fxq -- "$commit"$'\t'"refs/heads/$branch" <<<"$heads"; then
    echo "$branch has moved on from $commit or is deleted, so this isn't published"
  elif [ "$branch" = main ]; then
    message="Publish main $commit"
    rm -rf index.html assets dev
    cp -r "$build/." .
  else
    message="Preview of $branch $commit"
    rm -rf "preview/$branch"
    mkdir -p "preview/$branch"
    cp -r "$build/." "preview/$branch"
  fi

  git add --all
  if git diff --cached --quiet; then
    echo "nothing to change"
    exit 0
  fi
  git commit --quiet --message "$message"
  if git push --quiet origin HEAD:gh-pages; then
    echo "$message"
    exit 0
  fi
  echo "attempt $attempt failed, probably because another branch was published"
  sleep $((RANDOM % 5 + 1))
done
exit 1
