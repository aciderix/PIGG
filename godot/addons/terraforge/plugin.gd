@tool
extends EditorPlugin

const LANDSCAPE := "res://addons/terraforge/TerraWorld3D.tscn"

func _enable_plugin() -> void:
	var cfg := ConfigFile.new()
	if cfg.load("res://addons/terraforge/globals.cfg") != OK:
		push_error("TerraForge • Paramètres de shaders introuvables")
		return
	for key in cfg.get_section_keys("shader_globals"):
		var setting := "shader_globals/" + key
		if not ProjectSettings.has_setting(setting):
			ProjectSettings.set_setting(setting, cfg.get_value("shader_globals",key))
	ProjectSettings.save()
	print("TerraForge • Redémarrez l’éditeur pour charger les paramètres des shaders.")

var inspector := preload("res://addons/terraforge/inspector.gd").new()

func _enter_tree() -> void:
	inspector.history = get_undo_redo()
	add_inspector_plugin(inspector)
	add_tool_menu_item("TerraForge • Ajouter un paysage", _insert)

func _exit_tree() -> void:
	remove_inspector_plugin(inspector)
	remove_tool_menu_item("TerraForge • Ajouter un paysage")

func _insert() -> void:
	var root := EditorInterface.get_edited_scene_root()
	if root == null:
		push_warning("Ouvrez une scène 3D avant de placer le paysage.")
		return
	if root.find_child("TerraWorld3D",true,false):
		push_warning("La v162 prend en charge un seul paysage actif par processus.")
		return
	var world := (load(LANDSCAPE) as PackedScene).instantiate()
	var undo := get_undo_redo()
	undo.create_action("Ajouter le paysage v162")
	undo.add_do_method(root,"add_child",world,true)
	undo.add_do_method(world,"set_owner",root)
	undo.add_do_method(root,"set_editable_instance",world,true)
	undo.add_do_reference(world)
	undo.add_undo_method(root,"remove_child",world)
	undo.commit_action()
	EditorInterface.edit_node(world.get_node("WorldManager"))
