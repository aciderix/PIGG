"""Compile the same terraforge-core for a dedicated browser worker. No edits to rust/."""
from pathlib import Path
import json
import re
import shutil
import subprocess

base = Path(__file__).resolve().parent
src = base / 'rust'
stage = base / 'build/wasm'
out = base / 'dist/web'
out.mkdir(parents=True, exist_ok=True)
stage.mkdir(parents=True, exist_ok=True)
for path in ('terraforge-libm','terraforge-rt','terraforge-core'):
    shutil.copytree(src/path,stage/path,dirs_exist_ok=True)
shutil.copy2(src/'Cargo.lock',stage/'Cargo.lock')
(stage/'Cargo.toml').write_text((src/'Cargo.toml').read_text().replace('"terraforge-godot"', '"browser"'))
browser = stage/'browser'
browser.mkdir(exist_ok=True)
(browser/'Cargo.toml').write_text('''[package]
name = "browser"
version = "0.1.0"
edition = "2021"
[lib]
crate-type = ["cdylib", "rlib"]
path = "lib.rs"
[dependencies]
terraforge-core = {path="../terraforge-core"}
terraforge-rt = {path="../terraforge-rt"}
''')
shutil.copyfile(base/'web/engine.rs',browser/'lib.rs')
# The worker owns a world. No shared-memory thread pool, wall clock or filesystem.
def replace(file, old, new):
    p = stage/file
    s = p.read_text()
    if s.count(old) != 1:
        raise RuntimeError(f"Check port against upstream in {file}: {old[:60]}")
    p.write_text(s.replace(old,new))
# Native uses its platform C library. WASM has no system libm.
with (stage/'terraforge-libm/Cargo.toml').open('a') as f:
    f.write('\n[target.\'cfg(target_arch="wasm32")\'.dependencies]\nlibm = "=0.2.16"\n')
replace('terraforge-libm/src/lib.rs','mod c {','#[cfg(target_arch="wasm32")] mod c { include!("maths.rs"); }\n#[cfg(not(target_arch="wasm32"))] mod c {')
shutil.copyfile(base/"web/maths.rs",stage/"terraforge-libm/src/maths.rs")
par = "terraforge-rt/src/par.rs"
replace(par,'std::thread::available_parallelism().map_or(4, |n| n.get() as i32)', '1')
replace(par,'    let p = pool();','    if max <= 1 { part(); return; }\n    let p = pool();')
replace(par,'    origin().elapsed().as_nanos() as i64','''    #[cfg(target_arch="wasm32")]
    { extern "C" { fn clock_ms() -> f64; } unsafe { (clock_ms() * 1_000_000.) as i64 } }
    #[cfg(not(target_arch="wasm32"))]
    { origin().elapsed().as_nanos() as i64 }''')
mem = 'terraforge-rt/src/mem.rs'
replace(mem,'(std::time::Instant, Buried)', '(i64, Buried)')
replace(mem,'let now = std::time::Instant::now();','let now = crate::par::GetTimestamp();')
replace(mem,'now.duration_since(f.0).as_secs() >= 10','now - f.0 >= 10_000_000_000')
hand = 'terraforge-core/src/hand.rs'
replace(hand,'let _ = std::thread::Builder::new().name("terraforge-relief".into()).stack_size(8 << 20).spawn(move || {','{')
replace(hand,'let _ = made.set(r.unwrap_or(Ref::NULL));\n    });','let _ = made.set(r.unwrap_or(Ref::NULL));\n    }')
# Reuse the native hydrology cache format between browser workers. Replace
# only the file transport in the staging copy, keeping the original fields.
cache = stage/'terraforge-core/src/gen/hydro_cache.rs'
source = cache.read_text()
reader = source[source.index('if r.ReadInt32() != 1213809731'):source.index('terraforge_rt::io::file::Touch(p);')]
writer = source[source.index('w.Write(1213809731i32);'):source.rindex('w.Write(1213809731i32);')+len('w.Write(1213809731i32);')]
invalid = '{ __ret1 = zero::<Ref<IslandHydrology>>(); return 1i32; };'
assert reader.count(invalid)==3 and writer.count('1213809731')==2
cache.write_text(source + """
impl HydroCache {
    pub unsafe fn from_memory(isl: &Ref<TerrainSampler_CellIsland>, bytes: &Arr<u8>) -> Ref<IslandHydrology> {
        let r = BinaryReaderV::new(&StreamV::mem_of(bytes));
""" + reader.replace(invalid, 'return Ref::NULL;') + """
        hy
    }
    pub unsafe fn to_memory(hy: &Ref<IslandHydrology>) -> Arr<u8> {
        let stream = StreamV::mem();
        let w = BinaryWriterV::new(&stream);
""" + writer + """
        w.Flush();
        stream.ToArray()
    }
}
""")
# Derive both the form and the compiled assignments from the resource, including
# Archipelago's overrides. No second list of hardcoded generation settings.
cs = base/'godot/addons/terraforge/game/scripts/Logic/WorldParams.cs'
scene = (base/'godot/addons/terraforge/TerraWorld3D.tscn').read_text()
preset = dict(re.findall(r'^(\w+) = ([\d.]+)$',scene,re.M))
params = []
assign = []
for line in cs.read_text().splitlines():
    g = re.search(r'ExportGroup\("(.+)"',line)
    if g: group = g[1]
    field = re.search(r'\[Export(?:\(.*?\))?\] public (int|float|bool) (\w+) = (.*?);',line)
    if not field: continue
    ty, name, default = field.groups()
    raw = preset.get(name, default.removesuffix('f'))
    params.append(dict(group=group, name=name, type=ty, value=json.loads(raw)))
    cast = {'int':'as i32','float':'','bool':'!= 0.'}[ty]
    assign.append(f'*p.{name}.p() = values[{len(params)-1}] {cast};')
assert len(params) >= 100
(out/'schema.json').write_text(json.dumps(params, indent=1))
(browser/'params.rs').write_text('{\n'+'\n'.join(assign)+'\n}')
(browser/'defaults.rs').write_text(str([float(p['value']) for p in params]))
for f in (base/'godot/addons/terraforge/game/data/relief').glob('*.bin'):
    shutil.copy2(f,browser/f.name)
subprocess.run(['cargo','build','--release','-p','browser','--target','wasm32-unknown-unknown'],cwd=stage,check=True)
shutil.copyfile(stage/'target/wasm32-unknown-unknown/release/browser.wasm', out/'terraforge.wasm')
