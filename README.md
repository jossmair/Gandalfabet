# Gandalfabet — La magie des mots

![Gandalfabet](assets/gandalfabet-logo.webp)

Traitement de texte scolaire autonome pour Windows 10 et 11 x64. Il ouvre les
anciens fichiers Écrinator, enregistre les cours en ODT et exporte en PDF et DOCX.
Il propose des bandeaux par matière, des encadrés, des outils de mathématiques
et des aides à la lecture et à l’écriture.

## Téléchargements Windows

- [Installateur Windows x64](https://github.com/jossmair/Gandalfabet/releases/download/v0.39.5/Gandalfabet-0.39.5-Setup.exe)
- [ZIP portable x64](https://github.com/jossmair/Gandalfabet/releases/download/v0.39.5/Gandalfabet-0.39.5-portable-windows-x64.zip)
- [Empreintes SHA-256](https://github.com/jossmair/Gandalfabet/releases/download/v0.39.5/SHA256SUMS-0.39.5.txt)
- [Fiche et captures](https://jossmair.github.io/salle-des-boss/logiciels/gandalfabet/)

Pour la version portable, extrayez le ZIP complet et lancez `Gandalfabet.exe`.
Les réglages et brouillons restent dans le sous-dossier `data`. Avec l’installateur,
ils sont conservés dans `%LOCALAPPDATA%\Gandalfabet`. Voir [LIRE-MOI.txt](LIRE-MOI.txt).

## Mises à jour à partir de la version 0.39.5

Ouvrez **… → Mises à jour**. La vérification au démarrage est facultative.
Le téléchargement et le lancement demandent deux confirmations distinctes.
Le logiciel utilise le client HTTPS de Windows et contrôle la taille et
l’empreinte SHA-256 communiquées par GitHub. Ces contrôles ne constituent
pas une signature indépendante de l’éditeur.

Pour publier une version compatible, utilisez une publication stable GitHub
marquée comme dernière version avec une étiquette `vX.Y.Z`. Joignez
`Gandalfabet-X.Y.Z-Setup.exe` et `Gandalfabet-X.Y.Z-portable-windows-x64.zip`
produits par `scripts/package_release.py`. Le dossier racine du ZIP est
`Gandalfabet/`. Chaque fichier doit avoir une empreinte SHA-256 dans les
métadonnées GitHub. Le programme ignore les versions égales ou antérieures.
Pour vérifier les métadonnées des deux éditions sans les installer, lancez
`cargo test --locked --bin gandalfabet live_check_both_windows_editions -- --ignored`.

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
