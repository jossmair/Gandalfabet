"""Build the portable ZIP and Inno Setup installer from clean distribution files."""
from pathlib import Path
import argparse
import hashlib
import json
import os
import sqlite3
import subprocess
import sys
import tempfile
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
APP = "Gandalfabet"
EXE = f"{APP}.exe"
COLLECTIONS = ("BanqueCollege", "INSEI-non-commercial")
CATALOGUE = "BanqueCollege/data/catalogue.sqlite"
LICENSE_SUMMARY = """GANDALFABET — LA MAGIE DES MOTS

Cette distribution inclut Gandalfabet, le moteur DYS local et deux banques d’images.
Les ressources INSEI sont réservées à un usage non commercial. Consultez
LICENCES.txt et les notices de chaque collection pour les crédits et conditions.
Le programme Syllabes est sous GPL version 3 ou ultérieure. Ses sources complètes
pour la reconstruction hors ligne sont fournies dans tools/Syllabes-source.
"""


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def collection_files(directory):
    for name in COLLECTIONS:
        collection = directory / name
        for path in collection.rglob("*"):
            if path.is_file() and not path.name.lower().endswith((".log", "-wal", "-shm", ".tmp", ".part")):
                yield path.relative_to(directory).as_posix(), path


def check_clean_catalogue(path):
    assert not Path(str(path) + "-wal").exists(), "Fermez le visualiseur et préparez un catalogue propre."
    with sqlite3.connect(path.resolve().as_uri() + "?mode=ro&immutable=1", uri=True) as db:
        for table in ("favorites", "rejected"):
            assert db.execute(f"SELECT count(*) FROM {table}").fetchone()[0] == 0, table


def run(collections, compiler, dist):
    version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    subprocess.run([sys.executable, ROOT / "scripts/generate_licenses.py", "--check"], cwd=ROOT, check=True)
    dist.mkdir(parents=True, exist_ok=True)
    work_root = ROOT / ".package"
    work_root.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=f"{version}-", dir=work_root) as tmp:
        work = Path(tmp)
        payload = {
            EXE: ROOT / "runtime" / EXE,
            "LICENCES.txt": ROOT / "licenses/LICENCES.txt",
            "LIRE-MOI.txt": ROOT / "LIRE-MOI.txt",
        }
        payload.update(collection_files(collections))
        payload["tools/Syllabes.exe"] = ROOT / "runtime/tools/Syllabes.exe"
        syllables_source = ROOT / "tools/Syllabes-source"
        for path in syllables_source.rglob("*"):
            if path.is_file() and "target" not in path.relative_to(syllables_source).parts:
                name = path.relative_to(syllables_source).as_posix()
                payload[f"tools/Syllabes-source/{name}"] = path
        required = {
            CATALOGUE, "BanqueCollege/data/ecrinator-catalogue.json",
            "INSEI-non-commercial/ecrinator-catalogue.json", "tools/Syllabes.exe",
            "tools/Syllabes-source/LICENSE-GPL-3.0.txt",
        }
        assert all(name in payload and payload[name].is_file() for name in required), "Il manque des fichiers de distribution."
        check_clean_catalogue(payload[CATALOGUE])
        assert all(not name.startswith("data/") for name in payload)
        for name, content in (
            ("INSTALLATION-LICENCES.txt", LICENSE_SUMMARY),
            ("portable.flag", "Gandalfabet portable. Les données sont conservées dans le dossier data.\n"),
        ):
            payload[name] = work / name
            payload[name].write_text(content, encoding="utf-8-sig")
        manifest = {
            "version": version,
            "files": {name: sha(path) for name, path in sorted(payload.items())},
            "user_data_included": False,
            "collections": COLLECTIONS,
        }
        payload["package-manifest.json"] = work / "package-manifest.json"
        payload["package-manifest.json"].write_text(json.dumps(manifest, ensure_ascii=False, indent=2), encoding="utf-8")

        archive = dist / f"{APP}-{version}-portable-windows-x64.zip"
        temporary = archive.with_suffix(".zip.part")
        with zipfile.ZipFile(temporary, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=3, allowZip64=True) as output:
            for name, path in sorted(payload.items()):
                output.write(path, f"{APP}/{name}")
        os.replace(temporary, archive)
        print(f"Portable créé : {archive}", flush=True)

        entries = []
        for name, path in sorted(payload.items()):
            if name == "portable.flag":
                continue
            parent = Path(name).parent
            destination = "{app}" if parent == Path(".") else "{app}\\" + str(parent)
            flags = "onlyifdoesntexist uninsneveruninstall" if name == CATALOGUE else "ignoreversion"
            entries.append(f'Source: "{path}"; DestDir: "{destination}"; Flags: {flags}')
        listing = work / "payload-files.iss"
        listing.write_text("\n".join(entries) + "\n", encoding="utf-8-sig")
        log_dir = ROOT / "test-output"
        log_dir.mkdir(exist_ok=True)
        with (log_dir / f"package-{version}.log").open("w", encoding="utf-8") as log:
            subprocess.run(
                [str(compiler), "/Qp", f"/O{dist}", f"/DAppVersion={version}", f"/DPayloadRoot={work}",
                 f"/DPayloadList={listing}", str(ROOT / "scripts/gandalfabet.iss")],
                cwd=ROOT, stdout=log, stderr=subprocess.STDOUT, check=True,
            )
        installer = dist / f"{APP}-{version}-Setup.exe"
        sums = "".join(f"{sha(path)} *{path.name}\n" for path in (archive, installer))
        (dist / f"SHA256SUMS-{version}.txt").write_text(sums, encoding="utf-8")
        print(f"Installateur créé : {installer}", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--collections", required=True, type=Path)
    parser.add_argument("--compiler", required=True, type=Path)
    parser.add_argument("--dist", type=Path, default=ROOT / "dist")
    args = parser.parse_args()
    run(args.collections.resolve(strict=True), args.compiler.resolve(strict=True), args.dist.resolve())
