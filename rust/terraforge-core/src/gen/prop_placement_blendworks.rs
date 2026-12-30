//! World/PropPlacement.Blendworks.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// PropPlacement.Blendworks.cs:25
pub struct PropPlacement {}

/// PropPlacement.Blendworks.cs:43
#[derive(Clone, Copy)]
#[repr(C)]
pub struct PropPlacement_BwStone {
pub X: f64,
pub Z: f64,
pub H: f32,
pub Size: f32,
pub Burial: f32,
pub Rot: f32,
pub Nx: f32,
pub Nz: f32,
pub Kind: i32,
pub Class: i32,
pub Id: u32,
}
impl Val for PropPlacement_BwStone {
const PLAIN: bool = true;
}
impl PropPlacement_BwStone {
pub unsafe fn make() -> PropPlacement_BwStone {
let mut __o: PropPlacement_BwStone = zero();
__o
}
}

impl PropPlacement {
/// PropPlacement.Blendworks.cs:54
#[inline]
pub unsafe fn BwBand(dry: f32, width: f32) -> f32 {
let mut rising: f32 = m::clampf(((dry + 0.3f32) / m::minf(0.15f32, (width * 0.25f32))), 0f32, 1f32);
let mut falling: f32 = m::clampf(((width - dry) / 0.15f32), 0f32, 1f32);
return (rising * falling);

unreachable!()
}
/// PropPlacement.Blendworks.cs:62
#[inline]
pub unsafe fn Gauss(h: u32, k: u32) -> f32 {
let mut u1: f32 = m::maxf(PropPlacement::R(h, k), (1E-07f32));
let mut u2: f32 = PropPlacement::R(h, (k + 101u32));
return (((-2f32) * m::logf(u1)).sqrt() * m::cosf((6.2831855f32 * u2)));

unreachable!()
}
/// PropPlacement.Blendworks.cs:69
#[inline]
pub unsafe fn Poisson1(h: u32, m_: f32) -> i32 {
let mut l: f32 = m::expf((-m_));
let mut p: f32 = 1f32;
let mut k: i32 = 0i32;
'l1: while k < 40i32 {
p *= PropPlacement::R(h, (200u32 + (k as u32)));
if p <= l {
break 'l1;
}
k += 1;
}
return m::maxi(1i32, k);

unreachable!()
}
/// PropPlacement.Blendworks.cs:78
#[inline]
pub unsafe fn LogSize(score: f32, low: f32, high: f32) -> f32 {
let mut lo: f32 = m::logf(low);
let mut hi: f32 = m::logf(high);
return m::expf(m::clampf(((0.5f32 * (lo + hi)) + (((hi - lo) / 4f32) * score)), lo, hi));

unreachable!()
}
/// PropPlacement.Blendworks.cs:84
pub unsafe fn Blendworks(c: &Ref<PropPlacement_Ctx>) {
let mut big: i32 = (-1i32);
let mut small: i32 = (-1i32);
let mut shell: i32 = (-1i32);
{
let mut s_: i32 = 0i32;
'l1: while s_ < (*(*c).Sp.p()).Count() {
'c1: {
if !(*(*(*(*c).Sp.p()).at(s_)).Prop.p()) {
break 'c1;
}
if (*(*(*(*c).Sp.p()).at(s_)).Habitat.p()) == 40i32 {
big = s_;
} else if (*(*(*(*c).Sp.p()).at(s_)).Habitat.p()) == 41i32 {
small = s_;
} else if (*(*(*(*c).Sp.p()).at(s_)).Habitat.p()) == 42i32 {
shell = s_;
}
}
s_ += 1;
}
}
if (big < 0i32) || (small < 0i32) {
return;
}
let mut t0: i64 = terraforge_rt::par::GetTimestamp();
let mut x0: f64 = (*(*c).X0.p());
let mut z0: f64 = (*(*c).Z0.p());
let mut size: f64 = (*(*c).Size.p());
let mut g: f64 = 4f64;
let mut mg: f64 = 60f64;
let mut gx0: f64 = (x0 - 60f64);
let mut gz0: f64 = (z0 - 60f64);
let mut gn: i32 = (m::f64_i32((((size + 120f64) / 4f64).round_ties_even())) + 1i32);
let mut gh: Arr<f32> = Arr::<f32>::new((gn * gn));
let mut gok: Arr<bool> = Arr::<bool>::new((gn * gn));
let mut gbl: Arr<f32> = Arr::<f32>::new((gn * gn));
let mut gwl: Arr<f32> = Arr::<f32>::new((gn * gn));
let mut gwet: Arr<f32> = Arr::<f32>::new((gn * gn));
let mut gisl: Arr<i32> = Arr::<i32>::new((gn * gn));
{
let mut j: i32 = 0i32;
'l2: while j < gn {
{
{
let mut i: i32 = 0i32;
'l3: while i < gn {
{
let mut k: i32 = ((j * gn) + i);
let mut dd: i32 = zero::<i32>();
let mut inf: TerrainSampler_HydroInfo = zero::<TerrainSampler_HydroInfo>();
let mut hh: f32 = TerrainSampler::Sample_2(&(*(*c).Field.p()), (gx0 + ((i as f64) * 4f64)), (gz0 + ((j as f64) * 4f64)), true, (&raw const dd).cast_mut(), (&raw const inf).cast_mut());
if PlaceGrounds::get_Any() {
hh = PlaceGrounds::Adjust((gx0 + ((i as f64) * 4f64)), (gz0 + ((j as f64) * 4f64)), hh);
}
(*gh.at(k)) = hh;
(*gok.at(k)) = (dd >= 0i32);
(*gbl.at(k)) = inf.BankLevel;
(*gwl.at(k)) = inf.WaterLevel;
(*gwet.at(k)) = inf.Wet;
(*gisl.at(k)) = dd;
}
i += 1;
}
}
}
j += 1;
}
}
#[inline]
unsafe fn Cell(gx0: f64, g: f64, gn: i32, gz0: f64, x: f64, z: f64) -> i32 {
let mut ix: i32 = m::f64_i32(m::clampd(((x - gx0) / 4f64), 0f64, ((gn as f64) - 1.0001f64)));
let mut iz: i32 = m::f64_i32(m::clampd(((z - gz0) / 4f64), 0f64, ((gn as f64) - 1.0001f64)));
return ((iz * gn) + ix);

unreachable!()
}
#[inline]
unsafe fn H(gx0: f64, g: f64, gn: i32, gz0: f64, gh: &Arr<f32>, x: f64, z: f64) -> f32 {
let mut fx: f64 = m::clampd(((x - gx0) / 4f64), 0f64, ((gn as f64) - 1.0001f64));
let mut fz: f64 = m::clampd(((z - gz0) / 4f64), 0f64, ((gn as f64) - 1.0001f64));
let mut ix: i32 = m::f64_i32(fx);
let mut iz: i32 = m::f64_i32(fz);
let mut tx: f32 = ((fx - (ix as f64)) as f32);
let mut tz: f32 = ((fz - (iz as f64)) as f32);
let mut k: i32 = ((iz * gn) + ix);
let mut a: f32 = ((*(*gh).at(k)) + (((*(*gh).at((k + 1i32))) - (*(*gh).at(k))) * tx));
let mut b: f32 = ((*(*gh).at((k + gn))) + (((*(*gh).at(((k + gn) + 1i32))) - (*(*gh).at((k + gn)))) * tx));
return (a + ((b - a) * tz));

unreachable!()
}
#[inline]
unsafe fn Slope(gx0: f64, g: f64, gn: i32, gz0: f64, gh: &Arr<f32>, x: f64, z: f64, dhx: *mut f32, dhz: *mut f32) -> f32 {
(*dhx) = ((H(gx0, g, gn, gz0, gh, (x + 1.5f64), z) - H(gx0, g, gn, gz0, gh, (x - 1.5f64), z)) / 3f32);
(*dhz) = ((H(gx0, g, gn, gz0, gh, x, (z + 1.5f64)) - H(gx0, g, gn, gz0, gh, x, (z - 1.5f64))) / 3f32);
return (((*dhx) * (*dhx)) + ((*dhz) * (*dhz))).sqrt();

unreachable!()
}
let mut stones: List<PropPlacement_BwStone> = ListV::<PropPlacement_BwStone>::cap(256i32);
let mut reach: f64 = 6f64;
let mut nGroups: i32 = 0i32;
let mut nShore: i32 = 0i32;
let mut nTalusGroups: i32 = 0i32;
let mut nTalus: i32 = 0i32;
let mut nShells: i32 = 0i32;
{
let mut i0: i64 = m::f64_i64((((x0 - reach) / 4f64).floor()));
let mut i1: i64 = m::f64_i64(((((x0 + size) + reach) / 4f64).floor()));
let mut j0: i64 = m::f64_i64((((z0 - reach) / 4f64).floor()));
let mut j1: i64 = m::f64_i64(((((z0 + size) + reach) / 4f64).floor()));
let mut pGroup: f32 = 0.48f32;
{
let mut j: i64 = j0;
'l4: while j <= j1 {
{
{
let mut i: i64 = i0;
'l5: while i <= i1 {
'c5: {
let mut hg: u32 = PropPlacement::Hash(i, j, 11658704u32);
if PropPlacement::R(hg, 1u32) > pGroup {
break 'c5;
}
let mut px: f64 = ((((i as f32) + PropPlacement::R(hg, 2u32)) as f64) * 4f64);
let mut pz: f64 = ((((j as f32) + PropPlacement::R(hg, 3u32)) as f64) * 4f64);
let mut k: i32 = Cell(gx0, g, gn, gz0, px, pz);
if !(*gok.at(k)) {
break 'c5;
}
let mut ph: f32 = H(gx0, g, gn, gz0, &gh, px, pz);
let mut width: f32 = zero::<f32>();
let mut wline: f32 = PropPlacement::WaterLine(c, (*gbl.at(k)), (*gwet.at(k)), (*gisl.at(k)), ph, Slope(gx0, g, gn, gz0, &gh, px, pz, (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _)), (&raw const width).cast_mut());
if wline == f32::NEG_INFINITY {
break 'c5;
}
if PropPlacement::R(hg, 4u32) > PropPlacement::BwBand((ph - wline), width) {
break 'c5;
}
nGroups += 1;
let mut groupScore: f32 = PropPlacement::Gauss(hg, 5u32);
let mut history: f32 = (0.2f32 * PropPlacement::Gauss(hg, 7u32));
let mut n: i32 = PropPlacement::Poisson1(hg, 8f32);
{
let mut q: i32 = 0i32;
'l6: while q < n {
'c6: {
let mut hq: u32 = ((hg * 2654435761u32) + (((q + 1i32) as u32) * 40503u32));
let mut qx: f64 = px;
let mut qz: f64 = pz;
if q > 0i32 {
qx += (0.5f32 * PropPlacement::Gauss(hq, 1u32)) as f64;
qz += (0.5f32 * PropPlacement::Gauss(hq, 3u32)) as f64;
}
if (((qx < (x0 - 1.5f64)) || (qx >= ((x0 + size) + 1.5f64))) || (qz < (z0 - 1.5f64))) || (qz >= ((z0 + size) + 1.5f64)) {
break 'c6;
}
let mut dd: i32 = zero::<i32>();
let mut inf: TerrainSampler_HydroInfo = zero::<TerrainSampler_HydroInfo>();
let mut qh: f32 = TerrainSampler::Sample_2(&(*(*c).Field.p()), qx, qz, true, (&raw const dd).cast_mut(), (&raw const inf).cast_mut());
if dd < 0i32 {
break 'c6;
}
if PlaceGrounds::get_Any() {
qh = PlaceGrounds::Adjust(qx, qz, qh);
}
let mut dhx: f32 = zero::<f32>();
let mut dhz: f32 = zero::<f32>();
let mut qslope: f32 = Slope(gx0, g, gn, gz0, &gh, qx, qz, (&raw const dhx).cast_mut(), (&raw const dhz).cast_mut());
if m::absf((qh - H(gx0, g, gn, gz0, &gh, qx, qz))) > 0.12f32 {
qh = PropPlacement::MeshHeight(c, qx, qz);
}
let mut qwidth: f32 = zero::<f32>();
let mut wl: f32 = PropPlacement::WaterLine(c, inf.BankLevel, inf.Wet, dd, qh, qslope, (&raw const qwidth).cast_mut());
if wl == f32::NEG_INFINITY {
break 'c6;
}
let mut dry: f32 = (qh - wl);
if PropPlacement::R(hq, 5u32) >= PropPlacement::BwBand(dry, qwidth) {
break 'c6;
}
if (qslope > 1.1f32) || PropPlacement::Blocked(qx, qz) {
break 'c6;
}
let mut score: f32 = ((0.5f32.sqrt() * groupScore) + (0.5f32.sqrt() * PropPlacement::Gauss(hq, 7u32)));
let mut transport: f32 = m::clampf(((m::expf(((-m::maxf(dry, 0f32)) / 0.8f32)) + history) + (0.08f32 * PropPlacement::Gauss(hq, 9u32))), 0f32, 1f32);
stones.Add(({ let mut __o7 = zero::<PropPlacement_BwStone>(); __o7.X = qx;__o7.Z = qz;__o7.H = qh;__o7.Size = PropPlacement::LogSize(score, 0.12f32, 0.9f32);__o7.Class = m::f32_i32(((transport * 2f32).round_ties_even()));__o7.Burial = (0.15f32 + (0.35f32 * PropPlacement::R(hq, 11u32)));__o7.Rot = (PropPlacement::R(hq, 12u32) * 6.2831855f32);__o7.Nx = (-dhx);__o7.Nz = dhz;__o7.Id = hq;__o7 }));
}
q += 1;
}
}
}
i += 1;
}
}
}
j += 1;
}
}
}
nShore = stones.Count();
{
let mut i0: i64 = m::f64_i64((((x0 - 10f64) / 6f64).floor()));
let mut i1: i64 = m::f64_i64(((((x0 + size) + 10f64) / 6f64).floor()));
let mut j0: i64 = m::f64_i64((((z0 - 10f64) / 6f64).floor()));
let mut j1: i64 = m::f64_i64(((((z0 + size) + 10f64) / 6f64).floor()));
let mut pGroup: f32 = 0.35f32;
{
let mut j: i64 = j0;
'l8: while j <= j1 {
{
{
let mut i: i64 = i0;
'l9: while i <= i1 {
'c9: {
let mut hg: u32 = PropPlacement::Hash(i, j, 500181u32);
if PropPlacement::R(hg, 1u32) > 0.35f32 {
break 'c9;
}
let mut px: f64 = ((((i as f32) + PropPlacement::R(hg, 2u32)) as f64) * 6f64);
let mut pz: f64 = ((((j as f32) + PropPlacement::R(hg, 3u32)) as f64) * 6f64);
let mut k: i32 = Cell(gx0, g, gn, gz0, px, pz);
if !(*gok.at(k)) {
break 'c9;
}
let mut ph: f32 = H(gx0, g, gn, gz0, &gh, px, pz);
let mut hw: f32 = zero::<f32>();
let mut rel: f32 = PropPlacement::Apron(&({ let gh = gh.clone(); Dl::<dyn Fn(f64, f64) -> f32>::new(std::sync::Arc::new(move |__0: f64, __1: f64| H(gx0, g, gn, gz0, &gh, __0, __1))) }), px, pz, ph, (&raw const hw).cast_mut());
if rel > 1.1f32 {
break 'c9;
}
if ((*gwl.at(k)) > (ph - 0.4f32)) || (ph < (-1.2f32)) {
break 'c9;
}
nTalusGroups += 1;
let mut groupScore: f32 = (PropPlacement::Gauss(hg, 5u32) + (1.2f32 * (rel - 0.5f32)));
let mut n: i32 = PropPlacement::Poisson1(hg, 6f32);
let mut sigma: f32 = m::clampf((0.06f32 * hw), 0.8f32, 2f32);
{
let mut q: i32 = 0i32;
'l10: while q < n {
'c10: {
let mut hq: u32 = ((hg * 2654435761u32) + (((q + 1i32) as u32) * 69069u32));
let mut qx: f64 = px;
let mut qz: f64 = pz;
if q > 0i32 {
qx += (sigma * PropPlacement::Gauss(hq, 1u32)) as f64;
qz += (sigma * PropPlacement::Gauss(hq, 3u32)) as f64;
}
if (((qx < (x0 - 2.5f64)) || (qx >= ((x0 + size) + 2.5f64))) || (qz < (z0 - 2.5f64))) || (qz >= ((z0 + size) + 2.5f64)) {
break 'c10;
}
let mut dhx: f32 = zero::<f32>();
let mut dhz: f32 = zero::<f32>();
let mut qslope: f32 = Slope(gx0, g, gn, gz0, &gh, qx, qz, (&raw const dhx).cast_mut(), (&raw const dhz).cast_mut());
if (qslope > 1f32) || PropPlacement::Blocked(qx, qz) {
break 'c10;
}
let mut dd: i32 = zero::<i32>();
let mut inf: TerrainSampler_HydroInfo = zero::<TerrainSampler_HydroInfo>();
let mut qh: f32 = TerrainSampler::Sample_2(&(*(*c).Field.p()), qx, qz, true, (&raw const dd).cast_mut(), (&raw const inf).cast_mut());
if ((dd < 0i32) || (inf.WaterLevel > (qh - 0.4f32))) || (qh < (-1.2f32)) {
break 'c10;
}
if PlaceGrounds::get_Any() {
qh = PlaceGrounds::Adjust(qx, qz, qh);
}
if m::absf((qh - H(gx0, g, gn, gz0, &gh, qx, qz))) > 0.12f32 {
qh = PropPlacement::MeshHeight(c, qx, qz);
}
let mut score: f32 = ((0.5f32.sqrt() * groupScore) + (0.5f32.sqrt() * PropPlacement::Gauss(hq, 7u32)));
stones.Add(({ let mut __o11 = zero::<PropPlacement_BwStone>(); __o11.X = qx;__o11.Z = qz;__o11.H = qh;__o11.Size = PropPlacement::LogSize(score, 0.25f32, 1.6f32);__o11.Class = (if PropPlacement::R(hq, 9u32) < 0.85f32 { 0i32 } else { 1i32 });__o11.Burial = (0.1f32 + (0.25f32 * PropPlacement::R(hq, 11u32)));__o11.Rot = (PropPlacement::R(hq, 12u32) * 6.2831855f32);__o11.Nx = (-dhx);__o11.Nz = dhz;__o11.Id = hq;__o11 }));
}
q += 1;
}
}
}
i += 1;
}
}
}
j += 1;
}
}
}
nTalus = (stones.Count() - nShore);
if (shell >= 0i32) && ((*(*c).Layer.p()) == (*(*(*(*c).Sp.p()).at(shell)).Layer.p())) {
let mut i0: i64 = m::f64_i64((((x0 - reach) / 5f64).floor()));
let mut i1: i64 = m::f64_i64(((((x0 + size) + reach) / 5f64).floor()));
let mut j0: i64 = m::f64_i64((((z0 - reach) / 5f64).floor()));
let mut j1: i64 = m::f64_i64(((((z0 + size) + reach) / 5f64).floor()));
{
let mut j: i64 = j0;
'l12: while j <= j1 {
{
{
let mut i: i64 = i0;
'l13: while i <= i1 {
'c13: {
let mut hg: u32 = PropPlacement::Hash(i, j, 24081u32);
if PropPlacement::R(hg, 1u32) > 0.6f32 {
break 'c13;
}
let mut px: f64 = ((((i as f32) + PropPlacement::R(hg, 2u32)) as f64) * 5f64);
let mut pz: f64 = ((((j as f32) + PropPlacement::R(hg, 3u32)) as f64) * 5f64);
let mut k: i32 = Cell(gx0, g, gn, gz0, px, pz);
if (!(*gok.at(k))) || (!((*gbl.at(k)) == f32::NEG_INFINITY)) {
break 'c13;
}
let mut sandTop: f32 = PropPlacement::SandTop(c, (*gisl.at(k)));
let mut ph: f32 = H(gx0, g, gn, gz0, &gh, px, pz);
if ((ph < (0.45f32 * sandTop)) || (ph > (1.3f32 * sandTop))) || (Slope(gx0, g, gn, gz0, &gh, px, pz, (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _)) > 0.3f32) {
break 'c13;
}
let mut n: i32 = PropPlacement::Poisson1(hg, 5f32);
let mut groupScore: f32 = PropPlacement::Gauss(hg, 5u32);
{
let mut q: i32 = 0i32;
'l14: while q < n {
'c14: {
let mut hq: u32 = ((hg * 2654435761u32) + (((q + 1i32) as u32) * 977u32));
let mut qx: f64 = (px + (1f64 * (PropPlacement::Gauss(hq, 1u32) as f64)));
let mut qz: f64 = (pz + (1f64 * (PropPlacement::Gauss(hq, 3u32) as f64)));
if (((qx < (x0 - 1f64)) || (qx >= ((x0 + size) + 1f64))) || (qz < (z0 - 1f64))) || (qz >= ((z0 + size) + 1f64)) {
break 'c14;
}
let mut dhx: f32 = zero::<f32>();
let mut dhz: f32 = zero::<f32>();
let mut qslope: f32 = Slope(gx0, g, gn, gz0, &gh, qx, qz, (&raw const dhx).cast_mut(), (&raw const dhz).cast_mut());
let mut dd: i32 = zero::<i32>();
let mut qh: f32 = TerrainSampler::Sample_2(&(*(*c).Field.p()), qx, qz, true, (&raw const dd).cast_mut(), (&mut zero::<TerrainSampler_HydroInfo>() as *mut _));
if ((((dd < 0i32) || (qh < (0.4f32 * sandTop))) || (qh > (1.4f32 * sandTop))) || (qslope > 0.3f32)) || PropPlacement::Blocked(qx, qz) {
break 'c14;
}
let mut score: f32 = ((0.5f32.sqrt() * groupScore) + (0.5f32.sqrt() * PropPlacement::Gauss(hq, 7u32)));
stones.Add(({ let mut __o15 = zero::<PropPlacement_BwStone>(); __o15.X = qx;__o15.Z = qz;__o15.H = qh;__o15.Size = PropPlacement::LogSize(score, 0.08f32, 0.26f32);__o15.Kind = 1i32;__o15.Class = (if PropPlacement::R(hq, 9u32) < 0.4f32 { 0i32 } else { 1i32 });__o15.Burial = (0.05f32 + (0.2f32 * PropPlacement::R(hq, 11u32)));__o15.Rot = (PropPlacement::R(hq, 12u32) * 6.2831855f32);__o15.Nx = (-dhx);__o15.Nz = dhz;__o15.Id = hq;__o15 }));
}
q += 1;
}
}
}
i += 1;
}
}
}
j += 1;
}
}
}
nShells = ((stones.Count() - nShore) - nTalus);
let mut beforeRiver: i32 = stones.Count();
{
let __a16 = &(*(*(*c).Field.p()).Islands.p());
let __n16 = __a16.Length();
let mut __i16 = 0i32;
'l16: while __i16 < __n16 {
let __x16 = __a16.ptr().add(__i16 as usize);
__i16 += 1;
let mut isl: Ref<TerrainSampler_CellIsland> = (*__x16).clone();
let mut hy: Ref<IslandHydrology> = isl.Hydro.get();
if (hy.is_null()) {
continue 'l16;
}
{
let mut ri: i32 = 0i32;
'l17: while ri < (*hy.Rivers.p()).Count() {
PropPlacement::BwRiver(c, &hy, &((*(*hy.Rivers.p()).at(ri)).clone()), ri, (((*isl.Gx.p()) * 7919i32) + (*isl.Gz.p())), &stones);
ri += 1;
}
}
}
}
let mut nRiver: i32 = (stones.Count() - beforeRiver);
stones.Sort_by(|a_: &PropPlacement_BwStone, b_: &PropPlacement_BwStone| -> i32 { let mut a: PropPlacement_BwStone = *a_;
let mut b: PropPlacement_BwStone = *b_;
(if a.Size != b.Size { b.Size.cmp_(&(a.Size)) } else { a.Id.cmp_(&(b.Id)) })
 });
let mut occ: Dict<i64, List<(f32, f32, f32)>> = DictV::<i64, List<(f32, f32, f32)>>::new();
let mut before: i32 = (*(*(*c).Res.p()).Count.p());
let mut thinned: i32 = 0i32;
{
let __a18 = &stones;
let mut __i18 = 0i32;
'l18: while __i18 < __a18.Count() {
let __x18 = __a18.at(__i18);
__i18 += 1;
let mut st: PropPlacement_BwStone = (*__x18);
if PropPlacement::Taken(&occ, st.X, st.Z, st.Size) {
thinned += 1;
continue 'l18;
}
PropPlacement::Occupy(&occ, st.X, st.Z, st.Size);
let mut s_: i32 = (if st.Kind == 1i32 { shell } else { (if st.Size < 0.35f32 { small } else { big }) });
if (s_ < 0i32) || ((*(*(*(*c).Sp.p()).at(s_)).Layer.p()) != (*(*c).Layer.p())) {
continue 'l18;
}
let mut v: i32 = (if st.Kind == 1i32 { st.Class } else { (if s_ == big { ((st.Class * 2i32) + (((st.Id >> 7i32) & 1u32) as i32)) } else { (if st.Class == 2i32 { (2i32 + (((st.Id >> 7i32) & 1u32) as i32)) } else { st.Class }) }) });
PropPlacement::Emit(c, s_, m::mini(v, ((*(*(*(*c).Sp.p()).at(s_)).Variants.p()).Length() - 1i32)), st.X, st.Z, st.H, st.Rot, st.Size, st.Nx, st.Nz, false, st.Burial);
}
}
if (terraforge_rt::par::GetEnvironmentVariable(&s!("TD_PROPLOG")) == s!("1")) && (stones.Count() > 0i32) {
terraforge_rt::par::print(({ let mut __s = String::new(); Fmt::fmt_(&({ let mut __s = String::new(); __s.push_str("[bw] patch "); Fmt::fmt_(&(*(*c).Layer.p()), "", &mut __s); __s.push_str(" at "); Fmt::fmt_(&x0, "0", &mut __s); __s.push_str(","); Fmt::fmt_(&z0, "0", &mut __s); __s.push_str(": shores "); Fmt::fmt_(&nGroups, "", &mut __s); __s.push_str(" groups "); Fmt::fmt_(&nShore, "", &mut __s); __s.push_str(" stones, talus "); Fmt::fmt_(&nTalusGroups, "", &mut __s); __s.push_str(" groups "); Fmt::fmt_(&nTalus, "", &mut __s); __s.push_str(" stones, ");  Str::new(&__s) }), "", &mut __s); Fmt::fmt_(&({ let mut __s = String::new(); Fmt::fmt_(&nShells, "", &mut __s); __s.push_str(" shells, "); Fmt::fmt_(&nRiver, "", &mut __s); __s.push_str(" in the water; "); Fmt::fmt_(&thinned, "", &mut __s); __s.push_str(" one in another; "); Fmt::fmt_(&((*(*(*c).Res.p()).Count.p()) - before), "", &mut __s); __s.push_str(" laid in this layer; ");  Str::new(&__s) }), "", &mut __s); Fmt::fmt_(&({ let mut __s = String::new(); Fmt::fmt_(&(TimeSpan::since(t0).TotalMilliseconds()), "0", &mut __s); __s.push_str(" ms");  Str::new(&__s) }), "", &mut __s); Str::new(&__s) }).or_empty(), false);
}
}
/// PropPlacement.Blendworks.cs:309
pub unsafe fn BwRiver(c: &Ref<PropPlacement_Ctx>, hy: &Ref<IslandHydrology>, r: &Ref<RiverLine>, ri: i32, isl: i32, stones: &List<PropPlacement_BwStone>) {
if (*(*r).Still.p()) || (RiverLine::get_Count(&*(*r)) < 2i32) {
return;
}
let mut bx: Arr<f64> = PropPlacement::Box(r);
let mut m_: f64 = 6f64;
if ((((*bx.at(2i32)) < ((*(*c).X0.p()) - 6f64)) || ((*bx.at(0i32)) > (((*(*c).X0.p()) + (*(*c).Size.p())) + 6f64))) || ((*bx.at(3i32)) < ((*(*c).Z0.p()) - 6f64))) || ((*bx.at(1i32)) > (((*(*c).Z0.p()) + (*(*c).Size.p())) + 6f64)) {
return;
}
{
let mut k: i32 = 0i32;
'l1: while (k + 1i32) < RiverLine::get_Count(&*(*r)) {
'c1: {
let mut ax: f64 = (*(*(*r).X.p()).at(k));
let mut az: f64 = (*(*(*r).Z.p()).at(k));
let mut tx: f64 = ((*(*(*r).X.p()).at((k + 1i32))) - ax);
let mut tz: f64 = ((*(*(*r).Z.p()).at((k + 1i32))) - az);
let mut len: f64 = ((tx * tx) + (tz * tz)).sqrt();
if len < 0.001f64 {
break 'c1;
}
let mut fw0: f32 = zero::<f32>();
RiverForm::At(r, k, 0f32, (&raw const fw0).cast_mut(), (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _));
let mut fw1: f32 = zero::<f32>();
RiverForm::At(r, (k + 1i32), 0f32, (&raw const fw1).cast_mut(), (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _));
let mut half: f32 = m::maxf((0.5f32 * m::maxf(((*(*(*r).Width.p()).at(k)) * fw0), ((*(*(*r).Width.p()).at((k + 1i32))) * fw1))), 1.6f32);
let mut near: f64 = (((half as f64) * 1.5f64) + 3f64);
if (((m::maxd(ax, (ax + tx)) < ((*(*c).X0.p()) - near)) || (m::mind(ax, (ax + tx)) > (((*(*c).X0.p()) + (*(*c).Size.p())) + near))) || (m::maxd(az, (az + tz)) < ((*(*c).Z0.p()) - near))) || (m::mind(az, (az + tz)) > (((*(*c).Z0.p()) + (*(*c).Size.p())) + near)) {
break 'c1;
}
if (!((*(*r).FallId.p()).is_null())) && ((((*(*(*r).FallId.p()).at(k)) as i32) >= 0i32) || (((*(*(*r).FallId.p()).at((k + 1i32))) as i32) >= 0i32)) {
break 'c1;
}
tx /= len;
tz /= len;
let mut lx: f64 = (-tz);
let mut lz: f64 = tx;
let mut S: f32 = m::maxf(0f32, (0.5f32 * ((*(*(*r).Slope.p()).at(k)) + (*(*(*r).Slope.p()).at((k + 1i32))))));
let mut kap: f32 = (0.5f32 * ((*(*(*r).Curv.p()).at(k)) + (*(*(*r).Curv.p()).at((k + 1i32)))));
let mut braid: f32 = (0.5f32 * ((*(*(*r).Braid.p()).at(k)) + (*(*(*r).Braid.p()).at((k + 1i32)))));
let mut bend: f32 = (m::clampf(((10f32 - (1f32 / m::maxf(((m::absf(kap) * 2f32) * half), 0.0001f32))) / 8f32), 0f32, 1f32) * (1f32 - braid));
let mut ox: f64 = (if kap > 0f32 { (-lx) } else { lx });
let mut oz: f64 = (if kap > 0f32 { (-lz) } else { lz });
let mut depthC: f32 = (0.5f32 + (half * 0.09f32));
let mut hs: u32 = PropPlacement::Hash((((isl * 131i32) + ri) as i64), (k as i64), 368823u32);
if bend > 0.5f32 {
let mut ns: i32 = PropPlacement::Poisson0(hs, (0.12f32 * (len as f32)));
{
let mut e: i32 = 0i32;
'l2: while e < ns {
{
let mut he: u32 = ((hs * 2654435761u32) + (((e + 1i32) as u32) * 7919u32));
let mut u: f64 = ((PropPlacement::R(he, 1u32) as f64) * len);
let mut slumpLen: f32 = (0.6f32 + (0.9f32 * PropPlacement::R(he, 2u32)));
let mut nb: i32 = (3i32 + m::f32_i32((PropPlacement::R(he, 3u32) * 4f32)));
let mut groupScore: f32 = PropPlacement::Gauss(he, 4u32);
{
let mut q: i32 = 0i32;
'l3: while q < nb {
'c3: {
let mut hq: u32 = ((he * 40503u32) + (((q + 1i32) as u32) * 69069u32));
let mut along: f64 = (u + (((PropPlacement::R(hq, 1u32) as f64) - 0.5f64) * (slumpLen as f64)));
let mut across: f64 = (((half as f64) - 0.15f64) + ((0.3f64 * (PropPlacement::Gauss(hq, 2u32) as f64)) * 0.5f64));
let mut qx: f64 = ((ax + (tx * along)) + (ox * across));
let mut qz: f64 = ((az + (tz * along)) + (oz * across));
if !PropPlacement::InPatch(c, qx, qz, 1f64) {
break 'c3;
}
let mut lvl: f32 = PropPlacement::LevelOn(r, k, along, len);
let mut size: f32 = PropPlacement::LogSize(((0.5f32.sqrt() * groupScore) + (0.5f32.sqrt() * PropPlacement::Gauss(hq, 4u32))), 0.15f32, 0.6f32);
PropPlacement::AddInWater(c, stones, qx, qz, lvl, size, (0.2f32 + (0.2f32 * PropPlacement::R(hq, 6u32))), (if PropPlacement::R(hq, 7u32) < 0.8f32 { 0i32 } else { 1i32 }), hq);
}
q += 1;
}
}
}
e += 1;
}
}
}
if (S >= 0.03f32) && (braid < 0.3f32) {
let mut rate: f32 = m::minf((0.04f32 + (0.8f32 * (S - 0.03f32))), 0.12f32);
let mut ng: i32 = PropPlacement::Poisson0((hs ^ 2654435769u32), (rate * (len as f32)));
let mut dMax: f32 = m::clampf(((12f32 * depthC) * S), 0.35f32, 1.8f32);
{
let mut e: i32 = 0i32;
'l4: while e < ng {
{
let mut he: u32 = (((hs ^ 2654435769u32) * 2654435761u32) + (((e + 1i32) as u32) * 977u32));
let mut u: f64 = ((PropPlacement::R(he, 1u32) as f64) * len);
let mut c0: f64 = ((((PropPlacement::R(he, 2u32) as f64) - 0.5f64) * 1.2f64) * (half as f64));
let mut nb: i32 = PropPlacement::Poisson1(he, 4f32);
let mut groupScore: f32 = PropPlacement::Gauss(he, 3u32);
{
let mut q: i32 = 0i32;
'l5: while q < nb {
'c5: {
let mut hq: u32 = ((he * 40503u32) + (((q + 1i32) as u32) * 2654435761u32));
let mut along: f64 = (u + (if q == 0i32 { 0f64 } else { ((0.5f64 * (half as f64)) * (PropPlacement::Gauss(hq, 1u32) as f64)) }));
let mut across: f64 = m::clampd((c0 + (if q == 0i32 { 0f64 } else { ((0.35f64 * (half as f64)) * (PropPlacement::Gauss(hq, 3u32) as f64)) })), ((-0.95f64) * (half as f64)), (0.95f64 * (half as f64)));
let mut qx: f64 = ((ax + (tx * along)) + (lx * across));
let mut qz: f64 = ((az + (tz * along)) + (lz * across));
if !PropPlacement::InPatch(c, qx, qz, 1.5f64) {
break 'c5;
}
if PropPlacement::NearPool(hy, qx, qz) {
break 'c5;
}
let mut lvl: f32 = PropPlacement::LevelOn(r, k, along, len);
let mut size: f32 = PropPlacement::LogSize(((0.5f32.sqrt() * groupScore) + (0.5f32.sqrt() * PropPlacement::Gauss(hq, 5u32))), (0.4f32 * dMax), (1.6f32 * dMax));
let mut burial: f32 = (0.15f32 + (0.2f32 * PropPlacement::R(hq, 6u32)));
if q == 0i32 {
let mut db: i32 = zero::<i32>();
let mut hb: f32 = TerrainSampler::Sample_2(&(*(*c).Field.p()), qx, qz, true, (&raw const db).cast_mut(), (&mut zero::<TerrainSampler_HydroInfo>() as *mut _));
if db >= 0i32 {
size = m::clampf(m::maxf(size, ((((lvl - hb) + 0.12f32) + (0.25f32 * PropPlacement::R(hq, 8u32))) / (0.5f32 * (1f32 - burial)))), 0.4f32, 2.4f32);
}
}
PropPlacement::AddInWater(c, stones, qx, qz, lvl, size, burial, (if (S > 0.1f32) && (PropPlacement::R(hq, 7u32) < 0.35f32) { 1i32 } else { 2i32 }), hq);
}
q += 1;
}
}
}
e += 1;
}
}
}
if (*IslandHydrology_TrialRivers.p()) && (braid < 0.3f32) {
let mut hr: u32 = (hs ^ 1013904242u32);
let mut nc: i32 = PropPlacement::Poisson0(hr, ((0.06f32 * half) * (len as f32)));
{
let mut e: i32 = 0i32;
'l6: while e < nc {
'c6: {
let mut he: u32 = ((hr * 2654435761u32) + (((e + 1i32) as u32) * 40503u32));
let mut u: f64 = ((PropPlacement::R(he, 1u32) as f64) * len);
let mut tu: f32 = ((u / len) as f32);
let mut wk: f32 = zero::<f32>();
let mut dk: f32 = zero::<f32>();
let mut off: f32 = zero::<f32>();
RiverForm::At(r, k, tu, (&raw const wk).cast_mut(), (&raw const dk).cast_mut(), (&raw const off).cast_mut(), (&mut zero::<f32>() as *mut _));
let mut rif: f32 = m::clampf(((1f32 - dk) * 2.2f32), 0f32, 1f32);
if PropPlacement::R(he, 2u32) >= rif {
break 'c6;
}
let mut hHere: f32 = m::maxf(((0.5f32 * ((*(*(*r).Width.p()).at(k)) + (((*(*(*r).Width.p()).at((k + 1i32))) - (*(*(*r).Width.p()).at(k))) * tu))) * wk), 1.6f32);
let mut c0: f64 = (((((PropPlacement::R(he, 3u32) as f64) * 2f64) - 1f64) * 0.85f64) * (hHere as f64));
let mut lvl: f32 = (((*(*(*r).W.p()).at(k)) + (((*(*(*r).W.p()).at((k + 1i32))) - (*(*(*r).W.p()).at(k))) * tu)) + off);
let mut sMax: f32 = m::minf((0.6f32 + (0.12f32 * hHere)), 1.6f32);
let mut nb: i32 = (1i32 + PropPlacement::Poisson0((he ^ 2246822507u32), 2.5f32));
{
let mut q: i32 = 0i32;
'l7: while q < nb {
'c7: {
let mut hq: u32 = ((he * 69069u32) + (((q + 1i32) as u32) * 2654435761u32));
let mut along: f64 = (u - (if q == 0i32 { 0f64 } else { (0.25f64 + (0.9f64 * (PropPlacement::R(hq, 1u32) as f64))) }));
let mut across: f64 = (c0 + (if q == 0i32 { 0f64 } else { (0.45f64 * (PropPlacement::Gauss(hq, 2u32) as f64)) }));
if m::absd(across) > (0.95f64 * (hHere as f64)) {
break 'c7;
}
let mut qx: f64 = ((ax + (tx * along)) + (lx * across));
let mut qz: f64 = ((az + (tz * along)) + (lz * across));
if !PropPlacement::InPatch(c, qx, qz, 1f64) {
break 'c7;
}
if PropPlacement::NearPool(hy, qx, qz) {
break 'c7;
}
let mut burial: f32 = (0.2f32 + (0.2f32 * PropPlacement::R(hq, 6u32)));
let mut size: f32 = (if q == 0i32 { PropPlacement::LogSize(PropPlacement::Gauss(hq, 4u32), 0.35f32, sMax) } else { PropPlacement::LogSize(PropPlacement::Gauss(hq, 4u32), 0.15f32, (0.5f32 * sMax)) });
if q == 0i32 {
let mut db: i32 = zero::<i32>();
let mut hb: f32 = TerrainSampler::Sample_2(&(*(*c).Field.p()), qx, qz, true, (&raw const db).cast_mut(), (&mut zero::<TerrainSampler_HydroInfo>() as *mut _));
if db >= 0i32 {
size = m::clampf(m::maxf(size, ((((lvl - hb) + 0.12f32) + (0.25f32 * PropPlacement::R(hq, 8u32))) / (0.5f32 * (1f32 - burial)))), 0.3f32, sMax);
}
}
PropPlacement::AddInWater(c, stones, qx, qz, lvl, size, burial, 2i32, hq);
}
q += 1;
}
}
}
e += 1;
}
}
}
}
k += 1;
}
}
}
/// PropPlacement.Blendworks.cs:443
#[inline]
pub unsafe fn LevelOn(r: &Ref<RiverLine>, k: i32, along: f64, len: f64) -> f32 {
let mut t: f32 = (m::clampd((along / len), 0f64, 1f64) as f32);
let mut off: f32 = zero::<f32>();
RiverForm::At(r, k, t, (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _), (&raw const off).cast_mut(), (&mut zero::<f32>() as *mut _));
return (((*(*(*r).W.p()).at(k)) + (((*(*(*r).W.p()).at((k + 1i32))) - (*(*(*r).W.p()).at(k))) * t)) + off);

unreachable!()
}
/// PropPlacement.Blendworks.cs:455
#[inline]
pub unsafe fn MeshHeight(c: &Ref<PropPlacement_Ctx>, x: f64, z: f64) -> f32 {
let mut m_: f64 = 2f64;
let mut fx: f64 = ((x / 2f64).floor() * 2f64);
let mut fz: f64 = ((z / 2f64).floor() * 2f64);
let mut tx: f32 = (((x - fx) / 2f64) as f32);
let mut tz: f32 = (((z - fz) / 2f64) as f32);
#[inline]
unsafe fn At(c: &Ref<PropPlacement_Ctx>, sx: f64, sz: f64) -> f32 {
let mut hh: f32 = TerrainSampler::Sample(&(*(*c).Field.p()), sx, sz, true, (&mut zero::<i32>() as *mut _));
return (if PlaceGrounds::get_Any() { PlaceGrounds::Adjust(sx, sz, hh) } else { hh });

unreachable!()
}
let mut h00: f32 = At(c, fx, fz);
let mut h10: f32 = At(c, (fx + 2f64), fz);
let mut h01: f32 = At(c, fx, (fz + 2f64));
let mut h11: f32 = At(c, (fx + 2f64), (fz + 2f64));
let mut a: f32 = (h00 + ((h10 - h00) * tx));
let mut b: f32 = (h01 + ((h11 - h01) * tx));
return (a + ((b - a) * tz));

unreachable!()
}
/// PropPlacement.Blendworks.cs:470
#[inline]
pub unsafe fn InPatch(c: &Ref<PropPlacement_Ctx>, x: f64, z: f64, margin: f64) -> bool {
((((x >= ((*(*c).X0.p()) - margin)) && (x < (((*(*c).X0.p()) + (*(*c).Size.p())) + margin))) && (z >= ((*(*c).Z0.p()) - margin))) && (z < (((*(*c).Z0.p()) + (*(*c).Size.p())) + margin)))
}
/// PropPlacement.Blendworks.cs:474
#[inline]
pub unsafe fn NearPool(hy: &Ref<IslandHydrology>, x: f64, z: f64) -> bool {
{
let __a1 = &(*(*hy).Falls.p());
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut f: Waterfall = (*__x1);
let mut r: f64 = (((f.PoolR) as f64) + 3f64);
let mut dx: f64 = (x - f.PoolX);
let mut dz: f64 = (z - f.PoolZ);
if ((dx * dx) + (dz * dz)) < (r * r) {
return true;
}
let mut lx: f64 = (x - f.LipX);
let mut lz: f64 = (z - f.LipZ);
if ((lx * lx) + (lz * lz)) < (((((f.Width) as f64) * 0.5f64) + 3f64) * ((((f.Width) as f64) * 0.5f64) + 3f64)) {
return true;
}
}
}
return false;

unreachable!()
}
/// PropPlacement.Blendworks.cs:489
#[inline]
pub unsafe fn AddInWater(c: &Ref<PropPlacement_Ctx>, stones: &List<PropPlacement_BwStone>, x: f64, z: f64, lvl: f32, size: f32, burial: f32, cls: i32, id: u32) {
if PropPlacement::Blocked(x, z) {
return;
}
let mut dd: i32 = zero::<i32>();
TerrainSampler::Sample_2(&(*(*c).Field.p()), x, z, true, (&raw const dd).cast_mut(), (&mut zero::<TerrainSampler_HydroInfo>() as *mut _));
if dd < 0i32 {
return;
}
let mut h: f32 = PropPlacement::MeshHeight(c, x, z);
if (h + ((0.5f32 * size) * (1f32 - burial))) < (lvl + (if (*IslandHydrology_TrialRivers.p()) { (-0.3f32) } else { 0.06f32 })) {
return;
}
(*stones).Add(({ let mut __o1 = zero::<PropPlacement_BwStone>(); __o1.X = x;__o1.Z = z;__o1.H = h;__o1.Size = size;__o1.Burial = burial;__o1.Rot = (PropPlacement::R(id, 9u32) * 6.2831855f32);__o1.Class = cls;__o1.Id = id;__o1 }));
}
/// PropPlacement.Blendworks.cs:500
#[inline]
pub unsafe fn Poisson0(h: u32, m_: f32) -> i32 {
if m_ <= 0f32 {
return 0i32;
}
let mut l: f32 = m::expf((-m::minf(m_, 30f32)));
let mut p: f32 = 1f32;
let mut k: i32 = 0i32;
'l1: while k < 60i32 {
p *= PropPlacement::R(h, (300u32 + (k as u32)));
if p <= l {
break 'l1;
}
k += 1;
}
return k;

unreachable!()
}
/// PropPlacement.Blendworks.cs:512
#[inline]
pub unsafe fn WaterLine(c: &Ref<PropPlacement_Ctx>, bankLevel: f32, wet: f32, island: i32, h: f32, slope: f32, width: *mut f32) -> f32 {
(*width) = 1.2f32;
if !(bankLevel == f32::NEG_INFINITY) {
return (if (wet >= 0.5f32) || (h < bankLevel) { bankLevel } else { f32::NEG_INFINITY });
}
(*width) = 1.5f32;
if (h > 2f32) || (h < (-0.8f32)) {
return f32::NEG_INFINITY;
}
let mut sand: bool = ((slope < 0.3f32) && (h < (1.4f32 * PropPlacement::SandTop(c, island))));
return (if sand { f32::NEG_INFINITY } else { 0f32 });

unreachable!()
}
/// PropPlacement.Blendworks.cs:522
#[inline]
pub unsafe fn SandTop(c: &Ref<PropPlacement_Ctx>, island: i32) -> f32 {
if (island < 0i32) || (island >= (*(*(*c).Field.p()).Islands.p()).Length()) {
return 0.6f32;
}
let mut surf: IslandSurface = (*(*(*(*(*c).Field.p()).Islands.p()).at(island)).Surface.p());
return (surf.stepHeight * surf.beachScale);

unreachable!()
}
/// PropPlacement.Blendworks.cs:532
pub unsafe fn Apron(H: &Dl<dyn Fn(f64, f64) -> f32>, x: f64, z: f64, h: f32, hw: *mut f32) -> f32 {
(*hw) = 0f32;
let mut lgx: f64 = (((((*H).f())((x + 6f64), z) - ((*H).f())((x - 6f64), z)) as f64) / 12f64);
let mut lgz: f64 = (((((*H).f())(x, (z + 6f64)) - ((*H).f())(x, (z - 6f64))) as f64) / 12f64);
let mut lgl: f64 = ((lgx * lgx) + (lgz * lgz)).sqrt();
if lgl < 0.05f64 {
return 99f32;
}
let mut ux: f64 = (lgx / lgl);
let mut uz: f64 = (lgz / lgl);
let mut slope: f32 = (((m::pow((((((*H).f())((x + 1.5f64), z) - ((*H).f())((x - 1.5f64), z)) as f64) / 3f64), 2f64) + m::pow((((((*H).f())(x, (z + 1.5f64)) - ((*H).f())(x, (z - 1.5f64))) as f64) / 3f64), 2f64)).sqrt()) as f32);
if slope > 1f32 {
return 99f32;
}
let mut pd: f32 = 0f32;
let mut ph: f32 = h;
{
let mut q: i32 = 0i32;
'l1: while q < (*PropPlacement_WallSteps.p()).Length() {
{
let mut d: f32 = (*(*PropPlacement_WallSteps.p()).at(q));
let mut hd: f32 = ((*H).f())((x + (ux * (d as f64))), (z + (uz * (d as f64))));
if ((hd - ph) / (d - pd)) > 1f32 {
let mut top: f32 = hd;
let mut dt: f32 = d;
{
let mut q2: i32 = (q + 1i32);
'l2: while q2 < (*PropPlacement_WallSteps.p()).Length() {
{
let mut d2: f32 = (*(*PropPlacement_WallSteps.p()).at(q2));
let mut h2: f32 = ((*H).f())((x + (ux * (d2 as f64))), (z + (uz * (d2 as f64))));
if ((h2 - top) / (d2 - dt)) < 0.7f32 {
break 'l2;
}
top = h2;
dt = d2;
}
q2 += 1;
}
}
(*hw) = (top - ph);
if (*hw) < 5f32 {
return 99f32;
}
return (pd / m::clampf((0.4f32 * (*hw)), 4f32, 25f32));
}
pd = d;
ph = hd;
}
q += 1;
}
}
return 99f32;

unreachable!()
}
}
