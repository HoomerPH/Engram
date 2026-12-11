# Release Signing

Engram's Windows installer is Authenticode-signed for free through the
**SignPath Foundation** (free code signing for open source), which
verifies that release binaries were built from this public repository
in GitHub Actions. Two different signatures are involved:

- **Authenticode** (publisher trust / SmartScreen): done by SignPath in
  CI. Publisher shown to users is the SignPath Foundation.
- **Tauri updater** (minisign): signed artifacts for the in-app updater
  use a private key generated locally (`desktop/.tauri/updater.key`,
  gitignored — never commit it; back it up somewhere safe offline,
  losing it breaks future updates).

## One-time SignPath setup (repo owner)

1. **Repo public on GitHub.** SignPath verifies the project builds
   from a public repository: `github.com/HoomerPH/Engram`.
2. **Apply to the SignPath Foundation** at
   [signpath.org](https://signpath.org): project name *Engram*, repo
   URL above, license MIT (see `LICENSE`), build system GitHub
   Actions. Approval assigns your organization/project and a signing
   policy slug — note all three IDs from the policy details page.
3. **In the SignPath portal**, create (or confirm) the project with
   the repo URL, link *GitHub.com* as trusted build system, and make
   sure an artifact configuration with slug `windows-exe` exists —
   import `/.signpath/artifact-configurations/windows-exe.xml` from
   this repo (it signs `Engram_*-setup.exe`, `engram-desktop.exe`,
   and `engram.exe` inside the uploaded zip). Create a dedicated CI
   user and an API token scoped to submit signing requests for this
   project.
4. **GitHub secrets/variables** (repo Settings):
   - secret `SIGNPATH_API_TOKEN`
   - secret `TAURI_SIGNING_PRIVATE_KEY` — contents of
     `desktop/.tauri/updater.key`
   - variable `SIGNPATH_ORGANIZATION_ID`
   - variable `SIGNPATH_PROJECT_SLUG`
   - variable `SIGNPATH_SIGNING_POLICY_SLUG`
5. **Enable updater signing in the workflow:** in
   `.github/workflows/release-signpath.yml`, add to the *Build Tauri
   bundle* step:
   `env: TAURI_SIGNING_PRIVATE_KEY: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY }}`
   (left out initially so builds don't fail before the secret exists).

## Releasing

```bash
git tag v0.1.0
git push origin v0.1.0
```

The workflow builds the frontend, server, and bundle, submits the
executables to SignPath, waits for completion, and drafts a GitHub
release containing the signed installer. Verify locally after
downloading the asset:

```powershell
Get-AuthenticodeSignature .\Engram_0.1.0_x64-setup.exe | Format-List SignerCertificate, Status
```

Expect signer *SignPath Foundation* and `Status: Valid`. Then publish
the draft release.

Without the SignPath secrets the workflow still builds, but produces
unsigned artifacts and skips publishing (manual runs only).

## Commercial certificate alternative

`desktop/scripts/sign.ps1` signs the setup executable, app exe, and
sidecar with a certificate from the Windows store
(`ENGRAM_SIGNING_THUMBPRINT`). It was tested end-to-end with a
self-signed certificate (signatures embed correctly; trust requires a
real CA-issued OV/EV certificate or Microsoft Artifact Signing).