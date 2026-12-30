// Waterfall spray: soft camera-facing puffs at the foot of the falls (cheap: one quad each).
// UV = quad corner, UV2 = (size in m, phase). All four vertices of a quad sit at its centre.
shader_type spatial;
render_mode blend_mix, depth_draw_never, cull_disabled, unshaded, world_vertex_coords;

uniform sampler2D lattice_noise : filter_linear, repeat_enable;
uniform float curvature_radius = 6371000.0;
uniform float opacity = 0.32;

varying vec2 v_corner;
varying float v_phase;
varying float v_fade;

float vn(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return textureLod(lattice_noise, (mod(i, 512.0) + f + 0.5) / 512.0, 0.0).r;
}

void vertex() {
	vec3 center = VERTEX;
	float size = UV2.x;
	v_phase = UV2.y * 97.0;
	v_corner = UV * 2.0 - 1.0;
	vec3 right = normalize(INV_VIEW_MATRIX[0].xyz);
	float dist = length(center - CAMERA_POSITION_WORLD);
	v_fade = 1.0 - smoothstep(size * 40.0, size * 120.0, dist);
	VERTEX = center + right * v_corner.x * size + vec3(0.0, 1.0, 0.0) * (v_corner.y * 0.8 + 0.5) * size;
	if (curvature_radius > 0.0) {
		vec2 d = VERTEX.xz - CAMERA_POSITION_WORLD.xz;
		VERTEX.y -= dot(d, d) / (2.0 * curvature_radius);
	}
}

void fragment() {
	vec2 c = v_corner * vec2(1.0, 1.2);
	float r = length(c);
	float t = TIME * 0.35;
	// Billowing: two octaves of smooth noise rising through the puff.
	vec2 p = c * 1.6 + vec2(v_phase, v_phase * 0.7);
	float n = vn(p + vec2(0.0, -t)) * 0.65 + vn(p * 2.1 + vec2(3.1, -t * 1.6)) * 0.35;
	float puff = (1.0 - smoothstep(0.15, 1.0, r)) * smoothstep(0.25, 0.75, n + (1.0 - r) * 0.35);
	ALBEDO = vec3(0.97, 0.98, 1.0);
	ALPHA = puff * opacity * v_fade;
}
