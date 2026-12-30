//! World/PropPlacement.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// PropPlacement.cs:31
pub static PropPlacement_Boxes: Lazy<WeakTable<Ref<RiverLine>, Arr<f64>>> = Lazy::new(|| unsafe { WeakTableV::<Ref<RiverLine>, Arr<f64>>::new() });
/// PropPlacement.cs:33
pub struct PropPlacement_Ctx {
pub Res: F<Ref<VegetationPlacement_Result>>,
pub Sp: F<Seq<Ref<VegSpecies>>>,
pub Layer: F<i32>,
pub X0: F<f64>,
pub Z0: F<f64>,
pub Size: F<f64>,
pub Field: F<Ref<TerrainSampler_Field>>,
pub Rock: F<Arr<i32>>,
pub Moss: F<Arr<i32>>,
pub Log: F<Arr<i32>>,
pub Cobble: F<Arr<i32>>,
pub Drift: F<Arr<i32>>,
pub Rivers: F<i32>,
pub Events: F<i32>,
pub Tried: F<i32>,
pub Placed: F<i32>,
pub NoGround: F<i32>,
pub Blocked: F<i32>,
pub Mouths: F<List<(f64, f64)>>,
}
impl Body for PropPlacement_Ctx {
fn mark(&self, r: &mut Region) { self.Res.mark(r); self.Sp.mark(r); self.Field.mark(r); self.Rock.mark(r); self.Moss.mark(r); self.Log.mark(r); self.Cobble.mark(r); self.Drift.mark(r); self.Mouths.mark(r); }
}
impl PropPlacement_Ctx {
pub unsafe fn make() -> Ref<PropPlacement_Ctx> {
let __o: Ref<PropPlacement_Ctx> = Ref::new(zero());
*__o.Rock.p() = Arr::<i32>::new(0);
*__o.Moss.p() = Arr::<i32>::new(0);
*__o.Log.p() = Arr::<i32>::new(0);
*__o.Cobble.p() = Arr::<i32>::new(0);
*__o.Drift.p() = Arr::<i32>::new(0);
*__o.Mouths.p() = ListV::<(f64, f64)>::new();
__o
}
}

impl PropPlacement {
/// PropPlacement.cs:45
pub unsafe fn Place(species: &Seq<Ref<VegSpecies>>, layer: i32, x0: f64, z0: f64, size: f64, spacing: f64) -> Ref<VegetationPlacement_Result> {
let mut res: Ref<VegetationPlacement_Result> = { let mut __o1 = VegetationPlacement_Result::make(); (*__o1.Instances.p()) = Arr::<Arr<List<f32>>>::new((*species).Count());__o1 };
{
let mut s_: i32 = 0i32;
'l2: while s_ < (*species).Count() {
{
put_in(&raw mut (*(*res.Instances.p()).at(s_)), (*res.Instances.p()).is_shared(), Arr::<List<f32>>::new((*(*(*species).at(s_)).Variants.p()).Length()));
{
let mut v: i32 = 0i32;
'l3: while v < (*(*res.Instances.p()).at(s_)).Length() {
put_in(&raw mut (*(*(*res.Instances.p()).at(s_)).at(v)), (*(*res.Instances.p()).at(s_)).is_shared(), ListV::<f32>::new());
v += 1;
}
}
}
s_ += 1;
}
}
let mut field: Ref<TerrainSampler_Field> = TerrainSampler::GetField((x0 - 64f64), (z0 - 64f64), ((x0 + size) + 64f64), ((z0 + size) + 64f64));
if TerrainSampler_Field::get_IsEmpty(&*field) {
return res;
}
let mut c: Ref<PropPlacement_Ctx> = { let mut __o4 = PropPlacement_Ctx::make(); (*__o4.Res.p()) = res.clone();(*__o4.Sp.p()) = (*species).clone();(*__o4.Layer.p()) = layer;(*__o4.X0.p()) = x0;(*__o4.Z0.p()) = z0;(*__o4.Size.p()) = size;(*__o4.Field.p()) = field.clone();__o4 };
{
let __a5 = &(*field.Islands.p());
let __n5 = __a5.Length();
let mut __i5 = 0i32;
'l5: while __i5 < __n5 {
let __x5 = __a5.ptr().add(__i5 as usize);
__i5 += 1;
let mut isl: Ref<TerrainSampler_CellIsland> = (*__x5).clone();
if ((isl.Hydro.get()).is_null()) {
continue 'l5;
}
{
let __a6 = &((*(isl.Hydro.get()).Rivers.p()).clone());
let mut __i6 = 0i32;
'l6: while __i6 < __a6.Count() {
let __x6 = __a6.at(__i6);
__i6 += 1;
let mut r: Ref<RiverLine> = (*__x6).clone();
if (*r.Still.p()) || (RiverLine::get_Count(&*r) < 2i32) {
continue 'l6;
}
let mut e: i32 = (RiverLine::get_Count(&*r) - 1i32);
if (*(*r.W.p()).at(e)) > 1.5f32 {
continue 'l6;
}
if ((((*(*r.X.p()).at(e)) > (x0 - 600f64)) && ((*(*r.X.p()).at(e)) < ((x0 + size) + 600f64))) && ((*(*r.Z.p()).at(e)) > (z0 - 600f64))) && ((*(*r.Z.p()).at(e)) < ((z0 + size) + 600f64)) {
(*c.Mouths.p()).Add(((*(*r.X.p()).at(e)), (*(*r.Z.p()).at(e))));
}
}
}
}
}
let mut rock: List<i32> = ListV::<i32>::new();
let mut moss: List<i32> = ListV::<i32>::new();
let mut log: List<i32> = ListV::<i32>::new();
let mut cob: List<i32> = ListV::<i32>::new();
let mut dr: List<i32> = ListV::<i32>::new();
{
let mut s_: i32 = 0i32;
'l7: while s_ < (*species).Count() {
'c7: {
if !(*(*(*species).at(s_)).Prop.p()) {
break 'c7;
}
's8: {
let __w8 = (*(*(*species).at(s_)).Habitat.p());
if __w8 == 30i32 {
rock.Add(s_);
break 's8;
} else if __w8 == 31i32 {
moss.Add(s_);
break 's8;
} else if __w8 == 33i32 {
log.Add(s_);
break 's8;
} else if __w8 == 35i32 {
cob.Add(s_);
break 's8;
} else if __w8 == 37i32 {
dr.Add(s_);
break 's8;
}
}
}
s_ += 1;
}
}
put_in(&raw mut (*c.Rock.p()), c.is_shared(), rock.ToArray());
put_in(&raw mut (*c.Moss.p()), c.is_shared(), moss.ToArray());
put_in(&raw mut (*c.Log.p()), c.is_shared(), log.ToArray());
put_in(&raw mut (*c.Cobble.p()), c.is_shared(), cob.ToArray());
put_in(&raw mut (*c.Drift.p()), c.is_shared(), dr.ToArray());
if (*WorldManager_BlendworksTrial.p()) {
PropPlacement::Blendworks(&c);
}
if WorldManager::get_NoProps() {
return res;
}
PropPlacement::Ground(&c, spacing);
let mut nohy: i32 = 0i32;
{
let __a9 = &(*field.Islands.p());
let __n9 = __a9.Length();
let mut __i9 = 0i32;
'l9: while __i9 < __n9 {
let __x9 = __a9.ptr().add(__i9 as usize);
__i9 += 1;
let mut isl: Ref<TerrainSampler_CellIsland> = (*__x9).clone();
let mut hy: Ref<IslandHydrology> = isl.Hydro.get();
if (hy.is_null()) {
nohy += 1;
continue 'l9;
}
{
let mut ri: i32 = 0i32;
'l10: while ri < (*hy.Rivers.p()).Count() {
PropPlacement::River(&c, &((*(*hy.Rivers.p()).at(ri)).clone()), ri, (((*isl.Gx.p()) * 7919i32) + (*isl.Gz.p())));
ri += 1;
}
}
{
let mut fi: i32 = 0i32;
'l11: while fi < (*hy.Falls.p()).Count() {
PropPlacement::Fall(&c, (*(*hy.Falls.p()).at(fi)), ((((fi as i64) * 2654435761i64) as u32) ^ ((((*isl.Gx.p()) * 31i32) + (*isl.Gz.p())) as u32)));
fi += 1;
}
}
}
}
if (terraforge_rt::par::GetEnvironmentVariable(&s!("TD_PROPLOG")) == s!("1")) && (((*c.Events.p()) > 0i32) || (nohy > 0i32)) {
terraforge_rt::par::print(({ let mut __s = String::new(); __s.push_str("[props] rivers of patch "); Fmt::fmt_(&layer, "", &mut __s); __s.push_str(" at "); Fmt::fmt_(&x0, "0", &mut __s); __s.push_str(","); Fmt::fmt_(&z0, "0", &mut __s); __s.push_str(": "); Fmt::fmt_(&(*c.Rivers.p()), "", &mut __s); __s.push_str(" rivers near, "); Fmt::fmt_(&(*c.Events.p()), "", &mut __s); __s.push_str(" events, "); Fmt::fmt_(&(*c.Tried.p()), "", &mut __s); __s.push_str(" tried, "); Fmt::fmt_(&(*c.Placed.p()), "", &mut __s); __s.push_str(" placed, "); Fmt::fmt_(&(*c.NoGround.p()), "", &mut __s); __s.push_str(" off the ground, "); Fmt::fmt_(&(*c.Blocked.p()), "", &mut __s); __s.push_str(" blocked, "); Fmt::fmt_(&nohy, "", &mut __s); __s.push_str(" islands without rivers yet");  Str::new(&__s) }).or_empty(), false);
}
return res;

unreachable!()
}
}
/// PropPlacement.cs:103
pub static PropPlacement_RingX: Lazy<Arr<f64>> = Lazy::new(|| unsafe { Arr::<f64>::of([1f64, 0.7071f64, 0f64, (-0.7071f64), (-1f64), (-0.7071f64), 0f64, 0.7071f64]) });
/// PropPlacement.cs:104
pub static PropPlacement_RingZ: Lazy<Arr<f64>> = Lazy::new(|| unsafe { Arr::<f64>::of([0f64, 0.7071f64, 1f64, 0.7071f64, 0f64, (-0.7071f64), (-1f64), (-0.7071f64)]) });
/// PropPlacement.cs:107
pub static PropPlacement_WallSteps: Lazy<Arr<f32>> = Lazy::new(|| unsafe { Arr::<f32>::of([1.5f32, 3f32, 4.5f32, 6f32, 8f32, 10f32, 13f32, 16f32, 20f32, 25f32, 31f32, 38f32, 46f32, 56f32]) });
impl PropPlacement {
/// PropPlacement.cs:109
pub unsafe fn Ground(c: &Ref<PropPlacement_Ctx>, spacing: f64) {
let mut sp: Seq<Ref<VegSpecies>> = (*(*c).Sp.p()).clone();
let mut x0: f64 = (*(*c).X0.p());
let mut z0: f64 = (*(*c).Z0.p());
let mut size: f64 = (*(*c).Size.p());
let mut g: f64 = 4f64;
let mut mg: f64 = (if (*(*c).Layer.p()) >= 7i32 { 60f64 } else { 32f64 });
let mut gx0: f64 = (x0 - mg);
let mut gz0: f64 = (z0 - mg);
let mut gn: i32 = (m::f64_i32((((size + (2f64 * mg)) / 4f64).round_ties_even())) + 1i32);
let mut gh: Arr<f32> = Arr::<f32>::new((gn * gn));
let mut gok: Arr<bool> = Arr::<bool>::new((gn * gn));
let mut gwet: Arr<f32> = Arr::<f32>::new((gn * gn));
let mut gwl: Arr<f32> = Arr::<f32>::new((gn * gn));
let mut gbar: Arr<f32> = Arr::<f32>::new((gn * gn));
let mut gisl: Arr<i32> = Arr::<i32>::new((gn * gn));
{
let mut j: i32 = 0i32;
'l1: while j < gn {
{
{
let mut i: i32 = 0i32;
'l2: while i < gn {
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
(*gwet.at(k)) = inf.Wet;
(*gwl.at(k)) = inf.WaterLevel;
(*gbar.at(k)) = inf.Bar;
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
unsafe fn Wall(gx0: f64, g: f64, gn: i32, gz0: f64, gh: &Arr<f32>, x: f64, z: f64, h: f32, ux: f64, uz: f64) -> (f32, f32) {
let mut pd: f32 = 0f32;
let mut ph: f32 = h;
{
let mut q: i32 = 0i32;
'l3: while q < (*PropPlacement_WallSteps.p()).Length() {
{
let mut d: f32 = (*(*PropPlacement_WallSteps.p()).at(q));
let mut hd: f32 = H(gx0, g, gn, gz0, gh, (x + (ux * (d as f64))), (z + (uz * (d as f64))));
if ((hd - ph) / (d - pd)) > 1f32 {
let mut foot: f32 = ph;
let mut top: f32 = hd;
let mut dt: f32 = d;
{
let mut q2: i32 = (q + 1i32);
'l4: while q2 < (*PropPlacement_WallSteps.p()).Length() {
{
let mut d2: f32 = (*(*PropPlacement_WallSteps.p()).at(q2));
let mut h2: f32 = H(gx0, g, gn, gz0, gh, (x + (ux * (d2 as f64))), (z + (uz * (d2 as f64))));
if ((h2 - top) / (d2 - dt)) < 0.7f32 {
break 'l4;
}
top = h2;
dt = d2;
}
q2 += 1;
}
}
return (pd, (top - foot));
}
pd = d;
ph = hd;
}
q += 1;
}
}
return (99f32, 0f32);

unreachable!()
}
let mut n: i32 = m::f64_i32(((size / spacing).round_ties_even()));
let mut cell: f64 = (size / (n as f64));
let mut area: f32 = ((cell * cell) as f32);
let mut snow: f32 = HydrologySystem::SnowLine((x0 + (size / 2f64)), (z0 + (size / 2f64)));
let mut w: Arr<f32> = Arr::<f32>::new(sp.Count());
let mut occ: Dict<i64, List<(f32, f32, f32)>> = DictV::<i64, List<(f32, f32, f32)>>::new();
{
let mut j: i32 = 0i32;
'l5: while j < n {
{
{
let mut i: i32 = 0i32;
'l6: while i < n {
'c6: {
let mut pkx: i64 = m::f64_i64(((x0 / size).round_ties_even()));
let mut pkz: i64 = m::f64_i64(((z0 / size).round_ties_even()));
let mut hsh: u32 = PropPlacement::Hash((((pkx * 7919i64) + ((j * n) as i64)) + (i as i64)), pkz, ((((*(*c).Layer.p()) * 104729i32) + 41i32) as u32));
let mut px: f64 = (x0 + ((PropPlacement::R(hsh, 1u32) as f64) * size));
let mut pz: f64 = (z0 + ((PropPlacement::R(hsh, 2u32) as f64) * size));
let mut fx: f64 = m::clampd(((px - gx0) / 4f64), 0f64, ((gn as f64) - 1.0001f64));
let mut fz: f64 = m::clampd(((pz - gz0) / 4f64), 0f64, ((gn as f64) - 1.0001f64));
let mut ix: i32 = m::f64_i32(fx);
let mut iz: i32 = m::f64_i32(fz);
let mut k00: i32 = ((iz * gn) + ix);
if (((!(*gok.at(k00))) || (!(*gok.at((k00 + 1i32))))) || (!(*gok.at((k00 + gn))))) || (!(*gok.at(((k00 + gn) + 1i32)))) {
break 'c6;
}
let mut h: f32 = H(gx0, g, gn, gz0, &gh, px, pz);
if h < (-1.2f32) {
break 'c6;
}
let mut wet: f32 = m::maxf(m::maxf((*gwet.at(k00)), (*gwet.at((k00 + 1i32)))), m::maxf((*gwet.at((k00 + gn))), (*gwet.at(((k00 + gn) + 1i32)))));
let mut wl: f32 = m::maxf(m::maxf((*gwl.at(k00)), (*gwl.at((k00 + 1i32)))), m::maxf((*gwl.at((k00 + gn))), (*gwl.at(((k00 + gn) + 1i32)))));
let mut bar: f32 = m::maxf(m::maxf((*gbar.at(k00)), (*gbar.at((k00 + 1i32)))), m::maxf((*gbar.at((k00 + gn))), (*gbar.at(((k00 + gn) + 1i32)))));
if wl > (h - 0.4f32) {
break 'c6;
}
if PropPlacement::Blocked(px, pz) {
break 'c6;
}
let mut dhx: f32 = ((H(gx0, g, gn, gz0, &gh, (px + 1.5f64), pz) - H(gx0, g, gn, gz0, &gh, (px - 1.5f64), pz)) / 3f32);
let mut dhz: f32 = ((H(gx0, g, gn, gz0, &gh, px, (pz + 1.5f64)) - H(gx0, g, gn, gz0, &gh, px, (pz - 1.5f64))) / 3f32);
let mut slope: f32 = ((dhx * dhx) + (dhz * dhz)).sqrt();
let mut lgx: f64 = (((H(gx0, g, gn, gz0, &gh, (px + 6f64), pz) - H(gx0, g, gn, gz0, &gh, (px - 6f64), pz)) as f64) / 12f64);
let mut lgz: f64 = (((H(gx0, g, gn, gz0, &gh, px, (pz + 6f64)) - H(gx0, g, gn, gz0, &gh, px, (pz - 6f64))) as f64) / 12f64);
let mut lgl: f64 = ((lgx * lgx) + (lgz * lgz)).sqrt();
if lgl < 0.05f64 {
lgx = (((H(gx0, g, gn, gz0, &gh, (px + 16f64), pz) - H(gx0, g, gn, gz0, &gh, (px - 16f64), pz)) as f64) / 32f64);
lgz = (((H(gx0, g, gn, gz0, &gh, px, (pz + 16f64)) - H(gx0, g, gn, gz0, &gh, px, (pz - 16f64))) as f64) / 32f64);
lgl = ((lgx * lgx) + (lgz * lgz)).sqrt();
}
let mut dw: f32 = 99f32;
let mut hw: f32 = 0f32;
if lgl > 0.05f64 {
let __t7 = Wall(gx0, g, gn, gz0, &gh, px, pz, h, (lgx / lgl), (lgz / lgl)); dw = __t7.0; hw = __t7.1; 
}
let mut apron: f32 = 0f32;
let mut lone: f32 = 0f32;
let mut rel: f32 = 1f32;
if (hw >= 5f32) && (slope < 1f32) {
rel = (dw / m::clampf((0.4f32 * hw), 4f32, 25f32));
apron = (1f32 - PropPlacement::Smooth(0.85f32, 1.1f32, rel));
lone = (PropPlacement::Smooth(0.85f32, 1.1f32, rel) * (1f32 - PropPlacement::Smooth(1.6f32, 3f32, rel)));
}
let mut surf: IslandSurface = (*(*(*(*(*c).Field.p()).Islands.p()).at((*gisl.at(k00)))).Surface.p());
let mut sandTop: f32 = (surf.stepHeight * surf.beachScale);
let mut beach: bool = (((slope < 0.3f32) && (h > (0.35f32 * sandTop))) && (h < (1.4f32 * sandTop)));
let mut shore: bool = (h < (0.3f32 * sandTop));
if (if shore { (apron < 0.3f32) } else { ((wet > 0.12f32) || (bar > 0.1f32)) }) {
break 'c6;
}
let mut forest: f32 = VegetationPlacement::ForestMask(px, pz);
let mut alt: f32 = (h / snow);
let mut rocky: f32 = (PropPlacement::Smooth(0.5f32, 0.95f32, slope) * (1f32 - PropPlacement::Smooth(1.35f32, 1.9f32, slope)));
let mut clump: f32 = PropPlacement::Smooth(0.32f32, 0.68f32, NoiseTextures::LatticeNoise(((px / 36f64) + 5f64), ((pz / 36f64) + 11f64), 2i32, 1337u32));
let mut ring: f32 = 0f32;
{
let mut a: i32 = 0i32;
'l8: while a < 8i32 {
{
{ let __o10 = ring; let __r11 = H(gx0, g, gn, gz0, &gh, (px + ((*(*PropPlacement_RingX.p()).at(a)) * 24f64)), (pz + ((*(*PropPlacement_RingZ.p()).at(a)) * 24f64))); ring = __o10 + __r11; }
}
a += 1;
}
}
let mut relEl: f32 = (h - (ring / 8f32));
let mut hollow: f32 = PropPlacement::Smooth(0.4f32, 2.5f32, (-relEl));
let mut ridge: f32 = PropPlacement::Smooth(0.4f32, 2.5f32, relEl);
let mut sizeZone: f32 = (0.75f32 + (0.5f32 * NoiseTextures::LatticeNoise(((px / 60f64) + 31f64), ((pz / 60f64) + 17f64), 2i32, 1337u32)));
let mut highland: f32 = (0.35f32 + (0.65f32 * PropPlacement::Smooth(0.06f32, 0.4f32, alt)));
let mut dPlace: f32 = (m::mind(PlaceGrounds::Distance(px, pz), 100000f64) as f32);
if dPlace <= 0f32 {
break 'c6;
}
let mut gathered: f32 = (0.08f32 + (0.92f32 * PropPlacement::Smooth(150f32, 1000f32, dPlace)));
let mut cleared: f32 = (0.2f32 + (0.8f32 * PropPlacement::Smooth(50f32, 400f32, dPlace)));
let mut felled: f32 = (0.15f32 + (1.6f32 * (1f32 - PropPlacement::Smooth(300f32, 1500f32, dPlace))));
let mut total: f32 = 0f32;
{
let mut s_: i32 = 0i32;
'l12: while s_ < sp.Count() {
{
let mut p: Ref<VegSpecies> = (*sp.at(s_)).clone();
let mut ws: f32 = 0f32;
if (((*p.Prop.p()) && ((*p.Layer.p()) == (*(*c).Layer.p()))) && (h <= (snow * 1.1f32))) && ((!shore) || ((*p.Habitat.p()) == 30i32)) {
's13: {
let __w13 = (*p.Habitat.p());
if __w13 == 30i32 {
ws = (((*p.Density.p()) * ((((((rocky * highland) * (0.25f32 + (0.75f32 * clump))) * cleared) * (0.45f32 + (1.1f32 * ridge))) + ((if shore { 2.4f32 } else { 1.6f32 }) * apron)) + (0.3f32 * lone))) * (1f32 - (0.65f32 * forest)));
if (h < 4f32) && ((apron + lone) < 0.2f32) {
ws = 0f32;
}
break 's13;
} else if __w13 == 31i32 {
ws = (((((((*p.Density.p()) * PropPlacement::Smooth(0.45f32, 0.85f32, forest)) * (0.35f32 + (0.65f32 * clump))) * (0.4f32 + (0.6f32 * m::maxf(rocky, apron)))) * (1f32 - PropPlacement::Smooth(0.9f32, 1.3f32, slope))) * (0.3f32 + (0.7f32 * cleared))) * (0.55f32 + (0.9f32 * hollow)));
break 's13;
} else if __w13 == 33i32 {
ws = ((((((*p.Density.p()) * PropPlacement::Smooth(0.5f32, 0.85f32, forest)) * (1f32 - PropPlacement::Smooth(0.55f32, 0.85f32, slope))) * (if h > 6f32 { 1f32 } else { 0f32 })) * gathered) * (0.4f32 + (1.4f32 * hollow)));
break 's13;
} else if __w13 == 34i32 {
ws = (((((*p.Density.p()) * PropPlacement::Smooth(0.3f32, 0.5f32, forest)) * (1f32 - PropPlacement::Smooth(0.6f32, 0.85f32, forest))) * (1f32 - PropPlacement::Smooth(0.4f32, 0.6f32, slope))) * felled);
break 's13;
} else if __w13 == 36i32 {
ws = (((((*p.Density.p()) * PropPlacement::Smooth(0.4f32, 0.8f32, forest)) * (1f32 - PropPlacement::Smooth(0.6f32, 0.9f32, slope))) * (0.25f32 + (0.75f32 * gathered))) * (0.6f32 + (0.8f32 * hollow)));
break 's13;
} else if __w13 == 35i32 {
ws = (((*p.Density.p()) * (((1.2f32 * apron) * (1.3f32 - (0.9f32 * m::minf(rel, 1f32)))) + ((((0.3f32 * rocky) * clump) + ((0.04f32 * clump) * highland)) * (0.6f32 + (0.8f32 * ridge))))) * (1f32 - (0.5f32 * forest)));
break 's13;
} else if __w13 == 37i32 {
if beach {
ws = (((*p.Density.p()) * PropPlacement::Smooth(0.35f32, 0.7f32, NoiseTextures::LatticeNoise(((px / 23f64) + 71f64), ((pz / 23f64) + 3f64), 2i32, 1337u32))) * (1f32 + (2f32 * m::expf(((-PropPlacement::MouthDist(c, px, pz)) / 150f32)))));
}
break 's13;
}
}
}
(*w.at(s_)) = ws;
total += ws;
}
s_ += 1;
}
}
if total <= 0f32 {
break 'c6;
}
let mut n1: f32 = NoiseTextures::LatticeNoise(((px / 90f64) + 13f64), ((pz / 90f64) + 7f64), 2i32, 1337u32);
let mut n2: f32 = NoiseTextures::LatticeNoise(((px / 28f64) + 3f64), ((pz / 28f64) + 41f64), 2i32, 1337u32);
let mut patch: f32 = m::maxf((0.15f32 + ((1.7f32 * PropPlacement::Smooth(0.3f32, 0.75f32, n1)) * (0.55f32 + (0.45f32 * n2)))), apron);
let mut pick: f32 = (PropPlacement::R(hsh, 4u32) * total);
let mut chosen: i32 = (-1i32);
{
let mut s_: i32 = 0i32;
'l14: while s_ < sp.Count() {
pick -= (*w.at(s_));
if pick <= 0f32 {
chosen = s_;
break 'l14;
}
s_ += 1;
}
}
if chosen < 0i32 {
break 'c6;
}
let mut spc: Ref<VegSpecies> = (*sp.at(chosen)).clone();
let mut members: f32 = PropPlacement::GroupMean((*spc.Habitat.p()), apron, lone);
if PropPlacement::R(hsh, 3u32) > (((total * area) * patch) / (1f32 + members)) {
break 'c6;
}
let mut v: i32 = (m::f32_i32((PropPlacement::R(hsh, 5u32) * (((*spc.Variants.p()).Length()) as f32))) % (*spc.Variants.p()).Length());
let mut trunk: bool = false;
if ((*spc.Habitat.p()) == 37i32) && ((*spc.Variants.p()).Length() >= 4i32) {
trunk = ((h > (0.8f32 * sandTop)) && (PropPlacement::R(hsh, 10u32) < 0.55f32));
v = ((if trunk { 2i32 } else { 0i32 }) + (m::f32_i32((PropPlacement::R(hsh, 5u32) * 2f32)) % 2i32));
}
let mut rot: f32 = (PropPlacement::R(hsh, 6u32) * 6.2831855f32);
let mut want: f32 = zero::<f32>();
's15: {
let __w15 = (*spc.Habitat.p());
if __w15 == 30i32 {
want = (if apron > 0.3f32 { ((0.35f32 + (1.5f32 * m::minf(rel, 1f32))) * (0.7f32 + (0.6f32 * PropPlacement::R(hsh, 7u32)))) } else { (if lone > 0.3f32 { (1.1f32 + (1.4f32 * PropPlacement::R(hsh, 7u32))) } else { ((0.5f32 + (1f32 * PropPlacement::R(hsh, 7u32))) * sizeZone) }) });
if h < 0.2f32 {
want = m::maxf(want, (((0.2f32 - h) + (0.25f32 * PropPlacement::R(hsh, 11u32))) / 0.7f32));
}
break 's15;
} else if __w15 == 31i32 {
want = ((0.7f32 + (1.4f32 * PropPlacement::R(hsh, 7u32))) * sizeZone);
break 's15;
} else if __w15 == 35i32 {
want = (0.12f32 + (0.3f32 * PropPlacement::R(hsh, 7u32)));
break 's15;
} else if __w15 == 37i32 {
want = (if trunk { (3f32 + (2.5f32 * PropPlacement::R(hsh, 7u32))) } else { (0.6f32 + (1f32 * PropPlacement::R(hsh, 7u32))) });
break 's15;
} else {
want = ((*(*spc.VSize.p()).at(v)) * ((*spc.ScaleMin.p()) + (((*spc.ScaleMax.p()) - (*spc.ScaleMin.p())) * PropPlacement::R(hsh, 7u32))));
break 's15;
}
}
let mut down: f32 = m::atan2f(dhz, dhx);
if ((((*spc.Habitat.p()) == 33i32) || ((*spc.Habitat.p()) == 36i32)) && (slope > 0.15f32)) && (PropPlacement::R(hsh, 9u32) < 0.65f32) {
rot = (down + ((PropPlacement::R(hsh, 8u32) - 0.5f32) * 1.05f32));
}
if ((*spc.Habitat.p()) == 37i32) && (slope > 0.005f32) {
rot = ((down + 1.5707964f32) + ((PropPlacement::R(hsh, 8u32) - 0.5f32) * 0.9f32));
}
if PropPlacement::Taken(&occ, px, pz, want) {
break 'c6;
}
PropPlacement::Occupy(&occ, px, pz, want);
PropPlacement::Emit(c, chosen, v, px, pz, h, rot, want, (-dhx), dhz, false, (-1f32));
let mut nm: i32 = m::f32_i32(((((members * 2f32) * PropPlacement::R(hsh, 12u32)) + 0.5f32).floor()));
if nm <= 0i32 {
break 'c6;
}
let mut gdir: f32 = zero::<f32>();
let mut gst: f32 = zero::<f32>();
's16: {
let __w16 = (*spc.Habitat.p());
if __w16 == 37i32 {
gdir = rot;
gst = 2.2f32;
break 's16;
} else if __w16 == 33i32 {
gdir = (rot + 1.5707964f32);
gst = 1.4f32;
break 's16;
} else if ((__w16 == 30i32) && ((apron > 0.3f32) || (slope > 0.3f32))) {
gdir = down;
gst = 1.7f32;
break 's16;
} else {
gdir = (PropPlacement::R(hsh, 13u32) * 6.2831855f32);
gst = 1.2f32;
break 's16;
}
}
let mut cd: f32 = m::cosf(gdir);
let mut sd: f32 = m::sinf(gdir);
{
let mut q: i32 = 0i32;
'l17: while q < nm {
'c17: {
let mut hq: u32 = ((hsh * 2654435761u32) + (((q + 1i32) as u32) * 40503u32));
let mut qs: f32 = (if (*spc.Habitat.p()) == 33i32 { (want * (0.75f32 + (0.35f32 * PropPlacement::R(hq, 3u32)))) } else { (want * (0.22f32 + (0.6f32 * m::powf(PropPlacement::R(hq, 3u32), 1.6f32)))) });
let mut ang: f64 = ((PropPlacement::R(hq, 1u32) as f64) * 6.283185307179586f64);
let mut dist: f64 = ((((want as f64) * 0.5f64) + ((qs as f64) * 0.5f64)) * (1f64 + (1.5f64 * (PropPlacement::R(hq, 2u32) as f64))));
let mut ax: f64 = ((m::cos(ang) * dist) * (gst as f64));
let mut az: f64 = ((m::sin(ang) * dist) / (gst as f64).sqrt());
let mut qx: f64 = ((px + (ax * (cd as f64))) - (az * (sd as f64)));
let mut qz: f64 = ((pz + (ax * (sd as f64))) + (az * (cd as f64)));
if (((qx < x0) || (qx >= (x0 + size))) || (qz < z0)) || (qz >= (z0 + size)) {
break 'c17;
}
let mut qh: f32 = H(gx0, g, gn, gz0, &gh, qx, qz);
if (qh < (-1.2f32)) || PropPlacement::Blocked(qx, qz) {
break 'c17;
}
if (if (*spc.Habitat.p()) == 37i32 { ((qh < (0.3f32 * sandTop)) || (qh > (1.5f32 * sandTop))) } else { (if (*spc.Habitat.p()) == 30i32 { ((qh < (0.3f32 * sandTop)) && (apron < 0.3f32)) } else { (qh < (0.3f32 * sandTop)) }) }) {
break 'c17;
}
if ((*spc.Habitat.p()) == 30i32) && (qh < 0.2f32) {
qs = m::maxf(qs, (((0.2f32 - qh) + 0.2f32) / 0.7f32));
}
if PropPlacement::Taken(&occ, qx, qz, qs) {
break 'c17;
}
let mut qv: i32 = (m::f32_i32((PropPlacement::R(hq, 5u32) * (((*spc.Variants.p()).Length()) as f32))) % (*spc.Variants.p()).Length());
if ((*spc.Habitat.p()) == 37i32) && ((*spc.Variants.p()).Length() >= 4i32) {
qv = ((if trunk && (PropPlacement::R(hq, 6u32) < 0.5f32) { 2i32 } else { 0i32 }) + (m::f32_i32((PropPlacement::R(hq, 5u32) * 2f32)) % 2i32));
}
if ((*spc.Habitat.p()) == 37i32) && (qv < 2i32) {
qs = (0.5f32 + (0.9f32 * PropPlacement::R(hq, 3u32)));
}
let mut qrot: f32 = (if { let __m18 = (*spc.Habitat.p()); (((__m18 == 33i32) || (__m18 == 37i32)) || (__m18 == 36i32)) } { (rot + ((PropPlacement::R(hq, 4u32) - 0.5f32) * 0.7f32)) } else { (PropPlacement::R(hq, 4u32) * 6.2831855f32) });
PropPlacement::Occupy(&occ, qx, qz, qs);
PropPlacement::Emit(c, chosen, qv, qx, qz, qh, qrot, qs, (-dhx), dhz, false, (-1f32));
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
/// PropPlacement.cs:359
#[inline]
pub unsafe fn GroupMean(habitat: i32, apron: f32, lone: f32) -> f32 {
{ let __w1 = habitat; if (__w1 == 30i32) { (if apron > 0.3f32 { 3f32 } else { (if lone > 0.3f32 { 0.4f32 } else { 1.6f32 }) }) } else if (__w1 == 31i32) { 1.5f32 } else if (__w1 == 33i32) { 0.6f32 } else if (__w1 == 34i32) { 0.15f32 } else if (__w1 == 36i32) { 1f32 } else if (__w1 == 35i32) { 2.5f32 } else if (__w1 == 37i32) { 1.8f32 } else { 0f32 } }
}
/// PropPlacement.cs:374
#[inline]
pub unsafe fn OccKey(i: i32, j: i32) -> i64 {
(((i as i64) << 32i32) ^ ((j as u32) as i64))
}
/// PropPlacement.cs:376
#[inline]
pub unsafe fn Taken(occ: &Dict<i64, List<(f32, f32, f32)>>, x: f64, z: f64, size: f32) -> bool {
let mut r: f32 = (0.42f32 * size);
let mut ci: i32 = m::f64_i32(((x / 2.5f64).floor()));
let mut cj: i32 = m::f64_i32(((z / 2.5f64).floor()));
let mut span: i32 = ((1i32 + m::f32_i32((r / 2.5f32))) + 1i32);
{
let mut dj: i32 = (-span);
'l1: while dj <= span {
{
{
let mut di: i32 = (-span);
'l2: while di <= span {
{
let mut l: List<(f32, f32, f32)> = zero::<List<(f32, f32, f32)>>();
if (*occ).TryGetValue(&PropPlacement::OccKey((ci + di), (cj + dj)), (&raw const l).cast_mut()) {
{
let __a3 = &l;
let mut __i3 = 0i32;
'l3: while __i3 < __a3.Count() {
let __x3 = __a3.at(__i3);
__i3 += 1;
let mut ox: f32 = (*__x3).0;
let mut oz: f32 = (*__x3).1;
let mut orr: f32 = (*__x3).2;

let mut dx: f32 = ((x as f32) - ox);
let mut dz: f32 = ((z as f32) - oz);
let mut m_: f32 = ((r + orr) * 0.85f32);
if ((dx * dx) + (dz * dz)) < (m_ * m_) {
return true;
}
}
}
}
}
di += 1;
}
}
}
dj += 1;
}
}
return false;

unreachable!()
}
/// PropPlacement.cs:391
#[inline]
pub unsafe fn Occupy(occ: &Dict<i64, List<(f32, f32, f32)>>, x: f64, z: f64, size: f32) {
let mut key: i64 = PropPlacement::OccKey(m::f64_i32(((x / 2.5f64).floor())), m::f64_i32(((z / 2.5f64).floor())));
let mut l: List<(f32, f32, f32)> = zero::<List<(f32, f32, f32)>>();
if !((*occ).TryGetValue(&key, (&raw const l).cast_mut())) {
(*occ).set(key, { let __v1 = ListV::<(f32, f32, f32)>::cap(2i32); l = __v1.clone(); __v1 });
}
l.Add(((x as f32), (z as f32), (0.42f32 * size)));
}
/// PropPlacement.cs:399
#[inline]
pub unsafe fn MouthDist(c: &Ref<PropPlacement_Ctx>, x: f64, z: f64) -> f32 {
let mut best: f64 = 1000000000000f64;
{
let __a1 = &(*(*c).Mouths.p());
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut mx: f64 = (*__x1).0;
let mut mz: f64 = (*__x1).1;

best = m::mind(best, (((mx - x) * (mx - x)) + ((mz - z) * (mz - z))));
}
}
return (m::mind((best.sqrt()), 1000000f64) as f32);

unreachable!()
}
/// PropPlacement.cs:408
#[inline]
pub unsafe fn Box(r: &Ref<RiverLine>) -> Arr<f64> {
return (*PropPlacement_Boxes.p()).GetValue(r, |rl: &Ref<RiverLine>| -> Arr<f64> { let mut a: f64 = f64::MAX;
let mut b: f64 = f64::MAX;
let mut cc: f64 = f64::MIN;
let mut d: f64 = f64::MIN;
let mut wmax: f32 = 0f32;
{
let mut i: i32 = 0i32;
'l1: while i < RiverLine::get_Count(&*(*rl)) {
a = m::mind(a, (*(*(*rl).X.p()).at(i)));
b = m::mind(b, (*(*(*rl).Z.p()).at(i)));
cc = m::maxd(cc, (*(*(*rl).X.p()).at(i)));
d = m::maxd(d, (*(*(*rl).Z.p()).at(i)));
wmax = m::maxf(wmax, (*(*(*rl).Width.p()).at(i)));
i += 1;
}
}
return Arr::<f64>::of([(a - (wmax as f64)), (b - (wmax as f64)), (cc + (wmax as f64)), (d + (wmax as f64))]);

unreachable!()
 });

unreachable!()
}
/// PropPlacement.cs:420
pub unsafe fn River(c: &Ref<PropPlacement_Ctx>, r: &Ref<RiverLine>, ri: i32, isl: i32) {
if (*(*r).Still.p()) || (RiverLine::get_Count(&*(*r)) < 2i32) {
return;
}
let mut bx: Arr<f64> = PropPlacement::Box(r);
let mut m_: f64 = 4f64;
if ((((*bx.at(2i32)) < ((*(*c).X0.p()) - m_)) || ((*bx.at(0i32)) > (((*(*c).X0.p()) + (*(*c).Size.p())) + m_))) || ((*bx.at(3i32)) < ((*(*c).Z0.p()) - m_))) || ((*bx.at(1i32)) > (((*(*c).Z0.p()) + (*(*c).Size.p())) + m_)) {
return;
}
(*(*c).Rivers.p()) += 1;
let mut len: f32 = (*(*(*r).Along.p()).at((RiverLine::get_Count(&*(*r)) - 1i32)));
let mut k: i32 = 0i32;
let mut a: f32 = 0f32;
let mut ev: i32 = 0i32;
'l1: while (a < len) && (ev < 200000i32) {
ev += 1;
'l2: while (k < (RiverLine::get_Count(&*(*r)) - 2i32)) && ((*(*(*r).Along.p()).at((k + 1i32))) <= a) {
k += 1;
}
let mut seg: f32 = m::maxf(((*(*(*r).Along.p()).at((k + 1i32))) - (*(*(*r).Along.p()).at(k))), 0.001f32);
let mut t: f32 = m::clampf(((a - (*(*(*r).Along.p()).at(k))) / seg), 0f32, 1f32);
let mut px: f64 = ((*(*(*r).X.p()).at(k)) + (((*(*(*r).X.p()).at((k + 1i32))) - (*(*(*r).X.p()).at(k))) * (t as f64)));
let mut pz: f64 = ((*(*(*r).Z.p()).at(k)) + (((*(*(*r).Z.p()).at((k + 1i32))) - (*(*(*r).Z.p()).at(k))) * (t as f64)));
let mut W: f32 = m::maxf(1.2f32, ((*(*(*r).Width.p()).at(k)) + (((*(*(*r).Width.p()).at((k + 1i32))) - (*(*(*r).Width.p()).at(k))) * t)));
let mut S: f32 = m::maxf(0f32, ((*(*(*r).Slope.p()).at(k)) + (((*(*(*r).Slope.p()).at((k + 1i32))) - (*(*(*r).Slope.p()).at(k))) * t)));
let mut C: f32 = ((*(*(*r).Curv.p()).at(k)) + (((*(*(*r).Curv.p()).at((k + 1i32))) - (*(*(*r).Curv.p()).at(k))) * t));
let mut lvl: f32 = ((*(*(*r).W.p()).at(k)) + (((*(*(*r).W.p()).at((k + 1i32))) - (*(*(*r).W.p()).at(k))) * t));
let mut tx: f64 = ((*(*(*r).X.p()).at((k + 1i32))) - (*(*(*r).X.p()).at(k)));
let mut tz: f64 = ((*(*(*r).Z.p()).at((k + 1i32))) - (*(*(*r).Z.p()).at(k)));
let mut tl: f64 = ((tx * tx) + (tz * tz)).sqrt();
if tl < 1E-06f64 {
a += 2f32;
continue 'l1;
}
tx /= tl;
tz /= tl;
let mut hsh: u32 = PropPlacement::Hash((((isl * 131i32) + ri) as i64), m::f32_i64(((a * 4f32).round_ties_even())), 5369127u32);
let mut L: f32 = zero::<f32>();
let mut form: i32 = zero::<i32>();
if S >= 0.08f32 {
form = 0i32;
L = ((0.55f32 * W) + 1.2f32);
} else if S >= 0.03f32 {
form = 1i32;
L = ((W * (0.8f32 + (1f32 * PropPlacement::R(hsh, 1u32)))) * m::clampf((0.05f32 / S), 0.6f32, 1.3f32));
} else if S >= 0.012f32 {
form = 2i32;
L = (W * (3f32 + (3f32 * PropPlacement::R(hsh, 1u32))));
} else if S >= 0.003f32 {
form = 3i32;
L = (W * (5f32 + (2f32 * PropPlacement::R(hsh, 1u32))));
} else {
form = 4i32;
L = (W * (7f32 + (5f32 * PropPlacement::R(hsh, 1u32))));
}
L = m::maxf(L, 2.5f32);
let mut reach: f64 = (((W as f64) * 1.2f64) + 4f64);
if (((px > ((*(*c).X0.p()) - reach)) && (px < (((*(*c).X0.p()) + (*(*c).Size.p())) + reach))) && (pz > ((*(*c).Z0.p()) - reach))) && (pz < (((*(*c).Z0.p()) + (*(*c).Size.p())) + reach)) {
(*(*c).Events.p()) += 1;
PropPlacement::RiverEvent(c, form, px, pz, tx, tz, W, S, C, lvl, hsh);
}
a += L;
}
}
/// PropPlacement.cs:467
pub unsafe fn RiverEvent(c: &Ref<PropPlacement_Ctx>, form: i32, px: f64, pz: f64, tx: f64, tz: f64, W: f32, S: f32, C: f32, lvl: f32, hsh: u32) {
let mut lx: f64 = (-tz);
let mut lz: f64 = tx;
let mut forest: f32 = VegetationPlacement::ForestMask(px, pz);
let mut big: Arr<i32> = (if (forest > 0.55f32) && ((*(*c).Moss.p()).Length() > 0i32) { (*(*c).Moss.p()).clone() } else { (*(*c).Rock.p()).clone() });
#[inline]
unsafe fn At(px: f64, lx: f64, tx: f64, pz: f64, lz: f64, tz: f64, c: &Ref<PropPlacement_Ctx>, lvl: f32, kinds: &Arr<i32>, o: f64, u: f64, mut want: f32, hh: u32, log: bool, yaw: f32, rest: f32) {
if (*kinds).Length() == 0i32 {
return;
}
let mut x: f64 = ((px + (lx * o)) + (tx * u));
let mut z: f64 = ((pz + (lz * o)) + (tz * u));
if (((x < (*(*c).X0.p())) || (x >= ((*(*c).X0.p()) + (*(*c).Size.p())))) || (z < (*(*c).Z0.p()))) || (z >= ((*(*c).Z0.p()) + (*(*c).Size.p()))) {
return;
}
let mut s_: i32 = (*(*kinds).at((m::f32_i32((PropPlacement::R(hh, 11u32) * (((*kinds).Length()) as f32))) % (*kinds).Length())));
let mut sp: Ref<VegSpecies> = (*(*(*c).Sp.p()).at(s_)).clone();
if (*sp.Layer.p()) != (*(*c).Layer.p()) {
return;
}
(*(*c).Tried.p()) += 1;
let mut v: i32 = (m::f32_i32((PropPlacement::R(hh, 12u32) * (((*sp.Variants.p()).Length()) as f32))) % (*sp.Variants.p()).Length());
let mut rot: f32 = (if yaw.is_nan() { (PropPlacement::R(hh, 13u32) * 6.2831855f32) } else { yaw });
let mut dd: i32 = zero::<i32>();
let mut h: f32 = TerrainSampler::Sample_2(&(*(*c).Field.p()), x, z, true, (&raw const dd).cast_mut(), (&mut zero::<TerrainSampler_HydroInfo>() as *mut _));
if dd < 0i32 {
(*(*c).NoGround.p()) += 1;
return;
}
if !(rest.is_nan()) {
h = rest;
}
if PropPlacement::Blocked(x, z) {
(*(*c).Blocked.p()) += 1;
return;
}
let mut depth: f32 = (lvl - h);
if ((*kinds) == (*(*c).Cobble.p())) && (depth > 0.12f32) {
return;
}
if ((!log) && ((*kinds) != (*(*c).Cobble.p()))) && (depth > (-0.3f32)) {
let mut need: f32 = (((m::maxf(depth, 0f32) + 0.2f32) + (0.25f32 * PropPlacement::R(hh, 14u32))) / 0.67f32);
if need > 2.8f32 {
return;
}
want = m::maxf(want, need);
}
(*(*c).Placed.p()) += 1;
PropPlacement::Emit(c, s_, v, x, z, h, rot, want, 0f32, 0f32, (!log), (-1f32));
}
let mut flowYaw: f32 = m::atan2f((tz as f32), (tx as f32));
let mut outer: i32 = (if C > 0f32 { (-1i32) } else { 1i32 });
let mut bend: f32 = (m::absf(C) * W);
's1: {
let __w1 = form;
if __w1 == 0i32 {
{
let mut D: f32 = m::clampf((0.32f32 * W), 0.8f32, 1.8f32);
let mut nk: i32 = (1i32 + (if PropPlacement::R(hsh, 2u32) < 0.45f32 { 1i32 } else { 0i32 }));
{
let mut kk: i32 = 0i32;
'l2: while kk < nk {
{
let mut hk: u32 = ((hsh * 2654435761u32) + ((kk as u32) * 977u32));
let mut ko: f64 = ((((PropPlacement::R(hk, 3u32) as f64) - 0.5f64) * (W as f64)) * 0.8f64);
let mut ku: f64 = ((((PropPlacement::R(hk, 4u32) as f64) - 0.5f64) * (W as f64)) * 0.6f64);
let mut kd: f32 = (D * (0.9f32 + (0.5f32 * PropPlacement::R(hk, 5u32))));
At(px, lx, tx, pz, lz, tz, c, lvl, &big, ko, ku, kd, hk, false, m::NANF, m::NANF);
let mut ns: i32 = (2i32 + m::f32_i32((PropPlacement::R(hk, 6u32) * 4f32)));
{
let mut i: i32 = 0i32;
'l3: while i < ns {
{
let mut hh: u32 = ((hk * 40503u32) + (i as u32));
let mut ang: f64 = ((PropPlacement::R(hh, 1u32) as f64) * 6.283185307179586f64);
let mut rr: f64 = ((kd as f64) * (0.55f64 + (0.8f64 * (PropPlacement::R(hh, 2u32) as f64))));
At(px, lx, tx, pz, lz, tz, c, lvl, &(if PropPlacement::R(hh, 7u32) < 0.7f32 { big.clone() } else { (*(*c).Cobble.p()).clone() }), (ko + (m::sin(ang) * rr)), (ku + ((m::cos(ang) * rr) * 0.7f64)), (if PropPlacement::R(hh, 7u32) < 0.7f32 { (kd * (0.3f32 + (0.45f32 * m::powf(PropPlacement::R(hh, 3u32), 1.5f32)))) } else { (0.2f32 + (0.3f32 * PropPlacement::R(hh, 3u32))) }), hh, false, m::NANF, m::NANF);
}
i += 1;
}
}
}
kk += 1;
}
}
break 's1;
}
} else if __w1 == 1i32 {
{
let mut D: f32 = m::clampf((0.32f32 * W), 0.5f32, 1.3f32);
let mut skew: f64 = (((PropPlacement::R(hsh, 7u32) as f64) - 0.5f64) * 0.9f64);
let mut bow: f64 = ((((PropPlacement::R(hsh, 8u32) as f64) - 0.5f64) * 0.35f64) * (W as f64));
let mut o: f64 = ((((-W) as f64) / 2f64) + (((D as f64) * 0.3f64) * (PropPlacement::R(hsh, 9u32) as f64)));
let mut key: i32 = m::f32_i32((PropPlacement::R(hsh, 10u32) * 4f32));
{
let mut i: i32 = 0i32;
'l4: while (o < ((W as f64) / 2f64)) && (i < 24i32) {
{
let mut hh: u32 = ((hsh * 2654435761u32) + (i as u32));
let mut d: f32 = (D * (if i == key { (1.25f32 + (0.25f32 * PropPlacement::R(hh, 5u32))) } else { (0.45f32 + (0.65f32 * m::powf(PropPlacement::R(hh, 5u32), 1.3f32))) }));
let mut q: f64 = ((2f64 * o) / (W as f64));
if PropPlacement::R(hh, 2u32) > 0.16f32 {
At(px, lx, tx, pz, lz, tz, c, lvl, &big, o, (((o * skew) + (bow * (1f64 - (q * q)))) + ((((PropPlacement::R(hh, 4u32) as f64) - 0.5f64) * (D as f64)) * 0.45f64)), d, hh, false, m::NANF, m::NANF);
}
o += (d as f64) * (0.75f64 + (0.45f64 * (PropPlacement::R(hh, 6u32) as f64)));
}
i += 1;
}
}
{
let mut i: i32 = 0i32;
'l5: while i < 2i32 {
{
let mut hh: u32 = ((hsh * 40503u32) + (i as u32));
At(px, lx, tx, pz, lz, tz, c, lvl, &((*(*c).Cobble.p()).clone()), ((((PropPlacement::R(hh, 3u32) as f64) - 0.5f64) * (W as f64)) * 0.8f64), ((0.5f64 * (W as f64)) + (((PropPlacement::R(hh, 4u32) as f64) * 0.4f64) * (W as f64))), (0.15f32 + (0.25f32 * PropPlacement::R(hh, 5u32))), hh, false, m::NANF, m::NANF);
}
i += 1;
}
}
break 's1;
}
} else if __w1 == 2i32 {
{
let mut D: f32 = m::clampf((0.25f32 * W), 0.4f32, 1f32);
let mut o0: f64 = ((((PropPlacement::R(hsh, 3u32) as f64) - 0.5f64) * (W as f64)) * 0.6f64);
At(px, lx, tx, pz, lz, tz, c, lvl, &big, o0, 0f64, (D * (0.85f32 + (0.3f32 * PropPlacement::R(hsh, 4u32)))), hsh, false, m::NANF, m::NANF);
let mut ns: i32 = (2i32 + m::f32_i32((PropPlacement::R(hsh, 5u32) * 3f32)));
{
let mut i: i32 = 0i32;
'l6: while i < ns {
{
let mut hh: u32 = ((hsh * 2654435761u32) + (i as u32));
let mut ang: f64 = (((PropPlacement::R(hh, 6u32) as f64) - 0.5f64) * 2.2f64);
let mut rr: f64 = ((D as f64) * (0.7f64 + (0.5f64 * (PropPlacement::R(hh, 7u32) as f64))));
At(px, lx, tx, pz, lz, tz, c, lvl, &(if PropPlacement::R(hh, 8u32) < 0.4f32 { big.clone() } else { (*(*c).Cobble.p()).clone() }), (o0 + (m::sin(ang) * rr)), ((-m::cos(ang)) * rr), (if PropPlacement::R(hh, 8u32) < 0.4f32 { (D * (0.4f32 + (0.2f32 * PropPlacement::R(hh, 9u32)))) } else { (0.18f32 + (0.25f32 * PropPlacement::R(hh, 9u32))) }), hh, false, m::NANF, m::NANF);
}
i += 1;
}
}
if PropPlacement::R(hsh, 10u32) < (0.5f32 + bend) {
At(px, lx, tx, pz, lz, tz, c, lvl, &big, ((outer as f64) * (((W as f64) / 2f64) + (0.2f64 * (D as f64)))), (((PropPlacement::R(hsh, 14u32) as f64) - 0.5f64) * (W as f64)), (D * (0.8f32 + (0.5f32 * PropPlacement::R(hsh, 15u32)))), (hsh ^ 2654435769u32), false, m::NANF, m::NANF);
}
break 's1;
}
} else if __w1 == 3i32 {
{
let mut nc: i32 = (4i32 + m::f32_i32((PropPlacement::R(hsh, 2u32) * 5f32)));
{
let mut i: i32 = 0i32;
'l7: while i < nc {
{
let mut hh: u32 = ((hsh * 40503u32) + (i as u32));
At(px, lx, tx, pz, lz, tz, c, lvl, &((*(*c).Cobble.p()).clone()), ((((PropPlacement::R(hh, 3u32) as f64) - 0.5f64) * (W as f64)) * 0.9f64), ((((PropPlacement::R(hh, 4u32) as f64) - 0.5f64) * (W as f64)) * 0.8f64), (0.14f32 + (0.22f32 * PropPlacement::R(hh, 5u32))), hh, false, m::NANF, m::NANF);
}
i += 1;
}
}
if PropPlacement::R(hsh, 6u32) < 0.3f32 {
At(px, lx, tx, pz, lz, tz, c, lvl, &big, ((((PropPlacement::R(hsh, 7u32) as f64) - 0.5f64) * (W as f64)) * 0.5f64), 0f64, m::clampf((0.2f32 * W), 0.35f32, 0.75f32), (hsh ^ 2135587861u32), false, m::NANF, m::NANF);
}
if bend > 0.06f32 {
let mut ng: i32 = (5i32 + m::f32_i32((PropPlacement::R(hsh, 8u32) * 6f32)));
{
let mut i: i32 = 0i32;
'l8: while i < ng {
{
let mut hh: u32 = ((hsh * 69069u32) + (i as u32));
At(px, lx, tx, pz, lz, tz, c, lvl, &((*(*c).Cobble.p()).clone()), (((-outer) as f64) * (((W as f64) * 0.5f64) + (((PropPlacement::R(hh, 3u32) * W) as f64) * 0.4f64))), ((((PropPlacement::R(hh, 4u32) as f64) - 0.5f64) * (W as f64)) * 1.5f64), (0.1f32 + (0.2f32 * PropPlacement::R(hh, 5u32))), hh, false, m::NANF, m::NANF);
}
i += 1;
}
}
}
break 's1;
}
}
}
let mut gathered: f32 = (0.08f32 + (0.92f32 * PropPlacement::Smooth(150f32, 1000f32, (m::mind(PlaceGrounds::Distance(px, pz), 100000f64) as f32))));
if ((((form >= 1i32) && (form <= 4i32)) && (forest > 0.5f32)) && ((*(*c).Log.p()).Length() > 0i32)) && (PropPlacement::R(hsh, 20u32) < ((0.22f32 * PropPlacement::Smooth(0.5f32, 0.9f32, forest)) * gathered)) {
if ((W < 4.5f32) && (form <= 2i32)) && (PropPlacement::R(hsh, 25u32) < 0.4f32) {
let mut bx1: f64 = (px + (lx * (((W as f64) * 0.5f64) + 0.6f64)));
let mut bz1: f64 = (pz + (lz * (((W as f64) * 0.5f64) + 0.6f64)));
let mut bx2: f64 = (px - (lx * (((W as f64) * 0.5f64) + 0.6f64)));
let mut bz2: f64 = (pz - (lz * (((W as f64) * 0.5f64) + 0.6f64)));
let mut d1: i32 = zero::<i32>();
let mut b1: f32 = TerrainSampler::Sample_2(&(*(*c).Field.p()), bx1, bz1, true, (&raw const d1).cast_mut(), (&mut zero::<TerrainSampler_HydroInfo>() as *mut _));
let mut d2: i32 = zero::<i32>();
let mut b2: f32 = TerrainSampler::Sample_2(&(*(*c).Field.p()), bx2, bz2, true, (&raw const d2).cast_mut(), (&mut zero::<TerrainSampler_HydroInfo>() as *mut _));
if ((d1 >= 0i32) && (d2 >= 0i32)) && (m::minf(b1, b2) > (lvl + 0.15f32)) {
At(px, lx, tx, pz, lz, tz, c, lvl, &((*(*c).Log.p()).clone()), (((PropPlacement::R(hsh, 26u32) as f64) - 0.5f64) * 0.4f64), 0f64, m::minf(((W * 1.5f32) + 1.2f32), 5.5f32), (hsh ^ 1759714724u32), true, ((flowYaw + 1.5707964f32) + ((PropPlacement::R(hsh, 27u32) - 0.5f32) * 0.6f32)), (m::minf(b1, b2) + 0.1f32));
}
} else {
let mut onBar: bool = (((form >= 3i32) && (bend > 0.06f32)) && (PropPlacement::R(hsh, 21u32) < 0.5f32));
let mut o: f64 = (if onBar { (((-outer) as f64) * (((W as f64) * 0.5f64) + 1f64)) } else { ((outer as f64) * (((W as f64) * 0.5f64) - 0.3f64)) });
At(px, lx, tx, pz, lz, tz, c, lvl, &((*(*c).Log.p()).clone()), o, (((PropPlacement::R(hsh, 22u32) as f64) - 0.5f64) * (W as f64)), (3f32 + (2.5f32 * PropPlacement::R(hsh, 23u32))), (hsh ^ 625341585u32), true, (flowYaw + ((PropPlacement::R(hsh, 24u32) - 0.5f32) * 0.7f32)), m::NANF);
}
}
}
/// PropPlacement.cs:611
pub unsafe fn Fall(c: &Ref<PropPlacement_Ctx>, f: Waterfall, seed: u32) {
let mut cx: f64 = f.PoolX;
let mut cz: f64 = f.PoolZ;
let mut rr: f32 = m::maxf((f.PoolR), 2f32);
if (((cx < (((*(*c).X0.p()) - (rr as f64)) - 6f64)) || (cx > ((((*(*c).X0.p()) + (*(*c).Size.p())) + (rr as f64)) + 6f64))) || (cz < (((*(*c).Z0.p()) - (rr as f64)) - 6f64))) || (cz > ((((*(*c).Z0.p()) + (*(*c).Size.p())) + (rr as f64)) + 6f64)) {
return;
}
let mut big: Arr<i32> = (if ((*(*c).Moss.p()).Length() > 0i32) && (VegetationPlacement::ForestMask(cx, cz) > 0.55f32) { (*(*c).Moss.p()).clone() } else { (*(*c).Rock.p()).clone() });
if big.Length() == 0i32 {
return;
}
let mut D: f32 = m::clampf((0.22f32 * rr), 0.7f32, 2.2f32);
let mut n: i32 = m::clampi(m::f32_i32(((6.2831855f32 * rr) / (1.6f32 * D))), 4i32, 28i32);
let mut lipAng: f64 = m::atan2((f.LipZ - cz), (f.LipX - cx));
{
let mut i: i32 = 0i32;
'l1: while i < n {
'c1: {
let mut hh: u32 = ((seed * 2654435761u32) + (i as u32));
let mut ang: f64 = ((lipAng + 1.0995574287564276f64) + (((((i as f64) + ((PropPlacement::R(hh, 1u32) as f64) * 0.6f64)) / (n as f64)) * 3.141592653589793f64) * 1.3f64));
let mut rad: f64 = ((rr as f64) * (0.92f64 + (0.25f64 * (PropPlacement::R(hh, 2u32) as f64))));
let mut x: f64 = (cx + (m::cos(ang) * rad));
let mut z: f64 = (cz + (m::sin(ang) * rad));
if PropPlacement::Blocked(x, z) {
break 'c1;
}
let mut dd: i32 = zero::<i32>();
let mut h: f32 = TerrainSampler::Sample_2(&(*(*c).Field.p()), x, z, true, (&raw const dd).cast_mut(), (&mut zero::<TerrainSampler_HydroInfo>() as *mut _));
if dd < 0i32 {
break 'c1;
}
let mut s_: i32 = (*big.at((m::f32_i32((PropPlacement::R(hh, 3u32) * ((big.Length()) as f32))) % big.Length())));
let mut sp: Ref<VegSpecies> = (*(*(*c).Sp.p()).at(s_)).clone();
PropPlacement::Emit(c, s_, (m::f32_i32((PropPlacement::R(hh, 4u32) * (((*sp.Variants.p()).Length()) as f32))) % (*sp.Variants.p()).Length()), x, z, h, (PropPlacement::R(hh, 5u32) * 6.2831855f32), (D * (0.6f32 + (0.7f32 * PropPlacement::R(hh, 6u32)))), 0f32, 0f32, true, (-1f32));
}
i += 1;
}
}
}
/// PropPlacement.cs:638
#[inline]
pub unsafe fn Blocked(x: f64, z: f64) -> bool {
(((SettlementMask::Blocks(x, z) || PlaceGrounds::BlocksVegetation(x, z)) || DigState::IsDugAt(x, z)) || PlaceGrounds::Crowded(x, z, 2.5f32))
}
/// PropPlacement.cs:642
pub unsafe fn Emit(c: &Ref<PropPlacement_Ctx>, s_: i32, v: i32, x: f64, z: f64, h: f32, rot: f32, want: f32, nx: f32, nz: f32, bed: bool, sinkShare: f32) {
let mut sp: Ref<VegSpecies> = (*(*(*c).Sp.p()).at(s_)).clone();
if (*sp.Layer.p()) != (*(*c).Layer.p()) {
return;
}
if (((x < (*(*c).X0.p())) || (x >= ((*(*c).X0.p()) + (*(*c).Size.p())))) || (z < (*(*c).Z0.p()))) || (z >= ((*(*c).Z0.p()) + (*(*c).Size.p()))) {
return;
}
let mut size: f32 = m::maxf((*(*sp.VSize.p()).at(v)), 0.02f32);
let mut scale: f32 = m::clampf((want / size), (if sinkShare >= 0f32 { 0.05f32 } else { 0.2f32 }), 12f32);
let mut sink: f32 = (if sinkShare >= 0f32 { sinkShare } else { (if { let __m1 = (*sp.Habitat.p()); ((((__m1 == 33i32) || (__m1 == 36i32)) || (__m1 == 37i32)) || (__m1 == 34i32)) } { 0.15f32 } else { (if bed { 0.33f32 } else { 0.25f32 }) }) });
let mut y: f32 = (h - (((*(*sp.VHeight.p()).at(v)) * scale) * sink));
let mut list: List<f32> = (*(*(*(*(*c).Res.p()).Instances.p()).at(s_)).at(v)).clone();
list.Add(((x - (*(*c).X0.p())) as f32));
list.Add(y);
list.Add(((-(z - (*(*c).Z0.p()))) as f32));
list.Add(rot);
list.Add(scale);
list.Add(nx);
list.Add(nz);
(*(*(*c).Res.p()).Count.p()) += 1;
}
/// PropPlacement.cs:663
#[inline]
pub unsafe fn Smooth(a: f32, b: f32, v: f32) -> f32 {
let mut t: f32 = m::clampf(((v - a) / (b - a)), 0f32, 1f32);
return ((t * t) * (3f32 - (2f32 * t)));

unreachable!()
}
/// PropPlacement.cs:669
#[inline]
pub unsafe fn Hash(x: i64, z: i64, seed: u32) -> u32 {
{
let mut h: u64 = ((((x as u64) * 11400714819323198485u64) ^ ((z as u64) * 14029467366897019727u64)) ^ ((seed as u64) * 1609587929392839161u64));
h ^= h >> 31i32;
h *= 13787848793156543929u64;
h ^= h >> 29i32;
return ((h >> 16i32) as u32);
}

unreachable!()
}
/// PropPlacement.cs:679
#[inline]
pub unsafe fn R(h: u32, k: u32) -> f32 {
{
let mut v: u32 = (h ^ (k * 2654435769u32));
v ^= v >> 16i32;
v *= 2146121005u32;
v ^= v >> 15i32;
v *= 2221713035u32;
v ^= v >> 16i32;
return (((v & 16777215u32) as f32) / 16777216f32);
}

unreachable!()
}
}
