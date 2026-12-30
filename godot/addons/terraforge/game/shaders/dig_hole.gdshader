// Dug ground (WorldManager.Dig): triplanar projection in world space (no stretching on the walls),
// dirt photo or the sand photo (COLOR.g = sand cell), darker with depth (COLOR.r).
shader_type spatial;
render_mode cull_disabled, diffuse_lambert, specular_disabled;

uniform sampler2DArray ground_albedo : source_color, filter_linear_mipmap, repeat_enable;
uniform sampler2D sand_tex : source_color, filter_linear_mipmap, repeat_enable;
uniform float sand_override = -1.0;   // >= 0: forces dirt (0) / sand (1) (spoil heaps: no vertex colours)
varying vec3 v_w;
global uniform vec2 origin_offset;   // the floating origin modulo 65536 m (see terrain_common)
varying vec3 v_n;

void vertex() {
	v_w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz + vec3(origin_offset.x, 0.0, origin_offset.y);
	v_n = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}

vec3 dirt(vec2 p) { return texture(ground_albedo, vec3(p * 0.5, 3.0)).rgb * vec3(0.78, 0.68, 0.58); }
// Damp sand in the pit: darker, more saturated than the dry beach, grain contrast enhanced (the photo
// is very uniform and averages out in the mipmaps).
vec3 sandc(vec2 p) {
	vec3 t = texture(sand_tex, p).rgb;
	vec3 m = vec3(0.84, 0.42, 0.08);   // linear mean of the photo
	t = m + (t - m) * 1.6;              // grain contrast (very uniform photo)
	return max(t, vec3(0.0)) * vec3(0.36, 0.31, 0.29);
}

void fragment() {
	vec3 bw = pow(abs(v_n), vec3(4.0));
	bw /= bw.x + bw.y + bw.z;
	float sand = sand_override >= 0.0 ? sand_override : COLOR.g;
	float shade = sand_override >= 0.0 ? 0.95 : COLOR.r;
	vec3 c;
	if (sand > 0.5) c = sandc(v_w.zy) * bw.x + sandc(v_w.xz) * bw.y + sandc(v_w.xy) * bw.z;
	else c = dirt(v_w.zy) * bw.x + dirt(v_w.xz) * bw.y + dirt(v_w.xy) * bw.z;
	// Darker toward the bottom (sand: faster), walls facing down-slope darker: reads as a hollow.
	float sh = mix(shade * shade, shade * shade * shade, sand);
	float wall = 1.0 - clamp(v_n.y, 0.0, 1.0);           // steep walls: in their own shadow
	ALBEDO = c * sh * (1.0 - 0.5 * wall);
	AO = mix(1.0, 0.35, 1.0 - shade);                     // less sky light toward the bottom
	AO_LIGHT_AFFECT = 0.6;
	ROUGHNESS = 1.0;
}
