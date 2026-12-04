"""Verify complete portable/installer in isolated workspace folders only."""
from pathlib import Path,PurePosixPath
from datetime import datetime
import hashlib,json,os,shutil,sqlite3,subprocess,sys,time,tomllib,zipfile
import pefile
ROOT=Path(__file__).resolve().parents[1]
version=sys.argv[1] if len(sys.argv)>1 else tomllib.loads((ROOT/'Cargo.toml').read_text(encoding='utf-8'))['package']['version']
dist=Path(os.environ.get('GANDALFABET_DIST', ROOT/'dist')).resolve()
qa_root=Path(os.environ.get('GANDALFABET_TEST_ROOT', ROOT/'test-output')).resolve()
qa_root.mkdir(parents=True,exist_ok=True)
work=qa_root/('distribution-'+version+'-'+datetime.now().strftime('%H%M%S'))
work.mkdir(parents=True,exist_ok=False);(work/'tmp').mkdir()
env=os.environ.copy()
for name in ['GANDALFABET_DATA_DIR','GANDALFABET_LIBRARY_ROOT','GANDALFABET_SYLLABLES','GANDALFABET_QA_DIALOG','GANDALFABET_QA_SCREENSHOT','PYTHONHOME','PYTHONPATH']:env.pop(name,None)
env['TEMP']=env['TMP']=str(work/'tmp');env['LOCALAPPDATA']=str(work/'appdata');env['PATH']=os.environ['SystemRoot']+'\\System32;'+os.environ['SystemRoot']
startup=subprocess.STARTUPINFO();startup.dwFlags|=subprocess.STARTF_USESHOWWINDOW;startup.wShowWindow=0

def run(args,extra=None,timeout=300):
    child=env.copy();child.update(extra or {})
    subprocess.run([str(a) for a in args],cwd=ROOT,env=child,startupinfo=startup,creationflags=subprocess.CREATE_NO_WINDOW,check=True,timeout=timeout)
def sha(p):
    h=hashlib.sha256()
    with Path(p).open('rb') as f:
        for part in iter(lambda:f.read(1024*1024),b''):h.update(part)
    return h.hexdigest()

def check_manifest(folder,manifest,installed=False):
    for name,digest in manifest['files'].items():
        if installed and name=='portable.flag':continue
        p=(folder/name).resolve();assert p.is_relative_to(folder.resolve()),name
        assert p.is_file() and sha(p)==digest,name

archive=dist/f'Gandalfabet-{version}-portable-windows-x64.zip'
portable=work/'portable/Gandalfabet'
with zipfile.ZipFile(archive) as z:
    manifest=json.loads(z.read('Gandalfabet/package-manifest.json'))
    assert manifest['version']==version and not manifest['user_data_included']
    assert set(z.namelist())=={'Gandalfabet/'+p for p in manifest['files']}|{'Gandalfabet/package-manifest.json'}
    for entry in z.infolist():
        p=PurePosixPath(entry.filename);assert not p.is_absolute() and '..' not in p.parts and ':' not in entry.filename
        destination=(work/'portable'/entry.filename).resolve();assert destination.is_relative_to((work/'portable').resolve())
        destination.parent.mkdir(parents=True,exist_ok=True)
        with z.open(entry) as src,destination.open('wb') as dst:shutil.copyfileobj(src,dst)
check_manifest(portable,manifest)
assert not (portable/'data').exists()
imports={}
for name in ['Gandalfabet.exe','tools/Syllabes.exe']:
    pe=pefile.PE(str(portable/name));assert pe.FILE_HEADER.Machine==0x8664
    names=sorted({e.dll.decode() for group in ['DIRECTORY_ENTRY_IMPORT','DIRECTORY_ENTRY_DELAY_IMPORT'] for e in getattr(pe,group,[])})
    assert not any('python' in n.lower() or 'vcruntime140' in n.lower() or 'msvcp140' in n.lower() for n in names)
    imports[name]=names;pe.close()
run([portable/'Gandalfabet.exe','--verify-dys',work/'portable-local-data-proof'])
assert (portable/'data/diagnostic.log').is_file(),'Portable data must stay next to the executable'
run([sys.executable,ROOT/'scripts/check_base_folder.py',portable,work/'portable-check'])
shutil.rmtree(portable)
print('Portable complet : fichiers, données locales, DYS, deux banques et exports vérifiés.',flush=True)
installed=work/'installed'
assert installed.resolve().is_relative_to(qa_root)
run([dist/f'Gandalfabet-{version}-Setup.exe','/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/SP-',f'/DIR={installed}','/TESTINSTALL=1',f'/LOG={work/"installer.log"}'])
for _ in range(120):
    text=(work/'installer.log').read_text(encoding='utf-8-sig',errors='replace') if (work/'installer.log').exists() else ''
    if 'Log closed.' in text:break
    time.sleep(.25)
assert 'Installation process succeeded.' in text and 'Log closed.' in text,text[-3000:]
assert not (installed/'portable.flag').exists();check_manifest(installed,manifest,True)
run([installed/'Gandalfabet.exe','--verify-dys',work/'installed-data-proof'],{'LOCALAPPDATA':str(work/'appdata')})
assert (work/'appdata/Gandalfabet/diagnostic.log').is_file()
run([sys.executable,ROOT/'scripts/check_base_folder.py',installed,work/'installed-check'])
# Simulate a pupil's documents, notes and favourite, then check uninstall protection.
course=installed/'Mon cours.odt';shutil.copy2(work/'portable-local-data-proof/lecture.odt',course);course_hash=sha(course)
(installed/'data').mkdir(exist_ok=True);notes=installed/'data/mes-notes.txt';notes.write_text('Travail à conserver',encoding='utf-8')
db=installed/'BanqueCollege/data/catalogue.sqlite';con=sqlite3.connect(db);favorite=con.execute('SELECT id FROM images LIMIT 1').fetchone()[0];con.execute('INSERT OR IGNORE INTO favorites(id) VALUES (?)',(favorite,));con.commit();con.close();db_hash=sha(db)
uninstaller=installed/'unins000.exe';assert uninstaller.is_file()
assert installed.resolve().is_relative_to(work.resolve()),'Unsafe uninstall target'
run([uninstaller,'/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART',f'/LOG={work/"uninstaller.log"}'])
for _ in range(120):
    if not (installed/'Gandalfabet.exe').exists():break
    time.sleep(.25)
assert not (installed/'Gandalfabet.exe').exists()
assert course.is_file() and sha(course)==course_hash
assert notes.read_text(encoding='utf-8')=='Travail à conserver'
assert db.is_file() and sha(db)==db_hash
result={'version':version,'work':str(work),'portable_complete':True,'portable_local_data':True,'archive_manifest_verified':True,'installer_smoke_mode':True,'installed_payload_identical':True,'both_collections_in_both_packages':True,'dys_and_exports_in_both_packages':True,'uninstall_preserves_documents_notes_and_favorites':True,'pe_imports':imports,'executable_sha256':sha(ROOT/'runtime/Gandalfabet.exe'),'clean_windows_tested':False,'real_user_registry_install_tested':False}
(ROOT/'test-output'/f'distribution-verification-{version}.json').write_text(json.dumps(result,ensure_ascii=False,indent=2),encoding='utf-8')
print(json.dumps(result,ensure_ascii=False,indent=2),flush=True)
