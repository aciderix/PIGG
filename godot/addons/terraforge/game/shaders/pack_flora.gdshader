// The mega pack's leaves (tools/megapack/mp_flora_atlas.py, docs/MEGAPACK.md): everything cut out of the leaf atlas, plants,
// creepers, nets, rigging, wrought iron. In the towns' merged squares it is their third surface (KitMesher), and follows
// the same hand-over between their versions as town_kit.gdshader (its instance uniforms at the same indices); alone
// (`merged` false) it draws a single plant. UV2.x: 80 + the baked shade, UV2.y: how much the wind moves the vertex (0..1).
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_disabled, diffuse_lambert, specular_disabled;

#include "res://addons/terraforge/game/shaders/sea_swell.gdshaderinc"

uniform sampler2D flora : source_color, filter_linear_mipmap, repeat_disable;
uniform bool merged = false;
uniform float gain = 0.62;          // the leaves' lightness: in the places
uniform float wild = 0.0;           // ... and in the wild (WorldManager.RichNature, 0 elsewhere): the island's own shade, each plant's own tone in the vertex colour
uniform float wind = 0.05;          // how far the wind carries a leaf's tip (m)
uniform float translucency = 0.22;  // the light through the leaves

instance uniform vec4 tint : source_color, instance_index(0) = vec4(1.0);
instance uniform float cut_lo : instance_index(4) = 0.0;
instance uniform float cut_hi : instance_index(5) = 1.0e9;
instance uniform vec4 near_ready : instance_index(6) = vec4(0.0);
instance uniform float quarter_cut : instance_index(7) = 0.0;
global uniform vec2 origin_offset;

varying float v_shade;
varying flat float v_crown;   // a tree's or a bush's leaves (81), not a frond, a creeper, an iron scroll (80)
varying vec3 v_hue;

float hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}

void vertex() {
	float lay = floor(UV2.x + 0.5);
	v_crown = lay > 80.5 ? 1.0 : 0.0;
	v_shade = clamp(1.0 + (UV2.x - lay) * 2.5, 0.0, 1.0);
	vec3 wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	vec2 w = wp.xz + origin_offset;
	// (a plant a little its own green, by where it stands)
	float h = hash12(mod(floor(w * 0.7), 4096.0) + vec2(5.0, 11.0));
	v_hue = vec3(0.90 + 0.22 * h, 0.94 + 0.12 * fract(h * 7.7), 0.86 + 0.20 * fract(h * 3.3)) * (merged ? vec3(1.0) : tint.rgb);
	if (wild > 0.0) v_hue *= COLOR.rgb * COLOR.rgb * wild;   // (squared: near enough its sRGB in linear light)
	float s = clamp(UV2.y, 0.0, 1.0);
	float ph = w.x * 0.9 + w.y * 0.7 + wp.y * 1.3;
	vec3 sway = vec3(sin(TIME * 1.4 + ph), 0.35 * sin(TIME * 2.3 + ph * 1.7), cos(TIME * 1.1 + ph * 1.2)) * wind * s * s;
	VERTEX += (vec4(sway, 0.0) * MODEL_MATRIX).xyz / max(dot(MODEL_MATRIX[0].xyz, MODEL_MATRIX[0].xyz), 1e-4);
	if (merged) {
		vec3 c = (MODEL_MATRIX * vec4(CUSTOM0.y, 0.0, CUSTOM0.z, 1.0)).xyz;
		float d = max(length(c.xz - MAIN_CAM_INV_VIEW_MATRIX[3].xz) - (1.0 - COLOR.a) * 64.0, 0.0);
		if (CUSTOM0.w < -3.001) VERTEX.y -= (CUSTOM0.w + 3.0) * sea_rise(wp.xz, MAIN_CAM_INV_VIEW_MATRIX[3].xz);   // (a boat's nets, afloat)
		if (d < cut_lo || d >= cut_hi) VERTEX = vec3(0.0);
		if (quarter_cut > 0.0 && d < quarter_cut) {
			int qx = int(floor(CUSTOM0.y / 32.0)) - 2 * int(floor(CUSTOM0.y / 64.0));
			int qz = int(floor(CUSTOM0.z / 32.0)) - 2 * int(floor(CUSTOM0.z / 64.0));
			if (near_ready[qx + 2 * qz] > 0.5) VERTEX = vec3(0.0);
		}
	}
}

void fragment() {
	vec4 c = texture(flora, UV);
	// (from afar the small mips thin the leaves out: their alpha raised by the mip, so that a bush keeps its mass; a card
	// seen edge on is let go: a blade of colour stood there. By the angle of its own plane, not by its texture's stretch:
	// a drawing twice as long as it is high passed at 8 degrees, a dark star against the sky)
	vec2 dx = dFdx(UV) * 2048.0, dy = dFdy(UV) * 2048.0;
	float mip = max(0.0, 0.5 * log2(max(max(dot(dx, dx), dot(dy, dy)), 1e-6)));
	vec3 plane = cross(dFdx(VERTEX), dFdy(VERTEX));
	float facing = abs(dot(plane, normalize(VERTEX))) / max(length(plane), 1e-12);
	ALPHA = min(c.a * (1.0 + mip * 0.25), 1.0) * mix(smoothstep(0.02, 0.10, facing), smoothstep(0.24, 0.50, facing), v_crown);
	ALPHA_SCISSOR_THRESHOLD = 0.5;
	// (the leaves' normals are drawn, a bush's turned out from its middle: the same on both sides)
	if (!FRONT_FACING) NORMAL = -NORMAL;
	// (the leaves' greens brought to the game's own trees'; the flowers, the ropes, the iron as drawn:
	// the hue measured on real tropical canopies, LEAF_HUE in WorldManager.Vegetation, a little yellower: luminance 1)
	float green = clamp((c.g - max(c.r, c.b)) * 9.0, 0.0, 1.0);
	float lum = dot(c.rgb, vec3(0.2126, 0.7152, 0.0722));
	vec3 col = mix(c.rgb * 0.92, lum * vec3(0.80, 1.13, 0.28) * gain, green * 0.85);
	ALBEDO = col * v_hue * mix(0.40, 1.0, v_shade);
	AO = v_shade;
	ROUGHNESS = 0.9;
	BACKLIGHT = col * translucency;
}
