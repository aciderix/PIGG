"""Check both manuals against the packaged filenames and run their shared GDScript example."""
import configparser
import os
from pathlib import Path
import re
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
plugin = configparser.ConfigParser()
plugin.read(root/'godot/addons/terraforge/plugin.cfg')
name = plugin['plugin']['name'].strip('"')
example = None
for filename in ('README.md', 'README.en.md'):
    src = (root/filename).read_text()
    for target in re.findall(r'\]\(([^)]+)\)',src):
        if not target.startswith(('https:', 'http:', '#')):
            assert (root/target).exists(), (filename,target)
    for kind in ('Godot','Web','addon'):
        assert f'{name}-{kind}.zip' in src
    snippet = src.split('```gdscript\n')[1].split('```')[0]
    if example is not None:
        assert snippet == example, 'Different examples in the two manuals'
    example = snippet

with tempfile.TemporaryDirectory() as work:
    # A wrapper supplies the parent scene described in the README.
    parent = Path(work)/'manual.gd'
    parent.write_text(example+'    print("PASS | manual scene")\n    get_tree().quit()\n')
    runner = Path(work)/'runner.gd'
    runner.write_text(f'''extends SceneTree
func _initialize():
    var scene := Node3D.new()
    scene.set_script(load("{parent.as_posix()}"))
    scene.add_child(load("res://addons/terraforge/TerraWorld3D.tscn").instantiate())
    root.add_child(scene)
''')
    result = subprocess.run([os.environ['GD'],'--headless','--path',root/'godot','--script',runner],
                            timeout=240, capture_output=True,text=True)
    if result.returncode or 'PASS | manual scene' not in result.stdout or 'SCRIPT ERROR' in result.stderr:
        raise RuntimeError(result.stdout[-700:]+result.stderr[-700:])
    assert '\n1024\n' in result.stdout, 'Expected a 32 × 32 sample grid'
    print('PASS | both manuals, local links, GDScript example, 1024 heights')
