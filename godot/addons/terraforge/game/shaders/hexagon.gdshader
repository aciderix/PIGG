// Hexagon tiles: stylized color with per-tile variation, bevel highlight and baked contact
// shadow (vertex color), sky ambient, shadows. The tops carry the same ground photo as the terrain
// (same world mapping, so the pattern continues across tiles), recoloured to the tile colour.
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_back, diffuse_lambert, specular_disabled;

uniform vec4 albedo : source_color = vec4(0.40, 0.76, 0.26, 1.0);
uniform vec4 albedo_alt : source_color = vec4(0.58, 0.80, 0.28, 1.0);
uniform float tile_variation : hint_range(0.0, 1.0) = 0.5;
uniform sampler2D lattice_noise : filter_linear, repeat_enable;
uniform float cloud_shadow_strength : hint_range(0.0, 1.0) = 0.45;
uniform float cloud_shadow_scale = 0.0078125; // 1/128: period 65536 m
uniform float curvature_radius = 6371000.0;
uniform vec2 cloud_wind = vec2(0.035, 0.015);
uniform sampler2DArray ground_albedo : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform float ground_layer = 0.0;              // 0 = grass, 4 = sand (terrain layer order)
uniform vec3 ground_mean = vec3(0.330, 0.310, 0.056);
uniform float texture_strength : hint_range(0.0, 1.0) = 0.0;
uniform float palette_lock : hint_range(0.0, 1.0) = 0.6;

varying float v_tint;
varying float v_shade;
varying float v_cloud;
varying vec3 v_world;
global uniform vec2 origin_offset;   // the floating origin modulo 65536 m (see terrain_common)
varying float v_top;

float cloud_noise_cell(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	i = mod(i, 512.0);
	return textureLod(lattice_noise, (i + f + 0.5) / 512.0, 0.0).a;
}

float cloud_shadow(vec2 xz) {
	vec2 p = xz * cloud_shadow_scale + TIME * cloud_wind;
	float n = cloud_noise_cell(p) * 0.6 + cloud_noise_cell(p * 2.3 + vec2(3.7, 1.3)) * 0.4;
	return 1.0 - smoothstep(0.52, 0.72, n) * cloud_shadow_strength;
}

float hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}

varying vec3 v_nrm;
uniform float side_layer = 3.0;
// Tiles sink into the ground between these distances (no patch popping at the draw distance).
uniform float hex_fade_start = 90.0;
uniform float hex_fade_end = 130.0;   // ground photo layer on the hexagon sides (dirt; sand for beach tiles)

void vertex() {
	// MODEL_MATRIX includes the MultiMesh instance transform: origin = tile center.
	float fd = length(MODEL_MATRIX[3].xyz - CAMERA_POSITION_WORLD);
	VERTEX.y -= smoothstep(hex_fade_start, hex_fade_end, fd) * 0.6;   // tile height 0.5 (local)
	vec3 wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	if (curvature_radius > 0.0) {
		vec2 dc = wp.xz - CAMERA_POSITION_WORLD.xz;
		VERTEX.y -= dot(dc, dc) / (2.0 * curvature_radius);
	}
	vec3 to = MODEL_MATRIX[3].xyz + vec3(origin_offset.x, 0.0, origin_offset.y);
	v_tint = hash12(floor(mod(to.xz, 4096.0) * 2.0));
	v_shade = COLOR.r;
	vec2 xz = vec2(to.x, -to.z);
	v_cloud = cloud_shadow(xz);
	v_world = vec3(wp.x + origin_offset.x, wp.y, -(wp.z + origin_offset.y));
	v_top = smoothstep(0.7, 0.95, NORMAL.y);
	v_nrm = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}

void fragment() {
	vec2 gdx = dFdx(v_world.xz) * 1.25, gdy = dFdy(v_world.xz) * 1.25;   // uniform control flow
	vec3 c = mix(albedo.rgb, albedo_alt.rgb, v_tint * tile_variation);
	c *= 0.93 + 0.14 * fract(v_tint * 7.31) * tile_variation;
	if (texture_strength > 0.0 && v_top > 0.0) {
		float dist = length(VERTEX);
		vec2 xz = v_world.xz;
		// Same real-size tiles as the terrain (2 m grass, 4 m sand), x4 farther away.
		float s0 = ground_layer > 3.5 ? 4.0 : 2.0;
		float w1 = smoothstep(s0 * 14.0, s0 * 35.0, dist);
		vec3 t = vec3(0.0);
		if (w1 < 1.0) t = textureGrad(ground_albedo, vec3(xz / s0, ground_layer), gdx / s0, gdy / s0).rgb;
		if (w1 > 0.0) t = mix(t, textureGrad(ground_albedo, vec3(xz * (0.25 / s0), ground_layer), gdx * (0.25 / s0), gdy * (0.25 / s0)).rgb, w1);
		vec3 ratio = clamp(t / max(ground_mean, vec3(0.02)), vec3(0.55), vec3(1.6));
		vec3 tc = mix(t, c * ratio, palette_lock);
		c = mix(c, tc, texture_strength * v_top);
	}
	// Sides: the photo's grain projected vertically (2 m tiles), as a ratio to its own average colour,
	// so the side keeps its colour but is not a flat plastic band.
	if (texture_strength > 0.0 && v_top < 1.0) {
		vec3 an = abs(v_nrm);
		bool along_x = an.x > an.z;
		vec2 p = (along_x ? v_world.zy : v_world.xy) * 0.5;
		vec2 sdx = (along_x ? dFdx(v_world.zy) : dFdx(v_world.xy)) * 0.5, sdy = (along_x ? dFdy(v_world.zy) : dFdy(v_world.xy)) * 0.5;
		vec3 ts = textureGrad(ground_albedo, vec3(p, side_layer), sdx, sdy).rgb;
		vec3 mean = textureLod(ground_albedo, vec3(0.5, 0.5, side_layer), 12.0).rgb;
		vec3 r = clamp(ts / max(mean, vec3(0.005)), vec3(0.4), vec3(1.8));
		c *= mix(vec3(1.0), r, texture_strength * (1.0 - v_top));
	}
	// Beyond ~50 m the tiles take the terrain's olive tone and their sides stop standing out (bright
	// green striped fields in the middle distance otherwise).
	float far_t = smoothstep(50.0, 120.0, length(VERTEX));
	c = mix(c, c * vec3(1.12, 0.74, 0.5), far_t * 0.85);
	float shade = mix(mix(0.75, 1.0, v_shade), 0.95, far_t);
	ALBEDO = c * shade;
	AO = v_shade;
	AO_LIGHT_AFFECT = 0.6;
	ROUGHNESS = 1.0;
	METALLIC = 0.0;
	SPECULAR = 0.0;
}

void light() {
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * max(dot(NORMAL, LIGHT), 0.0) * ATTENUATION * v_cloud;
}
