#!/usr/bin/env bash
# Validates `<type>(<scope>): <description>` in pull request titles and commit subjects.
#
#   check-pr-format.sh title "<title>"
#   check-pr-format.sh pr-commits <owner/repo> <number>   # read from the API, needs GH_TOKEN
#
# The scope is lowercase and may nest with `/`; the description has no trailing period.
set -euo pipefail

types='feat|fix|docs|refactor|perf|chore'
pattern="^(${types})\\([a-z0-9]+([/_-][a-z0-9]+)*\\)!?: [^ ](.*[^ .])?$"
fail=0

check() { # label subject
  if [[ $2 =~ $pattern ]]; then
    echo "✅ $1: $2"
  else
    echo "::error title=Invalid $1 ❌::\"$2\" is not <${types}>(<scope>): <description>"
    fail=1
  fi
}

case ${1:-} in
  title) check "title" "${2:?missing title}" ;;
  pr-commits)
    while IFS=$'\t' read -r sha subject; do
      check "commit ${sha:0:7}" "$subject"
    done < <(gh api --paginate "repos/${2:?missing repo}/pulls/${3:?missing number}/commits?per_page=100" \
      --jq '.[] | select((.parents | length) < 2) | [.sha, (.commit.message | split("\n")[0])] | @tsv')
    ;;
  *)
    echo "usage: $0 title <title> | pr-commits <repo> <number>" >&2
    exit 2 ;;
esac
exit $fail
