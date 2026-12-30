// The body of terrain_baked.gdshader and terrain_baked_holes.gdshader (v129: two variants, the cut only in the
// second, for the tiles holding a dug hole).
#include "res://addons/terraforge/game/shaders/terrain_common.gdshaderinc"

// Ratio of the photo to its own average (its 1x1 mip, linear like the samples): averages to 1, so the
// grain is added without changing the baked colour. (The M_* constants are sRGB means: not usable here.)
// w: the photo's relief (height blending between the ground classes).
vec4 detail_ratio_dom(float layer, vec2 xz, float dist, vec2 g_dx, vec2 g_dy, out vec3 dom) {
	mediump vec4 t = gtex_dom(layer, xz, dist, 0.0, g_dx, g_dy, dom);
	mediump vec3 mean = textureLod(ground_albedo, vec3(0.5, 0.5, layer), 12.0).rgb;
	return vec4(clamp(t.rgb / max(mean, vec3(0.005)), vec3(0.0), vec3(2.5)), t.a);
}

// (the sand's along the shore, v112: gtex_sand)
vec4 sand_ratio(vec2 xz, float dist, vec2 g_dx, vec2 g_dy, vec2 cs, out vec4 sdom) {
	mediump vec4 t = gtex_sand(xz, dist, 0.0, g_dx, g_dy, cs, sdom);
	mediump vec3 mean = textureLod(ground_albedo, vec3(0.5, 0.5, L_SAND), 12.0).rgb;
	return vec4(clamp(t.rgb / max(mean, vec3(0.005)), vec3(0.0), vec3(2.5)), t.a);
}

vec4 detail_ratio(float layer, vec3 mean_unused, vec2 xz, float dist, vec2 g_dx, vec2 g_dy) {
	mediump vec4 t = gtex(layer, xz, dist, 0.0, g_dx, g_dy);
	mediump vec3 mean = textureLod(ground_albedo, vec3(0.5, 0.5, layer), 12.0).rgb;
	return vec4(clamp(t.rgb / max(mean, vec3(0.005)), vec3(0.0), vec3(2.5)), t.a);
}

void fragment() {
#ifdef DIG_HOLES
	// (v129: only the tiles holding a hole, terrain_baked_holes.gdshader; see terrain_body)
	if (dig_cut(v_world.xz)) discard;
#endif
	float canopy_ao = 1.0;   // (trial « canopée »: the crowns' sky occlusion, and for light() v_canopy)
	vec3 canopy_v = vec3(1.0, 0.0, 0.0);
	vec3 n = normalize(v_normal_ws);
	float slope = clamp(1.0 - n.y, 0.0, 1.0);
	vec3 pos = v_world;
	// A face steeper than ~60 degrees is a wall whatever its vertices say (see terrain_body: the foot of a wall drawn
	// as a staircase by the mesh, triangles from the beach up the wall that the top-down colour map stretched into
	// flat brown teeth, v72): the cliff photo on it, lit as the face it is where its vertices disagree.
	// (from the view-space position: derivatives of world coordinates 10 to 30 km out were speckled by rounding)
	vec3 fnrm = (INV_VIEW_MATRIX * vec4(cross(dFdx(VERTEX), dFdy(VERTEX)), 0.0)).xyz;
	fnrm *= sign(fnrm.y) / max(length(fnrm), 1e-9);
	float face_slope = clamp(1.0 - fnrm.y, 0.0, 1.0);
	float face_wall = smoothstep(0.5, 0.72, face_slope);
	n = normalize(mix(n, fnrm, face_wall * smoothstep(0.15, 0.4, face_slope - slope) * 0.8));
	slope = max(slope, face_slope * face_wall);
	float vH = pos.y;
	vec2 xz = pos.xz;
	vec2 g_dx = dFdx(pos.xz) * 1.25;
	vec2 g_dy = dFdy(pos.xz) * 1.25;
	float dist = length(VERTEX);
	float sandbank_mode = v_island.w < 0.0 ? 1.0 : 0.0;
	float snowline = max(v_island.w, 0.01) * 10000.0;

	// (colours and their blends in 16 bits, v129: the ground's shader spilled its registers to memory, Arm's advice)
	mediump vec4 bk = texture(bake_tex, vec3(v_buv, bake_info.y));
	mediump vec3 col = bk.rgb;
	float sandw = clamp((bk.a - 0.5) * 2.0, 0.0, 1.0);
	float rockw = clamp((0.5 - bk.a) * 2.0, 0.0, 1.0);
	float grassw = 1.0 - sandw - rockw;

	// Photo detail: the bake holds the average colour at its texel size; the ratio brings back the
	// texture grain at the pixel's own scale (cascades by distance, like the live shader).
	float main_layer = L_GRASS;
	vec3 rock_dom = vec3(0.0);
	vec2 sand_cs = sand_turn(n);
	vec4 sand_dom = vec4(0.0);
	if (texture_strength > 0.0 && vH >= sea_level - 0.5) {
		// Height blending of the three classes (their grains switch where the reliefs say, not in a fade).
		mediump vec4 dg = vec4(1.0, 1.0, 1.0, 0.5), ds = vec4(1.0, 1.0, 1.0, 0.3), dr = vec4(1.0, 1.0, 1.0, 0.55);
		if (grassw > 0.04) dg = detail_ratio(L_GRASS, M_GRASS, xz, dist, g_dx, g_dy);
		if (sandw > 0.04) ds = sand_ratio(xz, dist, g_dx, g_dy, sand_cs, sand_dom);
		// (the rock hex-tiled, v107: in Medium it was the same 8 m tile everywhere, no anti-tiling at all)
		if (rockw > 0.04) dr = detail_ratio_dom(L_ROCK, xz, dist, g_dx, g_dy, rock_dom);
		float tgw = grassw > 0.04 ? dg.a + grassw * 1.6 : -9.0;
		float tsw = sandw > 0.04 ? ds.a + sandw * 1.6 : -9.0;
		float trw = rockw > 0.04 ? dr.a + rockw * 1.6 : -9.0;
		float hm = max(tgw, max(tsw, trw)) - 0.22;
		float bg = max(tgw - hm, 0.0), bs = max(tsw - hm, 0.0), br = max(trw - hm, 0.0);
		float bsum = bg + bs + br;
		mediump vec3 d = bsum > 0.0 ? (dg.rgb * bg + ds.rgb * bs + dr.rgb * br) / bsum : vec3(1.0);
		main_layer = br > max(bg, bs) ? L_ROCK : (bs > bg ? L_SAND : L_GRASS);
		// Rivers: pebbles in the bed and on the bars, earth along the waterline, laid out as in the live shader from the
		// same per-vertex values; the colour map holds their colours, this their grain. (With only the grass / sand / rock
		// grains, the pebbles under the water were drawn as earth with the grain of grass, the player's screenshot, v73.)
		// (near sea level they turn into sand, as in the live shader: the colour map's class says sand there)
		float wetb = v_hydro.y;
		float landw = smoothstep(0.4, 2.5, vH);
		float pebw = max(smoothstep(0.88, 0.97, wetb) * landw, smoothstep(0.05, 0.9, v_bar));
		float earthw = smoothstep(0.62, 0.76, wetb) * (1.0 - pebw) * landw;
		if (pebw > 0.04) {
			d = mix(d, detail_ratio(L_RIVERBED, M_RIVERBED, xz, dist, g_dx, g_dy).rgb, pebw);
			if (pebw > 0.5) main_layer = L_RIVERBED;
		}
		if (earthw > 0.04) {
			d = mix(d, detail_ratio(L_DIRT, M_DIRT, xz, dist, g_dx, g_dy).rgb, earthw);
			if (earthw > 0.5) main_layer = L_DIRT;
		}
		// Settlements: the grain of their paving, dirt ways and yards, fields (their colours are in the colour map).
		mediump vec4 plc = place_paint(xz, n, v_place, g_dx, g_dy);
		if (max(max(plc.x, plc.y), max(plc.z, plc.w)) > 0.004) {
			float pv = smoothstep(0.35, 0.6, plc.x);
			float wy = smoothstep(0.35, 0.6, plc.y) * (1.0 - pv);
			float fd = smoothstep(0.4, 0.65, plc.z) * (1.0 - pv) * (1.0 - wy);
			float br = smoothstep(0.25, 0.75, plc.w) * (1.0 - pv) * (1.0 - wy);
			float dw = max(max(pv, wy), br * 0.85);   // (streets, ways and yards: the grain of packed earth)
			if (dw > 0.04) {
				mediump vec3 dr = detail_ratio(L_DIRT, M_DIRT, xz, dist, g_dx, g_dy).rgb;
				dr = mix(dr, vec3(dot(dr, vec3(0.3, 0.59, 0.11))), pv);   // (streets: light and shade only, see terrain_body)
				d = mix(d, dr, dw);
				if (dw > 0.5) main_layer = L_DIRT;
			}
			if (fd > 0.04) d = mix(d, detail_ratio(L_PLAIN, M_PLAIN, xz, dist, g_dx, g_dy).rgb, fd);
		}
		col *= mix(vec3(1.0), d, texture_strength);   // live colour = k x photo: baked mean x (photo / photo mean)
	}

	// Micro relief: the dominant layer's normal map, close to the camera only. (v129: worked out here, right after the
	// detail photos, and only the bent normal kept: done at the end, every piece and derivative it needs stayed alive
	// through the whole shader, which spilled its registers to memory: 205 cycles of memory traffic a pixel, 161 so)
	vec3 n_rel = n;
	if (texture_strength > 0.0 && vH >= sea_level) {
		float s0 = layer_scale(main_layer);
		float near_n = 1.0 - smoothstep(s0 * 6.0, s0 * 15.0, dist);
		if (near_n > 0.0) {
			float planar = smoothstep(0.35, 0.8, n.y);
			// (the rock: the relief of its hex piece that shows, v107)
			// (the rock's piece as its colour kept it; the others' by position: hex_dom)
			vec3 dom_n = main_layer > 5.5 ? rock_dom : hex_dom(xz / s0, hex_turns(main_layer));
			mediump vec2 tnxy = hex_layer(main_layer) ? hex_normal(main_layer, xz / s0, dom_n, g_dx / s0, g_dy / s0)
				: textureGrad(ground_normal, vec3(xz / s0, main_layer), g_dx / s0, g_dy / s0).xy * 2.0 - 1.0;
			if (main_layer == L_SAND && dist < SAND_TURN_END) tnxy = mix(hex_normal_cs(L_SAND, xz / s0, sand_dom, g_dx / s0, g_dy / s0, sand_cs), tnxy, smoothstep(48.0, SAND_TURN_END, dist));
			mediump vec2 dn = tnxy * near_n * texture_normal_strength * planar * texture_strength * layer_relief(main_layer);
			n_rel = normalize(n + vec3(dn.x, 0.0, dn.y));
		}
	}

	// Steep walls (gorges, waterfall head walls): the top-down bake squeezes a vertical face into a texel or
	// two (long streaks), so the cliff photo is projected on the vertical planes here, live.
	float cliff_w = max(smoothstep(0.55, 0.8, slope), face_wall);
	float cliff_nw = 0.0, cliff_tx = 0.0;
	vec3 cliff_dx = vec3(0.0), cliff_dz = vec3(0.0);
	vec2 c_dx = dFdx(pos.zy) * 1.25, c_dy = dFdy(pos.zy) * 1.25;   // (in uniform control flow: read in branches)
	vec2 c2_dx = dFdx(pos.xy) * 1.25, c2_dy = dFdy(pos.xy) * 1.25;
	// Walls plunging into the sea (the round coves): a bake texel at the waterline holds the sea bed and the wall above
	// it together, and the blue of the sea bed ran up the rock in streaks (v69, the player's screenshots). Above the
	// water, steep ground whose baked colour is the sea bed's, or just above the waterline, is drawn live as rock.
	if (vH >= sea_level && vH < sea_level + 40.0) {
		float seabed = smoothstep(0.03, 0.15, bk.b - bk.r);
		float near_water = 1.0 - smoothstep(sea_level + 6.0, sea_level + 14.0, vH);
		cliff_w = max(cliff_w, smoothstep(0.15, 0.35, slope) * max(seabed, near_water));
	}
	// Sea cliffs (v_ctop > 0, the top of the sheer wall): their rock band as the live shader cuts it (terrain_body: c_band,
	// per pixel by height, ragged top, curtains of plants), the photo over all of it. (v106: a sheer wall is a staircase
	// of triangles in the mesh, a vertex every 2 m; its less steep ones, under the slope's thresholds above, showed the
	// colour map, and the wall was drawn in a lattice of 2 m cells.)
	if (v_ctop > 1.5) {
		float px_c = length(fwidth(pos.xz)) + 1e-5;
		float cn = (vnoise4(xz / 8.0).x - 0.5) + (vnoise4(xz / 2.0 + vec2(37.0, 11.0)).y - 0.5) * 0.5 * aa_weight(px_c / 2.0);
		float drape = max(vnoise4(xz / 4.0 + vec2(13.0, 29.0)).w - 0.5, 0.0) * 16.0 * (0.4 + vnoise4(xz / 16.0 + vec2(3.0, 7.0)).z);
		float ce = v_ctop + cn * 3.0 + (vnoise4(xz / 32.0 + vec2(9.0, 21.0)).y - 0.5) * 4.0;
		float above = smoothstep(ce - drape - 0.4, ce - drape + 0.4, vH) * smoothstep(sea_level + 3.0, sea_level + 6.0, vH);
		cliff_w = max(cliff_w, (1.0 - above) * smoothstep(0.2, 0.34, slope));
	}
	if (cliff_w > 0.0 && vH >= sea_level) {
		mediump vec3 an = abs(n);
		// (v107: hex-tiled at its own size, then four times it far off; its relief below)
		float txw;
		mediump vec3 tc = cliff_tex(pos, an, dist, c_dx, c_dy, c2_dx, c2_dy, txw, cliff_dx, cliff_dz).rgb;
		cliff_nw = cliff_w; cliff_tx = txw;
		// the cliff's own relief on its vertical planes (v106; v129: here, after the ground's, as at the end before)
		if (texture_strength > 0.0) {
			float near_c = (1.0 - smoothstep(96.0, 240.0, dist)) * cliff_nw;
			if (near_c > 0.0)
				n_rel = cliff_relief(n_rel, pos, cliff_tx, cliff_dx, cliff_dz, c_dx, c_dy, c2_dx, c2_dy, near_c * texture_normal_strength * layer_relief(L_CLIFF) * texture_strength);
		}
		mediump vec3 wall = relock(tc, M_CLIFF, mix(rock_dark_color.rgb, rock_color.rgb, 0.7));
		wall = cliff_hue(wall, an.x > an.z ? pos.z : pos.x, vH);   // (v106: natural tints along the wall)
		// dark and wet over the last metre or two above the sea
		wall *= mix(vec3(1.0), vec3(0.5, 0.52, 0.5), 1.0 - smoothstep(sea_level + 0.4, sea_level + 2.0, vH));
		col = mix(col, mix(mix(rock_dark_color.rgb, rock_color.rgb, 0.7), wall, texture_strength), cliff_w);
	}
	// Forests: forest floor under the trees, painted canopy beyond the plant range (as terrain.gdshader).
	if (vH > sea_level + 1.5 && sandbank_mode < 0.5 && forest_paint > 0.0) {
		float alt = vH / snowline;
		float band = smoothstep(5.0, 10.0, vH) * (1.0 - smoothstep(0.80, 0.90, alt));
		float slope_ok = 1.0 - smoothstep(0.33, 0.55, slope);
		// where trees may stand: off rivers, lakes and towns (trial « canopée »: their height and slope as the planting's,
		// tree_weights)
		float tgate = (1.0 - v_hydro.x) * (1.0 - smoothstep(0.06, 0.18, v_hydro.y))   // (wetness x 0.6, v73)
		         * (1.0 - smoothstep(0.2, 0.5, max(max(v_place.x, v_place.y), max(v_place.z, v_place.w))));   // no woods in town
		float fz = band * slope_ok * tgate * (1.0 - sandw);
		vec3 vw = (INV_VIEW_MATRIX * vec4(-VERTEX, 0.0)).xyz;   // toward the camera (world: Godot's axes)
		col = paint_forest(col, xz, length(fwidth(pos.xz)) + 1e-5, vec3(vw.x, vw.y, -vw.z), alt, fz, vec2(vH - sea_level, tgate), n_rel, canopy_ao, canopy_v);
	}

	col = dig_apply(col, xz);

	NORMAL = normalize((VIEW_MATRIX * vec4(n_rel, 0.0)).xyz);
	ALBEDO = col;
	AO = mix(v_ao, 1.0, smoothstep(0.45, 0.75, slope)) * canopy_ao;   // (walls: see terrain_body)
	v_canopy = canopy_v;
	AO_LIGHT_AFFECT = 0.0;
	ROUGHNESS = 1.0;
	METALLIC = 0.0;
	SPECULAR = 0.0;
}

void light() {
	float s = dot(NORMAL, LIGHT);
	float lam = max(s, 0.0);
	if (LIGHT_IS_DIRECTIONAL) lam = canopy_light(lam, s, v_canopy);   // (trial « canopée »: the sun on the trees)
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * lam * ATTENUATION * v_cloud * mix(1.0, v_ao, 0.5);
}
