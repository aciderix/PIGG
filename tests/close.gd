extends SceneTree

# The editor may stop a scene while relief and hydrology are still loading.
func _initialize():
    var scene = load("res://addons/terraforge/TerraWorld3D.tscn").instantiate()
    scene.get_node("WorldManager").Seed = Vector2(1923, 81236)
    root.add_child(scene)
    await process_frame
    await process_frame
    if not scene.IsNative():
        return quit(1)
    scene.free()
    print("PASS | scene closed during generation")
    quit()
