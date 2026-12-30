// What every drawing of a planted tree shares (v152): its 6.4 m cell's hash (VegetationPlacement.TreeHash), the world's
// periodic value noise, and its look in the forest trial's modes: the leaves' hue measured on real tropical canopies, each
// tree its own shade, each stand its own. Included by terrain_common.gdshaderinc (the ground's crowns), foliage_body.
// gdshaderinc (the 3D trees, foliage_trees.gdshader) and foliage_impostor.gdshader: the same tree looks the same at every
// distance. (docs/essais/forets.md, section 9.)

const float TREE_CELL = 6.4;
const float TREE_CELLS = 10240.0;

// A tree cell's hash (VegetationPlacement.TreeHash): its indices modulo 10240, the index x + 10240 z through lowbias32.
uint tree_hash(vec2 k) {
	vec2 m = k - TREE_CELLS * floor(k / TREE_CELLS);
	m -= TREE_CELLS * step(TREE_CELLS, m);   // (a division by the reciprocal can leave 10240 for 0)
	uint h = (uint(m.x) + uint(m.y) * 10240u) ^ 0x2c1b3c6du;
	h ^= h >> 16u; h *= 0x7feb352du; h ^= h >> 15u; h *= 0x846ca68bu; h ^= h >> 16u;
	return h;
}
// Its second word (draws 5 to 8 of VegetationPlacement.TreeDraw), and a draw: the byte at a shift, in (0, 1).
uint tree_word2(uint h) { h ^= 0x9e3779b9u; h ^= h >> 16u; h *= 0x7feb352du; h ^= h >> 15u; return h; }
float tree_u8(uint h, uint shift) { return (float((h >> shift) & 255u) + 0.5) * (1.0 / 256.0); }

// NoiseTextures.Hash's top byte on a cell (0..1), and its value noise of cells `cell` m whose lattice repeats every `period`
// cells (cell x period = 65536 m, the floating origin's wrap).
float forest_hash8(uint x, uint y, uint seed) {
	uint h = (x * 0x8DA6B343u) ^ (y * 0xD8163841u) ^ (seed * 0xCB1AB31Fu);
	h ^= h >> 13u; h *= 0x5BD1E995u; h ^= h >> 15u;
	return float(h >> 24u) * (1.0 / 255.0);
}
float forest_vnoise(vec2 p, float cell, float period, uint seed) {
	vec2 f = p / cell;
	vec2 i0 = floor(f);
	vec2 t = f - i0;
	t = t * t * (3.0 - 2.0 * t);
	vec2 a = i0 - period * floor(i0 / period);
	vec2 b = a + 1.0;
	b -= period * step(period, b);
	uvec2 ua = uvec2(a), ub = uvec2(b);
	return mix(mix(forest_hash8(ua.x, ua.y, seed), forest_hash8(ub.x, ua.y, seed), t.x),
		mix(forest_hash8(ua.x, ub.y, seed), forest_hash8(ub.x, ub.y, seed), t.x), t.y);
}

// The stand a tree belongs to (0..1, VegetationPlacement.Stand): cells of 512 and 256 m (smooth enough to be worked out at
// the ground's vertices). Low: an open, drier stand; high: a closed, lusher one.
float stand_value(vec2 xz) {
	return forest_vnoise(xz + vec2(310.0, 190.0), 512.0, 128.0, 4241u) * 0.65 + forest_vnoise(xz + vec2(90.0, 470.0), 256.0, 256.0, 4243u) * 0.35;
}

// The leaves' hue on real tropical canopies seen from above (Sentinel-2 L2A, 18 windows of interior forest on 9 islands,
// docs/essais/reel/forets/couleur.jsonl: red / green 0.50, blue / green 0.55 at the median), as a factor of luminance 1
// (Rec. 709); the coconut palms' fronds yellower (red / green 0.62, blue / green 0.45). A colour keeps its luminance and
// takes this hue by `k` (the texture's own shades kept).
const vec3 LEAF_HUE = vec3(0.583, 1.166, 0.583);
const vec3 PALM_HUE = vec3(0.705, 1.137, 0.512);
vec3 leaf_recolour(vec3 c, vec3 hue, float k) {
	return mix(c, dot(c, vec3(0.2126, 0.7152, 0.0722)) * hue, k);
}
// (v152) The forests' climate on the start island (WorldManager: ForestClimate, the trade wind's rain): its wetness, 0 dry
// to 1 wet, 0.5 out of it; its trees a little denser and darker, bluer where wet, sparser, lighter and yellower where dry.
global uniform sampler2D climate_tex : filter_linear, repeat_disable;
global uniform vec4 climate_rect;   // its corner in the shaders' frame (Unity's axes), one over its size (m); z 0: none yet
float climate_wet(vec2 xz) {
	vec2 uv = (xz - climate_rect.xy) * climate_rect.zw;
	if (climate_rect.z <= 0.0 || any(lessThan(uv, vec2(0.0))) || any(greaterThan(uv, vec2(1.0)))) return 0.5;
	return textureLod(climate_tex, uv, 0.0).r;
}
float climate_density(float wet) { return 0.85 + 0.3 * wet; }   // (ForestClimate.Density)
vec3 climate_tint(float wet) { return mix(vec3(1.06, 1.04, 0.88), vec3(0.94, 0.98, 1.07), wet); }

// A tree's own shade (as the ground's crowns since v150: a little lighter or darker, yellower or bluer; t its draw) in its
// stand's (s): the open stands lighter and yellower, the closed ones darker and bluer (about 10 %).
vec3 tree_shade(float t, float s) {
	return (0.8 + 0.4 * t) * mix(vec3(1.12, 1.05, 0.8), vec3(0.92, 1.0, 1.15), fract(t * 7.31))
		* mix(vec3(1.09, 1.07, 0.93), vec3(0.91, 0.94, 1.06), s);
}
