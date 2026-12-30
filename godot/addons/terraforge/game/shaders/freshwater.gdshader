// Rivers, waterfalls and lakes (same art direction as the ocean shader: clear turquoise water,
// Fresnel sky reflection, sun glints, cloud shadows).
//  * Rivers (COLOR.a = 1): ripples and foam scroll down the river at one constant speed; foam grows with the
//    slope; rapids where it steepens; steep sections turn into waterfalls (white falling streaks);
//    plunge-pool foam below. Banks fade softly, distant small rivers fade out (sub-pixel).
//  * Lakes (COLOR.a = 0): calm surface, colour and opacity from the depth (COLOR.b = depth / 30 m).
//  * Plunge pools (COLOR.a = 1, COLOR.b = 0.5): churning white water spreading out from the foot of a fall
//    (UV = metres from the foot, UV2 = (radius, distance to the rim), COLOR.g = foam).
//  * The rivers' current (v146, CUSTOM1, HydroMesh.Currents; zero on lakes and pools): r the foam the water carries
//    down from the falls, rapids, riffles and confluences above; g the bend's skew (0.5 none: the deep, fast thread
//    swings to the outer bank); b, a the line where a tributary's water meets the river's (across, -1..1 over the
//    water, and how marked).
// The ribbons get a view-ray depth bias with distance so coarse terrain LODs never cover them.
shader_type spatial;
render_mode blend_mix, depth_draw_never, cull_disabled, diffuse_lambert, specular_disabled;

group_uniforms colors;
uniform vec4 shallow_color : source_color = vec4(0.16, 0.50, 0.47, 1.0);
uniform vec4 deep_color : source_color = vec4(0.03, 0.18, 0.23, 1.0);
uniform vec4 lake_shallow_color : source_color = vec4(0.16, 0.56, 0.58, 1.0);
uniform vec4 lake_deep_color : source_color = vec4(0.02, 0.15, 0.24, 1.0);
uniform vec4 foam_color : source_color = vec4(1.0, 1.0, 1.0, 1.0);
uniform vec4 sky_zenith : source_color = vec4(0.40, 0.66, 0.96, 1.0);
uniform vec4 sky_horizon : source_color = vec4(0.62, 0.82, 1.0, 1.0);

group_uniforms flow;
// Mean speed. Near the camera the current varies (fastest mid-stream, slow along the banks, faster down steep
// reaches): the pattern is advected in two phases that take turns (flow-map style), since a speed varying from
// place to place with a plain TIME * speed scroll shears the texture more and more over time.
uniform float flow_speed = 1.3;        // m/s
uniform float living = 1.0;            // 1: varying current + bank foam near the camera (0: one speed, for A/B)
uniform float current_on = 1.0;        // 1: the rivers' current of v146 (CUSTOM1); 0: as before, for A/B (TD_GEN=sanscourant)
uniform float fall_speed = 7.0;        // m/s: streaks of a falling curtain (one speed: no shearing over time)
// The curtains (v147, the player: « on peut pas utiliser le shader de waterfall ? »): 1, drawn like CaptainProton42's
// GodotWaterfallShader (MIT): Worley cells drawn out down the fall, brighter edges, a ramp of the water's colours;
// 0, the streaks of foam before (TD_GEN=rideauancien). Its second camera (objects cutting the fall) is left out.
uniform float fall_style = 1.0;
uniform float ripple_strength = 0.35;

group_uniforms lighting;
uniform float sun_diffuse = 0.25;
uniform float specular_strength = 1.4;
uniform float shininess = 300.0;
uniform float reflection_strength = 0.45;

group_uniforms trial;
// The river trial (v124, WorldManager.SetBlendworksTrial): clear water, the bed seen through the shallows, dark pools.
uniform float trial_clear = 0.0;
uniform vec4 clear_shallow : source_color = vec4(0.30, 0.62, 0.56, 1.0);   // light scattered back by a thin layer
uniform vec4 clear_deep : source_color = vec4(0.02, 0.17, 0.19, 1.0);      // and by deep water

group_uniforms textures;
uniform sampler2D wave_texture : filter_linear_mipmap, repeat_enable;
uniform sampler2D foam_texture : filter_linear_mipmap, repeat_enable;
uniform sampler2D worley_texture : filter_linear_mipmap, repeat_enable;   // R: Worley cells, G: finer ones (NoiseTextures)
uniform sampler2D lattice_noise : filter_linear, repeat_enable;
uniform float cloud_shadow_strength : hint_range(0.0, 1.0) = 0.45;
uniform float cloud_shadow_scale = 0.0078125;
uniform vec2 cloud_wind = vec2(0.035, 0.015);
uniform float curvature_radius = 6371000.0;

varying vec3 v_world;
global uniform vec2 origin_offset;   // the floating origin modulo 65536 m (see terrain_common): patterns only
varying vec4 v_flow;     // slope, foam, depth, river flag
varying vec4 v_cur;      // the current: carried foam, bend skew, confluence line (across, strength)
varying vec2 v_uv;
varying float v_width;
varying float v_to_end;
varying vec3 v_nrm;
varying float v_foam;
varying float v_cloud;

float cloud_noise_cell(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	i = mod(i, 512.0);
	return textureLod(lattice_noise, (i + f + 0.5) / 512.0, 0.0).a;
}

void vertex() {
	vec3 wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	float dist = length(wp - CAMERA_POSITION_WORLD);
	// Depth bias without visible displacement: pull the vertex toward the camera along the view ray,
	// so coarse distant terrain LODs never hide the water while it stays exactly where it is on screen.
	// Small: a strong bias draws the water over its banks (square lake cells, pencil-like rivers).
	float pull = COLOR.a > 0.5 ? clamp((dist - 60.0) * 0.015, 0.0, 12.0) : clamp((dist - 300.0) * 0.002, 0.0, 4.0);
	// (coarse terrain LODs at 8-16 m spacing cannot hold a 5 m channel: the bias keeps the water visible)
	VERTEX += (CAMERA_POSITION_WORLD - wp) / max(dist, 1.0) * pull;
	if (curvature_radius > 0.0) {
		vec2 d = wp.xz - CAMERA_POSITION_WORLD.xz;
		VERTEX.y -= dot(d, d) / (2.0 * curvature_radius);
	}
	v_world = wp;
	v_flow = COLOR;
	v_cur = CUSTOM1;
	v_uv = UV;
	v_width = max(UV2.x, 1.0);
	v_to_end = UV2.y;
	v_nrm = (MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz;
}

void fragment() {
	float dist = length(v_world - CAMERA_POSITION_WORLD);
	bool river = v_flow.a > 0.5;
	vec3 n = vec3(0.0, 1.0, 0.0);
	vec3 water;
	float alpha;
	float foam = 0.0;

	bool pool = river && abs(v_flow.z - 0.5) < 0.15;
	if (pool) {
		// Plunge pool: white water boiling out from where the curtain lands. Two flow phases blended
		// (flow-map style), so the radial motion never shears however long the game runs.
		vec2 q = v_uv;
		vec2 dir = q / max(length(q), 0.5);
		float ph0 = fract(TIME * 0.32), ph1 = fract(TIME * 0.32 + 0.5);
		float w0 = 1.0 - abs(2.0 * ph0 - 1.0);
		vec2 flow = dir * 5.0;
		float fa = texture(foam_texture, (q - flow * ph0) * 0.11).r * 0.7 + texture(foam_texture, (q - flow * ph0) * 0.29 + vec2(0.3, 0.7)).r * 0.5;
		float fb = texture(foam_texture, (q - flow * ph1) * 0.11 + vec2(0.5, 0.2)).r * 0.7 + texture(foam_texture, (q - flow * ph1) * 0.29 + vec2(0.8, 0.1)).r * 0.5;
		float pattern = clamp(mix(fb, fa, w0), 0.0, 1.0);
		float amount = v_flow.y;
		foam = smoothstep(1.0 - amount * 0.8, 1.15 - amount * 0.5, pattern) * amount;
		foam = max(foam, smoothstep(0.75, 1.0, amount) * 0.8);
		foam *= 1.0 - smoothstep(300.0, 1500.0, dist) * 0.5;
		vec2 s0 = texture(wave_texture, (q - flow * ph0) * 0.09).rg * 2.0 - 1.0;
		vec2 s1 = texture(wave_texture, (q - flow * ph1) * 0.09 + vec2(0.4, 0.6)).rg * 2.0 - 1.0;
		vec2 s = mix(s1, s0, w0);
		float rip = 0.6 * (1.0 - smoothstep(150.0, 900.0, dist));
		water = mix(shallow_color.rgb, deep_color.rgb, 0.6);
		float rim = smoothstep(0.0, 1.5, v_to_end);
		alpha = 0.88 * rim;
		foam *= rim;
		n = normalize(vec3(-s.x * rip, 1.0, -s.y * rip));
	} else if (river) {
		float slope = v_flow.x * 1.5;
		float across = v_uv.x;
		// oxbow lakes: almost no current (COLOR.b 1; the river trial writes its depth's factor k below, 0.02 + 0.15 k)
		float still = step(0.7, v_flow.z);
		bool clear = trial_clear > 0.5 && still < 0.5;
		float dk = clear ? clamp((v_flow.z - 0.02) / 0.15, 0.3, 2.0) : 1.0;   // (RiverForm: 0.5 over a riffle, 1.5 in a pool)
		float rif = clear ? clamp((1.0 - dk) * 2.2, 0.0, 1.0) : 0.0;
		// Capped: at low frame rates a fast scroll aliases and the water seems to flow upstream.
		float speed = flow_speed * (1.0 - 0.93 * still);   // still: oxbow lakes (constant along the line)
		// Waterfall only on near-vertical drops; steep torrents stay water with rapids.
		float fall = smoothstep(0.75, 1.3, slope);
		// Flow-aligned coordinates (m): x across the river, y along it.
		vec2 fuv = vec2((across - 0.5) * v_width, v_uv.y);
		// Depth across the bed: deeper in the middle, clear at the banks.
		float profile = 1.0 - pow(abs(across * 2.0 - 1.0), 2.0);
		// Where the water meets its banks (used below by the soft banks, and by the clear water's depth).
		vec2 wq = vec2(v_world.x + origin_offset.x, -(v_world.z + origin_offset.y));
		float bw = cloud_noise_cell(wq / 8.0) * 0.65 + cloud_noise_cell(wq / 4.0 + vec2(37.0, 11.0)) * 0.35;
		float rh = max(v_width * 0.725, 1.75);   // = HydroMesh: never reached by the bed's widest wobble (1.35 x half)
		// (= Hydrology.WobbledHalf: at most -1.5 to +2.1 m at that scale, wide rivers wander at 32 and 16 m too, by up to
		// 12% and 6% of their half width; at +-30% a river 150 m wide was a lace of water and land along its margin, v73)
		float hw = 0.5 * v_width;
		float hh = hw + (0.6 * bw - 0.25) * min(hw, 6.0);
		if (hw > 6.0) hh += ((cloud_noise_cell(wq / 32.0 + vec2(71.0, 23.0)) - 0.5) * 2.0 * min(0.12 * hw, 8.0)
		                   + (cloud_noise_cell(wq / 16.0 + vec2(13.0, 57.0)) - 0.5) * 2.0 * min(0.06 * hw, 4.0)) * smoothstep(6.0, 20.0, hw);
		float edge = max(hh, 1.6) / (2.0 * rh);
		float edgeW = edge;
		// Bends (v146): the fast, deep thread swings to the outer bank, the inner bank shoals; same depth and speed as
		// before on a straight reach (the profile only leans)
		float skew = (v_cur.g * 2.0 - 1.0) * current_on;
		float xs = (across - 0.5) / max(edge, 0.05);   // -1..1 from bank to bank
		float lean = (1.0 + skew * clamp(xs, -1.0, 1.0)) / (1.0 + 0.2 * abs(skew));
		profile *= lean;
		float off = abs(across - 0.5);
		float aa = fwidth(off) * 1.2 + 0.004;
		// Living current near the camera (two phases of 3 s taking turns), one plain scroll further away.
		bool lively = living > 0.5 && dist < 450.0;
		float local = speed * (0.25 + 0.75 * profile) * (1.0 + 2.0 * clamp(slope, 0.0, 0.6)) * pow(dk, -0.7);
		local = mix(speed, local, 1.0 - smoothstep(300.0, 450.0, dist));
		const float T = 3.0;
		float ph0 = fract(TIME / T), ph1 = fract(TIME / T + 0.5);
		float w0 = 1.0 - abs(2.0 * ph0 - 1.0);   // phase 0 at full weight mid-cycle, gone as it restarts
		float d0 = local * T * ph0, d1 = local * T * ph1;
		vec2 s;
		if (lively) {
			vec2 s0 = texture(wave_texture, vec2(fuv.x, fuv.y - d0) * 0.09).rg * 2.0 - 1.0;
			s0 += texture(wave_texture, vec2(fuv.x, fuv.y - d0 * 1.3) * 0.2 + vec2(0.37, 0.0)).rg * 2.0 - 1.0;
			vec2 s1 = texture(wave_texture, vec2(fuv.x, fuv.y - d1) * 0.09 + vec2(0.53, 0.21)).rg * 2.0 - 1.0;
			s1 += texture(wave_texture, vec2(fuv.x, fuv.y - d1 * 1.3) * 0.2 + vec2(0.87, 0.44)).rg * 2.0 - 1.0;
			s = mix(s1, s0, w0) * 1.25;   // (the blend of two patterns is a little flatter)
		} else {
			s = texture(wave_texture, vec2(fuv.x, fuv.y - TIME * speed) * 0.09).rg * 2.0 - 1.0;
			s += texture(wave_texture, vec2(fuv.x, fuv.y - TIME * speed * 1.3) * 0.2 + vec2(0.37, 0.0)).rg * 2.0 - 1.0;
		}
		float rip = ripple_strength * (1.0 + slope * 2.0) * (1.0 - smoothstep(150.0, 900.0, dist));
		// Wide but shallow near the sea (estuaries): light, sandy-turquoise water, not a dark slab.
		float depth_t = clamp(profile * (0.35 + v_width / 90.0), 0.0, 1.0) * mix(0.25, 1.0, smoothstep(0.3, 4.0, v_world.y));
		water = mix(shallow_color.rgb, deep_color.rgb, depth_t);
		// Estuaries (last metres above the sea): lagoon turquoise instead of a dull grey-brown.
		water = mix(water, vec3(0.16, 0.66, 0.74), (1.0 - smoothstep(0.3, 3.0, v_world.y)) * 0.85);   // = sea shallow colour
		alpha = mix(0.58, 0.94, depth_t);   // (the smooth bed showed through the shallows like a flat floor)
		water = mix(water, mix(lake_shallow_color.rgb, lake_deep_color.rgb, 0.45) * vec3(0.9, 1.0, 0.85), still * 0.7);
		// The river trial (v124): clear water. Its depth is the bed's own (Hydrology: 0.5 m + 0.09 x the half width at the
		// thalweg, times the RiverForm factor), falling to nothing at the water's edge; the light crosses it down to the
		// bed and back up (Beer-Lambert, a longer path seen low, refracted: Snell, n 1.33). The bed shows through the
		// shallows, a pool is dark green-blue, the water fades into its banks instead of stopping on them.
		if (clear) {
			float pe = clamp((1.0 - (off / edge) * (off / edge)) * lean, 0.0, 1.0);
			float depth_m = (0.5 + 0.045 * v_width) * dk * pow(pe, 0.75) * mix(0.35, 1.0, smoothstep(0.3, 4.0, v_world.y));
			vec3 vd = normalize(CAMERA_POSITION_WORLD - v_world);
			float mu = sqrt(max(1.0 - (1.0 - vd.y * vd.y) / 1.77, 0.0));
			float absorb = 1.0 - exp(-depth_m * (1.0 + 1.0 / max(mu, 0.3)) / 1.6);
			water = mix(clear_shallow.rgb, clear_deep.rgb, absorb);
			water = mix(water, vec3(0.16, 0.66, 0.74), (1.0 - smoothstep(0.3, 3.0, v_world.y)) * 0.6);   // (estuaries)
			alpha = mix(0.12, 0.92, absorb);
			rip *= 1.0 + 1.3 * rif;   // (the surface broken over a riffle's stones)
		}
		// Foam: rapids, plunge pools, waterfalls (long streaks falling fast).
		float pattern;
		if (lively) {
			float p0 = texture(foam_texture, vec2(fuv.x * 0.09, (fuv.y - d0 * 1.2) * 0.09)).r * 0.7
			         + texture(foam_texture, vec2(fuv.x, fuv.y - d0 * 1.3) * 0.16 + vec2(0.5, 0.0)).r * 0.5;
			float p1 = texture(foam_texture, vec2(fuv.x * 0.09, (fuv.y - d1 * 1.2) * 0.09) + vec2(0.31, 0.67)).r * 0.7
			         + texture(foam_texture, vec2(fuv.x, fuv.y - d1 * 1.3) * 0.16 + vec2(0.13, 0.42)).r * 0.5;
			pattern = clamp(mix(p1, p0, w0), 0.0, 1.0);
		} else {
			float f1 = texture(foam_texture, vec2(fuv.x * 0.09, (fuv.y - TIME * speed * 1.2) * 0.09)).r;
			float f2 = texture(foam_texture, vec2(fuv.x, fuv.y - TIME * speed * 1.3) * 0.16 + vec2(0.5, 0.0)).r;
			pattern = clamp(f1 * 0.7 + f2 * 0.5, 0.0, 1.0);
		}
		float rapids = clamp(v_flow.y * 0.5 + smoothstep(0.08, 0.5, slope) * 0.35, 0.0, 0.7) * (1.0 - still);
		foam = smoothstep(1.0 - rapids * 0.6, 1.2 - rapids * 0.4, pattern) * rapids;
		foam = max(foam, rif * smoothstep(0.6, 0.88, pattern) * 0.5);   // (the trial: white flecks where a riffle breaks)
		// Foam carried by the current (v146): patches and streaks drawn out along the flow, drifting at the surface's
		// speed, thinning out downstream of where the water churned; the surface water gathers them over the deep
		// thread, on the outer bank's side in a bend. Below a confluence, a broken line of foam where the two waters meet.
		float drift = v_cur.r * current_on, shearA = v_cur.a * current_on;
		if (drift > 0.02 || shearA > 0.02) {
			float dq;
			if (lively) {
				float q0 = texture(foam_texture, vec2(fuv.x * 0.12, (fuv.y - d0) * 0.03) + vec2(0.71, 0.17)).r;
				float q1 = texture(foam_texture, vec2(fuv.x * 0.12, (fuv.y - d1) * 0.03) + vec2(0.23, 0.61)).r;
				dq = mix(q1, q0, w0);
			} else {
				dq = texture(foam_texture, vec2(fuv.x * 0.12, (fuv.y - TIME * speed) * 0.03) + vec2(0.71, 0.17)).r;
			}
			// (the lines wander across and the foam comes and goes along the river: never a ruled line of dashes)
			float wander = 0.16 * sin(fuv.y * 0.047 + 1.3) + 0.09 * sin(fuv.y * 0.131 + 4.1);
			float patchy = 0.65 + 0.35 * sin(fuv.y * 0.019 + 2.0) * sin(fuv.y * 0.053 + 0.7);
			float gather = exp(-pow((xs - clamp(skew * 1.3, -0.7, 0.7) - wander) / 0.35, 2.0));
			float cov = drift * (0.3 + 0.7 * gather) * patchy * (1.0 - still);
			foam = max(foam, smoothstep(0.92 - cov * 0.5, 1.05 - cov * 0.4, dq * 0.8 + pattern * 0.35) * min(cov * 1.5, 0.85));
			float shearX = v_cur.b * 2.0 - 1.0 + 0.5 * wander;
			float wl = 0.07 + 0.2 * (1.0 - shearA);
			float sl = exp(-pow((xs - shearX) / wl, 2.0)) * shearA;
			foam = max(foam, sl * smoothstep(0.38, 0.7, dq * 0.7 + pattern * 0.4) * 0.8);
		}
		// Steep reaches: the water breaks over a ledge every few metres (a run of small drops, fixed in place, broken
		// along their length), not a smooth slide of white water.
		float steep = smoothstep(0.1, 0.28, slope) * (1.0 - fall) * (1.0 - still);
		// (the clear water: no still ledges at all, white water carried by the current over the whole steep reach: the
		// fixed bands stayed visible as white lines across the torrents, the player's « lignes blanches fixes », v126)
		if (clear && steep > 0.0) foam = max(foam, steep * 0.55 * smoothstep(0.45, 0.85, pattern));
		else if (steep > 0.0) {
			float sp = mix(10.0, 5.0, smoothstep(0.2, 0.8, slope));
			float jit = texture(foam_texture, vec2(fuv.x * 0.04 + 0.13, fuv.y * 0.011)).r;
			float lp0 = fuv.y / sp + jit * 1.6;
			// each ledge bowed and leaning its own way, a third of them missing: rocks, not a ruled staircase
			float c0 = floor(lp0);
			float ph = lp0 + 0.22 * sin(fuv.x * 0.4 + c0 * 2.3) + 0.12 * sin(fuv.x * 1.1 + c0 * 5.1);
			float cell = floor(ph), fr = fract(ph);
			float present = step(0.33, fract(sin(cell * 12.9898 + 3.7) * 43758.5453));
			// calmer water above each ledge (a small pool), white where it breaks over it
			float pool = smoothstep(0.05, 0.25, fr) * (1.0 - smoothstep(0.55, 0.75, fr));
			foam *= 1.0 - 0.55 * steep * pool * present;
			float ledge = smoothstep(0.78, 0.95, fr) * (1.0 - smoothstep(0.95, 1.0, fr));
			float broken = smoothstep(0.22, 0.48, texture(foam_texture, vec2(fuv.x * 0.22 + cell * 0.37, cell * 0.113)).r);
			float churn = 0.75 + 0.25 * pattern;
			foam = max(foam, steep * ledge * broken * churn * present);
		}
		// Far away the foam pattern averages to white: keep distant torrents mostly blue.
		foam *= 1.0 - smoothstep(250.0, 1500.0, dist) * 0.6;
		if (fall > 0.01 && fall_style > 0.5) {
			// Falling water as in the waterfall shader: its Worley cells drawn out about 7 times down the fall, about
			// 3 m across and 20 m long here: ropes of white aerated water in their middles, glassy gaps where two meet; a
			// finer layer falling faster over them; brighter at the curtain's edges, where it thins and breaks up; then a
			// ramp of the water's colours, glassy blue in the gaps to white.
			float c1 = texture(worley_texture, vec2(fuv.x * 0.045, (fuv.y - TIME * fall_speed) * 0.0062)).r;
			float c2 = texture(worley_texture, vec2(fuv.x * 0.1 + 0.31, (fuv.y - TIME * fall_speed * 1.3) * 0.013)).g;
			float value = clamp(1.05 - 1.35 * c1 + 0.35 * (0.45 - c2) + 0.45 * smoothstep(edge * 0.65, edge, off), 0.0, 1.0);
			vec3 ramp = value < 0.55 ? mix(vec3(0.15, 0.40, 0.48), vec3(0.60, 0.83, 0.88), value / 0.55)
			                         : mix(vec3(0.60, 0.83, 0.88), vec3(0.97, 0.99, 1.0), (value - 0.55) / 0.45);
			water = mix(water, ramp, fall);
			foam = max(foam, fall * smoothstep(0.6, 0.95, value) * 0.85);
			alpha = max(alpha, fall * mix(0.72, 0.97, value));
		} else if (fall > 0.01) {
			// Falling water: vertical streaks of white water over glassy blue, fast (only where the water falls: not read
			// over the rest of the river, v147).
			float streak = texture(foam_texture, vec2(fuv.x * 0.18, (fuv.y - TIME * fall_speed) * 0.03)).r;
			float streak2 = texture(foam_texture, vec2(fuv.x * 0.41 + 0.2, (fuv.y - TIME * fall_speed * 1.15) * 0.05)).r;
			float falling = smoothstep(0.35, 0.85, streak * 0.65 + streak2 * 0.5);
			foam = max(foam, fall * mix(0.08, 0.95, falling * falling));
			water = mix(water, vec3(0.55, 0.78, 0.85), fall * 0.5);
			alpha = max(alpha, fall * 0.85);
		}
		// Wide falls break into strands over the rocks of the lip (one even sheet looked cut by hand).
		if (fall > 0.01) {
			float strands = texture(foam_texture, vec2(fuv.x * 0.09 + 0.17, 0.37)).r * 0.6
			              + texture(foam_texture, vec2(fuv.x * 0.27 + 0.61, 0.11)).r * 0.4;
			float keep = mix(1.0, smoothstep(0.3, 0.42, strands), fall * smoothstep(5.0, 12.0, v_width));
			alpha *= keep;
			foam *= keep;
		}
		// Soft banks.
		// Water edge at the real bed width (the ribbon is 35% wider so the terrain can cut it up close),
		// wandering with world-space noise: never a straight pencil line, even far away where the
		// coarse terrain does not shape the banks.
		// The water stops exactly at the carved bed's edge, where its bank begins: same wobble as the terrain
		// (Hydrology.BankWobble: lattice texture at 8 and 4 m, world x / z), same minimum bed (1.6 m half) and ribbon
		// (1.45 x the width, at least 1.75 m half: HydroMesh). With a wobble of its own the water stopped short of the bed
		// (its rim floating over a level bottom) or ran on to the ribbon's straight, folded border.
		// (its edge: computed above, with the depth of the clear water)
		// River mouths: the fresh water spreads over the sea in a fan that thins out sideways, not a band with clean
		// edges (v74, "too sharp"; the ribbon runs on 60 m or 2.5 widths into the sea, widening, HydroMesh).
		float ext = max(60.0, 2.5 * v_width);
		float plume = (1.0 - smoothstep(0.3, 1.2, v_world.y)) * (1.0 - smoothstep(ext * 0.5, ext * 1.4, v_to_end));
		float bank = 1.0 - smoothstep(edge - aa - edge * 0.9 * plume, edge + aa, off);
		if (lively) {
			// Foam along the banks where the water rubs: thin broken lines drifting slowly (the current is slow
			// there), stronger in rapids, none on still water.
			float band = smoothstep(edgeW - 0.13, edgeW - 0.04, off) * (1.0 - smoothstep(edgeW - 0.04, edgeW + 0.0, off));
			float bd = speed * 0.3 * T;
			float b0 = texture(foam_texture, vec2(fuv.x * 0.35, (fuv.y - bd * ph0) * 0.22)).r;
			float b1 = texture(foam_texture, vec2(fuv.x * 0.35, (fuv.y - bd * ph1) * 0.22) + vec2(0.6, 0.3)).r;
			float lines = smoothstep(0.42, 0.75, mix(b1, b0, w0));
			float rubs = (0.35 + 0.65 * smoothstep(0.02, 0.3, slope)) * (1.0 - still) * (1.0 - smoothstep(250.0, 450.0, dist));
			foam = max(foam, band * lines * rubs * 0.85 * (1.0 - plume));
		}
		alpha *= bank * (1.0 - 0.55 * plume);
		foam *= mix(0.6, 1.0, bank) * (1.0 - 0.75 * plume);
		// Small rivers vanish (sub-pixel) far away; the terrain keeps a wet trace.
		// (a falling curtain is a tall bright sheet: seen from much further than its width suggests)
		float vis_w = v_width * (1.0 + 3.0 * fall);
		float fade = 1.0 - smoothstep(vis_w * 140.0, vis_w * 380.0, dist);
		// Soft ends: no square caps at springs, junctions, lake inlets and river mouths.
		// Soft ends over ~25 m (rivers starting / ending in a lake are prolonged that far into it, so
		// the ribbon dissolves into the lake instead of leaving a pale band over it).
		fade *= smoothstep(0.0, max(6.0, v_width * 0.5), min(v_uv.y, v_to_end));
		fade *= clamp((v_flow.a - 0.51) / 0.49, 0.0, 1.0);   // lake hand-over
		// (no altitude-based fade: coastal plains sit below 1 m for kilometres)
		alpha *= fade;
		foam *= fade;
		vec3 base = normalize(v_nrm);
		n = normalize(base + vec3(-s.x * rip, 0.0, -s.y * rip));
	} else {
		float depth = v_flow.z * 30.0;
		vec2 uv = (v_world.xz + origin_offset) * 0.15625;
		vec2 s = texture(wave_texture, uv * 0.6 + TIME * vec2(0.012, 0.008)).rg * 2.0 - 1.0;
		s += texture(wave_texture, uv * 1.3 - TIME * vec2(0.010, 0.013) + vec2(0.3, 0.7)).rg * 2.0 - 1.0;
		float rip = 0.12 * (1.0 - smoothstep(100.0, 700.0, dist));
		n = normalize(vec3(-s.x * rip, 1.0, -s.y * rip));
		float t = 1.0 - exp(-depth / 6.0);
		water = mix(lake_shallow_color.rgb, lake_deep_color.rgb, t);
		alpha = mix(0.35, 0.95, t);
		// Shoreline where the (grid) shore rises above the water: no square cells over dry ground.
		alpha *= v_flow.y;   // per-vertex visibility from the final terrain (shoreline, outlet)
	}

	NORMAL = normalize((VIEW_MATRIX * vec4(n, 0.0)).xyz);
	float ndv = clamp(dot(NORMAL, VIEW), 0.0, 1.0);
	float fresnel = 0.02 + 0.98 * pow(1.0 - ndv, 5.0);
	vec3 r = (INV_VIEW_MATRIX * vec4(reflect(-VIEW, NORMAL), 0.0)).xyz;
	vec3 sky = mix(sky_horizon.rgb, sky_zenith.rgb, pow(clamp(r.y, 0.0, 1.0), 0.5));

	vec2 cp = vec2(v_world.x + origin_offset.x, -(v_world.z + origin_offset.y)) * cloud_shadow_scale + TIME * cloud_wind;
	float cn = cloud_noise_cell(cp) * 0.6 + cloud_noise_cell(cp * 2.3 + vec2(3.7, 1.3)) * 0.4;
	v_cloud = 1.0 - smoothstep(0.52, 0.72, cn) * cloud_shadow_strength;
	v_foam = foam;

	ALBEDO = mix(water, foam_color.rgb, foam);
	EMISSION = sky * fresnel * reflection_strength * (1.0 - foam);
	ALPHA = clamp(alpha + fresnel * 0.2 * alpha + foam, 0.0, 1.0);
	ROUGHNESS = 0.1;
}

void light() {
	float ndl = max(dot(NORMAL, LIGHT), 0.0);
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * ndl * mix(sun_diffuse, 1.0, v_foam) * ATTENUATION * v_cloud;
	vec3 h = normalize(LIGHT + VIEW);
	float spec = pow(max(dot(NORMAL, h), 0.0), shininess) * specular_strength * (1.0 - v_foam);
	SPECULAR_LIGHT += LIGHT_COLOR / PI * spec * ATTENUATION * v_cloud * v_cloud;
}
