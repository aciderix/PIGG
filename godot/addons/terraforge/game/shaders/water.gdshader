// Stylized tropical ocean, mobile friendly.
//  * Vertex Gerstner waves (4 trains), damped in shallow water and with distance.
//  * Water depth from a terrain height texture (no GPU depth-buffer read: cheap on mobile):
//    turquoise lagoons, deep blue ocean, clear shallows.
//  * Foam: shoreline foam, swash bands rolling toward the beach, foam on wave crests.
//  * Fresnel sky reflection, sun glints, light scattering through wave crests.
shader_type spatial;
render_mode blend_mix, depth_draw_never, cull_back, diffuse_lambert;

group_uniforms colors;
uniform vec4 shallow_color : source_color = vec4(0.16, 0.66, 0.74, 1.0);
uniform vec4 mid_color : source_color = vec4(0.04, 0.27, 0.52, 1.0);
uniform vec4 deep_color : source_color = vec4(0.02, 0.17, 0.30, 1.0);
uniform vec4 scatter_color : source_color = vec4(0.10, 0.65, 0.70, 1.0);
uniform vec4 sky_zenith : source_color = vec4(0.40, 0.66, 0.96, 1.0);
uniform vec4 sky_horizon : source_color = vec4(0.62, 0.82, 1.0, 1.0);
uniform vec4 foam_color : source_color = vec4(1.0, 1.0, 1.0, 1.0);
uniform float clarity = 1.1;        // how fast color/opacity build up with depth (per meter)
uniform float min_alpha = 0.3;
uniform float max_alpha = 0.99;

group_uniforms waves;
// xy = direction, z = steepness, w = wavelength (m)
// Wavelengths sized for the world scale (islands of 100-500 m, hills of 10-40 m):
// long gentle swell, no "giant" waves next to the beaches.
uniform vec4 wave_a = vec4(1.0, 0.35, 0.10, 46.0);  // ocean swell
uniform vec4 wave_b = vec4(0.6, 1.0, 0.09, 26.0);
uniform vec4 wave_c = vec4(-0.4, 0.9, 0.08, 12.0);
uniform vec4 wave_d = vec4(0.9, -0.5, 0.06, 5.5);
uniform float wave_height = 0.6;     // global multiplier (0 = flat)
uniform float wave_fade_start = 45.0;
uniform float wave_fade_end = 88.0;
uniform float detail_strength = 0.3;
uniform float detail_scale = 0.15625;
uniform vec2 detail_speed = vec2(0.035, 0.022);

group_uniforms foam;
uniform float shore_foam_depth = 0.22;
uniform float swash_band_depth = 0.75;
uniform float swash_speed = 1.1;
uniform float crest_foam = 0.4;

group_uniforms lighting;
uniform float sun_diffuse = 0.20;
uniform float specular_strength = 1.6;
uniform float shininess = 420.0;
uniform float reflection_strength = 0.38;

group_uniforms textures;
uniform sampler2D wave_texture : filter_linear_mipmap, repeat_enable;
uniform sampler2D foam_texture : filter_linear_mipmap, repeat_enable;
uniform sampler2D heightfield : filter_linear, repeat_disable;
uniform vec4 heightfield_rect = vec4(-256.0, -256.0, 512.0, 512.0);
uniform float heightfield_min = -2.5;
uniform float heightfield_range = 3.0;
uniform float ocean_depth = 2.0;      // open-ocean floor depth (meters, scales with the world)
uniform sampler2D lattice_noise : filter_linear, repeat_enable;
uniform float cloud_shadow_strength : hint_range(0.0, 1.0) = 0.45;
uniform float cloud_shadow_scale = 0.0078125;
uniform float curvature_radius = 6371000.0;
uniform vec4 wave_phase = vec4(0.0);   // floating-origin phase offsets, set from script
uniform vec2 cloud_wind = vec2(0.035, 0.015);

varying vec3 v_world;
global uniform vec2 origin_offset;   // the floating origin modulo 65536 m (see terrain_common): patterns only
varying vec3 v_normal;
varying float v_crest;
varying float v_foam;
varying float v_surf;   // 1 where waves come in, 0 in a puddle or over a flat a few centimetres under the sea
varying float v_cloud;

float cloud_noise_cell(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	i = mod(i, 512.0);
	return textureLod(lattice_noise, (i + f + 0.5) / 512.0, 0.0).a;
}

float heightfield_inside(vec2 xz) {
	vec2 uv = (xz - heightfield_rect.xy) / heightfield_rect.zw;
	vec2 e = smoothstep(vec2(0.0), vec2(0.06), uv) * (1.0 - smoothstep(vec2(0.94), vec2(1.0), uv));
	return e.x * e.y;
}

float terrain_height(vec2 xz) {
	vec2 uv = (xz - heightfield_rect.xy) / heightfield_rect.zw;
	if (uv.x < 0.0 || uv.y < 0.0 || uv.x > 1.0 || uv.y > 1.0) return -ocean_depth;
	return textureLod(heightfield, uv, 0.0).r * heightfield_range + heightfield_min;
}

vec3 gerstner(vec4 w, float amp, float phase, vec2 p, inout vec3 tangent, inout vec3 binormal) {
	float k = TAU / w.w;
	float c = sqrt(9.8 / k);
	vec2 d = normalize(w.xy);
	float f = k * (dot(d, p) - c * TIME) + phase;
	float steep = w.z * amp;
	float a = steep / k;
	float s = sin(f), co = cos(f);
	tangent += vec3(-d.x * d.x * steep * s, d.x * steep * co, -d.x * d.y * steep * s);
	binormal += vec3(-d.x * d.y * steep * s, d.y * steep * co, -d.y * d.y * steep * s);
	return vec3(d.x * a * co, a * s, d.y * a * co);
}

void vertex() {
	vec3 wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	float depth = max(-terrain_height(wp.xz), 0.0);
	float dist = length(wp.xz - CAMERA_POSITION_WORLD.xz);
	// Full swell offshore, calmer in lagoons, flat on the beach.
	float lagoon = mix(0.5, 1.0, smoothstep(2.0, ocean_depth * 0.5, depth));
	float amp = wave_height * lagoon * smoothstep(0.05, 1.2, depth) * (1.0 - smoothstep(wave_fade_start, wave_fade_end, dist));

	vec3 t = vec3(1.0, 0.0, 0.0);
	vec3 b = vec3(0.0, 0.0, 1.0);
	vec3 off = vec3(0.0);
	off += gerstner(wave_a, amp, wave_phase.x, wp.xz, t, b);
	off += gerstner(wave_b, amp, wave_phase.y, wp.xz, t, b);
	off += gerstner(wave_c, amp, wave_phase.z, wp.xz, t, b);
	off += gerstner(wave_d, amp, wave_phase.w, wp.xz, t, b);

	// Model matrix is a pure translation: local offset == world offset.
	VERTEX += off;
	if (curvature_radius > 0.0) {
		vec2 dc = wp.xz - CAMERA_POSITION_WORLD.xz;
		VERTEX.y -= dot(dc, dc) / (2.0 * curvature_radius);
	}
	v_world = wp + off;
	v_normal = normalize(cross(b, t));
	// Surf only where the waves come in and break: on the slope of a beach, deeper water a few metres out. Not in a
	// puddle among the rocks of a bench (the sea a few centimetres over a dip of the shore, land nearly all round: a
	// white diamond the shape of the terrain's triangles round a vertex just below the sea, v73-v75), nor all over a
	// flat a few centimetres under the sea (a river mouth's bar: a white sheet tens of metres wide, v75). Read on the
	// depth map round the point, 6 and 12 m away, per vertex (2 m apart near the camera; per pixel it cost eight reads
	// on every pixel of the shallows, v76).
	v_surf = 1.0;
	if (depth < swash_band_depth) {
		float land = 0.0, deep = 0.0;
		for (int i = 0; i < 8; i++) {
			float a = float(i) * 0.785398;
			float rr = (i % 2 == 0) ? 12.0 : 6.0;
			float th = terrain_height(wp.xz + vec2(cos(a), sin(a)) * rr);
			land += step(0.02, th);
			deep = max(deep, -th);
		}
		v_surf = (1.0 - smoothstep(0.45, 0.8, land / 8.0)) * smoothstep(0.12, 0.4, deep);
	}
	float max_h = (wave_a.z * wave_a.w + wave_b.z * wave_b.w + wave_c.z * wave_c.w + wave_d.z * wave_d.w) / TAU;
	v_crest = clamp(off.y / max(max_h * wave_height, 0.001), -1.0, 1.0);
}

void fragment() {
	float dist = length(v_world - CAMERA_POSITION_WORLD);
	float detail_fade = 1.0 - smoothstep(120.0, 600.0, dist);

	vec2 pw = v_world.xz + origin_offset;   // (the patterns: continuous across an origin shift)
	vec2 uv = pw * detail_scale;
	vec2 s = texture(wave_texture, uv + TIME * detail_speed).rg * 2.0 - 1.0;
	s += texture(wave_texture, uv * 1.75 - TIME * detail_speed * 1.31 + vec2(0.37, 0.11)).rg * 2.0 - 1.0;
	vec3 n = normalize(v_normal + vec3(-s.x, 0.0, -s.y) * detail_strength * detail_fade);
	// Far sea: large ripples (~40-100 m) so the open water never turns into a pale mirror.
	float far_w = smoothstep(150.0, 600.0, dist) * (1.0 - smoothstep(6000.0, 15000.0, dist));
	if (far_w > 0.0) {
		vec2 uf = pw * 0.0234375;
		vec2 f = texture(wave_texture, uf + TIME * detail_speed * 0.35).rg * 2.0 - 1.0;
		f += texture(wave_texture, uf * 0.43 - TIME * detail_speed * 0.2 + vec2(0.71, 0.29)).rg * 2.0 - 1.0;
		n = normalize(n + vec3(-f.x, 0.0, -f.y) * 0.16 * far_w);
	}
	NORMAL = normalize((VIEW_MATRIX * vec4(n, 0.0)).xyz);

	// Depth-based color and opacity
	float ground = terrain_height(v_world.xz);
	float depth = max(v_world.y - ground, 0.0);
	// Colors relative to the open-ocean depth (the sea floor reads as deep water).
	float t1 = 1.0 - exp(-depth * clarity * 4.0 / ocean_depth);
	float t2 = smoothstep(0.18 * ocean_depth, 0.92 * ocean_depth, depth);
	vec3 water = mix(shallow_color.rgb, mid_color.rgb, t1);
	water = mix(water, deep_color.rgb, t2);
	float alpha = mix(min_alpha, max_alpha, t1);
	// Beyond the depth map, let the terrain's own underwater colors show through (distant lagoons).
	float inside = heightfield_inside(v_world.xz);
	alpha = mix(0.55, alpha, inside);
	water = mix(mix(mid_color.rgb, deep_color.rgb, 0.5), water, inside);

	// Light scattering through wave crests
	water += scatter_color.rgb * max(v_crest, 0.0) * 0.18 * (1.0 - t2 * 0.5);

	// Fresnel reflection of a sky gradient
	float ndv = clamp(dot(NORMAL, VIEW), 0.0, 1.0);
	float fresnel = 0.02 + 0.98 * pow(1.0 - ndv, 5.0);
	vec3 r = (INV_VIEW_MATRIX * vec4(reflect(-VIEW, NORMAL), 0.0)).xyz;
	vec3 sky = mix(sky_horizon.rgb, sky_zenith.rgb, pow(clamp(r.y, 0.0, 1.0), 0.5));

	// Foam
	float foam_tex = texture(foam_texture, pw * 0.5625 + vec2(TIME * 0.02, TIME * -0.012)).r;
	float foam_tex2 = texture(foam_texture, pw * 1.3125 - vec2(TIME * 0.03, TIME * 0.017)).r;
	float pattern = clamp(foam_tex * 0.65 + foam_tex2 * 0.55, 0.0, 1.0);
	float shore = 1.0 - smoothstep(0.0, shore_foam_depth, depth);
	float swash_phase = depth * 16.0 - TIME * swash_speed + foam_tex * 2.0;
	float swash = smoothstep(0.55, 1.0, sin(swash_phase)) * (1.0 - smoothstep(0.05, swash_band_depth, depth));
	// (no surf in puddles and over flats: see the vertex shader; puddles are clear water)
	float surf = v_surf;
	if (depth < swash_band_depth) {
		shore *= surf;
		swash *= surf;
		alpha *= mix(0.6, 1.0, surf);
	}
	float crest = smoothstep(0.5, 0.9, v_crest) * crest_foam;
	float foam = clamp(shore * (0.35 + pattern * 0.8) + swash * pattern + crest * pattern, 0.0, 1.0);
	// Far away the bubbly pattern would alias: a soft white surf line along the coast instead.
	float far_mix = smoothstep(60.0, 220.0, dist);
	float far_foam = (1.0 - smoothstep(0.0, 0.3, depth)) * 0.6 * (1.0 - smoothstep(1500.0, 6000.0, dist)) * surf;
	foam = mix(foam, far_foam, far_mix) * step(0.001, depth);
	v_foam = foam;
	vec2 cp = vec2(pw.x, -pw.y) * cloud_shadow_scale + TIME * cloud_wind;
	float cn = cloud_noise_cell(cp) * 0.6 + cloud_noise_cell(cp * 2.3 + vec2(3.7, 1.3)) * 0.4;
	v_cloud = 1.0 - smoothstep(0.52, 0.72, cn) * cloud_shadow_strength;

	ALBEDO = mix(water, foam_color.rgb, foam);
	EMISSION = sky * fresnel * reflection_strength * (1.0 - foam);
	ALPHA = clamp(alpha + fresnel * 0.25 + foam, 0.0, 1.0);
	// Over land (heightfield above sea level) the sea is never drawn: it showed inside low river channels.
	ALPHA *= 1.0 - smoothstep(1.0, 1.8, ground) * inside;   // (beaches keep their swash; channels are covered by the river)
	ROUGHNESS = 0.08;
	METALLIC = 0.0;
	SPECULAR = 0.0;
}

void light() {
	float ndl = max(dot(NORMAL, LIGHT), 0.0);
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * ndl * mix(sun_diffuse, 1.0, v_foam) * ATTENUATION * v_cloud;
	vec3 h = normalize(LIGHT + VIEW);
	float spec = pow(max(dot(NORMAL, h), 0.0), shininess) * specular_strength * (1.0 - v_foam);
	SPECULAR_LIGHT += LIGHT_COLOR / PI * spec * ATTENUATION * v_cloud * v_cloud;
}
