@tool
extends EditorInspectorPlugin

const PROFILE := "res://addons/terraforge/TerraProfile.cs"
const WORLD := "res://addons/terraforge/TerraWorld3D.cs"
var history: EditorUndoRedoManager

func _can_handle(object: Object) -> bool:
	return object is Node3D and object.get_script() != null and object.get_script().resource_path == WORLD

func _parse_begin(scene: Object) -> void:
	var world := (scene as Node).get_node_or_null("WorldManager")
	if not world or not world.get("Params"):
		return
	var box := VBoxContainer.new()
	var title := Label.new()
	title.text = "TerraForge"
	box.add_child(title)
	_button(box, "Paramètres du terrain", EditorInterface.edit_node.bind(world))
	_button(box, "Graine aléatoire", _randomize.bind(world))
	var times := HBoxContainer.new()
	box.add_child(times)
	_button(times, "Aube", _light.bind(scene, 6.0))
	_button(times, "Midi", _light.bind(scene, 12.0))
	_button(times, "Soir", _light.bind(scene, 18.0))
	_button(times, "Nuit", _light.bind(scene, 22.0))
	_button(box, "Importer un profil JSON…", _choose.bind(box, world, true))
	_button(box, "Exporter le profil JSON…", _choose.bind(box, world, false))
	add_custom_control(box)

func _button(parent: Control, text: String, action: Callable) -> void:
	var button := Button.new()
	button.text = text
	button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	button.pressed.connect(action)
	parent.add_child(button)

func _change(target: Object, title: String, values: Dictionary) -> void:
	history.create_action(title, UndoRedo.MERGE_DISABLE, target)
	for key in values:
		history.add_undo_property(target, key, target.get(key))
		history.add_do_property(target, key, values[key])
	history.commit_action()

func _light(scene: Node, hour: float) -> void:
	_change(scene, "Éclairage TerraForge", {"OverrideTime":true, "FreezeTime":true, "Hour":hour})

func _randomize(world: Node) -> void:
	var seed_pair := Vector2(randi_range(1000, 99999), randi_range(1000, 99999))
	_change(world, "Graine TerraForge", {"Seed":seed_pair})

func _choose(box: Control, world: Node, reading: bool) -> void:
	var dialog := EditorFileDialog.new()
	dialog.access = EditorFileDialog.ACCESS_FILESYSTEM
	dialog.file_mode = EditorFileDialog.FILE_MODE_OPEN_FILE if reading else EditorFileDialog.FILE_MODE_SAVE_FILE
	dialog.add_filter("*.json", "Profil TerraForge")
	if not reading:
		dialog.current_file = "terraforge.json"
	box.add_child(dialog)
	dialog.canceled.connect(dialog.queue_free)
	dialog.file_selected.connect(func(path):
		dialog.queue_free()
		var message := _transfer(world, path, reading)
		if message:
			var alert := AcceptDialog.new()
			alert.title = "Profil TerraForge"
			alert.dialog_text = message
			alert.close_requested.connect(alert.queue_free)
			alert.confirmed.connect(alert.queue_free)
			box.add_child(alert)
			alert.popup_centered()
	)
	dialog.popup_centered_ratio(0.65)

func _transfer(world: Node, path: String, reading: bool) -> String:
	var profile = load(PROFILE).new()
	if reading:
		var file := FileAccess.open(path, FileAccess.READ)
		if not file or file.get_length() > 1048576:
			return "Profil illisible ou supérieur à 1 Mio."
		var error: String = profile.Decode(file.get_as_text())
		if error:
			return error
		# The editor may change scale before building the runtime quadtree.
		_change(world, "Importer le paysage TerraForge", {
			"Preset":2, "Seed":profile.Seed, "WorldScale":profile.Scale,
			"Relief":profile.Relief, "Params":profile.Settings
		})
	else:
		var text: String = profile.Encode(world.Params, world.Seed, world.WorldScale, world.Relief)
		var error: String = profile.Decode(text)
		if error:
			return error
		var file := FileAccess.open(path, FileAccess.WRITE)
		if not file or not file.store_string(text):
			return "Impossible d’écrire le profil."
	return ""
