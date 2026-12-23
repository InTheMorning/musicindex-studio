# Desktop release drafts

## Purpose

The desktop workflow builds five archives and nine installers from a version tag.
It tests each archive on a native GitHub runner and creates a draft GitHub Release.
The installers are the AppImage, DEB and RPM of each Linux system, the DMG of each macOS system and the MSI of Windows ([ADR 0124](../archive/adr/0124-the-desktop-app-is-a-tauri-window-on-the-local-api.md)).
The desktop release has no server binary. The server image is published separately.

## Before a release

1. Make sure the four checks in `AGENTS.md` pass.
2. Set the workspace version in `Cargo.toml` and commit it with `Cargo.lock`.
3. Write the notes of the version in `docs/releases/VERSION.md` and commit them ([ADR 0387](../adr/0387-process-packages-and-releases.md)). Use the open human tests of the Studio phase plan for "Try this".
4. Run the `Desktop release` workflow by hand to check all five runners.

A manual run uploads archives and installers as workflow artifacts. It does not create a GitHub Release.
The two macOS jobs need the five secrets of [Sign and notarize the macOS files](#sign-and-notarize-the-macos-files). Without them, the two macOS jobs stop, and a tag makes no draft.

## Make a draft

1. Push a tag that matches the workspace version, such as `v0.1.0`.
2. Wait for all five build and smoke jobs to pass.
3. Open the draft GitHub Release and check its notes, its 14 files, and `SHA256SUMS.txt`. The 14 files are five archives and nine installers. The notes are the notes file of the version, then the text about the signed macOS files, the unsigned Windows and Linux files and the server image.
4. Test each archive on a normal desktop system before you publish the draft.
5. Publish the draft only after the remaining release checks pass.

The workflow refuses a tag that does not match `Cargo.toml`.
For a release candidate, run `tools/release-candidate.sh VERSION`. It checks the committed notes and the required fit walk. It sets the version, pushes `main`, waits for CI and pushes the tag. It then waits for the server image and deploys it unless you give `--no-deploy`.

The workflow marks a draft from a tag with a hyphen as a pre-release.
It keeps the Release as a draft. It does not publish it.
If a draft already exists, a new run replaces its assets and its notes after all five jobs pass.
A run refuses to change a published Release.

The smoke test extracts the archive, runs the binary, and checks the local UI.
It also checks the API token, the loopback Host rule, and vault data after a restart.
The installers have a file check, but no start test. The workflow examines the start bytes of each installer and gives it a fixed name. Test each installer on a normal desktop system.

The bundler refuses a pre-release version in the RPM and the MSI. The command `python tools/release_desktop.py bundle-config FORMAT` gives the replacement version for the build.

## Data and updates

The default collection folder uses the native local application data folder.
On macOS, Studio uses an old `~/.local/share/musicindex-studio` folder when it holds data and the new folder does not.
The first start of a version with collections moves the data of that folder to `collections/main/` in it ([ADR 0385](../adr/0385-collections-and-account-transfer.md)).
The library default stays in `~/musicindex/studio` under [ADR 0384](../adr/0384-library-and-file-operations.md) item 4.
An archive update needs manual replacement of the application folder.
Keep the data folders during replacement and removal.

## Sign and notarize the macOS files

[ADR 0387](../adr/0387-process-packages-and-releases.md) gives the rules. Each macOS job signs and notarizes the app, the DMG and the `studio-desktop` binary of the archive. When a secret is missing, the job stops before the build. The job never publishes an unsigned macOS file.

The workflow needs five repository secrets. Add each one at the page below, with **New repository secret**:

```
https://github.com/InTheMorning/musicindex-studio/settings/secrets/actions
```

| Secret | Value |
| --- | --- |
| `APPLE_CERTIFICATE` | The `.p12` file of the Developer ID Application certificate, in base64. |
| `APPLE_CERTIFICATE_PASSWORD` | The export password of that `.p12` file. |
| `APPLE_ID` | The Apple ID of the Apple Developer Program account. |
| `APPLE_PASSWORD` | The app-specific password "Studio notary". Use it only for Studio. |
| `APPLE_TEAM_ID` | The team ID of 10 letters and digits. |

An agent never asks for, types or keeps these values. Only the operator does these steps.

### The team ID

1. Open `https://developer.apple.com/account` and sign in.
2. Open **Membership details**. Copy **Team ID** into `APPLE_TEAM_ID`.

### The app-specific password "Studio notary"

1. Open `https://account.apple.com` and sign in with the Apple ID of the developer account.
2. Open **Sign-In and Security**, then **App-Specific Passwords**.
3. Select **+**. Type the name `Studio notary`. Select **Create**.
4. Copy the password into `APPLE_PASSWORD`. Apple shows it only one time.

Make a new password for Studio. Do not use the password of a different product. When you revoke a different product's password, Studio releases continue to work.

### The certificate

These steps make the certificate on Linux. They need OpenSSL 3.

1. Make a private key and a certificate signing request:

   ```
   openssl genrsa -out studio-developer-id.key 2048
   openssl req -new -key studio-developer-id.key -subj "/CN=Music Index Studio" -out studio-developer-id.csr
   ```

2. Open `https://developer.apple.com/account/resources/certificates/add`. Select **Developer ID Application**, then **Continue**. Select the profile type **G2 Sub-CA**. Upload `studio-developer-id.csr`. Download the `.cer` file into the same folder.
3. Make the `.p12` file. The command asks for an export password. Put the same password in `APPLE_CERTIFICATE_PASSWORD`:

   ```
   openssl x509 -inform DER -in developerID_application.cer -out studio-developer-id.pem
   openssl pkcs12 -export -legacy -inkey studio-developer-id.key -in studio-developer-id.pem -out studio-developer-id.p12
   base64 -w0 studio-developer-id.p12 > studio-developer-id.p12.txt
   ```

   The macOS keychain does not read the newer `.p12` encryption of OpenSSL 3. Thus the command uses `-legacy`.
4. Copy the text of `studio-developer-id.p12.txt` into `APPLE_CERTIFICATE`.
5. Keep `studio-developer-id.p12` and its password in your password manager. Then delete the other files of these steps.

### What the job checks

The script `tools/macos_release.sh` does each step. The job stops when one check fails:

- Before the build: each of the five secrets is set.
- The identity: the job imports the certificate into a temporary keychain. It selects the Developer ID Application identity of the team by its SHA-1 hash. When the `.p12` has more than one, it selects the one that expires last.
- The signature of the app, the DMG and `studio-desktop`: `codesign --verify --deep --strict` with the requirement of the identifier and the team. Each file has a secure timestamp. The app and `studio-desktop` use the hardened runtime and do not have `get-task-allow`.
- The notary service accepts each file. The app and the DMG have a stapled ticket (`xcrun stapler validate`). Gatekeeper accepts the app (`spctl --assess --type execute`) and the DMG (`spctl --assess --type open`).

The identifiers are `org.musicindex.studio` for the app, `org.musicindex.studio.desktop` for `studio-desktop` and `org.musicindex.studio.dmg` for the DMG.

## Signing and later packages

The maintainer must supply a Windows code-signing certificate or signing service.
Keep each credential in GitHub Actions secrets or a protected signing service. Do not put it in source or logs.

For Windows, select a certificate or Azure Artifact Signing account before you define its CI secrets.
The credential names depend on that choice. A new signature can still show a SmartScreen warning.
See the [Tauri Windows signing guide](https://v2.tauri.app/distribute/sign/windows/).

The native desktop shell has installers. Its signed updater is not configured.
The updater needs a private signing key in CI, its public key in the app, and an update endpoint.
Keep `TAURI_SIGNING_PRIVATE_KEY` and its optional password secret. See the [Tauri updater guide](https://v2.tauri.app/plugin/updater/).
Test installation, removal, and update recovery before enabling automatic updates.

## Failure and recovery

If a build or smoke job fails, do not publish the draft.
Fix the cause and run the workflow again. Check the new checksums before publication.
If an update fails, replace the application folder with the earlier binary.
Check the collection schema before you use an older binary with newer data.
