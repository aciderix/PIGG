// What floats rides the sea (docs/MEGAPACK.md): the height of the water at a point of the world, worked out as
// water.gdshader's vertices are, from the same values (WorldManager.SendSea gives them to both): its trains of waves (the
// shortest, 2 cm, left out), its depth map, its calmer lagoons and its fades. A boat moored at the quay lay still while the
// sea went 30 cm up and down around it: full of water, then in the air.
global uniform sampler2D sea_bed : filter_linear, repeat_disable;   // the water's heightfield (metres) ...
global uniform vec4 sea_bed_rect;   // ... where it lies (x, z, its sizes)
global uniform vec4 sea_swell;      // the waves' height (wave_height), the ocean's depth, where they start to fade out, where they end
global uniform vec4 sea_wave_a;     // a train of waves: its wave vector (x, z: radians a metre), its speed (radians a second),
global uniform vec4 sea_wave_b;     // its height for a wave_height of 1 (metres)
global uniform vec4 sea_wave_c;
global uniform vec4 sea_phase;      // the trains' phases (the floating origin)

// p: the point (x, z), eye: the main camera's.
float sea_rise(vec2 p, vec2 eye) {
	vec2 uv = (p - sea_bed_rect.xy) / max(sea_bed_rect.zw, vec2(1e-3));
	float bed = uv.x < 0.0 || uv.y < 0.0 || uv.x > 1.0 || uv.y > 1.0 ? -sea_swell.y : textureLod(sea_bed, uv, 0.0).r;
	float depth = max(-bed, 0.0);
	float amp = sea_swell.x * mix(0.5, 1.0, smoothstep(2.0, sea_swell.y * 0.5, depth)) * smoothstep(0.05, 1.2, depth)
		* (1.0 - smoothstep(sea_swell.z, sea_swell.w, distance(p, eye)));
	vec3 f = vec3(dot(sea_wave_a.xy, p), dot(sea_wave_b.xy, p), dot(sea_wave_c.xy, p)) - vec3(sea_wave_a.z, sea_wave_b.z, sea_wave_c.z) * TIME + sea_phase.xyz;
	return amp * dot(vec3(sea_wave_a.w, sea_wave_b.w, sea_wave_c.w), sin(f));
}
