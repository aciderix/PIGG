@tool
extends Node
## A request owns its own process and temporary directory. Never load a
## partially written scene, or deliver a cancelled request to a new scene.

signal completed(snapshot: Node3D)
signal failed(message: String)

const WORKER := "res://addons/terraforge/editor/preview_worker.gd"
const TIMEOUT_MS := 300000
var progress := 0
var _folder: DirAccess
var _pid := -1
var _loader: Thread
var _started := 0
var _cancelled := false

func busy() -> bool:
	return _folder != null

func start(request: Dictionary) -> Error:
	if busy():
		return ERR_BUSY
	_folder = DirAccess.create_temp("pigg-preview-")
	if not _folder:
		return ERR_CANT_CREATE
	var folder := _folder.get_current_dir()
	var file := FileAccess.open(folder.path_join("request.json"), FileAccess.WRITE)
	if not file or not file.store_string(JSON.stringify(request)):
		_folder = null
		return ERR_FILE_CANT_WRITE
	file.close()
	_cancelled = false
	progress = 0
	_started = Time.get_ticks_msec()
	_pid = OS.create_process(OS.get_executable_path(), [
		"--headless", "--path", ProjectSettings.globalize_path("res://"),
		"--log-file", folder.path_join("worker.log"), "--script", WORKER, "--", folder
	])
	if _pid < 0:
		_folder = null
		return ERR_CANT_FORK
	return OK

func cancel() -> void:
	_cancelled = true
	if _pid > 0 and OS.is_process_running(_pid):
		OS.kill(_pid)
	_pid = -1
	# Let a read already in progress finish before removing its directory.
	# Its result is discarded without instantiating the scene.
	if not _loader:
		_folder = null

func _exit_tree() -> void:
	cancel()
	if _loader:
		_loader.wait_to_finish()
		_loader = null
		_folder = null

static func _read_snapshot(path: String) -> PackedScene:
	return ResourceLoader.load(path, "PackedScene", ResourceLoader.CACHE_MODE_IGNORE) as PackedScene

func _fail(message: String) -> void:
	_folder = null
	_loader = null
	if not _cancelled:
		failed.emit(message)

func _process(_delta: float) -> void:
	if not busy():
		return
	if _pid > 0:
		if Time.get_ticks_msec() - _started > TIMEOUT_MS:
			cancel()
			failed.emit(error_string(ERR_TIMEOUT))
			return
		var folder := _folder.get_current_dir()
		var marker := folder.path_join("progress")
		if FileAccess.file_exists(marker):
			var bytes := FileAccess.get_file_as_bytes(marker)
			if not bytes.is_empty():
				progress = mini(bytes[0], 95)
		if OS.is_process_running(_pid):
			return
		var code := OS.get_process_exit_code(_pid)
		_pid = -1
		var path := folder.path_join("world.scn")
		if code != 0 or not FileAccess.file_exists(path):
			var log_file := folder.path_join("worker.log")
			if FileAccess.file_exists(log_file):
				push_warning("PIGG • " + FileAccess.get_file_as_string(log_file).right(800))
			_fail("Godot (%d)" % code)
			return
		# Godot 4.7.2 leaves RefCounted objects on editor shutdown when using
		# load_threaded_request on this snapshot. Join a dedicated reader instead.
		_loader = Thread.new()
		var err := _loader.start(_read_snapshot.bind(path))
		if err != OK:
			_fail(error_string(err))
			return
	if _loader.is_alive():
		return
	var packed := _loader.wait_to_finish() as PackedScene
	_loader = null
	_folder = null
	if _cancelled:
		return
	if not packed:
		_fail(error_string(ERR_FILE_CORRUPT))
		return
	var snapshot := packed.instantiate() as Node3D
	if not snapshot or not snapshot.has_node("Terrain") or snapshot.get_node("Terrain").get_child_count() == 0:
		if snapshot:
			snapshot.free()
		_fail(error_string(ERR_INVALID_DATA))
		return
	if snapshot.has_meta("grade"):
		var slices: Array[Image] = []
		slices.assign(snapshot.get_meta("grade"))
		var n := slices.size()
		var texture := ImageTexture3D.new()
		var error := texture.create(Image.FORMAT_RGB8, n, n, n, false, slices)
		if error != OK:
			snapshot.free()
			_fail(error_string(error))
			return
		snapshot.get_node("Sky").environment.adjustment_color_correction = texture
		snapshot.remove_meta("grade")
	for node in snapshot.get_node("Vegetation").get_children():
		if node.has_meta("buffer"):
			var data: PackedFloat32Array = node.get_meta("buffer")
			node.multimesh.instance_count = data.size() >> 4
			node.multimesh.buffer = data
			node.set_instance_shader_parameter("lod_fade", node.get_meta("fade"))
			node.remove_meta("buffer")
	progress = 100
	completed.emit(snapshot)
