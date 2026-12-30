// The foliage shader's body (v151), shared by foliage.gdshader and foliage_trees.gdshader (the same without the sun's shadow).
// (v152) TREE_LOOK (foliage_trees.gdshader, the planted trees' leaves in the forest trial's modes): their look as their
// impostors' and the ground's crowns' (tree_look.gdshaderinc), a rounded crown darker inside, in the hill's shade.
#ifdef TREE_LOOK
#include "res://addons/terraforge/game/shaders/tree_look.gdshaderinc"
uniform vec3 leaf_hue = vec3(0.583, 1.166, 0.583);
uniform float hue_mix = 0.0;
uniform float crown_centre = 0.62;   // the crown's centre, a share of plant_height (as the impostors)
uniform float crown_radius = 3.0;    // its radius (m, at scale 1): the leaves near its centre darker
uniform float radial_mix = 0.55;     // the leaves' normals turned out from the crown's centre by this much
varying vec3 v_tree;   // its own draw, its stand, its climate's wetness
varying vec3 v_gn;     // the ground's normal under it (view space)
varying float v_rad;   // the leaf's distance from the crown's centre over its radius
#endif

uniform sampler2D albedo_tex : source_color, filter_linear_mipmap, repeat_enable;
uniform vec4 tint : source_color = vec4(1.0);
uniform float alpha_cut = 0.45;
uniform float wind_strength = 0.04;   // sway amplitude per metre of height (fraction)
uniform float shrink_start = 100000.0;
uniform float shrink_end = 100001.0;
uniform bool normals_up = false;
uniform float base_darkening = 0.0;   // grass: darker at the root (cheap ambient occlusion)
uniform float plant_height = 1.0;
uniform float curvature_radius = 6371000.0;
uniform float translucency = 0.18;    // light passing through leaves seen against the sun
uniform float normal_up = 0.25;
uniform float canopy_occlusion = 0.45; // inner / lower leaves darker (self-shadowing of the crown)
// LOD cross-fade (per MultiMesh): visible from x (fully at y) to z (gone at w), by instance distance.
// Dithered (screen-door) so both LODs stay opaque and depth-sorted: no popping, no alpha blending.
instance uniform vec4 lod_fade = vec4(-2.0, -1.0, 1e9, 2e9);
// Far impostors (crossed side planes + one horizontal top-view quad): lit as a rounded crown, planes
// seen edge-on faded out, side planes replaced by the top view when the camera looks down on them.
uniform bool billboard_mode = false;
uniform bool has_top_view = true;   // false: crossed side cards only (far stands): never faded from above
uniform float atlas_cells_x = 0.0;   // > 0: columns of the impostor atlas (soften cuts at the cell edges)

varying float v_h;
varying float v_fin;    // LOD fading in (dither: pixels below the threshold)
varying float v_fout;   // LOD fading out (the complementary pixels: no holes during a cross-fade)

global uniform vec2 origin_offset;   // the floating origin modulo 65536 m (see terrain_common)

void vertex() {
	vec3 origin = MODEL_MATRIX[3].xyz;
	float d = length(origin.xz - CAMERA_POSITION_WORLD.xz);
	float d3 = length(origin - CAMERA_POSITION_WORLD);
	v_fin = smoothstep(lod_fade.x, lod_fade.y, d3);
	v_fout = 1.0 - smoothstep(lod_fade.z, lod_fade.w, d3);
	float k = 1.0 - smoothstep(shrink_start, shrink_end, d);
	vec3 rel = (VERTEX - origin) * k;
	float h = max(rel.y, 0.0);
	v_h = clamp(h / max(plant_height, 0.01), 0.0, 1.0);
	float ph = (origin.x + origin_offset.x) * 0.21 + (origin.z + origin_offset.y) * 0.17;
	vec2 sway = vec2(sin(TIME * 1.3 + ph), sin(TIME * 1.7 + ph * 1.3)) * wind_strength * h * h / max(plant_height, 0.5);
	rel.xz += sway;
	VERTEX = origin + rel;
	if (curvature_radius > 0.0) {
		vec2 dc = VERTEX.xz - CAMERA_POSITION_WORLD.xz;
		VERTEX.y -= dot(dc, dc) / (2.0 * curvature_radius);
	}
	if (billboard_mode) {
		float sy = length(MODEL_MATRIX[1].xyz);
		vec3 crown = origin + vec3(0.0, plant_height * 0.62 * sy, 0.0);
		vec3 to_cam = CAMERA_POSITION_WORLD - crown;
		float elev = to_cam.y / max(length(to_cam), 0.01);
		bool top = abs(NORMAL.y) > 0.7;
		float w;
		if (top) w = smoothstep(0.3, 0.6, elev);
		else {
			vec2 nh = normalize(NORMAL.xz + 1e-5), vh = normalize(to_cam.xz + 1e-5);
			w = smoothstep(0.12, 0.4, abs(dot(nh, vh)));
			if (has_top_view) w *= 1.0 - smoothstep(0.5, 0.8, elev);
		}
		v_fin *= w;
		// Rounded crown: normal from the crown centre (per vertex, interpolated across each plane).
		vec3 radial = VERTEX - crown;
		NORMAL = top ? vec3(0.0, 1.0, 0.0) : normalize(mix(normalize(radial + vec3(0.0, 0.001, 0.0)), vec3(0.0, 1.0, 0.0), 0.35));
		// Lit like the slope the tree stands on (instance custom = ground normal): a stand on a slope in
		// the shade of the sun is dark, as the terrain under it.
		vec3 gn = normalize(vec3(INSTANCE_CUSTOM.x, 1.0, INSTANCE_CUSTOM.y));
		NORMAL = normalize(mix(NORMAL, gn, 0.6));
	}
	else if (normals_up) NORMAL = normalize(vec3(INSTANCE_CUSTOM.x, 1.0, INSTANCE_CUSTOM.y));   // grass: lit like the ground under it
	else {
#ifdef TREE_LOOK
		// a rounded crown: each leaf's normal turned out from the crown's centre (its sun side light, its other side dark)
		float sy = length(MODEL_MATRIX[1].xyz);
		vec3 radial = VERTEX - (origin + vec3(0.0, plant_height * crown_centre * sy, 0.0));
		v_rad = length(radial) / max(crown_radius * sy, 0.5);
		NORMAL = normalize(mix(NORMAL, radial / max(length(radial), 0.01), radial_mix));
#endif
		NORMAL = normalize(mix(NORMAL, vec3(0.0, 1.0, 0.0), normal_up));
	}
#ifdef TREE_LOOK
	vec3 gn = normalize(vec3(INSTANCE_CUSTOM.x, 1.0, INSTANCE_CUSTOM.y));
	v_gn = (VIEW_MATRIX * vec4(gn, 0.0)).xyz;
	// the tree's cell (the planted trees stand in theirs: VegetationPlacement.TreeCell) in the world's frame (Unity's)
	vec2 wxz = vec2(origin.x + origin_offset.x, -(origin.z + origin_offset.y));
	v_tree = vec3(tree_u8(tree_word2(tree_hash(floor(wxz / TREE_CELL))), 8u), stand_value(wxz), climate_wet(wxz));
#endif
}

void fragment() {
	vec4 c = texture(albedo_tex, UV);
	if (!FRONT_FACING && !normals_up && !billboard_mode) NORMAL = -NORMAL;   // double-sided leaves: light both faces
	ALBEDO = c.rgb * tint.rgb * mix(1.0 - base_darkening, 1.0, v_h) * mix(1.0 - canopy_occlusion, 1.0, v_h);
#ifdef TREE_LOOK
	ALBEDO = leaf_recolour(ALBEDO, leaf_hue, hue_mix) * tree_shade(v_tree.x, v_tree.y) * climate_tint(v_tree.z) * mix(0.6, 1.0, smoothstep(0.25, 0.95, v_rad));
#endif
	// Interleaved gradient noise dither for the LOD cross-fade.
	float ign = fract(52.9829189 * fract(dot(FRAGCOORD.xy, vec2(0.06711056, 0.00583715))));
	if (billboard_mode) {
		// Impostor relief: the photo's own light / dark leaf clusters bend the normal (screen-space
		// gradient of its luminance) and are contrasted a little, so crowns are not a smooth flat card.
		float lum = dot(c.rgb, vec3(0.3, 0.59, 0.11));
		vec2 g = vec2(dFdx(lum), dFdy(lum));
		NORMAL = normalize(NORMAL + vec3(-g.x, g.y, 0.0) * 6.0);
		ALBEDO *= 0.72 + 0.56 * smoothstep(0.02, 0.3, lum);
	}
	float a = c.a;
	if (atlas_cells_x > 0.0) {
		float cx = fract(UV.x * atlas_cells_x);
		a *= smoothstep(0.0, 0.06, cx) * (1.0 - smoothstep(0.94, 1.0, cx));
	}
	// Fading in: ign < fin. Fading out: ign >= 1 - fout. Two LODs crossing over the same distances
	// thus cover complementary pixels (with a shared pattern they showed the same ones: see-through trees).
	ALPHA = a * step(ign, v_fin - 1e-4) * step(1.0 - v_fout, ign + 1e-4);
	ALPHA_SCISSOR_THRESHOLD = alpha_cut;
	ROUGHNESS = 1.0;
}

// Wrapped Lambert + translucency: thin leaves never go black on their shaded side.
void light() {
	float ndl = dot(NORMAL, LIGHT);
	float wrap = clamp((ndl + 0.2) / 1.2, 0.0, 1.0);
	float trans = clamp(-ndl, 0.0, 1.0) * translucency;
	float hill = 1.0;
#ifdef TREE_LOOK
	// in the hill's shade on a slope turned from the sun, as their impostors and the ground's crowns
	if (LIGHT_IS_DIRECTIONAL) hill = smoothstep(-0.02, 0.12, dot(normalize(v_gn), LIGHT));
#endif
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * (wrap + trans) * ATTENUATION * hill;
}
