#!/usr/bin/env bash
#
# The fit walk line of a release candidate (ADR 0376 items 155 to 158).
#
# Usage:
#   tools/check-fit-walk.sh VERSION [COMMIT]
#
# COMMIT is the commit of the tag, and the default is HEAD. The notes file
# docs/releases/VERSION.md in COMMIT must have one line
#
#   Fit walk: pass at SHA
#
# SHA identifies the commit where the walks passed (ADR 0376 items 146 and 154).
# SHA must be COMMIT or an ancestor of COMMIT.
# The files in crates/api/ui/ must be the same in SHA and COMMIT.
# Candidates through 0.1.0-rc.39 have no line (ADR 0376 item 158).
#
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "${ROOT}"

version="${1:?usage: check-fit-walk.sh VERSION [COMMIT]}"
commit="${2:-HEAD}"
notes="docs/releases/${version}.md"

if [[ "${version}" =~ ^0\.1\.0-rc\.([0-9]+)$ ]] && ((BASH_REMATCH[1] <= 39)); then
    exit 0
fi

fix="Use a commit after the last change in crates/api/ui/.
Do the page walk of ADR 0376 item 146.
Do the full sheet walk of item 154.
When the walks pass, add the line \"Fit walk: pass at SHA\" to ${notes}.
Commit the notes file.
Start this script again."
die() {
    echo "release-candidate: ADR 0376 §The Fit Check Before A Candidate: $1" >&2
    echo "${fix}" >&2
    exit 1
}

text="$(git show "${commit}:${notes}" 2>/dev/null)" || die "${notes} is not in the commit ${commit}."
mapfile -t lines < <(grep -E '^Fit walk: ' <<<"${text}" || true)
((${#lines[@]} == 1)) || die "${notes} must have one line \"Fit walk: pass at SHA\", and it has ${#lines[@]}."
[[ "${lines[0]}" =~ ^Fit\ walk:\ pass\ at\ ([0-9a-f]{7,40})$ ]] \
    || die "the line \"${lines[0]}\" is not \"Fit walk: pass at SHA\" with a hexadecimal SHA of 7 to 40 characters."
walked="$(git rev-parse -q --verify "${BASH_REMATCH[1]}^{commit}")" \
    || die "the commit ${BASH_REMATCH[1]} of the fit walk line is not in this repository."
git merge-base --is-ancestor "${walked}" "${commit}" \
    || die "the walk commit ${walked:0:7} is not an ancestor of ${commit}."
changed="$(git diff --name-only "${walked}" "${commit}" -- crates/api/ui/)"
[[ -z "${changed}" ]] \
    || die "these files under crates/api/ui/ changed after the walk commit ${walked:0:7}: $(tr '\n' ' ' <<<"${changed}")"
echo "fit walk: pass at ${walked:0:7}, and crates/api/ui/ has no change after it."
