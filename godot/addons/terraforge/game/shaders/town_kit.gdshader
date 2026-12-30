// The town kit (tools/kit/town_kit.py, docs/KIT_VILLE.md): one material for every piece. Each face picks its layer of
// the texture arrays in UV2.x (0 plaster, 1 stone, 2 brick, 3 planks, 4 dark wood, 5 roof tiles, 6 thatch, 7 paving,
// 8 louvres, 9 glass, 10 plain cloth, 11 iron, 12 rope, 13 floor tiles, 14 the plinths' stone); UV in metres / 2. The building's own colours: `tint` (walls,
// where the albedo's alpha says the plaster shows) and `paint` (shutters, awnings: louvres and plain), per instance;
// the mesh's vertex colour multiplies `tint`. Weathering: damp and dirt up the foot of the walls (UV2.y: height of the
// vertex above the ground, plus `base_height`).
// Merged pieces (`merged`, the towns' chunks, WorldManager.Kit): the paint packed in CUSTOM0.x, the building's centre
// (x, z, in the mesh's frame) in CUSTOM0.yz; a building is drawn only while its centre is between `cut_lo` and
// `cut_hi` from the camera, so that the near, middle and far versions of a building take over from one another
// whole, without ever showing two at once (its vertices are folded to a point otherwise).
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_back, diffuse_lambert, specular_schlick_ggx;

#include "res://addons/terraforge/game/shaders/sea_swell.gdshaderinc"

uniform sampler2DArray kit_albedo : source_color, filter_linear_mipmap, repeat_enable;
uniform sampler2DArray kit_normal : hint_normal, filter_linear_mipmap, repeat_enable;
// The mega pack's own textures (tools/megapack/mp_textures.py, docs/MEGAPACK.md): the faces numbered 50 and over
uniform sampler2DArray pack_albedo : source_color, filter_linear_mipmap, repeat_enable;
uniform sampler2DArray pack_normal : hint_normal, filter_linear_mipmap, repeat_enable;
uniform float normal_strength = 1.0;
uniform float dirt = 1.0;
uniform bool merged = false;
// The mega pack in the wild (WorldManager.RichNature; 0 in the places): how much of its light it keeps there, its stones,
// its logs as dark as the island's own ground under the trees, each thing's own tone in the vertex colour
uniform float wild = 0.0;
// The roofs' tiles each house its own (the « décor riche », RichDecor; KitColours.RoofMoods, the far version's the same):
// fresh from the kiln, browned, bleached, old and grey
uniform float roof_moods = 0.0;

// (their indices fixed: town_kit_glass.gdshader, the merged meshes' second surface, reads cut_lo and cut_hi at the same
// ones; at its own, 0 and 1, it read other values and its panes were never drawn, v99)
instance uniform vec4 tint : source_color, instance_index(0) = vec4(1.0);
instance uniform vec4 paint : source_color, instance_index(1) = vec4(0.30, 0.42, 0.36, 1.0);
instance uniform float base_height : instance_index(2) = 0.0;   // the piece's base above the ground (storey x 3 m)
instance uniform float v_offset : instance_index(3) = 0.0;      // texture continuity from one storey to the next
instance uniform float cut_lo : instance_index(4) = 0.0;
instance uniform float cut_hi : instance_index(5) = 1.0e9;
// The middle version of a square (v102): the buildings of each of its quarters whose near version is built (near_ready,
// 1 or 0 by quarter: x then z halves) left to it within quarter_cut, the others drawn; it was the whole square, once
// all its quarters were built, and each quarter coming within reach turned the whole square back to its middle version
// while it was built: the windows and shutters of the house one looked at flickered (the player, v101: « les fenêtres
// et volets peuvent comme disparaître un court instant, comme si ça clignotait »)
instance uniform vec4 near_ready : instance_index(6) = vec4(0.0);
instance uniform float quarter_cut : instance_index(7) = 0.0;
// A door's leaf turning on its own (WorldManager.Doors, TurnLeaf, v110): its hinge in its place's frame (x, z), the cosine
// and sine of its turn about the upright. The leaf is built shut, as in its square's merged mesh, and turned here: its
// planks, tints and building the same as it turns (moved by its node, they changed, the player's v109 capture).
instance uniform vec4 door_turn : instance_index(8) = vec4(0.0, 0.0, 1.0, 0.0);

varying float v_layer;
varying float v_h;
varying vec3 v_paint;
varying vec3 v_tint;
varying float v_kind;   // merged: CUSTOM0.w (-1 a hut's window, -2 a shop front; a door's leaf its id), else 0
// Natural tints (v106, the player: « faire varier teintes naturelles ... éviter les répétitions (pour toutes textures) »):
// the world position (the floating origin's offset added, as the terrain's: patterns of periods dividing 65536 m carry on
// across its shifts) and the building's own draw (0..1, from its centre)
global uniform vec2 origin_offset;
// the on-device cost breakdown's switches (UI/Benchmark.cs, v110): y the paving's hex tiling, z the natural tints
global uniform vec4 td_bench;
// the night (v119, WorldManager.DayCycle): 0 by day, 1 at night: the windows of one house in two lit from inside;
// the light inside (v120): the sky's and the lamps', as town_kit_glass.gdshader's, its far window's look the same
global uniform float night_lights;
global uniform vec3 room_sky;
global uniform vec3 room_lamp;
varying vec3 v_wpos;
// (flat: a building's own draw, not interpolated: the hash's few low bits put it right on the planks' rounding, and
// interpolated it flipped from row to row of pixels, a deck drawn in stripes, v108)
varying flat float v_bld;
// the building's kind of plank (v109: CUSTOM1.x, KitWood.PlankKind: its upkeep), merged meshes only; 0 the player's
varying flat float v_wood;
// the draw of its boards (v109, CUSTOM1.yz, KitInst.Deal: a walkway's, a pier's, a rope bridge's, one along it, its
// stretches each with its centre; 0: by the building's centre, v_bld)
varying flat float v_deal;
// a wooden house's door's leaf (v110: CUSTOM1.w, KitInst.Leaf / Door, w_door_leaf), painted
varying flat float v_leaf;

vec3 srgb_to_linear(vec3 c) {
	return mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(0.04045, c));
}

vec3 unpack_rgb(float f) {
	float v = floor(f + 0.5);
	float r = floor(v / 65536.0);
	float g = floor((v - r * 65536.0) / 256.0);
	float b = v - r * 65536.0 - g * 256.0;
	return vec3(r, g, b) / 255.0;
}

// The doors whose leaves turn on their own (WorldManager.Doors, v98: the player opens them): up to 16 ids (CUSTOM0.w of a
// leaf, KitDoor.Id), their leaves left out of the merged meshes meanwhile; 0: none.
global uniform vec4 hidden_doors_a;
global uniform vec4 hidden_doors_b;
global uniform vec4 hidden_doors_c;
global uniform vec4 hidden_doors_d;

bool hidden_door(float id) {
	vec4 v = vec4(id);
	return any(lessThan(abs(hidden_doors_a - v), vec4(0.5))) || any(lessThan(abs(hidden_doors_b - v), vec4(0.5)))
		|| any(lessThan(abs(hidden_doors_c - v), vec4(0.5))) || any(lessThan(abs(hidden_doors_d - v), vec4(0.5)));
}

// A lattice hash (no sine: steady on mobile GPUs), and value noise on a lattice of `per` cells (its period).
float hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}

// the light inside a house (its lamps out at night in one house in two, by its seed: the same as town_kit_glass.gdshader's
// and as WorldManager.HouseLitAtNight's, no window turning on or off at the hand-over between versions)
vec3 inside_light(float bld) {
	return room_sky + room_lamp * mix(1.0, step(fract(bld * 53.17), 0.55), night_lights);
}

vec3 roof_mood(float bld) {
	float r = fract(bld * 7.77);
	return r < 0.26 ? vec3(1.0) : r < 0.55 ? vec3(0.80, 1.12, 1.45) : r < 0.80 ? vec3(0.90, 1.55, 2.30) : vec3(0.56, 1.08, 1.95);
}

float vnoise(vec2 p, float per) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	float a = hash12(mod(i, per)), b = hash12(mod(i + vec2(1.0, 0.0), per));
	float c = hash12(mod(i + vec2(0.0, 1.0), per)), d = hash12(mod(i + vec2(1.0, 1.0), per));
	return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

// Planks and dark wood (v108, v109): each wood layer a store of PLANKS boards of one photo side by side (terraforge assets
// planks); each board of a face (PLANKS across a tile of 2 m: 16.7 cm each) takes one of them, shifted along its length.
// The store's twelve are dealt as a deck in each run of twelve boards (a random start and step: two boards side by side
// never the same; the player, v108: « planches répétées, mêmes textures »), from an integer hash (the float one drew a
// staircase down a shed's boards). A building's planks are all of its kind (v109, its upkeep: v_wood), no board of
// another wood among them (« uniformiser : les plus claires font penser à des réparations mais ça détonne »).
const float PLANKS = 12.0;
const int PERM_MUL[4] = {1, 5, 7, 11};

uint pcg(uint v) {
	uint st = v * 747796405u + 2891336453u;
	uint w = ((st >> ((st >> 28u) + 4u)) ^ st) * 277803737u;
	return (w >> 22u) ^ w;
}

// (the column a board of a run of twelve takes: the run's random start and step through the store)
int deal_col(int blk, int pos, uint id, uint lay) {
	uint hb = pcg(uint(blk) * 1664525u ^ id * 1013904223u ^ lay * 69069u);
	return (int((hb >> 2u) % 12u) + PERM_MUL[int(hb & 3u)] * pos) % 12;
}

vec2 plank_uv(vec2 uv, float layer, float bld, float deal) {
	float bi = floor(uv.x * PLANKS);
	float fx = uv.x * PLANKS - bi;
	int b = int(bi);
	int blk = b >= 0 ? b / 12 : -((-b - 1) / 12) - 1;
	int pos = b - blk * 12;
	uint id = deal > 0.5 ? uint(deal) + 4096u : uint(int(floor(bld * 4096.0 + 0.5)));
	uint lay = uint(int(layer));
	int col = deal_col(blk, pos, id, lay);
	// (the first two boards of a run swapped where the first would take the column of the board before it, the last of
	// the run before: two boards side by side never the same across two runs either, v109, the player: « que deux
	// planches voisines n'aient pas la même texture »; the pieces number their boards on along a walkway, a pier, a
	// facade, KitInst.UOff)
	if (pos < 2 && deal_col(blk, 0, id, lay) == deal_col(blk - 1, 11, id, lay)) col = deal_col(blk, 1 - pos, id, lay);
	float vo = float(pcg(uint(b) * 2654435761u ^ id * 40503u ^ lay * 977u) >> 8u) / 16777216.0;
	return vec2((float(col) + fx) / PLANKS, uv.y + vo * 7.0);
}

// ---- Paving (v109, the player: « éviter la répétition des pavés »): hex-tiled as the terrain's grounds (each corner of a
// grid of triangles a tile across its own random piece of the photo, turned a quarter at random, the three met along the
// joints), the cobbles' lightness for their heights (lighter than their joints).
vec2 hx_hash(vec2 v) {
	vec3 p3 = fract(vec3(v.xyx) * vec3(0.1031, 0.1030, 0.0973));
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.xx + p3.yz) * p3.zy);
}

vec3 hx_piece(vec2 v) {
	vec2 h = hx_hash(mod(v, 256.0));
	return vec3(h, floor(fract(h.x * 7.13 + h.y * 3.71) * 4.0));
}

vec2 hx_turn(vec2 p, float t) {
	if (t < 0.5) return p;
	if (t < 1.5) return vec2(-p.y, p.x);
	if (t < 2.5) return -p;
	return vec2(p.y, -p.x);
}

vec4 hx_read(float layer, vec2 uv, vec3 pc, vec2 gx, vec2 gy) {
	return textureGrad(kit_albedo, vec3(hx_turn(uv, pc.z) + pc.xy, layer), hx_turn(gx, pc.z), hx_turn(gy, pc.z));
}

vec4 hx_tex(float layer, vec2 uv, vec2 gx, vec2 gy, out vec3 dom) {
	vec2 sk = vec2(uv.x - 0.5 * uv.y, uv.y);
	vec2 b = floor(sk);
	vec2 f = sk - b;
	float s = step(1.0, f.x + f.y);
	vec3 w = s > 0.5 ? vec3(f.x + f.y - 1.0, 1.0 - f.y, 1.0 - f.x) : vec3(1.0 - f.x - f.y, f.x, f.y);
	vec3 p1 = hx_piece(b + vec2(s)), p2 = hx_piece(b + vec2(1.0, 0.0)), p3 = hx_piece(b + vec2(0.0, 1.0));
	vec4 c1 = hx_read(layer, uv, p1, gx, gy), c2 = hx_read(layer, uv, p2, gx, gy), c3 = hx_read(layer, uv, p3, gx, gy);
	vec3 lum = vec3(dot(c1.rgb, vec3(0.3, 0.59, 0.11)), dot(c2.rgb, vec3(0.3, 0.59, 0.11)), dot(c3.rgb, vec3(0.3, 0.59, 0.11)));
	vec3 hgt = clamp((lum - 0.08) * 2.5, 0.0, 1.0);
	vec3 a = w * (1.0 + 2.0 * hgt);
	vec3 k = max(a - (max(a.x, max(a.y, a.z)) - 0.3), 0.0);
	k /= k.x + k.y + k.z;
	dom = k.x >= k.y && k.x >= k.z ? p1 : (k.y >= k.z ? p2 : p3);
	return c1 * k.x + c2 * k.y + c3 * k.z;
}

void vertex() {
	v_layer = UV2.x;
	v_wood = merged ? floor(CUSTOM1.x * 255.0 + 0.5) : 0.0;
	v_deal = merged ? floor(CUSTOM1.y * 255.0 + 0.5) * 256.0 + floor(CUSTOM1.z * 255.0 + 0.5) : 0.0;
	v_leaf = merged ? CUSTOM1.w : 0.0;
	vec3 wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	v_wpos = vec3(wp.x + origin_offset.x, wp.y, wp.z + origin_offset.y);
	v_h = UV2.y + base_height;
	v_kind = 0.0;
	if (merged) {
		v_kind = CUSTOM0.w;
		// (both colours stored in sRGB, as the plans give them)
		v_paint = srgb_to_linear(unpack_rgb(CUSTOM0.x));
		v_tint = srgb_to_linear(COLOR.rgb);
		vec3 c = (MODEL_MATRIX * vec4(CUSTOM0.y, 0.0, CUSTOM0.z, 1.0)).xyz;
		v_bld = hash12(mod(floor(c.xz + origin_offset + 0.5), 4096.0) + vec2(3.0, 7.0));
		// (the main camera's position, also in the shadow passes, whose own camera is the light's; less how much
		// further than a house its building hands over, 1 - COLOR.a times 64 m: a fort's details from further, v103)
		// (never under 0: within its reach of its centre it was, under cut_lo, and the fort vanished as one came near
		// it, the player's v103 capture: « les murs du fort disparaissent à proximité »)
		float d = max(length(c.xz - MAIN_CAM_INV_VIEW_MATRIX[3].xz) - (1.0 - COLOR.a) * 64.0, 0.0);
		// (what floats: CUSTOM0.w -3 less its share of the swell, KitInst.Share)
		if (CUSTOM0.w < -3.001) VERTEX.y -= (CUSTOM0.w + 3.0) * sea_rise(wp.xz, MAIN_CAM_INV_VIEW_MATRIX[3].xz);
		if (d < cut_lo || d >= cut_hi) VERTEX = vec3(0.0);
		if (quarter_cut > 0.0 && d < quarter_cut) {
			// (the quarters as KitMesher cuts the squares: 32 m by the building's centre, the place's frame)
			int qx = int(floor(CUSTOM0.y / 32.0)) - 2 * int(floor(CUSTOM0.y / 64.0));
			int qz = int(floor(CUSTOM0.z / 32.0)) - 2 * int(floor(CUSTOM0.z / 64.0));
			if (near_ready[qx + 2 * qz] > 0.5) VERTEX = vec3(0.0);
		}
		// a door's leaf (CUSTOM0.w: its id) while it turns on its own
		if (CUSTOM0.w > 0.5 && hidden_door(CUSTOM0.w)) VERTEX = vec3(0.0);
		// that leaf on its own: turned about its hinge (its tints taken above where it stands shut)
		if (door_turn.w != 0.0) {
			vec2 o = VERTEX.xz - door_turn.xy;
			VERTEX.xz = door_turn.xy + vec2(o.x * door_turn.z + o.y * door_turn.w, -o.x * door_turn.w + o.y * door_turn.z);
			NORMAL.xz = vec2(NORMAL.x * door_turn.z + NORMAL.z * door_turn.w, -NORMAL.x * door_turn.w + NORMAL.z * door_turn.z);
			TANGENT.xz = vec2(TANGENT.x * door_turn.z + TANGENT.z * door_turn.w, -TANGENT.x * door_turn.w + TANGENT.z * door_turn.z);
		}
	} else {
		// (the instance uniforms are source_color: already linear)
		v_paint = paint.rgb;
		v_tint = tint.rgb * COLOR.rgb;
		v_bld = hash12(mod(floor(MODEL_MATRIX[3].xz + origin_offset + 0.5), 4096.0) + vec2(3.0, 7.0));
	}
}

// The coverage of [a, b] in a pixel w wide about x (a box filter: an edge never steps).
float span(float x, float a, float b, float w) {
	return clamp((min(x + 0.5 * w, b) - max(x - 0.5 * w, a)) / max(w, 1e-5), 0.0, 1.0);
}

// A middle version's pane (layers 30, 31: town_kit.py, framed_pane): its frame of dark wood and its glazing bars drawn
// on it, as the near version's frame() lays them (6 cm round it, a mullion of 4 cm, transoms of 3.6 cm), box-filtered
// (no shimmer as they thin out far off). kind 1: a window, 0.9 x 1.4 m, 2 x 3 panes; 2: a French window, 1 x 2.3 m,
// 2 x 4. (UV in metres / 2 from its lower left corner; the storeys' texture offset, 1.5 a storey, taken off modulo 3 m.)
float frame_cover(vec2 uv, float kind) {
	vec2 p = vec2(uv.x * 2.0, mod(uv.y * 2.0, 3.0));
	vec2 w = fwidth(p);
	float W = kind < 1.5 ? 0.9 : 1.0, H = kind < 1.5 ? 1.4 : 2.3, n = kind < 1.5 ? 3.0 : 4.0, fw = 0.06;
	float c = max(max(span(p.x, 0.0, fw, w.x), span(p.x, W - fw, W, w.x)), max(span(p.y, 0.0, fw, w.y), span(p.y, H - fw, H, w.y)));
	c = max(c, span(p.x, W * 0.5 - 0.021, W * 0.5 + 0.021, w.x));
	for (float j = 1.0; j < 3.5; j += 1.0) {
		if (j < n) c = max(c, span(p.y, H * j / n - 0.018, H * j / n + 0.018, w.y));
	}
	return c;
}

// A face of the mega pack (its layer from 50 on, `k` counted from there): its own array; the plaster in the house's
// colour, the painted boards and the cloth's stripes in its paint, where the albedo's alpha says so; the light its
// surroundings hide from it baked at its vertices (`shade`).
void pack_face(float k, float shade, vec2 uv, out vec3 col, out vec3 nm, out float rough, out float spec) {
	vec4 a = texture(pack_albedo, vec3(uv, k));
	col = mix(a.rgb, a.rgb * (k > 1.5 && k < 3.5 ? v_paint : (wild > 0.0 ? vec3(1.0) : v_tint)), a.a);
	// (the rubble as dark as the kit's own stone, the dressed limestone a little less white: they glared in the sun)
	col *= k < 0.5 ? vec3(0.76, 0.75, 0.75) : (k > 12.5 && k < 13.5 ? vec3(0.86, 0.85, 0.84) : (k < 1.5 ? vec3(0.93) : vec3(1.0)));
	if (roof_moods > 0.5 && k > 5.5 && k < 6.5) col *= roof_mood(v_bld);   // (the roofs' edges and ridges with their tiles; a jar its own clay)
	// (patches of a few metres on the walls and the stones, and each building a little its own, as the kit's natural tints)
	if ((k < 1.5 || k > 8.5) && td_bench.z > 0.5) {
		vec2 p = vec2(v_wpos.x + v_wpos.z, v_wpos.y + 0.5 * (v_wpos.x - v_wpos.z));
		float big = vnoise(p * 0.25, 64.0);
		col *= 1.0 + (big - 0.5) * 0.20 + (v_bld - 0.5) * 0.12;
	}
	// (the foot of the walls as the kit's: splashes, damp)
	float foot = (1.0 - smoothstep(0.0, 1.1, v_h)) * dirt * (k < 1.5 ? 0.6 : 0.25);
	col *= mix(vec3(1.0), vec3(0.72, 0.74, 0.66), foot);
	col *= mix(0.35, 1.0, shade);
	if (wild > 0.0) col *= v_tint * wild;
	nm = texture(pack_normal, vec3(uv, k)).rgb;
	bool metal = k > 6.5 && k < 7.5;
	rough = metal ? 0.42 : (k > 15.5 && k < 16.5 ? 0.62 : 0.88);
	spec = metal ? 0.65 : 0.25;
}

void fragment() {
	float layer = floor(v_layer + 0.5);
	// (the pack's faces carry in the fraction the light baked at their vertices, 1 on the kit's own)
	float shade = clamp(1.0 + (v_layer - layer) * 2.5, 0.0, 1.0);
	if (layer > 70.5) {
		// still water in a trough, a fountain, a barrel (71); a bottle's glass (72)
		bool water = layer < 71.5;
		vec2 p = v_wpos.xz * 9.0;
		// (its ripples through the relief map: NORMAL itself written, it had to be kept apart on every wall)
		if (water) { NORMAL_MAP = vec3(0.5 + 0.010 * (sin(p.x + TIME * 1.3) + sin(p.y * 1.7 - TIME)), 0.5 + 0.010 * (cos(p.y + TIME * 1.1) + sin(p.x * 1.4 + TIME * 0.8)), 1.0); NORMAL_MAP_DEPTH = 1.0; }
		ALBEDO = water ? vec3(0.035, 0.085, 0.080) : vec3(0.030, 0.105, 0.045);
		ROUGHNESS = 0.08;
		SPECULAR = 0.65;
		METALLIC = 0.0;
	} else if (layer > 69.5) {
		// the panes of the pack's lanterns: horn and flame, lit at night
		ALBEDO = vec3(0.62, 0.47, 0.26) * mix(0.55, 1.0, shade);
		EMISSION = vec3(1.0, 0.52, 0.17) * mix(0.10, 1.7, night_lights);
		ROUGHNESS = 0.45;
		SPECULAR = 0.4;
		METALLIC = 0.0;
	} else if (layer > 49.5) {
		vec3 pc, pn;
		float pr, ps;
		pack_face(layer - 50.0, shade, UV + vec2(0.0, v_offset), pc, pn, pr, ps);
		ALBEDO = pc;
		NORMAL_MAP = pn;
		NORMAL_MAP_DEPTH = normal_strength;
		ROUGHNESS = pr;
		SPECULAR = ps;
		METALLIC = 0.0;
		AO = shade;
	} else {
		// a roof of wooden shingles (v158): its face's layer 40 to 45, the texture's 20 to 25 (KitAssembler.Roof,
		// RealProportions.Shingles: the freshest in the rich quarters), a roof as the tiles' (5) otherwise
		float shingles = -1.0;
		if (layer > 39.5 && layer < 45.5) { shingles = layer - 20.0; layer = 5.0; }
		float framed = 0.0;
		if (layer > 29.5) { framed = layer - 29.0; layer = 9.0; }
		// an inner face of plaster (its layer + 16: walls inside, partitions, ceilings, flues): whitewashed, no damp,
		// not in the facade's colour (v97)
		bool inner = layer > 15.5;
		if (inner) layer -= 16.0;
		vec2 uv = UV + vec2(0.0, v_offset);
		// (the gradients of the face's own coordinates: the planks' remapped ones jump from board to board)
		vec2 uv_dx = dFdx(uv), uv_dy = dFdy(uv);
		// (the texture's layer: the planks of the building's kind, layers 3 and 15..19; else the face's own)
		float tl = layer;
		if (shingles > 0.0) tl = shingles;
		if (layer > 2.5 && layer < 3.5 && v_wood > 0.5) tl = 14.0 + v_wood;
		if (layer > 2.5 && layer < 4.5) uv = plank_uv(uv, layer, v_bld, v_deal);
		vec3 hdom = vec3(0.0);
		bool paved = layer > 6.5 && layer < 7.5 && td_bench.y > 0.5;
		vec4 a = paved ? hx_tex(tl, uv, uv_dx, uv_dy, hdom) : textureGrad(kit_albedo, vec3(uv, tl), uv_dx, uv_dy);
		// (its relief read here, with its colour, not at the end: kept until then, its coordinates and their gradients put the
		// phone's GPU short of registers, 26 cycles a pixel for 21, docs/essais/malioc/v159.json; the light baked at its
		// vertices the same)
		NORMAL_MAP = paved ? textureGrad(kit_normal, vec3(hx_turn(uv, hdom.z) + hdom.xy, tl), hx_turn(uv_dx, hdom.z), hx_turn(uv_dy, hdom.z)).rgb
			: textureGrad(kit_normal, vec3(uv, tl), uv_dx, uv_dy).rgb;
		vec3 col = a.rgb * mix(0.35, 1.0, shade);
		bool painted = (layer > 7.5 && layer < 8.5) || (layer > 9.5 && layer < 10.5);
		vec3 t = painted ? v_paint : (wild > 0.0 ? vec3(1.0) : v_tint);
		if (inner) t = vec3(0.97, 0.93, 0.84);   // (warm: the sky's light in the house is blue)
		col = mix(col, col * t, a.a);
		if (roof_moods > 0.5 && !inner && shingles < 0.0 && layer > 4.5 && layer < 5.5) col *= roof_mood(v_bld);
		// A wooden house's door painted in its shutters' colour (v110, the player: « les portes des bâtiments tout en bois
		// devraient être mieux distinguées »: its boards of its walls' wood, it was lost in them), the grain through the
		// paint, fresher the better kept its place (its kind of plank: new 0.9 .. rotting 0.25); its battens bare dark wood.
		if (v_leaf > 0.5 && layer > 2.5 && layer < 3.5) {
			float lum = dot(col, vec3(0.3, 0.59, 0.11));
			float keep = v_wood < 0.5 ? 0.85 : v_wood < 1.5 ? 0.9 : v_wood < 2.5 ? 0.75 : v_wood < 3.5 ? 0.55 : v_wood < 4.5 ? 0.35 : 0.25;
			col = mix(col, v_paint * (0.35 + 1.6 * lum), keep);
		}
		// Natural tints (v106): over a wall or a roof, patches of a few metres lighter or darker, warmer or greyer, and
		// finer ones about a stone or a tile across, not in step with the 2 m the textures repeat over (the same stones
		// side by side no longer the same colour), and each building a little its own (its stone from another bed, its
		// roof weathered otherwise). Stone, brick, roof tiles, thatch, paving and the plinth most; wood and plaster a little.
		// (p: the position on a plane any face sees unfolded; cells of 4 m and 0.5 m on lattices of 64 and 512: 256 m)
		// (the wood a third: its boards of one kind, v109, an uneven tint over them read as boards of other woods)
		float nat = layer > 0.5 && layer < 2.5 || layer > 4.5 && layer < 7.5 || layer > 13.5 ? 1.0
			: (layer > 2.5 && layer < 4.5 ? 0.3 : (layer < 0.5 ? 0.4 : 0.0));
		if (inner || td_bench.z < 0.5) nat = 0.0;
		if (nat > 0.0) {
			vec2 p = vec2(v_wpos.x + v_wpos.z, v_wpos.y + 0.5 * (v_wpos.x - v_wpos.z));
			float big = vnoise(p * 0.25, 64.0);
			float small = vnoise(p * 2.0 + 17.0, 512.0);
			float val = (big - 0.5) * 0.22 + (small - 0.5) * 0.16 + (v_bld - 0.5) * 0.14;
			float warm = (small - big) * 0.5 + (fract(v_bld * 7.31) - 0.5) * 0.6;
			col *= (1.0 + val * nat) * mix(vec3(1.0), vec3(1.05, 1.0, 0.92), warm * nat);
		}
		// the foot of the walls: darker and greener over the first metre (splashes, damp), stone and plaster most
		bool wall = !inner && (layer < 2.5 || layer > 6.5 && layer < 7.5 || layer > 13.5);
		float foot = (1.0 - smoothstep(0.0, 1.1, v_h)) * dirt * (wall ? 1.0 : 0.5) * (inner ? 0.0 : 1.0);
		col = mix(col, col * vec3(0.72, 0.74, 0.66), foot * 0.6);
		if (wild > 0.0) col *= v_tint * wild;
		AO = shade;
		ALBEDO = col;
		NORMAL_MAP_DEPTH = normal_strength;
		float glassy = layer > 8.5 && layer < 9.5 ? 1.0 : 0.0;
		// a pane past 40 m (the middle version keeps them here): a far window's look, as town_kit_glass.gdshader's (its
		// glass lifted toward grey, a dim inside behind it), the hand-over between the two unseen
		if (glassy > 0.5 && v_kind < -0.5 && v_kind > -2.5) {
			// a hut's window or a shop front: open, no pane (v104), a dim inside as town_kit_glass.gdshader's open_albedo
			// and open_emit
			ALBEDO = vec3(0.02, 0.018, 0.015);
			EMISSION = mix(vec3(0.055, 0.045, 0.035), vec3(0.45 * 0.4 * 0.8), night_lights) * inside_light(v_bld);
			glassy = 0.0;
		} else if (glassy > 0.5) {
			ALBEDO = mix(col, vec3(0.12, 0.125, 0.13), 0.5);
			EMISSION = mix(vec3(0.07, 0.065, 0.06), vec3(0.45 * 0.4), night_lights) * inside_light(v_bld);
			if (framed > 0.5) {
				// (32, 33: the mega pack's, their frames in the house's paint)
				float f = frame_cover(UV, framed > 2.5 ? framed - 2.0 : framed);
				ALBEDO = mix(ALBEDO, framed > 2.5 ? v_paint * 0.62 : vec3(0.132, 0.051, 0.016), f);
				EMISSION *= 1.0 - f;
				glassy *= 1.0 - f;
			}
		}
		float iron = layer > 10.5 && layer < 11.5 ? 1.0 : 0.0;
		ROUGHNESS = mix(mix(0.88, 0.12, glassy), 0.5, iron);
		SPECULAR = mix(mix(0.25, 0.6, glassy), 0.45, iron);
		METALLIC = 0.0;
	}
}
