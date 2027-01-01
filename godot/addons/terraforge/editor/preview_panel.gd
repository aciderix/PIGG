@tool
extends VBoxContainer

const PROFILE := "res://addons/terraforge/TerraProfile.cs"
const WORLD := "res://addons/terraforge/TerraWorld3D.cs"
const Job := preload("res://addons/terraforge/editor/preview_job.gd")
const View := preload("res://addons/terraforge/editor/preview_view.gd")

var job := Job.new()
var view := View.new()
var status := Label.new()
var progress := ProgressBar.new()
var automatic := CheckBox.new()
var quality := OptionButton.new()
var distance := OptionButton.new()
var generate_button: Button
var stop_button: Button
var overlay_button: Button
var layers := {}
var target: Node3D
var _codec
var _request := {}
var _observed := {}
var _next_check := 0
var _refresh_at := 0

static func _t(fr: String, en: String) -> String:
	return fr if TranslationServer.get_tool_locale().begins_with("fr") else en

func _button(bar: Control, title: String, action: Callable) -> Button:
	var button := Button.new()
	button.text = title
	button.pressed.connect(action)
	bar.add_child(button)
	return button

func _ready() -> void:
	name = "PIGGPreviewPanel"
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	var bar := HFlowContainer.new()
	add_child(bar)
	generate_button = _button(bar, _t("Générer", "Generate"), generate)
	generate_button.icon = get_theme_icon("Reload", "EditorIcons")
	stop_button = _button(bar, _t("Arrêter", "Stop"), stop)
	_button(bar, _t("Effacer", "Clear"), clear)
	automatic.text = _t("Actualisation auto", "Auto refresh")
	bar.add_child(automatic)
	for item in [_t("Qualité du jeu", "Game quality"), _t("Basse", "Low"), _t("Moyenne", "Medium"), _t("Haute", "High")]:
		quality.add_item(item)
	bar.add_child(quality)
	quality.select(0)
	distance.add_item(_t("Distance du jeu", "Game distance"), 0)
	for km in [2, 5, 15]:
		distance.add_item("%d km" % km, km * 1000)
	distance.item_selected.connect(func(index): view.set_distance_limit(distance.get_item_id(index)))
	bar.add_child(distance)
	var options := HFlowContainer.new()
	add_child(options)
	_button(options, _t("Vue initiale", "Reset view"), view.reset_view)
	_button(options, _t("Vue aérienne", "Aerial view"), view.aerial)
	for key in View.LAYERS:
		var box := CheckBox.new()
		box.text = {"Terrain": "Terrain", "Ocean": _t("Océan", "Ocean"),
			"FreshWater": _t("Rivières", "Rivers"), "Vegetation": _t("Végétation", "Vegetation")}[key]
		box.button_pressed = true
		box.toggled.connect(_toggle.bind(key))
		layers[key] = box
		options.add_child(box)
	overlay_button = _button(options, _t("Afficher dans la scène 3D", "Show in 3D scene"), _show_overlay)
	progress.show_percentage = false
	progress.custom_minimum_size.y = 5
	progress.hide()
	add_child(progress)
	status.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(status)
	add_child(view)
	var help := Label.new()
	help.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	help.text = _t("Glisser pour tourner · Clic droit pour regarder · Maj + glisser pour déplacer · Molette pour zoomer",
		"Drag to orbit · Right drag to look · Shift + drag to pan · Wheel to zoom")
	add_child(help)
	add_child(job)
	job.completed.connect(_completed)
	job.failed.connect(_failed)
	clear()

func _find_world(node: Node) -> Node3D:
	if not node:
		return null
	if node.get_script() and node.get_script().resource_path == WORLD:
		return node
	for child in node.get_children():
		var found := _find_world(child)
		if found:
			return found
	return null

func _settings() -> Dictionary:
	if not is_instance_valid(target) or not target.is_inside_tree():
		return {}
	var world = target.get_node_or_null("WorldManager")
	if not world or not world.get("Params"):
		return {}
	if not is_instance_valid(_codec):
		var script := load(PROFILE) as Script
		if not script or not script.can_instantiate():
			return {}
		_codec = script.new()
		if not _codec:
			return {}
	return {
		"profile": _codec.Encode(world.Params, world.Seed, world.WorldScale, world.Relief),
		"preset": world.Preset,
		"hour": target.Hour if target.OverrideTime else 9.5,
		"quality": world.StartQuality if quality.selected == 0 else quality.selected - 1,
		"forest": world.ForestMode, "ground": world.GroundStrength,
		"rust": world.UseRust, "start_near_island": world.StartNearIsland
	}

func bind_scene(root: Node) -> void:
	var found := _find_world(root)
	if found != target or (target != null and not is_instance_valid(target)):
		clear()
		target = found
		_observed = _settings()
		_hint()

func _hint() -> void:
	if not is_instance_valid(target):
		status.text = _t("Ajoutez un paysage via Projet → Outils → PIGG.", "Add a landscape via Project → Tools → PIGG.")
	else:
		status.text = _t("Réglez WorldManager puis cliquez sur Générer.", "Adjust WorldManager and click Generate.")

func clear() -> void:
	stop()
	view.clear()
	_request = {}
	_hint()

func stop() -> void:
	_refresh_at = 0
	job.cancel()
	progress.hide()
	status.text = _t("Génération arrêtée.", "Generation stopped.")

func generate() -> void:
	bind_scene(EditorInterface.get_edited_scene_root())
	if job.busy():
		return
	var request := _settings()
	if request.is_empty():
		status.text = _t("Ajoutez un paysage et compilez le projet .NET.", "Add a landscape and build your .NET project.")
		return
	var error: String = _codec.Decode(request.profile)
	if not error.is_empty():
		status.text = error
		return
	_refresh_at = 0
	_request = request
	_observed = request
	var result := job.start(request)
	if result != OK:
		_failed(error_string(result))
		return
	progress.value = 0
	progress.show()
	status.text = _t("Génération du paysage…", "Generating landscape…")

func _toggle(visible_now: bool, key: String) -> void:
	if view.snapshot:
		view.layer(key).visible = visible_now

func _show_overlay() -> void:
	if view.snapshot and is_instance_valid(target):
		view.project_into(target.get_viewport())
		EditorInterface.set_main_screen_editor("3D")

func _completed(snapshot: Node3D) -> void:
	progress.hide()
	if not is_instance_valid(target) or not target.is_inside_tree():
		snapshot.free()
		return
	view.display(snapshot)
	for key in layers:
		_toggle(layers[key].button_pressed, key)
	var count := view.layer("Terrain").get_child_count()
	var engine := "Rust" if snapshot.get_meta("native") else "C#"
	status.text = _t("%d tuiles · %s · Aperçu temporaire", "%d tiles · %s · Temporary preview") % [count, engine]
	if _settings() != _request:
		_changed()

func _failed(message: String) -> void:
	progress.hide()
	status.text = _t("Échec de l’aperçu. Vérifiez la compilation .NET et les bibliothèques natives. ",
		"Preview failed. Check your .NET build and native libraries. ") + message

func _changed() -> void:
	status.text = _t("Paramètres modifiés. Régénérez le paysage.", "Settings changed. Generate again.")
	if automatic.button_pressed:
		_refresh_at = Time.get_ticks_msec() + 850

func _process(_delta: float) -> void:
	if (view.snapshot or job.busy()) and (not is_instance_valid(target) or not target.is_inside_tree()):
		clear()
	if not is_visible_in_tree():
		return
	var now := Time.get_ticks_msec()
	if now >= _next_check:
		_next_check = now + 300
		if not is_instance_valid(target) or not target.is_inside_tree():
			bind_scene(EditorInterface.get_edited_scene_root())
		var current := _settings()
		if current != _observed:
			_observed = current
			_changed()
	generate_button.disabled = job.busy() or not is_instance_valid(target)
	stop_button.disabled = not job.busy() and not _refresh_at
	overlay_button.disabled = not view.snapshot or job.busy()
	progress.value = job.progress
	if _refresh_at and now >= _refresh_at and not job.busy():
		_refresh_at = 0
		if automatic.button_pressed:
			generate()
