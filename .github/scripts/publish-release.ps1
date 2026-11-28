# ============================================================================
#  publish-release.ps1
# ============================================================================
#
#  Publishes the CI-built portable ZIP and its SHA-256 file.
#  Called by .github/workflows/release.yml.
#
#  Security notes:
#  - Uses the short-lived GITHUB_TOKEN supplied by the workflow (GH_TOKEN).
#    No personal access token is stored anywhere.
#  - Validates the tag and repository names before passing them to gh.
#  - Re-checks the ZIP hash against the checksum file before uploading.
#  - Creates the release if it does not exist; otherwise replaces the assets
#    and refreshes the notes. The tag itself is never moved.
#  - The release is created by github-actions[bot], not a maintainer account.
# ============================================================================

#Requires -Version 5.1
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$Tag,
    [Parameter(Mandatory = $true)][string]$Repo,
    [Parameter(Mandatory = $true)][string]$Zip,
    [Parameter(Mandatory = $true)][string]$Sum
)

$ErrorActionPreference = 'Stop'

# Only accept a normal version tag. This prevents unexpected characters from
# reaching the gh command line.
if ($Tag -notmatch '^v[0-9]+\.[0-9]+\.[0-9]+([-+][0-9A-Za-z.-]+)?$') {
    throw "Refusing to publish unexpected tag name: '$Tag'"
}

if ($Repo -notmatch '^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$') {
    throw "Refusing to publish to unexpected repository: '$Repo'"
}

foreach ($path in @($Zip, $Sum)) {
    if (-not (Test-Path -LiteralPath $path)) {
        throw "Missing release file: $path"
    }
}

$hash = ((Get-Content -LiteralPath $Sum -TotalCount 1) -split '\s+')[0]
$actual = (Get-FileHash -LiteralPath $Zip -Algorithm SHA256).Hash.ToLower()
if ($hash -ne $actual) {
    throw 'Checksum file does not match the ZIP.'
}

# Use the commit that was actually checked out. GITHUB_SHA can point at the
# default branch when the workflow is started manually for an existing tag.
$commit = (git rev-parse HEAD 2>$null | Out-String).Trim()
if ($LASTEXITCODE -ne 0 -or [string]::IsNullOrWhiteSpace($commit)) {
    $commit = $env:GITHUB_SHA
}

$serverUrl = if ($env:GITHUB_SERVER_URL) { $env:GITHUB_SERVER_URL } else { 'https://github.com' }
$runUrl = "$serverUrl/$Repo/actions/runs/$env:GITHUB_RUN_ID"

$notesPath = Join-Path ([System.IO.Path]::GetTempPath()) "msi-mode-manager-release-$Tag.md"
$notes = @(
    'Built and published automatically by GitHub Actions from the tagged source.',
    '',
    "- Commit: ``$commit``",
    "- Source: $serverUrl/$Repo/tree/$Tag",
    "- Changelog: $serverUrl/$Repo/blob/$Tag/CHANGELOG.md",
    "- Workflow run: $runUrl",
    "- ZIP SHA-256: ``$hash``",
    '',
    'The ZIP contains a statically linked portable executable. Verify the download with:',
    '',
    '```powershell',
    "Get-FileHash .\$(Split-Path -Leaf $Zip) -Algorithm SHA256",
    "Get-Content .\$(Split-Path -Leaf $Sum)",
    '```',
    '',
    'Verify the build provenance with:',
    '',
    '```powershell',
    "gh attestation verify .\$(Split-Path -Leaf $Zip) --repo $Repo",
    '```'
)
[System.IO.File]::WriteAllLines(
    $notesPath,
    [string[]]$notes,
    [System.Text.UTF8Encoding]::new($false)
)

try {
    gh release view $Tag --repo $Repo *> $null
    if ($LASTEXITCODE -eq 0) {
        Write-Host "Release $Tag exists; replacing assets."
        gh release upload $Tag $Zip $Sum --repo $Repo --clobber
        if ($LASTEXITCODE -ne 0) { throw 'gh release upload failed.' }

        gh release edit $Tag --repo $Repo --notes-file $notesPath
        if ($LASTEXITCODE -ne 0) { throw 'gh release edit failed.' }
    } else {
        Write-Host "Creating release $Tag."
        gh release create $Tag $Zip $Sum --repo $Repo --title $Tag --notes-file $notesPath --verify-tag --latest
        if ($LASTEXITCODE -ne 0) { throw 'gh release create failed.' }
    }

    gh release view $Tag --repo $Repo --json url --jq .url
    if ($LASTEXITCODE -ne 0) { throw 'Could not read the published release.' }
} finally {
    Remove-Item -LiteralPath $notesPath -Force -ErrorAction SilentlyContinue
}
