extends Node3D
## Run BeachWalk.tscn with F6. The spawn coordinates use PIGG's reference seed.
@onready var landscape = $TerraWorld3D
@onready var world = $TerraWorld3D/WorldManager
@onready var player: CharacterBody3D = $Player
@onready var eyes: Camera3D = $Player/Eyes
@onready var hint: Label = $HUD/Hint

var _spawned := false
var _fr := TranslationServer.get_locale().begins_with("fr")

func _ready() -> void:
    player.global_position = landscape.ToGodotPosition(19186, 4.77, -24953)
    player.rotation_degrees.y = -43
    eyes.rotation_degrees.x = -6
    eyes.far = $TerraWorld3D/Camera.far
    eyes.make_current()
    world.TerrainCollisions = true
    world.TerrainCollisionMask = player.collision_layer
    world.FollowTarget = player
    hint.text = "Chargement de la plage…" if _fr else "Loading beach…"

func _unhandled_input(event: InputEvent) -> void:
    if event is InputEventMouseMotion and event.button_mask & MOUSE_BUTTON_MASK_RIGHT:
        player.rotate_y(-event.relative.x * 0.003)
        eyes.rotation.x = clampf(eyes.rotation.x - event.relative.y * 0.003, -1.45, 1.45)
    if event.is_action_pressed("ui_accept") and player.is_on_floor():
        player.velocity.y = 5.0

func _physics_process(delta: float) -> void:
    if not world.HasTerrainCollision(player.global_position):
        return
    if not _spawned:
        # A ray finds the actual triangle under the capsule after physics sync.
        var start := player.global_position
        var ray := PhysicsRayQueryParameters3D.create(start + Vector3.UP * 30, start + Vector3.DOWN * 30,
            world.TerrainCollisionLayer, [player.get_rid()])
        var hit := player.get_world_3d().direct_space_state.intersect_ray(ray)
        if hit.is_empty():
            return
        player.global_position = hit.position + Vector3.UP * 1.05
        player.reset_physics_interpolation()
        _spawned = true
        hint.text = ("Flèches · Clic droit pour regarder · Espace pour sauter" if _fr
            else "Arrow keys to walk · Right drag to look · Space to jump")
    var direction := Input.get_vector("ui_left", "ui_right", "ui_up", "ui_down")
    var velocity := player.global_basis * Vector3(direction.x, 0, direction.y) * 5.0
    player.velocity.x = velocity.x
    player.velocity.z = velocity.z
    player.velocity.y -= 9.81 * delta
    player.move_and_slide()
