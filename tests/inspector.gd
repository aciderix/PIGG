@tool
extends SceneTree

const ADDON = "res://addons/terraforge/"
const TEMP = "user://terraforge-test-profile.json"

func _initialize():
    run.call_deferred()

func run():
    var scene = load(ADDON+"TerraWorld3D.tscn").instantiate(PackedScene.GEN_EDIT_STATE_INSTANCE)
    var plugin = EditorPlugin.new()
    var inspector = load(ADDON+"inspector.gd").new()
    inspector.history = plugin.get_undo_redo()
    var result = check(scene,inspector)
    DirAccess.remove_absolute(ProjectSettings.globalize_path(TEMP))
    scene.free()
    plugin.free()
    if not result:
        print("PASS | inspector profiles, invalid import, lighting, undo")
    quit(result)

func check(scene,inspector) -> int:
    if not inspector._can_handle(scene): return 1
    var world = scene.get_node("WorldManager")
    var seed_pair = world.Seed
    if inspector._transfer(world,TEMP,false): return 2
    var data = JSON.parse_string(FileAccess.get_file_as_string(TEMP))
    if data.params.size() != 124: return 3
    data.scale = 1
    data.seed = [123,456]
    data.params.oceanRatio = 0.25
    write_profile(data)
    if inspector._transfer(world,TEMP,true): return 4
    if world.WorldScale != 1 or world.Seed != Vector2(123,456) or world.Params.oceanRatio != 0.25: return 5
    var history = inspector.history.get_history_undo_redo(inspector.history.get_object_history_id(world))
    if not history.undo() or world.Seed != seed_pair or world.WorldScale != 2: return 6
    data.params.erase("gridSize")
    write_profile(data)
    if not inspector._transfer(world,TEMP,true) or world.Seed != seed_pair: return 7
    inspector._light(scene,18.0)
    if not scene.FreezeTime or not scene.OverrideTime or scene.Hour != 18.0: return 8
    inspector._randomize(world)
    if world.Seed == seed_pair: return 9
    return 0

func write_profile(data):
    var f = FileAccess.open(TEMP,FileAccess.WRITE)
    f.store_string(JSON.stringify(data))
