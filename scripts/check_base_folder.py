"""Acceptance checks against the actual directory layout, not source assets."""
from pathlib import Path
import argparse, json, os, subprocess

root = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser()
parser.add_argument('folder', type=Path)
parser.add_argument('output', type=Path)
parser.add_argument('--screenshots', action='store_true')
args = parser.parse_args()
folder, out = args.folder.resolve(), args.output.resolve()
out.mkdir(parents=True, exist_ok=True)
env = os.environ.copy()
for key in ['GANDALFABET_LIBRARY_ROOT', 'GANDALFABET_QA_DIALOG', 'GANDALFABET_QA_SCREENSHOT', 'PYTHONHOME', 'PYTHONPATH']:
    env.pop(key, None)
env['GANDALFABET_DATA_DIR'] = str(out / 'isolated-user-data')
env['PATH'] = os.environ['SystemRoot'] + '\\System32;' + os.environ['SystemRoot']
exe = folder / 'Gandalfabet.exe'
subprocess.run([str(exe), '--verify', str(out / 'acceptance')], env=env, timeout=240, check=True)
env.pop('GANDALFABET_SYLLABLES',None)
subprocess.run([str(exe),'--verify-dys',str(out/'dys-acceptance')],env=env,timeout=120,check=True)
dys=json.loads((out/'dys-acceptance/verification.json').read_text(encoding='utf-8'))
assert dys['text_and_banner_preserved'] and dys['native_odt_reopened'] and dys['removal_restores_original'],dys
report = json.loads((out / 'acceptance/verification.json').read_text(encoding='utf-8'))
assert report['library_images'] == 2142, report
assert {c['collection'] for c in report['local_collections']} == {'Banque Collège', 'INSEI'}, report
assert all(c['credit_retained'] for c in report['local_collections'])
subprocess.run([str(folder / 'BanqueCollege/BanqueCollege.exe'), '--self-test', '--report', str(out / 'bank.json')], env=env, timeout=300, check=True)
bank = json.loads((out / 'bank.json').read_text(encoding='utf-8'))
assert bank['images_with_files'] == 1538 and bank['files_present_and_hashes_valid'], bank
if args.screenshots:
    for tool in ['library', 'proportion']:
        env['GANDALFABET_QA_SCREENSHOT'] = str(out / (tool + '.png'))
        env['GANDALFABET_QA_DIALOG'] = tool
        subprocess.run([str(exe), str(out / 'acceptance/Cours de mathématiques.ecr')], env=env, timeout=120, check=True)
        assert (out / (tool + '.png')).is_file()
print(json.dumps({'folder': str(folder), 'ecrinator_images': report['library_images'],
                  'two_collections_default': True, 'bank_images': bank['images_with_files'],
                  'native_roundtrip': report['native_roundtrip'], 'credits': report['local_collections']},
                 ensure_ascii=False, indent=2), flush=True)
