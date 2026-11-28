# Security policy

## Supported versions

Security fixes are applied to the latest release and the `main` branch. Older releases may not receive fixes.

## Reporting a vulnerability

Please do not open a public issue for a vulnerability that could:

- cause unintended registry writes
- bypass elevation checks
- create a path traversal or arbitrary file write
- trick the app into launching an arbitrary executable
- compromise the release workflow

Instead, use GitHub's private vulnerability reporting for this repository, or contact the maintainer through the security contact listed on the repository profile. Include:

- affected version/commit
- Windows version
- reproduction steps
- impact assessment
- any suggested fix

You should receive an acknowledgement as soon as practical. Please allow time for a fix before public disclosure.

## Threat model

The app intentionally:

- runs as the invoking user, with explicit self-elevation only when requested
- reads device data from `HKLM\SYSTEM\CurrentControlSet\Enum\PCI`
- writes only validated MSI/affinity values for devices discovered by the app
- creates backups next to the executable
- has no network client, telemetry, updater, service, or background process

The app does not defend against a compromised administrator account, malicious drivers, malware with registry access, or a tampered release artifact. Verify release checksums/attestations or build from source. Because the portable executable can self-elevate, keep it in a folder that only you can write to; a replaced executable or an admin-owned installed copy is outside the app's control.

## Release trust model

Release ZIPs are built and published by **GitHub Actions**, not from a developer PC.

- **Workflow:** [`.github/workflows/release.yml`](https://github.com/1stcorazon/msi-mode-manager/blob/main/.github/workflows/release.yml)
- **Trigger:** pushing a `v*` tag, or a manual workflow run with an existing tag
- **Runner:** GitHub-hosted `windows-latest`
- **Token:** the short-lived `GITHUB_TOKEN`, with `contents: write` only for the release job
- **Checkout:** `actions/checkout` pinned to a commit SHA, with credentials not persisted
- **Release upload:** the preinstalled `gh` CLI, not a third-party release action
- **Actions:** pinned to commit SHAs; Dependabot proposes updates for review
- **Artifacts:** SHA-256 checksum plus a GitHub build-provenance attestation

Every build log is public under the repository's **Actions** tab. Release notes link the exact workflow run and commit that produced the asset. The release is created by `github-actions[bot]`.

This removes the "developer's machine was compromised at upload time" risk. It does **not** make the build trustless: anyone with write access to the repository could still change the workflow or the source. The commit history and workflow runs are the audit trail. Building from source yourself remains the strongest check.

## Verifying a download

Each release includes `msi-mode-manager-v<version>-windows-x64.zip.sha256`.

On Windows PowerShell:

```powershell
Get-FileHash .\msi-mode-manager-v1.0.0-windows-x64.zip -Algorithm SHA256
Get-Content .\msi-mode-manager-v1.0.0-windows-x64.zip.sha256
```

The two hashes must match. Compare the result with the checksum on the release page as well, in case the ZIP and checksum file were both replaced. You can also verify the build provenance:

```powershell
gh attestation verify .\msi-mode-manager-v1.0.0-windows-x64.zip --repo 1stcorazon/msi-mode-manager
```

The current binaries are not code-signed; SmartScreen warnings are expected. Building from source remains the strongest verification.

## Out of scope

- Instability caused by intentionally changing MSI settings
- Devices that ignore or mishandle documented registry values
- Windows itself logging execution through Prefetch/Event Log/SmartScreen
- Third-party antivirus false positives

## No telemetry

The app does not collect, transmit, or store telemetry, analytics, device identifiers, or usage data.
