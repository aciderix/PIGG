// The disc of the sun, or of the moon at night (v120, WorldManager.SunDisc): a far quad turned to the camera, in the
// light's direction, moved every frame (drawn by the sky shader it followed the sky's updates, by steps). Behind every
// thing (placed near the camera's far end, the ground in front of it hides it), no fog, added to the sky.
shader_type spatial;
render_mode unshaded, blend_add, depth_draw_never, cull_disabled, fog_disabled, shadows_disabled;

uniform vec3 disc_color = vec3(1.0, 0.94, 0.83);
uniform float strength = 6.0;
uniform float halo = 0.35;   // a soft ring around it, of its colour

void vertex() {
	MODELVIEW_MATRIX = VIEW_MATRIX * mat4(INV_VIEW_MATRIX[0], INV_VIEW_MATRIX[1], INV_VIEW_MATRIX[2], MODEL_MATRIX[3]);
	MODELVIEW_MATRIX = MODELVIEW_MATRIX * mat4(vec4(length(MODEL_MATRIX[0].xyz), 0.0, 0.0, 0.0), vec4(0.0, length(MODEL_MATRIX[1].xyz), 0.0, 0.0),
		vec4(0.0, 0.0, length(MODEL_MATRIX[2].xyz), 0.0), vec4(0.0, 0.0, 0.0, 1.0));
}

void fragment() {
	// (the quad is four discs wide: the disc in the middle half, its halo fading out to the edge)
	float r = length(UV - 0.5) * 4.0;
	float disc = 1.0 - smoothstep(0.92, 1.0, r);
	float ring = halo * pow(max(1.0 - r / 2.0, 0.0), 3.0);
	ALBEDO = disc_color * (disc * strength + ring * min(strength, 1.5));
}
