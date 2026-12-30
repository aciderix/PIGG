// Far trees as impostors (phase 2 of the trial plan, v130; docs/essais/phase2.md). One quad turned toward the camera
// shows the view of the tree baked nearest to the direction it is seen from (terraforge impostors: the views of the packs'
// crossed planes re-packed into a regular atlas, Godot/vegetation/impostors.json); near the switch from one view to the
// next, a dither mixes both. A second, horizontal quad shows the view from above when the camera looks down on the tree.
// 8 vertices a tree instead of 16 to 54 with the crossed planes, one layer of pixels instead of two to eight: on the
// Mali-G57 the far trees cost by their vertices (thousands of trees of a few pixels each, docs/essais/phase2.md).
// Lit as foliage.gdshader's billboards: a rounded crown on the slope it stands on, the photo's leaf clusters bending
// the normal. Far stands (views = 1, no top view): one card turned toward the camera instead of two crossed ones.
shader_type spatial;
// (front faces only: the side quad always faces the camera, the top quad is shown only from above; a two-sided material
// would have its normal flipped on the back faces. No shadows received: they end at 28 m (90 m in High quality), the
// impostors begin near 70 m)
render_mode cull_back, diffuse_lambert, specular_disabled, world_vertex_coords, shadows_disabled;

#include "res://addons/terraforge/game/shaders/tree_look.gdshaderinc"

uniform sampler2D albedo_tex : source_color, filter_linear_mipmap, repeat_disable;
uniform vec4 tint : source_color = vec4(1.0);
uniform float alpha_cut = 0.45;
uniform float plant_height = 12.0;
uniform float curvature_radius = 6371000.0;
uniform float translucency = 0.07;
uniform float canopy_occlusion = 0.25;
uniform float views = 8.0;                 // side views around the tree: view k seen from the angle view0 + k * TAU / views
uniform float view0 = 0.0;                 // (radians, atan(x, z) in the tree's own frame)
uniform vec2 grid = vec2(3.0, 3.0);        // atlas cells (columns, rows): side view k in cell k, the top view right after
uniform vec4 side_rect = vec4(-5.0, 5.0, 0.0, 12.0);   // a side cell in metres: x to y along the screen's right, z to w up
uniform bool has_top_view = true;          // false: never faded from above (far stands)
// Through the gaps of the nearest view, as the crossed planes of v129 showed them all at once: the second nearest view,
// narrowed as its plane seen at that angle, then the view from the other side (mirrored about the trunk, the cells are
// symmetric), darker (the planes' back faces were).
uniform float back_shade = 0.7;            // 0: the nearest view alone
uniform float side_shade = 1.0;            // the side views darker than the top view (WorldManager.Impostors: v129's planes)
// Out of this distance, the nearest view alone (v132): the other two fill gaps of a pixel or less there, and each tree
// costs one texture read instead of three. The cost of far trees is their pixels, the rectangles three quarters empty.
uniform float layers_end = 300.0;
// LOD cross-fade (per MultiMesh), as foliage.gdshader: visible from x (fully at y) to z (gone at w), dithered.
instance uniform vec4 lod_fade = vec4(-2.0, -1.0, 1e9, 2e9);
// (v152, the forest trial's modes: WorldManager.SetCanopy) The trees' look as their near 3D trees' and the ground's crowns'
// (tree_look.gdshaderinc): the leaves' real hue (leaf_recolour by hue_mix), each tree's own shade and its stand's; the
// crown rounder (its normal less the slope's) and in the hill's shade on a slope turned from the sun, as the ground's crowns.
uniform bool tree_look = false;
uniform vec3 leaf_hue = vec3(0.583, 1.166, 0.583);
uniform float hue_mix = 0.0;
uniform float look_gain = 1.0;   // their light against the near trees, which are darker inside since v152 (the same trees seen either way)
global uniform vec2 origin_offset;   // the floating origin modulo 65536 m (see terrain_common)

varying float v_h;
varying float v_fin;
varying float v_fout;
varying vec3 v_view;   // the two nearest views, how far between them (the same at every vertex of a tree)
varying float v_layered;   // 1: the second view and the far side through the gaps (nearer than layers_end), 0: not
varying vec3 v_tree;       // (tree_look) its own draw, its stand, its climate's wetness
varying vec3 v_gn;         // (tree_look) the ground's normal under it (view space)

void vertex() {
	vec3 origin = MODEL_MATRIX[3].xyz;
	vec3 to_cam = CAMERA_POSITION_WORLD - origin;
	float d3 = length(to_cam);
	v_fin = smoothstep(lod_fade.x, lod_fade.y, d3);
	v_fout = 1.0 - smoothstep(lod_fade.z, lod_fade.w, d3);
	float sx = length(MODEL_MATRIX[0].xyz), sy = length(MODEL_MATRIX[1].xyz);
	vec3 crown = origin + vec3(0.0, plant_height * 0.62 * sy, 0.0);
	vec3 tc = CAMERA_POSITION_WORLD - crown;
	float elev = tc.y / max(length(tc), 0.01);
	bool top = NORMAL.y > 0.5;   // (the mesh's horizontal quad; the side quad's normal is +z)
	float w;
	if (top) {
		w = has_top_view ? smoothstep(0.3, 0.6, elev) : 0.0;
		v_view = vec3(views, views, 0.0);
	} else {
		w = has_top_view ? 1.0 - smoothstep(0.5, 0.8, elev) : 1.0;
		// The quad turned toward the camera about the vertical (UV: its corner; screen right = (vz, 0, -vx)).
		vec2 vh = normalize(to_cam.xz + vec2(1e-4, 0.0));
		float s = mix(side_rect.x, side_rect.y, UV.x) * sx;
		float t = mix(side_rect.w, side_rect.z, UV.y) * sy;
		VERTEX = origin + vec3(vh.y * s, t, -vh.x * s);
		// Seen from which side of the tree (its own frame: the instance turns it about its up).
		float kf = (atan(dot(to_cam, MODEL_MATRIX[0].xyz), dot(to_cam, MODEL_MATRIX[2].xyz)) - view0) * views / TAU;
		float k0 = floor(kf);
		v_view = vec3(mod(k0, views), mod(k0 + 1.0, views), kf - k0);
	}
	v_fin *= w;
	v_layered = d3 < layers_end ? 1.0 : 0.0;
	v_h = clamp((VERTEX.y - origin.y) / max(plant_height, 0.01), 0.0, 1.0);
	// Rounded crown: normal from the crown centre, lit like the slope the tree stands on (instance custom = ground
	// normal), as the billboards of foliage.gdshader.
	vec3 radial = VERTEX - crown;
	vec3 nrm = top ? vec3(0.0, 1.0, 0.0) : normalize(mix(normalize(radial + vec3(0.0, 0.001, 0.0)), vec3(0.0, 1.0, 0.0), 0.35));
	vec3 gn = normalize(vec3(INSTANCE_CUSTOM.x, 1.0, INSTANCE_CUSTOM.y));
	NORMAL = normalize(mix(nrm, gn, tree_look ? 0.25 : 0.6));
	v_gn = (VIEW_MATRIX * vec4(gn, 0.0)).xyz;
	v_tree = vec3(0.5);
	if (tree_look) {
		// the tree's cell (the planted trees stand in theirs: VegetationPlacement.TreeCell) in the world's frame (Unity's)
		vec2 wxz = vec2(origin.x + origin_offset.x, -(origin.z + origin_offset.y));
		v_tree = vec3(tree_u8(tree_word2(tree_hash(floor(wxz / TREE_CELL))), 8u), stand_value(wxz), climate_wet(wxz));
	}
	if (w <= 0.0) VERTEX = origin;   // the quad not shown: collapsed to a point, no pixel
	if (curvature_radius > 0.0) {
		vec2 dc = VERTEX.xz - CAMERA_POSITION_WORLD.xz;
		VERTEX.y -= dot(dc, dc) / (2.0 * curvature_radius);
	}
}

void fragment() {
	// The view's cell chosen by blocks of 2 x 2 pixels (one texture level of detail per block), the LOD fades by pixel.
	float ign = fract(52.9829189 * fract(dot(FRAGCOORD.xy, vec2(0.06711056, 0.00583715))));
	float ign2 = fract(52.9829189 * fract(dot(floor(FRAGCOORD.xy * 0.5), vec2(0.06711056, 0.00583715))));
	bool second = ign2 < smoothstep(0.35, 0.65, v_view.z);
	float k = floor((second ? v_view.y : v_view.x) + 0.5);
	vec2 cell = vec2(mod(k, grid.x), floor(k / grid.x + 0.01));
	vec4 c = texture(albedo_tex, (cell + UV) / grid);
	// (the side quad of a near tree, never the top quad nor a far stand; the other two read only where the nearest view
	// lets the background through, at the level of detail of the first read: no derivative in a branch taken by pixel)
	vec2 ts = vec2(textureSize(albedo_tex, 0)) / grid;
	vec2 dx = dFdx(UV) * ts, dy = dFdy(UV) * ts;
	float lod = max(0.0, 0.5 * log2(max(dot(dx, dx), dot(dy, dy))));
	if (back_shade > 0.0 && k < views - 0.5 && v_layered > 0.5 && c.a < alpha_cut) {
		// the other of the two nearest views, its plane at the angle a (narrowed by cos a), then the far side mirrored
		float k2 = floor((second ? v_view.x : v_view.y) + 0.5);
		float a = (second ? v_view.z : 1.0 - v_view.z) * TAU / views;
		vec2 uv2 = vec2(0.5 + (UV.x - 0.5) / max(cos(a), 0.3), UV.y);
		vec4 c2 = textureLod(albedo_tex, (vec2(mod(k2, grid.x), floor(k2 / grid.x + 0.01)) + clamp(uv2, 0.0, 1.0)) / grid, lod);
		c2.a *= step(abs(uv2.x - 0.5), 0.5);
		if (c2.a >= alpha_cut) c = c2;
		else {
			float kb = mod(k + floor(views * 0.5), views);
			vec4 cb = textureLod(albedo_tex, (vec2(mod(kb, grid.x), floor(kb / grid.x + 0.01)) + vec2(1.0 - UV.x, UV.y)) / grid, lod);
			c = vec4(cb.rgb * back_shade, cb.a);
		}
	}
	vec3 alb = c.rgb * tint.rgb;
	if (tree_look) alb = leaf_recolour(alb, leaf_hue, hue_mix) * tree_shade(v_tree.x, v_tree.y) * climate_tint(v_tree.z) * look_gain;
	ALBEDO = alb * mix(1.0 - canopy_occlusion, 1.0, v_h) * (k < views - 0.5 ? side_shade : 1.0);
	// Impostor relief: the photo's own light / dark leaf clusters bend the normal and are contrasted a little.
	float lum = dot(c.rgb, vec3(0.3, 0.59, 0.11));
	vec2 g = vec2(dFdx(lum), dFdy(lum));
	NORMAL = normalize(NORMAL + vec3(-g.x, g.y, 0.0) * 6.0);
	ALBEDO *= 0.72 + 0.56 * smoothstep(0.02, 0.3, lum);
	// (no neighbouring cell at the edges, even in the smallest mipmaps)
	vec2 e = min(UV, 1.0 - UV);
	float a = c.a * smoothstep(0.0, 0.03, min(e.x, e.y));
	ALPHA = a * step(ign, v_fin - 1e-4) * step(1.0 - v_fout, ign + 1e-4);
	ALPHA_SCISSOR_THRESHOLD = alpha_cut;
	ROUGHNESS = 1.0;
}

// Wrapped Lambert + translucency, as foliage.gdshader; (tree_look) in the hill's shade on a slope turned from the sun, as
// the ground's crowns (terrain_common: paint_canopy's hill).
void light() {
	float ndl = dot(NORMAL, LIGHT);
	float wrap = clamp((ndl + 0.2) / 1.2, 0.0, 1.0);
	float trans = clamp(-ndl, 0.0, 1.0) * translucency;
	float hill = tree_look && LIGHT_IS_DIRECTIONAL ? smoothstep(-0.02, 0.12, dot(normalize(v_gn), LIGHT)) : 1.0;
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * (wrap + trans) * ATTENUATION * hill;
}
