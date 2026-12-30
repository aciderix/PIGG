// The Compatibility renderer shades in sRGB. v162 mixes the source_color
// palette, albedo array and palette-lock measurements in linear RGB.
vec3 td_linear(vec3 c) {
    return mix(pow((c + 0.055) / 1.055, vec3(2.4)), c / 12.92, lessThanEqual(c, vec3(0.04045)));
}
vec4 td_sample(vec3 uv, vec2 dx, vec2 dy) {
    vec4 raw = textureGrad(ground_albedo, uv, dx, dy);
    return vec4(td_linear(raw.rgb), raw.a);
}
vec3 td_srgb(vec3 c) {
    return mix(1.055 * pow(max(c, vec3(0.0)), vec3(1.0 / 2.4)) - 0.055, c * 12.92, lessThanEqual(c, vec3(0.0031308)));
}
