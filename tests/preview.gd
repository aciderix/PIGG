@tool
extends EditorPlugin
## Exercise the installed plugin in the editor, without running the project.
const SCENE := "res://addons/terraforge/TerraWorld3D.tscn"

func _enter_tree():
	run.call_deferred()

func fail(reason):
	printerr("FAIL | ", reason)
	get_tree().quit(1)

func terrain_matches(terrain):
	var reference = JSON.parse_string(FileAccess.get_file_as_string(OS.get_environment("PIGG_REFERENCE")))
	if terrain.get_child_count() != reference.size():
		return false
	for tile in terrain.get_children():
		var arrays = tile.mesh.surface_get_arrays(0)
		var hash = HashingContext.new()
		hash.start(HashingContext.HASH_SHA256)
		for channel in [Mesh.ARRAY_VERTEX, Mesh.ARRAY_NORMAL, Mesh.ARRAY_COLOR, Mesh.ARRAY_TEX_UV,
				Mesh.ARRAY_TEX_UV2, Mesh.ARRAY_CUSTOM0, Mesh.ARRAY_INDEX]:
			if arrays[channel] != null:
				hash.update(arrays[channel].to_byte_array())
		if reference.get(str(tile.global_position)) != hash.finish().hex_encode():
			printerr("Different tile at ", tile.global_position)
			return false
	return true

func run():
	for i in 300:
		await get_tree().process_frame
		if not EditorInterface.get_resource_filesystem().is_scanning() and i > 10:
			break
	EditorInterface.open_scene_from_path(SCENE)
	for i in 120:
		await get_tree().process_frame
		if EditorInterface.get_edited_scene_root() and i > 8:
			break
	var scene := EditorInterface.get_edited_scene_root()
	var panel = EditorInterface.get_editor_main_screen().find_child("PIGGPreviewPanel", true, false)
	if not panel or not scene:
		return fail("Missing PIGG screen or scene")
	var world = scene.get_node("WorldManager")
	var before := PackedScene.new()
	before.pack(scene)
	var count := before.get_state().get_node_count()
	EditorInterface.edit_node(scene)
	for i in 12:
		await get_tree().process_frame
	for b in EditorInterface.get_inspector().find_children("*", "Button", true, false):
		if b.text in ["Aperçu 3D", "3D preview"]:
			b.pressed.emit()
			break
	await get_tree().process_frame
	if not panel.visible or not panel.job.busy():
		return fail("Inspector did not start a preview")
	panel.stop_button.pressed.emit()
	await get_tree().process_frame
	if panel.job.busy() or panel.job._pid != -1:
		return fail("Cancellation")
	print("PASS | cancelled preview")
	var night := DisplayServer.get_name() == "headless"
	if night:
		scene.set("OverrideTime", true)
		scene.set("Hour", 22.0)
	panel.generate()
	var start := Time.get_ticks_msec()
	while panel.job.busy():
		await get_tree().process_frame
		if Time.get_ticks_msec() - start > 240000:
			panel.stop()
			return fail("Timeout")
	var view = panel.view
	if not view.snapshot:
		return fail(panel.status.text)
	print("Preview: ", panel.status.text)
	if night:
		var grade = view.snapshot.get_node("Sky").environment.adjustment_color_correction
		if not grade is ImageTexture3D or grade.get_depth() != 32:
			return fail("Missing night color grading")
		print("PASS | unsaved night lighting and 3D color grading")
	if not view.snapshot.get_meta("native") or view.layer("Terrain").get_child_count() < 1:
		return fail("Terrain")
	if DisplayServer.get_name() == "headless":
		if not terrain_matches(view.layer("Terrain")):
			return fail("Terrain differs from runtime")
		print("PASS | terrain buffers identical to runtime")
	var mat = view.layer("Terrain").get_child(0).material_override
	if mat.get_shader_parameter("ground_albedo").get_layers() != 9:
		return fail("Texture layers")
	if view.layer("FreshWater").get_child_count() == 0 or view.layer("Ocean").get_child_count() != 3:
		return fail("Water")
	var plants := 0
	for child in view.layer("Vegetation").get_children():
		if child is MultiMeshInstance3D:
			plants += child.multimesh.instance_count
	if plants == 0:
		return fail("Vegetation")
	print("PASS | ",plants," plants and props, terrain, water and textures")
	var out := OS.get_environment("PIGG_SCREENSHOTS")
	if not out.is_empty() and DisplayServer.get_name() != "headless":
		for i in 6:
			await RenderingServer.frame_post_draw
		view.viewport.get_texture().get_image().save_png(out+"/land.png")
		panel.get_viewport().get_texture().get_image().save_png(out+"/editor.png")
	panel.layers.Ocean.button_pressed = false
	if view.layer("Ocean").visible:
		return fail("Layer visibility")
	var far_plane = view.camera.far
	panel.distance.item_selected.emit(1)
	if view.camera.far != minf(2000.0, far_plane):
		return fail("View distance")
	panel.distance.item_selected.emit(0)
	var initial = view.camera.transform
	view.aerial()
	if initial == view.camera.transform:
		return fail("Camera")
	view.reset_view()
	if not view.camera.transform.is_equal_approx(initial):
		return fail("Reset")
	panel.overlay_button.pressed.emit()
	await get_tree().process_frame
	var packed := PackedScene.new()
	packed.pack(scene)
	if not view.overlay or view.overlay.owner or scene.is_ancestor_of(view.overlay) or packed.get_state().get_node_count() != count:
		return fail("Temporary overlay serialized")
	var saved := "res://saved.tscn"
	if ResourceSaver.save(packed, saved) != OK or load(saved).get_state().get_node_count() != count:
		return fail("Saved scene contains extra nodes")
	EditorInterface.set_main_screen_editor("PIGG")
	await get_tree().process_frame
	if view.overlay or not view.snapshot.has_node("Terrain"):
		return fail("Overlay restore")
	panel.automatic.button_pressed = true
	var previous = panel._request.profile
	var seed = world.Seed
	world.Seed = seed + Vector2.RIGHT
	start = Time.get_ticks_msec()
	while not panel.job.busy() and Time.get_ticks_msec() - start < 6000:
		await get_tree().process_frame
	if not panel.job.busy() or panel._request.profile == previous:
		return fail("Automatic refresh")
	panel.automatic.button_pressed = false
	world.Seed = seed
	panel.clear()
	if view.snapshot or world.has_node("Terrain") or EditorInterface.is_playing_scene():
		return fail("Scene changed or running")
	EditorInterface.set_main_screen_editor("3D")
	EditorInterface.close_scene()
	for i in 8:
		await get_tree().process_frame
	print("PASS | editor preview without Play, camera, layers, overlay and cleanup")
	get_tree().quit()
