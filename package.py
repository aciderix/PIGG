"""Package each target separately. Never include generated editor files, caches or saves."""
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED

base = Path(__file__).resolve().parent
project = base/'godot'
out = base/'dist'
out.mkdir(exist_ok=True)
# Make links and screenshots usable outside the repository.
readme = (base/'README.md').read_text()
repo = 'https://github.com/aciderix/TerraForge'
readme = readme.replace('](docs/', '](https://raw.githubusercontent.com/aciderix/TerraForge/main/docs/')
for filename in ('tests/fixtures', 'tools/linear_light.py', '.github/workflows/pages.yml'):
    readme = readme.replace(']('+filename+')', ']('+repo+'/blob/main/'+filename+')')
addon = sorted(p for p in (project/'addons/terraforge').rglob('*') if p.is_file())
assert (project/'addons/terraforge/game/native/linux/libterraforge.so') in addon
for name, files in [('TerraForge-addon',addon), ('TerraForge-Godot',addon+[project/'TerraForge.csproj',project/'project.godot'])]:
    with ZipFile(out/(name+'.zip'),'w',ZIP_DEFLATED,compresslevel=5) as zipfile:
        for path in files:
            zipfile.write(path,path.relative_to(project))
        zipfile.write(base/'THIRD-PARTY.txt','THIRD-PARTY.txt')
        zipfile.writestr('README-TerraForge.md',readme)
web = out/'web'
files = ['kit.bin','megapack.bin','index.html','style.css','client.js','navigation.js','worker.js','schema.json','plants.json','terraforge.wasm','species.bin','options.bin',
         'world.wasm','world.pck','world.js','world.audio.position.worklet.js','world.audio.worklet.js']
with ZipFile(out/'TerraForge-Web.zip','w',ZIP_DEFLATED,compresslevel=5) as zipfile:
    zipfile.write(base/"THIRD-PARTY.txt","THIRD-PARTY.txt")
    for name in files:
        zipfile.write(web/name,name)
    zipfile.writestr('README-TerraForge.md',readme)
