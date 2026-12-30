extends Node3D
# Same frame layout as BakeResources.BakeDay. Only lighting is tabulated.
# Terrain geometry, water and plant placement are computed in the browser.
const WIDTH := 62
const N := 32
const SLICE := N * N * 3
var frames: PackedFloat32Array
var grades := []
var graded := []
var lut: ImageTexture3D
var last_grade := Vector3(-1,-1,-1)
var rate: int
var hour := 9.5
var paused := false
var previous := -1.0
var env: Environment
var sun: DirectionalLight3D
var water: Array
var solar: MeshInstance3D
var lunar: MeshInstance3D
var toward := Vector3.ZERO
var moon := Vector3.ZERO
var last_sky := Vector3.ZERO

func setup(environment: Environment, light: DirectionalLight3D, materials: Array):
    env = environment
    sun = light
    water = materials
    var file := FileAccess.open("res://v162/day.bin",FileAccess.READ)
    for i in file.get_32():
        graded.append(file.get_8() != 0)
        grades.append(file.get_buffer(N * SLICE))
    rate = file.get_32()
    frames = file.get_buffer(file.get_length()-file.get_position()).to_float32_array()
    assert(frames.size() == WIDTH * rate * 24)
    solar = disc(0.35)
    lunar = disc(0.5)
    apply()

func disc(halo: float) -> MeshInstance3D:
    var node := MeshInstance3D.new()
    var material := ShaderMaterial.new()
    material.shader = preload("res://addons/terraforge/game/shaders/sun_disc.gdshader")
    material.set_shader_parameter("halo",halo)
    node.mesh = QuadMesh.new()
    node.material_override = material
    node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
    node.extra_cull_margin = 16384
    add_child(node)
    return node

func set_disc(node: MeshInstance3D, strength: float, color: Vector3):
    node.visible = strength > 0.01
    node.material_override.set_shader_parameter("strength",strength)
    node.material_override.set_shader_parameter("disc_color",color)

func update_grade(a: int, b: int, t: float):
    if not ((graded[a] and t < 0.999) or (graded[b] and t > 0.001)):
        env.adjustment_color_correction = null
        return
    if last_grade.x == a and last_grade.y == b and absf(last_grade.z-t) < 1.0/48:
        env.adjustment_color_correction = lut
        return
    var left: PackedByteArray = grades[a]
    var right: PackedByteArray = grades[b]
    var slices: Array[Image] = []
    for z in N:
        var pixels := left.slice(z*SLICE,(z+1)*SLICE)
        for i in SLICE:
            pixels[i] = int(lerpf(pixels[i],right[z*SLICE+i],t)+0.5)
        slices.append(Image.create_from_data(N,N,false,Image.FORMAT_RGB8,pixels))
    if not lut:
        lut = ImageTexture3D.new()
        lut.create(Image.FORMAT_RGB8,N,N,N,false,slices)
    else:
        lut.update(slices)
    last_grade = Vector3(a,b,t)
    env.adjustment_color_correction = lut

func vec(frame: PackedFloat32Array, i: int) -> Vector3:
    return Vector3(frame[i],frame[i+1],frame[i+2])

func rgb(frame: PackedFloat32Array, i: int) -> Color:
    return Color(frame[i],frame[i+1],frame[i+2])

func apply():
    var index := floori(hour*rate) % (rate*24)
    var a := index*WIDTH
    var b := (a+WIDTH) % frames.size()
    var t := fposmod(hour*rate,1)
    var f := frames.slice(a,a+WIDTH)
    # The light switches to the moon at sunset. Do not mix opposite vectors.
    var handover := vec(frames,a).dot(vec(frames,b)) < 0.0
    var new_grade := frames[a+59] != frames[b+59]
    for i in WIDTH:
        if handover and i < 7 or new_grade and i >= 59: continue
        f[i] = lerpf(f[i],frames[b+i],t)
    var direction := vec(f,0).normalized()
    sun.basis = Basis.looking_at(direction,Vector3.UP)
    sun.light_color = rgb(f,3)
    sun.light_energy = f[6]
    RenderingServer.global_shader_parameter_set("canopy_sun",-direction)
    env.tonemap_exposure = f[7]
    env.tonemap_white = f[8]
    env.adjustment_saturation = f[9]
    env.adjustment_contrast = f[10]
    env.adjustment_brightness = f[11]
    env.ambient_light_energy = f[12]
    env.glow_intensity = f[13]
    env.glow_bloom = f[14]
    env.fog_light_color = rgb(f,15)
    env.fog_depth_begin = f[18]
    env.fog_depth_end = f[19]
    env.fog_density = f[20]
    env.fog_aerial_perspective = f[21]
    env.fog_sun_scatter = f[22]
    toward = vec(f,23).normalized()
    moon = vec(f,55).normalized()
    # Leave the renderer time to refresh the sky's ambient radiance.
    if last_sky.dot(toward) < 0.99985 or absf(hour-previous) > 0.05:
        last_sky = toward
        var sky := env.sky.sky_material as ShaderMaterial
        sky.set_shader_parameter("sun_dir",toward)
        sky.set_shader_parameter("sun_color",sun.light_color)
        sky.set_shader_parameter("zenith_color",rgb(f,26))
        sky.set_shader_parameter("horizon_color",rgb(f,29))
        sky.set_shader_parameter("ground_color",rgb(f,32))
        sky.set_shader_parameter("sun_glow_color",rgb(f,35))
        sky.set_shader_parameter("sun_glow",f[38])
        sky.set_shader_parameter("cloud_coverage",f[39])
        sky.set_shader_parameter("cloud_light",rgb(f,40))
        sky.set_shader_parameter("cloud_shade",rgb(f,43))
        sky.set_shader_parameter("stars",f[46])
        sky.set_shader_parameter("sunset",f[47])
        sky.set_shader_parameter("sunset_color",rgb(f,48))
    for material in water:
        material.set_shader_parameter("sky_zenith",rgb(f,26))
        material.set_shader_parameter("sky_horizon",rgb(f,29))
    set_disc(solar,f[51],vec(f,52))
    set_disc(lunar,f[58],Vector3(0.86,0.9,1))
    update_grade(int(f[59]),int(f[60]),f[61])
    previous = hour

func advance(delta: float, camera: Camera3D):
    if not paused:
        hour = fposmod(hour + delta / (30.0 if hour >= 20 or hour < 4.5 else 60.0),24.0)
    if hour != previous: apply()
    var d := camera.far * 0.9
    solar.position = camera.position + toward * d
    lunar.position = camera.position + moon * d
    solar.scale = Vector3.ONE * (4*d*tan(0.0346))
    lunar.scale = Vector3.ONE * (4*d*tan(0.026))
