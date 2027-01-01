@tool
extends EditorInspectorPlugin

signal preview_requested

static func _text(fr: String, en: String) -> String:
	return fr if TranslationServer.get_tool_locale().begins_with("fr") else en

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
	title.text = "PIGG"
	box.add_child(title)
	_button(box, _text("Aperçu 3D", "3D preview"), preview_requested.emit)
	_button(box, _text("Paramètres du terrain", "Terrain settings"), EditorInterface.edit_node.bind(world))
	_button(box, _text("Graine aléatoire", "Random seed"), _randomize.bind(world))
	var times := HBoxContainer.new()
	box.add_child(times)
	_button(times, _text("Aube", "Dawn"), _light.bind(scene, 6.0))
	_button(times, _text("Midi", "Noon"), _light.bind(scene, 12.0))
	_button(times, _text("Soir", "Evening"), _light.bind(scene, 18.0))
	_button(times, _text("Nuit", "Night"), _light.bind(scene, 22.0))
	_button(box, _text("Importer un profil JSON…", "Import JSON profile…"), _choose.bind(box, world, true))
	_button(box, _text("Exporter le profil JSON…", "Export JSON profile…"), _choose.bind(box, world, false))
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
	_change(scene, _text("Éclairage PIGG", "PIGG lighting"), {"OverrideTime":true, "FreezeTime":true, "Hour":hour})

func _randomize(world: Node) -> void:
	var seed_pair := Vector2(randi_range(1000, 99999), randi_range(1000, 99999))
	_change(world, _text("Graine PIGG", "PIGG seed"), {"Seed":seed_pair})

func _choose(box: Control, world: Node, reading: bool) -> void:
	var dialog := EditorFileDialog.new()
	dialog.access = EditorFileDialog.ACCESS_FILESYSTEM
	dialog.file_mode = EditorFileDialog.FILE_MODE_OPEN_FILE if reading else EditorFileDialog.FILE_MODE_SAVE_FILE
	dialog.add_filter("*.json", _text("Profil PIGG", "PIGG profile"))
	if not reading:
		dialog.current_file = "pigg.json"
	box.add_child(dialog)
	dialog.canceled.connect(dialog.queue_free)
	dialog.file_selected.connect(func(path):
		dialog.queue_free()
		var message := _transfer(world, path, reading)
		if message:
			var alert := AcceptDialog.new()
			alert.title = _text("Profil PIGG", "PIGG profile")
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
			return _text("Profil illisible ou supérieur à 1 Mio.", "Cannot read the profile or it exceeds 1 MiB.")
		var error: String = profile.Decode(file.get_as_text())
		if error:
			return error
		# The editor may change scale before building the runtime quadtree.
		_change(world, _text("Importer le paysage PIGG", "Import PIGG landscape"), {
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
			return _text("Impossible d’écrire le profil.", "Cannot write the profile.")
	return ""
