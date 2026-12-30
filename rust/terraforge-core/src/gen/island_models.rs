//! Logic/IslandModels.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// IslandModels.cs:23
pub struct IslandModels_Model {
pub Id: F<Str>,
pub Name: F<Str>,
pub Type: F<Str>,
pub TypeLabel: F<Str>,
pub Z: F<f64>,
pub ZMin: F<f64>,
pub ZMax: F<f64>,
pub Set: F<Dl<dyn Fn(&Ref<SkeletonRelief_Params>, &Dl<dyn Fn(f64) -> f64>)>>,
}
impl Body for IslandModels_Model {
fn mark(&self, r: &mut Region) { self.Id.mark(r); self.Name.mark(r); self.Type.mark(r); self.TypeLabel.mark(r); self.Set.mark(r); }
}
impl IslandModels_Model {
pub unsafe fn make() -> Ref<IslandModels_Model> {
let __o: Ref<IslandModels_Model> = Ref::new(zero());
__o
}
}

impl IslandModels_Model {
/// IslandModels.cs:30
#[inline]
pub unsafe fn new(id: &Str, name: &Str, type_: &Str, typeLabel: &Str, z: f64, zMin: f64, zMax: f64, set: &Dl<dyn Fn(&Ref<SkeletonRelief_Params>, &Dl<dyn Fn(f64) -> f64>)>) -> Ref<IslandModels_Model> {
let __made: Ref<IslandModels_Model> = IslandModels_Model::make();
let this: &IslandModels_Model = &*__made;
put_in(&raw mut (*this.Id.p()), shared_in(this), (*id).clone());
put_in(&raw mut (*this.Name.p()), shared_in(this), (*name).clone());
put_in(&raw mut (*this.Type.p()), shared_in(this), (*type_).clone());
put_in(&raw mut (*this.TypeLabel.p()), shared_in(this), (*typeLabel).clone());
(*this.Z.p()) = z;
(*this.ZMin.p()) = zMin;
(*this.ZMax.p()) = zMax;
put_in(&raw mut (*this.Set.p()), shared_in(this), (*set).clone());
__made
}
}
impl IslandModels {
/// IslandModels.cs:41
#[inline]
pub unsafe fn Draw(seed: u64) -> Ref<IslandModels_Model> {
let mut all: Arr<Ref<IslandModels_Model>> = (*IslandModels_All.p()).clone();
if all.Length() == 0i32 {
return zero::<Ref<IslandModels_Model>>();
}
let mut s_: u64 = (seed ^ 4399476975731736583u64);
return (*all.at(m::mini(m::f64_i32((IslandModels::Uniform((&raw const s_).cast_mut()) * ((all.Length()) as f64))), (all.Length() - 1i32)))).clone();

unreachable!()
}
/// IslandModels.cs:50
#[inline]
pub unsafe fn Find(id: &Str) -> Ref<IslandModels_Model> {
{
let __a1 = &(*IslandModels_All.p());
let __n1 = __a1.Length();
let mut __i1 = 0i32;
'l1: while __i1 < __n1 {
let __x1 = __a1.ptr().add(__i1 as usize);
__i1 += 1;
let mut m_: Ref<IslandModels_Model> = (*__x1).clone();
if (*m_.Id.p()) == (*id) {
return m_;
}
}
}
return zero::<Ref<IslandModels_Model>>();

unreachable!()
}
/// IslandModels.cs:58
#[inline]
pub unsafe fn Apply(m_: &Ref<IslandModels_Model>, P: &Ref<SkeletonRelief_Params>, seed: u64) {
let s_: Boxed<u64> = BoxedV::new((seed ^ 4399476975731736584u64));
((*(*m_).Set.p()).f())(P, &({ let s_ = s_.clone(); Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(move |v: f64| -> f64 { (v * (1f64 + (0.05f64 * ((2f64 * IslandModels::Uniform(s_.p())) - 1f64))))
 })) }));
(*(*P).HauteurZMin.p()) = (*(*m_).ZMin.p());
(*(*P).HauteurZMax.p()) = (*(*m_).ZMax.p());
}
/// IslandModels.cs:66
#[inline]
pub unsafe fn Uniform(s_: *mut u64) -> f64 {
(*s_) += 11400714819323198485u64;
let mut z: u64 = (*s_);
z = ((z ^ (z >> 30i32)) * 13787848793156543929u64);
z = ((z ^ (z >> 27i32)) * 10723151780598845931u64);
z ^= z >> 31i32;
return (((z >> 11i32) as f64) * 1.1102230246251565E-16f64);

unreachable!()
}
}
