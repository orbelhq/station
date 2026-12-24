#!/usr/bin/env bash
# Writes the draft release of the version in tauri.conf.json, or refreshes it when a build runs again.
# Outputs `release`, the id of the draft (empty when the version is already published), and `notes`.
set -euo pipefail

version=$(jq -r .version app/src-tauri/tauri.conf.json)
tag="v$version"
releases="repos/$GITHUB_REPOSITORY/releases"

find_release() {
  gh api "$releases" --paginate --jq ".[] | select(.tag_name == \"$tag\") | \"\(.id) \(.draft)\"" | head -n 1
}

read -r id draft <<< "$(find_release)" || true

if [ "${draft:-}" = false ]; then
  echo "::notice::$tag is already published: nothing to build."
  echo "release=" >> "$GITHUB_OUTPUT"
  exit 0
fi

# The lines between the title of this version and the next one, or the links that end the file.
notes=$(awk -v title="## [$version]" '
  index($0, title) == 1 { found = 1; next }
  found && /^(## |\[)/ { exit }
  found
' CHANGELOG.md | sed '/./,$!d')

if [ -z "$notes" ]; then
  echo "::error::CHANGELOG.md has no entry for $version."
  exit 1
fi

fields=(
  -f "tag_name=$tag" -f "target_commitish=$GITHUB_SHA" -F draft=true
  -f "name=Orbel Station $tag" -f "body=$notes"
)

if [ -n "${id:-}" ]; then
  gh api -X PATCH "$releases/$id" "${fields[@]}" --silent
else
  id=$(gh api -X POST "$releases" "${fields[@]}" --jq .id)
fi

{
  echo "release=$id"
  echo "notes<<END_OF_NOTES"
  echo "$notes"
  echo "END_OF_NOTES"
} >> "$GITHUB_OUTPUT"
