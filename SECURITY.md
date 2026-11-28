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

## Release integrity

Release artifacts are built by GitHub Actions from tagged source. Releases include SHA-256 checksums and a GitHub build-provenance attestation. The current binaries are not code-signed; SmartScreen warnings are expected.

## Out of scope

- Instability caused by intentionally changing MSI settings
- Devices that ignore or mishandle documented registry values
- Windows itself logging execution through Prefetch/Event Log/SmartScreen
- Third-party antivirus false positives

## No telemetry

The app does not collect, transmit, or store telemetry, analytics, device identifiers, or usage data.
