// URP Vignette equivalent (intensity 0.2, smoothness 0.2, center 0.5 in the Unity Volume profile).
shader_type canvas_item;

uniform float intensity : hint_range(0.0, 1.0) = 0.2;
uniform float smoothness : hint_range(0.01, 1.0) = 0.2;
uniform vec4 vignette_color : source_color = vec4(0.0, 0.0, 0.0, 1.0);

void fragment() {
	vec2 d = abs(UV - vec2(0.5)) * intensity * 2.0;
	float vfactor = pow(clamp(1.0 - dot(d, d), 0.0, 1.0), smoothness * 5.0);
	COLOR = vec4(vignette_color.rgb, 1.0 - vfactor);
}
