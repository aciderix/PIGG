// Natural props: rocks, stones, logs, stumps, branches (v113, MultiMesh instances placed by PropPlacement).
//  * one material per kind of piece, its textures a layer of two arrays shared by all (tools/props/props.py):
//    colour + occlusion (alpha), relief xy + roughness (blue);
//  * each instance a little lighter or darker, warmer or cooler (from its place), darker where it meets the ground;
//  * the LOD cross-fade dithered as the foliage's (opaque, no blending), the Earth's curvature like the terrain.
shader_type spatial;
render_mode diffuse_lambert, specular_schlick_ggx, world_vertex_coords;

uniform sampler2DArray albedo_arr : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2DArray normal_arr : filter_linear_mipmap_anisotropic, repeat_enable;
uniform float layer = 0.0;
uniform vec4 tint : source_color = vec4(1.0);
uniform float variation = 0.12;       // instance to instance (lightness)
uniform float contact = 0.35;         // darkening at the foot (soil, damp), over contact_height metres
uniform float contact_height = 0.3;
uniform float normal_strength = 1.0;
uniform float bleach = 0.0;           // driftwood: its colour drawn toward a silver grey (sun and salt)
uniform float moss = 0.0;             // moss on the upper faces (v114: rocks, logs, stumps), more or less from one to the next
uniform vec3 moss_color : source_color = vec3(0.24, 0.31, 0.11);
uniform float curvature_radius = 6371000.0;
instance uniform vec4 lod_fade = vec4(-2.0, -1.0, 1e9, 2e9);

global uniform vec2 origin_offset;   // the floating origin modulo 65536 m (see terrain_common)

varying float v_fin;
varying float v_fout;
varying vec3 v_var;
varying float v_up;    // height over the piece's base, in metres
varying float v_moss;  // this one's moss

void vertex() {
	vec3 origin = MODEL_MATRIX[3].xyz;
	float d3 = length(origin - CAMERA_POSITION_WORLD);
	v_fin = smoothstep(lod_fade.x, lod_fade.y, d3);
	v_fout = 1.0 - smoothstep(lod_fade.z, lod_fade.w, d3);
	vec2 o = origin.xz + origin_offset;
	float h = fract(sin(dot(floor(o * 2.0), vec2(12.9898, 78.233))) * 43758.5453);
	float h2 = fract(h * 31.7);
	v_var = vec3(1.0 + variation * (h - 0.5) * 2.0) * vec3(1.0 + 0.04 * (h2 - 0.5), 1.0, 1.0 - 0.06 * (h2 - 0.5));
	v_moss = moss * smoothstep(0.15, 0.9, fract(h2 * 13.7));
	v_up = VERTEX.y - origin.y;
	if (curvature_radius > 0.0) {
		vec2 dc = VERTEX.xz - CAMERA_POSITION_WORLD.xz;
		VERTEX.y -= dot(dc, dc) / (2.0 * curvature_radius);
	}
}

void fragment() {
	vec4 a = texture(albedo_arr, vec3(UV, layer));
	vec4 nr = texture(normal_arr, vec3(UV, layer));
	float foot = mix(1.0 - contact, 1.0, smoothstep(0.0, contact_height, v_up));
	vec3 col = a.rgb * tint.rgb;
	col = mix(col, vec3(dot(col, vec3(0.3, 0.59, 0.11))) * vec3(1.04, 1.02, 0.98) * 1.25, bleach);
	// the moss: on what faces the sky, patchy with the texture's own light and dark
	if (v_moss > 0.0) {
		float wup = (INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).y;
		float m = v_moss * smoothstep(0.35, 0.85, wup) * smoothstep(0.1, 0.45, a.g + 0.15 * (a.a - 0.5));
		col = mix(col, moss_color * (0.75 + 0.5 * a.g), clamp(m * 1.6, 0.0, 0.85));
	}
	ALBEDO = col * v_var * foot;
	AO = a.a;
	AO_LIGHT_AFFECT = 0.5;
	ROUGHNESS = clamp(nr.b, 0.35, 1.0);
	SPECULAR = 0.3;
	NORMAL_MAP = vec3(nr.rg, 0.0);
	NORMAL_MAP_DEPTH = normal_strength;
	// Fading in: ign < fin. Fading out: ign >= 1 - fout (the two LODs of a cross-fade cover complementary pixels).
	float ign = fract(52.9829189 * fract(dot(FRAGCOORD.xy, vec2(0.06711056, 0.00583715))));
	ALPHA = step(ign, v_fin - 1e-4) * step(1.0 - v_fout, ign + 1e-4);
	ALPHA_SCISSOR_THRESHOLD = 0.5;
}
