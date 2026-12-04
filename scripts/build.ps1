param([switch]$SkipTests)
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot)
try {
    $cargo = if ($env:GANDALFABET_CARGO) { $env:GANDALFABET_CARGO } else { 'cargo' }
    if (-not $SkipTests) {
        & $cargo test --locked
        if ($LASTEXITCODE) { throw 'Tests en échec.' }
    }
    & $cargo build --release --locked
    if ($LASTEXITCODE) { throw 'Compilation en échec.' }
    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
    New-Item -ItemType Directory -Force -Path runtime | Out-Null
    Copy-Item -LiteralPath (Join-Path $target 'release/gandalfabet.exe') -Destination runtime/Gandalfabet.exe -Force
    & python scripts/generate_licenses.py
    if ($LASTEXITCODE) { throw 'Mentions légales incomplètes.' }
} finally {
    Pop-Location
}
