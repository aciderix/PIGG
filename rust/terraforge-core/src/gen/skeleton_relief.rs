//! Logic/SkeletonRelief.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// SkeletonRelief.cs:27
pub struct SkeletonRelief {
pub N: F<i32>,
pub H: F<Arr<f32>>,
pub CenterX: F<f64>,
pub CenterZ: F<f64>,
pub MaxHeight: F<f32>,
pub LandRadius: F<f64>,
pub AreaKm2: F<f64>,
pub Centres: F<i32>,
pub HeightTarget: F<f64>,
pub Removed: F<f64>,
pub Seconds: F<f64>,
pub Source: F<Str>,
pub Rugged: F<bool>,
pub HasCaldera: F<bool>,
pub CraterLake: F<bool>,
pub Spectacle: F<bool>,
pub ValleyLakeCount: F<i32>,
pub FromGameRelief: F<bool>,
pub GameLakeCount: F<i32>,
pub Piste: F<i32>,
pub QStepUsed: F<f64>,
pub Model: F<Ref<IslandModels_Model>>,
pub _hash: F<u64>,
pub Flows: F<i32>,
pub Cones: F<i32>,
pub OldRemoved: F<f64>,
pub YoungRemoved: F<f64>,
pub Timings: F<Str>,
pub ErodeSteps1: F<i32>,
pub ErodeSteps2: F<i32>,
pub FlowCalls: F<i32>,
pub FlowSeconds: F<f64>,
pub YoungTopX: F<f64>,
pub YoungTopZ: F<f64>,
}
impl Body for SkeletonRelief {
fn mark(&self, r: &mut Region) { self.H.mark(r); self.Source.mark(r); self.Model.mark(r); self.Timings.mark(r); }
}
impl SkeletonRelief {
pub unsafe fn make() -> Ref<SkeletonRelief> {
let __o: Ref<SkeletonRelief> = Ref::new(zero());
*__o.Source.p() = s!("");
*__o.QStepUsed.p() = 0.07f64;
*__o.Timings.p() = s!("");
__o
}
}

/// SkeletonRelief.cs:41
pub struct SkeletonRelief_Params {
pub RayonKm: F<f64>,
pub LoiA: F<f64>,
pub LoiB: F<f64>,
pub LoiSig: F<f64>,
pub P: F<f64>,
pub PenteSousMarineDeg: F<f64>,
pub BruitM: F<f64>,
pub Pas: F<i32>,
pub K: F<f64>,
pub M: F<f64>,
pub Durete: F<f64>,
pub D: F<f64>,
pub GrainM: F<f64>,
pub Plateaux: F<f64>,
pub MerBasseM: F<f64>,
pub Comblement: F<f64>,
pub ReculM: F<f64>,
pub CanalKm2: F<f64>,
pub PenteLimiteDeg: F<f64>,
pub Lateral: F<f64>,
pub LateralKm2: F<f64>,
pub Socle: F<f64>,
pub VieuxVolume: F<f64>,
pub JeuneVolume: F<f64>,
pub Permeable: F<f64>,
pub Coeur: F<f64>,
pub PenteDureDeg: F<f64>,
pub JeuneHauteur: F<f64>,
pub HauteurZMin: F<f64>,
pub HauteurZMax: F<f64>,
pub JeuneRayonMin: F<f64>,
pub JeuneRayonMax: F<f64>,
pub VieuxHauteurMin: F<f64>,
pub VieuxHauteurMax: F<f64>,
pub Coulees: F<f64>,
pub ConesScories: F<f64>,
pub Caldeira: F<f64>,
pub LacCratere: F<f64>,
pub Dechiquete: F<f64>,
pub LongueurMaxM: F<f64>,
pub CaldeiraProfMin: F<f64>,
pub CaldeiraProfMax: F<f64>,
pub CaldeiraParoiMinDeg: F<f64>,
pub CaldeiraParoiMaxDeg: F<f64>,
pub ConeInterieur: F<f64>,
pub ConePenteMinDeg: F<f64>,
pub ConePenteMaxDeg: F<f64>,
pub ConeRayonMinM: F<f64>,
pub ConeRayonMaxM: F<f64>,
pub Spectacle: F<bool>,
pub MaarPenteMaxDeg: F<f64>,
pub JeuPart: F<f64>,
pub JeuCote: F<f64>,
pub JeuGrossier: F<f64>,
pub JeuBruit: F<f64>,
pub JeuMer: F<f64>,
pub JeuLacKm2: F<f64>,
pub JeuLacM: F<f64>,
pub JeuLacMaxM: F<f64>,
pub JeuRebord: F<f64>,
pub JeuBas: F<f64>,
pub JeuSommet: F<f64>,
pub JeuTasser: F<f64>,
pub JeuEntaille: F<f64>,
pub JeuFlancVarDeg: F<f64>,
pub JeuSoulever: F<f64>,
pub JeuOriente: F<f64>,
pub JeuOrienteM: F<f64>,
pub JeuCreteNette: F<f64>,
}
impl Body for SkeletonRelief_Params {
fn mark(&self, r: &mut Region) { }
}
impl SkeletonRelief_Params {
pub unsafe fn make() -> Ref<SkeletonRelief_Params> {
let __o: Ref<SkeletonRelief_Params> = Ref::new(zero());
*__o.RayonKm.p() = 18.5f64;
*__o.LoiA.p() = 3.7408f64;
*__o.LoiB.p() = 0.5206f64;
*__o.LoiSig.p() = 0.4663f64;
*__o.P.p() = 0.9562f64;
*__o.PenteSousMarineDeg.p() = 10f64;
*__o.BruitM.p() = 21.7f64;
*__o.Pas.p() = 500i32;
*__o.K.p() = 0.00071f64;
*__o.M.p() = 0.421f64;
*__o.Durete.p() = 0.8347f64;
*__o.D.p() = 0.0229f64;
*__o.GrainM.p() = 5.0879f64;
*__o.Plateaux.p() = 0.4208f64;
*__o.MerBasseM.p() = 30.3f64;
*__o.Comblement.p() = 0.55f64;
*__o.ReculM.p() = 245.9f64;
*__o.CanalKm2.p() = 0.08f64;
*__o.PenteLimiteDeg.p() = 32.8f64;
*__o.Lateral.p() = 0.0062f64;
*__o.LateralKm2.p() = 0.5f64;
*__o.Socle.p() = 0.4f64;
*__o.VieuxVolume.p() = 0.2185f64;
*__o.JeuneVolume.p() = 0.0386f64;
*__o.Permeable.p() = 0.2825f64;
*__o.Coeur.p() = 2.635f64;
*__o.PenteDureDeg.p() = 51.47f64;
*__o.JeuneHauteur.p() = 1f64;
*__o.HauteurZMin.p() = 0.674f64;
*__o.HauteurZMax.p() = 1.645f64;
*__o.JeuneRayonMin.p() = 1f64;
*__o.JeuneRayonMax.p() = 1.6f64;
*__o.VieuxHauteurMin.p() = 0.75f64;
*__o.VieuxHauteurMax.p() = 1f64;
*__o.Coulees.p() = 1f64;
*__o.ConesScories.p() = 1f64;
*__o.Caldeira.p() = 0.7f64;
*__o.LacCratere.p() = 1f64;
*__o.LongueurMaxM.p() = 76000f64;
*__o.CaldeiraProfMin.p() = 0.05f64;
*__o.CaldeiraProfMax.p() = 0.1f64;
*__o.CaldeiraParoiMinDeg.p() = 42f64;
*__o.CaldeiraParoiMaxDeg.p() = 52f64;
*__o.ConeInterieur.p() = 0.65f64;
*__o.ConePenteMinDeg.p() = 25f64;
*__o.ConePenteMaxDeg.p() = 31f64;
*__o.ConeRayonMinM.p() = 1200f64;
*__o.ConeRayonMaxM.p() = 2200f64;
*__o.MaarPenteMaxDeg.p() = 8f64;
*__o.JeuPart.p() = 0.3f64;
*__o.JeuGrossier.p() = 0.5f64;
*__o.JeuBruit.p() = 1f64;
*__o.JeuLacKm2.p() = 0.4f64;
*__o.JeuLacM.p() = 6f64;
*__o.JeuLacMaxM.p() = 1500f64;
*__o.JeuBas.p() = 0.35f64;
*__o.JeuSommet.p() = 1f64;
*__o.JeuTasser.p() = 1f64;
*__o.JeuOrienteM.p() = 900f64;
__o
}
}

impl SkeletonRelief {
/// SkeletonRelief.cs:164
#[inline]
pub unsafe fn get_ContentHash(this: &SkeletonRelief) -> u64 {
if (*this._hash.p()) != 0u64 {
return (*this._hash.p());
}
let mut x: u64 = 1469598103934665603u64;
{
let mut i: i32 = 0i32;
'l1: while i < (*this.H.p()).Length() {
x = ((x ^ (((*(*this.H.p()).at(i)).to_bits() as i32) as u64)) * 1099511628211u64);
i += 7i32;
}
}
return { let __v2 = (x | 1u64); (*this._hash.p()) = __v2; __v2 };

unreachable!()
}
/// SkeletonRelief.cs:184
#[inline]
pub unsafe fn new(n: i32, h: &Arr<f32>) -> Ref<SkeletonRelief> {
let __made: Ref<SkeletonRelief> = SkeletonRelief::make();
let this: &SkeletonRelief = &*__made;
(*this.N.p()) = n;
put_in(&raw mut (*this.H.p()), shared_in(this), (*h).clone());
__made
}
/// SkeletonRelief.cs:190
pub unsafe fn Sample(this: &SkeletonRelief, x: f64, z: f64) -> f32 {
let mut half: f64 = ((((*this.N.p()) as f64) * 60f64) * 0.5f64);
let mut fc: f64 = ((((x - (*this.CenterX.p())) + half) / 60f64) - 0.5f64);
let mut fr: f64 = (((((*this.CenterZ.p()) + half) - z) / 60f64) - 0.5f64);
if !((((fc >= 1f64) && (fr >= 1f64)) && (fc < (((*this.N.p()) - 2i32) as f64))) && (fr < (((*this.N.p()) - 2i32) as f64))) {
return (-10000f32);
}
let mut c: i32 = m::f64_i32(fc);
let mut r: i32 = m::f64_i32(fr);
let mut tx: f32 = ((fc - (c as f64)) as f32);
let mut tz: f32 = ((fr - (r as f64)) as f32);
let mut x2: f32 = (tx * tx);
let mut x3: f32 = (x2 * tx);
let mut z2: f32 = (tz * tz);
let mut z3: f32 = (z2 * tz);
let mut a0: f32 = (0.5f32 * (((-x3) + (2f32 * x2)) - tx));
let mut a1: f32 = (0.5f32 * (((3f32 * x3) - (5f32 * x2)) + 2f32));
let mut a2: f32 = (0.5f32 * ((((-3f32) * x3) + (4f32 * x2)) + tx));
let mut a3: f32 = (0.5f32 * (x3 - x2));
let mut b0: f32 = (0.5f32 * (((-z3) + (2f32 * z2)) - tz));
let mut b1: f32 = (0.5f32 * (((3f32 * z3) - (5f32 * z2)) + 2f32));
let mut b2: f32 = (0.5f32 * ((((-3f32) * z3) + (4f32 * z2)) + tz));
let mut b3: f32 = (0.5f32 * (z3 - z2));
let mut h: Arr<f32> = (*this.H.p()).clone();
let mut k: i32 = ((((r - 1i32) * (*this.N.p())) + c) - 1i32);
let mut s0: f32 = ((((a0 * (*h.at(k))) + (a1 * (*h.at((k + 1i32))))) + (a2 * (*h.at((k + 2i32))))) + (a3 * (*h.at((k + 3i32)))));
k += (*this.N.p());
let mut s1: f32 = ((((a0 * (*h.at(k))) + (a1 * (*h.at((k + 1i32))))) + (a2 * (*h.at((k + 2i32))))) + (a3 * (*h.at((k + 3i32)))));
k += (*this.N.p());
let mut s2: f32 = ((((a0 * (*h.at(k))) + (a1 * (*h.at((k + 1i32))))) + (a2 * (*h.at((k + 2i32))))) + (a3 * (*h.at((k + 3i32)))));
k += (*this.N.p());
let mut s3: f32 = ((((a0 * (*h.at(k))) + (a1 * (*h.at((k + 1i32))))) + (a2 * (*h.at((k + 2i32))))) + (a3 * (*h.at((k + 3i32)))));
let mut v: f32 = ((((b0 * s0) + (b1 * s1)) + (b2 * s2)) + (b3 * s3));
let mut k0: i32 = ((r * (*this.N.p())) + c);
let mut lo: f32 = m::minf(m::minf((*h.at(k0)), (*h.at((k0 + 1i32)))), m::minf((*h.at((k0 + (*this.N.p())))), (*h.at(((k0 + (*this.N.p())) + 1i32)))));
return (if v < lo { lo } else { v });

unreachable!()
}
}
/// SkeletonRelief.cs:218
pub static SkeletonRelief_CacheDir: F<Str> = F::new(Str::NULL);
/// SkeletonRelief.cs:222
pub static SkeletonRelief_Progress: F<f32> = F::new(0.0);
/// SkeletonRelief.cs:223
pub static SkeletonRelief_LastStats: Lazy<Str> = Lazy::new(|| unsafe { s!("") });
/// SkeletonRelief.cs:226
pub static SkeletonRelief_Stages: F<Dl<dyn Fn(&Str, &Arr<f64>, i32)>> = F::new(Dl::NULL);
/// SkeletonRelief.cs:228
pub static SkeletonRelief_Gate: Lazy<Object> = Lazy::new(|| unsafe { ObjectV::new() });
/// SkeletonRelief.cs:229
pub static SkeletonRelief__key: F<Str> = F::new(Str::NULL);
impl SkeletonRelief {
/// SkeletonRelief.cs:233
#[inline]
pub unsafe fn KeyFor(seedX: f32, seedZ: f32) -> Str {
SkeletonRelief::KeyFor_2(seedX, seedZ, (*GenExperiments_Decoupe.p()), (*GenExperiments_Spectacle.p()), (*GenExperiments_JeuReel.p()), (*GenExperiments_Piste.p()))
}
/// SkeletonRelief.cs:234
#[inline]
pub unsafe fn KeyFor_2(seedX: f32, seedZ: f32, rugged: bool, spectacle: bool, jeuReel: bool, piste: i32) -> Str {
{ let mut __s = String::new(); Fmt::fmt_(&({ let mut __s = String::new(); __s.push_str("relief_"); Fmt::fmt_(&m::f32_i32(seedX), "", &mut __s); __s.push_str("-"); Fmt::fmt_(&m::f32_i32(seedZ), "", &mut __s); __s.push_str("_v"); Fmt::fmt_(&6i32, "", &mut __s);  Str::new(&__s) }), "", &mut __s); Fmt::fmt_(&(if piste >= 2i32 { { let mut __s = String::new(); __s.push_str("_"); Fmt::fmt_(&GenExperiments::PisteTag(piste), "", &mut __s); Str::new(&__s) } } else { (if jeuReel { s!("_jeureel") } else { { let mut __s = String::new(); Fmt::fmt_(&(if rugged { s!("_decoupe") } else { s!("") }), "", &mut __s); Fmt::fmt_(&(if spectacle { s!("_spectacle") } else { s!("") }), "", &mut __s); Str::new(&__s) } }) }), "", &mut __s); Str::new(&__s) }
}
/// SkeletonRelief.cs:274
#[inline]
pub unsafe fn Report(key: &Str, progress: f32, stats: &Str) {
{
let __g = lock_ref(&(*SkeletonRelief_Gate.p()));
if (*SkeletonRelief__key.p()) != (*key) {
return;
}
(*SkeletonRelief_Progress.p()) = progress;
if !((*stats).is_null()) {
SkeletonRelief_LastStats.put((*stats).clone());
}
}
}
}
/// SkeletonRelief.cs:285
pub static SkeletonRelief_LastError: F<Str> = F::new(Str::NULL);
impl SkeletonRelief {
/// SkeletonRelief.cs:303
#[inline]
pub unsafe fn SeedOf(seedX: f32, seedZ: f32) -> u64 {
let mut s_: u64 = ((6840152120902025217u64 ^ (((m::f32_i32(seedX) as u32) as u64) << 32i32)) ^ ((m::f32_i32(seedZ) as u32) as u64));
return SkeletonRelief::SplitMix((&raw const s_).cast_mut());

unreachable!()
}
/// SkeletonRelief.cs:310
#[inline]
pub unsafe fn ModelFor(seedX: f32, seedZ: f32) -> Ref<IslandModels_Model> {
IslandModels::Draw(SkeletonRelief::SeedOf(seedX, seedZ))
}
/// SkeletonRelief.cs:317
#[inline]
pub unsafe fn MotherHeight(P: &Ref<SkeletonRelief_Params>, u01: f64) -> f64 {
let mut med: f64 = ((*(*P).LoiA.p()) + ((*(*P).LoiB.p()) * m::log(((3.141592653589793f64 * (*(*P).RayonKm.p())) * (*(*P).RayonKm.p())))));
let mut z: f64 = ((*(*P).HauteurZMin.p()) + (((*(*P).HauteurZMax.p()) - (*(*P).HauteurZMin.p())) * u01));
return m::clampd(m::exp((med + ((*(*P).LoiSig.p()) * z))), 500f64, 3800f64);

unreachable!()
}
/// SkeletonRelief.cs:332
pub unsafe fn LoadOrMake(key: &Str, seedX: f32, seedZ: f32, bundled: &Arr<u8>, rugged: bool, spectacle: bool, mut jeuReel: bool, piste: i32) -> Ref<SkeletonRelief> {
if piste >= 2i32 {
jeuReel = false;
}
let mut file: Str = { let mut __s = String::new(); Fmt::fmt_(&(*key), "", &mut __s); __s.push_str(".bin"); Str::new(&__s) };
let mut other: Str = zero::<Str>();
if { let __m1 = terraforge_rt::par::GetEnvironmentVariable(&s!("TD_RELIEF_FICHIER")); (!__m1.is_null() && ((__m1.Length()) > 0i32) && { other = __m1.clone(); true }) } && terraforge_rt::io::file::Exists(&other) {
let mut r: Ref<SkeletonRelief> = SkeletonRelief::Decode(&terraforge_rt::io::file::ReadAllBytes(&other));
if !(r.is_null()) {
put_in(&raw mut (*r.Source.p()), r.is_shared(), { let mut __s = String::new(); __s.push_str("fichier "); Fmt::fmt_(&terraforge_rt::io::file::GetFileName(&other), "", &mut __s); Str::new(&__s) });
SkeletonRelief::Report(key, 1f32, &SkeletonRelief::Stats(&*r));
return r;
}
}
let mut model: Ref<IslandModels_Model> = (if jeuReel || (piste == 2i32) { IslandModels::Find(&s!("tahiti")) } else { (if piste == 3i32 { zero::<Ref<IslandModels_Model>>() } else { SkeletonRelief::ModelFor(seedX, seedZ) }) });
{
let mut __ret2: Ref<SkeletonRelief> = zero();
match terraforge_rt::par::try_(|| -> i32 {
let mut r: Ref<SkeletonRelief> = (if !((*bundled).is_null()) { SkeletonRelief::Decode(bundled) } else { zero::<Ref<SkeletonRelief>>() });
if !(r.is_null()) {
put_in(&raw mut (*r.Source.p()), r.is_shared(), s!("jeu"));
put_in(&raw mut (*r.Model.p()), r.is_shared(), model.clone());
(*r.Spectacle.p()) = spectacle;
(*r.FromGameRelief.p()) = (jeuReel || (piste >= 2i32));
(*r.Piste.p()) = piste;
SkeletonRelief::Report(key, 1f32, &SkeletonRelief::Stats(&*r));
{ __ret2 = r.clone(); return 1i32; };
}

0i32
}) {
Ok(0i32) => {}
Ok(1i32) => { return __ret2; }
Ok(_) => unreachable!(),
Err(__e) => {
{
}
}
}
}
{
let mut __ret3: Ref<SkeletonRelief> = zero();
match terraforge_rt::par::try_(|| -> i32 {
if (!((*SkeletonRelief_CacheDir.p()).is_null())) && terraforge_rt::io::file::Exists(&terraforge_rt::io::file::Combine(&((*SkeletonRelief_CacheDir.p()).clone()), &file)) {
let mut r: Ref<SkeletonRelief> = SkeletonRelief::Decode(&terraforge_rt::io::file::ReadAllBytes(&terraforge_rt::io::file::Combine(&((*SkeletonRelief_CacheDir.p()).clone()), &file)));
if !(r.is_null()) {
put_in(&raw mut (*r.Source.p()), r.is_shared(), s!("disque"));
put_in(&raw mut (*r.Model.p()), r.is_shared(), model.clone());
(*r.Spectacle.p()) = spectacle;
(*r.FromGameRelief.p()) = (jeuReel || (piste >= 2i32));
(*r.Piste.p()) = piste;
SkeletonRelief::Report(key, 1f32, &SkeletonRelief::Stats(&*r));
{ __ret3 = r.clone(); return 1i32; };
}
}

0i32
}) {
Ok(0i32) => {}
Ok(1i32) => { return __ret3; }
Ok(_) => unreachable!(),
Err(__e) => {
{
}
}
}
}
let mut made: Ref<SkeletonRelief> = (if piste == 3i32 { SkeletonRelief::MakeOriented(seedX, seedZ, &({ let key = (*key).clone(); Dl::<dyn Fn(f32)>::new(std::sync::Arc::new(move |p: f32| { SkeletonRelief::Report(&key, p, &(zero::<Str>()));
 })) })) } else { (if piste == 2i32 { SkeletonRelief::MakeFromGame(seedX, seedZ, &({ let key = (*key).clone(); Dl::<dyn Fn(f32)>::new(std::sync::Arc::new(move |p: f32| { SkeletonRelief::Report(&key, p, &(zero::<Str>()));
 })) }), &(*SkeletonRelief_Drained.p())) } else { (if jeuReel { SkeletonRelief::MakeFromGame(seedX, seedZ, &({ let key = (*key).clone(); Dl::<dyn Fn(f32)>::new(std::sync::Arc::new(move |p: f32| { SkeletonRelief::Report(&key, p, &(zero::<Str>()));
 })) }), &(zero::<Dl<dyn Fn(&Ref<SkeletonRelief_Params>)>>())) } else { SkeletonRelief::MakeForWorld(seedX, seedZ, &({ let key = (*key).clone(); Dl::<dyn Fn(f32)>::new(std::sync::Arc::new(move |p: f32| { SkeletonRelief::Report(&key, p, &(zero::<Str>()));
 })) }), &(zero::<Dl<dyn Fn(&Ref<SkeletonRelief_Params>)>>()), Nullable::some(rugged), &(zero::<Ref<IslandModels_Model>>()), Nullable::some(spectacle)) }) }) });
(*made.Piste.p()) = piste;
SkeletonRelief::Report(key, (*SkeletonRelief_Progress.p()), &SkeletonRelief::Stats(&*made));
if !((*SkeletonRelief_CacheDir.p()).is_null()) {
{
let mut __ret4: Ref<SkeletonRelief> = zero();
match terraforge_rt::par::try_(|| -> i32 {
terraforge_rt::io::file::CreateDirectory(&((*SkeletonRelief_CacheDir.p()).clone()));
let mut tmp: Str = terraforge_rt::io::file::Combine(&((*SkeletonRelief_CacheDir.p()).clone()), &({ let mut __s = String::new(); Fmt::fmt_(&file, "", &mut __s); __s.push_str(".tmp"); Str::new(&__s) }));
terraforge_rt::io::file::WriteAllBytes(&tmp, &SkeletonRelief::Encode(&*made));
terraforge_rt::io::file::Move(&tmp, &terraforge_rt::io::file::Combine(&((*SkeletonRelief_CacheDir.p()).clone()), &file), true);

0i32
}) {
Ok(0i32) => {}
Ok(1i32) => { return __ret4; }
Ok(_) => unreachable!(),
Err(__e) => {
{
}
}
}
}
}
SkeletonRelief::Report(key, 1f32, &(zero::<Str>()));
return made;

unreachable!()
}
/// SkeletonRelief.cs:388
pub unsafe fn MakeForWorld(seedX: f32, seedZ: f32, progress: &Dl<dyn Fn(f32)>, tweak: &Dl<dyn Fn(&Ref<SkeletonRelief_Params>)>, rugged: Nullable<bool>, model_: &Ref<IslandModels_Model>, spectacle: Nullable<bool>) -> Ref<SkeletonRelief> {
let mut model: Ref<IslandModels_Model> = model_.clone();
let mut seed: u64 = SkeletonRelief::SeedOf(seedX, seedZ);
let mut P: Ref<SkeletonRelief_Params> = { let mut __o1 = SkeletonRelief_Params::make(); (*__o1.Dechiquete.p()) = (if { let __c2 = rugged; if __c2.has { __c2.v } else { (*GenExperiments_Decoupe.p()) } } { 1f64 } else { 0f64 });(*__o1.Spectacle.p()) = { let __c3 = spectacle; if __c3.has { __c3.v } else { (*GenExperiments_Spectacle.p()) } };__o1 };
if model.is_null() { model = (if ((*tweak).is_null()) { IslandModels::Draw(seed) } else { zero::<Ref<IslandModels_Model>>() }); }
if !(model.is_null()) {
IslandModels::Apply(&model, &P, seed);
}
{ let __q4 = (*tweak).clone(); if !__q4.is_null() { (__q4.f())(&P); } };
let mut hs: u64 = (seed ^ 11936045730314339105u64);
let mut u: f64 = (((SkeletonRelief::SplitMix((&raw const hs).cast_mut()) >> 11i32) as f64) * 1.1102230246251565E-16f64);
let mut made: Ref<SkeletonRelief> = SkeletonRelief::Generate(seed, &P, SkeletonRelief::MotherHeight(&P, u), progress);
put_in(&raw mut (*made.Source.p()), made.is_shared(), s!("fait"));
put_in(&raw mut (*made.Model.p()), made.is_shared(), model.clone());
return made;

unreachable!()
}
/// SkeletonRelief.cs:414
pub unsafe fn MakeFromGame(seedX: f32, seedZ: f32, progress: &Dl<dyn Fn(f32)>, tweak: &Dl<dyn Fn(&Ref<SkeletonRelief_Params>)>) -> Ref<SkeletonRelief> {
let mut seed: u64 = SkeletonRelief::SeedOf(seedX, seedZ);
let mut P: Ref<SkeletonRelief_Params> = SkeletonRelief_Params::make();
let mut model: Ref<IslandModels_Model> = IslandModels::Find(&s!("tahiti"));
if !(model.is_null()) {
IslandModels::Apply(&model, &P, seed);
}
{ let __q1 = (*tweak).clone(); if !__q1.is_null() { (__q1.f())(&P); } };
crate::hand::SkeletonRelief_ApplyProbeSettings(&P);
let mut cx: f64 = zero::<f64>();
let mut cz: f64 = zero::<f64>();
let mut half: f64 = zero::<f64>();
let mut game: Dl<dyn Fn(f64, f64) -> f32> = TerrainSampler::StartGameRelief((*P.JeuGrossier.p()), (&raw const cx).cast_mut(), (&raw const cz).cast_mut(), (&raw const half).cast_mut());
if (game.is_null()) {
terraforge_rt::par::rethrow(Exception { kind: "InvalidOperationException", message: s!("pas d'Île Mère du jeu à cette échelle").or_empty().to_string() });
}
let mut baseFn: Dl<dyn Fn(f64, f64) -> f32> = (if (*P.JeuOriente.p()) > 0f64 { TerrainSampler::StartGameRelief(0f64, (&mut zero::<f64>() as *mut _), (&mut zero::<f64>() as *mut _), (&mut zero::<f64>() as *mut _)) } else { zero::<Dl<dyn Fn(f64, f64) -> f32>>() });
let mut made: Ref<SkeletonRelief> = SkeletonRelief::FromGame(seed, &game, cx, cz, half, &P, progress, &baseFn);
put_in(&raw mut (*made.Source.p()), made.is_shared(), s!("fait"));
put_in(&raw mut (*made.Model.p()), made.is_shared(), model.clone());
return made;

unreachable!()
}
}
/// SkeletonRelief.cs:437
pub static SkeletonRelief_Drained: Lazy<Dl<dyn Fn(&Ref<SkeletonRelief_Params>)>> = Lazy::new(|| unsafe { { Dl::<dyn Fn(&Ref<SkeletonRelief_Params>)>::new(std::sync::Arc::new(move |P: &Ref<SkeletonRelief_Params>| { (*(*P).JeuGrossier.p()) = 1f64;
(*(*P).JeuBruit.p()) = 0f64;
(*(*P).JeuPart.p()) = 0.08f64;
(*(*P).JeuBas.p()) = 1f64;
(*(*P).GrainM.p()) = 0f64;
(*(*P).JeuSommet.p()) = 1f64;
(*(*P).JeuCote.p()) = 0f64;
(*(*P).JeuTasser.p()) = 0f64;
(*(*P).JeuEntaille.p()) = 1f64;
(*(*P).JeuSoulever.p()) = 1f64;
(*(*P).JeuOriente.p()) = 1f64;
(*(*P).JeuOrienteM.p()) = 900f64;
(*(*P).JeuCreteNette.p()) = 1f64;
 })) } });
impl SkeletonRelief {
/// SkeletonRelief.cs:446
#[inline]
pub unsafe fn MakeOriented(seedX: f32, seedZ: f32, progress: &Dl<dyn Fn(f32)>) -> Ref<SkeletonRelief> {
let mut seed: u64 = SkeletonRelief::SeedOf(seedX, seedZ);
let mut cx: f64 = zero::<f64>();
let mut cz: f64 = zero::<f64>();
let mut half: f64 = zero::<f64>();
let mut baseFn: Dl<dyn Fn(f64, f64) -> f32> = TerrainSampler::StartGameRelief(0f64, (&raw const cx).cast_mut(), (&raw const cz).cast_mut(), (&raw const half).cast_mut());
let mut fullFn: Dl<dyn Fn(f64, f64) -> f32> = TerrainSampler::StartGameRelief(1f64, (&mut zero::<f64>() as *mut _), (&mut zero::<f64>() as *mut _), (&mut zero::<f64>() as *mut _));
if ((baseFn.is_null())) || ((fullFn.is_null())) {
terraforge_rt::par::rethrow(Exception { kind: "InvalidOperationException", message: s!("pas d'Île Mère du jeu à cette échelle").or_empty().to_string() });
}
let mut made: Ref<SkeletonRelief> = SkeletonRelief::FromGameOriented(seed, &baseFn, &fullFn, cx, cz, half, progress);
put_in(&raw mut (*made.Source.p()), made.is_shared(), s!("fait"));
return made;

unreachable!()
}
/// SkeletonRelief.cs:466
pub unsafe fn FromGameOriented(seed: u64, baseFn: &Dl<dyn Fn(f64, f64) -> f32>, fullFn: &Dl<dyn Fn(f64, f64) -> f32>, cx: f64, cz: f64, halfM: f64, progress: &Dl<dyn Fn(f32)>) -> Ref<SkeletonRelief> {
let mut sw: Stopwatch = StopwatchV::StartNew();
let mut rng: Ref<SkeletonRelief_Rng> = SkeletonRelief_Rng::new((seed ^ 1017276872506998794u64));
let mut n: i32 = ((m::f64_i32((m::mind((2f64 * halfM), 96000f64) / 60f64)) / 2i32) * 2i32);
let mut N: i32 = (n * n);
let mut b: Arr<f64> = Arr::<f64>::new(N);
let mut co: Arr<f64> = Arr::<f64>::new(N);
let mut land: Arr<bool> = Arr::<bool>::new(N);
parallel_for(0i32, n, 0, |r: i32| { {
let mut k: i32 = (r * n);
let mut e: i32 = (k + n);
'l1: while k < e {
{
let mut x: f64 = (cx + SkeletonRelief::CellX(k, n));
let mut z: f64 = (cz + SkeletonRelief::CellZ(k, n));
let mut hb: f64 = ((((*baseFn).f())(x, z)) as f64);
let mut hf: f64 = ((((*fullFn).f())(x, z)) as f64);
(*b.at(k)) = hb;
(*co.at(k)) = (hf - hb);
(*land.at(k)) = (hf > 0f64);
}
k += 1;
}
}
 });
{ let __q2 = (*progress).clone(); if !__q2.is_null() { (__q2.f())(0.25f32); } };
let mut sb: Arr<f64> = b.Clone_();
SkeletonRelief::GaussReflect(&sb, n, 10f64);
let mut vx: Arr<f32> = Arr::<f32>::new(N);
let mut vy: Arr<f32> = Arr::<f32>::new(N);
parallel_for(1i32, (n - 1i32), 0, |r: i32| { {
let mut c: i32 = 1i32;
'l3: while c < (n - 1i32) {
{
let mut k: i32 = ((r * n) + c);
let mut gx: f64 = (0.5f64 * ((*sb.at((k + 1i32))) - (*sb.at((k - 1i32)))));
let mut gy: f64 = (0.5f64 * ((*sb.at((k + n))) - (*sb.at((k - n)))));
let mut g: f64 = (((gx * gx) + (gy * gy)).sqrt() + 1E-09f64);
(*vx.at(k)) = (((-gx) / g) as f32);
(*vy.at(k)) = (((-gy) / g) as f32);
}
c += 1;
}
}
 });
sb = zero::<Arr<f64>>();
let mut mean: Arr<f64> = co.Clone_();
SkeletonRelief::GaussReflect(&mean, n, 25f64);
let mut sq: Arr<f64> = Arr::<f64>::new(N);
{
let mut k: i32 = 0i32;
'l4: while k < N {
(*sq.at(k)) = ((*co.at(k)) * (*co.at(k)));
k += 1;
}
}
SkeletonRelief::GaussReflect(&sq, n, 25f64);
let mut amp: Arr<f64> = Arr::<f64>::new(N);
{
let mut k: i32 = 0i32;
'l5: while k < N {
(*amp.at(k)) = m::maxd(((*sq.at(k)) - ((*mean.at(k)) * (*mean.at(k)))), 0f64).sqrt();
k += 1;
}
}
sq = zero::<Arr<f64>>();
co = zero::<Arr<f64>>();
{ let __q6 = (*progress).clone(); if !__q6.is_null() { (__q6.f())(0.35f32); } };
let mut sum: Arr<f64> = Arr::<f64>::new(N);
let mut octaves: Arr<(f64, f64, f64)> = Arr::<(f64, f64, f64)>::of([(500f64, 3000f64, 0.6f64), (220f64, 1200f64, 0.3f64), (110f64, 500f64, 0.1f64)]);
let mut o: i32 = 0i32;
{
let __a7 = &octaves;
let __n7 = __a7.Length();
let mut __i7 = 0i32;
'l7: while __i7 < __n7 {
let __x7 = __a7.ptr().add(__i7 as usize);
__i7 += 1;
let mut across: f64 = (*__x7).0;
let mut length: f64 = (*__x7).1;
let mut w: f64 = (*__x7).2;

let mut wn: Arr<f64> = Arr::<f64>::new(N);
{
let mut k: i32 = 0i32;
'l8: while k < N {
{
{ let __a9 = &wn; let __a9i = k; let __a9v = SkeletonRelief_Rng::Normal(&*rng, 0f64, 1f64); *__a9.at(__a9i) = __a9v; }
}
k += 1;
}
}
SkeletonRelief::GaussReflect(&wn, n, ((across / 60f64) / 2f64));
SkeletonRelief::Standardise(&wn);
let mut s_: Arr<f64> = SkeletonRelief::Lic(&wn, &vx, &vy, n, m::f64_i32(((length / 60f64) / 2f64)));
SkeletonRelief::Standardise(&s_);
{
let mut k: i32 = 0i32;
'l10: while k < N {
{
let mut t: f64 = (1f64 - m::absd(m::tanh((0.8f64 * (*s_.at(k))))));
(*s_.at(k)) = (t * t);
}
k += 1;
}
}
SkeletonRelief::Standardise(&s_);
{
let mut k: i32 = 0i32;
'l11: while k < N {
(*sum.at(k)) += w * (*s_.at(k));
k += 1;
}
}
{ let __q12 = (*progress).clone(); if !__q12.is_null() { (__q12.f())((0.35f32 + ((0.55f32 * (({ o += 1; o }) as f32)) / ((octaves.Length()) as f32)))); } };
}
}
SkeletonRelief::Standardise(&sum);
let mut h: Arr<f64> = Arr::<f64>::new(N);
let mut top: f64 = 0f64;
let mut top0: f64 = 0f64;
{
let mut k: i32 = 0i32;
'l14: while k < N {
(*h.at(k)) = (if (*land.at(k)) { m::maxd((((*b.at(k)) + (*mean.at(k))) + ((*amp.at(k)) * (*sum.at(k)))), 0.5f64) } else { (*b.at(k)) });
top = m::maxd(top, (*h.at(k)));
top0 = m::maxd(top0, ((*b.at(k)) + (*mean.at(k))));
k += 1;
}
}
let mut qs: f64 = (if top > 4177.450000000001f64 { 0.1f64 } else { 0.07f64 });
let mut hf2: Arr<f32> = Arr::<f32>::new(N);
{
let mut k: i32 = 0i32;
'l15: while k < N {
(*hf2.at(k)) = SkeletonRelief::Quantize_2((*h.at(k)), qs);
k += 1;
}
}
let mut rel: Ref<SkeletonRelief> = { let mut __o16 = SkeletonRelief::new(n, &hf2); (*__o16.Centres.p()) = 1i32;(*__o16.HeightTarget.p()) = top0;(*__o16.FromGameRelief.p()) = true;(*__o16.QStepUsed.p()) = qs;(*__o16.Piste.p()) = 3i32;__o16 };
SkeletonRelief::Measure(&*rel);
(*rel.Seconds.p()) = (sw.Elapsed()).TotalSeconds();
{ let __q17 = (*progress).clone(); if !__q17.is_null() { (__q17.f())(1f32); } };
return rel;

unreachable!()
}
/// SkeletonRelief.cs:560
pub unsafe fn OrientDetail(h: &Arr<f64>, baseFn: &Dl<dyn Fn(f64, f64) -> f32>, cx: f64, cz: f64, n: i32, P: &Ref<SkeletonRelief_Params>, protect: &Arr<bool>) {
let mut N: i32 = (n * n);
let mut b: Arr<f64> = Arr::<f64>::new(N);
parallel_for(0i32, n, 0, |r: i32| { {
let mut k: i32 = (r * n);
let mut e: i32 = (k + n);
'l1: while k < e {
{
{ let __a2 = &b; let __a2i = k; let __a2v = ((((*baseFn).f())((cx + SkeletonRelief::CellX(k, n)), (cz + SkeletonRelief::CellZ(k, n)))) as f64); *__a2.at(__a2i) = __a2v; }
}
k += 1;
}
}
 });
let mut d: Arr<f64> = Arr::<f64>::new(N);
{
let mut k: i32 = 0i32;
'l3: while k < N {
(*d.at(k)) = (if ((*(*h).at(k)) > 0f64) && ((*b.at(k)) > 0f64) { ((*(*h).at(k)) - (*b.at(k))) } else { 0f64 });
k += 1;
}
}
let mut sb: Arr<f64> = b.Clone_();
SkeletonRelief::GaussReflect(&sb, n, 10f64);
let mut vx: Arr<f32> = Arr::<f32>::new(N);
let mut vy: Arr<f32> = Arr::<f32>::new(N);
let mut gs: Arr<f32> = Arr::<f32>::new(N);
parallel_for(1i32, (n - 1i32), 0, |r: i32| { {
let mut c: i32 = 1i32;
'l4: while c < (n - 1i32) {
{
let mut k: i32 = ((r * n) + c);
let mut gx: f64 = (0.5f64 * ((*sb.at((k + 1i32))) - (*sb.at((k - 1i32)))));
let mut gy: f64 = (0.5f64 * ((*sb.at((k + n))) - (*sb.at((k - n)))));
let mut g: f64 = ((gx * gx) + (gy * gy)).sqrt();
(*gs.at(k)) = ((g / 60f64) as f32);
if g > 1E-09f64 {
(*vx.at(k)) = (((-gx) / g) as f32);
(*vy.at(k)) = (((-gy) / g) as f32);
}
}
c += 1;
}
}
 });
sb = zero::<Arr<f64>>();
let mut dl: Arr<f64> = SkeletonRelief::Lic(&d, &vx, &vy, n, m::maxi(1i32, m::f64_i32((((*(*P).JeuOrienteM.p()) / 60f64).round_ties_even()))));
let mut m0: Arr<f64> = d.Clone_();
let mut m1: Arr<f64> = dl.Clone_();
SkeletonRelief::GaussReflect(&m0, n, 12.5f64);
SkeletonRelief::GaussReflect(&m1, n, 12.5f64);
let mut s0: Arr<f64> = Arr::<f64>::new(N);
let mut s1: Arr<f64> = Arr::<f64>::new(N);
{
let mut k: i32 = 0i32;
'l5: while k < N {
(*s0.at(k)) = (((*d.at(k)) - (*m0.at(k))) * ((*d.at(k)) - (*m0.at(k))));
(*s1.at(k)) = (((*dl.at(k)) - (*m1.at(k))) * ((*dl.at(k)) - (*m1.at(k))));
k += 1;
}
}
SkeletonRelief::GaussReflect(&s0, n, 12.5f64);
SkeletonRelief::GaussReflect(&s1, n, 12.5f64);
let mut anyLake: bool = false;
{
let __a6 = protect;
let __n6 = __a6.Length();
let mut __i6 = 0i32;
'l6: while __i6 < __n6 {
let __x6 = __a6.ptr().add(__i6 as usize);
__i6 += 1;
let mut p: bool = (*__x6);
if p {
anyLake = true;
break 'l6;
}
}
}
let mut dProt: Arr<f32> = Arr::<f32>::new(N);
if anyLake {
SkeletonRelief::Edt(protect, n, &dProt, &(Arr::<i32>::new(N)));
}
let mut g0: f64 = m::tan(0.02617993877991494f64);
let mut g1: f64 = m::tan(0.08726646259971647f64);
let mut wk: Arr<f64> = Arr::<f64>::new(N);
let mut dd: Arr<f64> = Arr::<f64>::new(N);
{
let mut k: i32 = 0i32;
'l7: while k < N {
'c7: {
if (!((*(*h).at(k)) > 0f64)) || (!((*b.at(k)) > 0f64)) {
break 'c7;
}
let mut t: f64 = m::clampd(((((*gs.at(k)) as f64) - g0) / (g1 - g0)), 0f64, 1f64);
let mut w: f64 = ((((*(*P).JeuOriente.p()) * t) * t) * (3f64 - (2f64 * t)));
if anyLake {
let mut q: f64 = m::clampd(((((*dProt.at(k)) as f64) - 3f64) / 10f64), 0f64, 1f64);
w *= (q * q) * (3f64 - (2f64 * q));
}
(*wk.at(k)) = w;
let mut scale: f64 = m::mind((((*s0.at(k)) / m::maxd((*s1.at(k)), (1E-06f64))).sqrt()), 4f64);
let mut turned: f64 = ((*m0.at(k)) + (((*dl.at(k)) - (*m1.at(k))) * scale));
(*dd.at(k)) = (((1f64 - w) * (*d.at(k))) + (w * turned));
}
k += 1;
}
}
let mut topB: f64 = 0f64;
{
let mut k: i32 = 0i32;
'l8: while k < N {
topB = m::maxd(topB, (*b.at(k)));
k += 1;
}
}
let mut outH: Arr<f64> = Arr::<f64>::new(N);
parallel_for(0i32, n, 0, |r: i32| { {
let mut c: i32 = 0i32;
'l9: while c < n {
'c9: {
let mut k: i32 = ((r * n) + c);
if (!((*(*h).at(k)) > 0f64)) || (!((*b.at(k)) > 0f64)) {
(*outH.at(k)) = (*(*h).at(k));
break 'c9;
}
let mut v: f64 = (*dd.at(k));
if (((*(*P).JeuCreteNette.p()) > 0f64) && ((*wk.at(k)) > 0f64)) && (topB > 0f64) {
let mut ht: f64 = m::clampd(((((*b.at(k)) / topB) - 0.3f64) / 0.4f64), 0f64, 1f64);
let mut a: f64 = (((((*(*P).JeuCreteNette.p()) * (*wk.at(k))) * ht) * ht) * (3f64 - (2f64 * ht)));
if a > 0f64 {
let mut ac: f64 = ((-(*vy.at(k))) as f64);
let mut ar: f64 = ((*vx.at(k)) as f64);
let mut acc: f64 = 0f64;
let mut ws: f64 = 0f64;
{
let mut s_: i32 = 1i32;
'l10: while s_ <= 3i32 {
{
let mut wgt: f64 = (if s_ == 1i32 { 0.5f64 } else { (if s_ == 2i32 { 0.3f64 } else { 0.2f64 }) });
acc += wgt * (SkeletonRelief::Bilinear_2(&dd, n, ((r as f64) + ((s_ as f64) * ar)), ((c as f64) + ((s_ as f64) * ac))) + SkeletonRelief::Bilinear_2(&dd, n, ((r as f64) - ((s_ as f64) * ar)), ((c as f64) - ((s_ as f64) * ac))));
ws += 2f64 * wgt;
}
s_ += 1;
}
}
v += a * (v - (acc / ws));
}
}
(*outH.at(k)) = m::maxd(((*b.at(k)) + v), 0.05f64);
}
c += 1;
}
}
 });
{
let mut k: i32 = 0i32;
'l11: while k < N {
(*(*h).at(k)) = (*outH.at(k));
k += 1;
}
}
}
/// SkeletonRelief.cs:664
pub unsafe fn Lic(noise: &Arr<f64>, vx: &Arr<f32>, vy: &Arr<f32>, n: i32, length: i32) -> Arr<f64> {
let mut o: Arr<f64> = Arr::<f64>::new((n * n));
parallel_for(0i32, n, 0, |r: i32| { {
let mut c: i32 = 0i32;
'l1: while c < n {
{
let mut acc: f64 = (*(*noise).at(((r * n) + c)));
let mut ws: f64 = 1f64;
{
let mut sgn: i32 = (-1i32);
'l2: while sgn <= 1i32 {
{
let mut pr: f64 = (r as f64);
let mut pc: f64 = (c as f64);
{
let mut i: i32 = 1i32;
'l3: while i <= length {
{
let mut dr: f64 = SkeletonRelief::Bilinear(vy, n, pr, pc);
let mut dc: f64 = SkeletonRelief::Bilinear(vx, n, pr, pc);
pr += (sgn as f64) * dr;
pc += (sgn as f64) * dc;
let mut w: f64 = (0.5f64 * (1f64 + m::cos(((3.141592653589793f64 * (i as f64)) / ((length + 1i32) as f64)))));
acc += w * SkeletonRelief::Bilinear_2(noise, n, pr, pc);
ws += w;
}
i += 1;
}
}
}
sgn += 2i32;
}
}
(*o.at(((r * n) + c))) = (acc / ws);
}
c += 1;
}
}
 });
return o;

unreachable!()
}
/// SkeletonRelief.cs:690
#[inline]
pub unsafe fn Bilinear(f: &Arr<f32>, n: i32, mut r: f64, mut c: f64) -> f64 {
r = m::clampd(r, 0f64, ((n as f64) - 1.001f64));
c = m::clampd(c, 0f64, ((n as f64) - 1.001f64));
let mut r0: i32 = m::f64_i32(r);
let mut c0: i32 = m::f64_i32(c);
let mut tr: f64 = (r - (r0 as f64));
let mut tc: f64 = (c - (c0 as f64));
let mut k: i32 = ((r0 * n) + c0);
let mut a: f64 = (((*(*f).at(k)) as f64) + ((((*(*f).at((k + 1i32))) - (*(*f).at(k))) as f64) * tc));
let mut bb: f64 = (((*(*f).at((k + n))) as f64) + ((((*(*f).at(((k + n) + 1i32))) - (*(*f).at((k + n)))) as f64) * tc));
return (a + ((bb - a) * tr));

unreachable!()
}
/// SkeletonRelief.cs:700
#[inline]
pub unsafe fn Bilinear_2(f: &Arr<f64>, n: i32, mut r: f64, mut c: f64) -> f64 {
r = m::clampd(r, 0f64, ((n as f64) - 1.001f64));
c = m::clampd(c, 0f64, ((n as f64) - 1.001f64));
let mut r0: i32 = m::f64_i32(r);
let mut c0: i32 = m::f64_i32(c);
let mut tr: f64 = (r - (r0 as f64));
let mut tc: f64 = (c - (c0 as f64));
let mut k: i32 = ((r0 * n) + c0);
let mut a: f64 = ((*(*f).at(k)) + (((*(*f).at((k + 1i32))) - (*(*f).at(k))) * tc));
let mut bb: f64 = ((*(*f).at((k + n))) + (((*(*f).at(((k + n) + 1i32))) - (*(*f).at((k + n)))) * tc));
return (a + ((bb - a) * tr));

unreachable!()
}
/// SkeletonRelief.cs:710
#[inline]
pub unsafe fn Standardise(a: &Arr<f64>) {
let mut m_: f64 = 0f64;
let mut s_: f64 = 0f64;
{
let __a1 = a;
let __n1 = __a1.Length();
let mut __i1 = 0i32;
'l1: while __i1 < __n1 {
let __x1 = __a1.ptr().add(__i1 as usize);
__i1 += 1;
let mut v: f64 = (*__x1);
m_ += v;
}
}
m_ /= ((*a).Length()) as f64;
{
let __a2 = a;
let __n2 = __a2.Length();
let mut __i2 = 0i32;
'l2: while __i2 < __n2 {
let __x2 = __a2.ptr().add(__i2 as usize);
__i2 += 1;
let mut v: f64 = (*__x2);
s_ += (v - m_) * (v - m_);
}
}
s_ = (s_ / (((*a).Length()) as f64)).sqrt();
if s_ <= 0f64 {
s_ = 1f64;
}
{
let mut k: i32 = 0i32;
'l3: while k < (*a).Length() {
(*(*a).at(k)) = (((*(*a).at(k)) - m_) / s_);
k += 1;
}
}
}
/// SkeletonRelief.cs:747
pub unsafe fn FromGame(seed: u64, game: &Dl<dyn Fn(f64, f64) -> f32>, cx: f64, cz: f64, halfM: f64, P: &Ref<SkeletonRelief_Params>, progress: &Dl<dyn Fn(f32)>, baseFn: &Dl<dyn Fn(f64, f64) -> f32>) -> Ref<SkeletonRelief> {
let mut sw: Stopwatch = StopwatchV::StartNew();
let mut laps: StringBuilder = StringBuilderV::new();
let lapMs: Var<f64> = Var::new(0f64);
#[inline]
unsafe fn Lap(sw: &Stopwatch, laps: &StringBuilder, lapMs: &Var<f64>, stage: &Str) {
let mut now: f64 = ((*sw).Elapsed()).TotalMilliseconds();
{ let __b1 = { let __b2 = { let __b3 = { let __b4 = { let __b5 = (*laps).clone(); Fmt::fmt_(&(if (*laps).Length() > 0i32 { s!(", ") } else { s!("") }), "", __b5.s()); __b5 }; Fmt::fmt_(stage, "", __b4.s()); __b4 }; Fmt::fmt_(&32u16, "", __b3.s()); __b3 }; Fmt::fmt_(&to_str(&((now - (*lapMs.p())) / 1000f64), "0.00"), "", __b2.s()); __b2 }; Fmt::fmt_(&s!(" s"), "", __b1.s()); __b1 };
(*lapMs.p()) = now;
}
let mut rng: Ref<SkeletonRelief_Rng> = SkeletonRelief_Rng::new((seed ^ 7655660737037074441u64));
let mut n: i32 = ((m::f64_i32((m::mind((2f64 * halfM), 96000f64) / 60f64)) / 2i32) * 2i32);
let mut N: i32 = (n * n);
let mut h: Arr<f64> = Arr::<f64>::new(N);
parallel_for(0i32, n, 0, |r: i32| { {
let mut k: i32 = (r * n);
let mut e: i32 = (k + n);
'l6: while k < e {
{
{ let __a7 = &h; let __a7i = k; let __a7v = ((((*game).f())((cx + SkeletonRelief::CellX(k, n)), (cz + SkeletonRelief::CellZ(k, n)))) as f64); *__a7.at(__a7i) = __a7v; }
}
k += 1;
}
}
 });
SkeletonRelief::Border(&h, n, 0f64);
let mut orig: Arr<f64> = h.Clone_();
let mut top0: f64 = 0f64;
{
let mut c: i32 = 0i32;
'l8: while c < N {
top0 = m::maxd(top0, (*h.at(c)));
c += 1;
}
}
{ let __q9 = (*progress).clone(); if !__q9.is_null() { (__q9.f())(0.04f32); } };
Lap(&sw, &laps, &lapMs, &s!("relief du jeu"));
let mut filled: Arr<f64> = h.Clone_();
SkeletonRelief::FillBasins(&filled, n, &(zero::<Arr<bool>>()));
let mut depth: Arr<f64> = Arr::<f64>::new(N);
let mut basin: Arr<bool> = Arr::<bool>::new(N);
{
let mut c: i32 = 0i32;
'l10: while c < N {
(*depth.at(c)) = ((*filled.at(c)) - (*h.at(c)));
(*basin.at(c)) = ((((*h.at(c)) > 0f64) && ((*depth.at(c)) > 0.05f64)) && ((*filled.at(c)) <= (*(*P).JeuLacMaxM.p())));
c += 1;
}
}
filled = zero::<Arr<f64>>();
let mut lakeBasin: Arr<bool> = Arr::<bool>::new(N);
let mut minCells: i32 = m::f64_i32(((((*(*P).JeuLacKm2.p()) * 1000000f64) / 3600f64).ceil()));
let mut lakes: i32 = SkeletonRelief::KeepBigBasins(&basin, &depth, n, (*(*P).JeuLacM.p()), minCells, &lakeBasin, &(zero::<Arr<bool>>()));
{
let mut c: i32 = 0i32;
'l11: while c < N {
(*basin.at(c)) = ((*h.at(c)) <= 0f64);
c += 1;
}
}
let mut open: Arr<bool> = SkeletonRelief::OpenWater(&basin, n);
let mut lagoons: i32 = SkeletonRelief::KeepBigBasins(&basin, &(zero::<Arr<f64>>()), n, 0f64, minCells, &lakeBasin, &open);
lakes += lagoons;
let mut spill: Arr<f64> = Arr::<f64>::new(N);
{
let mut c: i32 = 0i32;
'l12: while c < N {
(*spill.at(c)) = (if (*lakeBasin.at(c)) { m::maxd(((*h.at(c)) + (*depth.at(c))), 0f64) } else { 0f64 });
c += 1;
}
}
basin = zero::<Arr<bool>>();
depth = zero::<Arr<f64>>();
open = zero::<Arr<bool>>();
let mut near: Arr<i32> = Arr::<i32>::new(N);
let mut dLake: Arr<f32> = Arr::<f32>::new(N);
SkeletonRelief::Edt(&lakeBasin, n, &dLake, &near);
let mut protect: Arr<bool> = Arr::<bool>::new(N);
let mut shoreLevel: Arr<f64> = Arr::<f64>::new(N);
{
let mut c: i32 = 0i32;
'l13: while c < N {
(*protect.at(c)) = ((lakes > 0i32) && ((*dLake.at(c)) <= 3f32));
if (*protect.at(c)) {
(*shoreLevel.at(c)) = (*spill.at((*near.at(c))));
}
c += 1;
}
}
dLake = zero::<Arr<f32>>();
spill = zero::<Arr<f64>>();
Lap(&sw, &laps, &lapMs, &({ let mut __s = String::new(); __s.push_str("lacs du jeu ("); Fmt::fmt_(&lakes, "", &mut __s); __s.push_str(")");  Str::new(&__s) }));
if (!((*baseFn).is_null())) && ((*(*P).JeuOriente.p()) > 0f64) {
SkeletonRelief::OrientDetail(&h, baseFn, cx, cz, n, P, &protect);
{ let __q14 = (*SkeletonRelief_Stages.p()).clone(); if !__q14.is_null() { (__q14.f())(&s!("a0_oriente"), &h, n); } };
Lap(&sw, &laps, &lapMs, &s!("détail orienté"));
}
if (*(*P).JeuBruit.p()) > 0f64 {
let mut b: f64 = (*(*P).BruitM.p());
(*(*P).BruitM.p()) = (b * (*(*P).JeuBruit.p()));
SkeletonRelief::SeedNoise(&rng, P, &h, n, top0);
(*(*P).BruitM.p()) = b;
}
let mut soft: Arr<f32> = SkeletonRelief::SmoothField(SkeletonRelief_Rng::Next(&*rng), n, 40f64);
let mut k2: Arr<f32> = SkeletonRelief::SmoothField(SkeletonRelief_Rng::Next(&*rng), n, 13.333333333333334f64);
let mut kf: Arr<f32> = Arr::<f32>::new(N);
let mut hard01: Arr<f32> = Arr::<f32>::new(N);
{
let mut c: i32 = 0i32;
'l15: while c < N {
(*kf.at(c)) = (m::exp((((*(*P).Durete.p()) * ((*soft.at(c)) as f64)) + (0.35f64 * ((*k2.at(c)) as f64)))) as f32);
(*hard01.at(c)) = (m::clampd((((-0.6f64) * ((*soft.at(c)) as f64)) - 0.1f64), 0f64, 1f64) as f32);
c += 1;
}
}
soft = zero::<Arr<f32>>();
k2 = zero::<Arr<f32>>();
let mut seaFeat: Arr<bool> = Arr::<bool>::new(N);
{
let mut c: i32 = 0i32;
'l16: while c < N {
(*seaFeat.at(c)) = (!((*h.at(c)) > 0f64));
c += 1;
}
}
let mut dIn: Arr<f32> = Arr::<f32>::new(N);
SkeletonRelief::Edt(&seaFeat, n, &dIn, &near);
let mut dmax: f64 = 0f64;
{
let mut c: i32 = 0i32;
'l17: while c < N {
if !(*seaFeat.at(c)) {
dmax = m::maxd(dmax, (((*dIn.at(c)) as f64) * 60f64));
}
c += 1;
}
}
let mut sm: Arr<f64> = h.Clone_();
SkeletonRelief::GaussReflect(&sm, n, 12.5f64);
let mut tops: List<i32> = ListV::<i32>::new();
{
let mut t: i32 = 0i32;
'l18: while t < 3i32 {
{
let mut best: i32 = (-1i32);
{
let mut c: i32 = 0i32;
'l19: while c < N {
'c19: {
if (*seaFeat.at(c)) || ((best >= 0i32) && ((*sm.at(c)) <= (*sm.at(best)))) {
break 'c19;
}
let mut x: f64 = SkeletonRelief::CellX(c, n);
let mut z: f64 = SkeletonRelief::CellZ(c, n);
let mut far: bool = true;
{
let __a20 = &tops;
let mut __i20 = 0i32;
'l20: while __i20 < __a20.Count() {
let __x20 = __a20.at(__i20);
__i20 += 1;
let mut o: i32 = (*__x20);
let mut dx: f64 = (x - SkeletonRelief::CellX(o, n));
let mut dz: f64 = (z - SkeletonRelief::CellZ(o, n));
if ((dx * dx) + (dz * dz)) < 64000000f64 {
far = false;
break 'l20;
}
}
}
if far {
best = c;
}
}
c += 1;
}
}
if (best < 0i32) || ((tops.Count() > 0i32) && ((*sm.at(best)) < (0.5f64 * (*sm.at((*tops.at(0i32))))))) {
break 'l18;
}
tops.Add(best);
}
t += 1;
}
}
sm = zero::<Arr<f64>>();
let mut core: Arr<f32> = Arr::<f32>::new(N);
let mut rim: Arr<f32> = Arr::<f32>::new(N);
{
let __a21 = &tops;
let mut __i21 = 0i32;
'l21: while __i21 < __a21.Count() {
let __x21 = __a21.at(__i21);
__i21 += 1;
let mut t: i32 = (*__x21);
let mut vx: f64 = SkeletonRelief::CellX(t, n);
let mut vz: f64 = SkeletonRelief::CellZ(t, n);
let mut rcore: f64 = ((0.35f64 * SkeletonRelief_Rng::Uniform_2(&*rng, 0.9f64, 1.4f64)) * m::mind(dmax, ((((*dIn.at(t)) as f64) * 60f64) * 1.3f64)));
if rcore < 600f64 {
continue 'l21;
}
parallel_for(0i32, n, 0, |r: i32| { {
let mut c: i32 = (r * n);
let mut e: i32 = (c + n);
'l22: while c < e {
{
let mut dx: f64 = (SkeletonRelief::CellX(c, n) - vx);
let mut dz: f64 = (SkeletonRelief::CellZ(c, n) - vz);
let mut rr: f64 = ((dx * dx) + (dz * dz)).sqrt();
(*core.at(c)) += m::exp(((-(rr / rcore)) * (rr / rcore))) as f32;
let mut q: f64 = ((rr - (1.4f64 * rcore)) / (0.45f64 * rcore));
(*rim.at(c)) += m::exp(((-q) * q)) as f32;
}
c += 1;
}
}
 });
}
}
let mut tan: Arr<f32> = Arr::<f32>::new(N);
let mut flank: Arr<f32> = (if (*(*P).JeuFlancVarDeg.p()) > 0f64 { SkeletonRelief::SmoothField(SkeletonRelief_Rng::Next(&*rng), n, 2.666666666666667f64) } else { zero::<Arr<f32>>() });
{
let mut c: i32 = 0i32;
'l23: while c < N {
{
let mut t: f64 = m::clampd((((*h.at(c)) - 50f64) / 650f64), 0f64, 1f64);
(*kf.at(c)) *= ((1f64 + ((*(*P).Coeur.p()) * (m::clampf((*core.at(c)), 0f32, 1f32) as f64))) * ((*(*P).JeuBas.p()) + ((((1f64 - (*(*P).JeuBas.p())) * t) * t) * (3f64 - (2f64 * t))))) as f32;
let mut hard: f64 = m::clampd(m::maxd(((*hard01.at(c)) as f64), ((0.85f64 * (*(*P).JeuRebord.p())) * (m::clampf((*rim.at(c)), 0f32, 1f32) as f64))), 0f64, 1f64);
let mut deg: f64 = ((*(*P).PenteLimiteDeg.p()) + (((*(*P).PenteDureDeg.p()) - (*(*P).PenteLimiteDeg.p())) * hard));
if !(flank.is_null()) {
deg = m::clampd((deg + ((*(*P).JeuFlancVarDeg.p()) * (m::clampf((*flank.at(c)), (-2f32), 2f32) as f64))), 15f64, 75f64);
}
(*tan.at(c)) = (m::tan(((deg * 3.141592653589793f64) / 180f64)) as f32);
}
c += 1;
}
}
core = zero::<Arr<f32>>();
rim = zero::<Arr<f32>>();
hard01 = zero::<Arr<f32>>();
dIn = zero::<Arr<f32>>();
flank = zero::<Arr<f32>>();
let mut low: f64 = (*(*P).JeuMer.p());
{
let mut c: i32 = 0i32;
'l24: while c < N {
(*h.at(c)) += low;
c += 1;
}
}
{
let mut r: i32 = 0i32;
'l25: while r < n {
{
{
let mut c: i32 = 0i32;
'l26: while c < n {
if (((r < 2i32) || (c < 2i32)) || (r >= (n - 2i32))) || (c >= (n - 2i32)) {
(*h.at(((r * n) + c))) = m::mind((*h.at(((r * n) + c))), (-1f64));
}
c += 1;
}
}
}
r += 1;
}
}
let mut land: Arr<bool> = Arr::<bool>::new(N);
{
let mut c: i32 = 0i32;
'l27: while c < N {
(*land.at(c)) = ((*h.at(c)) > 0f64);
(*seaFeat.at(c)) = (!(*land.at(c)));
c += 1;
}
}
let mut dCoast: Arr<f32> = Arr::<f32>::new(N);
SkeletonRelief::Edt(&seaFeat, n, &dCoast, &near);
let mut sfr: Arr<f32> = SkeletonRelief::SmoothField(SkeletonRelief_Rng::Next(&*rng), n, 26.666666666666668f64);
let mut recul: Arr<f32> = Arr::<f32>::new(N);
{
let mut c: i32 = 0i32;
'l28: while c < N {
(*dCoast.at(c)) *= 60f32;
(*recul.at(c)) = (if (*protect.at(c)) { 0f32 } else { (((((*(*P).JeuCote.p()) * (*(*P).ReculM.p())) * 1.4f64) * m::clampd((0.8f64 + (1.2f64 * ((*sfr.at(c)) as f64))), 0f64, 3f64)) as f32) });
c += 1;
}
}
sfr = zero::<Arr<f32>>();
seaFeat = zero::<Arr<bool>>();
near = zero::<Arr<i32>>();
let mut kfo: Arr<f32> = SkeletonRelief::Normalised(&kf, &land);
{
let mut c: i32 = 0i32;
'l29: while c < N {
if (*protect.at(c)) {
(*kfo.at(c)) = 0f32;
}
c += 1;
}
}
kf = zero::<Arr<f32>>();
let mut cutLimit: Arr<f32> = zero::<Arr<f32>>();
if ((*(*P).JeuEntaille.p()) > 0f64) && (lakes > 0i32) {
let mut dProt: Arr<f32> = Arr::<f32>::new(N);
SkeletonRelief::Edt(&protect, n, &dProt, &(Arr::<i32>::new(N)));
cutLimit = Arr::<f32>::new(N);
{
let mut c: i32 = 0i32;
'l30: while c < N {
(*cutLimit.at(c)) = (((((*dProt.at(c)) as f64) * 60f64) * ((*tan.at(c)) as f64)) as f32);
c += 1;
}
}
}
let mut work: Ref<SkeletonRelief_Work> = SkeletonRelief_Work::new(N);
let mut sea: Arr<bool> = Arr::<bool>::new(N);
{
let mut c: i32 = 0i32;
'l31: while c < N {
(*sea.at(c)) = ((*h.at(c)) <= 0f64);
c += 1;
}
}
let mut before: Arr<f64> = h.Clone_();
let mut v0: f64 = SkeletonRelief::Volume(&before);
{ let __q32 = (*SkeletonRelief_Stages.p()).clone(); if !__q32.is_null() { (__q32.f())(&s!("a_depart"), &h, n); } };
if (*(*P).JeuTasser.p()) > 0f64 {
SkeletonRelief::Erode(&h, &sea, n, 2i32, 0f64, (*(*P).M.p()), 0f64, ((*(*P).CanalKm2.p()) * 1000000f64), &tan, 0f64, ((*(*P).LateralKm2.p()) * 1000000f64), &kfo, &(zero::<Arr<f32>>()), &work);
}
{ let __q33 = (*SkeletonRelief_Stages.p()).clone(); if !__q33.is_null() { (__q33.f())(&s!("b_tasse"), &h, n); } };
let mut settled: f64 = 0f64;
{
let mut c: i32 = 0i32;
'l34: while c < N {
if (*before.at(c)) > (*h.at(c)) {
settled += (*before.at(c)) - (*h.at(c));
}
c += 1;
}
}
before = zero::<Arr<f64>>();
let mut reff: Arr<f64> = h.Clone_();
let mut v: f64 = SkeletonRelief::Volume(&reff);
let mut share: f64 = (if (*(*P).JeuPart.p()) > 0f64 { (*(*P).JeuPart.p()) } else { (*(*P).VieuxVolume.p()) });
Lap(&sw, &laps, &lapMs, &s!("préparation"));
let mut budget: i32 = m::maxi(20i32, ((*(*P).Pas.p()) / 5i32));
let mut removed: f64 = (if (*(*P).JeuEntaille.p()) > 0f64 { SkeletonRelief::ErodeSpreadingCuts(&h, &reff, (share * v), budget, P, &kfo, &tan, &cutLimit, n, &work, &sea, &({ let progress = (*progress).clone(); Dl::<dyn Fn(i32)>::new(std::sync::Arc::new(move |d: i32| { { let __q35 = progress.clone(); if !__q35.is_null() { (__q35.f())((0.06f32 + ((0.84f32 * (d as f32)) / (budget as f32)))); } };
 })) })) } else { SkeletonRelief::ErodeUntil(&h, &reff, (share * v), budget, P, &(zero::<Arr<f32>>()), &kfo, &tan, n, &land, &dCoast, &recul, &work, &sea, &({ let progress = (*progress).clone(); Dl::<dyn Fn(i32)>::new(std::sync::Arc::new(move |d: i32| { { let __q36 = progress.clone(); if !__q36.is_null() { (__q36.f())((0.06f32 + ((0.84f32 * (d as f32)) / (budget as f32)))); } };
 })) })) });
let mut steps: i32 = (*work.Steps.p());
let mut flowCalls: i32 = (*work.FlowCalls.p());
let mut flowS: f64 = (((*work.FlowTicks.p()) as f64) / (1000000000i64 as f64));
{ let __q37 = (*SkeletonRelief_Stages.p()).clone(); if !__q37.is_null() { (__q37.f())(&s!("c_erode"), &h, n); } };
Lap(&sw, &laps, &lapMs, &({ let mut __s = String::new(); __s.push_str("érosion ("); Fmt::fmt_(&steps, "", &mut __s); __s.push_str(" pas)");  Str::new(&__s) }));
work = zero::<Ref<SkeletonRelief_Work>>();
reff = zero::<Arr<f64>>();
kfo = zero::<Arr<f32>>();
tan = zero::<Arr<f32>>();
dCoast = zero::<Arr<f32>>();
recul = zero::<Arr<f32>>();
{
let mut c: i32 = 0i32;
'l38: while c < N {
(*h.at(c)) -= low;
c += 1;
}
}
{
let mut c: i32 = 0i32;
'l39: while c < N {
if (((*orig.at(c)) <= 0f64) && ((*h.at(c)) <= 0f64)) && (!(*lakeBasin.at(c))) {
(*h.at(c)) = (*orig.at(c));
} else if ((*orig.at(c)) > 0f64) && ((*h.at(c)) < 0.05f64) {
(*h.at(c)) = 0.05f64;
}
c += 1;
}
}
{
let mut c: i32 = 0i32;
'l40: while c < N {
(*land.at(c)) = ((*h.at(c)) > 0f64);
c += 1;
}
}
SkeletonRelief::FillHoles(&h, &land, n);
if ((*(*P).Comblement.p()) < 1f64) && (low > 0f64) {
SkeletonRelief::FillDrownedHeads(&h, n, low, (*(*P).Comblement.p()));
}
SkeletonRelief::AlluvialRise(&h, n, &protect);
if (*(*P).GrainM.p()) > 0f64 {
SkeletonRelief::Grain(&h, n, &rng, (*(*P).GrainM.p()));
}
{
let mut c: i32 = 0i32;
'l41: while c < N {
{
if (*lakeBasin.at(c)) {
(*h.at(c)) = (*orig.at(c));
} else if (*protect.at(c)) {
let mut lv: f64 = m::mind((*orig.at(c)), ((*shoreLevel.at(c)) + 0.5f64));
if (*h.at(c)) < lv {
(*h.at(c)) = lv;
}
}
}
c += 1;
}
}
{ let __q42 = (*SkeletonRelief_Stages.p()).clone(); if !__q42.is_null() { (__q42.f())(&s!("d_apres"), &h, n); } };
SkeletonRelief::FillBasins(&h, n, &lakeBasin);
{ let __q43 = (*SkeletonRelief_Stages.p()).clone(); if !__q43.is_null() { (__q43.f())(&s!("e_combles"), &h, n); } };
let mut top1: f64 = 0f64;
{
let mut c: i32 = 0i32;
'l44: while c < N {
top1 = m::maxd(top1, (*h.at(c)));
c += 1;
}
}
if (((*(*P).JeuSommet.p()) > 0f64) && (top0 > top1)) && ((*(*P).JeuSoulever.p()) > 0f64) {
let mut sm2: Arr<f64> = orig.Clone_();
SkeletonRelief::GaussReflect(&sm2, n, 33.333333333333336f64);
let mut smTop: f64 = 0f64;
{
let mut c: i32 = 0i32;
'l45: while c < N {
smTop = m::maxd(smTop, (*sm2.at(c)));
c += 1;
}
}
let mut s1: f64 = (0.35f64 * smTop);
let mut lift: Arr<f64> = Arr::<f64>::new(N);
{
let mut c: i32 = 0i32;
'l46: while c < N {
'c46: {
if (((!((*h.at(c)) > 0f64)) || (*lakeBasin.at(c))) || (*protect.at(c))) || (smTop <= s1) {
break 'c46;
}
let mut u: f64 = m::clampd((((*sm2.at(c)) - s1) / (smTop - s1)), 0f64, 1f64);
(*lift.at(c)) = (u * u);
}
c += 1;
}
}
sm2 = zero::<Arr<f64>>();
let mut target: f64 = (top1 + ((*(*P).JeuSommet.p()) * (top0 - top1)));
let mut glo: f64 = 0f64;
let mut ghi: f64 = (4f64 * (top0 - top1));
#[inline]
unsafe fn MaxWith(N: i32, h: &Arr<f64>, lift: &Arr<f64>, gg: f64) -> f64 {
let mut best: f64 = 0f64;
{
let mut c: i32 = 0i32;
'l47: while c < N {
best = m::maxd(best, ((*(*h).at(c)) + (gg * (*(*lift).at(c)))));
c += 1;
}
}
return best;

unreachable!()
}
if MaxWith(N, &h, &lift, ghi) <= target {
glo = ghi;
} else {
{
let mut it: i32 = 0i32;
'l48: while (it < 30i32) && ((ghi - glo) > 0.5f64) {
{
let mut gm: f64 = (0.5f64 * (glo + ghi));
if MaxWith(N, &h, &lift, gm) > target {
ghi = gm;
} else {
glo = gm;
}
}
it += 1;
}
}
}
let mut g: f64 = glo;
{
let mut c: i32 = 0i32;
'l49: while c < N {
(*h.at(c)) += g * (*lift.at(c));
c += 1;
}
}
SkeletonRelief::FillBasins(&h, n, &lakeBasin);
} else if ((*(*P).JeuSommet.p()) > 0f64) && (top0 > top1) {
let mut gain: f64 = ((*(*P).JeuSommet.p()) * (top0 - top1));
let mut h1: f64 = (0.35f64 * top1);
{
let mut c: i32 = 0i32;
'l50: while c < N {
'c50: {
if (*h.at(c)) <= h1 {
break 'c50;
}
let mut u: f64 = (((*h.at(c)) - h1) / (top1 - h1));
(*h.at(c)) += ((gain * u) * u) * (3f64 - (2f64 * u));
}
c += 1;
}
}
}
{ let __q51 = (*SkeletonRelief_Stages.p()).clone(); if !__q51.is_null() { (__q51.f())(&s!("f_sommet"), &h, n); } };
{ let __q52 = (*progress).clone(); if !__q52.is_null() { (__q52.f())(0.97f32); } };
Lap(&sw, &laps, &lapMs, &s!("fin de l'érosion"));
let mut top: f64 = 0f64;
{
let mut c: i32 = 0i32;
'l53: while c < N {
top = m::maxd(top, (*h.at(c)));
c += 1;
}
}
let mut qs: f64 = (if top > 4177.450000000001f64 { 0.1f64 } else { 0.07f64 });
let mut hf: Arr<f32> = Arr::<f32>::new(N);
{
let mut c: i32 = 0i32;
'l54: while c < N {
(*hf.at(c)) = SkeletonRelief::Quantize_2((*h.at(c)), qs);
c += 1;
}
}
let mut rel: Ref<SkeletonRelief> = { let mut __o55 = SkeletonRelief::new(n, &hf); (*__o55.Centres.p()) = tops.Count();(*__o55.HeightTarget.p()) = top0;(*__o55.Removed.p()) = (if v > 0f64 { (removed / v) } else { 0f64 });(*__o55.FromGameRelief.p()) = true;(*__o55.GameLakeCount.p()) = lakes;(*__o55.QStepUsed.p()) = qs;(*__o55.OldRemoved.p()) = (if v0 > 0f64 { (settled / v0) } else { 0f64 });__o55 };
SkeletonRelief::Measure(&*rel);
Lap(&sw, &laps, &lapMs, &s!("fin"));
(*rel.Seconds.p()) = (sw.Elapsed()).TotalSeconds();
put_in(&raw mut (*rel.Timings.p()), rel.is_shared(), laps.ToString());
(*rel.ErodeSteps1.p()) = steps;
(*rel.FlowCalls.p()) = flowCalls;
(*rel.FlowSeconds.p()) = flowS;
if tops.Count() > 0i32 {
(*rel.YoungTopX.p()) = SkeletonRelief::CellX((*tops.at(0i32)), n);
(*rel.YoungTopZ.p()) = SkeletonRelief::CellZ((*tops.at(0i32)), n);
}
{ let __q56 = (*progress).clone(); if !__q56.is_null() { (__q56.f())(1f32); } };
return rel;

unreachable!()
}
/// SkeletonRelief.cs:1073
pub unsafe fn KeepBigBasins(basin: &Arr<bool>, depth: &Arr<f64>, n: i32, minDepth: f64, minCells: i32, keep: &Arr<bool>, exclude: &Arr<bool>) -> i32 {
let mut N: i32 = (n * n);
let mut count: i32 = 0i32;
let mut seen: Arr<bool> = Arr::<bool>::new(N);
let mut stack: Stack<i32> = StackV::<i32>::new();
let mut cells: List<i32> = ListV::<i32>::new();
{
let mut s_: i32 = 0i32;
'l1: while s_ < N {
'c1: {
if (!(*(*basin).at(s_))) || (*seen.at(s_)) {
break 'c1;
}
cells.Clear();
(*seen.at(s_)) = true;
stack.Push(s_);
let mut deepest: f64 = 0f64;
let mut excluded: bool = false;
'l2: while stack.Count() > 0i32 {
let mut c: i32 = stack.Pop();
cells.Add(c);
if !((*depth).is_null()) {
deepest = m::maxd(deepest, (*(*depth).at(c)));
}
if (!((*exclude).is_null())) && (*(*exclude).at(c)) {
excluded = true;
}
let mut r: i32 = (c / n);
let mut x: i32 = (c - (r * n));
if ((r > 0i32) && (*(*basin).at((c - n)))) && (!(*seen.at((c - n)))) {
(*seen.at((c - n))) = true;
stack.Push((c - n));
}
if ((r < (n - 1i32)) && (*(*basin).at((c + n)))) && (!(*seen.at((c + n)))) {
(*seen.at((c + n))) = true;
stack.Push((c + n));
}
if ((x > 0i32) && (*(*basin).at((c - 1i32)))) && (!(*seen.at((c - 1i32)))) {
(*seen.at((c - 1i32))) = true;
stack.Push((c - 1i32));
}
if ((x < (n - 1i32)) && (*(*basin).at((c + 1i32)))) && (!(*seen.at((c + 1i32)))) {
(*seen.at((c + 1i32))) = true;
stack.Push((c + 1i32));
}
}
if (excluded || ((!((*depth).is_null())) && (deepest < minDepth))) || (cells.Count() < minCells) {
break 'c1;
}
count += 1;
{
let __a3 = &cells;
let mut __i3 = 0i32;
'l3: while __i3 < __a3.Count() {
let __x3 = __a3.at(__i3);
__i3 += 1;
let mut c: i32 = (*__x3);
(*(*keep).at(c)) = true;
}
}
}
s_ += 1;
}
}
return count;

unreachable!()
}
/// SkeletonRelief.cs:1107
pub unsafe fn OpenWater(water: &Arr<bool>, n: i32) -> Arr<bool> {
let mut N: i32 = (n * n);
let mut open: Arr<bool> = Arr::<bool>::new(N);
let mut stack: Stack<i32> = StackV::<i32>::new();
#[inline]
unsafe fn Push(water: &Arr<bool>, open: &Arr<bool>, stack: &Stack<i32>, k: i32) {
if (*(*water).at(k)) && (!(*(*open).at(k))) {
(*(*open).at(k)) = true;
(*stack).Push(k);
}
}
{
let mut i: i32 = 0i32;
'l1: while i < n {
Push(water, &open, &stack, i);
Push(water, &open, &stack, (((n - 1i32) * n) + i));
Push(water, &open, &stack, (i * n));
Push(water, &open, &stack, (((i * n) + n) - 1i32));
i += 1;
}
}
'l2: while stack.Count() > 0i32 {
let mut k: i32 = stack.Pop();
let mut r: i32 = (k / n);
let mut c: i32 = (k - (r * n));
{
let mut dr: i32 = (-1i32);
'l3: while dr <= 1i32 {
{
{
let mut dc: i32 = (-1i32);
'l4: while dc <= 1i32 {
'c4: {
let mut rr: i32 = (r + dr);
let mut cc: i32 = (c + dc);
if (((((dr | dc) == 0i32) || (rr < 0i32)) || (cc < 0i32)) || (rr >= n)) || (cc >= n) {
break 'c4;
}
Push(water, &open, &stack, ((rr * n) + cc));
}
dc += 1;
}
}
}
dr += 1;
}
}
}
return open;

unreachable!()
}
/// SkeletonRelief.cs:1128
#[inline]
pub unsafe fn Stats(this: &SkeletonRelief) -> Str {
{ let mut __s = String::new(); Fmt::fmt_(&(if (*this.Piste.p()) == 2i32 { s!("piste 2, le relief du jeu orienté dans la pente et creusé de vallées, ") } else { (if (*this.Piste.p()) == 3i32 { s!("piste 3, le détail du jeu orienté dans la pente, ") } else { (if (*this.FromGameRelief.p()) { { let mut __s = String::new(); __s.push_str("jeu + réel (relief du jeu, érosion de "); Fmt::fmt_(&({ let __c1 = { let __q2 = (*this.Model.p()).clone(); if !__q2.is_null() { (*__q2.Name.p()).clone() } else { zero::<Str>() } }; if __c1.is_null() { s!("Tahiti") } else { __c1 } }), "", &mut __s); __s.push_str("), ");  Str::new(&__s) } } else { (if !((*this.Model.p()).is_null()) { { let mut __s = String::new(); __s.push_str("île modèle "); Fmt::fmt_(&(*(*this.Model.p()).Name.p()), "", &mut __s); __s.push_str(" ("); Fmt::fmt_(&(*(*this.Model.p()).TypeLabel.p()), "", &mut __s); __s.push_str("), ");  Str::new(&__s) } } else { s!("") }) }) }) }), "", &mut __s); Fmt::fmt_(&({ let mut __s = String::new(); __s.push_str("relief "); Fmt::fmt_(&(*this.Source.p()), "", &mut __s); __s.push_str(" : "); Fmt::fmt_(&(*this.N.p()), "", &mut __s); __s.push_str("² cases de "); Fmt::fmt_(&60f64, "0", &mut __s); __s.push_str(" m, "); Fmt::fmt_(&(*this.Centres.p()), "", &mut __s); __s.push_str(" "); Fmt::fmt_(&(if (*this.FromGameRelief.p()) { s!("massif(s)") } else { s!("volcan(s)") }), "", &mut __s); __s.push_str(", "); Fmt::fmt_(&(*this.AreaKm2.p()), "0", &mut __s); __s.push_str(" km², sommet "); Fmt::fmt_(&(*this.MaxHeight.p()), "0", &mut __s); __s.push_str(" m ");  Str::new(&__s) }), "", &mut __s); Fmt::fmt_(&({ let mut __s = String::new(); __s.push_str("("); Fmt::fmt_(&(if (*this.FromGameRelief.p()) { s!("jeu") } else { s!("édifice") }), "", &mut __s); __s.push_str(" "); Fmt::fmt_(&(*this.HeightTarget.p()), "0", &mut __s); __s.push_str(" m), "); Fmt::fmt_(&((*this.Removed.p()) * 100f64), "0.0", &mut __s); __s.push_str(" % enlevé, terres jusqu'à "); Fmt::fmt_(&((*this.LandRadius.p()) / 1000f64), "0.0", &mut __s); __s.push_str(" km");  Str::new(&__s) }), "", &mut __s); Fmt::fmt_(&(if ((*this.Source.p()) == s!("fait")) && (*this.FromGameRelief.p()) { { let mut __s = String::new(); __s.push_str(" par les rivières, "); Fmt::fmt_(&((*this.OldRemoved.p()) * 100f64), "0.0", &mut __s); __s.push_str(" % par les pentes tassées, "); Fmt::fmt_(&(*this.GameLakeCount.p()), "", &mut __s); __s.push_str(" lac(s) du jeu gardé(s), "); Fmt::fmt_(&(*this.ErodeSteps1.p()), "", &mut __s); __s.push_str(" pas");  Str::new(&__s) } } else { s!("") }), "", &mut __s); Fmt::fmt_(&(if ((*this.Source.p()) == s!("fait")) && (!(*this.FromGameRelief.p())) { { let mut __s = String::new(); Fmt::fmt_(&({ let mut __s = String::new(); __s.push_str(", vieux massif "); Fmt::fmt_(&((*this.OldRemoved.p()) * 100f64), "0", &mut __s); __s.push_str(" % enlevé, "); Fmt::fmt_(&(*this.Flows.p()), "", &mut __s); __s.push_str(" coulées, "); Fmt::fmt_(&(*this.Cones.p()), "", &mut __s); __s.push_str(" cônes");  Str::new(&__s) }), "", &mut __s); Fmt::fmt_(&(if (*this.HasCaldera.p()) { { let mut __s = String::new(); __s.push_str(", caldeira"); Fmt::fmt_(&(if (*this.CraterLake.p()) { s!(" et lac") } else { s!("") }), "", &mut __s); Str::new(&__s) } } else { s!("") }), "", &mut __s); Fmt::fmt_(&(if (*this.Rugged.p()) { s!(", côte découpée") } else { s!("") }), "", &mut __s); Fmt::fmt_(&(if (*this.Spectacle.p()) { { let mut __s = String::new(); __s.push_str(", spectaculaire ("); Fmt::fmt_(&(*this.ValleyLakeCount.p()), "", &mut __s); __s.push_str(" lacs de vallée)");  Str::new(&__s) } } else { s!("") }), "", &mut __s); Str::new(&__s) } } else { s!("") }), "", &mut __s); Fmt::fmt_(&(if (*this.Seconds.p()) > 0f64 { { let mut __s = String::new(); __s.push_str(", "); Fmt::fmt_(&(*this.Seconds.p()), "0.0", &mut __s); __s.push_str(" s");  Str::new(&__s) } } else { s!("") }), "", &mut __s); Fmt::fmt_(&(if (*this.Timings.p()).Length() > 0i32 { { let mut __s = String::new(); __s.push_str(" ("); Fmt::fmt_(&(*this.Timings.p()), "", &mut __s); __s.push_str(" ; écoulement "); Fmt::fmt_(&(*this.FlowCalls.p()), "", &mut __s); __s.push_str(" fois, "); Fmt::fmt_(&(*this.FlowSeconds.p()), "0.0", &mut __s); __s.push_str(" s)");  Str::new(&__s) } } else { s!("") }), "", &mut __s); Str::new(&__s) }
}
/// SkeletonRelief.cs:1147
#[inline]
pub unsafe fn Quantize(h: f64) -> f32 {
SkeletonRelief::Quantize_2(h, 0.07f64)
}
/// SkeletonRelief.cs:1148
#[inline]
pub unsafe fn Quantize_2(h: f64, q: f64) -> f32 {
(((-400f64) + (m::clampd((((h - (-400f64)) / q).round_ties_even()), 0f64, 65535f64) * q)) as f32)
}
/// SkeletonRelief.cs:1150
#[inline]
pub unsafe fn Encode(this: &SkeletonRelief) -> Arr<u8> {
let mut ms: Stream = StreamV::mem();
let __u1 = Using(ms.clone());
{
let mut gz: Stream = StreamV::gz_out(&ms, 0i32);
let __u2 = Using(gz.clone());
{
let mut w: BinaryWriter = BinaryWriterV::new(&gz);
let __u3 = Using(w.clone());
{
let mut two: bool = ((*this.QStepUsed.p()) != 0.07f64);
w.Write((if two { 844252244i32 } else { 827475028i32 }));
w.Write(6i32);
w.Write((*this.N.p()));
w.Write((*this.Centres.p()));
w.Write((*this.HeightTarget.p()));
w.Write((*this.Removed.p()));
w.Write((*this.Seconds.p()));
if two {
w.Write((*this.QStepUsed.p()));
}
{
let __a4 = &(*this.H.p());
let __n4 = __a4.Length();
let mut __i4 = 0i32;
'l4: while __i4 < __n4 {
let __x4 = __a4.ptr().add(__i4 as usize);
__i4 += 1;
let mut v: f32 = (*__x4);
w.Write((m::f64_i32(m::clampd(((((v as f64) - (-400f64)) / (*this.QStepUsed.p())).round_ties_even()), 0f64, 65535f64)) as u16));
}
}
}
}
}
return ms.ToArray();

unreachable!()
}
/// SkeletonRelief.cs:1165
pub unsafe fn Decode(bytes: &Arr<u8>) -> Ref<SkeletonRelief> {
let mut ms: Stream = StreamV::mem_of(bytes);
let __u1 = Using(ms.clone());
let mut gz: Stream = StreamV::gz_in(&ms);
let __u2 = Using(gz.clone());
let mut r: BinaryReader = BinaryReaderV::new(&StreamV::over(&gz));
let __u3 = Using(r.clone());
let mut magic: i32 = r.ReadInt32();
if ((magic != 827475028i32) && (magic != 844252244i32)) || (r.ReadInt32() != 6i32) {
return zero::<Ref<SkeletonRelief>>();
}
let mut n: i32 = r.ReadInt32();
if (n < 64i32) || (n > 4096i32) {
return zero::<Ref<SkeletonRelief>>();
}
let mut centres: i32 = r.ReadInt32();
let mut ht: f64 = r.ReadDouble();
let mut removed: f64 = r.ReadDouble();
let mut secs: f64 = r.ReadDouble();
let mut q: f64 = (if magic == 844252244i32 { r.ReadDouble() } else { 0.07f64 });
if !((q >= 0.01f64) && (q <= 1f64)) {
return zero::<Ref<SkeletonRelief>>();
}
let mut h: Arr<f32> = Arr::<f32>::new((n * n));
{
let mut k: i32 = 0i32;
'l4: while k < h.Length() {
{
{ let __a5 = &h; let __a5i = k; let __a5v = (((-400f64) + (((r.ReadUInt16()) as f64) * q)) as f32); *__a5.at(__a5i) = __a5v; }
}
k += 1;
}
}
let mut rel: Ref<SkeletonRelief> = { let mut __o6 = SkeletonRelief::new(n, &h); (*__o6.Centres.p()) = centres;(*__o6.HeightTarget.p()) = ht;(*__o6.Removed.p()) = removed;(*__o6.Seconds.p()) = secs;(*__o6.QStepUsed.p()) = q;__o6 };
SkeletonRelief::Measure(&*rel);
return rel;

unreachable!()
}
/// SkeletonRelief.cs:1185
pub unsafe fn Measure(this: &SkeletonRelief) {
let mut half: f64 = ((((*this.N.p()) as f64) * 60f64) * 0.5f64);
let mut far: f64 = 0f64;
let mut top: f32 = 0f32;
let mut land: i64 = 0i64;
{
let mut r: i32 = 0i32;
'l1: while r < (*this.N.p()) {
{
{
let mut c: i32 = 0i32;
'l2: while c < (*this.N.p()) {
'c2: {
let mut v: f32 = (*(*this.H.p()).at(((r * (*this.N.p())) + c)));
if v <= 0f32 {
break 'c2;
}
land += 1;
if v > top {
top = v;
}
let mut dx: f64 = ((((c as f64) + 0.5f64) * 60f64) - half);
let mut dz: f64 = (half - (((r as f64) + 0.5f64) * 60f64));
let mut d: f64 = ((dx * dx) + (dz * dz));
if d > far {
far = d;
}
}
c += 1;
}
}
}
r += 1;
}
}
(*this.MaxHeight.p()) = top;
(*this.LandRadius.p()) = far.sqrt();
(*this.AreaKm2.p()) = ((((land as f64) * 60f64) * 60f64) / 1000000f64);
}
/// SkeletonRelief.cs:1210
pub unsafe fn Generate(seed: u64, P: &Ref<SkeletonRelief_Params>, heightM: f64, progress: &Dl<dyn Fn(f32)>) -> Ref<SkeletonRelief> {
let mut sw: Stopwatch = StopwatchV::StartNew();
let mut laps: StringBuilder = StringBuilderV::new();
let lapMs: Var<f64> = Var::new(0f64);
#[inline]
unsafe fn Lap(sw: &Stopwatch, laps: &StringBuilder, lapMs: &Var<f64>, stage: &Str) {
let mut now: f64 = ((*sw).Elapsed()).TotalMilliseconds();
{ let __b1 = { let __b2 = { let __b3 = { let __b4 = { let __b5 = (*laps).clone(); Fmt::fmt_(&(if (*laps).Length() > 0i32 { s!(", ") } else { s!("") }), "", __b5.s()); __b5 }; Fmt::fmt_(stage, "", __b4.s()); __b4 }; Fmt::fmt_(&32u16, "", __b3.s()); __b3 }; Fmt::fmt_(&to_str(&((now - (*lapMs.p())) / 1000f64), "0.00"), "", __b2.s()); __b2 }; Fmt::fmt_(&s!(" s"), "", __b1.s()); __b1 };
(*lapMs.p()) = now;
}
let mut rng: Ref<SkeletonRelief_Rng> = SkeletonRelief_Rng::new(seed);
let mut R: f64 = ((*(*P).RayonKm.p()) * 1000f64);
let mut H: f64 = heightM;
let mut jag: bool = (SkeletonRelief_Rng::Uniform(&*rng) < (*(*P).Dechiquete.p()));
let mut rv: Arr<f64> = (*ShapeModel_Roughness.p()).clone();
let mut rough: f64 = (*rv.at(SkeletonRelief_Rng::Integers(&*rng, 0i32, rv.Length())));
let mut ox: Arr<f64> = zero::<Arr<f64>>();
let mut oy: Arr<f64> = zero::<Arr<f64>>();
'l6: while (!SkeletonRelief::DrawOutline(&rng, rough, (&raw const ox).cast_mut(), (&raw const oy).cast_mut())) || (((SkeletonRelief::LongAxis(&ox, &oy) * R) * 3.141592653589793f64.sqrt()) > (*(*P).LongueurMaxM.p())) {
}
if SkeletonRelief_Rng::Uniform(&*rng) < 0.5f64 {
(ox.clone()).slice_mut().reverse();
(oy.clone()).slice_mut().reverse();
{
let mut i: i32 = 0i32;
'l7: while i < oy.Length() {
(*oy.at(i)) = (-(*oy.at(i)));
i += 1;
}
}
}
let mut ang: f64 = SkeletonRelief_Rng::Uniform_2(&*rng, 0f64, 6.283185307179586f64);
let mut ca: f64 = m::cos(ang);
let mut sa: f64 = m::sin(ang);
let mut scl: f64 = (R * 3.141592653589793f64.sqrt());
let mut xmin: f64 = f64::MAX;
let mut xmax: f64 = f64::MIN;
let mut ymin: f64 = f64::MAX;
let mut ymax: f64 = f64::MIN;
{
let mut i: i32 = 0i32;
'l8: while i < ox.Length() {
{
let mut x: f64 = ((((*ox.at(i)) * ca) - ((*oy.at(i)) * sa)) * scl);
let mut y: f64 = ((((*ox.at(i)) * sa) + ((*oy.at(i)) * ca)) * scl);
(*ox.at(i)) = x;
(*oy.at(i)) = y;
xmin = m::mind(xmin, x);
xmax = m::maxd(xmax, x);
ymin = m::mind(ymin, y);
ymax = m::maxd(ymax, y);
}
i += 1;
}
}
let mut sx: f64 = (0.5f64 * (xmin + xmax));
let mut sy: f64 = (0.5f64 * (ymin + ymax));
{
let mut i: i32 = 0i32;
'l9: while i < ox.Length() {
(*ox.at(i)) -= sx;
(*oy.at(i)) -= sy;
i += 1;
}
}
let mut size: f64 = (m::maxd((xmax - xmin), (ymax - ymin)) + 18000f64);
let mut n: i32 = ((m::f64_i32((m::mind(m::maxd(size, (3.6f64 * R)), 96000f64) / 60f64)) / 2i32) * 2i32);
let mut N: i32 = (n * n);
let mut maskBase: Arr<bool> = SkeletonRelief::RasterPolygon(&ox, &oy, n);
if jag {
SkeletonRelief::Ruggedize(&SkeletonRelief_Rng::new((seed ^ 16050846550218309633u64)), &ox, &oy, rough, (*rv.at(m::f64_i32((0.75f64 * ((rv.Length()) as f64))))), (*rv.at(m::f64_i32((0.9f64 * ((rv.Length()) as f64))))), scl);
}
let mut mask: Arr<bool> = (if jag { SkeletonRelief::RasterPolygon(&ox, &oy, n) } else { maskBase.clone() });
let mut dIn: Arr<f32> = Arr::<f32>::new(N);
let mut dOut: Arr<f32> = Arr::<f32>::new(N);
let mut near: Arr<i32> = Arr::<i32>::new(N);
let mut notMask: Arr<bool> = Arr::<bool>::new(N);
{
let mut c: i32 = 0i32;
'l10: while c < N {
(*notMask.at(c)) = (!(*mask.at(c)));
c += 1;
}
}
SkeletonRelief::Edt(&notMask, n, &dIn, &near);
SkeletonRelief::Edt(&mask, n, &dOut, &near);
let mut dmax: f64 = 0f64;
{
let mut c: i32 = 0i32;
'l11: while c < N {
(*dIn.at(c)) *= 60f32;
(*dOut.at(c)) *= 60f32;
if (*mask.at(c)) && (((*dIn.at(c)) as f64) > dmax) {
dmax = ((*dIn.at(c)) as f64);
}
c += 1;
}
}
let dPick: Boxed<Arr<f32>> = BoxedV::new(dIn.clone());
let dmaxPick: Boxed<f64> = BoxedV::new(dmax);
if jag {
(*dPick.p()) = Arr::<f32>::new(N);
{
let mut c: i32 = 0i32;
'l12: while c < N {
(*notMask.at(c)) = (!(*maskBase.at(c)));
c += 1;
}
}
SkeletonRelief::Edt(&notMask, n, &((*dPick.p()).clone()), &near);
(*dmaxPick.p()) = 0f64;
{
let mut c: i32 = 0i32;
'l13: while c < N {
(*(*dPick.p()).at(c)) *= 60f32;
if (*maskBase.at(c)) && (((*(*dPick.p()).at(c)) as f64) > (*dmaxPick.p())) {
(*dmaxPick.p()) = ((*(*dPick.p()).at(c)) as f64);
}
c += 1;
}
}
}
let mut tanSub: f64 = m::tan((((*(*P).PenteSousMarineDeg.p()) * 3.141592653589793f64) / 180f64));
{ let __q14 = (*progress).clone(); if !__q14.is_null() { (__q14.f())(0.03f32); } };
Lap(&sw, &laps, &lapMs, &s!("contour"));
let mut prof: Arr<f64> = (*ShapeModel_Profile.p()).clone();
let mut pmax: f64 = 0f64;
{
let __a15 = &prof;
let __n15 = __a15.Length();
let mut __i15 = 0i32;
'l15: while __i15 < __n15 {
let __x15 = __a15.ptr().add(__i15 as usize);
__i15 += 1;
let mut v: f64 = (*__x15);
pmax = m::maxd(pmax, v);
}
}
let mut rk: Arr<f64> = Arr::<f64>::new(12i32);
let mut pv: Arr<f64> = Arr::<f64>::new(12i32);
(*rk.at(0i32)) = 0f64;
(*pv.at(0i32)) = 0f64;
(*rk.at(11i32)) = 1f64;
(*pv.at(11i32)) = ((*prof.at(9i32)) / pmax);
{
let mut i: i32 = 0i32;
'l16: while i < 10i32 {
(*rk.at((i + 1i32))) = (((i as f64) + 0.5f64) / 10f64);
(*pv.at((i + 1i32))) = ((*prof.at(i)) / pmax);
i += 1;
}
}
let mut hm1: Arr<f32> = SkeletonRelief::SmoothField(SkeletonRelief_Rng::Next(&*rng), n, 40f64);
let mut hm2: Arr<f32> = SkeletonRelief::SmoothField(SkeletonRelief_Rng::Next(&*rng), n, 16.666666666666664f64);
let mut hmod: Arr<f32> = Arr::<f32>::new(N);
let mut taper: Arr<f32> = Arr::<f32>::new(N);
let mut ho: Arr<f64> = Arr::<f64>::new(N);
{
let mut c: i32 = 0i32;
'l17: while c < N {
(*hmod.at(c)) = (((1f64 + (0.18f64 * ((*hm1.at(c)) as f64))) + (0.06f64 * ((*hm2.at(c)) as f64))) as f32);
(*taper.at(c)) = (m::pow(m::clampd((((*dIn.at(c)) as f64) / (0.3f64 * dmax)), 0f64, 1f64), 0.7f64) as f32);
(*ho.at(c)) = (((H * (*(*P).Socle.p())) * SkeletonRelief::Interp((((*dIn.at(c)) as f64) / dmax), &rk, &pv)) * ((*hmod.at(c)) as f64));
c += 1;
}
}
hm1 = zero::<Arr<f32>>();
hm2 = zero::<Arr<f32>>();
let mut want: f64 = (*(*ShapeModel_SummitD.p()).at(SkeletonRelief_Rng::Integers(&*rng, 0i32, (*ShapeModel_SummitD.p()).Length())));
let mut top: i32 = SkeletonRelief::PickCell(&rng, N, &({ let maskBase = maskBase.clone(); let dPick = dPick.clone(); let dmaxPick = dmaxPick.clone(); Dl::<dyn Fn(i32) -> bool>::new(std::sync::Arc::new(move |c: i32| -> bool { ((*maskBase.at(c)) && (m::absd(((((*(*dPick.p()).at(c)) as f64) / (*dmaxPick.p())) - want)) < 0.04f64))
 })) }));
if top < 0i32 {
top = 0i32;
{
let mut c: i32 = 0i32;
'l18: while c < N {
if (*(*dPick.p()).at(c)) > (*(*dPick.p()).at(top)) {
top = c;
}
c += 1;
}
}
}
let mut yx: f64 = SkeletonRelief::CellX(top, n);
let mut yz: f64 = SkeletonRelief::CellZ(top, n);
let mut L: f64 = (3.141592653589793f64.sqrt() * R);
let mut olds: List<(f64, f64)> = ListV::<(f64, f64)>::new();
let mut nOld: i32 = (if SkeletonRelief_Rng::Uniform(&*rng) < 0.6f64 { 1i32 } else { 2i32 });
{
let mut o: i32 = 0i32;
'l19: while o < nOld {
{
let mut c0: i32 = SkeletonRelief::PickCell(&rng, N, &({ let maskBase = maskBase.clone(); let dPick = dPick.clone(); let dmaxPick = dmaxPick.clone(); let olds = olds.clone(); Dl::<dyn Fn(i32) -> bool>::new(std::sync::Arc::new(move |c: i32| -> bool { if (!(*maskBase.at(c))) || (((*(*dPick.p()).at(c)) as f64) <= (0.45f64 * (*dmaxPick.p()))) {
return false;
}
let mut x: f64 = SkeletonRelief::CellX(c, n);
let mut z: f64 = SkeletonRelief::CellZ(c, n);
if (((x - yx) * (x - yx)) + ((z - yz) * (z - yz))).sqrt() <= (0.45f64 * L) {
return false;
}
{
let __a20 = &olds;
let mut __i20 = 0i32;
'l20: while __i20 < __a20.Count() {
let __x20 = __a20.at(__i20);
__i20 += 1;
let mut px: f64 = (*__x20).0;
let mut pz: f64 = (*__x20).1;

if (((x - px) * (x - px)) + ((z - pz) * (z - pz))).sqrt() <= (0.35f64 * L) {
return false;
}
}
}
return true;

unreachable!()
 })) }));
if c0 < 0i32 {
break 'l19;
}
olds.Add((SkeletonRelief::CellX(c0, n), SkeletonRelief::CellZ(c0, n)));
}
o += 1;
}
}
if olds.Count() == 0i32 {
let mut best: i32 = (-1i32);
let mut bs: f64 = 0f64;
{
let mut c: i32 = 0i32;
'l21: while c < N {
'c21: {
if (!(*maskBase.at(c))) || (((*(*dPick.p()).at(c)) as f64) <= (0.25f64 * (*dmaxPick.p()))) {
break 'c21;
}
let mut x: f64 = (SkeletonRelief::CellX(c, n) - yx);
let mut z: f64 = (SkeletonRelief::CellZ(c, n) - yz);
let mut sc: f64 = (((x * x) + (z * z)).sqrt() * ((*(*dPick.p()).at(c)) as f64));
if sc > bs {
bs = sc;
best = c;
}
}
c += 1;
}
}
if best >= 0i32 {
olds.Add((SkeletonRelief::CellX(best, n), SkeletonRelief::CellZ(best, n)));
}
}
let mut soft: Arr<f32> = SkeletonRelief::SmoothField(SkeletonRelief_Rng::Next(&*rng), n, 40f64);
let mut k2: Arr<f32> = SkeletonRelief::SmoothField(SkeletonRelief_Rng::Next(&*rng), n, 13.333333333333334f64);
let mut kfField: Arr<f32> = Arr::<f32>::new(N);
let mut hard01: Arr<f32> = Arr::<f32>::new(N);
{
let mut c: i32 = 0i32;
'l22: while c < N {
(*kfField.at(c)) = (m::exp((((*(*P).Durete.p()) * ((*soft.at(c)) as f64)) + (0.35f64 * ((*k2.at(c)) as f64)))) as f32);
(*hard01.at(c)) = (m::clampd((((-0.6f64) * ((*soft.at(c)) as f64)) - 0.1f64), 0f64, 1f64) as f32);
c += 1;
}
}
soft = zero::<Arr<f32>>();
k2 = zero::<Arr<f32>>();
let mut low: f64 = ((*(*P).MerBasseM.p()) * (if jag { 2f64 } else { 1f64 }));
let mut core: Arr<f32> = Arr::<f32>::new(N);
let mut rim: Arr<f32> = Arr::<f32>::new(N);
{
let __a23 = &olds;
let mut __i23 = 0i32;
'l23: while __i23 < __a23.Count() {
let __x23 = __a23.at(__i23);
__i23 += 1;
let mut vx: f64 = (*__x23).0;
let mut vz: f64 = (*__x23).1;

let mut Ro: f64 = (SkeletonRelief_Rng::Uniform_2(&*rng, 0.9f64, 1.4f64) * dmax);
let mut Ho: f64 = (H * SkeletonRelief_Rng::Uniform_2(&*rng, (*(*P).VieuxHauteurMin.p()), (*(*P).VieuxHauteurMax.p())));
let mut st: Ref<SkeletonRelief_Stretch> = SkeletonRelief_Stretch::new(&rng, Ro);
let mut rcore: f64 = (0.35f64 * Ro);
parallel_for(0i32, n, 0, |r: i32| { {
let mut c: i32 = (r * n);
let mut e: i32 = (c + n);
'l24: while c < e {
{
let mut dx: f64 = (SkeletonRelief::CellX(c, n) - vx);
let mut dz: f64 = (SkeletonRelief::CellZ(c, n) - vz);
let mut v: f64 = (((Ho * m::pow(m::clampd((1f64 - SkeletonRelief_Stretch::R(&*st, dx, dz)), 0f64, 1f64), (*(*P).P.p()))) * ((*taper.at(c)) as f64)) * ((*hmod.at(c)) as f64));
if v > (*ho.at(c)) {
(*ho.at(c)) = v;
}
let mut rr: f64 = ((dx * dx) + (dz * dz)).sqrt();
(*core.at(c)) += m::exp(((-(rr / rcore)) * (rr / rcore))) as f32;
let mut q: f64 = ((rr - (1.4f64 * rcore)) / (0.45f64 * rcore));
(*rim.at(c)) += m::exp(((-q) * q)) as f32;
}
c += 1;
}
}
 });
}
}
{
let mut c: i32 = 0i32;
'l25: while c < N {
(*ho.at(c)) = (if (*mask.at(c)) { m::maxd((*ho.at(c)), 1f64) } else { ((((-(*dOut.at(c))) as f64) * tanSub) - 0.5f64) });
c += 1;
}
}
if (olds.Count() > 0i32) && (SkeletonRelief_Rng::Uniform(&*rng) < (*(*P).Plateaux.p())) {
let mut mx: f64 = 0f64;
{
let mut c: i32 = 0i32;
'l26: while c < N {
if (*mask.at(c)) {
mx = m::maxd(mx, (*ho.at(c)));
}
c += 1;
}
}
let mut lvl: f64 = (mx * SkeletonRelief_Rng::Uniform_2(&*rng, 0.78f64, 0.9f64));
{
let mut c: i32 = 0i32;
'l27: while c < N {
if (*mask.at(c)) && ((*ho.at(c)) > lvl) {
(*ho.at(c)) = (lvl + (((*ho.at(c)) - lvl) * 0.12f64));
}
c += 1;
}
}
}
SkeletonRelief::GaussReflect(&ho, n, 1f64);
SkeletonRelief::SeedNoise(&rng, P, &ho, n, H);
SkeletonRelief::Border(&ho, n, low);
{ let __q28 = (*progress).clone(); if !__q28.is_null() { (__q28.f())(0.06f32); } };
Lap(&sw, &laps, &lapMs, &s!("vieux volcans"));
let mut kfOld: Arr<f32> = Arr::<f32>::new(N);
let mut tanOld: Arr<f32> = Arr::<f32>::new(N);
{
let mut c: i32 = 0i32;
'l29: while c < N {
{
(*kfOld.at(c)) = ((*kfField.at(c)) * ((1f64 + ((*(*P).Coeur.p()) * (m::clampf((*core.at(c)), 0f32, 1f32) as f64))) as f32));
let mut hard: f64 = m::clampd(m::maxd(((*hard01.at(c)) as f64), (0.85f64 * (m::clampf((*rim.at(c)), 0f32, 1f32) as f64))), 0f64, 1f64);
(*tanOld.at(c)) = (m::tan(((((*(*P).PenteLimiteDeg.p()) + (((*(*P).PenteDureDeg.p()) - (*(*P).PenteLimiteDeg.p())) * hard)) * 3.141592653589793f64) / 180f64)) as f32);
}
c += 1;
}
}
core = zero::<Arr<f32>>();
rim = zero::<Arr<f32>>();
let mut h: Arr<f64> = Arr::<f64>::new(N);
let mut land0: Arr<bool> = Arr::<bool>::new(N);
let mut seaFeat: Arr<bool> = Arr::<bool>::new(N);
{
let mut c: i32 = 0i32;
'l30: while c < N {
(*h.at(c)) = ((*ho.at(c)) + low);
(*land0.at(c)) = ((*h.at(c)) > 0f64);
(*seaFeat.at(c)) = (!(*land0.at(c)));
c += 1;
}
}
let mut dCoast: Arr<f32> = Arr::<f32>::new(N);
SkeletonRelief::Edt(&seaFeat, n, &dCoast, &near);
let mut sfr: Arr<f32> = SkeletonRelief::SmoothField(SkeletonRelief_Rng::Next(&*rng), n, 26.666666666666668f64);
let mut recul: Arr<f32> = Arr::<f32>::new(N);
{
let mut c: i32 = 0i32;
'l31: while c < N {
(*dCoast.at(c)) *= 60f32;
(*recul.at(c)) = ((((*(*P).ReculM.p()) * 1.4f64) * m::clampd((0.8f64 + (1.2f64 * ((*sfr.at(c)) as f64))), 0f64, 3f64)) as f32);
c += 1;
}
}
let mut kfo: Arr<f32> = SkeletonRelief::Normalised(&kfOld, &land0);
let mut ref1: Arr<f64> = h.Clone_();
let mut v1: f64 = SkeletonRelief::Volume(&ref1);
let mut work: Ref<SkeletonRelief_Work> = SkeletonRelief_Work::new(N);
let mut sea: Arr<bool> = Arr::<bool>::new(N);
Lap(&sw, &laps, &lapMs, &s!("préparation"));
let mut rem1: f64 = SkeletonRelief::ErodeUntil(&h, &ref1, ((*(*P).VieuxVolume.p()) * v1), (*(*P).Pas.p()), P, &(zero::<Arr<f32>>()), &kfo, &tanOld, n, &land0, &dCoast, &recul, &work, &sea, &({ let progress = (*progress).clone(); let P = (*P).clone(); Dl::<dyn Fn(i32)>::new(std::sync::Arc::new(move |d: i32| { { let __q32 = progress.clone(); if !__q32.is_null() { (__q32.f())((0.06f32 + ((0.5f32 * (d as f32)) / ((*P.Pas.p()) as f32)))); } };
 })) }));
kfo = zero::<Arr<f32>>();
let mut steps1: i32 = (*work.Steps.p());
Lap(&sw, &laps, &lapMs, &({ let mut __s = String::new(); __s.push_str("érosion 1 ("); Fmt::fmt_(&steps1, "", &mut __s); __s.push_str(" pas)");  Str::new(&__s) }));
let mut Ry: f64 = (SkeletonRelief_Rng::Uniform_2(&*rng, (*(*P).JeuneRayonMin.p()), (*(*P).JeuneRayonMax.p())) * dmax);
let mut sty: Ref<SkeletonRelief_Stretch> = SkeletonRelief_Stretch::new(&rng, Ry);
let mut hy: Arr<f64> = Arr::<f64>::new(N);
let mut hasYoung: bool = ((*(*P).JeuneHauteur.p()) > 0f64);
{
let mut c: i32 = 0i32;
'l33: while c < N {
(*hy.at(c)) = (((H * (*(*P).JeuneHauteur.p())) * m::pow(m::clampd((1f64 - SkeletonRelief_Stretch::R(&*sty, (SkeletonRelief::CellX(c, n) - yx), (SkeletonRelief::CellZ(c, n) - yz))), 0f64, 1f64), (*(*P).P.p()))) * ((*taper.at(c)) as f64));
c += 1;
}
}
SkeletonRelief::GaussReflect(&hy, n, 1f64);
let mut noisy: Arr<f64> = Arr::<f64>::new(N);
{
let mut c: i32 = 0i32;
'l34: while c < N {
(*noisy.at(c)) = m::maxd((*hy.at(c)), 0.5f64);
c += 1;
}
}
SkeletonRelief::SeedNoise(&rng, P, &noisy, n, H);
let mut youngTop: Arr<bool> = Arr::<bool>::new(N);
let mut hStart0: Arr<f64> = Arr::<f64>::new(N);
{
let mut c: i32 = 0i32;
'l35: while c < N {
{
let mut on: bool = ((*mask.at(c)) && ((*hy.at(c)) > 0f64));
let mut y: f64 = (if on { ((*noisy.at(c)) + low) } else { f64::NEG_INFINITY });
(*youngTop.at(c)) = (y > ((*h.at(c)) + 0.5f64));
if (*youngTop.at(c)) {
(*h.at(c)) = y;
}
(*hStart0.at(c)) = m::maxd((*ho.at(c)), (if on { (y - low) } else { f64::NEG_INFINITY }));
}
c += 1;
}
}
hy = zero::<Arr<f64>>();
noisy = zero::<Arr<f64>>();
ho = zero::<Arr<f64>>();
taper = zero::<Arr<f32>>();
hmod = zero::<Arr<f32>>();
SkeletonRelief::Border(&h, n, low);
let mut kf3: Arr<f32> = Arr::<f32>::new(N);
let mut tan3: Arr<f32> = Arr::<f32>::new(N);
let mut rain: Arr<f64> = Arr::<f64>::new(N);
let mut land3: Arr<bool> = Arr::<bool>::new(N);
{
let mut c: i32 = 0i32;
'l36: while c < N {
(*kf3.at(c)) = (if (*youngTop.at(c)) { (*kfField.at(c)) } else { (*kfOld.at(c)) });
(*tan3.at(c)) = (if (*youngTop.at(c)) { (m::tan(((((*(*P).PenteLimiteDeg.p()) + (((*(*P).PenteDureDeg.p()) - (*(*P).PenteLimiteDeg.p())) * ((*hard01.at(c)) as f64))) * 3.141592653589793f64) / 180f64)) as f32) } else { (*tanOld.at(c)) });
(*rain.at(c)) = (if (*youngTop.at(c)) { (*(*P).Permeable.p()) } else { 1f64 });
(*land3.at(c)) = ((*h.at(c)) > 0f64);
(*seaFeat.at(c)) = (!(*land3.at(c)));
c += 1;
}
}
kfField = zero::<Arr<f32>>();
kfOld = zero::<Arr<f32>>();
tanOld = zero::<Arr<f32>>();
hard01 = zero::<Arr<f32>>();
SkeletonRelief::GaussReflect(&rain, n, 5f64);
let mut rainF: Arr<f32> = Arr::<f32>::new(N);
{
let mut c: i32 = 0i32;
'l37: while c < N {
(*rainF.at(c)) = ((*rain.at(c)) as f32);
c += 1;
}
}
rain = zero::<Arr<f64>>();
SkeletonRelief::Edt(&seaFeat, n, &dCoast, &near);
sfr = SkeletonRelief::SmoothField(SkeletonRelief_Rng::Next(&*rng), n, 26.666666666666668f64);
{
let mut c: i32 = 0i32;
'l38: while c < N {
(*dCoast.at(c)) *= 60f32;
(*recul.at(c)) = ((((*(*P).ReculM.p()) * (if (*youngTop.at(c)) { 0.3f64 } else { 0.6f64 })) * m::clampd((0.8f64 + (1.2f64 * ((*sfr.at(c)) as f64))), 0f64, 3f64)) as f32);
c += 1;
}
}
sfr = zero::<Arr<f32>>();
let mut kf3n: Arr<f32> = SkeletonRelief::Normalised(&kf3, &land3);
let mut ref3: Arr<f64> = h.Clone_();
let mut v3: f64 = SkeletonRelief::Volume(&ref3);
Lap(&sw, &laps, &lapMs, &s!("volcan jeune"));
let mut rem3: f64 = SkeletonRelief::ErodeUntil(&h, &ref3, ((*(*P).JeuneVolume.p()) * v3), ((*(*P).Pas.p()) / 2i32), P, &rainF, &kf3n, &tan3, n, &land3, &dCoast, &recul, &work, &sea, &({ let progress = (*progress).clone(); let P = (*P).clone(); Dl::<dyn Fn(i32)>::new(std::sync::Arc::new(move |d: i32| { { let __q39 = progress.clone(); if !__q39.is_null() { (__q39.f())((0.56f32 + ((0.3f32 * (d as f32)) / (((*P.Pas.p()) / 2i32) as f32)))); } };
 })) }));
let mut steps2: i32 = (*work.Steps.p());
let mut flowCalls: i32 = (*work.FlowCalls.p());
let mut flowS: f64 = (((*work.FlowTicks.p()) as f64) / (1000000000i64 as f64));
Lap(&sw, &laps, &lapMs, &({ let mut __s = String::new(); __s.push_str("érosion 2 ("); Fmt::fmt_(&steps2, "", &mut __s); __s.push_str(" pas)");  Str::new(&__s) }));
work = zero::<Ref<SkeletonRelief_Work>>();
kf3 = zero::<Arr<f32>>();
kf3n = zero::<Arr<f32>>();
tan3 = zero::<Arr<f32>>();
rainF = zero::<Arr<f32>>();
dCoast = zero::<Arr<f32>>();
recul = zero::<Arr<f32>>();
{
let mut c: i32 = 0i32;
'l40: while c < N {
(*h.at(c)) -= low;
c += 1;
}
}
let mut landNow: Arr<bool> = Arr::<bool>::new(N);
{
let mut c: i32 = 0i32;
'l41: while c < N {
(*landNow.at(c)) = ((*h.at(c)) > 0f64);
c += 1;
}
}
SkeletonRelief::FillHoles(&h, &landNow, n);
Lap(&sw, &laps, &lapMs, &s!("creux noyés"));
let mut rngF: Ref<SkeletonRelief_Rng> = SkeletonRelief_Rng::new((seed ^ 17369908773744803842u64));
let mut vents: Ref<SkeletonRelief_Vents> = SkeletonRelief_Vents::new(&rngF, &h, n, yx, yz, Ry);
let mut ridge: Arr<f64> = Arr::<f64>::new(N);
let mut nFlows: i32 = SkeletonRelief_Rng::Integers(&*rngF, 6i32, 15i32);
let mut nCones: i32 = SkeletonRelief_Rng::Integers(&*rngF, 12i32, 36i32);
nFlows = m::f64_i32(((((nFlows as f64) * (*(*P).Coulees.p())) * (if hasYoung { 1f64 } else { 0f64 })).round_ties_even()));
nCones = m::f64_i32((((nCones as f64) * (*(*P).ConesScories.p())).round_ties_even()));
let mut rngC: Ref<SkeletonRelief_Rng> = SkeletonRelief_Rng::new((seed ^ 13899515824948903939u64));
let mut flows: i32 = SkeletonRelief::LavaFlows(&rngF, &h, n, &vents, (nFlows * (if jag { 2i32 } else { 1i32 })), (if jag { 2f64 } else { 1f64 }), &ridge);
let mut cones: i32 = SkeletonRelief::CinderCones(&rngC, &h, n, &SkeletonRelief_Vents::new(&rngC, &h, n, yx, yz, Ry), nCones, &youngTop);
ridge = zero::<Arr<f64>>();
Lap(&sw, &laps, &lapMs, &s!("coulées et cônes"));
SkeletonRelief::FillBasins(&h, n, &(zero::<Arr<bool>>()));
Lap(&sw, &laps, &lapMs, &s!("hautes plaines"));
if (((*(*P).Comblement.p()) < 1f64) && (low > 0f64)) && (!jag) {
SkeletonRelief::FillDrownedHeads(&h, n, low, (*(*P).Comblement.p()));
}
SkeletonRelief::ShelfSmooth(&h, n, &rng);
Lap(&sw, &laps, &lapMs, &s!("fonds de baies, avant-côte"));
let mut caldera: bool = false;
let mut lake: bool = false;
let mut wantCaldera: bool = (SkeletonRelief_Rng::Uniform(&*rng) < (*(*P).Caldeira.p()));
let mut rcal: f64 = ((SkeletonRelief_Rng::Uniform_2(&*rng, 0.12f64, 0.22f64) * (*dmaxPick.p())) * 1.4f64);
let mut keep: Arr<bool> = Arr::<bool>::new(N);
if wantCaldera && hasYoung {
let __t42 = SkeletonRelief::Caldera(&SkeletonRelief_Rng::new((seed ^ 14564051444366835716u64)), P, &h, n, yx, yz, rcal, &keep); caldera = __t42.0; lake = __t42.1; 
}
if (!caldera) && hasYoung {
SkeletonRelief::SummitCone(&SkeletonRelief_Rng::new((seed ^ 6633239301163319302u64)), P, &h, n, yx, yz);
}
if !lake {
let mut rngM: Ref<SkeletonRelief_Rng> = SkeletonRelief_Rng::new((seed ^ 4224939400426946565u64));
let mut where_: Arr<bool> = youngTop.clone();
if !hasYoung {
where_ = Arr::<bool>::new(N);
{
let mut c: i32 = 0i32;
'l43: while c < N {
(*where_.at(c)) = ((*h.at(c)) > 200f64);
c += 1;
}
}
}
lake = SkeletonRelief::Maar(&rngM, &h, n, &SkeletonRelief_Vents::new(&rngM, &h, n, yx, yz, Ry), &where_, &keep, (*(*P).MaarPenteMaxDeg.p()));
}
Lap(&sw, &laps, &lapMs, &s!("caldeira, maar"));
let mut valleyLakes: i32 = 0i32;
if (*(*P).Spectacle.p()) {
let mut rngS: Ref<SkeletonRelief_Rng> = SkeletonRelief_Rng::new((seed ^ 6623804125060530183u64));
SkeletonRelief::HeroMassif(&rngS, &h, n);
SkeletonRelief::Sharpen(&h, n, &keep);
valleyLakes = SkeletonRelief::ValleyLakes(&rngS, &h, n, &keep, SkeletonRelief_Rng::Integers(&*rngS, 2i32, 5i32));
lake = lake | (valleyLakes > 0i32);
Lap(&sw, &laps, &lapMs, &s!("spectaculaire"));
}
SkeletonRelief::AlluvialRise(&h, n, &keep);
if (*(*P).GrainM.p()) > 0f64 {
SkeletonRelief::Grain(&h, n, &rng, (*(*P).GrainM.p()));
}
SkeletonRelief::FillBasins(&h, n, &keep);
{ let __q44 = (*progress).clone(); if !__q44.is_null() { (__q44.f())(0.95f32); } };
Lap(&sw, &laps, &lapMs, &s!("grain"));
let mut hf: Arr<f32> = Arr::<f32>::new(N);
{
let mut c: i32 = 0i32;
'l45: while c < N {
(*hf.at(c)) = SkeletonRelief::Quantize((*h.at(c)));
c += 1;
}
}
let mut v0: f64 = 0f64;
{
let mut c: i32 = 0i32;
'l46: while c < N {
if (*hStart0.at(c)) > 0f64 {
v0 += (*hStart0.at(c));
}
c += 1;
}
}
let mut after: f64 = 0f64;
{
let mut c: i32 = 0i32;
'l47: while c < N {
if (*h.at(c)) > 0f64 {
after += (*h.at(c));
}
c += 1;
}
}
let mut rel: Ref<SkeletonRelief> = { let mut __o48 = SkeletonRelief::new(n, &hf); (*__o48.Centres.p()) = (1i32 + olds.Count());(*__o48.HeightTarget.p()) = heightM;(*__o48.Removed.p()) = (if v0 > 0f64 { m::maxd(0f64, (1f64 - (after / v0))) } else { 0f64 });(*__o48.Rugged.p()) = jag;(*__o48.HasCaldera.p()) = caldera;(*__o48.CraterLake.p()) = lake;(*__o48.Flows.p()) = flows;(*__o48.Cones.p()) = cones;(*__o48.Spectacle.p()) = (*(*P).Spectacle.p());(*__o48.ValleyLakeCount.p()) = valleyLakes;(*__o48.OldRemoved.p()) = (if v1 > 0f64 { (rem1 / v1) } else { 0f64 });(*__o48.YoungRemoved.p()) = (if v3 > 0f64 { (rem3 / v3) } else { 0f64 });__o48 };
SkeletonRelief::Measure(&*rel);
Lap(&sw, &laps, &lapMs, &s!("fin"));
(*rel.Seconds.p()) = (sw.Elapsed()).TotalSeconds();
put_in(&raw mut (*rel.Timings.p()), rel.is_shared(), laps.ToString());
(*rel.ErodeSteps1.p()) = steps1;
(*rel.ErodeSteps2.p()) = steps2;
(*rel.FlowCalls.p()) = flowCalls;
(*rel.FlowSeconds.p()) = flowS;
(*rel.YoungTopX.p()) = yx;
(*rel.YoungTopZ.p()) = yz;
{ let __q49 = (*progress).clone(); if !__q49.is_null() { (__q49.f())(1f32); } };
return rel;

unreachable!()
}
/// SkeletonRelief.cs:1582
#[inline]
pub unsafe fn CellX(c: i32, n: i32) -> f64 {
(((((c % n) as f64) + 0.5f64) * 60f64) - (((n as f64) * 60f64) / 2f64))
}
/// SkeletonRelief.cs:1583
#[inline]
pub unsafe fn CellZ(c: i32, n: i32) -> f64 {
((((n as f64) * 60f64) / 2f64) - ((((c / n) as f64) + 0.5f64) * 60f64))
}
/// SkeletonRelief.cs:1585
#[inline]
pub unsafe fn Interp(x: f64, xs: &Arr<f64>, ys: &Arr<f64>) -> f64 {
if x <= (*(*xs).at(0i32)) {
return (*(*ys).at(0i32));
}
{
let mut i: i32 = 1i32;
'l1: while i < (*xs).Length() {
if x <= (*(*xs).at(i)) {
return ((*(*ys).at((i - 1i32))) + ((((*(*ys).at(i)) - (*(*ys).at((i - 1i32)))) * (x - (*(*xs).at((i - 1i32))))) / ((*(*xs).at(i)) - (*(*xs).at((i - 1i32))))));
}
i += 1;
}
}
return (*(*ys).last(1i32));

unreachable!()
}
/// SkeletonRelief.cs:1593
#[inline]
pub unsafe fn PickCell(rng: &Ref<SkeletonRelief_Rng>, N: i32, ok: &Dl<dyn Fn(i32) -> bool>) -> i32 {
let mut idx: List<i32> = ListV::<i32>::new();
{
let mut c: i32 = 0i32;
'l1: while c < N {
if ((*ok).f())(c) {
idx.Add(c);
}
c += 1;
}
}
return (if idx.Count() == 0i32 { (-1i32) } else { (*idx.at(SkeletonRelief_Rng::Integers(&*(*rng), 0i32, idx.Count()))) });

unreachable!()
}
/// SkeletonRelief.cs:1600
#[inline]
pub unsafe fn Border(h: &Arr<f64>, n: i32, low: f64) {
{
let mut r: i32 = 0i32;
'l1: while r < n {
{
{
let mut c: i32 = 0i32;
'l2: while c < n {
if (((r < 2i32) || (c < 2i32)) || (r >= (n - 2i32))) || (c >= (n - 2i32)) {
(*(*h).at(((r * n) + c))) = m::mind((*(*h).at(((r * n) + c))), ((-low) - 1f64));
}
c += 1;
}
}
}
r += 1;
}
}
}
/// SkeletonRelief.cs:1608
#[inline]
pub unsafe fn Volume(h: &Arr<f64>) -> f64 {
let mut v: f64 = 0f64;
{
let __a1 = h;
let __n1 = __a1.Length();
let mut __i1 = 0i32;
'l1: while __i1 < __n1 {
let __x1 = __a1.ptr().add(__i1 as usize);
__i1 += 1;
let mut x: f64 = (*__x1);
if x > 0f64 {
v += x;
}
}
}
return v;

unreachable!()
}
/// SkeletonRelief.cs:1615
#[inline]
pub unsafe fn Normalised(kf: &Arr<f32>, land: &Arr<bool>) -> Arr<f32> {
let mut s_: f64 = 0f64;
let mut cnt: i64 = 0i64;
{
let mut c: i32 = 0i32;
'l1: while c < (*kf).Length() {
if (*(*land).at(c)) {
s_ += (*(*kf).at(c)) as f64;
cnt += 1;
}
c += 1;
}
}
let mut k: f32 = ((if cnt > 0i64 { ((cnt as f64) / s_) } else { 1f64 }) as f32);
let mut o: Arr<f32> = Arr::<f32>::new((*kf).Length());
{
let mut c: i32 = 0i32;
'l2: while c < (*kf).Length() {
(*o.at(c)) = ((*(*kf).at(c)) * k);
c += 1;
}
}
return o;

unreachable!()
}
/// SkeletonRelief.cs:1626
#[inline]
pub unsafe fn SeedNoise(rng: &Ref<SkeletonRelief_Rng>, P: &Ref<SkeletonRelief_Params>, h: &Arr<f64>, n: i32, H: f64) {
let mut amp: f64 = ((*(*P).BruitM.p()) * m::pow(m::maxd(1f64, (H / 1500f64)), 0.8f64));
let mut a: Arr<f32> = SkeletonRelief::SmoothField(SkeletonRelief_Rng::Next(&*(*rng)), n, 20f64);
let mut b: Arr<f32> = SkeletonRelief::SmoothField(SkeletonRelief_Rng::Next(&*(*rng)), n, 6.666666666666667f64);
let mut d: Arr<f32> = SkeletonRelief::SmoothField(SkeletonRelief_Rng::Next(&*(*rng)), n, 2f64);
{
let mut c: i32 = 0i32;
'l1: while c < (*h).Length() {
if (*(*h).at(c)) > 0f64 {
(*(*h).at(c)) += ((((((*a.at(c)) as f64) * amp) * 1.3f64) + (((*b.at(c)) as f64) * amp)) + ((((*d.at(c)) as f64) * amp) * 0.35f64)) * m::clampd(((*(*h).at(c)) / 50f64), 0f64, 1f64);
}
c += 1;
}
}
}
}
/// SkeletonRelief.cs:1637
pub struct SkeletonRelief_Wobble {
pub _a: F<Arr<f64>>,
pub _ph: F<Arr<f64>>,
}
impl Body for SkeletonRelief_Wobble {
fn mark(&self, r: &mut Region) { self._a.mark(r); self._ph.mark(r); }
}
impl SkeletonRelief_Wobble {
pub unsafe fn make() -> Ref<SkeletonRelief_Wobble> {
let __o: Ref<SkeletonRelief_Wobble> = Ref::new(zero());
__o
}
}

impl SkeletonRelief_Wobble {
/// SkeletonRelief.cs:1640
#[inline]
pub unsafe fn new(rng: &Ref<SkeletonRelief_Rng>, k: i32, amp: f64) -> Ref<SkeletonRelief_Wobble> {
let __made: Ref<SkeletonRelief_Wobble> = SkeletonRelief_Wobble::make();
let this: &SkeletonRelief_Wobble = &*__made;
put_in(&raw mut (*this._a.p()), shared_in(this), Arr::<f64>::new(k));
put_in(&raw mut (*this._ph.p()), shared_in(this), Arr::<f64>::new(k));
{
let mut j: i32 = 0i32;
'l1: while j < k {
{
{ let __a2 = &(*this._a.p()); let __a2i = j; let __a2v = ((SkeletonRelief_Rng::Normal(&*(*rng), 0f64, 1f64) * amp) / ((j + 1i32) as f64)); *__a2.at(__a2i) = __a2v; }
}
j += 1;
}
}
{
let mut j: i32 = 0i32;
'l3: while j < k {
{
{ let __a4 = &(*this._ph.p()); let __a4i = j; let __a4v = SkeletonRelief_Rng::Uniform_2(&*(*rng), 0f64, 6.283185307179586f64); *__a4.at(__a4i) = __a4v; }
}
j += 1;
}
}
__made
}
/// SkeletonRelief.cs:1646
#[inline]
pub unsafe fn At(this: &SkeletonRelief_Wobble, th: f64) -> f64 {
let mut s_: f64 = 0f64;
{
let mut j: i32 = 0i32;
'l1: while j < (*this._a.p()).Length() {
s_ += (*(*this._a.p()).at(j)) * m::cos(((((j + 1i32) as f64) * th) + (*(*this._ph.p()).at(j))));
j += 1;
}
}
return s_;

unreachable!()
}
}
/// SkeletonRelief.cs:1655
pub struct SkeletonRelief_Stretch {
pub _e: F<f64>,
pub _ca: F<f64>,
pub _sa: F<f64>,
pub _radius: F<f64>,
pub _w: F<Ref<SkeletonRelief_Wobble>>,
}
impl Body for SkeletonRelief_Stretch {
fn mark(&self, r: &mut Region) { self._w.mark(r); }
}
impl SkeletonRelief_Stretch {
pub unsafe fn make() -> Ref<SkeletonRelief_Stretch> {
let __o: Ref<SkeletonRelief_Stretch> = Ref::new(zero());
__o
}
}

impl SkeletonRelief_Stretch {
/// SkeletonRelief.cs:1659
#[inline]
pub unsafe fn new(rng: &Ref<SkeletonRelief_Rng>, radius: f64) -> Ref<SkeletonRelief_Stretch> {
let __made: Ref<SkeletonRelief_Stretch> = SkeletonRelief_Stretch::make();
let this: &SkeletonRelief_Stretch = &*__made;
(*this._e.p()) = SkeletonRelief_Rng::Uniform_2(&*(*rng), 1f64, 1.8f64);
let mut a: f64 = SkeletonRelief_Rng::Uniform_2(&*(*rng), 0f64, 3.141592653589793f64);
(*this._ca.p()) = m::cos(a);
(*this._sa.p()) = m::sin(a);
put_in(&raw mut (*this._w.p()), shared_in(this), SkeletonRelief_Wobble::new(rng, 5i32, 0.18f64));
(*this._radius.p()) = radius;
__made
}
/// SkeletonRelief.cs:1667
#[inline]
pub unsafe fn R(this: &SkeletonRelief_Stretch, dx: f64, dz: f64) -> f64 {
let mut u: f64 = ((dx * (*this._ca.p())) + (dz * (*this._sa.p())));
let mut v: f64 = (((-dx) * (*this._sa.p())) + (dz * (*this._ca.p())));
let mut se: f64 = (*this._e.p()).sqrt();
return ((((u / se) * (u / se)) + ((v * se) * (v * se))).sqrt() / ((*this._radius.p()) * (1f64 + SkeletonRelief_Wobble::At(&*(*this._w.p()), m::atan2(v, u)))));

unreachable!()
}
}
impl SkeletonRelief {
/// SkeletonRelief.cs:1678
pub unsafe fn DrawOutline(rng: &Ref<SkeletonRelief_Rng>, rough: f64, x: *mut Arr<f64>, y: *mut Arr<f64>) -> bool {
let mut K: i32 = 40i32;
let mut M: i32 = 512i32;
let mut W: i32 = ((2i32 * K) + 1i32);
let mut D: i32 = (2i32 * W);
let mut mean: Arr<f64> = (*ShapeModel_Mean.p()).clone();
let mut comp: Arr<f64> = (*ShapeModel_Components.p()).clone();
(*x) = zero::<Arr<f64>>();
(*y) = zero::<Arr<f64>>();
{
let mut t: i32 = 0i32;
'l1: while t < 40i32 {
'c1: {
let mut v: Arr<f64> = mean.Clone_();
{
let mut m_: i32 = 0i32;
'l2: while m_ < 12i32 {
{
let mut w: f64 = (SkeletonRelief_Rng::Normal(&*(*rng), 0f64, 1f64) * (*(*ShapeModel_Variances.p()).at(m_)).sqrt());
{
let mut j: i32 = 0i32;
'l3: while j < D {
(*v.at(j)) += w * (*comp.at(((m_ * D) + j)));
j += 1;
}
}
}
m_ += 1;
}
}
{
let mut k: i32 = 6i32;
'l4: while k <= K {
{
let mut amp: f64 = (rough * m::exp(((-3.49109831f64) + ((-2.78279835f64) * m::log((k as f64)))))).sqrt();
{
let __a5 = &(Arr::<i32>::of([1i32, (-1i32)]));
let __n5 = __a5.Length();
let mut __i5 = 0i32;
'l5: while __i5 < __n5 {
let __x5 = __a5.ptr().add(__i5 as usize);
__i5 += 1;
let mut sg: i32 = (*__x5);
let mut re: f64 = SkeletonRelief_Rng::Normal(&*(*rng), 0f64, 1f64);
let mut im: f64 = SkeletonRelief_Rng::Normal(&*(*rng), 0f64, 1f64);
(*v.at(((sg * k) + K))) += ((amp * 0.7f64) * re) / 2f64.sqrt();
(*v.at(((W + (sg * k)) + K))) += ((amp * 0.7f64) * im) / 2f64.sqrt();
}
}
}
k += 1;
}
}
let mut px: Arr<f64> = Arr::<f64>::new(M);
let mut py: Arr<f64> = Arr::<f64>::new(M);
{
let mut i: i32 = 0i32;
'l6: while i < M {
{
let mut sxv: f64 = 0f64;
let mut syv: f64 = 0f64;
let mut ti: f64 = ((6.283185307179586f64 * (i as f64)) / (M as f64));
{
let mut k: i32 = (-K);
'l7: while k <= K {
'c7: {
let mut re: f64 = (*v.at((k + K)));
let mut im: f64 = (*v.at(((W + k) + K)));
if (re == 0f64) && (im == 0f64) {
break 'c7;
}
let mut cs: f64 = m::cos(((k as f64) * ti));
let mut sn: f64 = m::sin(((k as f64) * ti));
sxv += (re * cs) - (im * sn);
syv += (re * sn) + (im * cs);
}
k += 1;
}
}
(*px.at(i)) = sxv;
(*py.at(i)) = syv;
}
i += 1;
}
}
let mut area: f64 = 0f64;
{
let mut i: i32 = 0i32;
'l8: while i < M {
{
let mut j: i32 = ((i + 1i32) % M);
area += ((*px.at(i)) * (*py.at(j))) - ((*px.at(j)) * (*py.at(i)));
}
i += 1;
}
}
area *= 0.5f64;
if area <= 0f64 {
break 'c1;
}
let mut f: f64 = (1f64 / area.sqrt());
{
let mut i: i32 = 0i32;
'l9: while i < M {
(*px.at(i)) *= f;
(*py.at(i)) *= f;
i += 1;
}
}
if SkeletonRelief::SelfCrossing(&px, &py) {
break 'c1;
}
(*x) = px.clone();
(*y) = py.clone();
return true;
}
t += 1;
}
}
return false;

unreachable!()
}
/// SkeletonRelief.cs:1734
pub unsafe fn Ruggedize(rng: &Ref<SkeletonRelief_Rng>, x: &Arr<f64>, y: &Arr<f64>, rough: f64, lo: f64, hi: f64, scale: f64) {
let mut M: i32 = (*x).Length();
let mut K: i32 = 40i32;
let mut target: f64 = SkeletonRelief_Rng::Uniform_2(&*(*rng), lo, hi);
let mut extra: f64 = m::maxd((target - rough), 0f64);
{
let mut t: i32 = 0i32;
'l1: while t < 40i32 {
'c1: {
let mut nx: Arr<f64> = (*x).Clone_();
let mut ny: Arr<f64> = (*y).Clone_();
{
let mut k: i32 = 6i32;
'l2: while k <= K {
{
let mut amp: f64 = (((scale * (extra * m::exp(((-3.49109831f64) + ((-2.78279835f64) * m::log((k as f64)))))).sqrt()) * 0.7f64) / 2f64.sqrt());
{
let __a3 = &(Arr::<i32>::of([1i32, (-1i32)]));
let __n3 = __a3.Length();
let mut __i3 = 0i32;
'l3: while __i3 < __n3 {
let __x3 = __a3.ptr().add(__i3 as usize);
__i3 += 1;
let mut sg: i32 = (*__x3);
let mut re: f64 = (SkeletonRelief_Rng::Normal(&*(*rng), 0f64, 1f64) * amp);
let mut im: f64 = (SkeletonRelief_Rng::Normal(&*(*rng), 0f64, 1f64) * amp);
{
let mut i: i32 = 0i32;
'l4: while i < M {
{
let mut a: f64 = ((((6.283185307179586f64 * (sg as f64)) * (k as f64)) * (i as f64)) / (M as f64));
let mut cs: f64 = m::cos(a);
let mut sn: f64 = m::sin(a);
(*nx.at(i)) += (re * cs) - (im * sn);
(*ny.at(i)) += (re * sn) + (im * cs);
}
i += 1;
}
}
}
}
}
k += 1;
}
}
if SkeletonRelief::SelfCrossing(&nx, &ny) {
break 'c1;
}
array_copy(&nx, 0, &(*x), 0, M);
array_copy(&ny, 0, &(*y), 0, M);
return;
}
t += 1;
}
}
}
/// SkeletonRelief.cs:1764
#[inline]
pub unsafe fn LongAxis(x: &Arr<f64>, y: &Arr<f64>) -> f64 {
let mut M: i32 = (*x).Length();
let mut mx: f64 = 0f64;
let mut my: f64 = 0f64;
{
let mut i: i32 = 0i32;
'l1: while i < M {
mx += (*(*x).at(i));
my += (*(*y).at(i));
i += 1;
}
}
mx /= M as f64;
my /= M as f64;
let mut sxx: f64 = 0f64;
let mut syy: f64 = 0f64;
let mut sxy: f64 = 0f64;
{
let mut i: i32 = 0i32;
'l2: while i < M {
{
let mut a: f64 = ((*(*x).at(i)) - mx);
let mut b: f64 = ((*(*y).at(i)) - my);
sxx += a * a;
syy += b * b;
sxy += a * b;
}
i += 1;
}
}
let mut th: f64 = (0.5f64 * m::atan2((2f64 * sxy), (sxx - syy)));
let mut c: f64 = m::cos(th);
let mut s_: f64 = m::sin(th);
let mut lo: f64 = f64::MAX;
let mut hi: f64 = f64::MIN;
{
let mut i: i32 = 0i32;
'l3: while i < M {
{
let mut u: f64 = (((*(*x).at(i)) * c) + ((*(*y).at(i)) * s_));
lo = m::mind(lo, u);
hi = m::maxd(hi, u);
}
i += 1;
}
}
return (hi - lo);

unreachable!()
}
/// SkeletonRelief.cs:1778
pub unsafe fn SelfCrossing(x: &Arr<f64>, y: &Arr<f64>) -> bool {
let mut M: i32 = (*x).Length();
#[inline]
unsafe fn Orient(px: f64, py: f64, qx: f64, qy: f64, rx: f64, ry: f64) -> i32 {
m::signd((((qx - px) * (ry - py)) - ((qy - py) * (rx - px))))
}
{
let mut i: i32 = 0i32;
'l1: while i < M {
{
let mut i2: i32 = ((i + 1i32) % M);
{
let mut j: i32 = (i + 2i32);
'l2: while j < M {
'c2: {
if (i == 0i32) && (j == (M - 1i32)) {
break 'c2;
}
let mut j2: i32 = ((j + 1i32) % M);
let mut o1: i32 = Orient((*(*x).at(i)), (*(*y).at(i)), (*(*x).at(i2)), (*(*y).at(i2)), (*(*x).at(j)), (*(*y).at(j)));
let mut o2: i32 = Orient((*(*x).at(i)), (*(*y).at(i)), (*(*x).at(i2)), (*(*y).at(i2)), (*(*x).at(j2)), (*(*y).at(j2)));
if (o1 == o2) || (o1 == 0i32) {
break 'c2;
}
let mut o3: i32 = Orient((*(*x).at(j)), (*(*y).at(j)), (*(*x).at(j2)), (*(*y).at(j2)), (*(*x).at(i)), (*(*y).at(i)));
let mut o4: i32 = Orient((*(*x).at(j)), (*(*y).at(j)), (*(*x).at(j2)), (*(*y).at(j2)), (*(*x).at(i2)), (*(*y).at(i2)));
if (o3 != o4) && (o3 != 0i32) {
return true;
}
}
j += 1;
}
}
}
i += 1;
}
}
return false;

unreachable!()
}
/// SkeletonRelief.cs:1800
pub unsafe fn RasterPolygon(x: &Arr<f64>, y: &Arr<f64>, n: i32) -> Arr<bool> {
let mut mask: Arr<bool> = Arr::<bool>::new((n * n));
let mut half: f64 = (((n as f64) * 60f64) / 2f64);
let mut M: i32 = (*x).Length();
let mut xs: List<f64> = ListV::<f64>::new();
{
let mut r: i32 = 0i32;
'l1: while r < n {
{
let mut z: f64 = (half - (((r as f64) + 0.5f64) * 60f64));
xs.Clear();
{
let mut i: i32 = 0i32;
'l2: while i < M {
{
let mut j: i32 = ((i + 1i32) % M);
if (((*(*y).at(i)) <= z) && (z < (*(*y).at(j)))) || (((*(*y).at(j)) <= z) && (z < (*(*y).at(i)))) {
xs.Add(((*(*x).at(i)) + (((z - (*(*y).at(i))) * ((*(*x).at(j)) - (*(*x).at(i)))) / ((*(*y).at(j)) - (*(*y).at(i))))));
}
}
i += 1;
}
}
xs.Sort();
{
let mut k: i32 = 0i32;
'l3: while (k + 1i32) < xs.Count() {
{
let mut c0: i32 = m::maxi(m::f64_i32((((((*xs.at(k)) + half) / 60f64) - 0.5f64).ceil())), 0i32);
let mut c1: i32 = m::mini(m::f64_i32((((((*xs.at((k + 1i32))) + half) / 60f64) - 0.5f64).floor())), (n - 1i32));
{
let mut c: i32 = c0;
'l4: while c <= c1 {
(*mask.at(((r * n) + c))) = true;
c += 1;
}
}
}
k += 2i32;
}
}
}
r += 1;
}
}
return mask;

unreachable!()
}
/// SkeletonRelief.cs:1830
pub unsafe fn ErodeUntil(h: &Arr<f64>, reff: &Arr<f64>, target: f64, budget: i32, P: &Ref<SkeletonRelief_Params>, rain: &Arr<f32>, kf: &Arr<f32>, tanMap: &Arr<f32>, n: i32, land0: &Arr<bool>, dCoast: &Arr<f32>, recul: &Arr<f32>, work: &Ref<SkeletonRelief_Work>, sea: &Arr<bool>, stepsDone: &Dl<dyn Fn(i32)>) -> f64 {
let mut N: i32 = (n * n);
let mut done: i32 = 0i32;
let mut chunk: i32 = m::maxi(1i32, (budget / 20i32));
let mut removed: f64 = 0f64;
let mut rate: f64 = 0f64;
'l1: while (done < budget) && (removed < target) {
let mut k: i32 = (if rate <= 0f64 { chunk } else { m::f64_i32(m::mind((chunk as f64), m::maxd(1f64, (((target - removed) / rate).ceil())))) });
k = m::mini(k, (budget - done));
let mut frac: f64 = m::mind(1f64, (((done + k) as f64) / (budget as f64)));
{
let mut c: i32 = 0i32;
'l2: while c < N {
'c2: {
if !(*(*land0).at(c)) {
break 'c2;
}
let mut rNow: f64 = (((*(*recul).at(c)) as f64) * frac);
if ((*(*dCoast).at(c)) as f64) >= rNow {
break 'c2;
}
let mut depth: f64 = (3f64 + (25f64 * m::clampd(((rNow - ((*(*dCoast).at(c)) as f64)) / m::maxd(rNow, 1f64)), 0f64, 1f64)));
if (*(*h).at(c)) > (-depth) {
(*(*h).at(c)) = (-depth);
}
}
c += 1;
}
}
{
let mut c: i32 = 0i32;
'l3: while c < N {
(*(*sea).at(c)) = ((*(*h).at(c)) <= 0f64);
c += 1;
}
}
SkeletonRelief::Erode(h, sea, n, k, (*(*P).K.p()), (*(*P).M.p()), (*(*P).D.p()), ((*(*P).CanalKm2.p()) * 1000000f64), tanMap, (*(*P).Lateral.p()), ((*(*P).LateralKm2.p()) * 1000000f64), kf, rain, work);
done += k;
let mut nw: f64 = 0f64;
{
let mut c: i32 = 0i32;
'l4: while c < N {
{
let mut d: f64 = ((*(*reff).at(c)) - (*(*h).at(c)));
if d > 0f64 {
nw += d;
}
}
c += 1;
}
}
rate = ((nw - removed) / (k as f64));
removed = nw;
{ let __q5 = (*stepsDone).clone(); if !__q5.is_null() { (__q5.f())(done); } };
}
(*(*work).Steps.p()) = done;
return removed;

unreachable!()
}
/// SkeletonRelief.cs:1873
pub unsafe fn ErodeSpreadingCuts(h: &Arr<f64>, reff: &Arr<f64>, target: f64, budget: i32, P: &Ref<SkeletonRelief_Params>, kf: &Arr<f32>, tanMap: &Arr<f32>, cutLimit: &Arr<f32>, n: i32, work: &Ref<SkeletonRelief_Work>, sea: &Arr<bool>, stepsDone: &Dl<dyn Fn(i32)>) -> f64 {
let mut N: i32 = (n * n);
let mut done: i32 = 0i32;
let mut removed: f64 = 0f64;
let mut cut: Arr<f64> = Arr::<f64>::new(N);
'l1: while (done < budget) && (removed < target) {
{
let mut c: i32 = 0i32;
'l2: while c < N {
(*(*sea).at(c)) = ((*(*h).at(c)) <= 0f64);
c += 1;
}
}
SkeletonRelief::Erode(h, sea, n, 1i32, (*(*P).K.p()), (*(*P).M.p()), 0f64, ((*(*P).CanalKm2.p()) * 1000000f64), &(zero::<Arr<f32>>()), (*(*P).Lateral.p()), ((*(*P).LateralKm2.p()) * 1000000f64), kf, &(zero::<Arr<f32>>()), work);
{
let mut c: i32 = 0i32;
'l3: while c < N {
(*cut.at(c)) = (if (*(*reff).at(c)) > 0f64 { m::maxd(((*(*reff).at(c)) - (*(*h).at(c))), 0f64) } else { 0f64 });
c += 1;
}
}
SkeletonRelief::SpreadCuts(&cut, tanMap, n);
if !((*cutLimit).is_null()) {
{
let mut c: i32 = 0i32;
'l4: while c < N {
if (*cut.at(c)) > ((*(*cutLimit).at(c)) as f64) {
(*cut.at(c)) = ((*(*cutLimit).at(c)) as f64);
}
c += 1;
}
}
}
let mut nw: f64 = 0f64;
{
let mut c: i32 = 0i32;
'l5: while c < N {
'c5: {
if !((*(*reff).at(c)) > 0f64) {
break 'c5;
}
(*(*h).at(c)) = m::maxd(((*(*reff).at(c)) - (*cut.at(c))), m::mind((*(*reff).at(c)), 0.05f64));
nw += (*(*reff).at(c)) - (*(*h).at(c));
}
c += 1;
}
}
removed = nw;
done += 1;
{ let __q6 = (*stepsDone).clone(); if !__q6.is_null() { (__q6.f())(done); } };
}
(*(*work).Steps.p()) = done;
return removed;

unreachable!()
}
/// SkeletonRelief.cs:1904
pub unsafe fn SpreadCuts(cut: &Arr<f64>, tan: &Arr<f32>, n: i32) {
let mut Sq2: f64 = 1.4142135623730951f64;
{
let mut round: i32 = 0i32;
'l1: while round < 2i32 {
{
{
let mut r: i32 = 1i32;
'l2: while r < (n - 1i32) {
{
{
let mut c: i32 = 1i32;
'l3: while c < (n - 1i32) {
{
let mut k: i32 = ((r * n) + c);
let mut a: f64 = (((*(*tan).at(k)) as f64) * 60f64);
let mut b: f64 = (a * 1.4142135623730951f64);
let mut v: f64 = m::maxd(m::maxd(((*(*cut).at((k - 1i32))) - a), ((*(*cut).at((k - n))) - a)), m::maxd(((*(*cut).at(((k - n) - 1i32))) - b), ((*(*cut).at(((k - n) + 1i32))) - b)));
if v > (*(*cut).at(k)) {
(*(*cut).at(k)) = v;
}
}
c += 1;
}
}
}
r += 1;
}
}
{
let mut r: i32 = (n - 2i32);
'l4: while r >= 1i32 {
{
{
let mut c: i32 = (n - 2i32);
'l5: while c >= 1i32 {
{
let mut k: i32 = ((r * n) + c);
let mut a: f64 = (((*(*tan).at(k)) as f64) * 60f64);
let mut b: f64 = (a * 1.4142135623730951f64);
let mut v: f64 = m::maxd(m::maxd(((*(*cut).at((k + 1i32))) - a), ((*(*cut).at((k + n))) - a)), m::maxd(((*(*cut).at(((k + n) + 1i32))) - b), ((*(*cut).at(((k + n) - 1i32))) - b)));
if v > (*(*cut).at(k)) {
(*(*cut).at(k)) = v;
}
}
c -= 1;
}
}
}
r -= 1;
}
}
}
round += 1;
}
}
}
/// SkeletonRelief.cs:1930
pub unsafe fn Downhill(h: &Arr<f64>, n: i32, start: i32, maxSteps: i32, rng: &Ref<SkeletonRelief_Rng>, wander: f64) -> List<i32> {
let mut path: List<i32> = { let mut __o1 = ListV::<i32>::new(); __o1.Add(start);__o1 };
let mut seen: HashSet<i32> = { let mut __o2 = HashSetV::<i32>::new(); __o2.Add(start);__o2 };
let mut cur: i32 = start;
{
let mut s_: i32 = 0i32;
'l3: while s_ < maxSteps {
{
if (*(*h).at(cur)) <= 0f64 {
break 'l3;
}
let mut r: i32 = (cur / n);
let mut x: i32 = (cur % n);
let mut best: i32 = (-1i32);
let mut second: i32 = (-1i32);
let mut bd: f64 = 0f64;
let mut sd: f64 = 0f64;
{
let mut dr: i32 = (-1i32);
'l4: while dr <= 1i32 {
{
{
let mut dc: i32 = (-1i32);
'l5: while dc <= 1i32 {
'c5: {
if (dr == 0i32) && (dc == 0i32) {
break 'c5;
}
let mut rr: i32 = (r + dr);
let mut cc: i32 = (x + dc);
if (((rr < 1i32) || (cc < 1i32)) || (rr >= (n - 1i32))) || (cc >= (n - 1i32)) {
break 'c5;
}
let mut nb: i32 = ((rr * n) + cc);
if seen.Contains(&nb) {
break 'c5;
}
let mut drop: f64 = (((*(*h).at(cur)) - (*(*h).at(nb))) / (if (dr != 0i32) && (dc != 0i32) { 1.4142135623730951f64 } else { 1f64 }));
if (best < 0i32) || (drop > bd) {
second = best;
sd = bd;
best = nb;
bd = drop;
} else if (second < 0i32) || (drop > sd) {
second = nb;
sd = drop;
}
}
dc += 1;
}
}
}
dr += 1;
}
}
if (best < 0i32) || (bd <= 0f64) {
break 'l3;
}
let mut next: i32 = (if (((wander > 0f64) && (second >= 0i32)) && (sd > 0f64)) && (SkeletonRelief_Rng::Uniform(&*(*rng)) < wander) { second } else { best });
path.Add(next);
seen.Add(next);
cur = next;
}
s_ += 1;
}
}
return path;

unreachable!()
}
/// SkeletonRelief.cs:1964
pub unsafe fn CarveChannel(h: &Arr<f64>, n: i32, path: &List<i32>, beds: &List<f64>, halfW: f64, wallDeg: f64) {
let mut t: f64 = m::tan(((wallDeg * 3.141592653589793f64) / 180f64));
let mut rad: i32 = (m::f64_i32((halfW / 60f64)) + 1i32);
{
let mut i: i32 = 0i32;
'l1: while i < (*path).Count() {
{
let mut r0: i32 = ((*(*path).at(i)) / n);
let mut c0: i32 = ((*(*path).at(i)) % n);
{
let mut dr: i32 = (-rad);
'l2: while dr <= rad {
{
{
let mut dc: i32 = (-rad);
'l3: while dc <= rad {
'c3: {
let mut rr: i32 = (r0 + dr);
let mut cc: i32 = (c0 + dc);
if (((rr < 2i32) || (cc < 2i32)) || (rr >= (n - 2i32))) || (cc >= (n - 2i32)) {
break 'c3;
}
let mut d: f64 = ((((dr * dr) + (dc * dc)) as f64).sqrt() * 60f64);
if d >= halfW {
break 'c3;
}
let mut k: i32 = ((rr * n) + cc);
let mut v: f64 = ((*(*beds).at(i)) + (d * t));
if v < (*(*h).at(k)) {
(*(*h).at(k)) = v;
}
}
dc += 1;
}
}
}
dr += 1;
}
}
}
i += 1;
}
}
}
}
/// SkeletonRelief.cs:1987
pub struct SkeletonRelief_Vents {
pub _rng: F<Ref<SkeletonRelief_Rng>>,
pub _h: F<Arr<f64>>,
pub _n: F<i32>,
pub _x: F<f64>,
pub _z: F<f64>,
pub _reach: F<f64>,
pub _dirs: F<Arr<f64>>,
}
impl Body for SkeletonRelief_Vents {
fn mark(&self, r: &mut Region) { self._rng.mark(r); self._h.mark(r); self._dirs.mark(r); }
}
impl SkeletonRelief_Vents {
pub unsafe fn make() -> Ref<SkeletonRelief_Vents> {
let __o: Ref<SkeletonRelief_Vents> = Ref::new(zero());
__o
}
}

impl SkeletonRelief_Vents {
/// SkeletonRelief.cs:1994
#[inline]
pub unsafe fn new(rng: &Ref<SkeletonRelief_Rng>, h: &Arr<f64>, n: i32, x: f64, z: f64, reach: f64) -> Ref<SkeletonRelief_Vents> {
let __made: Ref<SkeletonRelief_Vents> = SkeletonRelief_Vents::make();
let this: &SkeletonRelief_Vents = &*__made;
put_in(&raw mut (*this._rng.p()), shared_in(this), (*rng).clone());
put_in(&raw mut (*this._h.p()), shared_in(this), (*h).clone());
(*this._n.p()) = n;
(*this._x.p()) = x;
(*this._z.p()) = z;
(*this._reach.p()) = reach;
put_in(&raw mut (*this._dirs.p()), shared_in(this), Arr::<f64>::new(3i32));
{
let mut i: i32 = 0i32;
'l1: while i < 3i32 {
{
{ let __a2 = &(*this._dirs.p()); let __a2i = i; let __a2v = SkeletonRelief_Rng::Uniform_2(&*(*rng), 0f64, 6.283185307179586f64); *__a2.at(__a2i) = __a2v; }
}
i += 1;
}
}
__made
}
/// SkeletonRelief.cs:2000
pub unsafe fn Draw(this: &SkeletonRelief_Vents) -> i32 {
let mut half: f64 = ((((*this._n.p()) as f64) * 60f64) / 2f64);
{
let mut t: i32 = 0i32;
'l1: while t < 20i32 {
{
let mut r: i32 = zero::<i32>();
let mut c: i32 = zero::<i32>();
if SkeletonRelief_Rng::Uniform(&*(*this._rng.p())) < 0.75f64 {
let mut a: f64 = (*(*this._dirs.p()).at(SkeletonRelief_Rng::Integers(&*(*this._rng.p()), 0i32, 3i32)));
let mut f: f64 = ((SkeletonRelief_Rng::Uniform_2(&*(*this._rng.p()), 0.1f64, 1f64) * 0.8f64) * (*this._reach.p()));
let mut x: f64 = (((*this._x.p()) + (m::cos(a) * f)) + SkeletonRelief_Rng::Normal(&*(*this._rng.p()), 0f64, 400f64));
let mut z: f64 = (((*this._z.p()) + (m::sin(a) * f)) + SkeletonRelief_Rng::Normal(&*(*this._rng.p()), 0f64, 400f64));
r = m::f64_i32(m::clampd(((half - z) / 60f64), 0f64, (((*this._n.p()) - 1i32) as f64)));
c = m::f64_i32(m::clampd(((x + half) / 60f64), 0f64, (((*this._n.p()) - 1i32) as f64)));
} else {
r = SkeletonRelief_Rng::Integers(&*(*this._rng.p()), 0i32, (*this._n.p()));
c = SkeletonRelief_Rng::Integers(&*(*this._rng.p()), 0i32, (*this._n.p()));
}
if (*(*this._h.p()).at(((r * (*this._n.p())) + c))) > 30f64 {
return ((r * (*this._n.p())) + c);
}
}
t += 1;
}
}
return (-1i32);

unreachable!()
}
}
impl SkeletonRelief {
/// SkeletonRelief.cs:2022
pub unsafe fn LavaFlows(rng: &Ref<SkeletonRelief_Rng>, h: &Arr<f64>, n: i32, vents: &Ref<SkeletonRelief_Vents>, count: i32, deltas: f64, add: &Arr<f64>) -> i32 {
let mut made: i32 = 0i32;
{
let mut f: i32 = 0i32;
'l1: while f < count {
'c1: {
let mut v: i32 = SkeletonRelief_Vents::Draw(&*(*vents));
if v < 0i32 {
break 'c1;
}
let mut path: List<i32> = SkeletonRelief::Downhill(h, n, v, 900i32, rng, 0.25f64);
if path.Count() < 15i32 {
break 'c1;
}
let mut L: i32 = path.Count();
let mut hf: f64 = SkeletonRelief_Rng::Uniform_2(&*(*rng), 4f64, 14f64);
let mut w0: f64 = SkeletonRelief_Rng::Uniform_2(&*(*rng), 150f64, 350f64);
let mut widths: List<f64> = ListV::<f64>::new();
let mut tops: List<f64> = ListV::<f64>::new();
{
let mut i: i32 = 0i32;
'l2: while i < L {
widths.Add((w0 * (1f64 + ((0.8f64 * (i as f64)) / (L as f64)))));
tops.Add(hf);
i += 1;
}
}
if (((*(*h).at((*path.last(1i32)))) <= 0f64) && (L > 3i32)) && (deltas > 0f64) {
let mut a: i32 = (*path.last(4i32));
let mut b: i32 = (*path.last(1i32));
let mut dr: f64 = (((b / n) - (a / n)) as f64);
let mut dc: f64 = (((b % n) - (a % n)) as f64);
let mut nn: f64 = (((dr * dr) + (dc * dc)).sqrt() + 1E-09f64);
let mut k: i32 = m::f64_i32(((SkeletonRelief_Rng::Uniform_2(&*(*rng), 300f64, 1200f64) * deltas) / 60f64));
{
let mut j: i32 = 1i32;
'l3: while j <= k {
{
let mut rr: i32 = m::f64_i32(((((b / n) as f64) + ((dr / nn) * (j as f64))).round_ties_even()));
let mut cc: i32 = m::f64_i32(((((b % n) as f64) + ((dc / nn) * (j as f64))).round_ties_even()));
if (((rr < 2i32) || (cc < 2i32)) || (rr >= (n - 2i32))) || (cc >= (n - 2i32)) {
break 'l3;
}
let mut cell: i32 = ((rr * n) + cc);
path.Add(cell);
widths.Add(((*widths.last(1i32)) * 0.97f64));
tops.Add((SkeletonRelief_Rng::Uniform_2(&*(*rng), 2f64, 6f64) - m::mind((*(*h).at(cell)), 0f64)));
}
j += 1;
}
}
}
let mut touched: List<i32> = ListV::<i32>::new();
{
let mut i: i32 = 0i32;
'l4: while i < path.Count() {
{
let mut r0: i32 = ((*path.at(i)) / n);
let mut c0: i32 = ((*path.at(i)) % n);
let mut w: f64 = (*widths.at(i));
let mut rad: i32 = (m::f64_i32((w / 60f64)) + 1i32);
{
let mut dr: i32 = (-rad);
'l5: while dr <= rad {
{
{
let mut dc: i32 = (-rad);
'l6: while dc <= rad {
'c6: {
let mut rr: i32 = (r0 + dr);
let mut cc: i32 = (c0 + dc);
if (((rr < 2i32) || (cc < 2i32)) || (rr >= (n - 2i32))) || (cc >= (n - 2i32)) {
break 'c6;
}
let mut d: f64 = ((((dr * dr) + (dc * dc)) as f64).sqrt() * 60f64);
if d >= w {
break 'c6;
}
let mut lobe: f64 = ((*tops.at(i)) * m::pow(m::clampd((1f64 - ((d / w) * (d / w))), 0f64, 1f64), 0.35f64));
let mut k: i32 = ((rr * n) + cc);
if (*(*add).at(k)) == 0f64 {
touched.Add(k);
}
if lobe > (*(*add).at(k)) {
(*(*add).at(k)) = lobe;
}
}
dc += 1;
}
}
}
dr += 1;
}
}
}
i += 1;
}
}
{
let __a7 = &touched;
let mut __i7 = 0i32;
'l7: while __i7 < __a7.Count() {
let __x7 = __a7.at(__i7);
__i7 += 1;
let mut k: i32 = (*__x7);
(*(*h).at(k)) += (*(*add).at(k));
(*(*add).at(k)) = 0f64;
}
}
made += 1;
}
f += 1;
}
}
return made;

unreachable!()
}
/// SkeletonRelief.cs:2079
pub unsafe fn FillBasins(h: &Arr<f64>, n: i32, keep: &Arr<bool>) {
let mut N: i32 = (n * n);
let mut done: Arr<bool> = Arr::<bool>::new(N);
let mut hv: Arr<f64> = Arr::<f64>::new(N);
let mut hi: Arr<i32> = Arr::<i32>::new(N);
let mut size: i32 = 0i32;
if !((*keep).is_null()) {
{
let mut c: i32 = 0i32;
'l1: while c < N {
if (*(*keep).at(c)) && ((*(*h).at(c)) > 0f64) {
(*done.at(c)) = true;
size = SkeletonRelief::Push(&hv, &hi, size, (*(*h).at(c)), c);
}
c += 1;
}
}
}
{
let mut c: i32 = 0i32;
'l2: while c < N {
'c2: {
if (*(*h).at(c)) > 0f64 {
break 'c2;
}
(*done.at(c)) = true;
let mut r: i32 = (c / n);
let mut x: i32 = (c % n);
if (((r == 0i32) || (x == 0i32)) || (r == (n - 1i32))) || (x == (n - 1i32)) {
break 'c2;
}
if ((((*(*h).at((c - 1i32))) > 0f64) || ((*(*h).at((c + 1i32))) > 0f64)) || ((*(*h).at((c - n))) > 0f64)) || ((*(*h).at((c + n))) > 0f64) {
size = SkeletonRelief::Push(&hv, &hi, size, (*(*h).at(c)), c);
}
}
c += 1;
}
}
let mut Fall: f64 = 0.02f64;
'l3: while size > 0i32 {
let mut v: f64 = (*hv.at(0i32));
let mut c: i32 = (*hi.at(0i32));
size -= 1;
(*hv.at(0i32)) = (*hv.at(size));
(*hi.at(0i32)) = (*hi.at(size));
let mut k: i32 = 0i32;
'l4: loop {
let mut l: i32 = ((2i32 * k) + 1i32);
let mut rr: i32 = (l + 1i32);
let mut sm: i32 = k;
if (l < size) && ((*hv.at(l)) < (*hv.at(sm))) {
sm = l;
}
if (rr < size) && ((*hv.at(rr)) < (*hv.at(sm))) {
sm = rr;
}
if sm == k {
break 'l4;
}
let __t5 = ((*hv.at(k)), (*hv.at(sm))); (*hv.at(sm)) = __t5.0; (*hv.at(k)) = __t5.1; 
let __t6 = ((*hi.at(k)), (*hi.at(sm))); (*hi.at(sm)) = __t6.0; (*hi.at(k)) = __t6.1; 
k = sm;
}
let mut r0: i32 = (c / n);
let mut x0: i32 = (c % n);
{
let mut dr: i32 = (-1i32);
'l7: while dr <= 1i32 {
{
{
let mut dc: i32 = (-1i32);
'l8: while dc <= 1i32 {
'c8: {
let mut rr: i32 = (r0 + dr);
let mut cc: i32 = (x0 + dc);
if (((((dr == 0i32) && (dc == 0i32)) || (rr < 0i32)) || (cc < 0i32)) || (rr >= n)) || (cc >= n) {
break 'c8;
}
let mut nb: i32 = ((rr * n) + cc);
if (*done.at(nb)) {
break 'c8;
}
(*done.at(nb)) = true;
if (*(*h).at(nb)) < (v + 0.02f64) {
(*(*h).at(nb)) = (v + 0.02f64);
}
size = SkeletonRelief::Push(&hv, &hi, size, (*(*h).at(nb)), nb);
}
dc += 1;
}
}
}
dr += 1;
}
}
}
}
/// SkeletonRelief.cs:2136
pub unsafe fn Maar(rng: &Ref<SkeletonRelief_Rng>, h: &Arr<f64>, n: i32, vents: &Ref<SkeletonRelief_Vents>, where_: &Arr<bool>, keep: &Arr<bool>, maxSlopeDeg: f64) -> bool {
{
let mut t: i32 = 0i32;
'l1: while t < 80i32 {
'c1: {
let mut v: i32 = SkeletonRelief_Vents::Draw(&*(*vents));
if ((v < 0i32) || (!(*(*where_).at(v)))) || ((*(*h).at(v)) < 200f64) {
break 'c1;
}
let mut r0: i32 = (v / n);
let mut c0: i32 = (v % n);
if (((r0 < 6i32) || (c0 < 6i32)) || (r0 >= (n - 6i32))) || (c0 >= (n - 6i32)) {
break 'c1;
}
let mut lim: f64 = m::tan((((maxSlopeDeg + (if t >= 40i32 { 4f64 } else { 0f64 })) * 3.141592653589793f64) / 180f64));
let mut worst: f64 = 0f64;
{
let mut dr: i32 = (-5i32);
'l2: while dr <= 5i32 {
{
{
let mut dc: i32 = (-5i32);
'l3: while dc <= 5i32 {
if (dr != 0i32) || (dc != 0i32) {
worst = m::maxd(worst, (m::absd(((*(*h).at(((((r0 + dr) * n) + c0) + dc))) - (*(*h).at(v)))) / ((((dr * dr) + (dc * dc)) as f64).sqrt() * 60f64)));
}
dc += 5i32;
}
}
}
dr += 5i32;
}
}
if worst > lim {
break 'c1;
}
let mut rl: f64 = SkeletonRelief_Rng::Uniform_2(&*(*rng), 300f64, 600f64);
let mut depth: f64 = SkeletonRelief_Rng::Uniform_2(&*(*rng), 40f64, 80f64);
let mut rimH: f64 = SkeletonRelief_Rng::Uniform_2(&*(*rng), 10f64, 30f64);
let mut rad: i32 = (m::f64_i32(((rl * 1.8f64) / 60f64)) + 2i32);
let mut spill: f64 = f64::MAX;
{
let mut dr: i32 = (-rad);
'l4: while dr <= rad {
{
{
let mut dc: i32 = (-rad);
'l5: while dc <= rad {
{
let mut d: f64 = ((((dr * dr) + (dc * dc)) as f64).sqrt() * 60f64);
if (d >= rl) && (d < (1.25f64 * rl)) {
spill = m::mind(spill, (*(*h).at(((((r0 + dr) * n) + c0) + dc))));
}
}
dc += 1;
}
}
}
dr += 1;
}
}
if spill == f64::MAX {
break 'c1;
}
{
let mut dr: i32 = (-rad);
'l6: while dr <= rad {
{
{
let mut dc: i32 = (-rad);
'l7: while dc <= rad {
'c7: {
let mut rr: i32 = (r0 + dr);
let mut cc: i32 = (c0 + dc);
if (((rr < 2i32) || (cc < 2i32)) || (rr >= (n - 2i32))) || (cc >= (n - 2i32)) {
break 'c7;
}
let mut d: f64 = ((((dr * dr) + (dc * dc)) as f64).sqrt() * 60f64);
let mut k: i32 = ((rr * n) + cc);
if d < (1.8f64 * rl) {
(*(*keep).at(k)) = true;
}
if d < rl {
(*(*h).at(k)) = m::mind((*(*h).at(k)), (spill - (depth * (1f64 - ((d / rl) * (d / rl))))));
} else if d < (1.8f64 * rl) {
(*(*h).at(k)) += rimH * m::sin(((3.141592653589793f64 * (d - rl)) / (0.8f64 * rl)));
}
}
dc += 1;
}
}
}
dr += 1;
}
}
return true;
}
t += 1;
}
}
return false;

unreachable!()
}
/// SkeletonRelief.cs:2180
pub unsafe fn CinderCones(rng: &Ref<SkeletonRelief_Rng>, h: &Arr<f64>, n: i32, vents: &Ref<SkeletonRelief_Vents>, count: i32, youngTop: &Arr<bool>) -> i32 {
let mut made: i32 = 0i32;
{
let mut i: i32 = 0i32;
'l1: while i < count {
'c1: {
let mut v: i32 = SkeletonRelief_Vents::Draw(&*(*vents));
if (v < 0i32) || (!(*(*youngTop).at(v))) {
break 'c1;
}
let mut hc: f64 = m::exp(SkeletonRelief_Rng::Uniform_2(&*(*rng), m::log(40f64), m::log(200f64)));
let mut rb: f64 = (hc * SkeletonRelief_Rng::Uniform_2(&*(*rng), 2.6f64, 3.6f64));
let mut baseH: f64 = (*(*h).at(v));
let mut r0: i32 = (v / n);
let mut c0: i32 = (v % n);
let mut rad: i32 = (m::f64_i32((rb / 60f64)) + 2i32);
{
let mut dr: i32 = (-rad);
'l2: while dr <= rad {
{
{
let mut dc: i32 = (-rad);
'l3: while dc <= rad {
'c3: {
let mut rr: i32 = (r0 + dr);
let mut cc: i32 = (c0 + dc);
if (((rr < 2i32) || (cc < 2i32)) || (rr >= (n - 2i32))) || (cc >= (n - 2i32)) {
break 'c3;
}
let mut d: f64 = ((((dr * dr) + (dc * dc)) as f64).sqrt() * 60f64);
if d >= rb {
break 'c3;
}
let mut k: i32 = ((rr * n) + cc);
if (*(*h).at(k)) <= 0f64 {
break 'c3;
}
let mut cone: f64 = (baseH + (hc * m::pow(m::clampd((1f64 - (d / rb)), 0f64, 1f64), 1.1f64)));
if hc > 60f64 {
cone -= (0.25f64 * hc) * m::pow(m::clampd((1f64 - (d / (0.3f64 * rb))), 0f64, 1f64), 2f64);
}
if cone > (*(*h).at(k)) {
(*(*h).at(k)) = cone;
}
}
dc += 1;
}
}
}
dr += 1;
}
}
made += 1;
}
i += 1;
}
}
return made;

unreachable!()
}
/// SkeletonRelief.cs:2217
pub unsafe fn Caldera(rng: &Ref<SkeletonRelief_Rng>, P: &Ref<SkeletonRelief_Params>, h: &Arr<f64>, n: i32, cx: f64, cz: f64, rc: f64, keep: &Arr<bool>) -> (bool, bool) {
let mut N: i32 = (n * n);
let mut ell: f64 = SkeletonRelief_Rng::Uniform_2(&*(*rng), 1f64, 1.5f64);
let mut rot: f64 = SkeletonRelief_Rng::Uniform_2(&*(*rng), 0f64, 3.141592653589793f64);
let mut wob: Ref<SkeletonRelief_Wobble> = SkeletonRelief_Wobble::new(rng, 6i32, 0.16f64);
let mut two: bool = (SkeletonRelief_Rng::Uniform(&*(*rng)) < 0.5f64);
let mut a2: f64 = SkeletonRelief_Rng::Uniform_2(&*(*rng), 0f64, 6.283185307179586f64);
let mut d2: f64 = (SkeletonRelief_Rng::Uniform_2(&*(*rng), 0.5f64, 0.8f64) * rc);
let mut rc2: f64 = (SkeletonRelief_Rng::Uniform_2(&*(*rng), 0.45f64, 0.75f64) * rc);
let mut cx2: f64 = (cx + (m::cos(a2) * d2));
let mut cz2: f64 = (cz + (m::sin(a2) * d2));
let mut wob2: Ref<SkeletonRelief_Wobble> = SkeletonRelief_Wobble::new(rng, 5i32, 0.16f64);
let mut scal: Arr<f32> = SkeletonRelief::SmoothField(SkeletonRelief_Rng::Next(&*(*rng)), n, 2.666666666666667f64);
let mut cr: f64 = m::cos(rot);
let mut sr: f64 = m::sin(rot);
let mut rad: i32 = (m::f64_i32(((((1.6f64 * rc) * ell) + (if two { d2 } else { 0f64 })) / 60f64)) + 4i32);
let mut half: f64 = (((n as f64) * 60f64) / 2f64);
let mut rcen: i32 = m::f64_i32(m::clampd(((half - cz) / 60f64), 0f64, ((n - 1i32) as f64)));
let mut ccen: i32 = m::f64_i32(m::clampd(((cx + half) / 60f64), 0f64, ((n - 1i32) as f64)));
let mut r0: i32 = m::maxi((rcen - rad), 2i32);
let mut r1: i32 = m::mini((rcen + rad), (n - 3i32));
let mut c0: i32 = m::maxi((ccen - rad), 2i32);
let mut c1: i32 = m::mini((ccen + rad), (n - 3i32));
let mut rho: Dict<i32, f64> = DictV::<i32, f64>::new();
let mut ring: List<f64> = ListV::<f64>::new();
let mut low: i32 = (-1i32);
let mut ringAll: i32 = 0i32;
{
let mut r: i32 = r0;
'l1: while r <= r1 {
{
{
let mut c: i32 = c0;
'l2: while c <= c1 {
'c2: {
let mut k: i32 = ((r * n) + c);
let mut dx: f64 = (SkeletonRelief::CellX(k, n) - cx);
let mut dz: f64 = (SkeletonRelief::CellZ(k, n) - cz);
let mut u: f64 = ((dx * cr) + (dz * sr));
let mut v: f64 = (((-dx) * sr) + (dz * cr));
let mut q: f64 = ((((u / ell) * (u / ell)) + (v * v)).sqrt() / (rc * (1f64 + SkeletonRelief_Wobble::At(&*wob, m::atan2(v, u)))));
if two {
let mut ex: f64 = (SkeletonRelief::CellX(k, n) - cx2);
let mut ez: f64 = (SkeletonRelief::CellZ(k, n) - cz2);
q = m::mind(q, (((ex * ex) + (ez * ez)).sqrt() / (rc2 * (1f64 + SkeletonRelief_Wobble::At(&*wob2, m::atan2(ez, ex))))));
}
q *= 1f64 + (0.05f64 * ((*scal.at(k)) as f64));
rho.set(k, q);
if (q > 0.9f64) && (q < 1.15f64) {
ringAll += 1;
if (*(*h).at(k)) <= 0f64 {
break 'c2;
}
ring.Add((*(*h).at(k)));
if (low < 0i32) || ((*(*h).at(k)) < (*(*h).at(low))) {
low = k;
}
}
}
c += 1;
}
}
}
r += 1;
}
}
if (ring.Count() == 0i32) || (((ring.Count()) as f64) < (0.9f64 * (ringAll as f64))) {
return (false, false);
}
ring.Sort();
let mut rimH: f64 = (*ring.at((ring.Count() / 2i32)));
if rimH < 300f64 {
return (false, false);
}
let mut ux: f64 = (SkeletonRelief::CellX(low, n) - cx);
let mut uz: f64 = (SkeletonRelief::CellZ(low, n) - cz);
let mut nn: f64 = (((ux * ux) + (uz * uz)).sqrt() + 1E-09f64);
ux /= nn;
uz /= nn;
let mut width: f64 = ((2f64 * rc) * ell.sqrt());
let mut floor: f64 = m::maxd((rimH - (SkeletonRelief_Rng::Uniform_2(&*(*rng), (*(*P).CaldeiraProfMin.p()), (*(*P).CaldeiraProfMax.p())) * width)), (0.55f64 * rimH));
let mut fn_: Arr<f32> = SkeletonRelief::SmoothField(SkeletonRelief_Rng::Next(&*(*rng)), n, 3.3333333333333335f64);
let mut sector: f64 = 0.3141592653589793f64;
let mut notchAng: f64 = m::atan2(uz, ux);
{
let __a3 = &rho;
let mut __i3 = -1i32;
'l3: loop {
__i3 = __a3.next(__i3);
if __i3 < 0 { break; }
let __x3 = KeyValuePair::new((*__a3.key(__i3)).clone(), (*__a3.val(__i3)).clone());
let mut k: i32 = __x3.Key;
let mut q: f64 = __x3.Value;

if q < 1.05f64 {
(*(*keep).at(k)) = true;
}
let mut dx: f64 = (SkeletonRelief::CellX(k, n) - cx);
let mut dz: f64 = (SkeletonRelief::CellZ(k, n) - cz);
let mut along: f64 = ((dx * ux) + (dz * uz));
let mut fl: f64 = ((floor - (0.03f64 * along)) + (8f64 * ((*fn_.at(k)) as f64)));
if q < 0.8f64 {
(*(*h).at(k)) = fl;
} else if (q < 1f64) && ((*(*h).at(k)) > fl) {
let mut w: f64 = m::pow(m::clampd(((q - 0.8f64) / 0.2f64), 0f64, 1f64), 1.6f64);
(*(*h).at(k)) = (fl + (((*(*h).at(k)) - fl) * w));
}
let mut da: f64 = m::absd(m::ieee_remainder((m::atan2(dz, dx) - notchAng), 6.283185307179586f64));
if (((q > 0.7f64) && (q < 1.25f64)) && (da < sector)) && ((*(*h).at(k)) > fl) {
(*(*h).at(k)) = (fl + (((*(*h).at(k)) - fl) * m::pow(m::clampd((da / sector), 0f64, 1f64), 2f64)));
}
}
}
let mut path: List<i32> = SkeletonRelief::Downhill(h, n, low, 400i32, &(zero::<Ref<SkeletonRelief_Rng>>()), 0f64);
let mut beds: List<f64> = ListV::<f64>::new();
let mut b: f64 = (floor - (0.03f64 * (((SkeletonRelief::CellX(low, n) - cx) * ux) + ((SkeletonRelief::CellZ(low, n) - cz) * uz))));
let mut last: i32 = (-1i32);
{
let mut i: i32 = 0i32;
'l4: while i < path.Count() {
{
if i > 0i32 {
let mut diag: bool = ((((*path.at(i)) / n) != ((*path.at((i - 1i32))) / n)) && (((*path.at(i)) % n) != ((*path.at((i - 1i32))) % n)));
b -= 3.5999999999999996f64 * (if diag { 1.4142135623730951f64 } else { 1f64 });
}
beds.Add(b);
if (*(*h).at((*path.at(i)))) > b {
last = i;
} else if last >= 0i32 {
break 'l4;
}
}
i += 1;
}
}
if last >= 0i32 {
SkeletonRelief::CarveChannel(h, n, &(path.GetRange(0i32, (last + 1i32))), &(beds.GetRange(0i32, (last + 1i32))), 350f64, 35f64);
}
SkeletonRelief::SlopeLimit(h, n, r0, r1, c0, c1, m::tan(((SkeletonRelief_Rng::Uniform_2(&*(*rng), (*(*P).CaldeiraParoiMinDeg.p()), (*(*P).CaldeiraParoiMaxDeg.p())) * 3.141592653589793f64) / 180f64)));
let mut lake: bool = false;
let mut lx: f64 = cx;
let mut lz: f64 = cz;
if SkeletonRelief_Rng::Uniform(&*(*rng)) < (*(*P).LacCratere.p()) {
let mut side: f64 = (if SkeletonRelief_Rng::Uniform(&*(*rng)) < 0.5f64 { (-1f64) } else { 1f64 });
lx = ((cx - ((ux * 0.45f64) * rc)) + (((side * uz) * 0.35f64) * rc));
lz = ((cz - ((uz * 0.45f64) * rc)) - (((side * ux) * 0.35f64) * rc));
let mut rl: f64 = SkeletonRelief_Rng::Uniform_2(&*(*rng), 400f64, 750f64);
let mut lw: Ref<SkeletonRelief_Wobble> = SkeletonRelief_Wobble::new(rng, 4i32, 0.15f64);
let mut depth: f64 = SkeletonRelief_Rng::Uniform_2(&*(*rng), 30f64, 60f64);
let mut inner: List<(i32, f64)> = ListV::<(i32, f64)>::new();
let mut around: List<f64> = ListV::<f64>::new();
{
let __a5 = &rho;
let mut __i5 = -1i32;
'l5: loop {
__i5 = __a5.next(__i5);
if __i5 < 0 { break; }
let __x5 = KeyValuePair::new((*__a5.key(__i5)).clone(), (*__a5.val(__i5)).clone());
let mut k: i32 = __x5.Key;

let mut dx: f64 = (SkeletonRelief::CellX(k, n) - lx);
let mut dz: f64 = (SkeletonRelief::CellZ(k, n) - lz);
let mut q: f64 = (((dx * dx) + (dz * dz)).sqrt() / (1f64 + SkeletonRelief_Wobble::At(&*lw, m::atan2(dz, dx))));
if q < (rl * 1.5f64) {
around.Add((*(*h).at(k)));
}
if q < rl {
inner.Add((k, q));
}
}
}
if (around.Count() > 0i32) && (inner.Count() > 0i32) {
around.Sort();
let mut baseH: f64 = (*around.at((around.Count() / 2i32)));
{
let __a6 = &inner;
let mut __i6 = 0i32;
'l6: while __i6 < __a6.Count() {
let __x6 = __a6.at(__i6);
__i6 += 1;
let mut k: i32 = (*__x6).0;
let mut q: f64 = (*__x6).1;

(*(*h).at(k)) = m::mind((*(*h).at(k)), (baseH - (depth * m::clampd((1f64 - ((q / rl) * (q / rl))), 0f64, 1f64))));
}
}
lake = true;
}
}
if SkeletonRelief_Rng::Uniform(&*(*rng)) < (*(*P).ConeInterieur.p()) {
let mut ox: f64 = (cx - lx);
let mut oz: f64 = (cz - lz);
let mut on: f64 = ((ox * ox) + (oz * oz)).sqrt();
if on < 1f64 {
let mut t0: f64 = SkeletonRelief_Rng::Uniform_2(&*(*rng), 0f64, 6.283185307179586f64);
ox = m::cos(t0);
oz = m::sin(t0);
on = 1f64;
}
let mut off: f64 = (SkeletonRelief_Rng::Uniform_2(&*(*rng), 0.1f64, 0.3f64) * rc);
let mut kx: f64 = (cx + ((ox / on) * off));
let mut kz: f64 = (cz + ((oz / on) * off));
let mut rcone: f64 = ((SkeletonRelief_Rng::Uniform_2(&*(*rng), 0.45f64, 0.7f64) * rc) * ell.sqrt());
SkeletonRelief::Cone(rng, h, n, kx, kz, rcone, floor, m::tan(((SkeletonRelief_Rng::Uniform_2(&*(*rng), (*(*P).ConePenteMinDeg.p()), (*(*P).ConePenteMaxDeg.p())) * 3.141592653589793f64) / 180f64)), true, 0f64, 0f64);
}
return (true, lake);

unreachable!()
}
/// SkeletonRelief.cs:2357
pub unsafe fn Cone(rng: &Ref<SkeletonRelief_Rng>, h: &Arr<f64>, n: i32, kx: f64, kz: f64, rcone: f64, baseH: f64, slope: f64, side: bool, tiltX: f64, tiltZ: f64) {
let mut wob: Ref<SkeletonRelief_Wobble> = SkeletonRelief_Wobble::new(rng, 6i32, 0.16f64);
let mut hc: f64 = (slope * rcone);
let mut rcr: f64 = (SkeletonRelief_Rng::Uniform_2(&*(*rng), 0.06f64, 0.11f64) * rcone);
let mut dcr: f64 = (0.3f64 * rcr);
let mut ng: i32 = m::maxi(6i32, m::f64_i32(((((6.283185307179586f64 * rcone) / 450f64) * SkeletonRelief_Rng::Uniform_2(&*(*rng), 0.7f64, 1.3f64)).round_ties_even())));
let mut gA: Arr<f64> = Arr::<f64>::new(ng);
let mut gD: Arr<f64> = Arr::<f64>::new(ng);
let mut gH: Arr<f64> = Arr::<f64>::new(ng);
let mut gW: Arr<f64> = Arr::<f64>::new(ng);
let mut gM: Arr<f64> = Arr::<f64>::new(ng);
let mut gP: Arr<f64> = Arr::<f64>::new(ng);
let mut tot: f64 = 0f64;
{
let mut i: i32 = 0i32;
'l1: while i < ng {
{
{ let __a2 = &gA; let __a2i = i; let __a2v = SkeletonRelief_Rng::Uniform_2(&*(*rng), 0.35f64, 1.65f64); *__a2.at(__a2i) = __a2v; }
tot += (*gA.at(i));
}
i += 1;
}
}
let mut acc: f64 = SkeletonRelief_Rng::Uniform_2(&*(*rng), 0f64, 6.283185307179586f64);
{
let mut i: i32 = 0i32;
'l3: while i < ng {
{
acc += (((*gA.at(i)) / tot) * 2f64) * 3.141592653589793f64;
(*gA.at(i)) = acc;
{ let __a4 = &gD; let __a4i = i; let __a4v = SkeletonRelief_Rng::Uniform_2(&*(*rng), 0.25f64, 1f64); *__a4.at(__a4i) = __a4v; }
{ let __a5 = &gH; let __a5i = i; let __a5v = SkeletonRelief_Rng::Uniform_2(&*(*rng), 0.08f64, 0.6f64); *__a5.at(__a5i) = __a5v; }
{ let __a6 = &gW; let __a6i = i; let __a6v = SkeletonRelief_Rng::Uniform_2(&*(*rng), 0.6f64, 1.5f64); *__a6.at(__a6i) = __a6v; }
{ let __a7 = &gM; let __a7i = i; let __a7v = SkeletonRelief_Rng::Uniform_2(&*(*rng), 0f64, 0.1f64); *__a7.at(__a7i) = __a7v; }
{ let __a8 = &gP; let __a8i = i; let __a8v = SkeletonRelief_Rng::Uniform_2(&*(*rng), 0f64, 6.283185307179586f64); *__a8.at(__a8i) = __a8v; }
}
i += 1;
}
}
let mut half: f64 = (((n as f64) * 60f64) / 2f64);
let mut rcen: i32 = m::f64_i32(m::clampd(((half - kz) / 60f64), 0f64, ((n - 1i32) as f64)));
let mut ccen: i32 = m::f64_i32(m::clampd(((kx + half) / 60f64), 0f64, ((n - 1i32) as f64)));
let mut rad: i32 = (m::f64_i32(((rcone * 1.25f64) / 60f64)) + 2i32);
{
let mut r: i32 = m::maxi((rcen - rad), 2i32);
'l9: while r <= m::mini((rcen + rad), (n - 3i32)) {
{
{
let mut c: i32 = m::maxi((ccen - rad), 2i32);
'l10: while c <= m::mini((ccen + rad), (n - 3i32)) {
'c10: {
let mut k: i32 = ((r * n) + c);
let mut dx: f64 = (SkeletonRelief::CellX(k, n) - kx);
let mut dz: f64 = (SkeletonRelief::CellZ(k, n) - kz);
let mut th: f64 = m::atan2(dz, dx);
let mut rr: f64 = ((dx * dx) + (dz * dz)).sqrt();
let mut re: f64 = (rcone * (1f64 + SkeletonRelief_Wobble::At(&*wob, th)));
if (rr >= re) || ((*(*h).at(k)) <= 0f64) {
break 'c10;
}
let mut f: f64 = (1f64 - (rr / re));
let mut down: f64 = (1f64 - f);
let mut z: f64 = (((baseH + (tiltX * dx)) + (tiltZ * dz)) + (hc * m::pow(f, 1.35f64)));
let mut cut: f64 = 0f64;
{
let mut i: i32 = 0i32;
'l11: while i < ng {
'c11: {
if down <= (*gH.at(i)) {
break 'c11;
}
let mut da: f64 = m::absd(m::ieee_remainder(((th - (*gA.at(i))) - ((*gM.at(i)) * m::sin(((6f64 * down) + (*gP.at(i)))))), 6.283185307179586f64));
let mut wang: f64 = (((*gW.at(i)) * 90f64) / m::maxd(rr, 150f64));
if da > (3f64 * wang) {
break 'c11;
}
let mut grow: f64 = (m::clampd(((down - (*gH.at(i))) / 0.2f64), 0f64, 1f64) * m::clampd(((1f64 - down) / 0.15f64), 0f64, 1f64));
cut = m::maxd(cut, ((((0.07f64 * hc) * (*gD.at(i))) * grow) * m::exp(((-(da / wang)) * (da / wang)))));
}
i += 1;
}
}
z -= cut;
if rr < rcr {
z -= dcr * (1f64 - ((rr / rcr) * (rr / rcr)));
}
if z > (*(*h).at(k)) {
(*(*h).at(k)) = z;
}
}
c += 1;
}
}
}
r += 1;
}
}
if side && (SkeletonRelief_Rng::Uniform(&*(*rng)) < 0.4f64) {
let mut a: f64 = SkeletonRelief_Rng::Uniform_2(&*(*rng), 0f64, 6.283185307179586f64);
let mut d: f64 = (SkeletonRelief_Rng::Uniform_2(&*(*rng), 0.55f64, 0.85f64) * rcone);
let mut sx: f64 = (m::cos(a) * d);
let mut sz: f64 = (m::sin(a) * d);
SkeletonRelief::Cone(rng, h, n, (kx + sx), (kz + sz), (rcone * SkeletonRelief_Rng::Uniform_2(&*(*rng), 0.35f64, 0.55f64)), ((baseH + (tiltX * sx)) + (tiltZ * sz)), (slope * SkeletonRelief_Rng::Uniform_2(&*(*rng), 0.9f64, 1.05f64)), false, tiltX, tiltZ);
}
}
/// SkeletonRelief.cs:2420
pub unsafe fn SummitCone(rng: &Ref<SkeletonRelief_Rng>, P: &Ref<SkeletonRelief_Params>, h: &Arr<f64>, n: i32, yx: f64, yz: f64) {
let mut half: f64 = (((n as f64) * 60f64) / 2f64);
let mut rc0: i32 = m::f64_i32(m::clampd(((half - yz) / 60f64), 0f64, ((n - 1i32) as f64)));
let mut cc0: i32 = m::f64_i32(m::clampd(((yx + half) / 60f64), 0f64, ((n - 1i32) as f64)));
let mut look: i32 = 41i32;
let mut best: i32 = ((rc0 * n) + cc0);
{
let mut r: i32 = m::maxi((rc0 - look), 2i32);
'l1: while r <= m::mini((rc0 + look), (n - 3i32)) {
{
{
let mut c: i32 = m::maxi((cc0 - look), 2i32);
'l2: while c <= m::mini((cc0 + look), (n - 3i32)) {
if (*(*h).at(((r * n) + c))) > (*(*h).at(best)) {
best = ((r * n) + c);
}
c += 1;
}
}
}
r += 1;
}
}
let mut kx: f64 = SkeletonRelief::CellX(best, n);
let mut kz: f64 = SkeletonRelief::CellZ(best, n);
let mut br: i32 = (best / n);
let mut bc: i32 = (best % n);
let mut reach: i32 = 43i32;
let mut dsea: f64 = 2600f64;
{
let mut r: i32 = m::maxi((br - reach), 0i32);
'l3: while r <= m::mini((br + reach), (n - 1i32)) {
{
{
let mut c: i32 = m::maxi((bc - reach), 0i32);
'l4: while c <= m::mini((bc + reach), (n - 1i32)) {
if (*(*h).at(((r * n) + c))) <= 0f64 {
dsea = m::mind(dsea, (((((r - br) * (r - br)) + ((c - bc) * (c - bc))) as f64).sqrt() * 60f64));
}
c += 1;
}
}
}
r += 1;
}
}
let mut want: f64 = SkeletonRelief_Rng::Uniform_2(&*(*rng), (*(*P).ConeRayonMinM.p()), (*(*P).ConeRayonMaxM.p()));
let mut rcone: f64 = m::mind(want, (0.75f64 * dsea));
if rcone < m::mind(700f64, (0.6f64 * want)) {
return;
}
let mut sh: f64 = 0f64;
let mut sx: f64 = 0f64;
let mut sz: f64 = 0f64;
let mut sxx: f64 = 0f64;
let mut szz: f64 = 0f64;
let mut sxz: f64 = 0f64;
let mut sxh: f64 = 0f64;
let mut szh: f64 = 0f64;
let mut cnt: i32 = 0i32;
{
let mut i: i32 = 0i32;
'l5: while i < 48i32 {
'c5: {
let mut a: f64 = ((6.283185307179586f64 * (i as f64)) / 48f64);
let mut ox: f64 = (m::cos(a) * rcone);
let mut oz: f64 = (m::sin(a) * rcone);
let mut r: i32 = m::f64_i32((((half - (kz + oz)) / 60f64).round_ties_even()));
let mut c: i32 = m::f64_i32(((((kx + ox) + half) / 60f64).round_ties_even()));
if ((((r < 0i32) || (c < 0i32)) || (r >= n)) || (c >= n)) || ((*(*h).at(((r * n) + c))) <= 0f64) {
break 'c5;
}
let mut v: f64 = (*(*h).at(((r * n) + c)));
sh += v;
sx += ox;
sz += oz;
sxx += ox * ox;
szz += oz * oz;
sxz += ox * oz;
sxh += ox * v;
szh += oz * v;
cnt += 1;
}
i += 1;
}
}
if cnt < 24i32 {
return;
}
let mut mx: f64 = (sx / (cnt as f64));
let mut mz: f64 = (sz / (cnt as f64));
let mut mh: f64 = (sh / (cnt as f64));
let mut cxx: f64 = ((sxx / (cnt as f64)) - (mx * mx));
let mut czz: f64 = ((szz / (cnt as f64)) - (mz * mz));
let mut cxz: f64 = ((sxz / (cnt as f64)) - (mx * mz));
let mut cxh: f64 = ((sxh / (cnt as f64)) - (mx * mh));
let mut czh: f64 = ((szh / (cnt as f64)) - (mz * mh));
let mut det: f64 = ((cxx * czz) - (cxz * cxz));
let mut gx: f64 = (if m::absd(det) > 1E-09f64 { (((cxh * czz) - (czh * cxz)) / det) } else { 0f64 });
let mut gz: f64 = (if m::absd(det) > 1E-09f64 { (((czh * cxx) - (cxh * cxz)) / det) } else { 0f64 });
let mut gl: f64 = ((gx * gx) + (gz * gz)).sqrt();
let mut gmax: f64 = m::tan(0.3490658503988659f64);
if gl > gmax {
gx *= gmax / gl;
gz *= gmax / gl;
}
let mut b0: f64 = ((mh - (gx * mx)) - (gz * mz));
SkeletonRelief::Cone(rng, h, n, kx, kz, rcone, b0, m::tan(((SkeletonRelief_Rng::Uniform_2(&*(*rng), (*(*P).ConePenteMinDeg.p()), (*(*P).ConePenteMaxDeg.p())) * 3.141592653589793f64) / 180f64)), true, gx, gz);
}
/// SkeletonRelief.cs:2462
pub unsafe fn SlopeLimit(h: &Arr<f64>, n: i32, r0: i32, r1: i32, c0: i32, c1: i32, tan: f64) {
let mut capS: f64 = (tan * 60f64);
let mut capD: f64 = (capS * 1.4142135623730951f64);
{
let mut pass: i32 = 0i32;
'l1: while pass < 60i32 {
{
let mut changed: bool = false;
{
let mut r: i32 = m::maxi(r0, 1i32);
'l2: while r <= m::mini(r1, (n - 2i32)) {
{
{
let mut c: i32 = m::maxi(c0, 1i32);
'l3: while c <= m::mini(c1, (n - 2i32)) {
'c3: {
let mut k: i32 = ((r * n) + c);
let mut hk: f64 = (*(*h).at(k));
if hk <= 0f64 {
break 'c3;
}
let mut cap: f64 = m::mind((m::mind(m::mind((*(*h).at((k - 1i32))), (*(*h).at((k + 1i32)))), m::mind((*(*h).at((k - n))), (*(*h).at((k + n))))) + capS), (m::mind(m::mind((*(*h).at(((k - n) - 1i32))), (*(*h).at(((k - n) + 1i32)))), m::mind((*(*h).at(((k + n) - 1i32))), (*(*h).at(((k + n) + 1i32))))) + capD));
if hk > (cap + 0.01f64) {
(*(*h).at(k)) = cap;
changed = true;
}
}
c += 1;
}
}
}
r += 1;
}
}
if !changed {
break 'l1;
}
}
pass += 1;
}
}
}
}
/// SkeletonRelief.cs:2484
pub struct SkeletonRelief_Work {
pub F: F<Arr<f64>>,
pub A: F<Arr<f64>>,
pub Lap: F<Arr<f64>>,
pub Hv: F<Arr<f64>>,
pub Rcv: F<Arr<i32>>,
pub Hi: F<Arr<i32>>,
pub Order: F<Arr<i32>>,
pub Land: F<Arr<i32>>,
pub Seeds: F<Arr<i32>>,
pub Closed: F<Arr<bool>>,
pub Diag: F<Arr<bool>>,
pub OrderCount: F<i32>,
pub LandCount: F<i32>,
pub SeedCount: F<i32>,
pub FlowTicks: F<i64>,
pub FlowCalls: F<i32>,
pub Steps: F<i32>,
}
impl Body for SkeletonRelief_Work {
fn mark(&self, r: &mut Region) { self.F.mark(r); self.A.mark(r); self.Lap.mark(r); self.Hv.mark(r); self.Rcv.mark(r); self.Hi.mark(r); self.Order.mark(r); self.Land.mark(r); self.Seeds.mark(r); self.Closed.mark(r); self.Diag.mark(r); }
}
impl SkeletonRelief_Work {
pub unsafe fn make() -> Ref<SkeletonRelief_Work> {
let __o: Ref<SkeletonRelief_Work> = Ref::new(zero());
__o
}
}

impl SkeletonRelief_Work {
/// SkeletonRelief.cs:2492
#[inline]
pub unsafe fn new(n: i32) -> Ref<SkeletonRelief_Work> {
let __made: Ref<SkeletonRelief_Work> = SkeletonRelief_Work::make();
let this: &SkeletonRelief_Work = &*__made;
put_in(&raw mut (*this.F.p()), shared_in(this), Arr::<f64>::new(n));
put_in(&raw mut (*this.A.p()), shared_in(this), Arr::<f64>::new(n));
put_in(&raw mut (*this.Lap.p()), shared_in(this), Arr::<f64>::new(n));
put_in(&raw mut (*this.Hv.p()), shared_in(this), Arr::<f64>::new(n));
put_in(&raw mut (*this.Rcv.p()), shared_in(this), Arr::<i32>::new(n));
put_in(&raw mut (*this.Hi.p()), shared_in(this), Arr::<i32>::new(n));
put_in(&raw mut (*this.Order.p()), shared_in(this), Arr::<i32>::new(n));
put_in(&raw mut (*this.Land.p()), shared_in(this), Arr::<i32>::new(n));
put_in(&raw mut (*this.Seeds.p()), shared_in(this), Arr::<i32>::new(n));
put_in(&raw mut (*this.Closed.p()), shared_in(this), Arr::<bool>::new(n));
put_in(&raw mut (*this.Diag.p()), shared_in(this), Arr::<bool>::new(n));
__made
}
}
impl SkeletonRelief {
/// SkeletonRelief.cs:2504
pub unsafe fn Erode(h: &Arr<f64>, sea: &Arr<bool>, n: i32, steps: i32, K: f64, m_: f64, D: f64, aCanal: f64, tanMap: &Arr<f32>, kLat: f64, aLat: f64, kf: &Arr<f32>, rain: &Arr<f32>, w: &Ref<SkeletonRelief_Work>) {
let mut N: i32 = (n * n);
let mut nb8: Arr<i32> = Arr::<i32>::of([((-n) - 1i32), (-n), ((-n) + 1i32), (-1i32), 1i32, (n - 1i32), n, (n + 1i32)]);
let mut dg8: Arr<bool> = Arr::<bool>::of([true, false, true, false, false, true, false, true]);
let mut lc: i32 = 0i32;
let mut sc: i32 = 0i32;
{
let mut c: i32 = 0i32;
'l1: while c < N {
'c1: {
(*(*(*w).Closed.p()).at(c)) = (*(*sea).at(c));
if !(*(*sea).at(c)) {
{ let __a2 = &(*(*w).Land.p()); let __a2i = { let __i3 = lc; lc = __i3 + 1; __i3 }; let __a2v = c; *__a2.at(__a2i) = __a2v; }
break 'c1;
}
let mut r: i32 = (c / n);
let mut x: i32 = (c - (r * n));
if (((r == 0i32) || (x == 0i32)) || (r == (n - 1i32))) || (x == (n - 1i32)) {
break 'c1;
}
{
let mut q: i32 = 0i32;
'l4: while q < 8i32 {
{
if !(*(*sea).at((c + (*nb8.at(q))))) {
{ let __a5 = &(*(*w).Seeds.p()); let __a5i = { let __i6 = sc; sc = __i6 + 1; __i6 }; let __a5v = c; *__a5.at(__a5i) = __a5v; }
break 'l4;
}
}
q += 1;
}
}
}
c += 1;
}
}
(*(*w).LandCount.p()) = lc;
(*(*w).SeedCount.p()) = sc;
let mut F: Arr<f64> = (*(*w).F.p()).clone();
let mut A: Arr<f64> = (*(*w).A.p()).clone();
let mut rcv: Arr<i32> = (*(*w).Rcv.p()).clone();
let mut order: Arr<i32> = (*(*w).Order.p()).clone();
let mut land: Arr<i32> = (*(*w).Land.p()).clone();
let mut diag: Arr<bool> = (*(*w).Diag.p()).clone();
let mut Sq2: f64 = 1.4142135623730951f64;
{
let mut it: i32 = 0i32;
'l7: while it < steps {
{
let mut tf: i64 = terraforge_rt::par::GetTimestamp();
SkeletonRelief::Flow(h, sea, n, w, &nb8, &dg8);
{ let __o9 = (*(*w).FlowTicks.p()); let __r10 = (terraforge_rt::par::GetTimestamp() - tf); (*(*w).FlowTicks.p()) = __o9 + __r10; }
(*(*w).FlowCalls.p()) += 1;
let mut oc: i32 = (*(*w).OrderCount.p());
{
let mut i: i32 = 0i32;
'l11: while i < lc {
(*A.at((*land.at(i)))) = (if !((*rain).is_null()) { ((*(*rain).at((*land.at(i)))) as f64) } else { 1f64 });
i += 1;
}
}
{
let mut i: i32 = 0i32;
'l12: while i < sc {
(*A.at((*(*(*w).Seeds.p()).at(i)))) = 0f64;
i += 1;
}
}
{
let mut i: i32 = (oc - 1i32);
'l13: while i >= 0i32 {
{
let mut c: i32 = (*order.at(i));
let mut r: i32 = (*rcv.at(c));
if r >= 0i32 {
(*A.at(r)) += (*A.at(c));
}
}
i -= 1;
}
}
{
let mut i: i32 = 0i32;
'l14: while i < oc {
'c14: {
let mut c: i32 = (*order.at(i));
let mut r: i32 = (*rcv.at(c));
if r < 0i32 {
break 'c14;
}
let mut hr: f64 = (if (*(*h).at(r)) > 0f64 { (*(*h).at(r)) } else { 0f64 });
let mut a: f64 = ((*A.at(c)) * 3600f64);
if ((*(*h).at(c)) > hr) && (a >= aCanal) {
let mut f: f64 = (((K * ((*(*kf).at(c)) as f64)) * m::pow(a, m_)) / (if (*diag.at(c)) { 1.4142135623730951f64 } else { 1f64 }));
(*(*h).at(c)) = (((*(*h).at(c)) + (f * hr)) / (1f64 + f));
}
}
i += 1;
}
}
if kLat > 0f64 {
{
let mut i: i32 = 0i32;
'l15: while i < lc {
'c15: {
let mut c: i32 = (*land.at(i));
let mut a: f64 = ((*A.at(c)) * 3600f64);
if a < aLat {
break 'c15;
}
let mut ww: f64 = m::mind(((a / aLat).sqrt()), 10f64);
let mut hc: f64 = (*(*h).at(c));
let mut nb: i32 = (c + n);
if (!(*(*sea).at(nb))) && ((*(*h).at(nb)) > hc) {
(*(*h).at(nb)) -= (kLat * ww) * ((*(*h).at(nb)) - hc);
}
nb = (c - n);
if (!(*(*sea).at(nb))) && ((*(*h).at(nb)) > hc) {
(*(*h).at(nb)) -= (kLat * ww) * ((*(*h).at(nb)) - hc);
}
nb = (c + 1i32);
if (!(*(*sea).at(nb))) && ((*(*h).at(nb)) > hc) {
(*(*h).at(nb)) -= (kLat * ww) * ((*(*h).at(nb)) - hc);
}
nb = (c - 1i32);
if (!(*(*sea).at(nb))) && ((*(*h).at(nb)) > hc) {
(*(*h).at(nb)) -= (kLat * ww) * ((*(*h).at(nb)) - hc);
}
}
i += 1;
}
}
}
if !((*tanMap).is_null()) {
{
let mut i: i32 = 0i32;
'l16: while i < oc {
{
let mut c: i32 = (*order.at(i));
let mut capS: f64 = (((*(*tanMap).at(c)) as f64) * 60f64);
let mut capD: f64 = (capS * 1.4142135623730951f64);
let mut hc: f64 = (*(*h).at(c));
{
let mut q: i32 = 0i32;
'l17: while q < 8i32 {
'c17: {
let mut nb: i32 = (c + (*nb8.at(q)));
if (*(*sea).at(nb)) {
break 'c17;
}
let mut cap: f64 = ((*(*h).at(nb)) + (if (*dg8.at(q)) { capD } else { capS }));
if hc > cap {
hc = cap;
}
}
q += 1;
}
}
(*(*h).at(c)) = hc;
}
i += 1;
}
}
}
if D > 0f64 {
let mut lap: Arr<f64> = (*(*w).Lap.p()).clone();
parallel_for(0i32, ((lc + 4095i32) / 4096i32), 0, |b: i32| { {
let mut i: i32 = (b * 4096i32);
let mut e: i32 = m::mini(lc, (i + 4096i32));
'l18: while i < e {
{
let mut c: i32 = (*land.at(i));
(*lap.at(c)) = (((((*(*h).at((c - n))) + (*(*h).at((c + n)))) + (*(*h).at((c - 1i32)))) + (*(*h).at((c + 1i32)))) - (4f64 * (*(*h).at(c))));
}
i += 1;
}
}
 });
parallel_for(0i32, ((lc + 4095i32) / 4096i32), 0, |b: i32| { {
let mut i: i32 = (b * 4096i32);
let mut e: i32 = m::mini(lc, (i + 4096i32));
'l19: while i < e {
{
let mut c: i32 = (*land.at(i));
let mut hn: f64 = ((*(*h).at(c)) + (D * (*lap.at(c))));
(*(*h).at(c)) = (if hn > 0.05f64 { hn } else { 0.05f64 });
}
i += 1;
}
}
 });
}
}
it += 1;
}
}
}
/// SkeletonRelief.cs:2614
pub unsafe fn Flow(h: &Arr<f64>, sea: &Arr<bool>, n: i32, w: &Ref<SkeletonRelief_Work>, nb8: &Arr<i32>, dg8: &Arr<bool>) {
let mut F: Arr<f64> = (*(*w).F.p()).clone();
let mut closed: Arr<bool> = (*(*w).Closed.p()).clone();
let mut hv: Arr<f64> = (*(*w).Hv.p()).clone();
let mut hi: Arr<i32> = (*(*w).Hi.p()).clone();
let mut order: Arr<i32> = (*(*w).Order.p()).clone();
let mut land: Arr<i32> = (*(*w).Land.p()).clone();
let mut lc: i32 = (*(*w).LandCount.p());
{
let mut i: i32 = 0i32;
'l1: while i < lc {
{
let mut c: i32 = (*land.at(i));
(*closed.at(c)) = false;
(*F.at(c)) = (*(*h).at(c));
}
i += 1;
}
}
let mut size: i32 = 0i32;
{
let mut i: i32 = 0i32;
'l2: while i < (*(*w).SeedCount.p()) {
{
let mut s_: i32 = (*(*(*w).Seeds.p()).at(i));
(*F.at(s_)) = (*(*h).at(s_));
size = SkeletonRelief::Push(&hv, &hi, size, (*(*h).at(s_)), s_);
}
i += 1;
}
}
let mut Eps: f64 = 0.0001f64;
let mut oc: i32 = 0i32;
'l3: while size > 0i32 {
let mut v: f64 = (*hv.at(0i32));
let mut c: i32 = (*hi.at(0i32));
size -= 1;
if size > 0i32 {
let mut lv: f64 = (*hv.at(size));
let mut li: i32 = (*hi.at(size));
let mut k: i32 = 0i32;
'l4: loop {
let mut l: i32 = ((2i32 * k) + 1i32);
if l >= size {
break 'l4;
}
let mut rr: i32 = (l + 1i32);
let mut s_: i32 = (if (rr < size) && ((*hv.at(rr)) < (*hv.at(l))) { rr } else { l });
if (*hv.at(s_)) >= lv {
break 'l4;
}
(*hv.at(k)) = (*hv.at(s_));
(*hi.at(k)) = (*hi.at(s_));
k = s_;
}
(*hv.at(k)) = lv;
(*hi.at(k)) = li;
}
if !(*(*sea).at(c)) {
{ let __a5 = &order; let __a5i = { let __i6 = oc; oc = __i6 + 1; __i6 }; let __a5v = c; *__a5.at(__a5i) = __a5v; }
}
{
let mut q: i32 = 0i32;
'l7: while q < 8i32 {
'c7: {
let mut nb: i32 = (c + (*(*nb8).at(q)));
if (*closed.at(nb)) {
break 'c7;
}
(*closed.at(nb)) = true;
if (*F.at(nb)) <= (v + 0.0001f64) {
(*F.at(nb)) = (v + 0.0001f64);
}
size = SkeletonRelief::Push(&hv, &hi, size, (*F.at(nb)), nb);
}
q += 1;
}
}
}
(*(*w).OrderCount.p()) = oc;
let mut rcv: Arr<i32> = (*(*w).Rcv.p()).clone();
let mut diag: Arr<bool> = (*(*w).Diag.p()).clone();
let mut Sq2: f64 = 1.4142135623730951f64;
parallel_for(0i32, ((lc + 4095i32) / 4096i32), 0, |b: i32| { {
let mut i: i32 = (b * 4096i32);
let mut e: i32 = m::mini(lc, (i + 4096i32));
'l8: while i < e {
{
let mut c: i32 = (*land.at(i));
let mut best: f64 = 0f64;
let mut fc: f64 = (*F.at(c));
let mut r: i32 = (-1i32);
let mut dd: bool = false;
{
let mut q: i32 = 0i32;
'l9: while q < 8i32 {
{
let mut nb: i32 = (c + (*(*nb8).at(q)));
let mut drop: f64 = (if (*(*dg8).at(q)) { ((fc - (*F.at(nb))) / 1.4142135623730951f64) } else { (fc - (*F.at(nb))) });
if drop > best {
best = drop;
r = nb;
dd = (*(*dg8).at(q));
}
}
q += 1;
}
}
(*rcv.at(c)) = r;
(*diag.at(c)) = dd;
}
i += 1;
}
}
 });
}
/// SkeletonRelief.cs:2677
#[inline]
pub unsafe fn Push(hv: &Arr<f64>, hi: &Arr<i32>, size: i32, v: f64, i: i32) -> i32 {
let mut k: i32 = size;
'l1: while k > 0i32 {
let mut p: i32 = ((k - 1i32) >> 1i32);
if (*(*hv).at(p)) <= v {
break 'l1;
}
(*(*hv).at(k)) = (*(*hv).at(p));
(*(*hi).at(k)) = (*(*hi).at(p));
k = p;
}
(*(*hv).at(k)) = v;
(*(*hi).at(k)) = i;
return (size + 1i32);

unreachable!()
}
/// SkeletonRelief.cs:2694
pub unsafe fn FillHoles(h: &Arr<f64>, land: &Arr<bool>, n: i32) {
let mut N: i32 = (n * n);
let mut open: Arr<bool> = Arr::<bool>::new(N);
let mut stack: Stack<i32> = StackV::<i32>::new();
{
let mut i: i32 = 0i32;
'l1: while i < n {
{
{
let __a2 = &(Arr::<i32>::of([i, (((n - 1i32) * n) + i), (i * n), (((i * n) + n) - 1i32)]));
let __n2 = __a2.Length();
let mut __i2 = 0i32;
'l2: while __i2 < __n2 {
let __x2 = __a2.ptr().add(__i2 as usize);
__i2 += 1;
let mut c: i32 = (*__x2);
if (!(*(*land).at(c))) && (!(*open.at(c))) {
(*open.at(c)) = true;
stack.Push(c);
}
}
}
}
i += 1;
}
}
'l3: while stack.Count() > 0i32 {
let mut c: i32 = stack.Pop();
let mut r: i32 = (c / n);
let mut x: i32 = (c - (r * n));
if ((r > 0i32) && (!(*(*land).at((c - n))))) && (!(*open.at((c - n)))) {
(*open.at((c - n))) = true;
stack.Push((c - n));
}
if ((r < (n - 1i32)) && (!(*(*land).at((c + n))))) && (!(*open.at((c + n)))) {
(*open.at((c + n))) = true;
stack.Push((c + n));
}
if ((x > 0i32) && (!(*(*land).at((c - 1i32))))) && (!(*open.at((c - 1i32)))) {
(*open.at((c - 1i32))) = true;
stack.Push((c - 1i32));
}
if ((x < (n - 1i32)) && (!(*(*land).at((c + 1i32))))) && (!(*open.at((c + 1i32)))) {
(*open.at((c + 1i32))) = true;
stack.Push((c + 1i32));
}
}
{
let mut c: i32 = 0i32;
'l4: while c < N {
if (!(*(*land).at(c))) && (!(*open.at(c))) {
(*(*h).at(c)) = 1.5f64;
}
c += 1;
}
}
}
/// SkeletonRelief.cs:2723
pub unsafe fn HeroMassif(rng: &Ref<SkeletonRelief_Rng>, h: &Arr<f64>, n: i32) {
let mut N: i32 = (n * n);
let mut top: i32 = 0i32;
{
let mut c: i32 = 0i32;
'l1: while c < N {
if (*(*h).at(c)) > (*(*h).at(top)) {
top = c;
}
c += 1;
}
}
let mut ht: f64 = (*(*h).at(top));
let mut target: f64 = SkeletonRelief_Rng::Uniform_2(&*(*rng), 2400f64, 3200f64);
let mut R: f64 = SkeletonRelief_Rng::Uniform_2(&*(*rng), 8000f64, 11000f64);
if (ht <= 0f64) || (target <= ht) {
return;
}
let mut A: f64 = (target - ht);
let mut tx: f64 = SkeletonRelief::CellX(top, n);
let mut tz: f64 = SkeletonRelief::CellZ(top, n);
let mut carve: f64 = (1f64 + (1.5f64 * m::mind((A / ht), 1.5f64)));
let mut smooth: Arr<f64> = (*h).Clone_();
SkeletonRelief::GaussReflect(&smooth, n, 6f64);
parallel_for(0i32, n, 0, |r: i32| { {
let mut k: i32 = (r * n);
let mut e: i32 = (k + n);
'l2: while k < e {
'c2: {
if (*(*h).at(k)) <= 0f64 {
break 'c2;
}
let mut dx: f64 = (SkeletonRelief::CellX(k, n) - tx);
let mut dz: f64 = (SkeletonRelief::CellZ(k, n) - tz);
let mut u: f64 = (((dx * dx) + (dz * dz)) / (R * R));
if u >= 1f64 {
break 'c2;
}
let mut b: f64 = ((1f64 - u) * (1f64 - u));
(*(*h).at(k)) = m::maxd((((*(*h).at(k)) + (A * b)) + (((carve - 1f64) * b) * ((*(*h).at(k)) - (*smooth.at(k))))), m::mind((*(*h).at(k)), 1f64));
}
k += 1;
}
}
 });
}
/// SkeletonRelief.cs:2752
pub unsafe fn Sharpen(h: &Arr<f64>, n: i32, keep: &Arr<bool>) {
let mut N: i32 = (n * n);
let mut top: f64 = 0f64;
{
let mut c: i32 = 0i32;
'l1: while c < N {
top = m::maxd(top, (*(*h).at(c)));
c += 1;
}
}
if top <= 0f64 {
return;
}
let mut g1: Arr<f64> = (*h).Clone_();
SkeletonRelief::GaussReflect(&g1, n, 2.5f64);
let mut g2: Arr<f64> = (*h).Clone_();
SkeletonRelief::GaussReflect(&g2, n, 7f64);
parallel_for(0i32, n, 0, |r: i32| { {
let mut k: i32 = (r * n);
let mut e: i32 = (k + n);
'l2: while k < e {
'c2: {
if ((*(*h).at(k)) <= 0f64) || (*(*keep).at(k)) {
break 'c2;
}
let mut t: f64 = m::clampd((((*(*h).at(k)) - (0.2f64 * top)) / (0.25f64 * top)), 0f64, 1f64);
let mut w: f64 = ((t * t) * (3f64 - (2f64 * t)));
if w <= 0f64 {
break 'c2;
}
let mut v: f64 = ((*(*h).at(k)) + (w * ((0.6f64 * ((*(*h).at(k)) - (*g1.at(k)))) + (0.3f64 * ((*(*h).at(k)) - (*g2.at(k)))))));
(*(*h).at(k)) = m::maxd(v, m::mind((*(*h).at(k)), 1f64));
}
k += 1;
}
}
 });
}
/// SkeletonRelief.cs:2780
pub unsafe fn ValleyLakes(rng: &Ref<SkeletonRelief_Rng>, h: &Arr<f64>, n: i32, keep: &Arr<bool>, count: i32) -> i32 {
let mut N: i32 = (n * n);
let mut sea: Arr<bool> = Arr::<bool>::new(N);
{
let mut c: i32 = 0i32;
'l1: while c < N {
(*sea.at(c)) = ((*(*h).at(c)) <= 0f64);
c += 1;
}
}
let mut dsea: Arr<f32> = Arr::<f32>::new(N);
let mut near: Arr<i32> = Arr::<i32>::new(N);
SkeletonRelief::Edt(&sea, n, &dsea, &near);
let mut made: List<(f64, f64)> = ListV::<(f64, f64)>::new();
let mut gentle: f64 = m::tan(0.12217304763960307f64);
{
let mut t: i32 = 0i32;
'l2: while (t < 6000i32) && (made.Count() < count) {
'c2: {
let mut r0: i32 = SkeletonRelief_Rng::Integers(&*(*rng), 12i32, (n - 12i32));
let mut c0: i32 = SkeletonRelief_Rng::Integers(&*(*rng), 12i32, (n - 12i32));
let mut v: i32 = ((r0 * n) + c0);
if ((((*sea.at(v)) || (*(*keep).at(v))) || ((*(*h).at(v)) < 80f64)) || ((*(*h).at(v)) > 900f64)) || ((((*dsea.at(v)) as f64) * 60f64) < 1500f64) {
break 'c2;
}
let mut worst: f64 = 0f64;
{
let mut dr: i32 = (-5i32);
'l3: while dr <= 5i32 {
{
{
let mut dc: i32 = (-5i32);
'l4: while dc <= 5i32 {
if (dr != 0i32) || (dc != 0i32) {
worst = m::maxd(worst, (m::absd(((*(*h).at(((((r0 + dr) * n) + c0) + dc))) - (*(*h).at(v)))) / ((((dr * dr) + (dc * dc)) as f64).sqrt() * 60f64)));
}
dc += 5i32;
}
}
}
dr += 5i32;
}
}
if worst > gentle {
break 'c2;
}
let mut ring: f64 = 0f64;
{
let mut i: i32 = 0i32;
'l5: while i < 16i32 {
{
let mut a: f64 = ((6.283185307179586f64 * (i as f64)) / 16f64);
ring += (*(*h).at(((((r0 + m::f64_i32(((10f64 * m::sin(a)).round_ties_even()))) * n) + c0) + m::f64_i32(((10f64 * m::cos(a)).round_ties_even())))));
}
i += 1;
}
}
if ((ring / 16f64) - (*(*h).at(v))) < 25f64 {
break 'c2;
}
let mut x: f64 = SkeletonRelief::CellX(v, n);
let mut z: f64 = SkeletonRelief::CellZ(v, n);
let mut close: bool = false;
{
let __a6 = &made;
let mut __i6 = 0i32;
'l6: while __i6 < __a6.Count() {
let __x6 = __a6.at(__i6);
__i6 += 1;
let mut mx: f64 = (*__x6).0;
let mut mz: f64 = (*__x6).1;

close = close | ((((mx - x) * (mx - x)) + ((mz - z) * (mz - z))) < 9000000f64);
}
}
if close {
break 'c2;
}
let mut rl: f64 = SkeletonRelief_Rng::Uniform_2(&*(*rng), 250f64, 550f64);
let mut depth: f64 = SkeletonRelief_Rng::Uniform_2(&*(*rng), 15f64, 35f64);
let mut rad: i32 = (m::f64_i32(((rl * 1.6f64) / 60f64)) + 2i32);
if ((((r0 - rad) < 2i32) || ((c0 - rad) < 2i32)) || ((r0 + rad) >= (n - 2i32))) || ((c0 + rad) >= (n - 2i32)) {
break 'c2;
}
let mut spill: f64 = f64::MAX;
{
let mut dr: i32 = (-rad);
'l7: while dr <= rad {
{
{
let mut dc: i32 = (-rad);
'l8: while dc <= rad {
{
let mut d: f64 = ((((dr * dr) + (dc * dc)) as f64).sqrt() * 60f64);
if (d >= rl) && (d < (1.25f64 * rl)) {
spill = m::mind(spill, (*(*h).at(((((r0 + dr) * n) + c0) + dc))));
}
}
dc += 1;
}
}
}
dr += 1;
}
}
if (spill == f64::MAX) || (spill <= 5f64) {
break 'c2;
}
{
let mut dr: i32 = (-rad);
'l9: while dr <= rad {
{
{
let mut dc: i32 = (-rad);
'l10: while dc <= rad {
{
let mut k: i32 = ((((r0 + dr) * n) + c0) + dc);
let mut d: f64 = ((((dr * dr) + (dc * dc)) as f64).sqrt() * 60f64);
if d < (1.6f64 * rl) {
(*(*keep).at(k)) = true;
}
if d < rl {
(*(*h).at(k)) = m::mind((*(*h).at(k)), (spill - (depth * (1f64 - ((d / rl) * (d / rl))))));
}
}
dc += 1;
}
}
}
dr += 1;
}
}
made.Add((x, z));
}
t += 1;
}
}
return made.Count();

unreachable!()
}
/// SkeletonRelief.cs:2842
pub unsafe fn AlluvialRise(h: &Arr<f64>, n: i32, keep: &Arr<bool>) {
let mut N: i32 = (n * n);
let mut open: Arr<bool> = Arr::<bool>::new(N);
let mut stack: Stack<i32> = StackV::<i32>::new();
#[inline]
unsafe fn Push(h: &Arr<f64>, open: &Arr<bool>, stack: &Stack<i32>, k: i32) {
if ((*(*h).at(k)) <= 0f64) && (!(*(*open).at(k))) {
(*(*open).at(k)) = true;
(*stack).Push(k);
}
}
{
let mut i: i32 = 0i32;
'l1: while i < n {
Push(h, &open, &stack, i);
Push(h, &open, &stack, (((n - 1i32) * n) + i));
Push(h, &open, &stack, (i * n));
Push(h, &open, &stack, (((i * n) + n) - 1i32));
i += 1;
}
}
'l2: while stack.Count() > 0i32 {
let mut k: i32 = stack.Pop();
let mut r: i32 = (k / n);
let mut c: i32 = (k % n);
if r > 0i32 {
Push(h, &open, &stack, (k - n));
}
if r < (n - 1i32) {
Push(h, &open, &stack, (k + n));
}
if c > 0i32 {
Push(h, &open, &stack, (k - 1i32));
}
if c < (n - 1i32) {
Push(h, &open, &stack, (k + 1i32));
}
}
let mut dist: Arr<f32> = Arr::<f32>::new(N);
let mut near: Arr<i32> = Arr::<i32>::new(N);
SkeletonRelief::Edt(&open, n, &dist, &near);
parallel_for(0i32, n, 0, |r: i32| { {
let mut k: i32 = (r * n);
let mut e: i32 = (k + n);
'l3: while k < e {
'c3: {
if ((*open.at(k)) || (*(*keep).at(k))) || ((*(*h).at(k)) <= 0f64) {
break 'c3;
}
let mut d: f64 = (((*dist.at(k)) as f64) * 60f64);
let mut floor: f64 = ((1f64 + (6f64 * (1f64 - m::exp(((-d) / 500f64))))) + (0.002f64 * d));
if (*(*h).at(k)) < floor {
(*(*h).at(k)) = floor;
}
}
k += 1;
}
}
 });
}
/// SkeletonRelief.cs:2878
pub unsafe fn FillDrownedHeads(h: &Arr<f64>, n: i32, low: f64, share: f64) {
let mut N: i32 = (n * n);
let mut rr: i32 = m::f64_i32((16.666666666666668f64.round_ties_even()));
let mut pre: Arr<i32> = Arr::<i32>::new((n * (n + 1i32)));
{
let mut r: i32 = 0i32;
'l1: while r < n {
{
let mut o: i32 = (r * (n + 1i32));
{
let mut c: i32 = 0i32;
'l2: while c < n {
(*pre.at(((o + c) + 1i32))) = ((*pre.at((o + c))) + (if (*(*h).at(((r * n) + c))) > 0f64 { 1i32 } else { 0i32 }));
c += 1;
}
}
}
r += 1;
}
}
let mut wd: Arr<i32> = Arr::<i32>::new(((2i32 * rr) + 1i32));
let mut disk: i32 = 0i32;
{
let mut dy: i32 = (-rr);
'l3: while dy <= rr {
{
let mut w: i32 = m::f64_i32((((((rr * rr) - (dy * dy)) as f64).sqrt() + 1E-09f64).floor()));
(*wd.at((dy + rr))) = w;
disk += (2i32 * w) + 1i32;
}
dy += 1;
}
}
let mut fill: Arr<f64> = Arr::<f64>::new(N);
parallel_for(0i32, n, 0, |r: i32| { {
let mut c: i32 = 0i32;
'l4: while c < n {
'c4: {
let mut k: i32 = ((r * n) + c);
(*fill.at(k)) = m::NAND;
if !(((*(*h).at(k)) <= 0f64) && ((*(*h).at(k)) > (-low))) {
break 'c4;
}
let mut s_: i32 = 0i32;
{
let mut dy: i32 = (-rr);
'l5: while dy <= rr {
'c5: {
let mut y: i32 = (r + dy);
if (y < 0i32) || (y >= n) {
break 'c5;
}
let mut w: i32 = (*wd.at((dy + rr)));
let mut a: i32 = m::maxi((c - w), 0i32);
let mut b: i32 = m::mini((c + w), (n - 1i32));
s_ += (*pre.at((((y * (n + 1i32)) + b) + 1i32))) - (*pre.at(((y * (n + 1i32)) + a)));
}
dy += 1;
}
}
let mut frac: f64 = ((s_ as f64) / (disk as f64));
if frac > share {
(*fill.at(k)) = (0.4f64 + (6f64 * (frac - share)));
}
}
c += 1;
}
}
 });
{
let mut k: i32 = 0i32;
'l6: while k < N {
if !((*fill.at(k)).is_nan()) {
(*(*h).at(k)) = (*fill.at(k));
}
k += 1;
}
}
}
/// SkeletonRelief.cs:2926
pub unsafe fn ShelfSmooth(h: &Arr<f64>, n: i32, rng: &Ref<SkeletonRelief_Rng>) {
let mut N: i32 = (n * n);
let mut land: Arr<bool> = Arr::<bool>::new(N);
{
let mut c: i32 = 0i32;
'l1: while c < N {
(*land.at(c)) = ((*(*h).at(c)) > 0f64);
c += 1;
}
}
let mut dist: Arr<f32> = Arr::<f32>::new(N);
let mut near: Arr<i32> = Arr::<i32>::new(N);
SkeletonRelief::Edt(&land, n, &dist, &near);
let mut af: Arr<f32> = SkeletonRelief::SmoothField(SkeletonRelief_Rng::Next(&*(*rng)), n, 66.66666666666666f64);
let mut Keep: f64 = 0.2f64;
parallel_for(0i32, n, 0, |r: i32| { {
let mut c: i32 = (r * n);
let mut e: i32 = (c + n);
'l2: while c < e {
'c2: {
if (*land.at(c)) {
break 'c2;
}
let mut d: f64 = m::maxd(((((*dist.at(c)) as f64) * 60f64) - 30f64), 5f64);
if d > 6000f64 {
break 'c2;
}
let mut A: f64 = (0.235f64 + (0.195f64 * m::clampd((0.5f64 + (0.35f64 * ((*af.at(c)) as f64))), 0f64, 1f64)));
let mut target: f64 = (-m::mind((A * m::pow(d, 0.6666666666666666f64)), 90f64));
let mut hn: f64 = (target + (0.2f64 * ((*(*h).at(c)) - target)));
let mut w: f64 = (1f64 - m::clampd(((d - 4000f64) / 2000f64), 0f64, 1f64));
hn = ((*(*h).at(c)) + ((hn - (*(*h).at(c))) * w));
(*(*h).at(c)) = m::mind(hn, (-0.3f64));
}
c += 1;
}
}
 });
}
/// SkeletonRelief.cs:2954
pub unsafe fn Grain(h: &Arr<f64>, n: i32, rng: &Ref<SkeletonRelief_Rng>, grainM: f64) {
let mut N: i32 = (n * n);
let mut g1: Arr<f32> = SkeletonRelief::SmoothField(SkeletonRelief_Rng::Next(&*(*rng)), n, 1f64);
let mut g2: Arr<f32> = SkeletonRelief::SmoothField(SkeletonRelief_Rng::Next(&*(*rng)), n, 2f64);
let mut g4: Arr<f32> = SkeletonRelief::SmoothField(SkeletonRelief_Rng::Next(&*(*rng)), n, 4f64);
let mut sm: Arr<f64> = (*h).Clone_();
SkeletonRelief::GaussReflect(&sm, n, 1.5f64);
let mut curv: Arr<f64> = Arr::<f64>::new(N);
let mut s_: f64 = 0f64;
let mut s2: f64 = 0f64;
let mut cnt: i64 = 0i64;
{
let mut r: i32 = 1i32;
'l1: while r < (n - 1i32) {
{
{
let mut c: i32 = 1i32;
'l2: while c < (n - 1i32) {
{
let mut k: i32 = ((r * n) + c);
let mut v: f64 = (((((*sm.at((k - n))) + (*sm.at((k + n)))) + (*sm.at((k - 1i32)))) + (*sm.at((k + 1i32)))) - (4f64 * (*sm.at(k))));
(*curv.at(k)) = v;
if (*(*h).at(k)) > 0f64 {
s_ += v;
s2 += v * v;
cnt += 1;
}
}
c += 1;
}
}
}
r += 1;
}
}
sm = zero::<Arr<f64>>();
let mut mean: f64 = (if cnt > 0i64 { (s_ / (cnt as f64)) } else { 0f64 });
let mut std: f64 = (if cnt > 0i64 { m::maxd(((s2 / (cnt as f64)) - (mean * mean)), 0f64).sqrt() } else { 1f64 });
let mut outH: Arr<f64> = Arr::<f64>::new(N);
parallel_for(1i32, (n - 1i32), 0, |r: i32| { {
let mut c: i32 = 1i32;
'l3: while c < (n - 1i32) {
'c3: {
let mut k: i32 = ((r * n) + c);
if !((*(*h).at(k)) > 0f64) {
(*outH.at(k)) = m::NAND;
break 'c3;
}
let mut gx: f64 = (((*(*h).at((k + 1i32))) - (*(*h).at((k - 1i32)))) / 120f64);
let mut gy: f64 = (((*(*h).at((k + n))) - (*(*h).at((k - n)))) / 120f64);
let mut slope: f64 = ((m::atan((((gx * gx) + (gy * gy)).sqrt())) * 180f64) / 3.141592653589793f64);
let mut crest: f64 = m::clampd(((-(*curv.at(k))) / (std + 1E-09f64)), 0f64, 3f64);
let mut amp: f64 = ((grainM * m::clampd((slope / 10f64), 0f64, 3f64)) * (1f64 + (0.6f64 * crest)));
let mut g: f64 = (((((*g1.at(k)) as f64) * 0.5f64) + (((*g2.at(k)) as f64) * 0.35f64)) + (((*g4.at(k)) as f64) * 0.15f64));
(*outH.at(k)) = m::maxd(((*(*h).at(k)) + (g * amp)), 0.05f64);
}
c += 1;
}
}
 });
{
let mut r: i32 = 1i32;
'l4: while r < (n - 1i32) {
{
{
let mut c: i32 = 1i32;
'l5: while c < (n - 1i32) {
{
let mut k: i32 = ((r * n) + c);
if (!((*outH.at(k)).is_nan())) && ((*(*h).at(k)) > 0f64) {
(*(*h).at(k)) = (*outH.at(k));
}
}
c += 1;
}
}
}
r += 1;
}
}
}
/// SkeletonRelief.cs:3002
pub unsafe fn SmoothField(seed: u64, n: i32, sigma: f64) -> Arr<f32> {
let mut N: i32 = (n * n);
let mut f: Arr<f32> = Arr::<f32>::new(N);
parallel_for(0i32, n, 0, |j: i32| { let mut s_: u64 = (seed ^ (((j + 1i32) as u64) * 11400714819323198485u64));
let mut r: Ref<SkeletonRelief_Rng> = SkeletonRelief_Rng::new(SkeletonRelief::SplitMix((&raw const s_).cast_mut()));
let mut o: i32 = (j * n);
{
let mut i: i32 = 0i32;
'l1: while i < n {
{
{ let __a2 = &f; let __a2i = (o + i); let __a2v = (SkeletonRelief_Rng::Normal(&*r, 0f64, 1f64) as f32); *__a2.at(__a2i) = __a2v; }
}
i += 1;
}
}
 });
let mut t: Arr<f32> = Arr::<f32>::new(N);
if sigma > 7f64 {
let mut sizes: Arr<i32> = SkeletonRelief::BoxesForGauss(sigma, 3i32);
{
let __a3 = &sizes;
let __n3 = __a3.Length();
let mut __i3 = 0i32;
'l3: while __i3 < __n3 {
let __x3 = __a3.ptr().add(__i3 as usize);
__i3 += 1;
let mut w: i32 = (*__x3);
SkeletonRelief::BoxRowsWrap(&f, n, ((w - 1i32) / 2i32));
}
}
SkeletonRelief::Transpose(&f, &t, n);
{
let __a4 = &sizes;
let __n4 = __a4.Length();
let mut __i4 = 0i32;
'l4: while __i4 < __n4 {
let __x4 = __a4.ptr().add(__i4 as usize);
__i4 += 1;
let mut w: i32 = (*__x4);
SkeletonRelief::BoxRowsWrap(&t, n, ((w - 1i32) / 2i32));
}
}
SkeletonRelief::Transpose(&t, &f, n);
} else {
let mut ker: Arr<f64> = SkeletonRelief::Kernel(sigma);
SkeletonRelief::ConvRowsWrap(&f, &t, n, &ker);
SkeletonRelief::Transpose(&t, &f, n);
SkeletonRelief::ConvRowsWrap(&f, &t, n, &ker);
SkeletonRelief::Transpose(&t, &f, n);
}
let mut sum: f64 = 0f64;
let mut sum2: f64 = 0f64;
{
let mut k: i32 = 0i32;
'l5: while k < N {
{
let mut v: f64 = ((*f.at(k)) as f64);
sum += v;
sum2 += v * v;
}
k += 1;
}
}
let mut mean: f64 = (sum / (N as f64));
let mut std: f64 = m::maxd(((sum2 / (N as f64)) - (mean * mean)), 0f64).sqrt();
let mut inv: f32 = ((1f64 / (std + 1E-12f64)) as f32);
{
let mut k: i32 = 0i32;
'l6: while k < N {
(*f.at(k)) *= inv;
k += 1;
}
}
return f;

unreachable!()
}
/// SkeletonRelief.cs:3038
#[inline]
pub unsafe fn Kernel(sigma: f64) -> Arr<f64> {
let mut rad: i32 = m::f64_i32(((4f64 * sigma) + 0.5f64));
let mut k: Arr<f64> = Arr::<f64>::new(((2i32 * rad) + 1i32));
let mut s_: f64 = 0f64;
{
let mut i: i32 = (-rad);
'l1: while i <= rad {
(*k.at((i + rad))) = m::exp(((((-0.5f64) * (i as f64)) * (i as f64)) / (sigma * sigma)));
s_ += (*k.at((i + rad)));
i += 1;
}
}
{
let mut i: i32 = 0i32;
'l2: while i < k.Length() {
(*k.at(i)) /= s_;
i += 1;
}
}
return k;

unreachable!()
}
/// SkeletonRelief.cs:3049
#[inline]
pub unsafe fn BoxesForGauss(sigma: f64, count: i32) -> Arr<i32> {
let mut wIdeal: f64 = ((((12f64 * sigma) * sigma) / (count as f64)) + 1f64).sqrt();
let mut wl: i32 = m::f64_i32((wIdeal.floor()));
if (wl % 2i32) == 0i32 {
wl -= 1;
}
let mut wu: i32 = (wl + 2i32);
let mut mIdeal: f64 = ((((((12f64 * sigma) * sigma) - (((count * wl) * wl) as f64)) - ((4f64 * (count as f64)) * (wl as f64))) - (3f64 * (count as f64))) / (((-4f64) * (wl as f64)) - 4f64));
let mut m_: i32 = m::f64_i32((mIdeal.round_ties_even()));
let mut sizes: Arr<i32> = Arr::<i32>::new(count);
{
let mut i: i32 = 0i32;
'l1: while i < count {
(*sizes.at(i)) = (if i < m_ { wl } else { wu });
i += 1;
}
}
return sizes;

unreachable!()
}
/// SkeletonRelief.cs:3062
#[inline]
pub unsafe fn Wrap(mut i: i32, n: i32) -> i32 {
i %= n;
return (if i < 0i32 { (i + n) } else { i });

unreachable!()
}
/// SkeletonRelief.cs:3064
pub unsafe fn BoxRowsWrap(f: &Arr<f32>, n: i32, r: i32) {
parallel_for_local(0i32, n, 0, || -> Arr<f32> { Arr::<f32>::new(n)
 }, |j: i32, __o1: &mut Arr<f32>| {  let mut tmp: Arr<f32> = __o1.clone(); let mut o: i32 = (j * n);
let mut acc: f64 = 0f64;
{
let mut k: i32 = (-r);
'l2: while k <= r {
acc += (*(*f).at((o + SkeletonRelief::Wrap(k, n)))) as f64;
k += 1;
}
}
let mut inv: f64 = (1f64 / (((2i32 * r) + 1i32) as f64));
{
let mut i: i32 = 0i32;
'l3: while i < n {
(*tmp.at(i)) = ((acc * inv) as f32);
acc += ((*(*f).at((o + SkeletonRelief::Wrap(((i + r) + 1i32), n)))) - (*(*f).at((o + SkeletonRelief::Wrap((i - r), n))))) as f64;
i += 1;
}
}
array_copy(&tmp, 0i32, &(*f), o, n);
{ *__o1 = tmp.clone(); return; };
 }, |_0: Arr<f32>| {  });
}
/// SkeletonRelief.cs:3082
pub unsafe fn ConvRowsWrap(src: &Arr<f32>, dst: &Arr<f32>, n: i32, ker: &Arr<f64>) {
let mut rad: i32 = ((*ker).Length() / 2i32);
parallel_for(0i32, n, 0, |j: i32| { let mut o: i32 = (j * n);
{
let mut i: i32 = 0i32;
'l1: while i < n {
{
let mut s_: f64 = 0f64;
if (i >= rad) && (i < (n - rad)) {
{
let mut k: i32 = (-rad);
'l2: while k <= rad {
s_ += (*(*ker).at((k + rad))) * ((*(*src).at(((o + i) + k))) as f64);
k += 1;
}
}
} else {
{
let mut k: i32 = (-rad);
'l3: while k <= rad {
s_ += (*(*ker).at((k + rad))) * ((*(*src).at((o + SkeletonRelief::Wrap((i + k), n)))) as f64);
k += 1;
}
}
}
(*(*dst).at((o + i))) = (s_ as f32);
}
i += 1;
}
}
 });
}
/// SkeletonRelief.cs:3100
#[inline]
pub unsafe fn Transpose(src: &Arr<f32>, dst: &Arr<f32>, n: i32) {
parallel_for(0i32, ((n + 31i32) / 32i32), 0, |bj: i32| { {
let mut bi: i32 = 0i32;
'l1: while bi < n {
{
{
let mut j: i32 = (bj * 32i32);
let mut je: i32 = m::mini(n, (j + 32i32));
'l2: while j < je {
{
{
let mut i: i32 = bi;
let mut ie: i32 = m::mini(n, (bi + 32i32));
'l3: while i < ie {
(*(*dst).at(((i * n) + j))) = (*(*src).at(((j * n) + i)));
i += 1;
}
}
}
j += 1;
}
}
}
bi += 32i32;
}
}
 });
}
/// SkeletonRelief.cs:3111
#[inline]
pub unsafe fn Transpose_2(src: &Arr<f64>, dst: &Arr<f64>, n: i32) {
parallel_for(0i32, ((n + 31i32) / 32i32), 0, |bj: i32| { {
let mut bi: i32 = 0i32;
'l1: while bi < n {
{
{
let mut j: i32 = (bj * 32i32);
let mut je: i32 = m::mini(n, (j + 32i32));
'l2: while j < je {
{
{
let mut i: i32 = bi;
let mut ie: i32 = m::mini(n, (bi + 32i32));
'l3: while i < ie {
(*(*dst).at(((i * n) + j))) = (*(*src).at(((j * n) + i)));
i += 1;
}
}
}
j += 1;
}
}
}
bi += 32i32;
}
}
 });
}
/// SkeletonRelief.cs:3122
#[inline]
pub unsafe fn Reflect(mut i: i32, n: i32) -> i32 {
'l1: while (i < 0i32) || (i >= n) {
i = (if i < 0i32 { ((-i) - 1i32) } else { (((2i32 * n) - i) - 1i32) });
}
return i;

unreachable!()
}
/// SkeletonRelief.cs:3129
pub unsafe fn GaussReflect(f: &Arr<f64>, n: i32, sigma: f64) {
let mut ker: Arr<f64> = SkeletonRelief::Kernel(sigma);
let mut rad: i32 = (ker.Length() / 2i32);
let mut t: Arr<f64> = Arr::<f64>::new((*f).Length());
#[inline]
unsafe fn Rows(n: i32, rad: i32, ker: &Arr<f64>, src: &Arr<f64>, dst: &Arr<f64>) {
parallel_for(0i32, n, 0, |j: i32| { let mut o: i32 = (j * n);
{
let mut i: i32 = 0i32;
'l1: while i < n {
{
let mut s_: f64 = 0f64;
if (i >= rad) && (i < (n - rad)) {
{
let mut k: i32 = (-rad);
'l2: while k <= rad {
s_ += (*(*ker).at((k + rad))) * (*(*src).at(((o + i) + k)));
k += 1;
}
}
} else {
{
let mut k: i32 = (-rad);
'l3: while k <= rad {
s_ += (*(*ker).at((k + rad))) * (*(*src).at((o + SkeletonRelief::Reflect((i + k), n))));
k += 1;
}
}
}
(*(*dst).at((o + i))) = s_;
}
i += 1;
}
}
 });
}
Rows(n, rad, &ker, f, &t);
SkeletonRelief::Transpose_2(&t, f, n);
Rows(n, rad, &ker, f, &t);
SkeletonRelief::Transpose_2(&t, f, n);
}
/// SkeletonRelief.cs:3157
pub unsafe fn Edt(feat: &Arr<bool>, n: i32, dist: &Arr<f32>, near: &Arr<i32>) {
let mut N: i32 = (n * n);
let mut g: Arr<f64> = Arr::<f64>::new(N);
let mut gr: Arr<i32> = Arr::<i32>::new(N);
let mut Inf: f64 = 1000000000000f64;
parallel_for(0i32, n, 0, |i: i32| { let mut last: i32 = (-1i32);
{
let mut j: i32 = 0i32;
'l1: while j < n {
{
let mut k: i32 = ((j * n) + i);
if (*(*feat).at(k)) {
last = j;
}
if last >= 0i32 {
let mut d: f64 = ((j - last) as f64);
(*g.at(k)) = (d * d);
(*gr.at(k)) = last;
} else {
(*g.at(k)) = 1000000000000f64;
(*gr.at(k)) = (-1i32);
}
}
j += 1;
}
}
last = (-1i32);
{
let mut j: i32 = (n - 1i32);
'l2: while j >= 0i32 {
{
let mut k: i32 = ((j * n) + i);
if (*(*feat).at(k)) {
last = j;
}
if last >= 0i32 {
let mut d: f64 = ((last - j) as f64);
if (d * d) < (*g.at(k)) {
(*g.at(k)) = (d * d);
(*gr.at(k)) = last;
}
}
}
j -= 1;
}
}
 });
parallel_for_local(0i32, n, 0, || -> (Arr<i32>, Arr<f64>) { (Arr::<i32>::new(n), Arr::<f64>::new((n + 1i32)))
 }, |j: i32, __o3: &mut (Arr<i32>, Arr<f64>)| {  let mut buf: (Arr<i32>, Arr<f64>) = __o3.clone(); let __t4 = buf.clone(); let mut v: Arr<i32> = __t4.0.clone();
let mut z: Arr<f64> = __t4.1.clone();

let mut o: i32 = (j * n);
let mut k: i32 = 0i32;
(*v.at(0i32)) = 0i32;
(*z.at(0i32)) = f64::NEG_INFINITY;
(*z.at(1i32)) = f64::INFINITY;
{
let mut q: i32 = 1i32;
'l5: while q < n {
{
let mut fq: f64 = ((*g.at((o + q))) + ((q as f64) * (q as f64)));
let mut s_: f64 = ((fq - ((*g.at((o + (*v.at(k))))) + (((*v.at(k)) as f64) * ((*v.at(k)) as f64)))) / (2f64 * ((q - (*v.at(k))) as f64)));
'l6: while s_ <= (*z.at(k)) {
k -= 1;
s_ = ((fq - ((*g.at((o + (*v.at(k))))) + (((*v.at(k)) as f64) * ((*v.at(k)) as f64)))) / (2f64 * ((q - (*v.at(k))) as f64)));
}
k += 1;
(*v.at(k)) = q;
(*z.at(k)) = s_;
(*z.at((k + 1i32))) = f64::INFINITY;
}
q += 1;
}
}
k = 0i32;
{
let mut q: i32 = 0i32;
'l7: while q < n {
{
'l8: while (*z.at((k + 1i32))) < (q as f64) {
k += 1;
}
let mut c: i32 = (*v.at(k));
let mut dq: f64 = ((q - c) as f64);
(*(*dist).at((o + q))) = ((((dq * dq) + (*g.at((o + c)))).sqrt()) as f32);
let mut fr: i32 = (*gr.at((o + c)));
(*(*near).at((o + q))) = (if fr >= 0i32 { ((fr * n) + c) } else { (o + q) });
}
q += 1;
}
}
{ *__o3 = buf.clone(); return; };
 }, |_0: (Arr<i32>, Arr<f64>)| {  });
}
/// SkeletonRelief.cs:3215
#[inline]
pub unsafe fn SplitMix(x: *mut u64) -> u64 {
(*x) += 11400714819323198485u64;
let mut z: u64 = (*x);
z = ((z ^ (z >> 30i32)) * 13787848793156543929u64);
z = ((z ^ (z >> 27i32)) * 10723151780598845931u64);
return (z ^ (z >> 31i32));

unreachable!()
}
}
/// SkeletonRelief.cs:3225
pub struct SkeletonRelief_Rng {
pub _s0: F<u64>,
pub _s1: F<u64>,
pub _s2: F<u64>,
pub _s3: F<u64>,
pub _spare: F<f64>,
pub _hasSpare: F<bool>,
}
impl Body for SkeletonRelief_Rng {
fn mark(&self, r: &mut Region) { }
}
impl SkeletonRelief_Rng {
pub unsafe fn make() -> Ref<SkeletonRelief_Rng> {
let __o: Ref<SkeletonRelief_Rng> = Ref::new(zero());
__o
}
}

impl SkeletonRelief_Rng {
/// SkeletonRelief.cs:3231
#[inline]
pub unsafe fn new(seed: u64) -> Ref<SkeletonRelief_Rng> {
let __made: Ref<SkeletonRelief_Rng> = SkeletonRelief_Rng::make();
let this: &SkeletonRelief_Rng = &*__made;
let mut x: u64 = seed;
(*this._s0.p()) = SkeletonRelief::SplitMix((&raw const x).cast_mut());
(*this._s1.p()) = SkeletonRelief::SplitMix((&raw const x).cast_mut());
(*this._s2.p()) = SkeletonRelief::SplitMix((&raw const x).cast_mut());
(*this._s3.p()) = SkeletonRelief::SplitMix((&raw const x).cast_mut());
__made
}
/// SkeletonRelief.cs:3237
#[inline]
pub unsafe fn Rotl(x: u64, k: i32) -> u64 {
((x << k) | (x >> (64i32 - k)))
}
/// SkeletonRelief.cs:3239
#[inline]
pub unsafe fn Next(this: &SkeletonRelief_Rng) -> u64 {
let mut result: u64 = (SkeletonRelief_Rng::Rotl(((*this._s1.p()) * 5u64), 7i32) * 9u64);
let mut t: u64 = ((*this._s1.p()) << 17i32);
(*this._s2.p()) ^= (*this._s0.p());
(*this._s3.p()) ^= (*this._s1.p());
(*this._s1.p()) ^= (*this._s2.p());
(*this._s0.p()) ^= (*this._s3.p());
(*this._s2.p()) ^= t;
(*this._s3.p()) = SkeletonRelief_Rng::Rotl((*this._s3.p()), 45i32);
return result;

unreachable!()
}
/// SkeletonRelief.cs:3249
#[inline]
pub unsafe fn Uniform(this: &SkeletonRelief_Rng) -> f64 {
(((SkeletonRelief_Rng::Next(this) >> 11i32) as f64) * 1.1102230246251565E-16f64)
}
/// SkeletonRelief.cs:3250
#[inline]
pub unsafe fn Uniform_2(this: &SkeletonRelief_Rng, a: f64, b: f64) -> f64 {
(a + ((b - a) * SkeletonRelief_Rng::Uniform(this)))
}
/// SkeletonRelief.cs:3251
#[inline]
pub unsafe fn Integers(this: &SkeletonRelief_Rng, lo: i32, hiExclusive: i32) -> i32 {
(lo + m::f64_i32(m::mind((SkeletonRelief_Rng::Uniform(this) * ((hiExclusive - lo) as f64)), (((hiExclusive - lo) - 1i32) as f64))))
}
/// SkeletonRelief.cs:3253
pub unsafe fn Normal(this: &SkeletonRelief_Rng, mu: f64, sig: f64) -> f64 {
if (*this._hasSpare.p()) {
(*this._hasSpare.p()) = false;
return (mu + (sig * (*this._spare.p())));
}
let mut u: f64 = zero::<f64>();
let mut v: f64 = zero::<f64>();
let mut s_: f64 = zero::<f64>();
'l1: loop {
{
u = ((2f64 * SkeletonRelief_Rng::Uniform(this)) - 1f64);
v = ((2f64 * SkeletonRelief_Rng::Uniform(this)) - 1f64);
s_ = ((u * u) + (v * v));
}
if !(((s_ >= 1f64) || (s_ == 0f64))) { break; }
}
let mut m_: f64 = (((-2f64) * m::log(s_)) / s_).sqrt();
(*this._spare.p()) = (v * m_);
(*this._hasSpare.p()) = true;
return (mu + ((sig * u) * m_));

unreachable!()
}
}
