#!/usr/bin/env bash
set -euo pipefail

fail() { echo "API pin: $*" >&2; exit 1; }
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
api_entry=$(git -C "$root" ls-tree HEAD -- third_party/mycel-api)
read -r mode kind api_sha path <<< "$api_entry"
[[ $mode == 160000 && $kind == commit && $api_sha =~ ^[0-9a-f]{40}$ && $path == third_party/mycel-api ]] || fail 'missing or invalid third_party/mycel-api gitlink'
module_path=$(git -C "$root" config --blob HEAD:.gitmodules --get-all submodule.third_party/mycel-api.path)
module_url=$(git -C "$root" config --blob HEAD:.gitmodules --get-all submodule.third_party/mycel-api.url)
[[ $module_path == third_party/mycel-api && $module_url == https://github.com/MycelDB/mycel-api.git ]] || fail 'third_party/mycel-api must use the canonical API repository'
case "${1:-}" in
  commit) [[ $# == 1 ]] || fail 'usage: commit'; printf '%s\n' "$api_sha"; exit ;;
  verify) [[ $# == 2 || $# == 3 ]] || fail 'usage: verify <api-checkout> [sdk-release-tag]' ;;
  *) fail 'usage: commit | verify <api-checkout> [sdk-release-tag]' ;;
esac

api_root=$(cd -- "$2" && pwd -P)
[[ $(git -C "$api_root" rev-parse --show-toplevel) == "$api_root" ]] || fail 'not the root of an API checkout'
[[ $(git -C "$api_root" rev-parse HEAD) == "$api_sha" ]] || fail "checkout is not pinned commit $api_sha"
status=$(git -C "$api_root" status --porcelain --untracked-files=all)
ignored=$(git -C "$api_root" ls-files --others --ignored --exclude-standard -- api/proto)
[[ -z $status && -z $ignored && -d $api_root/api/proto ]] || fail 'API source must be clean and contain only tracked files in api/proto'
printf 'Verified API checkout %s\n' "$api_sha"

# Development may test an exact API commit before the API tag is published.
[[ $# == 3 ]] || exit 0
sdk_tag=$3
api_tag=$(<"$root/.release/mycel-api-tag")
tag_pattern='^v((0|[1-9][0-9]*)\.(0|[1-9][0-9]*))\.(0|[1-9][0-9]*)(-[0-9A-Za-z.-]+)?$'
[[ $sdk_tag =~ $tag_pattern ]] || fail "invalid SDK release tag: $sdk_tag"
sdk_line=${BASH_REMATCH[1]}
[[ $api_tag =~ $tag_pattern ]] || fail "invalid API tag: $api_tag"
[[ ${BASH_REMATCH[1]} == "$sdk_line" ]] || fail "API and SDK major/minor differ: $api_tag vs $sdk_tag"
if [[ $sdk_tag != *-* && $api_tag == *-* ]]; then
  fail 'a stable SDK tag cannot use a prerelease API tag'
fi
jq -e --arg tag "$sdk_tag" --arg line "$sdk_line" \
  '.component_release == $tag and .mycel_api_line == $line' \
  "$root/.release/mycel-compatibility.json" >/dev/null || fail 'compatibility metadata does not match the release tag/API line'
ref="refs/tags/$api_tag"
refs=$(git ls-remote --exit-code https://github.com/MycelDB/mycel-api.git "$ref" "$ref^{}") || fail "cannot read published API tag $api_tag"
# For annotated tags use the peeled commit; for lightweight tags use the ref itself.
peeled=$(awk -v ref="$ref" '$2 == ref { direct=$1 } $2 == ref "^{}" { peeled=$1 } END { print (peeled == "" ? direct : peeled) }' <<< "$refs")
[[ $peeled == "$api_sha" ]] || fail "published API tag $api_tag does not identify pinned commit $api_sha"
printf 'Verified published API tag %s at %s for %s\n' "$api_tag" "$api_sha" "$sdk_tag"
