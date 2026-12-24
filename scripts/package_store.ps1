param([string]$OutDir = "$PSScriptRoot/../store-dist")
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot/..").Path
$stage = Join-Path $env:RUNNER_TEMP 'gandalfabet-store-payload'
if (Test-Path -LiteralPath $stage) { throw 'Payload staging path already exists.' }
New-Item -ItemType Directory -Path $stage,$OutDir | Out-Null
New-Item -ItemType Directory -Path "$stage/Assets","$stage/tools" | Out-Null
Copy-Item -LiteralPath "$root/runtime/Gandalfabet.exe" -Destination "$stage/Gandalfabet.exe"
Copy-Item -LiteralPath "$root/runtime/tools/Syllabes.exe" -Destination "$stage/tools/Syllabes.exe"
Copy-Item -LiteralPath "$root/tools/Syllabes-source" -Destination "$stage/tools/Syllabes-source" -Recurse
Copy-Item -LiteralPath "$root/licenses/LICENCES.txt","$root/licenses/LICENSE-APACHE","$root/licenses/LICENSE-MIT" -Destination $stage
Copy-Item -LiteralPath "$root/scripts/AppxManifest.xml" -Destination $stage
@'
GANDALFABET - LA MAGIE DES MOTS
Traitement de texte scolaire local, Windows 10 et 11 x64.
Les préférences et la récupération restent dans le dossier utilisateur de Windows.
Les documents sont conservés à l'emplacement choisi lors de l'enregistrement.
Cette édition comprend la bibliothèque embarquée et le moteur local Syllabes.
Les collections externes optionnelles, notamment celles à usage non commercial, ne sont pas incluses dans cet emballage.
Voir LICENCES.txt, les notices et les sources correspondantes de Syllabes dans tools/Syllabes-source.
'@ | Set-Content -LiteralPath "$stage/LIRE-MOI.txt" -Encoding UTF8
python "$root/scripts/store_assets.py" "$root/assets/gandalfabet.png" "$stage/Assets"
if ($LASTEXITCODE) { throw 'Store logo generation failed' }
# Exercise packaged executable entry points under a fresh writable user directory.
$proof = Join-Path $env:RUNNER_TEMP 'gandalfabet-store-proof'
New-Item -ItemType Directory -Path "$proof/appdata","$proof/temp" | Out-Null
$env:LOCALAPPDATA = "$proof/appdata"
$env:TEMP = "$proof/temp"
$env:TMP = "$proof/temp"
Remove-Item Env:GANDALFABET_DATA_DIR,Env:GANDALFABET_LIBRARY_ROOT,Env:GANDALFABET_SYLLABLES -ErrorAction SilentlyContinue
# Working directory is deliberately the user data directory, not the package.
Push-Location $proof
try {
    $app = "$stage/Gandalfabet.exe"
    foreach ($test in @('--verify','--verify-dys')) {
        $p = Start-Process -FilePath $app -ArgumentList "$test `"$proof/$($test.TrimStart('-'))`"" -PassThru -Wait -WindowStyle Hidden
        if ($p.ExitCode -ne 0) { throw "$test failed: $($p.ExitCode)" }
    }
} finally { Pop-Location }
if (!(Test-Path -LiteralPath "$proof/appdata/Gandalfabet/diagnostic.log")) { throw 'No writable-user diagnostic log' }
if (Test-Path -LiteralPath "$stage/data") { throw 'Unexpected app-directory data' }
$v = Get-Content -LiteralPath "$proof/verify/verification.json" -Raw | ConvertFrom-Json
$d = Get-Content -LiteralPath "$proof/verify-dys/verification.json" -Raw | ConvertFrom-Json
if (!$v.native_roundtrip -or !$v.recovery_roundtrip -or $v.library_images -ne 1162 -or !$v.offline) { throw 'Native document, recovery or packaged catalog verification failed' }
if (!$d.text_and_banner_preserved -or !$d.native_odt_reopened -or !$d.removal_restores_original) { throw 'DYS validation failed' }
Copy-Item -LiteralPath "$proof/verify/verification.json" -Destination "$OutDir/verification.json"
Copy-Item -LiteralPath "$proof/verify-dys/verification.json" -Destination "$OutDir/verification-dys.json"
$make = Get-ChildItem 'C:/Program Files (x86)/Windows Kits/10/bin' -Recurse -Filter makeappx.exe -File | Where-Object { $_.Directory.Name -eq 'x64' } | Sort-Object FullName -Descending | Select-Object -First 1
if (!$make) { throw 'Windows MakeAppx x64 missing.' }
$msix = Join-Path $OutDir 'Gandalfabet-0.39.2.0-store-candidate.msix'
& $make.FullName pack /d $stage /p $msix /o
if ($LASTEXITCODE) { throw 'MakeAppx failed' }
python "$root/scripts/verify_store_package.py" $msix
if ($LASTEXITCODE) { throw 'Store candidate checks failed' }
(Get-FileHash -Algorithm SHA256 -LiteralPath $msix).Hash.ToLowerInvariant() + ' *' + (Split-Path -Leaf $msix) | Set-Content -LiteralPath "$OutDir/SHA256SUMS-store.txt" -Encoding ascii
Write-Host "Candidate created: $msix"
