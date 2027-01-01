extends SceneTree
# Exercise real physics contacts on the reference beach and after rebasing.
const LAYER := 1 << 5
var scene
var manager
var player := CharacterBody3D.new()
var shifts: Array[Vector3] = []

func _initialize():
    run.call_deferred()

func fail(reason):
    printerr("FAIL | ", reason)
    quit(1)

func ground(point: Vector3, mask := LAYER) -> Dictionary:
    var query := PhysicsRayQueryParameters3D.create(point + Vector3.UP * 100, point + Vector3.DOWN * 100, mask)
    query.exclude = [player.get_rid()]
    return player.get_world_3d().direct_space_state.intersect_ray(query)

func run():
    scene = load("res://addons/terraforge/TerraWorld3D.tscn").instantiate()
    manager = scene.get_node("WorldManager")
    root.add_child(scene)
    await scene.LandscapeReady
    if manager.TerrainCollisions or manager.has_node("TerrainPhysics"):
        return fail("Physics must be opt-in")
    if not scene.IsNative():
        return fail("Missing Rust library")
    var start: Vector3 = scene.ToGodotPosition(19181, 4.76617, -24953)
    var coords = scene.ToWorldPosition(start)
    if abs(coords[0]-19181) > 0.01 or abs(coords[1]-4.76617) > 0.01 or abs(coords[2]+24953) > 0.01:
        return fail("Coordinate conversion")
    player.collision_mask = LAYER
    var shape := CollisionShape3D.new()
    var capsule := CapsuleShape3D.new()
    capsule.radius = 0.35
    capsule.height = 1.8
    shape.shape = capsule
    player.add_child(shape)
    var camera := Camera3D.new()
    player.add_child(camera)
    root.add_child(player)
    player.global_position = start
    camera.make_current()
    manager.FollowTarget = player
    manager.CollisionRadius = 96
    manager.TerrainCollisionLayer = LAYER
    manager.TerrainCollisionMask = 1
    manager.TerrainCollisions = true
    manager.OriginShifted.connect(func(offset): shifts.append(offset))
    var stable := 0
    var started := Time.get_ticks_msec()
    while stable < 15:
        await process_frame
        if Time.get_ticks_msec() - started > 180000:
            return fail("Timed out waiting for the beach")
        if manager.HasTerrainCollision(player.global_position) and manager.ChunksPending == 0 and manager.PreviewHydrologyReady():
            stable += 1
        else:
            stable = 0
    if not camera.current or scene.get_node("Camera").is_processing() or scene.get_node("Camera").is_processing_unhandled_input():
        return fail("Game camera or controls overridden")
    await physics_frame
    var hit := ground(player.global_position)
    if hit.is_empty() or hit.collider.get_parent() != manager.get_node("TerrainPhysics") or hit.normal.y < 0.5:
        return fail("No solid ground below the beach spawn")
    if not ground(player.global_position, 1).is_empty():
        return fail("Unexpected collision layer")
    var body = hit.collider.get_parent()
    var starting_count = manager.TerrainCollisionCount
    if starting_count != body.get_child_count() or starting_count > 48:
        return fail("Unexpected number of collision tiles")
    for child in body.get_children():
        var faces = child.get_child(0).shape.get_faces()
        for i in range(0, faces.size(), 3):
            var normal = (faces[i+1] - faces[i]).cross(faces[i+2] - faces[i])
            if abs(normal.y) < 0.0001:
                return fail("Vertical rendering skirt in terrain collision")
    print("PASS | ", starting_count, " local terrain shapes, layer, camera, no skirts")
    player.global_position = hit.position + Vector3.UP * 2.0
    for i in 120:
        await physics_frame
        player.velocity = Vector3.DOWN * 4.0
        player.move_and_slide()
        if player.is_on_floor():
            break
    if not player.is_on_floor() or abs(player.global_position.y - hit.position.y - 0.9) > 0.25:
        return fail("Character did not land on the terrain")
    print("PASS | CharacterBody3D landed at ", player.global_position)
    var before := player.global_position
    var absolute = scene.ToWorldPosition(before)
    manager.DevShiftOrigin(1, -1)
    if shifts.is_empty() or not (player.global_position - before).is_equal_approx(shifts.back()):
        return fail("Player did not move with floating origin")
    var shifted = scene.ToWorldPosition(player.global_position)
    if abs(shifted[0]-absolute[0]) > 0.01 or abs(shifted[2]-absolute[2]) > 0.01:
        return fail("Absolute position changed")
    var shifted_hit := ground(player.global_position)
    if shifted_hit.is_empty() or abs(shifted_hit.position.y - hit.position.y) > 0.02:
        print("Before ", hit, " shifted ", shifted_hit, " target ",player.global_position," shift ", shifts.back(), " old position ", ground(before))
        return fail("Physics not shifted with the player")
    manager.DevShiftOrigin(-1, 1)
    print("PASS | floating origin, contacts and absolute coordinates")
    manager.CollisionRadius = 8
    for i in 4:
        await process_frame
    if manager.TerrainCollisionCount >= starting_count or not manager.HasTerrainCollision(player.global_position):
        return fail("Changing the radius did not retire distant tiles")
    manager.TerrainCollisions = false
    manager.FollowTarget = null
    for i in 4:
        await process_frame
    await physics_frame
    if manager.TerrainCollisionCount or not ground(player.global_position).is_empty() or manager.has_node("TerrainPhysics"):
        return fail("Disabled collision cleanup")
    if not scene.get_node("Camera").is_processing() or not scene.get_node("Camera").is_processing_unhandled_input():
        return fail("Camera controls not restored")
    manager.TerrainCollisions = true
    manager.FollowTarget = player
    for i in 4:
        await process_frame
    if not manager.TerrainCollisionCount:
        return fail("Collision restart")
    scene.Generate(Vector2(1111, 2222), manager.Params)
    await process_frame
    await process_frame
    if manager.TerrainCollisionCount or manager.has_node("TerrainPhysics"):
        return fail("Old terrain survived regeneration")
    print("PASS | gameplay radius, disable, restart and regeneration cleanup")
    quit()
