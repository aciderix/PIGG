extends SceneTree
## Runs in a separate Godot .NET process. No game singleton, worker thread or
## generation script is started in the editor process.

const ADDON := "res://addons/terraforge/"
var directory: String

func _init() -> void:
	# A --script SceneTree would otherwise start the host game's autoloads.
	# This runs before startup and changes only this process's in-memory settings.
	for setting in ProjectSettings.get_property_list():
		if setting.name.begins_with("autoload/"):
			ProjectSettings.set_setting(setting.name, null)

func _initialize() -> void:
	_generate.call_deferred()

func _progress(value: int) -> void:
	var file := FileAccess.open(directory + "/progress", FileAccess.WRITE)
	if file:
		file.store_8(value)

func _generate() -> void:
	var args := OS.get_cmdline_user_args()
	if args.size() != 1:
		quit(1)
		return
	directory = args[0]
	var request = JSON.parse_string(FileAccess.get_file_as_string(directory + "/request.json"))
	if not request is Dictionary:
		quit(2)
		return
	# Don't persist the preview clock in the player's settings.
	OS.set_environment("TD_HOUR", str(request.hour))
	var scene := (load(ADDON + "TerraWorld3D.tscn") as PackedScene).instantiate()
	var world = scene.get_node("WorldManager")
	var profile = load(ADDON + "TerraProfile.cs").new()
	if not world.has_method("CapturePreviewInstances") or not profile or profile.Decode(request.profile) != "":
		scene.free()
		quit(3)
		return
	world.Seed = profile.Seed
	world.Relief = profile.Relief
	world.WorldScale = profile.Scale
	world.Params = profile.Settings
	world.Preset = int(request.preset)
	world.StartQuality = int(request.quality)
	world.UseRust = request.rust
	world.ForestMode = int(request.forest)
	world.GroundStrength = request.ground
	world.WorkerThreads = clampi(OS.get_processor_count() - 2, 1, 4)
	world.StartNearIsland = request.start_near_island
	scene.OverrideTime = true
	scene.FreezeTime = true
	scene.Hour = request.hour
	_progress(3)
	root.add_child(scene)
	var stable := 0
	var last := 0
	while stable < 12:
		await process_frame
		var percent := clampi(int(world.InitialLoadProgress * 85.0), 5, 85)
		if percent > last:
			_progress(percent)
			last = percent
		if world.InitialLoadDone and world.ChunksPending == 0 and not world.NatureBusy \
				and world.HydroTilesPending == 0 and world.VegPending == 0 and world.PreviewHydrologyReady():
			stable += 1
		else:
			stable = 0
	if not world.LandscapeOnly() or (request.rust and not scene.IsNative()):
		quit(4)
		return
	_progress(90)
	var snapshot := _capture(scene, world)
	var packed := PackedScene.new()
	var result := packed.pack(snapshot)
	if result == OK:
		result = ResourceSaver.save(packed, directory + "/world.scn")
	snapshot.free()
	if result == OK:
		_progress(100)
	quit(result)

func _capture(scene: Node3D, world: Node) -> Node3D:
	world.CapturePreviewInstances()
	var snapshot := Node3D.new()
	snapshot.name = "PIGGPreview"
	var camera: Camera3D = scene.get_node("Camera")
	snapshot.set_meta("view", camera.global_transform)
	snapshot.set_meta("far", camera.far)
	snapshot.set_meta("scale_3d", root.scaling_3d_scale)
	snapshot.set_meta("msaa", root.msaa_3d)
	snapshot.set_meta("native", scene.IsNative())
	snapshot.set_meta("origin_offset", Vector2(world.OriginX - world.ShaderBaseX, world.ShaderBaseZ - world.OriginZ))
	if world.has_meta("preview_climate"):
		snapshot.set_meta("climate_tex", ImageTexture.create_from_image(world.get_meta("preview_climate")))
		snapshot.set_meta("climate_rect", world.get_meta("preview_rect"))
	var env := WorldEnvironment.new()
	env.name = "Sky"
	env.environment = world.Environment.environment.duplicate()
	if world.has_meta("preview_grade"):
		env.environment.adjustment_color_correction = null
		snapshot.set_meta("grade", world.get_meta("preview_grade"))
	env.environment.sky = env.environment.sky.duplicate()
	env.environment.sky.sky_material = env.environment.sky.sky_material.duplicate()
	snapshot.add_child(env)
	env.owner = snapshot
	var sun: DirectionalLight3D = world.Sun.duplicate(0)
	snapshot.add_child(sun)
	sun.owner = snapshot
	var groups := {}
	for key in ["Terrain", "Vegetation", "FreshWater", "Ocean", "SkyDetails"]:
		var group := Node3D.new()
		group.name = key
		snapshot.add_child(group)
		group.owner = snapshot
		groups[key] = group
	for node in scene.find_children("*", "GeometryInstance3D", true, false):
		if not node.is_visible_in_tree() or node.is_queued_for_deletion():
			continue
		var key := "SkyDetails"
		if node in [world.WaterGrid, world.WaterRing, world.OceanFloor]:
			key = "Ocean"
		elif world.get_node("Terrain").is_ancestor_of(node):
			key = "Terrain"
		elif world.get_node("FreshWater").is_ancestor_of(node):
			key = "FreshWater"
		elif node is MultiMeshInstance3D or world.get_node("Vegetation").is_ancestor_of(node) \
				or (world.has_node("Nature") and world.get_node("Nature").is_ancestor_of(node)):
			key = "Vegetation"
		var copy: GeometryInstance3D
		if node is MultiMeshInstance3D and node.has_meta("preview_buffer"):
			copy = MultiMeshInstance3D.new()
			copy.multimesh = MultiMesh.new()
			copy.multimesh.transform_format = MultiMesh.TRANSFORM_3D
			copy.multimesh.use_custom_data = true
			copy.multimesh.mesh = node.multimesh.mesh
			copy.set_meta("buffer", node.get_meta("preview_buffer"))
			copy.set_meta("fade", node.get_meta("preview_fade"))
		elif node is MeshInstance3D and node.mesh:
			copy = MeshInstance3D.new()
			copy.mesh = node.mesh
		else:
			continue
		copy.material_override = node.material_override
		copy.cast_shadow = node.cast_shadow
		copy.extra_cull_margin = node.extra_cull_margin
		copy.visibility_range_begin = node.visibility_range_begin
		copy.visibility_range_end = node.visibility_range_end
		copy.transform = node.global_transform
		groups[key].add_child(copy)
		copy.owner = snapshot
	return snapshot
