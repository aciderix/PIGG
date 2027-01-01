extends SceneTree

var scene
var manager
var elapsed := 0
var finished := 0
var stable_frames := 0
var plugin := false

func _initialize():
    plugin = ResourceLoader.exists("res://addons/terraforge/TerraWorld3D.tscn")
    scene = load(ProjectSettings.get_setting("application/run/main_scene")).instantiate()
    if DisplayServer.get_name() == "headless": scene.get_node("WorldManager").set("WorkerThreads",1)
    root.add_child(scene)
    manager = scene.get_node("WorldManager")
    await process_frame
    manager.call("SetHour", 9.5, true, false)
    if OS.get_environment("TF_BEACH") == "1":
        var eye: Vector3 = Vector3(19181.0-manager.get("OriginX"),4.76617,24953.0+manager.get("OriginZ"))
        scene.get_node("Camera").call("SetView",eye,61.0,-6.0)
    print("Probe ", plugin, " ", manager.get("Seed"), " ", scene.get_node("Camera").global_position)

func _process(_delta):
    elapsed += 1
    if elapsed % 60 == 0:
        print("Waiting ", elapsed, " ", manager.get("DebugLoad")," ", manager.get_node("Terrain").get_child_count())
    if not manager.get("InitialLoadDone"):
        return false
    finished += 1
    if plugin and not manager.call("PreviewHydrologyReady"):
        stable_frames = 0
        return false
    if manager.get("ChunksPending") == 0 and not manager.get("NatureBusy") and manager.get("HydroTilesPending") == 0:
        stable_frames += 1
    else:
        stable_frames = 0
    var wait_for := 540 if DisplayServer.get_name() == "headless" else 8
    if stable_frames < wait_for: return false
    var hashes = {}
    for tile in manager.get_node("Terrain").get_children():
        if not (tile is MeshInstance3D and tile.visible and tile.mesh and tile.mesh.get_surface_count()): continue
        var arrays = tile.mesh.surface_get_arrays(0)
        var hash = HashingContext.new()
        hash.start(HashingContext.HASH_SHA256)
        for channel in [Mesh.ARRAY_VERTEX, Mesh.ARRAY_NORMAL, Mesh.ARRAY_COLOR, Mesh.ARRAY_TEX_UV, Mesh.ARRAY_TEX_UV2, Mesh.ARRAY_CUSTOM0, Mesh.ARRAY_INDEX]:
            if arrays[channel] != null: hash.update(arrays[channel].to_byte_array())
        hashes[str(tile.global_position)] = hash.finish().hex_encode()
    var directory := OS.get_environment("TF_OUT")
    var data = FileAccess.open(directory + "/mesh.json",FileAccess.WRITE)
    data.store_string(JSON.stringify(hashes))
    data.close()
    print("Probed ", hashes.size(), " tiles, ", manager.get("DebugLoad"))
    if DisplayServer.get_name() != "headless" and OS.get_environment("TF_NO_RENDER") != "1":
        root.get_texture().get_image().save_png(directory + "/view.png")
    if plugin:
        print("Height ",scene.call("HeightAt",4269.0,-34749.0))
        if not (scene.call("IsNative") and not scene.call("EngineStops") and manager.call("LandscapeOnly")): quit(2)
    quit(0 if hashes.size() else 1)
    return false
