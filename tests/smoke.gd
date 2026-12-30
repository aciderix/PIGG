extends SceneTree

func _initialize():
    var scene = load("res://addons/terraforge/TerraWorld3D.tscn").instantiate()
    var world = scene.get_node("WorldManager")
    world.set("WorkerThreads", 1)
    root.add_child(scene)
    await scene.LandscapeReady
    var initial = scene.call("ExportProfile")
    var cfg = JSON.parse_string(initial)
    if not (world.call("LandscapeOnly") and scene.call("IsNative") and scene.call("EngineStops") == 0):
        return quit(1)
    if world.call("GroundLayers","ground_normal") != 9 or world.call("GroundLayers","ground_albedo") != 9:
        return quit(2)
    if cfg.params.size() < 100 or cfg.params.has("hexR") or cfg.relief != 2 or cfg.params.gridSize != 300:
        return quit(3)
    if scene.call("ImportProfile","{}") == "" or scene.call("ExportProfile") != initial:
        return quit(4)
    var heights = scene.call("SampleGrid",4269,-34749,8,8,1)
    if heights.size() != 64 or heights[0] != scene.call("HeightAt",4269,-34749):
        return quit(5)
    cfg.params.beachGrassBlend = 0.81
    var error = scene.call("ImportProfile", JSON.stringify(cfg))
    if error != "":
        printerr(error)
        return quit(6)
    await scene.LandscapeReady
    if not is_equal_approx(world.get("TerrainMaterial").get_shader_parameter("beach_grass_blend"),0.81):
        return quit(7)
    if not world.call("LandscapeOnly") or scene.call("EngineStops") != 0:
        return quit(8)
    print("PASS | ", cfg.params.size(), " parameters | profiles | regeneration | height grid | textures | exclusions")
    quit()
