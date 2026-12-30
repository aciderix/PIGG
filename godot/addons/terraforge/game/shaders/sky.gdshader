// Stylized tropical sky: blue gradient, warm sun with halo, soft cumulus clouds.
// Clouds and sun disc are skipped in the radiance (ambient) pass; the sky is static, so the
// ambient cubemap is computed once (no per-frame cost besides the visible background).
shader_type sky;
render_mode use_debanding;

uniform vec4 zenith_color : source_color = vec4(0.40, 0.66, 0.96, 1.0);
uniform vec4 horizon_color : source_color = vec4(0.62, 0.82, 1.0, 1.0);
uniform vec4 ground_color : source_color = vec4(0.62, 0.82, 1.0, 1.0);
uniform vec4 sun_glow_color : source_color = vec4(1.0, 0.86, 0.62, 1.0);
uniform float sun_glow = 0.45;
uniform float energy = 1.0;
// the day (v119, WorldManager.DayCycle): the stars at night (fixed: no TIME here, else the ambient light would be
// recomputed every frame). The sun's direction and colour are given (v120), not the light's: the light moves every
// frame (shadows without jumps) and a sky that reads it is recomputed whenever it moves; these follow by steps of a
// degree. Its disc is drawn apart (sun_disc.gdshader, WorldManager.SunDisc), smoothly.
uniform float stars = 0.0;
uniform vec3 sun_dir = vec3(0.5499, 0.6199, 0.5599);    // toward the sun (the scene's: SetupSun)
uniform vec3 sun_color : source_color = vec3(1.0, 0.94, 0.83);
// a low sun's warm band along the horizon on its side (v121, setting and rising: the player wanted « un beau coucher de
// soleil »), 0 to 1, and its colour
uniform float sunset = 0.0;
uniform vec4 sunset_color : source_color = vec4(1.0, 0.45, 0.2, 1.0);

uniform sampler2D cloud_noise : filter_linear, repeat_enable;
uniform float cloud_coverage : hint_range(0.0, 1.0) = 0.46;
uniform float cloud_scale = 0.9;
uniform float cloud_softness = 0.22;
uniform vec4 cloud_light : source_color = vec4(1.0, 1.0, 1.0, 1.0);
uniform vec4 cloud_shade : source_color = vec4(0.74, 0.80, 0.90, 1.0);

float vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	i = mod(i, 512.0);
	return textureLod(cloud_noise, (i + f + 0.5) / 512.0, 0.0).r;
}

// a star in one cell of a grid on the sky in three in a hundred, of its own brightness and warmth
vec3 star_field(vec3 d) {
	vec3 p = d * 170.0;
	vec3 c = floor(p);
	vec3 f = fract(p) - 0.5;
	float h = fract(sin(dot(c, vec3(12.9898, 78.233, 37.719))) * 43758.5453);
	if (h < 0.97) return vec3(0.0);
	float k = fract(h * 113.7);
	vec3 off = vec3(fract(h * 7.3), fract(h * 3.1), fract(h * 5.7)) - 0.5;
	float r = length(f - off * 0.5);
	float b = smoothstep(0.30, 0.0, r) * (0.35 + 0.65 * k * k);
	return b * mix(vec3(0.75, 0.82, 1.0), vec3(1.0, 0.92, 0.80), fract(h * 31.0));
}

float fbm(vec2 p) {
	float v = 0.0, a = 0.5;
	for (int i = 0; i < 5; i++) {
		v += a * vnoise(p);
		p = mat2(vec2(0.8, 0.6), vec2(-0.6, 0.8)) * p * 2.03 + vec2(3.1, 1.7);
		a *= 0.5;
	}
	return v;
}

void sky() {
	vec3 d = EYEDIR;
	float h = d.y;
	vec3 col;
	if (h >= 0.0) {
		col = mix(horizon_color.rgb, zenith_color.rgb, pow(h, 0.5));
	} else {
		col = mix(horizon_color.rgb, ground_color.rgb, clamp(-h * 3.0, 0.0, 1.0));
	}

	if (sunset > 0.0) {
		vec2 sd = normalize(sun_dir.xz + vec2(1e-4, 0.0));
		vec2 ed = normalize(d.xz + vec2(1e-4, 0.0));
		float az = max(dot(sd, ed), 0.0);
		float band = exp(-max(h, 0.0) * 6.0) * (0.2 + 0.8 * az * az * az);
		col = mix(col, sunset_color.rgb, clamp(band * sunset, 0.0, 0.85));
	}
	float sun_dot = max(dot(d, normalize(sun_dir)), 0.0);
	col += sun_glow_color.rgb * (pow(sun_dot, 12.0) * sun_glow + pow(sun_dot, 2.0) * 0.08);

	if (!AT_CUBEMAP_PASS) {
		if (stars > 0.0 && h > 0.0) {
			col += star_field(d) * stars * 1.6 * smoothstep(0.0, 0.12, h);
		}
		if (h > 0.0) {
			vec2 uv = d.xz / (h + 0.12) * cloud_scale;
			float n = fbm(uv);
			float c = smoothstep(1.0 - cloud_coverage, 1.0 - cloud_coverage + cloud_softness, n);
			c *= smoothstep(0.0, 0.05, h);
			float lit = clamp(fbm(uv + sun_dir.xz * 0.08) - n + 0.6, 0.0, 1.0);
			vec3 cc = mix(cloud_shade.rgb, cloud_light.rgb, lit);
			cc += sun_glow_color.rgb * pow(sun_dot, 6.0) * 0.4;
			col = mix(col, cc, c * 0.92);
		}
	}
	COLOR = col * energy;
}
