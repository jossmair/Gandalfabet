"""Recover the already-published optional collections from the known 0.39.1 archive."""
from pathlib import Path,PurePosixPath
import sys,zipfile,json,hashlib,sqlite3
archive,out,checksum=map(Path,sys.argv[1:])
sha=lambda p: hashlib.file_digest(p.open('rb'),'sha256').hexdigest()
expected=next(line.split()[0].lower() for line in checksum.read_text(encoding="utf-8-sig").splitlines() if archive.name in line)
assert sha(archive)==expected
out.mkdir(parents=True,exist_ok=False)
with zipfile.ZipFile(archive) as z:
    manifest=json.loads(z.read('Gandalfabet/package-manifest.json'))
    assert manifest['version']=='0.39.1' and manifest['user_data_included'] is False
    for name,expected in manifest['files'].items():
        if not name.startswith(('BanqueCollege/','INSEI-non-commercial/')):
            continue
        rel=PurePosixPath(name)
        assert not rel.is_absolute() and '..' not in rel.parts and ':' not in name
        dst=(out/name).resolve()
        assert dst.is_relative_to(out.resolve())
        dst.parent.mkdir(parents=True,exist_ok=True)
        with z.open('Gandalfabet/'+name) as stream,dst.open('wb') as f:
            while chunk:=stream.read(1024*1024): f.write(chunk)
        assert sha(dst)==expected,name
    for name in ('BanqueCollege/data/catalogue.sqlite','BanqueCollege/data/ecrinator-catalogue.json','INSEI-non-commercial/ecrinator-catalogue.json'):
        assert (out/name).is_file()
    with sqlite3.connect((out/'BanqueCollege/data/catalogue.sqlite').resolve().as_uri()+'?mode=ro&immutable=1',uri=True) as db:
        for table in ('favorites','rejected'):
            assert db.execute('SELECT count(*) FROM '+table).fetchone()[0]==0,table
print('Published collections integrity and empty user tables verified.')
