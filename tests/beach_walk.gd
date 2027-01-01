extends SceneTree

func _initialize():
    run.call_deferred()

func fail(reason):
    printerr("FAIL | ", reason)
    quit(1)

func run():
    var scene = load("res://addons/terraforge/examples/BeachWalk.tscn").instantiate()
    root.add_child(scene)
    var player := scene.get_node("Player") as CharacterBody3D
    var started := Time.get_ticks_msec()
    while not player.is_on_floor():
        await physics_frame
        if Time.get_ticks_msec() - started > 180000:
            return fail("Player did not spawn")
    if not scene.get_node("Player/Eyes").current:
        return fail("Player camera is inactive")
    var capture := OS.get_environment("PIGG_WALK_CAPTURE")
    if not capture.is_empty() and DisplayServer.get_name() != "headless":
        for i in 4:
            await RenderingServer.frame_post_draw
        root.get_texture().get_image().save_png(capture)
    var start := player.global_position
    var jump := InputEventAction.new()
    jump.action = "ui_accept"
    jump.pressed = true
    Input.parse_input_event(jump)
    await physics_frame
    jump = jump.duplicate()
    jump.pressed = false
    Input.parse_input_event(jump)
    var peak := start.y
    for i in 100:
        await physics_frame
        peak = maxf(peak, player.global_position.y)
        if peak > start.y + 0.5 and player.is_on_floor():
            break
    if not player.is_on_floor() or peak < start.y + 0.5:
        return fail("Jump or landing")
    Input.action_press("ui_up")
    for i in 40:
        await physics_frame
    Input.action_release("ui_up")
    if player.global_position.distance_to(start) < 1.0:
        return fail("Walking")
    print("PASS | BeachWalk spawned, jumped, landed and walked")
    quit()
