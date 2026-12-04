# Gandalfabet — La magie des mots

![Gandalfabet](assets/gandalfabet-logo.webp)

Traitement de texte scolaire autonome pour Windows 10 et 11 x64. Il ouvre les
anciens fichiers Écrinator, enregistre les cours en ODT et exporte en PDF et DOCX.
Il propose des bandeaux par matière, des encadrés, des outils de mathématiques
et des aides à la lecture et à l’écriture.

## Téléchargements Windows

- [Installateur Windows x64](https://github.com/jossmair/Gandalfabet/releases/download/v0.39.1/Gandalfabet-0.39.1-Setup.exe)
- [ZIP portable x64](https://github.com/jossmair/Gandalfabet/releases/download/v0.39.1/Gandalfabet-0.39.1-portable-windows-x64.zip)
- [Empreintes SHA-256](https://github.com/jossmair/Gandalfabet/releases/download/v0.39.1/SHA256SUMS-0.39.1.txt)
- [Fiche et captures](https://jossmair.github.io/salle-des-boss/logiciels/gandalfabet/)

Pour la version portable, extrayez le ZIP complet et lancez `Gandalfabet.exe`.
Les réglages et brouillons restent dans le sous-dossier `data`. Avec l’installateur,
ils sont conservés dans `%LOCALAPPDATA%\Gandalfabet`. Voir [LIRE-MOI.txt](LIRE-MOI.txt).

## Compiler et empaqueter

Installez Rust MSVC 1.95 ou supérieur, les outils C++ avec le SDK Windows et
Python 3.11 ou supérieur. Les bibliothèques nécessaires au moteur Syllabes sont
incluses dans ses sources.

```powershell
$syllablesTarget = Join-Path (Get-Location).Path '.package/syllabes-target'
Push-Location tools/Syllabes-source/syllables
try {
    cargo build --release --locked --offline --target-dir $syllablesTarget
    if ($LASTEXITCODE) { throw 'Compilation de Syllabes en échec.' }
} finally {
    Pop-Location
}
New-Item -ItemType Directory -Force runtime/tools | Out-Null
Copy-Item (Join-Path $syllablesTarget 'release/ergonatus-syllabes.exe') runtime/tools/Syllabes.exe
$env:GANDALFABET_SYLLABLES = (Resolve-Path runtime/tools/Syllabes.exe).Path
./scripts/build.ps1
```

L’exécutable compilé se trouve dans `runtime/Gandalfabet.exe`. Pour recréer
l’installateur et le ZIP, installez aussi Inno Setup 6 et indiquez un dossier
contenant `BanqueCollege` et `INSEI-non-commercial`. Les deux banques sont
disponibles dans la version portable publiée.

```powershell
python scripts/package_release.py --collections C:/chemin/vers/les-banques --compiler 'C:/chemin/vers/ISCC.exe'
```

Les crédits et licences des images embarquées sont dans le [catalogue](assets/library/catalog.json)
et sa [notice d’attribution](assets/library/ATTRIBUTION.md). Les contenus INSEI sont
réservés à un usage non commercial. Voir les [licences](licenses) du logiciel et les
[conditions de Syllabes](tools/Syllabes-source/LIRE-MOI.txt).
