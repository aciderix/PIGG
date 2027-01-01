@tool
extends SubViewportContainer
## A navigable 3D snapshot. The extra geometry can also be shown as a
## sibling of the edited scene, never as part of its serialized tree.

const LAYERS := ["Terrain", "Ocean", "FreshWater", "Vegetation"]
const GLOBALS := ["origin_offset", "climate_tex", "climate_rect"]
var viewport := SubViewport.new()
var camera := Camera3D.new()
var snapshot: Node3D
var overlay: Node3D
var _limit := 0
var _distance := 2000.0
var _overrides: Array[String] = []

func _ready() -> void:
	stretch = true
	clip_contents = true
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	mouse_default_cursor_shape = Control.CURSOR_DRAG
	viewport.own_world_3d = true
	viewport.render_target_update_mode = SubViewport.UPDATE_WHEN_VISIBLE
	add_child(viewport)
	camera.fov = 60.0
	camera.near = 0.3
	viewport.add_child(camera)
	visibility_changed.connect(_update_globals)

func _exit_tree() -> void:
	clear()

func clear() -> void:
	project_into(null)
	if snapshot:
		snapshot.free()
		snapshot = null
	_update_globals()

func _update_globals() -> void:
	for key in _overrides:
		RenderingServer.global_shader_parameter_set_override(key, null)
	_overrides.clear()
	if snapshot and (is_visible_in_tree() or overlay):
		for key in GLOBALS:
			if snapshot.has_meta(key) and ProjectSettings.has_setting("shader_globals/" + key):
				RenderingServer.global_shader_parameter_set_override(key, snapshot.get_meta(key))
				_overrides.append(key)

func display(result: Node3D) -> void:
	clear()
	snapshot = result
	viewport.scaling_3d_scale = snapshot.get_meta("scale_3d")
	viewport.msaa_3d = snapshot.get_meta("msaa")
	viewport.add_child(snapshot)
	_update_globals()
	reset_view()

func set_distance_limit(meters: int) -> void:
	_limit = meters
	if snapshot:
		var far_plane: float = snapshot.get_meta("far")
		camera.far = minf(_limit, far_plane) if _limit else far_plane

func reset_view() -> void:
	if not snapshot:
		return
	camera.transform = snapshot.get_meta("view")
	set_distance_limit(_limit)
	_distance = 2000.0

func aerial() -> void:
	reset_view()
	if snapshot:
		camera.position.y += 1200.0
		camera.rotation_degrees.x = -29.0

func project_into(destination: Viewport) -> void:
	if is_instance_valid(overlay):
		for child in overlay.get_children():
			child.reparent(snapshot, false)
		overlay.free()
	overlay = null
	if destination and snapshot:
		overlay = Node3D.new()
		overlay.name = "PIGGEditorOverlay"
		destination.add_child(overlay, false, Node.INTERNAL_MODE_BACK)
		for key in LAYERS:
			snapshot.get_node(key).reparent(overlay, false)
	_update_globals()

func layer(key: String) -> Node3D:
	return (overlay if overlay else snapshot).get_node(key)

func _gui_input(event: InputEvent) -> void:
	if not snapshot:
		return
	if event is InputEventMouseButton and event.pressed:
		if event.button_index in [MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN]:
			var factor := 0.84 if event.button_index == MOUSE_BUTTON_WHEEL_UP else 1.0 / 0.84
			var distance := clampf(_distance * factor, 1.0, snapshot.get_meta("far") * 0.75)
			camera.position += camera.basis.z * (distance - _distance)
			_distance = distance
			accept_event()
	if event is InputEventMouseMotion:
		var delta: Vector2 = event.relative
		if event.button_mask & MOUSE_BUTTON_MASK_MIDDLE or (event.shift_pressed and event.button_mask & MOUSE_BUTTON_MASK_LEFT):
			camera.position += camera.basis * Vector3(-delta.x, delta.y, 0) * _distance / maxf(size.y, 1.0)
		elif event.button_mask & (MOUSE_BUTTON_MASK_LEFT | MOUSE_BUTTON_MASK_RIGHT):
			var old_axis := camera.basis.z
			camera.rotation.y -= delta.x * 0.005
			camera.rotation.x = clampf(camera.rotation.x - delta.y * 0.005, -1.56, 1.56)
			if event.button_mask & MOUSE_BUTTON_MASK_LEFT:
				camera.position += (camera.basis.z - old_axis) * _distance
		else:
			return
		accept_event()
