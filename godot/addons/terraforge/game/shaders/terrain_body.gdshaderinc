#include "res://addons/terraforge/game/shaders/terrain_common.gdshaderinc"

void fragment() {
#if defined(DIG_HOLES) && !defined(TERRAIN_BAKE)
	// (v129: only the tiles holding a hole carry the cut, terrain*_holes.gdshader, TerrainQuadtree.HasHole: a discard
	// anywhere in a shader keeps the Mali from rejecting hidden pixels early and makes the shadow map run the whole
	// shader over the ground)
	if (dig_cut(v_world.xz)) discard;
#endif
#ifndef TERRAIN_BAKE
	float canopy_ao = 1.0;   // (trial « canopée »: the crowns' sky occlusion, and for light() v_canopy)
	vec3 canopy_v = vec3(1.0, 0.0, 0.0);
#endif
	vec3 n = normalize(v_normal_ws);
	float slope = clamp(1.0 - n.y, 0.0, 1.0);
	vec3 pos = v_world;
	// The triangle's own slope, for walls only. Where the mesh draws the foot of a wall as a staircase (a vertex every
	// 2 to 8 m), a triangle runs from two vertices on the beach, whose normals point up, to one up the wall: a steep
	// face shaded as flat ground, its few texels of beach (or of the colour map, in Medium) stretched up into a flat
	// brown tooth (the player's triangles, v72). A face steeper than ~60 degrees counts as a wall whatever its
	// vertices say, and is lit as the face it is where they disagree. (No beach or hillside triangle is that steep:
	// the v71 rule, at 28 degrees near the sea, turned the beaches into a patchwork; above a cliff's top the slope is
	// still held back per pixel, see c_near.)
	// (from the view-space position: derivatives of world coordinates 10 to 30 km out were speckled by rounding)
	vec3 fnrm = (INV_VIEW_MATRIX * vec4(cross(dFdx(VERTEX), dFdy(VERTEX)), 0.0)).xyz;
	fnrm *= sign(fnrm.y) / max(length(fnrm), 1e-9);
	float face_slope = clamp(1.0 - fnrm.y, 0.0, 1.0);
	float face_wall = smoothstep(0.5, 0.72, face_slope);
	n = normalize(mix(n, fnrm, face_wall * smoothstep(0.15, 0.4, face_slope - slope) * 0.8));
	slope = max(slope, face_slope * face_wall);
	float vH = pos.y;
	vec2 xz = pos.xz;
	float px = length(fwidth(pos.xz)) + 1e-5;
	vec2 g_dx = dFdx(pos.xz) * 1.25;
	vec2 g_dy = dFdy(pos.xz) * 1.25;
	vec2 c_dx = dFdx(pos.zy) * 1.25, c_dy = dFdy(pos.zy) * 1.25;   // cliff projections
	vec2 c2_dx = dFdx(pos.xy) * 1.25, c2_dy = dFdy(pos.xy) * 1.25;
	// (v112) the sand's ripples along the shore: its pieces' turn here (gtex_sand), the piece that shows (its relief)
	vec2 sand_cs = sand_turn(n);
	vec4 sand_dom = vec4(0.0);
#ifdef TERRAIN_BAKE
	float dist = bake_dist;
#else
	float dist = length(VERTEX);
#endif
	float aux_sand = 0.0, aux_rock = 0.0;   // ground class (bake pass 2: near detail texture choice)
	float step_height = v_island.x;
	float beach_scale = v_island.y;
	float vegetation_height = v_island.z;
	float sandbank_mode = v_island.w < 0.0 ? 1.0 : 0.0;
	float snowline = max(v_island.w, 0.01) * 10000.0;
	float f_mid = qf(2.5 / h_scale), f_lo = qf(0.35 / h_scale);
#ifdef TERRAIN_LITE
	const int OCT_HI = 2, OCT_CAN = 2;
#else
	const int OCT_HI = 4, OCT_CAN = 3;
#endif
	vec4 n_hi = fbm4(xz * 17.0, px * 17.0, OCT_HI);    // x: rock patches, y: beach/grass patches, z,w: fine tint
	vec4 n_mid = fbm4(xz * f_mid, px * f_mid, 3);      // x: beach line, y: wet line, z: ripples, w: rock tint
	vec4 n_lo = fbm4(xz * f_lo, px * f_lo, 3);         // x: rock line, y/z: meadow patches, w: rock tint
	// One ragged edge for every transition between textures (v73): lobes of several metres and patches of about a
	// metre (faded out far off), so that stones thin out into the sand, rock breaks up into the grass, and no edge
	// follows the triangles of the mesh (what decides a transition is often known at its vertices only).
	// (frequency snapped like the others: the pattern repeats over the floating origin's step)
	float f_sc = qf(0.9);
	float scat = (vnoise4(xz * f_sc + vec2(53.0, 7.0)).x - 0.5) * aa_weight(px * f_sc);
	float rag = (n_mid.x - 0.5) * 1.2 + (n_mid.z - 0.5) * 0.6 + scat * 0.7;
	vec4 n_can = fbm4(xz * 1.5, px * 1.5, OCT_CAN);          // x: tree canopy clumps, y: canopy tint
	vec4 n_macro = fbm4(xz * qf(0.004), px * qf(0.004), 2); // km-scale vegetation variation

	float detail_fade = (1.0 - smoothstep(detail_distance * 0.5, detail_distance, dist)) * detail_strength;
#ifdef TERRAIN_BAKE
	detail_fade = 0.0;
#endif
	vec3 det = vec3(0.5);
	if (detail_fade > 0.0) det = texture(detail_texture, xz * 0.5625).rgb;

	vec3 col;
	float rock_amount = 0.0;
	float main_layer = L_GRASS;
	// the cliff's relief (v106, the player: « profiter du volume de la texture »): how much of the wall's photo shows
	// (its normal map is read on the wall's own planes below), which copy of it (second: mirrored and shifted), and the
	// x-facing plane's share
	float cliff_nw = 0.0, cliff_tx = 0.0;
	vec3 cliff_dx = vec3(0.0), cliff_dz = vec3(0.0), rock_dom = vec3(0.0);   // (the pieces that show: hex_tex, v107)
	if (vH < sea_level) {
		float depth = sea_level - vH;
		float shallow_end = 0.5 * beach_scale * coast_scale;
		// The bed itself through the clear water (the player's idea, v71): rippled sand, or rock where it is steep (a
		// wall going down into the water), its own colour at the waterline, continuing the ground above it, then more
		// and more the water's turquoise, lagoon blue, deep navy (= sea floor) with the depth, its texture showing
		// through the shallows. (A flat blue paint switched on at the waterline: on a wall, the switch followed the
		// zigzag of the triangles at its foot, teeth seen from the water.)
		float bed_rock = smoothstep(0.25, 0.45, slope);
		vec3 bed = mix(wet_sand_color.rgb, mix(rock_dark_color.rgb, rock_color.rgb, 0.45) * 0.85, bed_rock);
		vec3 grain = vec3(1.0);
		if (texture_strength > 0.0 && depth < 8.0) {
			vec3 gs = vec3(1.0), gr = vec3(1.0);
			vec4 bed_dom;
			if (bed_rock < 0.95) gs = gtex_sand(xz, dist, 0.0, g_dx, g_dy, sand_cs, bed_dom).rgb / M_SAND;
			if (bed_rock > 0.05) gr = gtex(L_ROCK, xz, dist, 0.0, g_dx, g_dy).rgb / M_ROCK;
			grain = mix(vec3(1.0), clamp(mix(gs, gr, bed_rock), vec3(0.35), vec3(1.9)), texture_strength);
		}
		col = mix(bed, water_color.rgb, smoothstep(0.0, shallow_end * 0.4 + 0.5, depth));
		col = mix(col, water_mid_color.rgb, smoothstep(shallow_end, ocean_depth * 0.25, depth));
		col = mix(col, water_deep_color.rgb, smoothstep(ocean_depth * 0.25, ocean_depth * 0.7, depth));
		col *= mix(grain, vec3(1.0), smoothstep(0.3, 7.0, depth));
		col *= 0.92 + 0.12 * n_mid.z;
		aux_sand = 1.0;
	} else {
		float hg = 0.5, hr = 0.55, hs = 0.3, h_ground = 0.5;   // reliefs of grass, rock, sand (albedo alpha)
		// Rock walls: sea cliffs (CoastCliffs, v_ctop > 0: the top of the sheer wall around the vertex) and the gorges
		// below waterfalls (v_ctop < 0: the level under which their walls are rock), smooth fields. The walls'
		// triangles are tall (a vertex every 2 m across a wall 10 to 25 m high) and the masks drawn per vertex there
		// (slope, gravel, river bed) were cut into saw teeth by them. Cut per pixel by height instead, the rock band
		// keeps a level, ragged top; just above it the slope paints no rock; no gravel on the walls, and on the
		// coast the cobbles stay under the storm line.
		float c_band = 0.0, c_near = 0.0, c_bar = 1.0, cliff_w_out = 0.0;
		float ctop = abs(v_ctop);
		if (ctop > 1.5) {
			float cn = (vnoise4(xz / 8.0).x - 0.5) + (vnoise4(xz / 2.0 + vec2(37.0, 11.0)).y - 0.5) * 0.5 * aa_weight(px / 2.0);
			// Plants hanging from the top edge in curtains, 0 to 8 m long (the noise runs along the wall only:
			// curtains, not patches): the top is a living edge, not a sliced one.
			float drape = max(vnoise4(xz / 4.0 + vec2(13.0, 29.0)).w - 0.5, 0.0) * 16.0 * (0.4 + vnoise4(xz / 16.0 + vec2(3.0, 7.0)).z);
			if (v_ctop > 0.0) {
				// Sea cliff: rock up to the wall's top (ragged by 3 m at 8 m, 4 m at 32 m), less where plants hang;
				// no rock from the slope just above it (the crease into the green slope over the wall).
				float ce = ctop + cn * 3.0 + (vnoise4(xz / 32.0 + vec2(9.0, 21.0)).y - 0.5) * 4.0;
				float above = smoothstep(ce - drape - 0.4, ce - drape + 0.4, vH);
				// No plants within reach of the spray: where a wall's rock band was low (soft rock), its curtains of plants
				// hung down to the water, painted as grass with beach sand at the bottom (cones at the foot of the coves' walls).
				above *= smoothstep(sea_level + 3.0, sea_level + 6.0, vH);
				c_band = (1.0 - above) * smoothstep(0.2, 0.34, slope);
				c_near = above * (1.0 - smoothstep(ce + 6.0, ce + 10.0, vH));
				float storm = sea_level + 1.8 + (vnoise4(xz / 4.0 + vec2(5.0, 23.0)).z - 0.5) * 1.2;
				c_bar = 1.0 - smoothstep(storm - 0.3, storm + 0.3, vH);
			} else {
				// Gorge: the field is the valley before the gorge was cut, less 1.5 m. All the ground the gorge cut
				// is rock, up to its rim, but where plants hang over it; the ground it did not cut keeps its own rock
				// and grass (holding the slope back all along the rim drew thin green lines where that ground is rock).
				// (no curtains of plants here: on the rounded rim and the sloping walls of a gorge the same noise threw
				// green confetti and round patches; the ground above keeps its own plants)
				float depth = ctop + 1.5 - vH;
				float ce = 0.35 + cn * 0.5;
				c_band = smoothstep(ce - 0.25, ce + 0.25, depth) * smoothstep(0.2, 0.34, slope);
			}
			c_bar *= 1.0 - c_band;
		}
		float slope_r = mix(slope, min(slope, 0.3), c_near);
		// --- Original Unity masks ---
		float rock_patch_noise = n_hi.x;
		// (and at the metre scale: the slope is known at the mesh's vertices only, and a threshold on it alone drew
		// the edge of the rock along the triangles)
		float noisy_slope = slope_r - (rock_patch_noise - 0.5) * 0.3 - rag * 0.12;
		float v_progress = smoothstep(v_scale, vegetation_height, vH);
		float base_thresh = 0.55 * 0.6;
		float thresh_start = mix(base_thresh, base_thresh * 0.7, v_progress);
		float thresh_end = mix(base_thresh + 0.22, base_thresh * 0.7 + 0.22, v_progress);
		float slope_mask = smoothstep(thresh_start, thresh_end, noisy_slope);

		float rock_base_height = vegetation_height * 0.8;
		float fold_influence = clamp(vH - rock_base_height, -vegetation_height * 0.3, vegetation_height * 0.3) * 0.15;
		float random_variation = (n_lo.x - 0.5) * vegetation_height * 0.4;
		float rock_line_height = rock_base_height + fold_influence + random_variation;
		float transition_range = vegetation_height * 0.6 * 0.6;
		float height_blend_rock = smoothstep(rock_line_height - transition_range, rock_line_height + transition_range, vH);
		float noisy_threshold_rock = clamp(height_blend_rock - (rock_patch_noise - 0.5), 0.0, 1.0);
		float height_mask = smoothstep(0.35, 0.65, noisy_threshold_rock);
		float rock_mask = max(max(slope_mask, height_mask), c_band);

		float base_beach_top = sea_level + step_height * beach_scale;
		float beach_top = base_beach_top + (n_mid.x - 0.5) * step_height * 1.5;
		float transition_height = step_height * beach_scale * 0.8;
		float transition_start = beach_top - transition_height * 0.4;
		float transition_end = beach_top + transition_height * 0.6;
		float height_blend = smoothstep(transition_start, transition_end, vH);
		float blend_range = 0.6 * beach_grass_blend + 0.2;
		float thresh_center = 0.5 + (0.5 - height_blend) * 0.8 + (0.5 - smoothstep(0.01, 0.15, slope)) * 0.35;
		float grass_amount = smoothstep(thresh_center - blend_range / 2.0, thresh_center + blend_range / 2.0, n_hi.y + rag * 0.2);
		float beach_zone_mask = 1.0 - smoothstep(transition_end, transition_end + step_height * 0.5, vH);
		float sand_mask = (1.0 - grass_amount) * beach_zone_mask;
		if (sandbank_mode > 0.5) { sand_mask = 1.0; rock_mask = 0.0; }
		// (decided here, before the photos are read: raised after them, the rock of the scree and of the walls' foot was
		// the plain palette colour, without its photo: flat brown triangles at the foot of the sea cliffs, v72)
		// No beach on a wall plunging into the sea (a strip of bright sand ran along the foot of the coves' walls,
		// v69): the mesh's last triangle above the water is less steep than the wall (a vertex every 2 to 8 m), and
		// it took the beach band. Under a sea cliff (the rock band's field) or on any wall, the rock goes down into
		// the water, bare over the last few metres, dark and wet over the last one or two.
		// (anything steeper than about 28 degrees within a few metres of the sea is wave-washed rock; beaches are far
		// gentler. v70 also keyed it on the cliffs' rock band field, which covers beaches here and there: purple-grey
		// bands with stepped edges on the sand.)
		float near_sea = 1.0 - smoothstep(sea_level + 3.0, sea_level + 5.5 + n_mid.y * 2.0, vH);
		float wall_foot = smoothstep(0.12, 0.38, slope + rag * 0.12) * near_sea;
		// Scree and boulders at the foot of the sea cliffs (CoastCliffs: v_bar under the rock band's field) are rock
		// debris all the way up, never the grass and beach sand their 35 degrees would otherwise get: the cones of grass
		// and sand at the foot of the coves' gullies (v70) were the scree aprons there.
		float scree = smoothstep(1.5, 6.0, v_ctop) * smoothstep(0.2, 0.8, v_bar + rag * 0.4);
		sand_mask *= 1.0 - max(max(wall_foot, scree), smoothstep(0.45, 0.7, slope));
		rock_mask = max(rock_mask, max(wall_foot, scree));

		// --- Stylized colors ---
		vec3 grass = mix(grass_color.rgb, grass_dry_color.rgb, smoothstep(0.5, 0.8, n_lo.y) * 0.45 + v_progress * 0.15);
		grass = mix(grass, grass_dark_color.rgb, smoothstep(0.50, 0.78, n_lo.z) * 0.6);
		grass = mix(grass, grass_dry_color.rgb, smoothstep(0.55, 0.8, n_macro.x) * 0.35);
		grass *= 0.9 + 0.2 * n_macro.y;
		// Vegetation canopy: dark clumps (trees/bushes) that read as forest from a distance,
		// thinning out near the beach and on high ground.
		float canopy_zone = canopy_density * (1.0 - smoothstep(0.3, 0.9, v_progress)) * smoothstep(0.0, 0.6 * coast_scale, vH - (sea_level + step_height * beach_scale));
		float canopy = smoothstep(0.42, 0.70, n_can.x) * canopy_zone;
		grass = mix(grass, grass_dark_color.rgb * (0.75 + 0.3 * n_can.y), canopy);
		grass *= 0.88 + 0.24 * n_hi.z;

		vec3 rock = mix(rock_dark_color.rgb, rock_color.rgb, clamp(n_mid.w * 0.9 + n_lo.w * 0.3 - 0.1, 0.0, 1.0));
		rock *= 0.88 + 0.24 * n_hi.w;

		float wet = 1.0 - smoothstep(sea_level + 0.03, sea_level + 0.25 + n_mid.y * 0.15, vH);
		vec3 sand = mix(sand_color.rgb, wet_sand_color.rgb, wet);
		sand *= 0.94 + 0.1 * n_mid.z;

		// --- Photo textures over the procedural masks ---
		// (narrow: the two anti-tiling orientations are both read only inside this band)
	float stoch = smoothstep(0.47, 0.53, n_lo.y * 0.6 + n_mid.z * 0.4);
		if (texture_strength > 0.0) {
			// Small weights are skipped (one texture read saved per layer).
			// Dry patches: tens of metres (n_mid), more frequent in some areas (n_lo, n_macro) and higher up.
			float dry_field = n_mid.y * 0.6 + n_lo.y * 0.25 + n_macro.x * 0.15;
			float dry = clamp(smoothstep(0.56, 0.74, dry_field) * 0.75 + v_progress * 0.15, 0.0, 1.0);
			float dirtw = clamp(rock_mask * (1.0 - rock_mask) * 2.0 + smoothstep(0.7, 0.85, n_hi.x) * 0.4, 0.0, 1.0) * (1.0 - canopy);
			dry = smoothstep(0.08, 1.0, dry);
			dirtw = smoothstep(0.08, 1.0, dirtw);
			vec4 tg = gtex(L_GRASS, xz, dist, stoch, g_dx, g_dy);
			vec3 mg = M_GRASS;
#ifdef TERRAIN_LITE
			// Lite: beyond 120 m the dry / forest / dirt photos are not read; the grass photo is
			// recoloured toward their palette instead (same average colour, one read instead of four).
			float sec = 1.0 - smoothstep(90.0, 120.0, dist);
			dry *= sec; dirtw *= sec;
			float canopy_t = canopy * sec;
#else
			float canopy_t = canopy;
#endif
			if (dry > 0.02) { tg = mix(tg, gtex(L_PLAIN, xz, dist, stoch, g_dx, g_dy), dry); mg = mix(mg, M_PLAIN, dry); }
			if (canopy_t > 0.08) { tg = mix(tg, gtex(L_FOREST, xz, dist, stoch, g_dx, g_dy), canopy_t); mg = mix(mg, M_FOREST, canopy_t); }
			if (dirtw > 0.02) { tg = mix(tg, gtex(L_DIRT, xz, dist, stoch, g_dx, g_dy), dirtw); mg = mix(mg, M_DIRT, dirtw); }
			main_layer = canopy > 0.5 ? L_FOREST : (dry > 0.5 ? L_PLAIN : L_GRASS);
			grass = mix(grass, relock(tg.rgb, mg, grass) * 1.12, texture_strength);
			hg = tg.a;

			if (rock_mask > 0.01) {
				float moss = clamp(smoothstep(0.45, 0.65, n_mid.w) * 0.7 + (1.0 - v_progress) * 0.4, 0.0, 1.0);
				vec4 tr; vec3 mr;
#ifdef TERRAIN_LITE
				moss = moss > 0.5 ? 1.0 : 0.0;
#endif
				if (moss >= 0.92) { tr = gtex_dom(L_ROCK_MOSS, xz, dist, stoch, g_dx, g_dy, rock_dom); mr = M_ROCK_MOSS; }
				else {
					tr = gtex_dom(L_ROCK, xz, dist, stoch, g_dx, g_dy, rock_dom); mr = M_ROCK;
					if (moss > 0.08) { tr = mix(tr, gtex(L_ROCK_MOSS, xz, dist, stoch, g_dx, g_dy), moss); mr = mix(mr, M_ROCK_MOSS, moss); }
				}
				// Cliffs: vertical projection (no stretching), striations follow gravity.
				// (a sea cliff's band is all wall; in a gorge the cut ground also rounds into the rim, where a
				// vertical projection stretched the photo into slanting streaks)
				float cliff_w = max(smoothstep(0.42, 0.7, slope_r), v_ctop > 0.0 ? c_band : 0.0);
				cliff_w_out = cliff_w;
				if (cliff_w > 0.0) {
					vec3 an = abs(n);
					// (v107: hex-tiled at its own size, then four times it far off, cliff_tex; its relief below, cliff_relief)
					float txw;
					vec4 tc = cliff_tex(pos, an, dist, c_dx, c_dy, c2_dx, c2_dy, txw, cliff_dx, cliff_dz);
					cliff_nw = cliff_w; cliff_tx = txw;
					tr = mix(tr, tc, cliff_w);
					mr = mix(mr, M_CLIFF, cliff_w);
				}
				// Walls: plain rock tone under the photo (the procedural tint is top-down noise, constant
				// down a wall: it painted vertical streaks).
				vec3 rbase = mix(rock, mix(rock_dark_color.rgb, rock_color.rgb, 0.7), cliff_w);
				rock = mix(rbase, relock(tr.rgb, mr, rbase), texture_strength);
				hr = tr.a;
				if (rock_mask > 0.5) main_layer = moss > 0.5 ? L_ROCK_MOSS : L_ROCK;
			}
			if (sand_mask > 0.01) {
				vec4 ts4 = gtex_sand(xz, dist, stoch, g_dx, g_dy, sand_cs, sand_dom);
				hs = ts4.a;
				vec3 ts = relock(ts4.rgb, M_SAND, sand_color.rgb);
				ts = mix(ts, ts * (wet_sand_color.rgb / sand_color.rgb), wet);
				sand = mix(sand, ts, texture_strength);
				if (sand_mask > 0.5) main_layer = L_SAND;
			}
		}

		// Height blending: rock shows through the grass where its relief stands out, sand settles in the
		// hollows (the masks keep their extent; only their transitions are redrawn by the reliefs).
		if (texture_strength > 0.0) {
			rock_mask = hblend(rock_mask, hr, hg);
			sand_mask = hblend(sand_mask, hs, mix(hg, hr, rock_mask));
		}
		h_ground = mix(mix(hg, hr, rock_mask), hs, sand_mask);
		// Rock walls (sea cliffs, gorges): layers a little out of level (~3 m, and fine bedding), dark streaks where
		// water runs down from the top, moss in patches: one photo over a wall 100 m high read as corduroy.
		if (ctop > 1.5 && rock_mask > 0.01) {
			float wall_w = max(c_band, cliff_w_out);
			float alongc = abs(n.x) > abs(n.z) ? xz.y : xz.x;   // across the wall's face
			float lay = vnoise4(vec2(vH / 2.75 + alongc / 64.0, 3.0)).x;
			float bed = vnoise4(vec2(vH / 0.85 + 7.0, alongc / 32.0)).y;
			float strk = smoothstep(0.55, 0.8, vnoise4(xz / 4.0 + vec2(41.0, 17.0)).z) * (0.6 + 0.4 * vnoise4(vec2(alongc / 16.0, vH / 8.0)).w);
			// (moss in narrow runs down the face, along the cracks: round patches looked like camouflage)
			float mossy = smoothstep(0.7, 0.86, vnoise4(vec2(alongc / 4.0, vH / 16.0) + vec2(19.0, 5.0)).y);
			// (layers at half the first contrast: with the photo's vertical grain they wove a plaid)
			vec3 rk = rock * (0.85 + 0.22 * lay) * (0.96 + 0.07 * bed) * (1.0 - 0.3 * strk);
			rk = cliff_hue(rk, alongc, vH);   // (v106: natural tints along the wall)
			rk = mix(rk, grass_dark_color.rgb * 0.8, mossy * 0.32);
			rock = mix(rock, rk, wall_w);
		}
		vec3 land = mix(grass, rock, rock_mask);
		float tide = (1.0 - smoothstep(sea_level + 0.4, sea_level + 1.6 + n_mid.y * 0.8, vH)) * wall_foot;
		land = mix(land, land * vec3(0.5, 0.52, 0.5), tide);
		col = mix(land, sand, sand_mask);
		rock_amount = rock_mask * (1.0 - sand_mask);
		aux_sand = sand_mask;

		// Settlements: the ground painted from their plans (PlaceGrounds, per vertex): paved streets, squares and
		// quays, dirt roads and paths, fields and kitchen gardens, bare yards and clearings; edges ragged at the metre.
		vec4 plc = place_paint(xz, n, v_place, g_dx, g_dy);
		if (max(max(plc.x, plc.y), max(plc.z, plc.w)) > 0.004) {
			float pe = rag * 0.08;
			float paved = smoothstep(0.35, 0.6, plc.x + pe);
			float way = smoothstep(0.35, 0.6, plc.y + pe) * (1.0 - paved);
			float fieldw = smoothstep(0.4, 0.65, plc.z + pe) * (1.0 - paved) * (1.0 - way);
			float barew = smoothstep(0.25, 0.75, plc.w + pe * 2.0) * (1.0 - paved) * (1.0 - way);
			// (streets of pale packed earth and sand: river pebbles read as a beach from the street, v78)
			vec3 street = vec3(0.52, 0.44, 0.32) * (0.92 + 0.16 * n_mid.w);
			vec3 dirt = vec3(0.52, 0.42, 0.30) * (0.9 + 0.2 * n_mid.z);
			vec3 crop = mix(vec3(0.50, 0.48, 0.24), vec3(0.44, 0.33, 0.21), smoothstep(0.4, 0.6, n_lo.y));
			if (texture_strength > 0.0) {
				if (paved + way + barew > 0.01) {
					vec4 td = gtex(L_DIRT, xz, dist, 0.0, g_dx, g_dy);
					// (streets: only the photo's light and shade on the pale colour; with its own brown, even in
					// part, they came out orange)
					float lr = clamp(dot(td.rgb, vec3(0.3, 0.59, 0.11)) / dot(M_DIRT, vec3(0.3, 0.59, 0.11)), 0.0, 2.5);
					street = mix(street, street * mix(1.0, lr, 0.85), texture_strength);
					dirt = mix(dirt, relock(td.rgb, M_DIRT, dirt), texture_strength);
					if (paved + way + barew > 0.5) main_layer = L_DIRT;
				}
				if (fieldw > 0.01) {
					vec4 tf = gtex(L_PLAIN, xz, dist, 0.0, g_dx, g_dy);
					crop = mix(crop, relock(tf.rgb, M_PLAIN, crop), texture_strength);
				}
			}
			col = mix(col, crop, fieldw);
			col = mix(col, mix(col, dirt, 0.85), barew);
			col = mix(col, dirt, way);
			col = mix(col, street, paved);
			rock_amount *= 1.0 - max(paved, way);
			aux_sand *= 1.0 - max(paved, way);
		}

		// Rivers and lakes: lush darker banks, a band of earth along the waterline, pebbles under the water (seen through
		// it). The wetness (per vertex, TerrainBuilders.ShaderWetness) is the banks' wetness up to 0.6, then a ladder by the
		// height over the water: earth from ~1.4 m above it, pebbles from ~0.4 m above it down. (v73: pebbles out to a
		// third of the width past the water, straight into the grass, the player's screenshot)
		// Toward sea level the bed and the earth turn into beach sand (they blend into the beach and the sea floor
		// instead of stopping on a line at the waterline), and the lush grass of the banks fades out. (v75: the
		// wetness itself faded out there, and between the river's earth and the beach a strip of dark grass was
		// left, the player's screenshot at 4604, -30517.)
		float wetv = v_hydro.y;
		float river_sand = 0.0;   // the river's bed and earth turned into sand (the colour map's ground class)
		if (wetv > 0.0) {
			float bank = smoothstep(0.0, 0.33, wetv) * smoothstep(0.0, 1.8, vH - sea_level);
			// (wide and ragged at the metre scale: a narrow threshold on a field known at the vertices drew the bed's
			// edge along the triangles)
			float bed = smoothstep(0.88, 0.97, wetv + rag * 0.04 + (n_hi.x - 0.5) * 0.03) * (1.0 - c_band);   // no gravel on walls
			float earth = smoothstep(0.62, 0.76, wetv + rag * 0.05) * (1.0 - bed) * (1.0 - c_band);
			// Near the sea a river's banks are the sand it brings down (the beach runs up the river), not lush grass:
			// between the river's stones and the beach a strip of dark grass was left, the player's screenshot at
			// 4604, -30517 (v75).
			float mouth_sand = smoothstep(0.12, 0.35, wetv + rag * 0.05) * (1.0 - smoothstep(1.2, 3.0, vH - sea_level + rag * 0.6)) * (1.0 - c_band);
			col = mix(col, mix(col, grass_dark_color.rgb, 0.5) * 0.8, bank * (1.0 - mouth_sand) * (1.0 - rock_amount * 0.6) * (1.0 - sand_mask));
			col = mix(col, sand, mouth_sand * (1.0 - rock_amount));
			if (earth > 0.0) {
				// wet earth, a little darker and browner than the gravel; sand where the river meets the sea
				vec3 mud = riverbed_color.rgb * vec3(1.0, 0.86, 0.68) * (0.85 + 0.3 * n_hi.w);
				if (texture_strength > 0.0) {
					vec4 td = gtex(L_DIRT, xz, dist, 0.0, g_dx, g_dy);
					mud = mix(mud, relock(td.rgb, M_DIRT, mud), texture_strength);
					earth = hblend(earth, td.a, h_ground);
					if (earth > 0.5) main_layer = L_DIRT;
				}
				// (the dirt photo is an orange clay: toned down to a wet grey-brown earth)
				mud = mix(vec3(dot(mud, vec3(0.3, 0.55, 0.15))), mud, 0.55) * 0.9;
				mud = mix(sand, mud, smoothstep(0.4, 2.5, vH));
				col = mix(col, mud, earth * (1.0 - sand_mask * 0.7));
				rock_amount *= 1.0 - earth;
			}
			river_sand = max(max(bed, earth) * (1.0 - smoothstep(0.4, 2.5, vH)), mouth_sand * (1.0 - rock_amount));
			vec3 gravel = riverbed_color.rgb * (0.85 + 0.3 * n_hi.w);
			if (texture_strength > 0.0 && bed > 0.0) {
				vec4 tb = gtex(L_RIVERBED, xz, dist, 0.0, g_dx, g_dy);
				gravel = mix(gravel, relock(tb.rgb, M_RIVERBED, riverbed_color.rgb) * 0.85, texture_strength);
				bed = hblend(bed, tb.a, h_ground);   // stones of the bed poke through the bank's edge
				if (bed > 0.5) main_layer = L_RIVERBED;
			}
			// mouths: gravel turns into beach sand, but not where the stream falls down a sea cliff (a little cone of sand
			// at the foot of each gully in the coves, v69-70): there it stays dark wet boulders
			float cliff_mouth = smoothstep(1.5, 6.0, v_ctop);
			gravel = mix(sand, gravel, max(smoothstep(0.4, 2.5, vH), cliff_mouth));
			gravel = mix(gravel, mix(gravel, rock_dark_color.rgb, 0.5) * 0.75, cliff_mouth);
			col = mix(col, gravel, bed);
			rock_amount *= 1.0 - bed;
		}
		aux_sand = max(aux_sand, river_sand);
		// Gravel / sand bars: point bars inside bends, braided beds (dry, pale, fresh sediment).
		if (v_bar > 0.02) {
			// (a ragged edge at two scales: the field is read at the mesh's vertices, and a clean threshold on it followed
			// the triangles, staircases on the beaches)
			// (wide, so that the stones thin out over several metres into the sand, v72: "too sharp a contour")
			float bw = smoothstep(0.05, 0.9, v_bar + rag * 0.55 + (n_hi.y - 0.5) * 0.15);
			vec3 bar_col = mix(riverbed_color.rgb * 1.35, sand_color.rgb * 0.8, smoothstep(0.45, 0.75, n_mid.z));
			if (texture_strength > 0.0) {
				vec4 tb = gtex(L_RIVERBED, xz, dist, 0.0, g_dx, g_dy);
				bar_col = mix(bar_col, relock(tb.rgb, M_RIVERBED, bar_col), texture_strength);
				bw = hblend(bw, tb.a, h_ground);
				if (bw > 0.5) main_layer = L_RIVERBED;
			}
			bw *= c_bar;
			// Under a sea cliff they are boulders and cobbles, dark and wet, not the sand they turn into at a river's
			// mouth (they made a strip of bright sand along the foot of the coves' walls, v69).
			float sea_foot = smoothstep(1.5, 6.0, v_ctop);
			bar_col = mix(sand, bar_col, max(smoothstep(0.4, 2.5, vH), sea_foot));
			bar_col = mix(bar_col, mix(bar_col, rock_dark_color.rgb, 0.45) * 0.7, sea_foot);
			col = mix(col, bar_col, bw);
			rock_amount *= 1.0 - bw;
		}
		// Glaciers: blue ice on the tongues, white firn where it is thick, crevasse streaks.
		float icev = v_hydro.x;
		if (icev > 0.0) {
			float cover = smoothstep(0.12, 0.3, icev + (n_hi.y - 0.5) * 0.12);
			vec3 ice = mix(ice_color.rgb, snow_color.rgb, smoothstep(0.35, 0.75, icev + (n_mid.w - 0.5) * 0.2));
			ice *= 0.94 + 0.08 * n_hi.z;
			float crevasse = smoothstep(0.62, 0.7, n_hi.x) * smoothstep(0.25, 0.5, slope) * (1.0 - smoothstep(0.6, 0.9, icev));
			ice = mix(ice, ice_color.rgb * 0.55, crevasse * 0.6);
			col = mix(col, ice, cover);
			rock_amount *= 1.0 - cover;
		}
	}

	// Forests: under the trees a forest floor; beyond the plant range the canopy itself is painted on the
	// terrain (dark crowns), so distant slopes are wooded exactly where the trees would be.
#ifndef TERRAIN_BAKE
	if (vH > sea_level + 1.5 && sandbank_mode < 0.5 && forest_paint > 0.0) {
		float alt = vH / snowline;
		float band = smoothstep(5.0, 10.0, vH) * (1.0 - smoothstep(0.80, 0.90, alt));
		float slope_ok = 1.0 - smoothstep(0.33, 0.55, slope);
		// where trees may stand: off rivers, lakes and towns (trial « canopée »: their height and slope as the planting's,
		// tree_weights)
		float tgate = (1.0 - v_hydro.x) * (1.0 - smoothstep(0.06, 0.18, v_hydro.y))   // (wetness x 0.6, v73)
		         * (1.0 - smoothstep(0.2, 0.5, max(max(v_place.x, v_place.y), max(v_place.z, v_place.w))));   // no woods in town
		float fz = band * slope_ok * tgate;
		vec3 vw = (INV_VIEW_MATRIX * vec4(-VERTEX, 0.0)).xyz;   // toward the camera (world: Godot's axes)
		col = paint_forest(col, xz, px, vec3(vw.x, vw.y, -vw.z), alt, fz, vec2(vH - sea_level, tgate), n, canopy_ao, canopy_v);
	}

	col = dig_apply(col, xz);
#endif
	if (band_contrast > 0.0 && step_height > 0.0 && vH > sea_level) {
		float f = abs(fract((vH - sea_level) / step_height) - 0.5);
		col *= 1.0 - smoothstep(0.48, 0.5, 0.5 - f) * band_contrast * 0.7;
	}

	// Micro relief from the photo's normal map (dominant layer), or the procedural detail texture.
#ifdef TERRAIN_BAKE
	aux_rock = rock_amount;
	// The viewport output is sRGB-encoded (decoded by the baked shader's source_color).
	ALBEDO = bake_aux ? vec3(0.5 + 0.5 * (aux_sand - aux_rock)) : col;
	if (bake_debug_const >= 0.0) ALBEDO = vec3(bake_debug_const);
#else
	bool textured_relief = texture_strength > 0.0 && vH >= sea_level;
	if (textured_relief) {
		float s0 = layer_scale(main_layer);
		// Normal detail only up close (it is what sparkles first in the distance).
		float near_n = 1.0 - smoothstep(s0 * 6.0, s0 * 15.0, dist);
		if (near_n > 0.0) {
			float planar = smoothstep(0.35, 0.8, n.y);
			// (the rock: the relief of its hex piece that shows, v107)
			// (the rock's piece as its colour kept it; the others' by position: hex_dom)
			vec3 dom_n = main_layer > 5.5 ? rock_dom : hex_dom(xz / s0, hex_turns(main_layer));
			vec2 tnxy = hex_layer(main_layer) ? hex_normal(main_layer, xz / s0, dom_n, g_dx / s0, g_dy / s0)
				: textureGrad(ground_normal, vec3(xz / s0, main_layer), g_dx / s0, g_dy / s0).xy * 2.0 - 1.0;
			// (the sand's: its piece turned along the shore, as its colour, v112)
			if (main_layer == L_SAND && dist < SAND_TURN_END) tnxy = mix(hex_normal_cs(L_SAND, xz / s0, sand_dom, g_dx / s0, g_dy / s0, sand_cs), tnxy, smoothstep(48.0, SAND_TURN_END, dist));
			vec2 d = tnxy * near_n * texture_normal_strength * planar * texture_strength * layer_relief(main_layer);
			n = normalize(n + vec3(d.x, 0.0, d.y));
		}
		// the cliff's own relief on its vertical planes (v106; nothing drew it there: a wall 100 m high lit flat)
		float near_c = (1.0 - smoothstep(96.0, 240.0, dist)) * cliff_nw;
		if (near_c > 0.0)
			n = cliff_relief(n, pos, cliff_tx, cliff_dx, cliff_dz, c_dx, c_dy, c2_dx, c2_dy, near_c * texture_normal_strength * layer_relief(L_CLIFF) * texture_strength);
	} else if (detail_fade > 0.0) {
		// Planar projection: fade out on steep faces where it would stretch.
		float planar = smoothstep(0.55, 0.85, n.y);
		vec2 d = (det.rg * 2.0 - 1.0) * mix(0.30, 0.45, rock_amount) * detail_fade * planar;
		n = normalize(n + vec3(-d.x, 0.0, d.y));
		col *= 1.0 - (0.5 - det.b) * 0.12 * detail_fade * planar;
	}
	NORMAL = normalize((VIEW_MATRIX * vec4(n, 0.0)).xyz);

#if !defined(TERRAIN_LITE)
	v_cloud = cloud_shadow(xz);
#endif
	ALBEDO = col;
	// (on a wall, the horizon occlusion counted the rock the face stands against, which the sky light on a face
	// turned sideways already leaves out: walls turned from the sun came out black, the lair's cove, v78. The sun's
	// share stays as it was, in light().)
	AO = mix(v_ao, 1.0, smoothstep(0.45, 0.75, slope)) * canopy_ao;
	v_canopy = canopy_v;
	AO_LIGHT_AFFECT = 0.0;
	ROUGHNESS = 1.0;
	METALLIC = 0.0;
	SPECULAR = 0.0;
#endif
}

#ifndef TERRAIN_BAKE
// Lambert sun (Godot's LIGHT_COLOR is pre-multiplied by PI). Ambient comes from the sky.
void light() {
	float s = dot(NORMAL, LIGHT);
	float lam = max(s, 0.0);
	if (LIGHT_IS_DIRECTIONAL) lam = canopy_light(lam, s, v_canopy);   // (trial « canopée »: the sun on the trees)
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * lam * ATTENUATION * v_cloud * mix(1.0, v_ao, 0.5);
}
#endif
