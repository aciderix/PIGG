// Deep sea floor under open water (beyond the island shelves). Same color as the terrain's deep
// underwater color, follows the Earth curvature like the terrain and the water.
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_back, diffuse_lambert, specular_disabled;

uniform vec4 floor_color : source_color = vec4(0.02, 0.15, 0.27, 1.0);
uniform float curvature_radius = 6371000.0;

void vertex() {
	vec3 wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	if (curvature_radius > 0.0) {
		vec2 d = wp.xz - CAMERA_POSITION_WORLD.xz;
		VERTEX.y -= dot(d, d) / (2.0 * curvature_radius) / max(MODEL_MATRIX[1][1], 1e-3);
	}
}

void fragment() {
	ALBEDO = floor_color.rgb;
	ROUGHNESS = 1.0;
	SPECULAR = 0.0;
}
