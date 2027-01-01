@tool
extends EditorPlugin

static func _text(fr: String, en: String) -> String:
	return fr if TranslationServer.get_tool_locale().begins_with("fr") else en

const LANDSCAPE := "res://addons/terraforge/TerraWorld3D.tscn"

func _enable_plugin() -> void:
	var cfg := ConfigFile.new()
	if cfg.load("res://addons/terraforge/globals.cfg") != OK:
		push_error(_text("PIGG • Paramètres de shaders introuvables", "PIGG • Shader settings not found"))
		return
	for key in cfg.get_section_keys("shader_globals"):
		var setting := "shader_globals/" + key
		if not ProjectSettings.has_setting(setting):
			ProjectSettings.set_setting(setting, cfg.get_value("shader_globals",key))
	ProjectSettings.save()
	print(_text("PIGG • Redémarrez l’éditeur pour charger les paramètres des shaders.", "PIGG • Restart the editor to load shader settings."))

var inspector := preload("res://addons/terraforge/inspector.gd").new()

func _enter_tree() -> void:
	preview = preload("res://addons/terraforge/editor/preview_panel.gd").new()
	preview.hide()
	EditorInterface.get_editor_main_screen().add_child(preview)
	scene_changed.connect(preview.bind_scene)
	inspector.preview_requested.connect(_open_preview)
	inspector.history = get_undo_redo()
	add_inspector_plugin(inspector)
	add_tool_menu_item(_text("PIGG • Ajouter un paysage", "PIGG • Add landscape"), _insert)

func _exit_tree() -> void:
	remove_inspector_plugin(inspector)
	inspector.preview_requested.disconnect(_open_preview)
	scene_changed.disconnect(preview.bind_scene)
	preview.free()
	preview = null
	remove_tool_menu_item(_text("PIGG • Ajouter un paysage", "PIGG • Add landscape"))

func _insert() -> void:
	var root := EditorInterface.get_edited_scene_root()
	if root == null:
		push_warning(_text("Ouvrez une scène 3D avant de placer le paysage.", "Open a 3D scene before adding a landscape."))
		return
	if root.find_child("TerraWorld3D",true,false):
		push_warning(_text("La v162 prend en charge un seul paysage actif par processus.", "Only one active landscape per process is supported in v162."))
		return
	var world := (load(LANDSCAPE) as PackedScene).instantiate()
	var undo := get_undo_redo()
	undo.create_action(_text("Ajouter le paysage v162", "Add v162 landscape"))
	undo.add_do_method(root,"add_child",world,true)
	undo.add_do_method(world,"set_owner",root)
	undo.add_do_method(root,"set_editable_instance",world,true)
	undo.add_do_reference(world)
	undo.add_undo_method(root,"remove_child",world)
	undo.commit_action()
	EditorInterface.edit_node(world.get_node("WorldManager"))

var preview

func _has_main_screen() -> bool:
	return true

func _get_plugin_name() -> String:
	return "PIGG"

func _get_plugin_icon() -> Texture2D:
	return EditorInterface.get_base_control().get_theme_icon("MeshInstance3D", "EditorIcons")

func _make_visible(show_panel: bool) -> void:
	if preview:
		preview.visible = show_panel
		if show_panel:
			preview.bind_scene(EditorInterface.get_edited_scene_root())
			preview.view.project_into(null)

func _open_preview() -> void:
	EditorInterface.set_main_screen_editor("PIGG")
	preview.generate()
