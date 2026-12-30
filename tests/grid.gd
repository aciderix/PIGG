extends SceneTree

var scene
func _initialize():
    scene = load("res://addons/terraforge/TerraWorld3D.tscn").instantiate()
    root.add_child(scene)
    await scene.LandscapeReady
    var rows := []
    for z in range(-36000,1000,500):
        for x in range(-18000,18001,500):
            rows.append([x,z,scene.call("HeightAt",x,z)])
    var file = FileAccess.open(OS.get_environment("TF_OUT") + "/grid.json", FileAccess.WRITE)
    file.store_string(JSON.stringify(rows, "", true, true))
    file.close()
    print("Sampled ", rows.size(), " points")
    quit()
