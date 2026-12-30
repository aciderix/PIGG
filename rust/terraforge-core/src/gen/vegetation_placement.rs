//! World/VegetationPlacement.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// VegetationPlacement.cs:8
pub struct VegSpecies {
pub Name: F<Str>,
pub Layer: F<i32>,
pub Variants: F<Arr<Str>>,
pub LeafTexture: F<Str>,
pub BarkTexture: F<Str>,
pub HasLods: F<bool>,
pub BillboardSuffix: F<Str>,
pub Density: F<f32>,
pub ScaleMin: F<f32>,
pub ScaleMax: F<f32>,
pub MaxSlope: F<f32>,
pub MinHeight: F<f32>,
pub MinAltFrac: F<f32>,
pub MaxAltFrac: F<f32>,
pub Forest: F<f32>,
pub SinkDepth: F<f32>,
pub AtlasCells: F<f32>,
pub Habitat: F<i32>,
pub Prop: F<bool>,
pub VSize: F<Arr<f32>>,
pub VHeight: F<Arr<f32>>,
pub Tilt: F<f32>,
pub Stretch: F<f32>,
pub Roll: F<f32>,
pub Spin: F<f32>,
pub Moss: F<f32>,
pub PropSet: F<Str>,
}
impl Body for VegSpecies {
fn mark(&self, r: &mut Region) { self.Name.mark(r); self.Variants.mark(r); self.LeafTexture.mark(r); self.BarkTexture.mark(r); self.BillboardSuffix.mark(r); self.VSize.mark(r); self.VHeight.mark(r); self.PropSet.mark(r); }
}
impl VegSpecies {
pub unsafe fn make() -> Ref<VegSpecies> {
let __o: Ref<VegSpecies> = Ref::new(zero());
*__o.HasLods.p() = true;
*__o.BillboardSuffix.p() = s!("_Billboard");
*__o.ScaleMin.p() = 0.8f32;
*__o.ScaleMax.p() = 1.2f32;
*__o.MaxSlope.p() = 0.6f32;
*__o.MinHeight.p() = 2f32;
*__o.AtlasCells.p() = 3f32;
*__o.PropSet.p() = s!("props");
__o
}
}

/// VegetationPlacement.cs:44
pub struct VegetationPlacement {}

/// VegetationPlacement.cs:60
pub static VegetationPlacement_TreeDensity: F<f32> = F::new(1f32);
impl VegetationPlacement {
/// VegetationPlacement.cs:64
#[inline]
pub unsafe fn TreeHash(gx: i64, gz: i64) -> u32 {
{
let mut x: u32 = ((((gx % 10240i64) + 10240i64) % 10240i64) as u32);
let mut z: u32 = ((((gz % 10240i64) + 10240i64) % 10240i64) as u32);
let mut h: u32 = ((x + (z * 10240u32)) ^ 739982445u32);
h ^= h >> 16i32;
h *= 2146121005u32;
h ^= h >> 15i32;
h *= 2221713035u32;
h ^= h >> 16i32;
return h;
}

unreachable!()
}
/// VegetationPlacement.cs:77
#[inline]
pub unsafe fn TreeDraw(mut h: u32, k: u32) -> f32 {
{
if k > 4u32 {
h ^= 2654435769u32;
h ^= h >> 16i32;
h *= 2146121005u32;
h ^= h >> 15i32;
}
let mut b: i32 = (((k - 1u32) & 3u32) as i32);
return (((((h >> (8i32 * b)) & 255u32) as f32) + 0.5f32) / 256f32);
}

unreachable!()
}
}
/// VegetationPlacement.cs:87
pub struct VegetationPlacement_Result {
pub Instances: F<Arr<Arr<List<f32>>>>,
pub Count: F<i32>,
}
impl Body for VegetationPlacement_Result {
fn mark(&self, r: &mut Region) { self.Instances.mark(r); }
}
impl VegetationPlacement_Result {
pub unsafe fn make() -> Ref<VegetationPlacement_Result> {
let __o: Ref<VegetationPlacement_Result> = Ref::new(zero());
__o
}
}

impl VegetationPlacement {
/// VegetationPlacement.cs:95
pub unsafe fn Place(species: &Seq<Ref<VegSpecies>>, layer: i32, x0: f64, z0: f64, size: f64, spacing: f64) -> Ref<VegetationPlacement_Result> {
if layer >= 6i32 {
return PropPlacement::Place(species, layer, x0, z0, size, spacing);
}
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
let mut field: Ref<TerrainSampler_Field> = TerrainSampler::GetField((x0 - 8f64), (z0 - 8f64), ((x0 + size) + 8f64), ((z0 + size) + 8f64));
if TerrainSampler_Field::get_IsEmpty(&*field) {
return res;
}
let mut g: f64 = (if layer == 0i32 { 2f64 } else { (if layer == 4i32 { 16f64 } else { (if layer == 5i32 { 64f64 } else { 4f64 }) }) });
let mut gn: i32 = (m::f64_i32(((size / g).round_ties_even())) + 1i32);
let mut gh: Arr<f32> = Arr::<f32>::new((gn * gn));
let mut gwet: Arr<f32> = Arr::<f32>::new((gn * gn));
let mut gice: Arr<f32> = Arr::<f32>::new((gn * gn));
let mut gbar: Arr<f32> = Arr::<f32>::new((gn * gn));
let mut gwl: Arr<f32> = Arr::<f32>::new((gn * gn));
let mut gok: Arr<bool> = Arr::<bool>::new((gn * gn));
let mut gflow: Arr<f32> = Arr::<f32>::new((gn * gn));
let mut trialBanks: bool = (*IslandHydrology_TrialRivers.p());
let mut gsw: Arr<f32> = (if trialBanks { Arr::<f32>::new((gn * gn)) } else { zero::<Arr<f32>>() });
{
let mut j: i32 = 0i32;
'l4: while j < gn {
{
{
let mut i: i32 = 0i32;
'l5: while i < gn {
{
let mut k: i32 = ((j * gn) + i);
let mut dd: i32 = zero::<i32>();
let mut inf: TerrainSampler_HydroInfo = zero::<TerrainSampler_HydroInfo>();
let mut hh: f32 = TerrainSampler::Sample_2(&field, (x0 + ((i as f64) * g)), (z0 + ((j as f64) * g)), true, (&raw const dd).cast_mut(), (&raw const inf).cast_mut());
if PlaceGrounds::get_Any() {
hh = PlaceGrounds::Adjust((x0 + ((i as f64) * g)), (z0 + ((j as f64) * g)), hh);
}
(*gh.at(k)) = hh;
(*gok.at(k)) = (dd >= 0i32);
(*gwet.at(k)) = inf.Wet;
(*gice.at(k)) = inf.Ice;
(*gbar.at(k)) = inf.Bar;
(*gwl.at(k)) = inf.WaterLevel;
(*gflow.at(k)) = inf.Flow;
if !(gsw.is_null()) {
(*gsw.at(k)) = TerrainBuilders::ShaderWetness((&raw const inf).cast_mut(), hh, (x0 + ((i as f64) * g)), (z0 + ((j as f64) * g)));
}
}
i += 1;
}
}
}
j += 1;
}
}
let mut n: i32 = m::f64_i32(((size / spacing).round_ties_even()));
let mut cell: f64 = (size / (n as f64));
let mut cellArea: f32 = ((cell * cell) as f32);
let mut weights: Arr<f32> = Arr::<f32>::new((*species).Count());
let mut snow: f32 = HydrologySystem::SnowLine((x0 + (size / 2f64)), (z0 + (size / 2f64)));
let mut riparian: bool = false;
{
let __a6 = species;
let mut __i6 = 0i32;
'l6: while __i6 < __a6.Count() {
let __x6 = __a6.at(__i6);
__i6 += 1;
let mut sp: Ref<VegSpecies> = (*__x6).clone();
if ((*sp.Layer.p()) == layer) && ((*sp.Habitat.p()) != 0i32) {
riparian = true;
}
}
}
let mut trees: bool = (layer == 2i32);
#[inline]
unsafe fn Draw(trees: bool, h: u32, k: u32) -> f32 {
(if trees { VegetationPlacement::TreeDraw(h, k) } else { VegetationPlacement::R(h, k) })
}
#[inline]
unsafe fn Candidate(x0: f64, g: f64, gn: i32, z0: f64, gok: &Arr<bool>, gh: &Arr<f32>, gwl: &Arr<f32>, gflow: &Arr<f32>, riparian: bool, layer: i32, gwet: &Arr<f32>, gice: &Arr<f32>, gbar: &Arr<f32>, gsw: &Arr<f32>, species: &Seq<Ref<VegSpecies>>, snow: f32, trees: bool, weights: &Arr<f32>, res: &Ref<VegetationPlacement_Result>, px: f64, pz: f64, hsh: u32, accept: f32) {
let mut fx: f64 = m::clampd(((px - x0) / g), 0f64, ((gn as f64) - 1.0001f64));
let mut fz: f64 = m::clampd(((pz - z0) / g), 0f64, ((gn as f64) - 1.0001f64));
let mut ix: i32 = m::f64_i32(fx);
let mut iz: i32 = m::f64_i32(fz);
let mut tx: f32 = ((fx - (ix as f64)) as f32);
let mut tz: f32 = ((fz - (iz as f64)) as f32);
let mut k00: i32 = ((iz * gn) + ix);
let mut k10: i32 = (k00 + 1i32);
let mut k01: i32 = (k00 + gn);
let mut k11: i32 = (k01 + 1i32);
if (((!(*(*gok).at(k00))) || (!(*(*gok).at(k10)))) || (!(*(*gok).at(k01)))) || (!(*(*gok).at(k11))) {
return;
}
let mut h0: f32 = ((*(*gh).at(k00)) + (((*(*gh).at(k10)) - (*(*gh).at(k00))) * tx));
let mut h1: f32 = ((*(*gh).at(k01)) + (((*(*gh).at(k11)) - (*(*gh).at(k01))) * tx));
let mut h: f32 = (h0 + ((h1 - h0) * tz));
let wc: Var<i32> = Var::new(0i32);
let wsum: Var<f32> = Var::new(0f32);
let flow: Var<f32> = Var::new(0f32);
#[inline]
unsafe fn Corner(gwl: &Arr<f32>, gh: &Arr<f32>, wc: &Var<i32>, wsum: &Var<f32>, flow: &Var<f32>, gflow: &Arr<f32>, kk: i32) {
if (*(*gwl).at(kk)) > ((*(*gh).at(kk)) + 0.05f32) {
(*wc.p()) += 1;
(*wsum.p()) += (*(*gwl).at(kk));
(*flow.p()) = m::maxf((*flow.p()), (*(*gflow).at(kk)));
}
}
if riparian {
Corner(gwl, gh, &wc, &wsum, &flow, gflow, k00);
Corner(gwl, gh, &wc, &wsum, &flow, gflow, k10);
Corner(gwl, gh, &wc, &wsum, &flow, gflow, k01);
Corner(gwl, gh, &wc, &wsum, &flow, gflow, k11);
}
let mut wlv: f32 = (if (*wc.p()) > 0i32 { ((*wsum.p()) / ((*wc.p()) as f32)) } else { f32::NEG_INFINITY });
if (h < 1.5f32) && (!(((*wc.p()) > 0i32) && (wlv >= 1.5f32))) {
return;
}
if ((layer != 2i32) && (layer < 4i32)) && DigState::IsDugAt(px, pz) {
return;
}
if SettlementMask::Blocks(px, pz) || PlaceGrounds::BlocksVegetation(px, pz) {
return;
}
if ((layer == 2i32) || (layer >= 4i32)) && PlaceGrounds::Crowded(px, pz, 5.5f32) {
return;
}
if (layer == 1i32) && PlaceGrounds::Crowded(px, pz, 1.8f32) {
return;
}
let mut wet: f32 = m::maxf(m::maxf((*(*gwet).at(k00)), (*(*gwet).at(k10))), m::maxf((*(*gwet).at(k01)), (*(*gwet).at(k11))));
let mut ice: f32 = m::maxf(m::maxf((*(*gice).at(k00)), (*(*gice).at(k10))), m::maxf((*(*gice).at(k01)), (*(*gice).at(k11))));
let mut bar: f32 = m::maxf(m::maxf((*(*gbar).at(k00)), (*(*gbar).at(k10))), m::maxf((*(*gbar).at(k01)), (*(*gbar).at(k11))));
let mut wl: f32 = m::maxf(m::maxf((*(*gwl).at(k00)), (*(*gwl).at(k10))), m::maxf((*(*gwl).at(k01)), (*(*gwl).at(k11))));
let mut landOk: bool = (if !((*gsw).is_null()) { (!((((m::maxf(m::maxf((*(*gsw).at(k00)), (*(*gsw).at(k10))), m::maxf((*(*gsw).at(k01)), (*(*gsw).at(k11)))) > 0.6f32) || (ice > 0.05f32)) || (bar > 0.3f32)) || (wl > (h - 0.22f32)))) } else { (!((((wet > 0.15f32) || (ice > 0.05f32)) || (bar > 0.1f32)) || (wl > (h - 0.3f32)))) });
if (!landOk) && ((*wc.p()) == 0i32) {
return;
}
let mut dhx: f32 = (((((*(*gh).at(k10)) - (*(*gh).at(k00))) * (1f32 - tz)) + (((*(*gh).at(k11)) - (*(*gh).at(k01))) * tz)) / (g as f32));
let mut dhz: f32 = ((h1 - h0) / (g as f32));
let mut slope: f32 = ((dhx * dhx) + (dhz * dhz)).sqrt();
let mut forest: f32 = (if (*VegetationPlacement_RealForests.p()) { VegetationPlacement::ForestReal(px, pz, h) } else { VegetationPlacement::ForestMask(px, pz) });
let mut stand: Nullable<f32> = Nullable::none();
let mut climate: Nullable<f32> = Nullable::none();
let mut total: f32 = 0f32;
{
let mut s_: i32 = 0i32;
'l7: while s_ < (*species).Count() {
{
let mut sp: Ref<VegSpecies> = (*(*species).at(s_)).clone();
let mut w: f32 = 0f32;
if (*sp.Habitat.p()) != 0i32 {
if (((*sp.Layer.p()) == layer) && ((*wc.p()) > 0i32)) && (ice < 0.05f32) {
w = ((*sp.Density.p()) * VegetationPlacement::Riparian(&sp, (*wc.p()), (wlv - h), (*flow.p()), slope, (h / snow), px, pz));
}
} else if ((landOk && ((*sp.Layer.p()) == layer)) && (h >= (*sp.MinHeight.p()))) && (slope <= (*sp.MaxSlope.p())) {
let mut a: f32 = (h / snow);
let mut band: f32 = (VegetationPlacement::Smooth(((*sp.MinAltFrac.p()) - 0.05f32), ((*sp.MinAltFrac.p()) + 0.05f32), a) * (1f32 - VegetationPlacement::Smooth(((*sp.MaxAltFrac.p()) - 0.06f32), ((*sp.MaxAltFrac.p()) + 0.04f32), a)));
let mut f: f32 = (if (*sp.Forest.p()) > 0f32 { (0.04f32 + (0.96f32 * VegetationPlacement::Smooth((1f32 - (*sp.Forest.p())), (1.05f32 - ((*sp.Forest.p()) * 0.5f32)), forest))) } else { (if (*sp.Forest.p()) < 0f32 { (1f32 - ((0.85f32 * forest) * (-(*sp.Forest.p())))) } else { 1f32 }) });
let mut sl: f32 = (1f32 - VegetationPlacement::Smooth(((*sp.MaxSlope.p()) * 0.6f32), (*sp.MaxSlope.p()), slope));
w = ((((*sp.Density.p()) * band) * f) * sl);
if ((*sp.Layer.p()) == 0i32) || ((*sp.Layer.p()) == 3i32) {
w *= 0.3f32 + (0.7f32 * VegetationPlacement::Smooth((*sp.MinHeight.p()), ((*sp.MinHeight.p()) + 4f32), h));
}
if (*sp.Forest.p()) > 0f32 {
let mut slopeBand: f32 = (VegetationPlacement::Smooth(0.15f32, 0.35f32, slope) * (1f32 - VegetationPlacement::Smooth(0.75f32, 0.95f32, slope)));
let mut coastal: f32 = (1f32 - VegetationPlacement::Smooth(8f32, 45f32, h));
let mut boost: f32 = (((0.6f32 * VegetationPlacement::Smooth(0.78f32, 0.97f32, forest)) + ((0.5f32 * slopeBand) * VegetationPlacement::Smooth(0.5f32, 0.8f32, forest))) + ((0.6f32 * coastal) * VegetationPlacement::Smooth(0.35f32, 0.7f32, forest)));
w *= 1f32 + m::minf(boost, 0.6f32);
w *= 1f32 - (((0.6f32 * (1f32 - VegetationPlacement::Smooth(0.03f32, 0.09f32, slope))) * (1f32 - VegetationPlacement::Smooth(0.7f32, 0.9f32, forest))) * (1f32 - coastal));
if trees {
w *= (*VegetationPlacement_TreeDensity.p());
}
if trees && (*VegetationPlacement_Stands.p()) {
{ let __o9 = w; let __r10 = VegetationPlacement::StandBias(&((*sp.Name.p()).clone()), { if !stand.has { stand = Nullable::some(VegetationPlacement::Stand(px, pz)); } stand.v }); w = __o9 * __r10; }
}
if trees && (*ForestClimate_On.p()) {
{ let __o12 = w; let __r13 = ForestClimate::Density({ if !climate.has { climate = Nullable::some(ForestClimate::At(px, pz)); } climate.v }); w = __o12 * __r13; }
}
}
}
(*(*weights).at(s_)) = w;
total += w;
}
s_ += 1;
}
}
if total <= 0f32 {
return;
}
if Draw(trees, hsh, 3u32) > (total * accept) {
return;
}
let mut pick: f32 = (Draw(trees, hsh, 4u32) * total);
let mut chosen: i32 = 0i32;
{
let mut s_: i32 = 0i32;
'l14: while s_ < (*species).Count() {
pick -= (*(*weights).at(s_));
if pick <= 0f32 {
chosen = s_;
break 'l14;
}
s_ += 1;
}
}
let mut spc: Ref<VegSpecies> = (*(*species).at(chosen)).clone();
let mut variant: i32 = (m::f32_i32((Draw(trees, hsh, 5u32) * (((*spc.Variants.p()).Length()) as f32))) % (*spc.Variants.p()).Length());
let mut list: List<f32> = (*(*(*(*res).Instances.p()).at(chosen)).at(variant)).clone();
let mut floating: bool = ((*spc.Habitat.p()) == 2i32);
list.Add(((px - x0) as f32));
list.Add((if floating { (wlv + 0.03f32) } else { (h - (*spc.SinkDepth.p())) }));
list.Add(((-(pz - z0)) as f32));
list.Add((Draw(trees, hsh, 6u32) * 6.2831855f32));
list.Add(((*spc.ScaleMin.p()) + (((*spc.ScaleMax.p()) - (*spc.ScaleMin.p())) * Draw(trees, hsh, 7u32))));
list.Add((if floating { 0f32 } else { (-dhx) }));
list.Add((if floating { 0f32 } else { dhz }));
(*(*res).Count.p()) += 1;
}
if (*WorldManager_BlendworksTrial.p()) && ((layer == 0i32) || (layer == 3i32)) {
let mut dmax: f32 = 0f32;
{
let __a15 = species;
let mut __i15 = 0i32;
'l15: while __i15 < __a15.Count() {
let __x15 = __a15.at(__i15);
__i15 += 1;
let mut sp: Ref<VegSpecies> = (*__x15).clone();
if ((*sp.Layer.p()) == layer) && ((*sp.Habitat.p()) == 0i32) {
dmax = m::maxf(dmax, (*sp.Density.p()));
}
}
}
if dmax <= 0f32 {
return res;
}
let mut perClump: f32 = (if layer == 0i32 { 8f32 } else { 4f32 });
let mut sigma: f32 = (if layer == 0i32 { 0.55f32 } else { 1.4f32 });
let mut pc: f64 = (if layer == 0i32 { 1.5f64 } else { 4f64 });
let mut pParent: f32 = ((dmax / perClump) * ((pc * pc) as f32));
let mut m_: f64 = (3f64 * (sigma as f64));
let mut i0: i64 = m::f64_i64((((x0 - m_) / pc).floor()));
let mut i1: i64 = m::f64_i64(((((x0 + size) + m_) / pc).floor()));
let mut j0: i64 = m::f64_i64((((z0 - m_) / pc).floor()));
let mut j1: i64 = m::f64_i64(((((z0 + size) + m_) / pc).floor()));
{
let mut j: i64 = j0;
'l16: while j <= j1 {
{
{
let mut i: i64 = i0;
'l17: while i <= i1 {
'c17: {
let mut hp: u32 = VegetationPlacement::Hash(i, j, ((((layer * 7919i32) as i64) + 193i64) as u32));
let mut cx: f64 = ((((i as f32) + VegetationPlacement::R(hp, 1u32)) as f64) * pc);
let mut cz: f64 = ((((j as f32) + VegetationPlacement::R(hp, 2u32)) as f64) * pc);
let mut rich: f32 = (0.35f32 + (1.3f32 * VegetationPlacement::Smooth(0.3f32, 0.7f32, NoiseTextures::LatticeNoise(((cx / 9f64) + 17f64), ((cz / 9f64) + 5f64), 3i32, 1337u32))));
if VegetationPlacement::R(hp, 3u32) > (pParent * rich) {
break 'c17;
}
let mut nc: i32 = VegetationPlacement::Poisson(hp, perClump);
{
let mut q: i32 = 0i32;
'l18: while q < nc {
'c18: {
let mut hq: u32 = ((hp * 2654435761u32) + (((q + 1i32) as u32) * 40503u32));
let mut qx: f64 = (cx + ((sigma * VegetationPlacement::Gauss(hq, 11u32)) as f64));
let mut qz: f64 = (cz + ((sigma * VegetationPlacement::Gauss(hq, 13u32)) as f64));
if (((qx < x0) || (qx >= (x0 + size))) || (qz < z0)) || (qz >= (z0 + size)) {
break 'c18;
}
Candidate(x0, g, gn, z0, &gok, &gh, &gwl, &gflow, riparian, layer, &gwet, &gice, &gbar, &gsw, species, snow, trees, &weights, &res, qx, qz, hq, (1f32 / dmax));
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
return res;
}
if trees {
let mut tx0: i64 = m::f64_i64(((x0 / 6.4f64).round_ties_even()));
let mut tz0: i64 = m::f64_i64(((z0 / 6.4f64).round_ties_even()));
let mut tn: i32 = m::f64_i32(((size / 6.4f64).round_ties_even()));
let mut tArea: f32 = 40.96f32;
{
let mut j: i32 = 0i32;
'l19: while j < tn {
{
{
let mut i: i32 = 0i32;
'l20: while i < tn {
{
let mut gx: i64 = (tx0 + (i as i64));
let mut gz: i64 = (tz0 + (j as i64));
let mut th: u32 = VegetationPlacement::TreeHash(gx, gz);
Candidate(x0, g, gn, z0, &gok, &gh, &gwl, &gflow, riparian, layer, &gwet, &gice, &gbar, &gsw, species, snow, trees, &weights, &res, ((((gx as f32) + VegetationPlacement::TreeDraw(th, 1u32)) as f64) * 6.4f64), ((((gz as f32) + VegetationPlacement::TreeDraw(th, 2u32)) as f64) * 6.4f64), th, tArea);
}
i += 1;
}
}
}
j += 1;
}
}
return res;
}
{
let mut j: i32 = 0i32;
'l21: while j < n {
{
{
let mut i: i32 = 0i32;
'l22: while i < n {
{
let mut gx: i64 = (m::f64_i64(((x0 / cell).floor())) + (i as i64));
let mut gz: i64 = (m::f64_i64(((z0 / cell).floor())) + (j as i64));
let mut hsh: u32 = VegetationPlacement::Hash(gx, gz, (((layer * 7919i32) + 17i32) as u32));
let mut px: f64 = ((((gx as f32) + VegetationPlacement::R(hsh, 1u32)) as f64) * cell);
let mut pz: f64 = ((((gz as f32) + VegetationPlacement::R(hsh, 2u32)) as f64) * cell);
Candidate(x0, g, gn, z0, &gok, &gh, &gwl, &gflow, riparian, layer, &gwet, &gice, &gbar, &gsw, species, snow, trees, &weights, &res, px, pz, hsh, cellArea);
}
i += 1;
}
}
}
j += 1;
}
}
return res;

unreachable!()
}
/// VegetationPlacement.cs:293
#[inline]
pub unsafe fn Gauss(h: u32, k: u32) -> f32 {
let mut u1: f32 = m::maxf(VegetationPlacement::R(h, k), (1E-07f32));
let mut u2: f32 = VegetationPlacement::R(h, (k + 1u32));
return (((-2f32) * m::logf(u1)).sqrt() * m::cosf((6.2831855f32 * u2)));

unreachable!()
}
/// VegetationPlacement.cs:300
#[inline]
pub unsafe fn Poisson(h: u32, m_: f32) -> i32 {
let mut l: f32 = m::expf((-m_));
let mut p: f32 = 1f32;
let mut k: i32 = 0i32;
'l1: while k < 40i32 {
p *= VegetationPlacement::R(h, (50u32 + (k as u32)));
if p <= l {
break 'l1;
}
k += 1;
}
return k;

unreachable!()
}
/// VegetationPlacement.cs:314
pub unsafe fn Riparian(sp: &Ref<VegSpecies>, wc: i32, depth: f32, flow: f32, slope: f32, alt: f32, x: f64, z: f64) -> f32 {
let mut band: f32 = (1f32 - VegetationPlacement::Smooth(((*(*sp).MaxAltFrac.p()) - 0.06f32), ((*(*sp).MaxAltFrac.p()) + 0.04f32), alt));
's1: {
let __w1 = (*(*sp).Habitat.p());
if __w1 == 1i32 {
{
let mut shore: bool = ((wc < 4i32) || (depth < 0.45f32));
if (!shore) || (slope > (*(*sp).MaxSlope.p())) {
return 0f32;
}
let mut clump: f32 = VegetationPlacement::Smooth(0.3f32, 0.62f32, NoiseTextures::LatticeNoise(((x / 19f64) + 31f64), ((z / 19f64) + 7f64), 2i32, 1337u32));
return ((band * (1f32 - VegetationPlacement::Smooth(0.008f32, 0.025f32, flow))) * (0.15f32 + (0.85f32 * clump)));
}
} else if __w1 == 2i32 {
{
if ((wc < 4i32) || (depth < 0.3f32)) || (depth > 2.5f32) {
return 0f32;
}
let mut colony: f32 = VegetationPlacement::Smooth(0.48f32, 0.66f32, NoiseTextures::LatticeNoise(((x / 23f64) + 3f64), ((z / 23f64) + 61f64), 2i32, 1337u32));
return ((band * (1f32 - VegetationPlacement::Smooth(0.0015f32, 0.004f32, flow))) * colony);
}
} else {
{
if depth > 1.6f32 {
return 0f32;
}
let mut clump: f32 = VegetationPlacement::Smooth(0.25f32, 0.6f32, NoiseTextures::LatticeNoise(((x / 9f64) + 13f64), ((z / 9f64) + 29f64), 2i32, 1337u32));
return ((band * VegetationPlacement::Smooth(0.05f32, 0.12f32, flow)) * (0.2f32 + (0.8f32 * clump)));
}
}
}

unreachable!()
}
}
/// VegetationPlacement.cs:350
pub static VegetationPlacement_RealForests: F<bool> = F::new(false);
impl VegetationPlacement {
/// VegetationPlacement.cs:351
#[inline]
pub unsafe fn ForestReal(x: f64, z: f64, h: f32) -> f32 {
let mut big: f64 = ((VegetationPlacement::HashNoise(x, z, 2048f64, 32i32, 4211u32) * 0.6f64) + (VegetationPlacement::HashNoise((x + 700f64), (z + 300f64), 512f64, 128i32, 4217u32) * 0.4f64));
let mut raw: f64 = (((NoiseTextures::LatticeNoise((x / 128f64), (z / 128f64), 2i32, 1337u32) as f64) * 0.65f64) + ((NoiseTextures::LatticeNoise(((x / 32f64) + 17f64), ((z / 32f64) + 9f64), 2i32, 1337u32) as f64) * 0.35f64));
let mut n: f64 = ((0.8f64 * big) + (0.2f64 * raw));
let mut q: f64 = (1f64 / (1f64 + m::exp(((-(n - 0.498f64)) / 0.08f64))));
return VegetationPlacement::Smooth((-0.12f32), 0.06f32, (((VegetationPlacement::RealForestShare(h) as f64) - q) as f32));

unreachable!()
}
/// VegetationPlacement.cs:361
#[inline]
pub unsafe fn RealForestShare(h: f32) -> f32 {
#[inline]
unsafe fn R(h: f32, a: f32, b: f32) -> f32 {
m::clampf(((h - a) / (b - a)), 0f32, 1f32)
}
return (((((((((0.62f32 + (0.06f32 * R(h, 0f32, 50f32))) + (0.23f32 * R(h, 50f32, 175f32))) + (0.03f32 * R(h, 175f32, 375f32))) - (0.02f32 * R(h, 375f32, 625f32))) - (0.11f32 * R(h, 625f32, 875f32))) - (0.06f32 * R(h, 875f32, 1250f32))) - (0.25f32 * R(h, 1250f32, 1750f32))) - (0.42f32 * R(h, 1750f32, 2250f32))) - (0.08f32 * R(h, 2250f32, 2600f32)));

unreachable!()
}
/// VegetationPlacement.cs:369
#[inline]
pub unsafe fn HashNoise(x: f64, z: f64, cell: f64, period: i32, seed: u32) -> f64 {
let mut fx: f64 = (x / cell);
let mut fz: f64 = (z / cell);
let mut i0: f64 = fx.floor();
let mut j0: f64 = fz.floor();
let mut tx: f64 = (fx - i0);
let mut tz: f64 = (fz - j0);
tx = ((tx * tx) * (3f64 - (2f64 * tx)));
tz = ((tz * tz) * (3f64 - (2f64 * tz)));
let mut a0: i32 = ((((m::f64_i64(i0) % (period as i64)) + (period as i64)) % (period as i64)) as i32);
let mut b0: i32 = ((((m::f64_i64(j0) % (period as i64)) + (period as i64)) % (period as i64)) as i32);
let mut a1: i32 = ((a0 + 1i32) % period);
let mut b1: i32 = ((b0 + 1i32) % period);
#[inline]
unsafe fn V(seed: u32, a: i32, b: i32) -> f64 {
((NoiseTextures::Hash8((a as u32), (b as u32), seed) as f64) / 255f64)
}
let mut u: f64 = (V(seed, a0, b0) + ((V(seed, a1, b0) - V(seed, a0, b0)) * tx));
let mut w: f64 = (V(seed, a0, b1) + ((V(seed, a1, b1) - V(seed, a0, b1)) * tx));
return (u + ((w - u) * tz));

unreachable!()
}
}
/// VegetationPlacement.cs:386
pub static VegetationPlacement_Stands: F<bool> = F::new(false);
impl VegetationPlacement {
/// VegetationPlacement.cs:387
#[inline]
pub unsafe fn Stand(x: f64, z: f64) -> f32 {
(((VegetationPlacement::HashNoise((x + 310f64), (z + 190f64), 512f64, 128i32, 4241u32) * 0.65f64) + (VegetationPlacement::HashNoise((x + 90f64), (z + 470f64), 256f64, 256i32, 4243u32) * 0.35f64)) as f32)
}
/// VegetationPlacement.cs:389
#[inline]
pub unsafe fn StandBias(species: &Str, stand: f32) -> f32 {
(if (*species) == s!("pine") { (0.4f32 + (1.2f32 * stand)) } else { (if (*species) == s!("acer") { (1.6f32 - (1.2f32 * stand)) } else { 1f32 }) })
}
/// VegetationPlacement.cs:392
#[inline]
pub unsafe fn ForestMask(x: f64, z: f64) -> f32 {
let mut n: f32 = ((NoiseTextures::LatticeNoise((x / 128f64), (z / 128f64), 2i32, 1337u32) * 0.65f32) + (NoiseTextures::LatticeNoise(((x / 32f64) + 17f64), ((z / 32f64) + 9f64), 2i32, 1337u32) * 0.35f32));
return VegetationPlacement::Smooth(0.42f32, 0.62f32, n);

unreachable!()
}
/// VegetationPlacement.cs:400
#[inline]
pub unsafe fn Smooth(a: f32, b: f32, v: f32) -> f32 {
let mut t: f32 = m::clampf(((v - a) / (b - a)), 0f32, 1f32);
return ((t * t) * (3f32 - (2f32 * t)));

unreachable!()
}
/// VegetationPlacement.cs:406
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
/// VegetationPlacement.cs:416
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
