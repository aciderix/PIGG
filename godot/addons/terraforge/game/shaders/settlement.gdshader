// Settlement volumes (SettlementMeshes): flat faces, vertex colours in sRGB, matte.
// The far version of what the town kit draws near: each vertex carries its building's centre (CUSTOM0.yz, in the mesh's
// frame); the building shows only while that centre is between `cut_lo` and `cut_hi` from the camera (folded to a
// point otherwise), so that the kit's pieces take over from it near the camera, whole buildings at a time. Meshes
// without centres keep the defaults: always drawn.
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_back, diffuse_lambert, specular_disabled;

instance uniform float cut_lo = 0.0;
instance uniform float cut_hi = 1.0e9;
// A town's far version (v102): from what distance each building shows, by the kit quarter its centre is in (32 m, the
// place's frame): past the middle version where its square has one, past the near version where only its quarter's is
// built, everywhere where neither is (WorldManager.Kit); one place-wide distance before, which a single square not yet
// built brought down for every building of the town (its far version seen near, then the kit in one go, v101)
uniform bool mask_on = false;
uniform sampler2D far_mask : filter_nearest;
uniform vec2 mask_origin;   // the quarter cell of its first texel
uniform vec2 mask_size;
// Its printed details (v103, KitAssembler.FarPrint: the kit's openings, quoins and chimneys drawn flat, the player:
// « qu'un minimum de dessins soient imprimés sur leurs faces pour éviter d'avoir l'impression de loin de regarder des
// boîtes en papier »): CUSTOM0.w 1 + their wall's colour packed (sRGB), their UV in the far atlas (tools/textures/
// far_atlas.py), whose alpha says how a texel takes its colour: 0 the wall's (times twice its value), 0.5 as drawn, 1
// times the building's paint (the vertex colour). Plain faces: w 0.
uniform sampler2D far_atlas : source_color, filter_linear_mipmap, repeat_disable;

varying flat float v_print;
varying vec3 v_local;
varying vec3 v_n;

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

float hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}

float vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash12(i), hash12(i + vec2(1.0, 0.0)), f.x), mix(hash12(i + vec2(0.0, 1.0)), hash12(i + vec2(1.0, 1.0)), f.x), f.y);
}

// The plain faces' grain (in the place's frame, still under the floating origin): a wall's plaster or planks a little
// uneven over a metre or two; a roof's courses of tiles 33 cm down its slope, darker at each one's foot, faded to their
// mean where they would be finer than two pixels (no shimmer far off)
float grain(vec3 p, vec3 n) {
	if (abs(n.y) < 0.25) {
		vec2 q = vec2(dot(p.xz, normalize(vec2(n.z, -n.x) + vec2(1e-5))), p.y * 1.6);
		float v = vnoise(q * 0.7) * 0.6 + vnoise(q * 2.3 + 17.0) * 0.4;
		return 1.0 + (v - 0.5) * 0.1;
	}
	if (n.y > 0.985 || n.y < 0.0) return 1.0;
	float s = sqrt(max(1.0 - n.y * n.y, 0.0));
	float q = p.y / (0.33 * max(s, 0.2));
	float w = fwidth(q);
	float band = 1.0 - smoothstep(0.0, 0.35, fract(q));
	float fade = clamp(2.0 - 3.0 * w, 0.0, 1.0);
	return 1.0 - 0.24 * mix(0.175, band, fade);
}

void vertex() {
	v_local = VERTEX;
	// A print: drawn toward the camera by a little of its distance (0.35 %; the bands under the openings, mapped to the
	// atlas's swatches, 0.25 %), so that it stays before its wall however far: 5 cm, a 24-bit depth buffer does not tell
	// them apart past 300 m. (The place's node is only moved, never turned: the camera in the mesh's frame by subtraction.)
	if (CUSTOM0.w > 0.5) {
		vec3 to = MAIN_CAM_INV_VIEW_MATRIX[3].xyz - MODEL_MATRIX[3].xyz - VERTEX;
		float dd = length(to);
		VERTEX += to / max(dd, 1e-3) * min(dd * (UV.y > 0.875 ? 0.0025 : 0.0035), 3.0);
	}
	if (mask_on) {
		vec2 cc = vec2(CUSTOM0.y, CUSTOM0.z);
		ivec2 cell = ivec2(floor(cc / 32.0)) - ivec2(mask_origin);
		float lo = 0.0;
		if (cell.x >= 0 && cell.y >= 0 && cell.x < int(mask_size.x) && cell.y < int(mask_size.y)) lo = texelFetch(far_mask, cell, 0).r;
		vec3 c = (MODEL_MATRIX * vec4(cc.x, 0.0, cc.y, 1.0)).xyz;
		// (less how much further than a house its building hands over, CUSTOM0.x: a fort's from further, v103)
		float d = max(length(c.xz - MAIN_CAM_INV_VIEW_MATRIX[3].xz) - CUSTOM0.x, 0.0);
		if (d < lo) VERTEX = vec3(0.0);
	} else if (cut_lo > 0.0 || cut_hi < 1.0e8) {
		vec3 c = (MODEL_MATRIX * vec4(CUSTOM0.y, 0.0, CUSTOM0.z, 1.0)).xyz;
		// (the main camera's position, also in the shadow passes, whose own camera is the light's)
		float d = max(length(c.xz - MAIN_CAM_INV_VIEW_MATRIX[3].xz) - CUSTOM0.x, 0.0);
		if (d < cut_lo || d >= cut_hi) VERTEX = vec3(0.0);
	}
	v_print = CUSTOM0.w;
	v_n = NORMAL;
}

void fragment() {
	vec3 c = srgb_to_linear(COLOR.rgb);
	float g = grain(v_local, normalize(v_n));
	if (v_print > 0.5) {
		vec4 t = texture(far_atlas, UV);
		vec3 wall = srgb_to_linear(unpack_rgb(v_print - 1.0));
		float wallW = clamp(1.0 - 2.0 * t.a, 0.0, 1.0);
		float paintW = clamp(2.0 * t.a - 1.0, 0.0, 1.0);
		c = t.rgb * (1.0 - wallW - paintW + paintW * c) + wallW * wall * 2.0 * t.rgb * g;
		// a pane: dim light from inside, as the kit's past 40 m (town_kit.gdshader; the atlas's glass its only texels
		// bluer than they are red: wood, stone and iron are warm)
		float glass = (1.0 - wallW - paintW) * smoothstep(0.98, 1.08, t.b / max(t.r, 1e-3));
		EMISSION = vec3(0.07, 0.065, 0.06) * glass;
	} else {
		c *= g;
	}
	ALBEDO = c;
	ROUGHNESS = 0.95;
	METALLIC = 0.0;
	SPECULAR = 0.2;
}
