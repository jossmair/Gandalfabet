from pathlib import Path
import sys,zipfile,xml.etree.ElementTree as ET
import pefile
from PIL import Image
from io import BytesIO
p=Path(sys.argv[1])
with zipfile.ZipFile(p) as z:
    names=set(z.namelist())
    for name in ['AppxManifest.xml','Gandalfabet.exe','tools/Syllabes.exe','tools/Syllabes-source/LICENSE-GPL-3.0.txt','LICENCES.txt','LICENSE-APACHE','LICENSE-MIT','AppxBlockMap.xml','[Content_Types].xml']:
        assert name in names,name
    assert not any(n.lower().startswith(('data/','banquecollege/','insei-non-commercial/','test-output/')) for n in names)
    assert 'portable.flag' not in names
    # Appx paths are zip members; no arbitrary folders or private files.
    assert not any(n.lower().endswith(('.pfx','.pem','.key','.sqlite','.odt','.ecr','.docx')) or n.lower().endswith(('preferences.json','mes-mots.json','diagnostic.log')) for n in names)
    n={'a':'http://schemas.microsoft.com/appx/manifest/foundation/windows10'}
    root=ET.fromstring(z.read('AppxManifest.xml'))
    ident=root.find('a:Identity',n)
    assert ident.attrib=={'Name':'JossTice.Gandalfabet','Publisher':'CN=2728E0D5-AEAA-431C-B6C2-77D70B4C34FB','Version':'0.39.2.0','ProcessorArchitecture':'x64'}
    assert root.find('a:Applications/a:Application',n).get('Executable')=='Gandalfabet.exe'
    for name,size in [('Square44x44Logo',44),('Square150x150Logo',150),('StoreLogo',50)]:
        img=Image.open(BytesIO(z.read('Assets/'+name+'.png'))).convert('RGBA')
        assert img.size==(size,size) and img.getextrema()[3]==(0,255)
    for name in ['Gandalfabet.exe','tools/Syllabes.exe']:
        pe=pefile.PE(data=z.read(name))
        assert pe.FILE_HEADER.Machine==0x8664
        deps=[e.dll.decode().lower() for grp in ('DIRECTORY_ENTRY_IMPORT','DIRECTORY_ENTRY_DELAY_IMPORT') for e in getattr(pe,grp,[])]
        assert not any('python' in d or 'vcruntime140' in d or 'msvcp140' in d for d in deps),deps
        pe.close()
    assert z.testzip() is None
print('Store MSIX archive, manifest, executable architecture, transparent logos, notices and no user data validated.')
