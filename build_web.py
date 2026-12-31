"""Export the real v162 materials and shaders with the Godot Web runtime."""
import os
import re
from pathlib import Path
import shutil
import subprocess
import struct
import sys
from tools.linear_light import linear_light

base = Path(__file__).resolve().parent
project = base/'godot'
web = base/'build/web'
out = base/'dist/web'
web.mkdir(parents=True,exist_ok=True)
out.mkdir(parents=True,exist_ok=True)
def run(command, cwd, log):
    with (base/'build'/log).open('w') as f:
        subprocess.run(command, cwd=cwd,check=True,stdout=f,stderr=subprocess.STDOUT)

if '--bake' in sys.argv or not (base/'build/baked/terrain.res').exists():
    helper = project/'BakeResources.cs'
    shutil.copyfile(base/"web/BakeResources.cs",helper)
    try:
        run(["dotnet","build","-p:NuGetAudit=false","-v","q"],project,"bake-build.log")
        run([os.getenv('GD','godot'),'--headless','--script',base/'web/bake.gd'],project,'bake.log')
        shutil.copytree(project/'v162',base/'build/baked',dirs_exist_ok=True)
        shutil.rmtree(project/'v162')
    finally:
        helper.unlink(missing_ok=True)
        helper.with_suffix('.cs.uid').unlink(missing_ok=True)
shutil.copytree(base/'build/baked',web/'v162',dirs_exist_ok=True)
for path in ('shaders','textures','vegetation','assets'):
    root = Path('addons/terraforge/game')/path
    shutil.copytree(project/root,web/root,dirs_exist_ok=True)
# WebGL 2 caps per-instance uniforms below the game's live tile count.
# Keep the exact equations and use a material per set of identical values.
for path in (web/'addons/terraforge/game/shaders').glob('*.gdshader*'):
    if path.suffix not in ('.gdshader','.gdshaderinc'): continue
    text = path.read_text()
    changed = text.replace("instance uniform vec2 morph_range","uniform vec2 morph_range").replace("instance uniform vec2 bake_info","uniform vec2 bake_info").replace("instance uniform vec4 lod_fade","uniform vec4 lod_fade")
    # The WebGL compatibility renderer supplies W=1 for the empty CUSTOM1
    # channel. In v162 that component paints bare town ground everywhere.
    # This project has no settlements. Restore the all-zero PlaceGround mask.
    if path.name == "terrain_common.gdshaderinc":
        if changed.count("v_place = CUSTOM1;") != 1:
            raise RuntimeError("Review the v162 settlement mask before exporting")
        changed = changed.replace("v_place = CUSTOM1;", "v_place = vec4(0.0);")
    if path.name in ("terrain_common.gdshaderinc", "terrain_body.gdshaderinc"):
        changed = re.sub(r'\b(\w+_color)\.rgb', r'td_linear(\1.rgb)', changed)
        changed = changed.replace('textureGrad(ground_albedo,', 'td_sample(')
        if path.name == "terrain_common.gdshaderinc":
            changed = changed.replace("uniform vec3 canopy_sun = vec3(0.0, 1.0, 0.0);", "global uniform vec3 canopy_sun;")
            helpers = (base/'web/terrain_color.gdshaderinc').read_text()
            changed = changed.replace('uniform sampler2DArray ground_normal', helpers+'\nuniform sampler2DArray ground_normal')
        else:
            changed = changed.replace('ALBEDO = col;', 'ALBEDO = td_srgb(col);')
    if path.name in ("water.gdshader", "sky.gdshader"):
        helpers = (base/'web/terrain_color.gdshaderinc').read_text()
        helpers = re.sub(r'vec4 td_sample.*?\n}', '', helpers, flags=re.S)
        entry = 'void sky()' if path.name == "sky.gdshader" else 'void fragment()'
        changed = changed.replace(entry, helpers+'\n'+entry)
        changed = re.sub(r'\b(\w+_color|sky_horizon|sky_zenith|cloud_light|cloud_shade)\.rgb',r'td_linear(\1.rgb)',changed)
        changed = re.sub(r'\b(ALBEDO|EMISSION|COLOR) = ([^;]+);',r'\1 = td_srgb(\2);',changed)
    if path.name in ("town_kit.gdshader", "pack_flora.gdshader"):
        changed = re.sub(r'^instance uniform ', 'uniform ', changed, flags=re.M)
        changed = re.sub(r' ?: instance_index\(\d+\)|, instance_index\(\d+\)', '', changed)
    if changed != text: path.write_text(changed)
settings = (project/'project.godot').read_text().split('[editor_plugins]')[0]
settings = settings.replace('"C#", "Mobile"', '"GL Compatibility"')
settings = settings.replace('res://addons/terraforge/TerraWorld3D.tscn','res://world.tscn')
settings = settings.replace('="mobile"','="gl_compatibility"')
settings = settings.replace('[shader_globals]', '[shader_globals]\ncanopy_sun={"type":"vec3","value":Vector3(0,1,0)}')
(web/'project.godot').write_text(settings)
for name in ('day.gd','world.gd','world.tscn','export_presets.cfg'):
    shutil.copy2(base/'web'/name,web/name)
with (out/'megapack.bin').open('wb') as bundle:
    for source in sorted((project/'addons/terraforge/game/assets/megapack').glob('*.bin')):
        name = ('res://assets/megapack/'+source.name).encode()
        raw = source.read_bytes()
        bundle.write(struct.pack('<II',len(name),len(raw))+name+raw)
for name in ('species.bin','options.bin','plants.json','kit.bin'):
    shutil.copyfile(web/'v162'/name,out/name)
# Let the exporter include the dependencies of the saved materials and
# vegetation meshes, without exporting unused building or UI packs.
preset = web/'export_presets.cfg'
roots = ['res://world.tscn','res://day.gd','res://addons/terraforge/game/shaders/sun_disc.gdshader'] + sorted('res://v162/'+p.name for p in (web/'v162').iterdir() if p.suffix in ('.res','.scn'))
roots += sorted('res://'+p.relative_to(web).as_posix() for p in (web/'addons/terraforge/game/shaders').glob('*.gdshaderinc'))
preset.write_text(preset.read_text().replace('export_filter="all_resources"',
    'export_filter="resources"\nexport_files=PackedStringArray('+','.join('"'+p+'"' for p in roots)+')'))
if '--skip-import' not in sys.argv:
    run([sys.executable,base/'tools/import.py','godot',web],web,'web-import.log')
run(['godot','--headless','--export-release','Web',out/'world.html'],web,'export.log')
linear_light(out/'world.wasm')
for name in ('index.html','client.js','navigation.js','language.js','worker.js','style.css'):
    if (base/'web'/name).exists():
        shutil.copy2(base/'web'/name,out/name)
