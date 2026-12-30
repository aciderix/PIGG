
group_uniforms palette;
uniform vec4 sand_color : source_color = vec4(0.88, 0.62, 0.32, 1.0);
uniform vec4 wet_sand_color : source_color = vec4(0.62, 0.43, 0.24, 1.0);
uniform vec4 grass_color : source_color = vec4(0.18, 0.32, 0.09, 1.0);
uniform vec4 grass_dry_color : source_color = vec4(0.30, 0.37, 0.12, 1.0);
uniform vec4 grass_dark_color : source_color = vec4(0.07, 0.20, 0.06, 1.0);
uniform vec4 rock_color : source_color = vec4(0.33, 0.27, 0.25, 1.0);
uniform vec4 rock_dark_color : source_color = vec4(0.17, 0.14, 0.14, 1.0);
uniform vec4 water_color : source_color = vec4(0.20, 0.60, 0.60, 1.0);      // shallow seabed (turquoise)
uniform vec4 water_mid_color : source_color = vec4(0.08, 0.44, 0.66, 1.0);  // lagoon blue
uniform vec4 water_deep_color : source_color = vec4(0.02, 0.15, 0.27, 1.0); // = ocean floor color
uniform float canopy_density : hint_range(0.0, 1.0) = 0.55;
uniform vec4 ice_color : source_color = vec4(0.70, 0.80, 0.90, 1.0);     // glacier ice (tongues)
uniform vec4 snow_color : source_color = vec4(0.95, 0.97, 1.0, 1.0);     // firn / snow fields
uniform vec4 riverbed_color : source_color = vec4(0.36, 0.33, 0.27, 1.0); // wet gravel under rivers

group_uniforms ground_textures;
// Photo textures (Texture2DArray, layers below), sampled at two scales (32 m and 64 m, mixed by noise
// to break the tiling) plus a 4 m scale near the camera. Periods divide 65536 m (floating origin).
uniform sampler2DArray ground_albedo : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2DArray ground_normal : filter_linear_mipmap, repeat_enable;
uniform float texture_strength : hint_range(0.0, 1.0) = 1.0;  // 0 = procedural colours only
uniform float palette_lock : hint_range(0.0, 1.0) = 0.7;      // recolour photos toward the palette
uniform float texture_normal_strength = 0.45;

group_uniforms island;
uniform float sea_level = 0.0;
uniform float band_contrast = 0.0;
uniform float beach_grass_blend = 1.0;
uniform float h_scale = 1.0;       // horizontal scale of the Unity generator
uniform float v_scale = 1.0;       // vertical scale
uniform float coast_scale = 1.0;   // beach / shore thresholds scale
uniform float ocean_depth = 2.0;
uniform float curvature_radius = 6371000.0; // Earth radius (0 = flat)

group_uniforms clouds;
uniform float cloud_shadow_strength : hint_range(0.0, 1.0) = 0.45;
uniform float cloud_shadow_scale = 0.0078125; // 1/128: 1 noise cell = 128 m, period 65536 m
uniform vec2 cloud_wind = vec2(0.035, 0.015);

group_uniforms quality;
uniform sampler2D lattice_noise : filter_linear, repeat_enable;
uniform sampler2D detail_texture : filter_linear_mipmap, repeat_enable;
uniform float lattice_size = 512.0;
uniform float noise_antialiasing : hint_range(0.0, 1.0) = 1.0;
uniform float detail_strength : hint_range(0.0, 2.0) = 1.0;
uniform float detail_distance = 45.0;

varying vec3 v_world;     // world position in the original Unity orientation (z flipped), modulo 65536 m
// The floating origin's world position modulo 65536 m (Godot axes, x and z), set by WorldManager: added to the
// origin-relative positions, the patterns (periods dividing 65536 m) carry on across an origin shift of any size.
global uniform vec2 origin_offset;
// The on-device cost breakdown's switches (UI/Benchmark.cs, v110; 1 on): x the grounds' and cliffs' hex tiling, y the
// paving's (town_kit.gdshader), z the buildings' natural tints (town_kit.gdshader)
global uniform vec4 td_bench;
varying vec3 v_normal_ws;
varying float v_ao;
varying vec4 v_island;    // step height, beach scale, vegetation height, sandbank
varying float v_cloud;
varying vec2 v_hydro;     // glacier amount, river bed / banks wetness (per vertex)
varying float v_bar;      // exposed gravel / sand bars (point bars, braided beds)
varying vec4 v_place;      // settlements (CUSTOM1, per vertex): paved streets and squares, dirt ways, fields, bare yards
varying float v_ctop;     // rock walls (CUSTOM0.w): > 0 top of a sea cliff's sheer wall, < 0 minus a gorge's rock level, 0 = none

#ifdef TERRAIN_BAKE
uniform float bake_dist = 100.0;     // viewing distance this colour map stands for (cascades)
uniform float bake_expand = 1.0;     // mesh grown past the node edge (edge texel centres lie on it)
uniform bool bake_aux = false;       // second pass: ground class instead of the colour
uniform float bake_debug_const = -1.0; // >= 0: writes this grey (readback format check)
#endif
#ifndef TERRAIN_BAKE
// Geomorphing (as in Terrain3D's clipmap): each vertex slides toward its parent node's surface (CUSTOM0 =
// height delta, coarse normal xz) as the camera nears the distance where the parent takes over: no popping.
instance uniform vec2 morph_range = vec2(1.0e9, 2.0e9);   // start, end (m)
#endif
#ifdef TERRAIN_BAKED
uniform sampler2DArray bake_tex : source_color, filter_linear_mipmap, repeat_disable;
uniform float bake_res = 128.0;
instance uniform vec4 bake_info = vec4(64.0, 0.0, 0.0, 0.0);   // node size (m), layer in bake_tex
varying vec2 v_buv;
#endif


const float L_GRASS = 0.0, L_PLAIN = 1.0, L_FOREST = 2.0, L_DIRT = 3.0, L_SAND = 4.0,
	L_RIVERBED = 5.0, L_ROCK = 6.0, L_ROCK_MOSS = 7.0, L_CLIFF = 8.0;
const vec3 M_GRASS = vec3(0.330, 0.310, 0.056), M_PLAIN = vec3(0.545, 0.409, 0.143), M_FOREST = vec3(0.415, 0.321, 0.086),
	M_DIRT = vec3(0.392, 0.245, 0.128), M_SAND = vec3(0.885, 0.644, 0.339), M_RIVERBED = vec3(0.468, 0.372, 0.178),
	M_ROCK = vec3(0.6083, 0.4385, 0.3976), M_ROCK_MOSS = vec3(0.415, 0.356, 0.121), M_CLIFF = vec3(0.901, 0.797, 0.8497);
// (v106: the rock and the cliffs of the player's choice, Poly Haven's Marble Cliff 02 and 04: their M_ the textures'
// means over the share of the palette the player's own photos had, so relock lays the palette's part as before and the
// photos bring their own grain, light and volume; the others are their textures' sRGB means)

// Real-world size of one texture tile per layer (m, powers of two: periods divide 65536 m). (terraforge assets fit lays a
// texture at its own size in these tiles: SOL_TILE, tools/assets/terraforge_assets.py.)
float layer_scale(float layer) {
	if (layer >= L_CLIFF) return 16.0;
	if (layer >= L_ROCK) return 8.0;
	if (layer == L_SAND || layer == L_RIVERBED) return 4.0;
	return 2.0;
}

// Texture reads happen inside branches (skipped layers): implicit derivatives are undefined there on
// mobile GPUs (wrong mip level = sparkling grass far away). Every read uses explicit gradients
// computed once, in uniform control flow, at the start of fragment() (scaled 1.25: slight LOD bias).
// rgb: photo, a: its relief (height blending, see hblend).
vec4 tex_g(float layer, vec2 p, float inv_s, vec2 g_dx, vec2 g_dy) {
	return textureGrad(ground_albedo, vec3(p, layer), g_dx * inv_s, g_dy * inv_s);
}

// One cascade level: two orientations/offsets of the same tile, chosen by noise (anti-tiling);
// both are read only in the narrow transition between them.
vec4 tex_level(float layer, vec2 xz, float inv_s, float stoch, vec2 g_dx, vec2 g_dy) {
	vec2 p = xz * inv_s;
#ifdef TERRAIN_LITE
	return tex_g(layer, p, inv_s, g_dx, g_dy);   // lite: no rotated second read (half the fetches)
#endif
	if (stoch < 0.03) return tex_g(layer, p, inv_s, g_dx, g_dy);
	// Rotated copy: the gradients rotate with it.
	mediump vec4 b = textureGrad(ground_albedo, vec3(vec2(p.y, -p.x) + vec2(0.37, 0.61), layer),
		vec2(g_dx.y, -g_dx.x) * inv_s, vec2(g_dy.y, -g_dy.x) * inv_s);
	if (stoch > 0.97) return b;
	return mix(tex_g(layer, p, inv_s, g_dx, g_dy), b, stoch);
}


// ---- Hex tiling (v107, the player: « pour les falaises et roches ... je trouve ça très répétitif »; after Mikkelsen,
// « Practical Real-Time Hex-Tiling », JCGT 2022): the photo laid on a grid of triangles, each corner its own random piece
// of it (and quarter turn, on the ground; none on walls, whose streaks hang down), the corners' pieces blended by their
// reliefs (the higher shows: they meet along the photo's hollows). No repeat left to see, and the photo at its own size.
// The triangles are isosceles (base 1, height 1 cell) so that the grid repeats over whole cells: periods dividing
// 65536 m (the floating origin), the pieces drawn on a lattice of 256.
vec2 hex_hash(vec2 v) {
	vec3 p3 = fract(vec3(v.xyx) * vec3(0.1031, 0.1030, 0.0973));
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.xx + p3.yz) * p3.zy);
}

// A corner's piece of the photo: its offset (tiles) and its quarter turns (0 to 3).
vec3 hex_piece(vec2 v, bool turn) {
	vec2 h = hex_hash(mod(v, 256.0));
	return vec3(h, turn ? floor(fract(h.x * 7.13 + h.y * 3.71) * 4.0) : 0.0);
}

vec2 hex_turn(vec2 p, float t) {
	if (t < 0.5) return p;
	if (t < 1.5) return vec2(-p.y, p.x);
	if (t < 2.5) return -p;
	return vec2(p.y, -p.x);
}

// (v129: the colours read and blended here in 16 bits, mediump: half the registers, Arm's advice for colours and blend
// factors; the coordinates and the pieces' offsets stay in 32 bits)
vec4 hex_read(float layer, vec2 uv, vec3 pc, vec2 gx, vec2 gy) {
	return textureGrad(ground_albedo, vec3(hex_turn(uv, pc.z) + pc.xy, layer), hex_turn(gx, pc.z), hex_turn(gy, pc.z));
}

// The photo on the grid: uv its coordinates (tiles), st the grid's (cells: an even number of them over 65536 m), gx / gy
// the gradients of uv. dom: the piece that shows most (its normal map read with it: hex_normal).
vec4 hex_tex(float layer, vec2 uv, vec2 st, vec2 gx, vec2 gy, bool turn, out vec3 dom) {
	vec2 sk = vec2(st.x - 0.5 * st.y, st.y);
	vec2 b = floor(sk);
	vec2 f = sk - b;
	float s = step(1.0, f.x + f.y);
	vec3 w = s > 0.5 ? vec3(f.x + f.y - 1.0, 1.0 - f.y, 1.0 - f.x) : vec3(1.0 - f.x - f.y, f.x, f.y);
	vec3 p1 = hex_piece(b + vec2(s), turn), p2 = hex_piece(b + vec2(1.0, 0.0), turn), p3 = hex_piece(b + vec2(0.0, 1.0), turn);
	mediump vec4 c1 = hex_read(layer, uv, p1, gx, gy), c2 = hex_read(layer, uv, p2, gx, gy), c3 = hex_read(layer, uv, p3, gx, gy);
	// (a corner's share: its weight lifted by its relief, within 0.3 of the highest: the pieces meet along the hollows;
	// and none where its weight is 0, at its triangle's far side: no seam from one triangle to the next)
	mediump vec3 a = w * (1.0 + 2.0 * vec3(c1.a, c2.a, c3.a));
	mediump vec3 k = max(a - (max(a.x, max(a.y, a.z)) - 0.3), 0.0);
	k /= k.x + k.y + k.z;
	dom = k.x >= k.y && k.x >= k.z ? p1 : (k.y >= k.z ? p2 : p3);
	return c1 * k.x + c2 * k.y + c3 * k.z;
}

// The relief of the piece that shows (tangent xy, green up), turned back with it.
vec2 hex_normal(float layer, vec2 uv, vec3 dom, vec2 gx, vec2 gy) {
	vec2 tn = textureGrad(ground_normal, vec3(hex_turn(uv, dom.z) + dom.xy, layer), hex_turn(gx, dom.z), hex_turn(gy, dom.z)).xy * 2.0 - 1.0;
	return hex_turn(tn, dom.z);
}

// The layers hex-tiled: all but the cliffs (their own, on the walls' planes); the rock since v107, the others since v108
// (the player: « voir pour éviter la répétition sur les autres textures répétitives »). No turns on the sand: its ripples
// keep one way.
bool hex_layer(float layer) {
#if defined(TERRAIN_LITE) || defined(TERRAIN_BAKED)
	// (Medium and Low, v111: the rock and the scree alone, as in v107; on every ground it cost 13 ms an image of the
	// 89 of the port seen from 17 m on the player's phone, measured by the cost breakdown, button ⏱)
	return layer > 5.5 && layer < 7.5 && td_bench.x > 0.5;
#else
	return layer < 7.5 && td_bench.x > 0.5;
#endif
}

bool hex_turns(float layer) {
	return abs(layer - 4.0) > 0.5;
}

// The piece that shows most by position alone (its triangle's nearest corner): a layer's normal map read where its colour
// was not kept (the pieces are the same for every layer of a tile's size: the grid and its draw depend on it alone).
vec3 hex_dom(vec2 st, bool turn) {
	vec2 sk = vec2(st.x - 0.5 * st.y, st.y);
	vec2 b = floor(sk);
	vec2 f = sk - b;
	float s = step(1.0, f.x + f.y);
	vec3 w = s > 0.5 ? vec3(f.x + f.y - 1.0, 1.0 - f.y, 1.0 - f.x) : vec3(1.0 - f.x - f.y, f.x, f.y);
	vec2 v = w.x >= w.y && w.x >= w.z ? b + vec2(s) : (w.y >= w.z ? b + vec2(1.0, 0.0) : b + vec2(0.0, 1.0));
	return hex_piece(v, turn);
}

// Ground layer at its real size up close, then x4 and x16 farther away: the texture features keep
// roughly the same size on screen (no giant grass next to the camera, no blur in the distance).
// dom: the rock's piece that shows up close (hex_tex), for its normal map.
vec4 gtex_dom(float layer, vec2 xz, float dist, float stoch, vec2 g_dx, vec2 g_dy, out vec3 dom) {
	float s0 = layer_scale(layer);
	dom = vec3(0.0);
	if (hex_layer(layer)) {
		// (hex-tiled at its own size, cells of a tile (half a tile blended the photo's big cracks away), then at four times
		// its size, from 25 tiles off (14 before: no repeat to hide any more); the rock since v107, every layer since v108)
		float h0 = s0 * 25.0;
		float h1 = smoothstep(h0, h0 * 2.0, dist);
		float h2 = smoothstep(h0 * 5.0, h0 * 9.0, dist);
		mediump vec4 hc = vec4(0.0);
		vec3 dd;
		bool tn = hex_turns(layer);
		if (h1 < 1.0) hc = hex_tex(layer, xz / s0, xz / s0, g_dx / s0, g_dy / s0, tn, dom);
		// (four times its size: hex-tiled on the rock only, one read for the others, v109: the phone's GPU went from 41
		// to 52 ms an image, three reads a layer over most of the ground)
		if (h1 > 0.0 && h2 < 1.0) hc = mix(hc, layer > 5.5 ? hex_tex(layer, xz * (0.25 / s0), xz * (0.25 / s0), g_dx * (0.25 / s0), g_dy * (0.25 / s0), tn, dd)
			: tex_level(layer, xz, 0.25 / s0, 1.0 - stoch, g_dx, g_dy), h1);
		if (h2 > 0.0) hc = mix(hc, tex_level(layer, xz, 0.0625 / s0, stoch, g_dx, g_dy), h2);
		return hc;
	}
	float d0 = s0 * 14.0;
	// (cascade overlaps kept short: both levels are read inside them)
	float w1 = smoothstep(d0, d0 * 2.0, dist);
	float w2 = smoothstep(d0 * 5.0, d0 * 9.0, dist);
	mediump vec4 c = vec4(0.0);
	if (w1 < 1.0) c = tex_level(layer, xz, 1.0 / s0, stoch, g_dx, g_dy);
	if (w1 > 0.0 && w2 < 1.0) c = mix(c, tex_level(layer, xz, 0.25 / s0, 1.0 - stoch, g_dx, g_dy), w1);
	if (w2 > 0.0) c = mix(c, tex_level(layer, xz, 0.0625 / s0, stoch, g_dx, g_dy), w2);
	return c;
}

vec4 gtex(float layer, vec2 xz, float dist, float stoch, vec2 g_dx, vec2 g_dy) {
	vec3 dom;
	return gtex_dom(layer, xz, dist, stoch, g_dx, g_dy, dom);
}

// ---- The sand's ripples along the shore (v112, the player: « les vaguelettes du sable de plage sont toutes orientées
// dans le même sens »): the photo's ripples run along its u axis (measured on its relief: their crests within some 15
// degrees of it, 47 cm apart on the ground); laid one way over the whole island (v108: no turns on the sand), they
// crossed the beaches wherever the shore did not run that way. Now each corner's piece of the hex tiling is turned
// about the corner itself so that the crests run across the slope, along the contour lines: along the shore, as the
// waves leave them. On the flat, the photo's own way.

vec2 rot2(vec2 p, vec2 cs) {
	return vec2(cs.x * p.x - cs.y * p.y, cs.y * p.x + cs.x * p.y);
}

// The turn (cos, sin) for the sand where the ground's normal is n (Godot's world frame): the photo's u axis (its crests)
// laid along the contour line, square to the way down the slope (x, z as the shader's ground frame has them).
vec2 sand_turn(vec3 n) {
	vec2 down = vec2(n.x, -n.z) + vec2(0.0, 0.004);
	vec2 t = normalize(vec2(-down.y, down.x));
	return vec2(t.x, -t.y);
}

// The hex tiling with every corner's piece turned by cs about the corner (no quarter turns): the turn may change from
// place to place, each piece stays whole round its corner. dom: the piece that shows most (offset, corner), for its
// relief (hex_normal_cs).
vec4 hex_tex_cs(float layer, vec2 uv, vec2 gx, vec2 gy, vec2 cs, out vec4 dom) {
	vec2 sk = vec2(uv.x - 0.5 * uv.y, uv.y);
	vec2 b = floor(sk);
	vec2 f = sk - b;
	float s = step(1.0, f.x + f.y);
	vec3 w = s > 0.5 ? vec3(f.x + f.y - 1.0, 1.0 - f.y, 1.0 - f.x) : vec3(1.0 - f.x - f.y, f.x, f.y);
	vec2 v1 = b + vec2(s), v2 = b + vec2(1.0, 0.0), v3 = b + vec2(0.0, 1.0);
	vec2 c1 = vec2(v1.x + 0.5 * v1.y, v1.y), c2 = vec2(v2.x + 0.5 * v2.y, v2.y), c3 = vec2(v3.x + 0.5 * v3.y, v3.y);
	vec2 o1 = hex_hash(mod(v1, 256.0)), o2 = hex_hash(mod(v2, 256.0)), o3 = hex_hash(mod(v3, 256.0));
	vec2 rgx = rot2(gx, cs), rgy = rot2(gy, cs);
	mediump vec4 t1 = textureGrad(ground_albedo, vec3(rot2(uv - c1, cs) + o1, layer), rgx, rgy);
	mediump vec4 t2 = textureGrad(ground_albedo, vec3(rot2(uv - c2, cs) + o2, layer), rgx, rgy);
	mediump vec4 t3 = textureGrad(ground_albedo, vec3(rot2(uv - c3, cs) + o3, layer), rgx, rgy);
	mediump vec3 a = w * (1.0 + 2.0 * vec3(t1.a, t2.a, t3.a));
	mediump vec3 k = max(a - (max(a.x, max(a.y, a.z)) - 0.3), 0.0);
	k /= k.x + k.y + k.z;
	dom = k.x >= k.y && k.x >= k.z ? vec4(o1, c1) : (k.y >= k.z ? vec4(o2, c2) : vec4(o3, c3));
	return t1 * k.x + t2 * k.y + t3 * k.z;
}

// The relief of that piece (tangent xy), turned with it.
vec2 hex_normal_cs(float layer, vec2 uv, vec4 dom, vec2 gx, vec2 gy, vec2 cs) {
	vec2 tn = textureGrad(ground_normal, vec3(rot2(uv - dom.zw, cs) + dom.xy, layer), rot2(gx, cs), rot2(gy, cs)).xy * 2.0 - 1.0;
	return rot2(tn, cs);
}

// The sand up close turned along the shore (hex_tex_cs), at every quality (its ripples' way is no frill), out to 48 m,
// then as before (gtex) from 80 m, where its ripples are a pixel or two. sdom: the piece that shows (its relief).
const float SAND_TURN_END = 80.0;
vec4 gtex_sand(vec2 xz, float dist, float stoch, vec2 g_dx, vec2 g_dy, vec2 cs, out vec4 sdom) {
	float s0 = layer_scale(L_SAND);
	float far_w = smoothstep(48.0, SAND_TURN_END, dist);
	mediump vec4 c = vec4(0.0);
	sdom = vec4(0.0);
	if (far_w < 1.0) c = hex_tex_cs(L_SAND, xz / s0, g_dx / s0, g_dy / s0, cs, sdom);
	if (far_w > 0.0) c = mix(c, gtex(L_SAND, xz, dist, stoch, g_dx, g_dy), far_w);
	return c;
}

// Height blend (as in Terrain3D): inside a transition the layer whose relief stands out wins (sand fills the
// gaps between pebbles, grass grows between the stones) instead of a cross-fade. w = linear weight of A,
// ha / hb = reliefs (albedo alpha). Unchanged outside transitions (w = 0 or 1).
float hblend(float w, float ha, float hb) {
	if (w <= 0.001 || w >= 0.999) return w;
	// (a softer mix than the original 0.22: at the edge of each grain the two textures fade into each other over
	// a little more of their relief; with the wide ramps below, a transition reads as stones or patches thinning
	// out, not as a line, v72)
	float a = ha + w * 1.4, b = hb + (1.0 - w) * 1.4;
	float m = max(a, b) - 0.36;
	float wa = max(a - m, 0.0), wb = max(b - m, 0.0);
	return wa / (wa + wb + 1e-5);
}

// Keep the photo's detail and hue variations, move its average colour toward the palette colour.
vec3 relock(vec3 tex, vec3 tex_mean, vec3 target) {
	vec3 ratio = clamp(tex / max(tex_mean, vec3(0.02)), vec3(0.0), vec3(2.5));
	return mix(tex, target * ratio, palette_lock);
}

float cloud_noise_cell(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	i = mod(i, 512.0);
	return textureLod(lattice_noise, (i + f + 0.5) / 512.0, 0.0).a;
}

float cloud_shadow(vec2 xz) {
	vec2 p = xz * cloud_shadow_scale + TIME * cloud_wind;
	float n = cloud_noise_cell(p) * 0.6 + cloud_noise_cell(p * 2.3 + vec2(3.7, 1.3)) * 0.4;
	return 1.0 - smoothstep(0.52, 0.72, n) * cloud_shadow_strength;
}

vec4 vnoise4(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	i = mod(i, lattice_size);
	return textureLod(lattice_noise, (i + f + 0.5) / lattice_size, 0.0);
}

// ---- Cliff walls (v106, v107): the cliff photo on the wall's vertical planes, hex-tiled (cells of a tile, no turns: the
// photo's streaks keep hanging down), at its own size (16 m) up to 250 m, then four times it from 450 m (cells of 32 m;
// it changed at once at 400 m), and its relief (normal map) there (the player: « profiter du volume de la texture »).
// The plane facing x: uv (z, -y); facing z: uv (x, -y); the gradients from the derivatives of (z, y) and (x, y).
vec4 cliff_plane(vec3 pos, bool xplane, float cs, vec2 dx, vec2 dy, out vec3 dom) {
	vec2 p = xplane ? vec2(pos.z, -pos.y) : vec2(pos.x, -pos.y);
	if (td_bench.x < 0.5) { dom = vec3(0.0); return textureGrad(ground_albedo, vec3(p * cs, L_CLIFF), vec2(dx.x, -dx.y) * cs, vec2(dy.x, -dy.y) * cs); }
	return hex_tex(L_CLIFF, p * cs, p * cs, vec2(dx.x, -dx.y) * cs, vec2(dy.x, -dy.y) * cs, false, dom);
}

// The wall's photo: one plane where the wall faces it squarely, both across the 45 degree turn (tx_w: the x plane's
// share); dom_x, dom_z: the pieces that show up close on each (for cliff_relief).
vec4 cliff_tex(vec3 pos, vec3 an, float dist, vec2 c_dx, vec2 c_dy, vec2 c2_dx, vec2 c2_dy, out float tx_w, out vec3 dom_x, out vec3 dom_z) {
	float wf = smoothstep(250.0, 450.0, dist);
	dom_x = vec3(0.0);
	dom_z = vec3(0.0);
	vec3 dd;
#ifdef TERRAIN_LITE
	// (lite: the dominant plane only)
	bool xp = an.x > an.z;
	tx_w = xp ? 1.0 : 0.0;
	mediump vec4 c = vec4(0.0);
	if (wf < 1.0) c = xp ? cliff_plane(pos, true, 0.0625, c_dx, c_dy, dom_x) : cliff_plane(pos, false, 0.0625, c2_dx, c2_dy, dom_z);
	if (wf > 0.0) c = mix(c, xp ? cliff_plane(pos, true, 0.015625, c_dx, c_dy, dd) : cliff_plane(pos, false, 0.015625, c2_dx, c2_dy, dd), wf);
	return c;
#else
	tx_w = smoothstep(0.28, 0.72, an.x / max(an.x + an.z, 1e-4));
	mediump vec4 cx = vec4(0.0), cz = vec4(0.0);
	if (tx_w > 0.0) {
		if (wf < 1.0) cx = cliff_plane(pos, true, 0.0625, c_dx, c_dy, dom_x);
		if (wf > 0.0) cx = mix(cx, cliff_plane(pos, true, 0.015625, c_dx, c_dy, dd), wf);
	}
	if (tx_w < 1.0) {
		if (wf < 1.0) cz = cliff_plane(pos, false, 0.0625, c2_dx, c2_dy, dom_z);
		if (wf > 0.0) cz = mix(cz, cliff_plane(pos, false, 0.015625, c2_dx, c2_dy, dd), wf);
	}
	return mix(cz, cx, tx_w);
#endif
}

// Its relief up close: the normal map of the piece that shows, on each plane, in the world's axes (the plane facing x: u
// along -z, its v up; facing z: u along +x), added to n by k. (The same for a wall facing either way: a bump stays a bump.)
vec3 cliff_relief(vec3 n, vec3 pos, float tx_w, vec3 dom_x, vec3 dom_z, vec2 c_dx, vec2 c_dy, vec2 c2_dx, vec2 c2_dy, float k) {
	float cs = 0.0625;
	vec3 d = vec3(0.0);
	if (tx_w > 0.01) {
		vec2 tn = hex_normal(L_CLIFF, vec2(pos.z, -pos.y) * cs, dom_x, vec2(c_dx.x, -c_dx.y) * cs, vec2(c_dy.x, -c_dy.y) * cs);
		d += vec3(0.0, tn.y, -tn.x) * tx_w;
	}
	if (tx_w < 0.99) {
		vec2 tn = hex_normal(L_CLIFF, vec2(pos.x, -pos.y) * cs, dom_z, vec2(c2_dx.x, -c2_dx.y) * cs, vec2(c2_dy.x, -c2_dy.y) * cs);
		d += vec3(tn.x, tn.y, 0.0) * (1.0 - tx_w);
	}
	return normalize(n + d * k);
}

// Natural tints over a wall (iron-stained, greyer), in patches of tens of metres along it and up it.
vec3 cliff_hue(vec3 col, float alongc, float vH) {
	float hue = vnoise4(vec2(alongc * 0.015625, vH * 0.03125) + vec2(7.0, 3.0)).z;
	return col * mix(vec3(0.95, 0.98, 1.04), vec3(1.06, 1.0, 0.9), smoothstep(0.25, 0.75, hue));
}

// The relief of the rock layers drawn stronger (their photos' volume)
float layer_relief(float layer) {
	return layer >= L_ROCK ? 1.6 : 1.0;
}


float aa_weight(float cpp) {
	return 1.0 - smoothstep(0.35, 0.9, cpp * noise_antialiasing);
}

#include "res://addons/terraforge/game/shaders/tree_look.gdshaderinc"

uniform float forest_paint = 1.0;   // painted forest floor / far canopy strength

// Forest clumps: same function as VegetationPlacement.ForestMask (C#), on the lattice blue channel.
// Cell sizes 128 m and 32 m divide 65536 m (floating origin).
float forest_noise(vec2 xz) {
	float a = vnoise4(xz / 128.0).b;
	float b = vnoise4(xz / 32.0 + vec2(17.0, 9.0)).b;
	return a * 0.65 + b * 0.35;
}
float forest_mask(vec2 xz) { return smoothstep(0.42, 0.62, forest_noise(xz)); }

// Frequencies are snapped to multiples of 1/128 m^-1 and octaves are not rotated: every pattern then
// repeats over 65536 m, the floating-origin step, so origin shifts are invisible.
float qf(float f) { return max(1.0, round(f * 128.0)) / 128.0; }

// 4 independent fBm fields at once; sub-pixel octaves cost nothing.
vec4 fbm4(vec2 p, float cpp, int octaves) {
	vec4 v = vec4(0.0);
	float a = 0.5;
	float norm = 0.0;
	for (int i = 0; i < 4; i++) {
		if (i >= octaves) break;
		float w = aa_weight(cpp);
		if (w > 0.0) {
			v += a * mix(vec4(0.5), vnoise4(p), w);
		} else {
			v += a * 0.5;
		}
		norm += a;
		p = p * 2.0 + vec2(17.0, 9.0);
		cpp *= 2.0;
		a *= 0.5;
	}
	return v / norm * 0.9375; // same range as the original 4-octave fBm
}

// ---- Trial « canopée » (docs/essais/forets.md) ----
// v149 (6 December 2026, the player: « de loin on a que la texture du sol assombrie par endroits ... ça paraît vide »):
// beyond the plants' range the canopy drawn crown by crown in the ground's shader, each crown lit by the sun.
// v150, after his tests (« la forêt réelle est moins dense donc ça fait bizarre, c'est trop régulier ... est-ce que c'est
// placé là où la forêt apparaîtra vraiment ? Pourquoi sur la roche (et couleur roche) ? »): the crowns are the planted
// trees themselves. The trees' grid and hash are the C# planting's (VegetationPlacement.TreeCell, TreeHash: cells of
// 6.4 m, 10240 of them over the floating origin's 65536 m), and so are the species' rules (tree_weights): each crown
// painted is a tree planted there, of its species and of a size drawn as theirs, in the colour of its impostor, and only
// beyond where the impostors end (canopy_start, over the same band as their fade). Each crown is an ellipsoid as its
// impostor shows it (its area from above, its leafy area from the side), seen along the view: from the side a crown
// stands up as the trees do, the nearest to the camera in front, lit as its impostor is but in the hill's shade on a
// slope turned from the sun (canopy_sun). (v150i lit them there as the impostors are: on the views measured they came
// no nearer to the impostors and their average drifted from them, so back as v150h.) The ground between them in their
// shade as often as their shadows cover it (trees at random: Poisson). Further off, once a crown is under a few pixels,
// their average: the share of the ground they hide seen from here, their light, from the same densities and shapes.
uniform float canopy_mode = 0.0;   // 0: the painted canopy (v148); 1: the trees' crowns (TD_GEN=canopee, the HUD's « Forêt »);
                                   // 2: their average only, 3: their crowns at any distance (calibration of the average)
uniform float canopy_start = 900.0;   // where the trees' impostors end (m, WorldManager.CanopyStart): the crowns over its last 22 %
uniform float tree_density = 1.0;     // VegetationPlacement.TreeDensity: 2 with the trial's « forêt dense »
uniform vec3 canopy_sun = vec3(0.0, 1.0, 0.0);   // toward the sun (world, Godot axes; WorldManager.ApplyLook)
varying vec3 v_canopy;    // to light(): the sun's share on the pixel is lam x + y + z crown(dot(N, L)), lam the ground's
                          // Lambert, crown() a crown's own light (canopy_light; 1, 0, 0 off the trees)
// (trial « forêts réelles », v151, docs/essais/forets.md section 8) The forests laid out as on the real high tropical islands
// (ESA WorldCover, 64 islands): VegetationPlacement.ForestReal, the same function. Forest on the land's share that the real
// islands have at that height, where a noise of kilometre scales (cells of 2048 and 512 m: v_fbig, per vertex) and the
// game's forest noise (forest_noise, for the edges' detail) is under it: the noise's distribution on the land as a logistic
// (centre 0.498, width 0.080), soft over a band round the cut. On with the HUD's « Forêt : forêts réelles » (with the crowns).
uniform float forest_real = 0.0;
varying vec3 v_fbig;   // x: forest_big (forêts réelles), y: the stand (stand_value, v152), z: the climate's wetness (v152); per vertex
// (forest_vnoise, the tree cells' hash: tree_look.gdshaderinc)
float forest_big(vec2 xz) {
	return forest_vnoise(xz, 2048.0, 32.0, 4211u) * 0.6 + forest_vnoise(xz + vec2(700.0, 300.0), 512.0, 128.0, 4217u) * 0.4;
}
// The real islands' share of the land under forest by height (m; medians of the 64 islands, VegetationPlacement.RealForestShare).
float forest_share(float h) {
	vec4 r1 = clamp((vec4(h) - vec4(0.0, 50.0, 175.0, 375.0)) / vec4(50.0, 125.0, 200.0, 250.0), 0.0, 1.0);
	vec4 r2 = clamp((vec4(h) - vec4(625.0, 875.0, 1250.0, 1750.0)) / vec4(250.0, 375.0, 500.0, 500.0), 0.0, 1.0);
	return 0.62 + dot(r1, vec4(0.06, 0.23, 0.03, -0.02)) + dot(r2, vec4(-0.11, -0.06, -0.25, -0.42))
		- 0.08 * clamp((h - 2250.0) / 350.0, 0.0, 1.0);
}
// The forest there (0..1, forest_mask's place): big the kilometre noise (v_fbig), raw forest_noise, h the ground's height (m).
float forest_real_value(float big, float raw, float h) {
	float q = 1.0 / (1.0 + exp((0.498 - 0.8 * big - 0.2 * raw) * 12.5));
	return smoothstep(-0.12, 0.06, forest_share(h) - q);
}
// The crowns as their impostors draw them (albedo, linear light): the atlas's views (their leaves' mean colour, terraforge
// impostors) x the impostor's tint and shading (foliage_impostor.gdshader, WorldManager.Impostors); set against the
// impostors on the same views (terraforge probe, docs/essais/forets.md). (v151: the pines' and maples' impostors retinted in the
// trial's modes to the near trees' colour, WorldManager.FarTreeTint: these by the same ratios. v152: in the leaves' real hue,
// leaf_recolour by WorldManager.LeafHueMix: the pines' by half, the maples' by 0.9, the palms' by 0.75 in PALM_HUE; and as
// the impostors, x 0.72 (look_gain): the near trees darker inside since v152, the same trees drawn either way at noon, 3 views,
// 300 trees.)
const vec3 TREE_PINE = vec3(0.0219, 0.0400, 0.0179);
const vec3 TREE_MAPLE = vec3(0.0192, 0.0352, 0.0162);
const vec3 TREE_PALM = vec3(0.0456, 0.0710, 0.0262);
// Their shapes by species (pine, maple, palm), from the impostors' views: the mean area from above (m², E[pi r²] over the
// variants and scales), the half-height of an ellipsoid with the impostors' leafy area from the side over its radius, the
// mean height of the crowns' centres (m)
const vec3 TREE_AREA = vec3(20.8, 34.1, 29.2);
const vec3 TREE_FLAT = vec3(0.86, 0.82, 0.57);
const vec3 TREE_MID = vec3(7.5, 4.7, 12.1);


// The trees' suitability where they would stand (VegetationPlacement.Candidate's weights for the trees, plants a m²): x the
// pines, y the maples, z the palms. h: the ground's height (m); a: over the snowline; t: the slope (its tangent); f:
// forest_mask. (The C# planting also keeps them off rivers, lakes, towns and their fields: the caller's gate.)
vec3 tree_weights(float h, float a, float t, float f, float st, float wet) {
	vec3 mina = vec3(0.33, -1.0, -1.0), maxa = vec3(0.88, 0.48, 0.007), maxs = vec3(1.0, 0.95, 0.45);   // MinAltFrac, MaxAltFrac, MaxSlope
	vec3 band = smoothstep(mina - 0.05, mina + 0.05, vec3(a)) * (1.0 - smoothstep(maxa - 0.06, maxa + 0.04, vec3(a)));
	vec3 w = vec3(0.0075, 0.0055, 0.012) * band * (1.0 - smoothstep(0.6 * maxs, maxs, vec3(t)))   // Density
		* step(vec3(30.0, 2.5, 1.6), vec3(h)) * step(vec3(t), maxs);                            // MinHeight
	w.xy *= vec2(0.4 + 1.2 * st, 1.6 - 1.2 * st);   // (v152) stands of one species (VegetationPlacement.StandBias)
	w *= climate_density(wet);                       // (v152) the climate (ForestClimate.Density)
	// the forest species (Forest 0.6): in the stands, denser on the mountain sides, in the lowland belt and the forests'
	// hearts (at most x1.6), clearer on the open plains
	float coastal = 1.0 - smoothstep(8.0, 45.0, h);
	float slope_band = smoothstep(0.15, 0.35, t) * (1.0 - smoothstep(0.75, 0.95, t));
	float boost = 0.6 * smoothstep(0.78, 0.97, f) + 0.5 * slope_band * smoothstep(0.5, 0.8, f) + 0.6 * coastal * smoothstep(0.35, 0.7, f);
	float k = (0.04 + 0.96 * smoothstep(0.4, 0.75, f)) * (1.0 + min(boost, 0.6))
		* (1.0 - 0.6 * (1.0 - smoothstep(0.03, 0.09, t)) * (1.0 - smoothstep(0.7, 0.9, f)) * (1.0 - coastal)) * tree_density;
	return w * vec3(k, k, 1.0);
}

// A tree (its cell's hash h; thr: the species' shares of the trees there, the pines' and the pines' and maples'): its
// species drawn as the C# draws it (a: past the pines, m: past the maples; 0 pine, 1 maple, 2 palm for a + m), its
// crown's radius (the impostor's view from above: its leaves' area as a disc), its centre's height (the side views'
// leafy rows) and its half-height over its radius (TREE_FLAT). The size is drawn as the species' trees are, over their
// variants and scales (VegetationPlacement.TreeDraw): the same mean area from above (TREE_AREA) and mean height
// (TREE_MID), not each tree's own variant (one draw for its size: the variants' tables cost the phone's GPU more than
// all the rest of the crowns, v150d).
void tree_kind(uint h, vec2 thr, out float a, out float m, out float r, out float hc, out float fh) {
	float pick = tree_u8(h, 24u);
	a = step(thr.x, pick);
	m = step(thr.y, pick);
	float f = 0.62 + 0.76 * tree_u8(tree_word2(h), 16u);   // (E[f²] = 1.048)
	r = (2.51 + 0.71 * a - 0.24 * m) * f;   // E[pi r²]: 20.8, 34.1, 29.2 m²
	hc = (7.5 - 2.8 * a + 7.4 * m) * f;     // E[hc]: 7.5, 4.7, 12.1 m
	fh = 0.86 - 0.04 * a - 0.25 * m;        // TREE_FLAT
}

// The planted trees round a point (as VegetationPlacement.Place lays them), each crown an ellipsoid standing upright on
// its trunk (at the ground's height there) and seen along the view ray. L: where the ray crosses the crowns' mean height
// over the slope (the trees whose crowns it meets stand round it); dn: toward the camera (horizontal, unit); u: along
// it, dn - k g (g the ground's slope): a trunk's offset from L along u is where the ray passes its crown's centre height,
// along the view; k: the ray's horizontal metres a metre of height over the level, alk: over the slope to over the
// level. Every crown is flattened as much as it takes for its trunk to stay within 6.4 m of L: the 3 x 3 cells round L
// hold every crown over the pixel. Returns their cover at the pixel (anti-aliased over px, the pixel across the view);
// nc: the front crown's normal where the ray meets it as its impostor's (the shader's axes, not normalised), sp, tint:
// its species and own draw. (The loop keeps only the front crown's cell, which is drawn again after it: fewer registers
// on the phone's GPU, v150f. Its state in 16 bits but for the cells' hashes: the offsets from L are a few metres.)
float tree_crowns(vec2 L, vec2 dn, vec2 u, float k, float alk, float px, vec3 w, float total,
		out vec3 nc, out float sp, out float tint) {
	float acc = total * TREE_CELL * TREE_CELL;   // a tree in the cell if its draw is under this (VegetationPlacement)
	mediump vec2 thr = vec2(w.x, w.x + w.y) / total;
	vec2 base = floor(L / TREE_CELL) - 1.0;
	mediump vec2 fl = L - base * TREE_CELL;   // L in the 3 x 3 cells (0 to 19.2 m)
	mediump vec2 pp = vec2(-dn.y, dn.x);
	mediump float kk = k, ikk = 1.0 / max(k, 1.0e-3), ipx = 1.0 / px;
	mediump float reach = 41.0 / (alk * alk);   // (6.4 m k / al)²: a crown's reach along the view, squared
	mediump float best = -1.0e4, cov = 0.0, front = -1.0;
	for (int j = 0; j < 3; j++) {
		for (int i = 0; i < 3; i++) {
			uint h = tree_hash(base + vec2(float(i), float(j)));
			if (tree_u8(h, 16u) > acc) continue;   // no tree in this cell
			mediump vec2 q = fl - (vec2(float(i), float(j)) + vec2(tree_u8(h, 0u), tree_u8(h, 8u))) * TREE_CELL;   // L - its trunk
			if (dot(q, q) >= 41.0) continue;   // (no crown over the pixel stands 6.4 m from L)
			float a1, m1, r, hc, fh;
			tree_kind(h, thr, a1, m1, r, hc, fh);
			mediump float r2 = r * r, k2 = kk * kk;
			mediump float a = min(r * fh, sqrt(max(reach - r2, 0.0)) * ikk);   // its half-height
			mediump float a2 = max(a * a, 1.0e-3);
			mediump float qa = dot(q, u), qp = dot(q, pp);   // along the view (at the crowns' height), across it
			// seen along the view, an ellipse: r across, sqrt(r² + k² a²) along
			mediump float e = qa * qa / (r2 + k2 * a2) + qp * qp / r2;
			if (e < 1.0 + 2.0 / (r * ipx)) {
				// the ray at z over the crown's centre is qa + k z along the view from its axis: in it while the
				// ellipsoid holds; it meets it at the higher root (the camera's side)
				mediump float A = k2 / r2 + 1.0 / a2, B = kk * qa / r2;
				mediump float z = (sqrt(max(B * B - A * ((qa * qa + qp * qp) / r2 - 1.0), 0.0)) - B) / A;
				cov = max(cov, clamp((1.0 - sqrt(e)) * r * ipx + 0.5, 0.0, 1.0));
				if (hc + z > best) {   // the front crown: the higher where the ray meets it
					best = hc + z;
					front = float(i + 3 * j);
				}
			}
		}
	}
	// the front crown again: where the ray meets it, its normal, species and own draw
	mediump vec3 nl = vec3(0.0, 1.0, 0.0);   // (along the view, up, across)
	sp = 1.0;
	tint = 0.5;
	if (front >= 0.0) {
		mediump float fj = floor((front + 0.5) / 3.0), fi = front - 3.0 * fj;
		uint h = tree_hash(base + vec2(fi, fj));
		mediump vec2 q = fl - (vec2(fi, fj) + vec2(tree_u8(h, 0u), tree_u8(h, 8u))) * TREE_CELL;
		float a1, m1, r, hc, fh;
		tree_kind(h, thr, a1, m1, r, hc, fh);
		mediump float r2 = r * r, k2 = kk * kk;
		mediump float a = min(r * fh, sqrt(max(reach - r2, 0.0)) * ikk);
		mediump float a2 = max(a * a, 1.0e-3);
		mediump float qa = dot(q, u), qp = dot(q, pp);
		mediump float A = k2 / r2 + 1.0 / a2, B = kk * qa / r2;
		mediump float z = (sqrt(max(B * B - A * ((qa * qa + qp * qp) / r2 - 1.0), 0.0)) - B) / A;
		nl = vec3((qa + kk * z) / r2, z / a2, qp / r2);
		sp = a1 + m1;
		tint = tree_u8(tree_word2(h), 8u);
	}
	// lit as its impostor is (foliage_impostor.gdshader: a quad turned toward the camera, its normal from the crown's centre
	// in the quad's plane, bent up, then to the slope's in paint_canopy): the ellipsoid's normal across the view and up,
	// none of it toward the camera (lit through its own normal, a crown against the sun was a dark dot where the impostors
	// stay light, v150g)
	mediump vec2 ny = vec2(nl.y, nl.z) * (0.65 * inversesqrt(max(dot(nl, nl), 1.0e-6)));
	ny.x += 0.35;
	nc = vec3(pp.x * ny.y, ny.x, pp.y * ny.y);
	return cov;
}

// The trees beyond their impostors over the ground's colour col (paint_forest). fw: their weight (distance); w: the
// species' suitability (tree_weights, gated); vu: toward the camera (the shader's axes, its length the distance); n: the
// world normal (Godot's axes), bent by the crowns; ao: their occlusion of the sky; canopy: for light() (v_canopy; a
// varying is written in fragment() only). (The crowns one by one first, their average after: fewer values held over
// their loop, v150f.)
vec3 paint_canopy(vec3 col, vec2 xz, vec3 vu, float px, float fw, vec3 w, inout vec3 n, inout float ao, out vec3 canopy) {
	float total = w.x + w.y + w.z;
	// The view over the ground: the ray's horizontal metres a metre of height over the slope (the trees stand up), toward
	// the camera (dn).
	vec3 g = vec3(-n.x, 0.0, n.z) / max(n.y, 0.05);   // the ground's gradient (the shader's axes, y unused)
	float lh = length(vu.xz);
	vec2 dn = vu.xz / max(lh, 1.0e-3);
	float al = 1.0 / max(vu.y / max(lh, 1.0e-3) - dot(g.xz, dn), 0.08);
	float k = vu.y > 0.0 ? min(lh / vu.y, 12.5) : 12.5;   // the same over the level (the camera under it: as from the side)
	float alk = 1.0 / max(1.0 - dot(g.xz, dn) * k, 0.08 * k);   // al / k (1 at the nadir)
	// the pixel across the view (px, the ground's footprint, is stretched along it at grazing views): crowns of 4 pixels
	// and more across, one by one
	float pxa = px / (sqrt(1.0 + al * al) + 0.6);
	float cw = 1.0 - smoothstep(0.22, 0.45, pxa / 8.0);
	if (canopy_mode > 2.5) cw = 1.0;
	else if (canopy_mode > 1.5) cw = 0.0;
	float cf = 0.0, sp = 1.0, tint = 0.5;
	vec3 nc = vec3(0.0, 1.0, 0.0);
	if (cw > 0.0) {
		float H = dot(w, TREE_MID) / total;
		cf = tree_crowns(xz + dn * (H * al), dn, dn - k * g.xz, k, alk, pxa, w, total, nc, sp, tint);
	}
	float lam = min(total * TREE_CELL * TREE_CELL, 1.0) / (TREE_CELL * TREE_CELL);   // trees a m² (one at most a cell)
	vec3 sh = w / max(total, 1.0e-6);
	// the same toward the sun
	vec3 su = vec3(canopy_sun.x, canopy_sun.y, -canopy_sun.z);
	float sl = length(su.xz);
	float ks = su.y > 0.0 ? min(sl / su.y, 12.5) : 12.5;
	float alks = 1.0 / max(1.0 - dot(g.xz, su.xz / max(sl, 1.0e-3)) * ks, 0.08 * ks);
	float hill = smoothstep(-0.02, 0.12, dot(canopy_sun, n));   // (both Godot's axes)
	// Their average light, as they are lit one by one (canopy_light) over a crown's face: the slope's normal bent up
	// (fitted on the crowns lit as their impostors, within 6 % over the sun's and the view's heights and the slopes,
	// docs/essais/forets.md)
	float sd = 0.96 * dot(normalize(mix(n, vec3(0.0, 1.0, 0.0), 0.3)), canopy_sun);
	float dome = (clamp((sd + 0.2) / 1.2, 0.0, 1.0) + 0.07 * clamp(-sd, 0.0, 1.0)) * hill;
	// The crowns' mean area seen along the view, along the sun's rays: upright ellipsoids' shadows on the slope (one by
	// one, as flattened to stay within 6.4 m of L), so the share of the ground they hide and the share they shade.
	vec3 k2 = TREE_FLAT * TREE_FLAT;
	vec3 stretch = alk * sqrt(1.0 + k2 * k * k);
	stretch = mix(stretch, min(stretch, vec3(2.49, 1.94, 2.1)), cw);   // (6.4 m over the mean radius)
	float vis = 1.0 - exp(-lam * dot(sh, TREE_AREA * stretch));
	float shade = lam * dot(sh, TREE_AREA * (alks * sqrt(1.0 + k2 * ks * ks)));
	float near_sun = smoothstep(0.85, 1.0, dot(normalize(vu), su));   // (the sun behind the viewer: the gaps seen are lit)
	float gap_sun = exp(-shade * (1.0 - near_sun));
	float sky = 1.0 - 0.5 * (1.0 - exp(-2.0 * lam * dot(sh, TREE_AREA)));   // the sky seen from a gap
	// (each tree its own shade in its stand's, tree_shade: on average the stand's and a little yellower, v152)
	mediump vec3 leaf = (TREE_PINE * sh.x + TREE_MAPLE * sh.y + TREE_PALM * sh.z)
		* mix(vec3(1.09, 1.07, 0.93), vec3(0.91, 0.94, 1.06), v_fbig.y) * vec3(1.02, 1.025, 0.975) * climate_tint(v_fbig.z);
	// their average: the ground and the crowns as seen from here, f the crowns' share of the light sent back
	mediump vec3 cc = mix(col, leaf, vis);
	float lc = dot(leaf, vec3(0.3, 0.6, 0.1)) * vis, lg = dot(col, vec3(0.3, 0.6, 0.1)) * (1.0 - vis);
	float f = lc / max(lc + lg, 1.0e-6);
	float a = mix(sky, 0.9, f);
	float cov = vis;
	vec3 nb = n;
	if (cw > 0.0) {
		// each crown its own shade: a little lighter or darker, yellower or bluer
		mediump vec3 cr = (sp < 0.5 ? TREE_PINE : (sp < 1.5 ? TREE_MAPLE : TREE_PALM)) * tree_shade(tint, v_fbig.y) * climate_tint(v_fbig.z);
		cc = mix(cc, mix(col, cr, cf), cw);
		// its normal to the slope's as the impostors' (0.6 of it); the shader's z is Godot's -z
		vec3 ng = vec3(nc.x, nc.y, -nc.z);
		nb = normalize(mix(n, ng * inversesqrt(max(dot(ng, ng), 1.0e-6)), 0.4 * cf * cw));
		a = mix(a, mix(sky, 0.9, cf), cw);
		cov = cf;
	}
	// The sun's share for light() (lam x + y + z crown(s), canopy_light): the ground between the crowns lit as often as
	// their shadows miss it; the crowns one by one (their cover, each lit through its normal, none on a slope turned from
	// the sun) or their average (their share f of the light sent back, lit as dome). (Three values held over the
	// lighting, not seven, v150h.)
	canopy = vec3(1.0 - fw + fw * gap_sun * mix(1.0 - f, 1.0 - cov, cw), fw * (1.0 - cw) * f * dome, fw * cw * hill * cov);
	n = normalize(mix(n, nb, fw));
	ao *= mix(1.0, a, fw);
	return mix(col, cc, fw);
}

// (trial « canopée », in light()) The sun's share on the pixel. lam: Lambert on its normal (the crown's, drawn one by one;
// the ground's, further off), s: the same unclamped; canopy: v_canopy (paint_canopy). A crown is lit as its impostor is
// (foliage_impostor.gdshader: wrapped, and the light through its leaves against the sun).
float canopy_light(float lam, float s, vec3 canopy) {
	return lam * canopy.x + canopy.y + canopy.z * (clamp((s + 0.2) / 1.2, 0.0, 1.0) + 0.07 * clamp(-s, 0.0, 1.0));
}

// Forests on the terrain: forest floor under the plants near the camera; beyond the plant range the
// canopy itself is painted (darker, greener crowns at ~8 m and ~30 m), on a wider mask than the
// planted trees so distant mountains read as wooded. fz: where forest can grow (altitude, slope...).
// Trial « canopée »: beyond the trees' impostors the trees themselves, crown by crown (paint_canopy), the forest floor
// under them as near the camera; tree_in: the ground's height (m) and where trees may stand (off rivers, lakes, towns).
// vu: toward the camera (the shader's axes, its length the distance). n, ao: the world normal and the sky occlusion,
// bent by the crowns; canopy: for light().
vec3 paint_forest(vec3 col, vec2 xz, float px, vec3 vu, float alt, float fz, vec2 tree_in, inout vec3 n,
		inout float ao, inout vec3 canopy) {
	if (forest_paint <= 0.0) return col;
	bool trees = canopy_mode > 0.5;
	if (fz <= 0.01 && !(trees && tree_in.y > 0.01)) return col;
	float dist = length(vu);
	float raw = forest_noise(xz);
	float fm = trees && forest_real > 0.5 ? forest_real_value(v_fbig.x, raw, tree_in.x) : smoothstep(0.42, 0.62, raw);
	float near_m = smoothstep(0.40, 0.75, fm);
	if (trees) {
		col = mix(col, col * vec3(0.72, 0.68, 0.6), near_m * fz * forest_paint);   // the forest floor, at any distance
		float fw = smoothstep(0.78 * canopy_start, canopy_start, dist) * forest_paint;
		if (canopy_mode > 1.5) fw = forest_paint;   // (calibration: at any distance)
		if (fw > 0.0 && tree_in.y > 0.01) {
			float t = sqrt(max(1.0 - n.y * n.y, 0.0)) / max(n.y, 0.05);
			vec3 w = tree_weights(tree_in.x, alt, t, fm, v_fbig.y, v_fbig.z) * tree_in.y;
			if (w.x + w.y + w.z > 1.0e-5) col = paint_canopy(col, xz, vu, px, fw, w, n, ao, canopy);
		}
		return col;
	}
	float far_w = smoothstep(380.0, 649.8, dist);
	float fm_near = near_m * fz * forest_paint;
	col = mix(col, col * vec3(0.72, 0.68, 0.6), fm_near * (1.0 - far_w));
	if (far_w > 0.0) {
		// Canopy: soft-edged stands (mask edges broken by a ~30 m noise, wide transition), moderate
		// darkening, crown grain at ~8 m and ~30 m. (Hard, dark 100 m blobs read as stains.)
		mediump vec4 cl = fbm4(xz * qf(0.03) + vec2(5.0, 3.0), px * qf(0.03), 2);
		float far_m = smoothstep(0.24, 0.6, raw + (cl.z - 0.5) * 0.18);
		float fm = far_m * fz * forest_paint * far_w;
		float conifer = smoothstep(0.38, 0.5, alt);
		mediump vec4 cr = fbm4(xz * qf(0.12), px * qf(0.12), 2);
		mediump vec3 crown_c = col * mix(vec3(0.52, 0.64, 0.44), vec3(0.45, 0.57, 0.48), conifer);
		crown_c *= (0.68 + 0.6 * cr.x) * (0.8 + 0.4 * cl.y);   // dark crowns, lit tops: mottled like the near forest
		col = mix(col, crown_c, fm);
	}
	return col;
}


void vertex() {
#ifdef TERRAIN_BAKE
	VERTEX.xz *= bake_expand;
#endif
#ifdef TERRAIN_BAKED
	// Texel centres: the first and last ones lie on the node edges (shared with the neighbours).
	v_buv = (VERTEX.xz / bake_info.x) * ((bake_res - 1.0) / bake_res) + 0.5;
#endif
	vec3 wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
#ifndef TERRAIN_BAKE
	// Distance to the main camera, also in the shadow pass (the shadow map must see the same relief).
	float cam_d = length(wp - MAIN_CAM_INV_VIEW_MATRIX[3].xyz);
	float morph = clamp((cam_d - morph_range.x) / max(morph_range.y - morph_range.x, 1.0), 0.0, 1.0);
	if (morph > 0.0) {
		VERTEX.y += CUSTOM0.x * morph;
		wp.y += CUSTOM0.x * morph;
		vec3 nc = vec3(CUSTOM0.y, sqrt(max(1.0 - CUSTOM0.y * CUSTOM0.y - CUSTOM0.z * CUSTOM0.z, 0.0)), CUSTOM0.z);
		NORMAL = normalize(mix(NORMAL, nc, morph));
	}
#endif
	if (curvature_radius > 0.0) {
		vec2 d = wp.xz - CAMERA_POSITION_WORLD.xz;
		VERTEX.y -= dot(d, d) / (2.0 * curvature_radius);
	}
	v_world = vec3(wp.x + origin_offset.x, wp.y, -(wp.z + origin_offset.y));
	v_fbig = vec3(forest_real > 0.5 ? forest_big(v_world.xz) : 0.5, canopy_mode > 0.5 ? stand_value(v_world.xz) : 0.5,
		canopy_mode > 0.5 ? climate_wet(v_world.xz) : 0.5);   // (trial « forêts réelles »; the stands and the climate, v152)
	v_normal_ws = (MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz;
	v_ao = COLOR.r;
	v_island = vec4(UV, UV2);
	v_hydro = COLOR.gb;
	v_bar = COLOR.a;
	v_ctop = CUSTOM0.w;
	v_place = CUSTOM1;
#if defined(TERRAIN_LITE) || defined(TERRAIN_BAKED)
	v_cloud = cloud_shadow(v_world.xz);   // lite: per vertex (128 m cells, vertices <= 2 m near the camera)
#endif
}

// ---- Dig cells (WorldManager.Dig): hex grid outlines in dig mode, turned soil, holes cut out ----
// The ground of the place the camera is over, per pixel (WorldManager.UpdatePlacePaint): its raster as a texture (RGBA:
// paved, way, field, bare); place_rect.xy its corner in shader xz, .zw one over its size (m). Read at the vertices only,
// 2 m apart, a lane two metres wide between two gardens zigzagged (v89). Elsewhere the vertices' paint (v_place).
uniform sampler2D place_tex : filter_linear_mipmap, repeat_disable;
uniform vec4 place_rect = vec4(0.0);
uniform float place_on = 0.0;

vec4 place_paint(vec2 xz, vec3 n, vec4 vtx, vec2 gdx, vec2 gdy) {
	if (place_on < 0.5) return vtx;
	vec2 uv = (xz - place_rect.xy) * place_rect.zw;
	if (uv.x <= 0.0 || uv.y <= 0.0 || uv.x >= 1.0 || uv.y >= 1.0) return vtx;
	mediump vec4 p = textureGrad(place_tex, uv, gdx * place_rect.zw, gdy * place_rect.zw);
	// none on a cliff, as TerrainBuilders.PaintPlaces does at the vertices: squares, streets and fields fade out from
	// slopes of 24 degrees to 39, paths from 50 to 61, yards from 35 to 50
	float t = length(n.xz) / max(n.y, 0.05);
	float kf = 1.0 - clamp((t - 0.45) / 0.35, 0.0, 1.0);
	float kw = 1.0 - clamp((t - 1.2) / 0.6, 0.0, 1.0);
	float kb = 1.0 - clamp((t - 0.7) / 0.5, 0.0, 1.0);
	return p * vec4(kf, kw, kf, kb);
}

uniform float dig_active = 0.0;            // 0: nothing to do (no dig mode, no dug cell)
uniform float dig_view = 0.0;              // dig mode: outlines of the diggable cells
uniform sampler2D dig_tex : filter_nearest, repeat_disable;   // R: diggable (0.5 sand / 1 grass), G: dig state / 3
uniform vec2 dig_origin;                   // axial (q, r) of texel (0, 0)
uniform vec2 dig_world_offset;             // floating origin (shader xz -> world)
uniform vec3 dig_target;                   // aimed cell (q, r), z: 1 = can dig, -1 = cannot, 0 = none
uniform vec2 dig_player;                   // world xz of the player (outline fade)
uniform float dig_s = 1.08;
uniform float dig_hex_r = 1.0;

// Cell of a world point (flat-top hex lattice, cube rounding); local = offset from the cell centre.
vec2 dig_cell(vec2 w, out vec2 local) {
	float qf = w.x / (1.5 * dig_s);
	float rf = w.y / (1.7320508 * dig_s) - qf * 0.5;
	float sf = -qf - rf;
	float rq = round(qf), rr = round(rf), rs = round(sf);
	float dq = abs(rq - qf), dr = abs(rr - rf), ds = abs(rs - sf);
	if (dq > dr && dq > ds) rq = -rr - rs;
	else if (dr > ds) rr = -rq - rs;
	local = w - vec2(1.5 * dig_s * rq, 1.7320508 * dig_s * (rr + rq * 0.5));
	return vec2(rq, rr);
}

float dig_hexdist(vec2 local) {   // flat-top hex "radius" (apothem units)
	vec2 p = abs(local);
	return max(dot(p, vec2(0.8660254, 0.5)), p.y);
}

vec4 dig_texel(vec2 qr) {
	vec2 t = qr - dig_origin;
	if (t.x < 0.0 || t.y < 0.0 || t.x >= 64.0 || t.y >= 64.0) return vec4(0.0);
	return texelFetch(dig_tex, ivec2(t), 0);
}

float dig_state_depth(float s) { return s > 2.5 ? 1.1 : (s > 1.5 ? 0.45 : 0.0); }

float dig_seg(vec2 p, vec2 b) {
	float t = clamp(dot(p, b) / dot(b, b), 0.0, 1.0);
	return length(p - b * t);
}

// Signed distance to the triangle (0, 0), b, c (negative inside).
float dig_tri(vec2 p, vec2 b, vec2 c) {
	float d = min(dig_seg(p, b), min(dig_seg(p, c), dig_seg(p - b, c - b)));
	float c1 = b.x * p.y - b.y * p.x, c2 = (c.x - b.x) * (p.y - b.y) - (c.y - b.y) * (p.x - b.x), c3 = -c.x * (p.y - c.y) + c.y * (p.x - c.x);
	bool inside = (c1 >= 0.0 && c2 >= 0.0 && c3 >= 0.0) || (c1 <= 0.0 && c2 <= 0.0 && c3 <= 0.0);
	return inside ? -d : d;
}

// Depth of the dug ground below the terrain (same function as WorldManager.DigDepth): bowl of the
// cell, trench toward each dug neighbour, fill between the cell and two dug neighbours that touch.
float dig_depth(vec2 xz) {
	if (dig_active < 0.5) return 0.0;
	vec2 local;
	vec2 qr = dig_cell(xz + dig_world_offset, local);
	vec4 tx = dig_texel(qr);
	float s0 = round(tx.g * 3.0);
	if (s0 < 1.5) return 0.0;
	float d0 = dig_state_depth(s0);
	float pa = tx.b, pb = fract(pa * 7.31 + 0.37);
	float th = atan(local.y, local.x);
	float rad = dig_hex_r * (0.62 + 0.12 * pb) * (1.0 + 0.1 * sin(2.0 * th + pa * 12.566371) + 0.07 * sin(3.0 * th + pa * 6.2831853) + 0.04 * sin(5.0 * th + pb * 6.2831853));
	rad = min(rad, dig_s * 0.8660254 - 0.06);
	float depth = d0 * (1.0 - smoothstep(0.42, 1.0, length(local) / rad));
	const vec2 nb[6] = vec2[6](vec2(1.0, 0.0), vec2(0.0, 1.0), vec2(-1.0, 1.0), vec2(-1.0, 0.0), vec2(0.0, -1.0), vec2(1.0, -1.0));
	vec2 o[6];
	float dn[6];
	for (int k = 0; k < 6; k++) {
		o[k] = vec2(1.5 * dig_s * nb[k].x, 1.7320508 * dig_s * (nb[k].y + nb[k].x * 0.5));
		dn[k] = dig_state_depth(round(dig_texel(qr + nb[k]).g * 3.0));
	}
	for (int k = 0; k < 6; k++) {
		if (dn[k] <= 0.0) continue;
		float md = min(d0, dn[k]);
		depth = max(depth, md * (1.0 - smoothstep(0.26, 0.53, dig_seg(local, o[k]))));
		int k2 = (k + 1) % 6;
		if (dn[k2] > 0.0) depth = max(depth, min(md, dn[k2]) * (1.0 - smoothstep(-0.05, 0.24, dig_tri(local, o[k], o[k2]))));
	}
	return depth;
}

// True where the ground is dug out (the hole mesh draws the dug surface there).
bool dig_cut(vec2 xz) { return dig_depth(xz) > 0.012; }

vec3 dig_apply(vec3 col, vec2 xz) {
	if (dig_active < 0.5) return col;
	vec2 w = xz + dig_world_offset, local;
	vec2 qr = dig_cell(w, local);
	vec4 tx = dig_texel(qr);
	float hd = dig_hexdist(local);
	float apo = dig_s * 0.8660254;
	float fw = fwidth(hd) + 1e-4;
	vec2 gx = dFdx(xz) * 0.5, gy = dFdy(xz) * 0.5;   // uniform control flow (texture read below in a branch)
	// Turned soil (and the trampled ring around a hole): the dirt photo, darker and moist.
	float state = tx.g * 3.0;
	if (state > 0.5) {
		// Ragged edge: soil thrown around, not a clean hexagon.
		float rag = (vnoise4(xz * 2.2).r - 0.5) * 0.35 + (vnoise4(xz * 6.0 + vec2(3.0, 7.0)).g - 0.5) * 0.15;
		float inner = smoothstep(apo * 1.02, apo * 0.8, hd + rag);
		// Sand cells (mask R = 0.5): churned damp sand; others: dirt.
		bool sandc = tx.r > 0.25 && tx.r < 0.75;
		vec3 soil = sandc ? textureGrad(ground_albedo, vec3(xz * 0.25, 4.0), gx * 0.5, gy * 0.5).rgb * vec3(0.72, 0.66, 0.6)
			: textureGrad(ground_albedo, vec3(xz * 0.5, 3.0), gx, gy).rgb * vec3(0.62, 0.55, 0.48);
		col = mix(col, soil, inner * 0.92);
	}
	if (dig_view > 0.5) {
		float fade = 1.0 - smoothstep(9.0, 15.0, distance(w, dig_player));
		bool target = dig_target.z != 0.0 && all(equal(qr, dig_target.xy));
		if (tx.r > 0.0 && fade > 0.0) {
			// Faint outline on the diggable cells only.
			// Thin, faint chalk line along the cell edge (both neighbours draw half of it).
			float line = 1.0 - smoothstep(0.012, 0.012 + fw * 1.5, apo - hd);
			col = mix(col, col * 1.35 + vec3(0.06, 0.055, 0.04), line * 0.55 * fade);
		}
		if (target) {
			vec3 tc = dig_target.z > 0.0 ? vec3(0.35, 1.0, 0.4) : vec3(1.0, 0.3, 0.25);
			float line = 1.0 - smoothstep(0.035, 0.035 + fw * 1.5, apo - hd);
			col = mix(col, tc * 0.9, line * 0.7);
			col *= mix(vec3(1.0), mix(vec3(1.0), tc, 0.25), step(hd, apo));   // light tint inside
		}
	}
	return col;
}
