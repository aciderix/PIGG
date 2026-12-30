"""Combine the single shadow-casting light with ambient in linear RGB.

Godot 4.7.2's Compatibility renderer stores its GLSL as plain text in the
export template. The scene uses one shadowed directional light, so both
contributions are in the same shader invocation. Apply exposure, tone mapping
and the transfer function once, as in Mobile. Keep every shader string the
same byte length and reject other templates instead of guessing offsets.

Upstream: drivers/gles3/shaders/scene.glsl, Godot 4.7.2 (MIT).
"""
from pathlib import Path


def linear_light(template: Path):
    original = template.read_bytes()
    base = b"""frag_color.rgb *= exposure;
#ifdef APPLY_TONEMAPPING
	frag_color.rgb = apply_tonemapping(frag_color.rgb);
#endif
	frag_color.rgb = linear_to_srgb(frag_color.rgb);"""
    direct = b"""additive_light_color *= exposure;
#ifdef APPLY_TONEMAPPING
	additive_light_color = apply_tonemapping(additive_light_color);
#endif
	additive_light_color = linear_to_srgb(additive_light_color);

	frag_color.rgb += additive_light_color;
#endif // USE_ADDITIVE_LIGHTING"""
    if original.count(base) != 1 or original.count(direct) != 1:
        raise RuntimeError("Unexpected Godot shader. Use the official 4.7.2 Web template.")
    combined = b"frag_color.rgb += additive_light_color;\n#endif\n\t" + base
    if len(combined) > len(direct):
        raise ValueError("Insufficient space for WebGL lighting shader")
    updated = original.replace(base, b" " * len(base)).replace(direct, combined.ljust(len(direct)))
    assert len(updated) == len(original)
    template.write_bytes(updated)
