extends Node3D

# Godot's Web runtime owns the scene. The worker sends v162 MeshArrays,
# including the biome UVs, colours, custom data and geomorph deltas.
const FORMATS := [TYPE_PACKED_VECTOR3_ARRAY, TYPE_PACKED_VECTOR3_ARRAY,
    TYPE_PACKED_FLOAT32_ARRAY, TYPE_PACKED_COLOR_ARRAY, TYPE_PACKED_VECTOR2_ARRAY,
    TYPE_PACKED_VECTOR2_ARRAY, TYPE_PACKED_FLOAT32_ARRAY, TYPE_PACKED_BYTE_ARRAY,
    TYPE_PACKED_FLOAT32_ARRAY, TYPE_PACKED_INT32_ARRAY]
const WIDTHS := [12,12,4,16,8,8,4,1,4,4]
const CHANNELS := [Mesh.ARRAY_VERTEX,Mesh.ARRAY_NORMAL,Mesh.ARRAY_TANGENT,Mesh.ARRAY_COLOR,
    Mesh.ARRAY_TEX_UV,Mesh.ARRAY_TEX_UV2,Mesh.ARRAY_CUSTOM0,Mesh.ARRAY_CUSTOM1,
    Mesh.ARRAY_CUSTOM2,Mesh.ARRAY_INDEX]
var bridge
var day = preload("res://day.gd").new()
var minute := -1
var camera := Camera3D.new()
var terrain: ShaderMaterial = preload("res://v162/terrain.res")
var sea: ShaderMaterial = preload("res://v162/sea.res")
var river: ShaderMaterial = preload("res://v162/river.res")
var mist: ShaderMaterial = preload("res://v162/mist.res")
var grid: MeshInstance3D
var ring: MeshInstance3D
var ocean_floor: MeshInstance3D
var origin := Vector3.ZERO
var expected_tiles := 0
var loaded := false
var tiles := {}
var last_camera := Vector3.ZERO
var plant_meshes := {}
var tile_materials := {}
var height_map: ImageTexture
var touch_move := Vector3.ZERO
var controls := 0
var fps_time := 0

func _ready():
    get_viewport().disable_3d = true
    var config = JSON.parse_string(FileAccess.get_file_as_string("res://v162/settings.json"))
    # GraphicsQuality.High, including the native viewport's bilinear scale.
    get_viewport().scaling_3d_scale = 0.9
    get_viewport().msaa_3d = Viewport.MSAA_4X
    var sky := WorldEnvironment.new()
    sky.environment = load("res://v162/sky.res")
    add_child(sky)
    var sun = load("res://v162/sun.scn").instantiate()
    add_child(sun)
    add_child(day)
    day.setup(sky.environment,sun,[sea,river])
    camera.fov = 60
    camera.near = 0.3
    camera.far = config.far
    add_child(camera)
    grid = instance(load("res://v162/WaterGrid.res"),sea)
    ring = instance(load("res://v162/WaterRing.res"),sea)
    ocean_floor = instance(load("res://v162/OceanFloor.res"),load("res://v162/floor.res"))
    ocean_floor.scale = Vector3(config.floor_scale,1,config.floor_scale)
    ocean_floor.position.y = config.floor_y
    var layer := CanvasLayer.new()
    add_child(layer)
    var vignette := ColorRect.new()
    layer.add_child(vignette)
    vignette.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
    vignette.material = load("res://v162/vignette.res")
    vignette.mouse_filter = Control.MOUSE_FILTER_IGNORE
    print("TerraForge Web | albedo ",terrain.get_shader_parameter("ground_albedo").get_layers(),
          " | normal ",terrain.get_shader_parameter("ground_normal").get_layers())
    if OS.has_feature("web"):
        bridge = JavaScriptBridge.get_interface("landscape")
        bridge.connected()

func instance(mesh: Mesh, material: Material) -> MeshInstance3D:
    var node := MeshInstance3D.new()
    node.mesh = mesh
    node.material_override = material
    node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
    add_child(node)
    return node

func decode_mesh(data: PackedByteArray, offset: int) -> ArrayMesh:
    var arrays := []
    arrays.resize(Mesh.ARRAY_MAX)
    var flags := 0
    for i in CHANNELS.size():
        var count := data.decode_u32(offset)
        offset += 4
        if not count: continue
        # The packed array representation in Godot 4 is type, length, values.
        var block := data.slice(offset,offset+count*WIDTHS[i])
        if i == 7:
            arrays[CHANNELS[i]] = block
        else:
            var bytes := PackedByteArray()
            bytes.resize(8)
            bytes.encode_u32(0,FORMATS[i])
            bytes.encode_u32(4,count)
            bytes.append_array(block)
            arrays[CHANNELS[i]] = bytes.decode_var(0)
        if i == 6: flags |= Mesh.ARRAY_CUSTOM_RGBA_FLOAT << Mesh.ARRAY_FORMAT_CUSTOM0_SHIFT
        if i == 8: flags |= Mesh.ARRAY_CUSTOM_RGBA_FLOAT << Mesh.ARRAY_FORMAT_CUSTOM2_SHIFT
        offset += count*WIDTHS[i]
    var mesh := ArrayMesh.new()
    mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays, [], {}, flags)
    return mesh

var nature_materials := [
    preload("res://v162/wild.res"),
    preload("res://v162/glass.res"),
    preload("res://v162/flora.res")
]

# The six draw distances of WorldManager.RichNature, with one near mesh
# for each quarter of the square and separate bark, glass and leaf surfaces.
func add_nature(m):
    var raw := JavaScriptBridge.js_buffer_to_packed_byte_array(m.data)
    var group := Node3D.new()
    group.position = Vector3(m.x,0,-m.z)-origin
    add_child(group)
    tiles[m.id] = group
    var mask := int(m.mask)
    var scale_factor := float(m.k)
    var upper := [13*scale_factor,38*scale_factor,92*scale_factor,34,105,450]
    var lower := [0,0,38*scale_factor if mask&16 else 0,0,34 if mask&64 else 0,105 if mask&128 else 0]
    var offset := 0
    while offset < raw.size():
        var level := raw.decode_u32(offset)
        var kind := raw.decode_u32(offset+4)
        var size := raw.decode_u32(offset+8)
        offset += 12
        var mat := nature_materials[kind].duplicate() as ShaderMaterial
        if kind != 1:
            mat.set_shader_parameter("cut_lo",float(lower[level]))
            mat.set_shader_parameter("cut_hi",float(upper[level]))
            if level == 1 or (level == 2 and (mask&16) == 0):
                mat.set_shader_parameter("quarter_cut",float(upper[0]))
                mat.set_shader_parameter("near_ready",Vector4(mask&1,(mask>>1)&1,(mask>>2)&1,(mask>>3)&1))
        var child := MeshInstance3D.new()
        child.mesh = decode_mesh(raw,offset)
        child.material_override = mat
        child.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
        group.add_child(child)
        offset += size

func sync_origin():
    var offset := Vector2(origin.x,origin.z)
    offset -= (offset/65536.0).round()*65536.0
    RenderingServer.global_shader_parameter_set("origin_offset",offset)
    var phases := Vector4()
    for i in 4:
        var w: Vector4 = sea.get_shader_parameter(["wave_a","wave_b","wave_c","wave_d"][i])
        phases[i] = fmod(TAU/w.w*Vector2(w.x,w.y).normalized().dot(Vector2(origin.x,origin.z)),TAU)
    sea.set_shader_parameter("wave_phase",phases)

# Follow the same 4096 m origin grid and 3072 m threshold as WorldManager.
func shift_origin():
    var offset := camera.position.snapped(Vector3(4096,1,4096))
    offset.y = 0
    origin += offset
    last_camera -= offset
    for node in get_children():
        if node is Node3D and node != day and node != day.sun:
            node.position -= offset
    var rect: Vector4 = sea.get_shader_parameter("heightfield_rect")
    rect.x -= offset.x
    rect.y -= offset.z
    sea.set_shader_parameter("heightfield_rect",rect)
    sync_origin()

func set_quality(mode: int):
    # Independent GPU controls. Keep the terrain seed, meshes and source textures.
    get_viewport().scaling_3d_scale = [0.9,0.75,0.6][mode]
    get_viewport().msaa_3d = Viewport.MSAA_4X if mode == 0 else Viewport.MSAA_DISABLED
    day.env.glow_enabled = mode == 0
    day.sun.shadow_enabled = mode != 2
    day.sun.directional_shadow_max_distance = 90 if mode == 0 else 28
    day.sun.directional_shadow_mode = DirectionalLight3D.SHADOW_PARALLEL_2_SPLITS if mode == 0 else DirectionalLight3D.SHADOW_ORTHOGONAL
    RenderingServer.directional_shadow_atlas_set_size(4096 if mode == 0 else 1024,true)

func receive(m):
    match m.type:
        "quality":
            set_quality(int(m.mode))
        "time":
            day.hour = m.minute / 60.0
            day.paused = m.paused
        "clear":
            get_viewport().disable_3d = true
            for child in tiles.values(): child.queue_free()
            for child in get_children():
                if (child is MeshInstance3D or child is MultiMeshInstance3D) and child not in [grid,ring,ocean_floor]: child.queue_free()
            tiles.clear()
            tile_materials.clear()
            loaded = false
        "view":
            origin = Vector3(round(m.x/4096.0)*4096,0,-round(m.z/4096.0)*4096)
            camera.position = Vector3(m.x,m.y,-m.z)-origin
            last_camera = camera.position
            camera.rotation_degrees = Vector3(1.5,18,0)
            sync_origin()
            terrain.set_shader_parameter("h_scale",[1.0,3.0,90.0][int(m.scale)])
            terrain.set_shader_parameter("v_scale",[1.0,3.0,28.0][int(m.scale)])
            terrain.set_shader_parameter("coast_scale",[1.0,3.0,3.0][int(m.scale)])
            terrain.set_shader_parameter("beach_grass_blend",m.blend)
            loaded = true
        "tile":
            var raw := JavaScriptBridge.js_buffer_to_packed_byte_array(m.data)
            var material: ShaderMaterial = tile_materials.get(m.morph)
            if not material:
                material = terrain.duplicate() as ShaderMaterial
                material.set_shader_parameter("morph_range",Vector2(m.morph*0.55,m.morph*0.97))
                if tile_materials.size() >= 512: tile_materials.clear()
                tile_materials[m.morph] = material
            var tile := instance(decode_mesh(raw,8),material)
            tile.position = Vector3(m.x,0,-m.z)-origin
            if m.size <= 64: tile.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_ON
            tiles[m.id] = tile
        "remove":
            if tiles.has(m.id):
                tiles[m.id].queue_free()
                tiles.erase(m.id)
        "depths":
            var raw := JavaScriptBridge.js_buffer_to_packed_byte_array(m.data)
            var image := Image.create_from_data(512,512,false,Image.FORMAT_RF,raw)
            image.flip_y()
            image.convert(Image.FORMAT_RH)
            var extent: float = m.cell*512
            if not height_map:
                height_map = ImageTexture.create_from_image(image)
                sea.set_shader_parameter("heightfield",height_map)
            else:
                height_map.update(image)
            sea.set_shader_parameter("heightfield_rect", Vector4(m.x-origin.x-extent/2,-m.z-origin.z-extent/2,extent,extent))
        "nature":
            add_nature(m)
        "plants":
            var raw := JavaScriptBridge.js_buffer_to_packed_byte_array(m.data)
            var patch: MultiMeshInstance3D = tiles.get(m.id)
            if not patch:
                patch = MultiMeshInstance3D.new()
                patch.position = Vector3(m.x,0,-m.z)-origin
                patch.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_ON if m.shadow else GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
                add_child(patch)
                tiles[m.id] = patch
            var count := int(raw.size()/64)
            var instances := patch.multimesh
            if not instances:
                instances = MultiMesh.new()
                instances.transform_format = MultiMesh.TRANSFORM_3D
                instances.use_custom_data = true
                if not plant_meshes.has(m.file): plant_meshes[m.file] = load(m.file)
                instances.mesh = plant_meshes[m.file]
                patch.multimesh = instances
            if instances.instance_count != count: instances.instance_count = count
            instances.buffer = raw.to_float32_array()
        "water":
            var raw := JavaScriptBridge.js_buffer_to_packed_byte_array(m.data)
            var node := instance(decode_mesh(raw,0),mist if m.kind == 2 else river)
            node.position = Vector3(m.x,0,-m.z)-origin
            node.visibility_range_end = [5500.0,60000.0,12000.0][int(m.kind)]
            node.visibility_range_begin = 5500 if m.kind == 1 else 0
            node.extra_cull_margin = 200 if m.kind == 2 else 30
        "ready":
            expected_tiles = m.count
        "complete":
            get_viewport().disable_3d = false
            if minute < 0: day.advance(0.0,camera)
            bridge.rendered(expected_tiles)
            bridge.idle()

func _process(delta):
    if not bridge: return
    # Yield between mesh uploads, particularly on a running scene.
    var deadline := Time.get_ticks_usec() + (12000 if get_viewport().disable_3d else 2000)
    while Time.get_ticks_usec() < deadline:
        var message = bridge.next()
        if not message: break
        receive(message)
    if not loaded or get_viewport().disable_3d: return
    var movement := Vector3(Input.get_axis("ui_left","ui_right"),0,Input.get_axis("ui_up","ui_down"))
    if Input.is_physical_key_pressed(KEY_W): movement.z = -1
    if Input.is_physical_key_pressed(KEY_S): movement.z = 1
    if Input.is_physical_key_pressed(KEY_A): movement.x = -1
    if Input.is_physical_key_pressed(KEY_D): movement.x = 1
    if Input.is_physical_key_pressed(KEY_SPACE): movement.y = 1
    if Input.is_physical_key_pressed(KEY_C): movement.y = -1
    if Time.get_ticks_msec() >= fps_time:
        bridge.frameRate(Engine.get_frames_per_second())
        fps_time = Time.get_ticks_msec()+1000
    var held := int(bridge.buttons)
    if held != controls:
        controls = held
        touch_move = Vector3(int(bool(held&2))-int(bool(held&1)),int(bool(held&16))-int(bool(held&32)),int(bool(held&8))-int(bool(held&4)))
    movement += touch_move
    var speed := (110.0 if Input.is_key_pressed(KEY_SHIFT) else 35.0)*(1.0+maxf(camera.position.y,0)*0.025)
    camera.position += camera.basis*movement.normalized()*speed*minf(delta,0.1)
    if absf(camera.position.x)>3072 or absf(camera.position.z)>3072: shift_origin()
    if camera.position.distance_to(last_camera) > 24:
        var pos := camera.position+origin
        if bridge.move(pos.x,pos.y,-pos.z): last_camera = camera.position
    day.advance(delta,camera)
    var current := floori(day.hour*60.0)
    if current != minute:
        minute = current
        bridge.showTime(minute)
    grid.position = Vector3(camera.position.x,0,camera.position.z).snapped(Vector3(2,1,2))
    ring.position = grid.position
    ocean_floor.position.x = camera.position.x
    ocean_floor.position.z = camera.position.z

func _unhandled_input(event):
    if event is InputEventScreenDrag or (event is InputEventMouseMotion and event.button_mask):
        camera.rotation_degrees.y -= event.relative.x*0.2
        camera.rotation_degrees.x = clampf(camera.rotation_degrees.x-event.relative.y*0.2,-89,89)
