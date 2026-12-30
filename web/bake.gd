# Run the v162 setup code in Godot .NET once. Only copy its environment and
# materials, never a mesh of the world or a pre-rendered picture.
extends SceneTree

func _initialize():
    var scene = load("res://addons/terraforge/TerraWorld3D.tscn").instantiate()
    root.add_child(scene)
    var w = scene.get_node("WorldManager")
    w.set_process(false)
    await process_frame
    w.call("SetHour", 9.5, true, false)
    await process_frame
    var destination := "res://v162/"
    DirAccess.make_dir_recursive_absolute(destination)
    w.call("BakeWebResources")
    var resources = {
        "terrain":w.get("TerrainMaterial"), "river":w.get("FreshwaterMaterial"),
        "mist":w.get("MistMaterial"), "sky":scene.get_node("WorldEnvironment").environment,
        "sea":scene.get_node("WaterGrid").material_override, "floor":scene.get_node("OceanFloor").material_override,
        "vignette":scene.get_node("UI/Vignette").material
    }
    for key in ["WaterGrid","WaterRing","OceanFloor"]:
        resources[key] = scene.get_node(key).mesh
    for key in resources:
        if resources[key] == null or ResourceSaver.save(resources[key], destination + key + ".res", ResourceSaver.FLAG_COMPRESS) != OK:
            printerr("Missing ", key)
            quit(2)
            return
    var sun = scene.get_node("Sun").duplicate()
    var packed := PackedScene.new()
    packed.pack(sun)
    ResourceSaver.save(packed,destination + "sun.scn")
    sun.free()
    var f := FileAccess.open(destination + "settings.json",FileAccess.WRITE)
    f.store_string(JSON.stringify({"far":scene.get_node("Camera").far,"floor_scale":scene.get_node("OceanFloor").scale.x, "floor_y":scene.get_node("OceanFloor").position.y}))
    f.close()
    quit()
