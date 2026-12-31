"""Package each target separately. Never include generated editor files, caches or saves."""
from pathlib import Path
import os
from zipfile import ZipFile, ZIP_DEFLATED

base = Path(__file__).resolve().parent
project = base/'godot'
out = base/'dist'
out.mkdir(exist_ok=True)
# Retain the two language links and pin online references to this release.
repo = 'https://github.com/aciderix/TerraForge'
ref = os.getenv('GITHUB_REF_NAME', 'main')

def add_manuals(bundle):
    for suffix in ('', '.en'):
        readme = (base/f'README{suffix}.md').read_text()
        readme = readme.replace('](docs/', f'](https://raw.githubusercontent.com/aciderix/TerraForge/{ref}/docs/')
        for link in ('README.md','README.en.md'):
            readme = readme.replace(f']({link})', f']({link.replace("README","README-PIGG")})')
        for filename in ('tests/fixtures', 'tools/linear_light.py', '.github/workflows/pages.yml'):
            mode = 'tree' if filename == 'tests/fixtures' else 'blob'
            readme = readme.replace(f']({filename})', f']({repo}/{mode}/{ref}/{filename})')
        bundle.writestr(f'README-PIGG{suffix}.md',readme)

addon = sorted(p for p in (project/'addons/terraforge').rglob('*') if p.is_file())
assert (project/'addons/terraforge/game/native/linux/libterraforge.so') in addon
for name, files in [('PIGG-addon',addon), ('PIGG-Godot',addon+[project/'TerraForge.csproj',project/'project.godot'])]:
    with ZipFile(out/(name+'.zip'),'w',ZIP_DEFLATED,compresslevel=5) as zipfile:
        for path in files:
            zipfile.write(path,path.relative_to(project))
        zipfile.write(base/'THIRD-PARTY.txt','THIRD-PARTY.txt')
        add_manuals(zipfile)
web = out/'web'
files = ['kit.bin','megapack.bin','index.html','style.css','client.js','navigation.js','language.js','worker.js','schema.json','plants.json','terraforge.wasm','species.bin','options.bin',
         'world.wasm','world.pck','world.js','world.audio.position.worklet.js','world.audio.worklet.js']
with ZipFile(out/'PIGG-Web.zip','w',ZIP_DEFLATED,compresslevel=5) as zipfile:
    zipfile.write(base/"THIRD-PARTY.txt","THIRD-PARTY.txt")
    for name in files:
        zipfile.write(web/name,name)
    add_manuals(zipfile)
