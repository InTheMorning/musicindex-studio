#!/usr/bin/env bash
#
# Sign, notarize and verify the macOS files of a desktop release (ADR 0387).
# The release workflow runs it on a macOS runner. It does not run on Linux.
#
# Usage:
#   tools/macos_release.sh check-secrets
#   tools/macos_release.sh import-identity
#   tools/macos_release.sh sign-shell BINARY
#   tools/macos_release.sh finish-dmg BUNDLE_DIR
#   tools/macos_release.sh remove-keychain
#
# The secrets come from the environment: APPLE_CERTIFICATE (a base64 .p12 of
# the Developer ID Application certificate), APPLE_CERTIFICATE_PASSWORD,
# APPLE_ID, APPLE_PASSWORD (the app-specific password "Studio notary") and
# APPLE_TEAM_ID. import-identity writes APPLE_SIGNING_IDENTITY and
# STUDIO_KEYCHAIN to GITHUB_ENV.
#
set -euo pipefail

APP_ID="org.musicindex.studio"
SHELL_ID="org.musicindex.studio.desktop"
DMG_ID="org.musicindex.studio.dmg"
PROFILE="Studio-notary"
RUNBOOK='docs/runbooks/desktop-release.md, section "Sign and notarize the macOS files"'

fail() {
    echo "::error::ADR 0387: $1" >&2
    exit 1
}

requirement() {
    printf 'identifier "%s" and anchor apple generic and certificate leaf[subject.OU] = "%s"' "$1" "${APPLE_TEAM_ID}"
}

check_secrets() {
    local missing=() name
    for name in APPLE_CERTIFICATE APPLE_CERTIFICATE_PASSWORD APPLE_ID APPLE_PASSWORD APPLE_TEAM_ID; do
        [[ -n "${!name:-}" ]] || missing+=("${name}")
    done
    if (( ${#missing[@]} > 0 )); then
        fail "item 3: these secrets are missing: ${missing[*]}. Studio publishes no macOS file that is not signed and notarized. Add each secret with the steps in ${RUNBOOK}. Then run the workflow again."
    fi
    [[ "${APPLE_TEAM_ID}" =~ ^[A-Z0-9]{10}$ ]] \
        || fail "item 3: APPLE_TEAM_ID must be the team ID of 10 letters and digits. See ${RUNBOOK}."
    echo "All five Apple secrets are set."
}

# Import the certificate into a temporary keychain, select the identity by its
# SHA-1 hash, and keep the notary credential in the same keychain.
keychain_path() {
    printf '%s/studio-signing.keychain-db' "${RUNNER_TEMP:?}"
}

import_identity() {
    check_secrets
    local keychain
    keychain="$(keychain_path)"
    local certificate="${RUNNER_TEMP}/studio-signing.p12"
    local pems="${RUNNER_TEMP}/studio-certificates"
    local keychain_password
    keychain_password="$(openssl rand -base64 24)"
    printf '%s' "${APPLE_CERTIFICATE}" | base64 --decode > "${certificate}"
    security create-keychain -p "${keychain_password}" "${keychain}"
    security set-keychain-settings -lut 21600 "${keychain}"
    security unlock-keychain -p "${keychain_password}" "${keychain}"
    security import "${certificate}" -k "${keychain}" -P "${APPLE_CERTIFICATE_PASSWORD}" -T /usr/bin/codesign
    rm -f "${certificate}"
    security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "${keychain_password}" "${keychain}" > /dev/null
    # Tauri signs from the default keychain search list.
    local others
    others="$(security list-keychains -d user | tr -d '"')"
    # shellcheck disable=SC2086
    security list-keychains -d user -s "${keychain}" ${others}
    security default-keychain -d user -s "${keychain}"

    # Of the valid Developer ID Application identities of the team, use the
    # one that expires last.
    mkdir -p "${pems}"
    security find-certificate -a -Z -p "${keychain}" \
        | awk -v dir="${pems}" '/^SHA-1 hash:/ {file = dir "/" $3 ".pem"} /BEGIN CERTIFICATE/,/END CERTIFICATE/ {print > file}'
    local identity="" latest=0 hash end seconds
    while read -r hash; do
        [[ -f "${pems}/${hash}.pem" ]] || continue
        end="$(openssl x509 -noout -enddate -in "${pems}/${hash}.pem" | cut -d= -f2)"
        seconds="$(python3 -c 'import ssl, sys; print(int(ssl.cert_time_to_seconds(sys.argv[1])))' "${end}")"
        if (( seconds > latest )); then
            latest="${seconds}"
            identity="${hash}"
        fi
    done < <(security find-identity -v -p codesigning "${keychain}" \
        | awk -v team="(${APPLE_TEAM_ID})\"" '/"Developer ID Application: / && index($0, team) {print $2}')
    rm -rf "${pems}"
    [[ -n "${identity}" ]] \
        || fail "item 1: APPLE_CERTIFICATE has no valid Developer ID Application identity of the team in APPLE_TEAM_ID. Export the certificate again with the steps in ${RUNBOOK}."

    xcrun notarytool store-credentials "${PROFILE}" --apple-id "${APPLE_ID}" --team-id "${APPLE_TEAM_ID}" \
        --password "${APPLE_PASSWORD}" --keychain "${keychain}" > /dev/null \
        || fail "item 2: Apple refused APPLE_ID, APPLE_PASSWORD or APPLE_TEAM_ID. Make the app-specific password \"Studio notary\" again with the steps in ${RUNBOOK}."

    echo "APPLE_SIGNING_IDENTITY=${identity}" >> "${GITHUB_ENV}"
    echo "STUDIO_KEYCHAIN=${keychain}" >> "${GITHUB_ENV}"
    echo "Signing identity: ${identity}"
}

# Send FILE to the notary service, and stop unless Apple accepts it.
notarize() {
    local file="$1" result status id code=0
    result="$(xcrun notarytool submit "${file}" --keychain-profile "${PROFILE}" --keychain "${STUDIO_KEYCHAIN}" \
        --wait --output-format json)" || code=$?
    status="$(python3 -c 'import json, sys; print(json.loads(sys.argv[1] or "{}").get("status", ""))' "${result}" 2>/dev/null)" || status=""
    if (( code != 0 )) || [[ "${status}" != Accepted ]]; then
        id="$(python3 -c 'import json, sys; print(json.loads(sys.argv[1] or "{}").get("id", ""))' "${result}")"
        [[ -z "${id}" ]] || xcrun notarytool log "${id}" --keychain-profile "${PROFILE}" --keychain "${STUDIO_KEYCHAIN}" >&2 || true
        fail "item 4: the notary service did not accept $(basename "${file}") (status: ${status:-none}, exit ${code})."
    fi
    echo "Notarized: $(basename "${file}")"
}

# Stop unless PATH has a Developer ID signature of the team, the identifier ID,
# a secure timestamp and, for code, the hardened runtime and no get-task-allow.
verify_signature() {
    local path="$1" id="$2" code="$3" details
    codesign --verify --deep --strict --verbose=2 -R="$(requirement "${id}")" "${path}" \
        || fail "item 4: the signature of $(basename "${path}") does not agree with the requirement."
    details="$(codesign --display --verbose=4 "${path}" 2>&1)"
    grep -q '^Timestamp=' <<< "${details}" \
        || fail "item 1: $(basename "${path}") has no secure timestamp."
    if [[ "${code}" == code ]]; then
        grep -Eq '^CodeDirectory .*flags=0x[0-9a-f]*\(.*runtime' <<< "${details}" \
            || fail "item 1: $(basename "${path}") does not use the hardened runtime."
        local entitlements
        entitlements="$(codesign --display --entitlements - --xml "${path}" 2>/dev/null)" \
            || fail "item 1: codesign cannot read the entitlements of $(basename "${path}")."
        if grep -q 'get-task-allow' <<< "${entitlements}"; then
            fail "item 1: $(basename "${path}") has the entitlement get-task-allow."
        fi
    fi
}

# The bare binary of the desktop shell archive. A bare binary cannot hold a
# stapled ticket, so Gatekeeper asks Apple for it at the first start.
sign_shell() {
    local binary="$1" upload="${RUNNER_TEMP}/studio-desktop-notary.zip"
    [[ -f "${binary}" ]] || fail "item 4: ${binary} is missing."
    codesign --force --options runtime --timestamp --identifier "${SHELL_ID}" \
        --sign "${APPLE_SIGNING_IDENTITY}" "${binary}"
    verify_signature "${binary}" "${SHELL_ID}" code
    ditto -c -k --norsrc --noextattr --keepParent "${binary}" "${upload}"
    notarize "${upload}"
    rm -f "${upload}"
}

one_file() {
    local pattern="$1" found=()
    shopt -s nullglob
    # shellcheck disable=SC2206
    found=(${pattern})
    shopt -u nullglob
    (( ${#found[@]} == 1 )) || fail "item 4: expected one file for ${pattern}, found ${#found[@]}."
    printf '%s\n' "${found[0]}"
}

# Tauri signs, notarizes and staples the app. It signs the DMG, but it does not
# notarize or staple the DMG, and it does not check the staple of the app.
finish_dmg() {
    local bundle_dir="$1" app dmg mount
    app="$(one_file "${bundle_dir}/macos/*.app")"
    dmg="$(one_file "${bundle_dir}/dmg/*.dmg")"

    verify_signature "${app}" "${APP_ID}" code
    xcrun stapler validate "${app}" || fail "item 4: the app has no stapled notary ticket."
    spctl --assess --type execute --verbose=2 "${app}" || fail "item 4: Gatekeeper refuses the app."

    codesign --force --timestamp --identifier "${DMG_ID}" --sign "${APPLE_SIGNING_IDENTITY}" "${dmg}"
    verify_signature "${dmg}" "${DMG_ID}" file
    notarize "${dmg}"
    xcrun stapler staple "${dmg}"
    xcrun stapler validate "${dmg}" || fail "item 4: the DMG has no stapled notary ticket."
    spctl --assess --type open --context context:primary-signature --verbose=2 "${dmg}" \
        || fail "item 4: Gatekeeper refuses the DMG."

    mount="$(mktemp -d "${RUNNER_TEMP}/studio-dmg.XXXXXX")"
    hdiutil attach -nobrowse -readonly -mountpoint "${mount}" "${dmg}" > /dev/null
    # shellcheck disable=SC2064
    trap "hdiutil detach '${mount}' > /dev/null 2>&1 || true" EXIT
    local inside copy
    inside="$(one_file "${mount}/*.app")"
    verify_signature "${inside}" "${APP_ID}" code
    # stapler needs a folder that it can write, and the image is read-only.
    copy="$(mktemp -d "${RUNNER_TEMP}/studio-dmg-app.XXXXXX")"
    ditto "${inside}" "${copy}/$(basename "${inside}")"
    xcrun stapler validate "${copy}/$(basename "${inside}")" \
        || fail "item 4: the app in the DMG has no stapled notary ticket."
    rm -rf "${copy}"
    echo "The app and the DMG are signed, notarized and stapled."
}

remove_keychain() {
    local keychain
    keychain="$(keychain_path)"
    if [[ -f "${keychain}" ]]; then
        security delete-keychain "${keychain}"
    fi
    rm -f "${RUNNER_TEMP:-/nonexistent}/studio-signing.p12"
}

command="${1:-}"
case "${command}" in
    check-secrets) check_secrets ;;
    import-identity) import_identity ;;
    sign-shell) sign_shell "${2:?BINARY}" ;;
    finish-dmg) finish_dmg "${2:?BUNDLE_DIR}" ;;
    remove-keychain) remove_keychain ;;
    *) sed -n '2,17p' "$0" >&2; exit 1 ;;
esac
