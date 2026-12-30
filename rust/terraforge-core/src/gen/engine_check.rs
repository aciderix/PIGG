//! Native/EngineCheck.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// EngineCheck.cs:14
pub struct EngineCheck {}

/// EngineCheck.cs:16
pub struct EngineCheck_Group {
pub Name: F<Str>,
pub D: F<Arr<f64>>,
pub F: F<Arr<f32>>,
pub S: F<Arr<Str>>,
}
impl Body for EngineCheck_Group {
fn mark(&self, r: &mut Region) { self.Name.mark(r); self.D.mark(r); self.F.mark(r); self.S.mark(r); }
}
impl EngineCheck_Group {
pub unsafe fn make() -> Ref<EngineCheck_Group> {
let __o: Ref<EngineCheck_Group> = Ref::new(zero());
__o
}
}

/// EngineCheck.cs:24
pub static EngineCheck_Odd: Lazy<Arr<f32>> = Lazy::new(|| unsafe { Arr::<f32>::of([0f32, (-0f32), 1f32, (-1f32), 0.5f32, (-0.5f32), 1.5f32, 2.5f32, (-2.5f32), 1E-07f32, 10000000f32, (-10000000f32), 3E+09f32, (-3E+09f32), 1E+20f32, (-1E+20f32), f32::MAX, f32::MIN, f32::INFINITY, f32::NEG_INFINITY, m::NANF, 1E-40f32, 0.1f32, 0.3333333f32]) });
impl EngineCheck {
/// EngineCheck.cs:26
#[inline]
pub unsafe fn Floats(seed: i32, n: i32, span: f32) -> Arr<f32> {
let mut r: Random = RandomV::new(seed);
let mut a: Arr<f32> = Arr::<f32>::new(n);
{
let mut i: i32 = 0i32;
'l1: while i < n {
{
{ let __a2 = &a; let __a2i = i; let __a2v = (if i < (*EngineCheck_Odd.p()).Length() { (*(*EngineCheck_Odd.p()).at(i)) } else { ((((r.NextDouble() * 2f64) - 1f64) * (span as f64)) as f32) }); *__a2.at(__a2i) = __a2v; }
}
i += 1;
}
}
return a;

unreachable!()
}
/// EngineCheck.cs:34
#[inline]
pub unsafe fn Map(a: &Arr<f32>, f: &Dl<dyn Fn(f32) -> f32>) -> Arr<f32> {
let mut o: Arr<f32> = Arr::<f32>::new((*a).Length());
{
let mut i: i32 = 0i32;
'l1: while i < (*a).Length() {
{
{ let __a2 = &o; let __a2i = i; let __a2v = ((*f).f())((*(*a).at(i))); *__a2.at(__a2i) = __a2v; }
}
i += 1;
}
}
return o;

unreachable!()
}
/// EngineCheck.cs:35
#[inline]
pub unsafe fn Map2(a: &Arr<f32>, b: &Arr<f32>, f: &Dl<dyn Fn(f32, f32) -> f32>) -> Arr<f32> {
let mut o: Arr<f32> = Arr::<f32>::new((*a).Length());
{
let mut i: i32 = 0i32;
'l1: while i < (*a).Length() {
{
{ let __a2 = &o; let __a2i = i; let __a2v = ((*f).f())((*(*a).at(i)), (*(*b).at((((*a).Length() - 1i32) - i)))); *__a2.at(__a2i) = __a2v; }
}
i += 1;
}
}
return o;

unreachable!()
}
/// EngineCheck.cs:36
#[inline]
pub unsafe fn MapD(a: &Arr<f32>, f: &Dl<dyn Fn(f64) -> f64>) -> Arr<f64> {
let mut o: Arr<f64> = Arr::<f64>::new((*a).Length());
{
let mut i: i32 = 0i32;
'l1: while i < (*a).Length() {
{
{ let __a2 = &o; let __a2i = i; let __a2v = ((*f).f())((((*(*a).at(i)) as f64) * 1.000000001f64)); *__a2.at(__a2i) = __a2v; }
}
i += 1;
}
}
return o;

unreachable!()
}
/// EngineCheck.cs:37
#[inline]
pub unsafe fn MapD2(a: &Arr<f32>, b: &Arr<f32>, f: &Dl<dyn Fn(f64, f64) -> f64>) -> Arr<f64> {
let mut o: Arr<f64> = Arr::<f64>::new((*a).Length());
{
let mut i: i32 = 0i32;
'l1: while i < (*a).Length() {
{
{ let __a2 = &o; let __a2i = i; let __a2v = ((*f).f())((((*(*a).at(i)) as f64) * 1.000000001f64), (((*(*b).at((((*a).Length() - 1i32) - i))) as f64) * 0.999999999f64)); *__a2.at(__a2i) = __a2v; }
}
i += 1;
}
}
return o;

unreachable!()
}
/// EngineCheck.cs:39
pub unsafe fn Maths(seed: i32) -> List<Ref<EngineCheck_Group>> {
let mut l: List<Ref<EngineCheck_Group>> = ListV::<Ref<EngineCheck_Group>>::new();
#[inline]
unsafe fn F(l: &List<Ref<EngineCheck_Group>>, n: &Str, v: &Arr<f32>) {
(*l).Add(({ let mut __o1 = EngineCheck_Group::make(); (*__o1.Name.p()) = (*n).clone();(*__o1.F.p()) = (*v).clone();__o1 }));
}
#[inline]
unsafe fn D(l: &List<Ref<EngineCheck_Group>>, n: &Str, v: &Arr<f64>) {
(*l).Add(({ let mut __o2 = EngineCheck_Group::make(); (*__o2.Name.p()) = (*n).clone();(*__o2.D.p()) = (*v).clone();__o2 }));
}
let mut N: i32 = 4000i32;
let mut a: Arr<f32> = EngineCheck::Floats(seed, 4000i32, 50f32);
let mut b: Arr<f32> = EngineCheck::Floats((seed + 1i32), 4000i32, 50f32);
let mut u: Arr<f32> = EngineCheck::Floats((seed + 2i32), 4000i32, 1f32);
let mut big: Arr<f32> = EngineCheck::Floats((seed + 3i32), 4000i32, 1000000f32);
F(&l, &s!("sin"), &EngineCheck::Map(&a, &(Dl::<dyn Fn(f32) -> f32>::new(std::sync::Arc::new(|__0: f32| m::sinf(__0))))));
F(&l, &s!("cos"), &EngineCheck::Map(&a, &(Dl::<dyn Fn(f32) -> f32>::new(std::sync::Arc::new(|__0: f32| m::cosf(__0))))));
F(&l, &s!("tan"), &EngineCheck::Map(&a, &(Dl::<dyn Fn(f32) -> f32>::new(std::sync::Arc::new(|__0: f32| m::tanf(__0))))));
F(&l, &s!("exp"), &EngineCheck::Map(&u, &(Dl::<dyn Fn(f32) -> f32>::new(std::sync::Arc::new(|__0: f32| m::expf(__0))))));
F(&l, &s!("log"), &EngineCheck::Map(&a, &({ Dl::<dyn Fn(f32) -> f32>::new(std::sync::Arc::new(move |x: f32| -> f32 { m::logf(m::absf(x))
 })) })));
F(&l, &s!("atan"), &EngineCheck::Map(&a, &(Dl::<dyn Fn(f32) -> f32>::new(std::sync::Arc::new(|__0: f32| m::atanf(__0))))));
F(&l, &s!("asin"), &EngineCheck::Map(&u, &(Dl::<dyn Fn(f32) -> f32>::new(std::sync::Arc::new(|__0: f32| m::asinf(__0))))));
F(&l, &s!("acos"), &EngineCheck::Map(&u, &(Dl::<dyn Fn(f32) -> f32>::new(std::sync::Arc::new(|__0: f32| m::acosf(__0))))));
F(&l, &s!("sqrt"), &EngineCheck::Map(&a, &({ Dl::<dyn Fn(f32) -> f32>::new(std::sync::Arc::new(move |x: f32| -> f32 { m::absf(x).sqrt()
 })) })));
F(&l, &s!("round"), &EngineCheck::Map(&a, &(Dl::<dyn Fn(f32) -> f32>::new(std::sync::Arc::new(|__0: f32| __0.round_ties_even())))));
F(&l, &s!("floor"), &EngineCheck::Map(&a, &(Dl::<dyn Fn(f32) -> f32>::new(std::sync::Arc::new(|__0: f32| __0.floor())))));
F(&l, &s!("ceil"), &EngineCheck::Map(&a, &(Dl::<dyn Fn(f32) -> f32>::new(std::sync::Arc::new(|__0: f32| __0.ceil())))));
F(&l, &s!("trunc"), &EngineCheck::Map(&a, &(Dl::<dyn Fn(f32) -> f32>::new(std::sync::Arc::new(|__0: f32| __0.trunc())))));
F(&l, &s!("atan2"), &EngineCheck::Map2(&a, &b, &(Dl::<dyn Fn(f32, f32) -> f32>::new(std::sync::Arc::new(|__0: f32, __1: f32| m::atan2f(__0, __1))))));
F(&l, &s!("pow"), &EngineCheck::Map2(&a, &b, &({ Dl::<dyn Fn(f32, f32) -> f32>::new(std::sync::Arc::new(move |x: f32, y: f32| -> f32 { m::powf(m::absf(x), (y * 0.1f32))
 })) })));
F(&l, &s!("pow 0.5"), &EngineCheck::Map(&a, &({ Dl::<dyn Fn(f32) -> f32>::new(std::sync::Arc::new(move |x: f32| -> f32 { m::powf(m::absf(x), 0.5f32)
 })) })));
F(&l, &s!("pow 2"), &EngineCheck::Map(&a, &({ Dl::<dyn Fn(f32) -> f32>::new(std::sync::Arc::new(move |x: f32| -> f32 { m::powf(x, 2f32)
 })) })));
F(&l, &s!("max"), &EngineCheck::Map2(&a, &b, &(Dl::<dyn Fn(f32, f32) -> f32>::new(std::sync::Arc::new(|__0: f32, __1: f32| m::maxf(__0, __1))))));
F(&l, &s!("min"), &EngineCheck::Map2(&a, &b, &(Dl::<dyn Fn(f32, f32) -> f32>::new(std::sync::Arc::new(|__0: f32, __1: f32| m::minf(__0, __1))))));
F(&l, &s!("max odd"), &EngineCheck::Map2(&a, &a, &(Dl::<dyn Fn(f32, f32) -> f32>::new(std::sync::Arc::new(|__0: f32, __1: f32| m::maxf(__0, __1))))));
F(&l, &s!("min odd"), &EngineCheck::Map2(&a, &a, &(Dl::<dyn Fn(f32, f32) -> f32>::new(std::sync::Arc::new(|__0: f32, __1: f32| m::minf(__0, __1))))));
F(&l, &s!("clamp"), &EngineCheck::Map(&a, &({ Dl::<dyn Fn(f32) -> f32>::new(std::sync::Arc::new(move |x: f32| -> f32 { m::clampf(x, (-3f32), 7f32)
 })) })));
F(&l, &s!("abs"), &EngineCheck::Map(&a, &(Dl::<dyn Fn(f32) -> f32>::new(std::sync::Arc::new(|__0: f32| m::absf(__0))))));
F(&l, &s!("rem"), &EngineCheck::Map2(&a, &b, &({ Dl::<dyn Fn(f32, f32) -> f32>::new(std::sync::Arc::new(move |x: f32, y: f32| -> f32 { (x % y)
 })) })));
D(&l, &s!("Sin"), &EngineCheck::MapD(&a, &(Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(|__0: f64| m::sin(__0))))));
D(&l, &s!("Cos"), &EngineCheck::MapD(&a, &(Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(|__0: f64| m::cos(__0))))));
D(&l, &s!("Tan"), &EngineCheck::MapD(&a, &(Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(|__0: f64| m::tan(__0))))));
D(&l, &s!("Exp"), &EngineCheck::MapD(&u, &(Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(|__0: f64| m::exp(__0))))));
D(&l, &s!("Log"), &EngineCheck::MapD(&a, &({ Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(move |x: f64| -> f64 { m::log(m::absd(x))
 })) })));
D(&l, &s!("Tanh"), &EngineCheck::MapD(&u, &(Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(|__0: f64| m::tanh(__0))))));
D(&l, &s!("Atan"), &EngineCheck::MapD(&a, &(Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(|__0: f64| m::atan(__0))))));
D(&l, &s!("Atan2"), &EngineCheck::MapD2(&a, &b, &(Dl::<dyn Fn(f64, f64) -> f64>::new(std::sync::Arc::new(|__0: f64, __1: f64| m::atan2(__0, __1))))));
D(&l, &s!("Pow"), &EngineCheck::MapD2(&a, &b, &({ Dl::<dyn Fn(f64, f64) -> f64>::new(std::sync::Arc::new(move |x: f64, y: f64| -> f64 { m::pow(m::absd(x), (y * 0.1f64))
 })) })));
D(&l, &s!("Pow 0.5"), &EngineCheck::MapD(&a, &({ Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(move |x: f64| -> f64 { m::pow(m::absd(x), 0.5f64)
 })) })));
D(&l, &s!("Pow 1.6"), &EngineCheck::MapD(&u, &({ Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(move |x: f64| -> f64 { m::pow(m::absd(x), 1.6f64)
 })) })));
D(&l, &s!("Round"), &EngineCheck::MapD(&a, &(Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(|__0: f64| __0.round_ties_even())))));
D(&l, &s!("Round 2"), &EngineCheck::MapD(&a, &({ Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(move |x: f64| -> f64 { m::round_digits(x, 2i32)
 })) })));
D(&l, &s!("Floor"), &EngineCheck::MapD(&a, &(Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(|__0: f64| __0.floor())))));
D(&l, &s!("Ceiling"), &EngineCheck::MapD(&a, &(Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(|__0: f64| __0.ceil())))));
D(&l, &s!("Max"), &EngineCheck::MapD2(&a, &b, &(Dl::<dyn Fn(f64, f64) -> f64>::new(std::sync::Arc::new(|__0: f64, __1: f64| m::maxd(__0, __1))))));
D(&l, &s!("Min"), &EngineCheck::MapD2(&a, &b, &(Dl::<dyn Fn(f64, f64) -> f64>::new(std::sync::Arc::new(|__0: f64, __1: f64| m::mind(__0, __1))))));
D(&l, &s!("IEEERemainder"), &EngineCheck::MapD2(&a, &b, &(Dl::<dyn Fn(f64, f64) -> f64>::new(std::sync::Arc::new(|__0: f64, __1: f64| m::ieee_remainder(__0, __1))))));
D(&l, &s!("rem d"), &EngineCheck::MapD2(&a, &b, &({ Dl::<dyn Fn(f64, f64) -> f64>::new(std::sync::Arc::new(move |x: f64, y: f64| -> f64 { (x % y)
 })) })));
D(&l, &s!("SinCos"), &EngineCheck::MapD(&a, &({ Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(move |x: f64| -> f64 { let __t3 = m::sincos(x); let mut s_: f64 = __t3.0;
let mut c: f64 = __t3.1;

return ((s_ * 3f64) + c);

unreachable!()
 })) })));
F(&l, &s!("lerp f"), &EngineCheck::Map2(&a, &b, &({ Dl::<dyn Fn(f32, f32) -> f32>::new(std::sync::Arc::new(move |x: f32, y: f32| -> f32 { (x + ((y - x) * 0.37f32))
 })) })));
D(&l, &s!("int"), &EngineCheck::MapD(&big, &({ Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(move |x: f64| -> f64 { (m::f64_i32((x * 5000f64)) as f64)
 })) })));
D(&l, &s!("uint"), &EngineCheck::MapD(&big, &({ Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(move |x: f64| -> f64 { (m::f64_u32((x * 5000f64)) as f64)
 })) })));
D(&l, &s!("long"), &EngineCheck::MapD(&big, &({ Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(move |x: f64| -> f64 { (m::f64_i64((x * 1000000000000000f64)) as f64)
 })) })));
D(&l, &s!("ulong"), &EngineCheck::MapD(&big, &({ Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(move |x: f64| -> f64 { (m::f64_u64((x * 1000000000000000f64)) as f64)
 })) })));
D(&l, &s!("byte"), &EngineCheck::MapD(&big, &({ Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(move |x: f64| -> f64 { ((m::f64_i32(x) as u8) as f64)
 })) })));
D(&l, &s!("ushort"), &EngineCheck::MapD(&big, &({ Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(move |x: f64| -> f64 { ((m::f64_i32(x) as u16) as f64)
 })) })));
D(&l, &s!("int f"), &EngineCheck::MapD(&big, &({ Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(move |x: f64| -> f64 { (m::f32_i32(((x * 5000f64) as f32)) as f64)
 })) })));
D(&l, &s!("uint f"), &EngineCheck::MapD(&big, &({ Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(move |x: f64| -> f64 { (m::f32_u32(((x * 5000f64) as f32)) as f64)
 })) })));
D(&l, &s!("wrap"), &EngineCheck::MapD(&big, &({ Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(move |x: f64| -> f64 { let mut k: i32 = m::f64_i32(x);
let mut h: u32 = ((k as u32) * 2654435761u32);
h ^= h >> 13i32;
h *= 1540483477u32;
return ((((h as f64) + ((k * 77777i32) as f64)) + ((k >> 3i32) as f64)) + ((k << 27i32) as f64));

unreachable!()
 })) })));
D(&l, &s!("hash long"), &EngineCheck::MapD(&big, &({ Dl::<dyn Fn(f64) -> f64>::new(std::sync::Arc::new(move |x: f64| -> f64 { let mut k: i32 = m::f64_i32(x);
return (((((k as i64) * 2654435761i64) ^ (m::f64_u32((x * 31f64)) as i64)) as u32) as f64);

unreachable!()
 })) })));
return l;

unreachable!()
}
/// EngineCheck.cs:65
pub unsafe fn Vectors(seed: i32) -> List<Ref<EngineCheck_Group>> {
let mut l: List<Ref<EngineCheck_Group>> = ListV::<Ref<EngineCheck_Group>>::new();
#[inline]
unsafe fn F(l: &List<Ref<EngineCheck_Group>>, n: &Str, v: &Arr<f32>) {
(*l).Add(({ let mut __o1 = EngineCheck_Group::make(); (*__o1.Name.p()) = (*n).clone();(*__o1.F.p()) = (*v).clone();__o1 }));
}
let mut N: i32 = 3000i32;
let mut a: Arr<f32> = EngineCheck::Floats(seed, 6000i32, 300f32);
let mut b: Arr<f32> = EngineCheck::Floats((seed + 1i32), 6000i32, 300f32);
let mut t: Arr<f32> = EngineCheck::Floats((seed + 2i32), 3000i32, 1f32);
let mut p: Arr<NVector2> = Arr::<NVector2>::new(3000i32);
let mut q: Arr<NVector2> = Arr::<NVector2>::new(3000i32);
{
let mut i: i32 = 0i32;
'l2: while i < 3000i32 {
(*p.at(i)) = NVector2::new((*a.at((i * 2i32))), (*a.at(((i * 2i32) + 1i32))));
(*q.at(i)) = NVector2::new((*b.at((5999i32 - (i * 2i32)))), (*b.at((5998i32 - (i * 2i32)))));
i += 1;
}
}
#[inline]
unsafe fn One(N: i32, f: &Dl<dyn Fn(i32) -> f32>) -> Arr<f32> {
let mut o: Arr<f32> = Arr::<f32>::new(3000i32);
{
let mut i: i32 = 0i32;
'l3: while i < 3000i32 {
{
{ let __a4 = &o; let __a4i = i; let __a4v = ((*f).f())(i); *__a4.at(__a4i) = __a4v; }
}
i += 1;
}
}
return o;

unreachable!()
}
#[inline]
unsafe fn Two(N: i32, f: &Dl<dyn Fn(i32) -> NVector2>) -> Arr<f32> {
let mut o: Arr<f32> = Arr::<f32>::new(6000i32);
{
let mut i: i32 = 0i32;
'l5: while i < 3000i32 {
{
let mut v: NVector2 = ((*f).f())(i);
(*o.at((i * 2i32))) = v.X;
(*o.at(((i * 2i32) + 1i32))) = v.Y;
}
i += 1;
}
}
return o;

unreachable!()
}
F(&l, &s!("NV +"), &Two(N, &({ let p = p.clone(); let q = q.clone(); Dl::<dyn Fn(i32) -> NVector2>::new(std::sync::Arc::new(move |i: i32| -> NVector2 { ((*p.at(i)) + (*q.at(i)))
 })) })));
F(&l, &s!("NV -"), &Two(N, &({ let p = p.clone(); let q = q.clone(); Dl::<dyn Fn(i32) -> NVector2>::new(std::sync::Arc::new(move |i: i32| -> NVector2 { ((*p.at(i)) - (*q.at(i)))
 })) })));
F(&l, &s!("NV neg"), &Two(N, &({ let p = p.clone(); Dl::<dyn Fn(i32) -> NVector2>::new(std::sync::Arc::new(move |i: i32| -> NVector2 { (-(*p.at(i)))
 })) })));
F(&l, &s!("NV *"), &Two(N, &({ let p = p.clone(); let q = q.clone(); Dl::<dyn Fn(i32) -> NVector2>::new(std::sync::Arc::new(move |i: i32| -> NVector2 { ((*p.at(i)) * (*q.at(i)))
 })) })));
F(&l, &s!("NV * k"), &Two(N, &({ let p = p.clone(); let t = t.clone(); Dl::<dyn Fn(i32) -> NVector2>::new(std::sync::Arc::new(move |i: i32| -> NVector2 { ((*p.at(i)) * (*t.at(i)))
 })) })));
F(&l, &s!("NV k *"), &Two(N, &({ let t = t.clone(); let p = p.clone(); Dl::<dyn Fn(i32) -> NVector2>::new(std::sync::Arc::new(move |i: i32| -> NVector2 { ((*t.at(i)) * (*p.at(i)))
 })) })));
F(&l, &s!("NV / k"), &Two(N, &({ let p = p.clone(); let t = t.clone(); Dl::<dyn Fn(i32) -> NVector2>::new(std::sync::Arc::new(move |i: i32| -> NVector2 { ((*p.at(i)) / (*t.at(i)))
 })) })));
F(&l, &s!("NV dot"), &One(N, &({ let p = p.clone(); let q = q.clone(); Dl::<dyn Fn(i32) -> f32>::new(std::sync::Arc::new(move |i: i32| -> f32 { NVector2::Dot((*p.at(i)), (*q.at(i)))
 })) })));
F(&l, &s!("NV length"), &One(N, &({ let p = p.clone(); Dl::<dyn Fn(i32) -> f32>::new(std::sync::Arc::new(move |i: i32| -> f32 { (*p.at(i)).Length()
 })) })));
F(&l, &s!("NV length2"), &One(N, &({ let p = p.clone(); Dl::<dyn Fn(i32) -> f32>::new(std::sync::Arc::new(move |i: i32| -> f32 { (*p.at(i)).LengthSquared()
 })) })));
F(&l, &s!("NV distance"), &One(N, &({ let p = p.clone(); let q = q.clone(); Dl::<dyn Fn(i32) -> f32>::new(std::sync::Arc::new(move |i: i32| -> f32 { NVector2::Distance((*p.at(i)), (*q.at(i)))
 })) })));
F(&l, &s!("NV distance2"), &One(N, &({ let p = p.clone(); let q = q.clone(); Dl::<dyn Fn(i32) -> f32>::new(std::sync::Arc::new(move |i: i32| -> f32 { NVector2::DistanceSquared((*p.at(i)), (*q.at(i)))
 })) })));
F(&l, &s!("NV lerp"), &Two(N, &({ let p = p.clone(); let q = q.clone(); let t = t.clone(); Dl::<dyn Fn(i32) -> NVector2>::new(std::sync::Arc::new(move |i: i32| -> NVector2 { NVector2::Lerp((*p.at(i)), (*q.at(i)), (*t.at(i)))
 })) })));
F(&l, &s!("NV normalize"), &Two(N, &({ let p = p.clone(); Dl::<dyn Fn(i32) -> NVector2>::new(std::sync::Arc::new(move |i: i32| -> NVector2 { NVector2::Normalize((*p.at(i)))
 })) })));
F(&l, &s!("NV min"), &Two(N, &({ let p = p.clone(); let q = q.clone(); Dl::<dyn Fn(i32) -> NVector2>::new(std::sync::Arc::new(move |i: i32| -> NVector2 { NVector2::Min((*p.at(i)), (*q.at(i)))
 })) })));
F(&l, &s!("NV max"), &Two(N, &({ let p = p.clone(); let q = q.clone(); Dl::<dyn Fn(i32) -> NVector2>::new(std::sync::Arc::new(move |i: i32| -> NVector2 { NVector2::Max((*p.at(i)), (*q.at(i)))
 })) })));
F(&l, &s!("NV chain"), &Two(N, &({ let q = q.clone(); let p = p.clone(); Dl::<dyn Fn(i32) -> NVector2>::new(std::sync::Arc::new(move |i: i32| -> NVector2 { let mut d: NVector2 = NVector2::Normalize(((*q.at(i)) - (*p.at(i))));
let mut n: NVector2 = NVector2::new((-(d.Y)), (d.X));
return (((*p.at(i)) + (d * 1.7f32)) - ((n * NVector2::Dot((*q.at(i)), n)) * 0.3f32));

unreachable!()
 })) })));
let mut v3: Arr<Vector3> = Arr::<Vector3>::new(3000i32);
let mut w3: Arr<Vector3> = Arr::<Vector3>::new(3000i32);
{
let mut i: i32 = 0i32;
'l6: while i < 3000i32 {
(*v3.at(i)) = Vector3::new(((*p.at(i)).X), ((*q.at(i)).Y), (*t.at(i)));
(*w3.at(i)) = Vector3::new(((*q.at(i)).X), ((*t.at(i)) * 30f32), ((*p.at(i)).Y));
i += 1;
}
}
#[inline]
unsafe fn Three(N: i32, f: &Dl<dyn Fn(i32) -> Vector3>) -> Arr<f32> {
let mut o: Arr<f32> = Arr::<f32>::new(9000i32);
{
let mut i: i32 = 0i32;
'l7: while i < 3000i32 {
{
let mut v: Vector3 = ((*f).f())(i);
(*o.at((i * 3i32))) = v.X;
(*o.at(((i * 3i32) + 1i32))) = v.Y;
(*o.at(((i * 3i32) + 2i32))) = v.Z;
}
i += 1;
}
}
return o;

unreachable!()
}
F(&l, &s!("V3 cross"), &Three(N, &({ let v3 = v3.clone(); let w3 = w3.clone(); Dl::<dyn Fn(i32) -> Vector3>::new(std::sync::Arc::new(move |i: i32| -> Vector3 { (*v3.at(i)).Cross((*w3.at(i)))
 })) })));
F(&l, &s!("V3 normalized"), &Three(N, &({ let v3 = v3.clone(); Dl::<dyn Fn(i32) -> Vector3>::new(std::sync::Arc::new(move |i: i32| -> Vector3 { (*v3.at(i)).Normalized()
 })) })));
F(&l, &s!("V3 length"), &One(N, &({ let v3 = v3.clone(); Dl::<dyn Fn(i32) -> f32>::new(std::sync::Arc::new(move |i: i32| -> f32 { (*v3.at(i)).Length()
 })) })));
F(&l, &s!("V3 dot"), &One(N, &({ let v3 = v3.clone(); let w3 = w3.clone(); Dl::<dyn Fn(i32) -> f32>::new(std::sync::Arc::new(move |i: i32| -> f32 { (*v3.at(i)).Dot((*w3.at(i)))
 })) })));
F(&l, &s!("V3 distance"), &One(N, &({ let v3 = v3.clone(); let w3 = w3.clone(); Dl::<dyn Fn(i32) -> f32>::new(std::sync::Arc::new(move |i: i32| -> f32 { (*v3.at(i)).DistanceTo((*w3.at(i)))
 })) })));
F(&l, &s!("V3 lerp"), &Three(N, &({ let v3 = v3.clone(); let w3 = w3.clone(); let t = t.clone(); Dl::<dyn Fn(i32) -> Vector3>::new(std::sync::Arc::new(move |i: i32| -> Vector3 { (*v3.at(i)).Lerp((*w3.at(i)), (*t.at(i)))
 })) })));
F(&l, &s!("V3 min"), &Three(N, &({ let v3 = v3.clone(); let w3 = w3.clone(); Dl::<dyn Fn(i32) -> Vector3>::new(std::sync::Arc::new(move |i: i32| -> Vector3 { (*v3.at(i)).Min((*w3.at(i)))
 })) })));
F(&l, &s!("V3 max"), &Three(N, &({ let v3 = v3.clone(); let w3 = w3.clone(); Dl::<dyn Fn(i32) -> Vector3>::new(std::sync::Arc::new(move |i: i32| -> Vector3 { (*v3.at(i)).Max((*w3.at(i)))
 })) })));
F(&l, &s!("V3 ops"), &Three(N, &({ let v3 = v3.clone(); let w3 = w3.clone(); Dl::<dyn Fn(i32) -> Vector3>::new(std::sync::Arc::new(move |i: i32| -> Vector3 { (-((((*v3.at(i)) * 0.7f32) + ((*w3.at(i)) / 3.3f32)) - ((*v3.at(i)) * (*w3.at(i)))))
 })) })));
F(&l, &s!("Basis turn"), &Three(N, &({ let w3 = w3.clone(); let t = t.clone(); let v3 = v3.clone(); Dl::<dyn Fn(i32) -> Vector3>::new(std::sync::Arc::new(move |i: i32| -> Vector3 { (Basis::turn((if ((*w3.at(i)).Normalized() == Vector3::Zero) || (!(((*w3.at(i)).Length()).is_finite())) { Vector3::Up } else { (*w3.at(i)).Normalized() }), ((*t.at(i)) * 3f32)) * (*v3.at(i)))
 })) })));
#[inline]
unsafe fn B(t: &Arr<f32>, i: i32) -> Basis {
Basis::turn(Vector3::Up, ((*(*t).at(i)) * 3f32)).Scaled(Vector3::new(1.2f32, 0.9f32, (1f32 + m::absf((*(*t).at(((i % 100i32) + 50i32)))))))
}
F(&l, &s!("Basis product"), &Three(N, &({ let v3 = v3.clone(); let t = t.clone(); Dl::<dyn Fn(i32) -> Vector3>::new(std::sync::Arc::new(move |i: i32| -> Vector3 { ((B(&t, (if (i + 30i32) < 3000i32 { (i + 30i32) } else { i })) * B(&t, 40i32)) * (*v3.at(i)))
 })) })));
F(&l, &s!("Basis inverse"), &Three(N, &({ let v3 = v3.clone(); let t = t.clone(); Dl::<dyn Fn(i32) -> Vector3>::new(std::sync::Arc::new(move |i: i32| -> Vector3 { (B(&t, (if i > 30i32 { i } else { 40i32 })).Inverse() * (*v3.at(i)))
 })) })));
F(&l, &s!("Basis transposed"), &Three(N, &({ let v3 = v3.clone(); let t = t.clone(); Dl::<dyn Fn(i32) -> Vector3>::new(std::sync::Arc::new(move |i: i32| -> Vector3 { (B(&t, (if i > 30i32 { i } else { 40i32 })).Transposed() * (*v3.at(i)))
 })) })));
F(&l, &s!("Basis orthonormalized"), &Three(N, &({ let v3 = v3.clone(); let t = t.clone(); Dl::<dyn Fn(i32) -> Vector3>::new(std::sync::Arc::new(move |i: i32| -> Vector3 { ((B(&t, (if i > 30i32 { i } else { 40i32 })) * B(&t, 41i32)).Orthonormalized() * (*v3.at(i)))
 })) })));
F(&l, &s!("Transform"), &Three(N, &({ let w3 = w3.clone(); let v3 = v3.clone(); let t = t.clone(); Dl::<dyn Fn(i32) -> Vector3>::new(std::sync::Arc::new(move |i: i32| -> Vector3 { ((Transform3D::new(B(&t, (if i > 30i32 { i } else { 40i32 })), (*w3.at(i))) * Transform3D::new(B(&t, 42i32), (*v3.at(i)))) * Vector3::new(1f32, 2f32, 3f32))
 })) })));
return l;

unreachable!()
}
/// EngineCheck.cs:93
pub unsafe fn Draws(seed: i32) -> List<Ref<EngineCheck_Group>> {
let mut l: List<Ref<EngineCheck_Group>> = ListV::<Ref<EngineCheck_Group>>::new();
let mut r: Random = RandomV::new(seed);
let mut d: Arr<f64> = Arr::<f64>::new(2000i32);
{
let mut i: i32 = 0i32;
'l1: while i < d.Length() {
{
{ let __a2 = &d; let __a2i = i; let __a2v = { let __w3 = (i % 5i32); if (__w3 == 0i32) { r.NextDouble() } else if (__w3 == 1i32) { ((r.Next()) as f64) } else if (__w3 == 2i32) { ((r.Next_1((1i32 + i))) as f64) } else if (__w3 == 3i32) { ((r.Next_2((-i), ((i * 3i32) + 1i32))) as f64) } else { ((r.Next_2(i32::MIN, 2147483647i32)) as f64) } }; *__a2.at(__a2i) = __a2v; }
}
i += 1;
}
}
l.Add(({ let mut __o4 = EngineCheck_Group::make(); (*__o4.Name.p()) = s!("Random");(*__o4.D.p()) = d.clone();__o4 }));
{
let __a5 = &(Arr::<i32>::of([2i32, 3i32, 9i32, 16i32, 17i32, 40i32, 200i32, 3000i32]));
let __n5 = __a5.Length();
let mut __i5 = 0i32;
'l5: while __i5 < __n5 {
let __x5 = __a5.ptr().add(__i5 as usize);
__i5 += 1;
let mut n: i32 = (*__x5);
let mut items: List<(i32, i32)> = ListV::<(i32, i32)>::new();
{
let mut i: i32 = 0i32;
'l6: while i < n {
items.Add((r.Next_1(m::maxi(2i32, (n / 6i32))), i));
i += 1;
}
}
let mut a: Arr<(i32, i32)> = items.ToArray();
items.Sort_by(|x_: &(i32, i32), y_: &(i32, i32)| -> i32 { let mut x: (i32, i32) = *x_;
let mut y: (i32, i32) = *y_;
x.0.cmp_(&(y.0))
 });
terraforge_rt::sort::sort_by((a.clone()).slice_mut(), |x_: &(i32, i32), y_: &(i32, i32)| -> i32 { let mut x: (i32, i32) = *x_;
let mut y: (i32, i32) = *y_;
y.0.cmp_(&(x.0))
 });
let mut o: Arr<f64> = Arr::<f64>::new((n * 2i32));
{
let mut i: i32 = 0i32;
'l7: while i < n {
(*o.at(i)) = (((*items.at(i)).1) as f64);
(*o.at((n + i))) = (((*a.at(i)).1) as f64);
i += 1;
}
}
l.Add(({ let mut __o8 = EngineCheck_Group::make(); (*__o8.Name.p()) = { let mut __s = String::new(); __s.push_str("Sort "); Fmt::fmt_(&n, "", &mut __s); Str::new(&__s) };(*__o8.D.p()) = o.clone();__o8 }));
let mut f: List<f32> = ListV::<f32>::new();
{
let mut i: i32 = 0i32;
'l9: while i < n {
f.Add(((r.NextDouble()) as f32));
i += 1;
}
}
f.Sort();
l.Add(({ let mut __o10 = EngineCheck_Group::make(); (*__o10.Name.p()) = { let mut __s = String::new(); __s.push_str("Sort floats "); Fmt::fmt_(&n, "", &mut __s); Str::new(&__s) };(*__o10.F.p()) = f.ToArray();__o10 }));
}
}
let mut q: PriorityQueue<i32, f32> = PriorityQueueV::<i32, f32>::new(0);
let mut got: List<f64> = ListV::<f64>::new();
{
let mut i: i32 = 0i32;
'l11: while i < 3000i32 {
q.Enqueue(i, ((r.Next_1(40i32)) as f32));
if (i % 3i32) == 0i32 {
got.Add(((q.Dequeue()) as f64));
}
i += 1;
}
}
'l12: loop {
let mut e: i32 = zero::<i32>();
let mut pr: f32 = zero::<f32>();
if !(q.TryDequeue((&raw const e).cast_mut(), (&raw const pr).cast_mut())) { break; }
{
got.Add((e as f64));
got.Add((pr as f64));
}
}
l.Add(({ let mut __o13 = EngineCheck_Group::make(); (*__o13.Name.p()) = s!("PriorityQueue");(*__o13.D.p()) = got.ToArray();__o13 }));
let mut dic: Dict<(i32, i32), i32> = DictV::<(i32, i32), i32>::new();
let mut set: HashSet<i64> = HashSetV::<i64>::new();
{
let mut i: i32 = 0i32;
'l14: while i < 4000i32 {
{
let mut k: (i32, i32) = (r.Next_1(60i32), r.Next_1(20i32));
if r.Next_1(3i32) == 0i32 {
dic.Remove(&k);
set.Remove(&((k.0) as i64));
} else {
dic.set(k, i);
set.Add(((((k.0) as i64) * 1000i64) + ((k.1 % 3i32) as i64)));
}
}
i += 1;
}
}
let mut od: List<f64> = ListV::<f64>::new();
{
let __a15 = &dic;
let mut __i15 = -1i32;
'l15: loop {
__i15 = __a15.next(__i15);
if __i15 < 0 { break; }
let __x15 = KeyValuePair::new((*__a15.key(__i15)).clone(), (*__a15.val(__i15)).clone());
let mut kv: KeyValuePair<(i32, i32), i32> = __x15;
od.Add(((kv.Key.0) as f64));
od.Add(((kv.Key.1) as f64));
od.Add(((kv.Value) as f64));
}
}
{
let __a16 = &set;
let mut __i16 = -1i32;
'l16: loop {
__i16 = __a16.next(__i16);
if __i16 < 0 { break; }
let mut x: i64 = (*__a16.key(__i16));
od.Add((x as f64));
}
}
l.Add(({ let mut __o17 = EngineCheck_Group::make(); (*__o17.Name.p()) = s!("Dictionary");(*__o17.D.p()) = od.ToArray();__o17 }));
return l;

unreachable!()
}
/// EngineCheck.cs:135
#[inline]
pub unsafe fn Rivers(gx: i32, gz: i32) -> Ref<IslandHydrology> {
HydrologySystem::Get(gx, gz)
}
/// EngineCheck.cs:138
pub unsafe fn River(x: f64, z: f64) -> Str {
let mut f: Ref<TerrainSampler_Field> = TerrainSampler::GetField((x - 10f64), (z - 10f64), (x + 10f64), (z + 10f64));
let mut dom: i32 = zero::<i32>();
let mut b: f32 = TerrainSampler::SampleBase(&f, x, z, true, (&raw const dom).cast_mut());
let mut hy: Ref<IslandHydrology> = (if dom >= 0i32 { crate::hand::HydrologySystem_TryGet(&((*(*f.Islands.p()).at(dom)).clone())) } else { zero::<Ref<IslandHydrology>>() });
let mut sb: StringBuilder = StringBuilderV::new();
if (hy.is_null()) {
return s!("no rivers");
}
(*IslandHydrology_DbgX.p()) = x;
(*IslandHydrology_DbgZ.p()) = z;
IslandHydrology_DbgOut.put(sb.clone());
let mut h: f32 = TerrainSampler::Sample(&f, x, z, true, (&mut zero::<i32>() as *mut _));
IslandHydrology_DbgOut.put(zero::<StringBuilder>());
{ let __b1 = sb.clone(); __b1.s().push_str("  base "); Fmt::fmt_(&to_str(&b, "R"), "", __b1.s()); __b1.s().push_str(" -> "); Fmt::fmt_(&to_str(&h, "R"), "", __b1.s());  __b1.s().push('\n'); __b1 };
let mut g: f32 = b;
let mut d: f32 = zero::<f32>();
let mut ice: f32 = zero::<f32>();
let mut wet: f32 = zero::<f32>();
IslandHydrology::SampleGrid_2(&*hy, x, z, (&raw const d).cast_mut(), (&raw const ice).cast_mut(), (&raw const wet).cast_mut(), (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _));
{ let __b2 = sb.clone(); __b2.s().push_str("  grid "); Fmt::fmt_(&to_str(&d, "R"), "", __b2.s()); __b2.s().push_str(" ice "); Fmt::fmt_(&ice, "0.00", __b2.s()); __b2.s().push_str(" wet "); Fmt::fmt_(&wet, "0.00", __b2.s());  __b2.s().push('\n'); __b2 };
return sb.ToString();

unreachable!()
}
/// EngineCheck.cs:154
pub unsafe fn Texts(seed: i32) -> List<Ref<EngineCheck_Group>> {
let mut l: List<Ref<EngineCheck_Group>> = ListV::<Ref<EngineCheck_Group>>::new();
let mut ci: () = ();
let mut a: Arr<f32> = EngineCheck::Floats(seed, 600i32, 1000f32);
let mut s_: Arr<f32> = EngineCheck::Floats((seed + 5i32), 600i32, 0.01f32);
#[inline]
unsafe fn Say(a: &Arr<f32>, s_: &Arr<f32>, f: &Dl<dyn Fn(f32) -> Str>) -> Arr<Str> {
let mut o: List<Str> = ListV::<Str>::new();
{
let __a1 = a;
let __n1 = __a1.Length();
let mut __i1 = 0i32;
'l1: while __i1 < __n1 {
let __x1 = __a1.ptr().add(__i1 as usize);
__i1 += 1;
let mut x: f32 = (*__x1);
o.Add((((*f).f())(x)));
}
}
{
let __a2 = s_;
let __n2 = __a2.Length();
let mut __i2 = 0i32;
'l2: while __i2 < __n2 {
let __x2 = __a2.ptr().add(__i2 as usize);
__i2 += 1;
let mut x: f32 = (*__x2);
o.Add((((*f).f())(x)));
}
}
return o.ToArray();

unreachable!()
}
#[inline]
unsafe fn S(l: &List<Ref<EngineCheck_Group>>, n: &Str, v: &Arr<Str>) {
(*l).Add(({ let mut __o3 = EngineCheck_Group::make(); (*__o3.Name.p()) = (*n).clone();(*__o3.S.p()) = (*v).clone();__o3 }));
}
S(&l, &s!("float R"), &Say(&a, &s_, &({ let ci = ci.clone(); Dl::<dyn Fn(f32) -> Str>::new(std::sync::Arc::new(move |x: f32| -> Str { to_str(&x, "R")
 })) })));
S(&l, &s!("float 0"), &Say(&a, &s_, &({ let ci = ci.clone(); Dl::<dyn Fn(f32) -> Str>::new(std::sync::Arc::new(move |x: f32| -> Str { to_str(&x, "0")
 })) })));
S(&l, &s!("float 0.0"), &Say(&a, &s_, &({ let ci = ci.clone(); Dl::<dyn Fn(f32) -> Str>::new(std::sync::Arc::new(move |x: f32| -> Str { to_str(&x, "0.0")
 })) })));
S(&l, &s!("float 0.00"), &Say(&a, &s_, &({ let ci = ci.clone(); Dl::<dyn Fn(f32) -> Str>::new(std::sync::Arc::new(move |x: f32| -> Str { to_str(&x, "0.00")
 })) })));
S(&l, &s!("double R"), &Say(&a, &s_, &({ let ci = ci.clone(); Dl::<dyn Fn(f32) -> Str>::new(std::sync::Arc::new(move |x: f32| -> Str { to_str(&((x as f64) * 1.1f64), "R")
 })) })));
S(&l, &s!("double 0"), &Say(&a, &s_, &({ let ci = ci.clone(); Dl::<dyn Fn(f32) -> Str>::new(std::sync::Arc::new(move |x: f32| -> Str { to_str(&((x as f64) * 1.1f64), "0")
 })) })));
S(&l, &s!("double 0.0"), &Say(&a, &s_, &({ let ci = ci.clone(); Dl::<dyn Fn(f32) -> Str>::new(std::sync::Arc::new(move |x: f32| -> Str { to_str(&((x as f64) * 1.1f64), "0.0")
 })) })));
S(&l, &s!("double 0.00"), &Say(&a, &s_, &({ let ci = ci.clone(); Dl::<dyn Fn(f32) -> Str>::new(std::sync::Arc::new(move |x: f32| -> Str { to_str(&((x as f64) * 1.1f64), "0.00")
 })) })));
S(&l, &s!("int"), &Say(&a, &s_, &({ Dl::<dyn Fn(f32) -> Str>::new(std::sync::Arc::new(move |x: f32| -> Str { { let mut __s = String::new(); Fmt::fmt_(&to_str(&m::f32_i32(x), ""), "", &mut __s); Fmt::fmt_(&to_str(&(m::absl(m::f32_i64(m::clampf(x, (-1000000f32), 1000000f32))) as u32), "x8"), "", &mut __s); Str::new(&__s) }
 })) })));
let mut sb: StringBuilder = StringBuilderV::new();
{
let __a4 = &(Arr::<f32>::of([1f32, 2.5f32, (-3.25f32)]));
let __n4 = __a4.Length();
let mut __i4 = 0i32;
'l4: while __i4 < __n4 {
let __x4 = __a4.ptr().add(__i4 as usize);
__i4 += 1;
let mut x: f32 = (*__x4);
{ let __b5 = { let __b6 = { let __b7 = sb.clone(); __b7.s().push_str("["); Fmt::fmt_(&x, "0.0", __b7.s()); __b7.s().push_str("|"); Fmt::fmt_(&m::f32_i32(x), "", __b7.s()); __b7.s().push_str("|"); Fmt::fmt_(&(x > 0f32), "", __b7.s()); __b7.s().push_str("] ");  __b7 }; Fmt::fmt_(&32u16, "", __b6.s()); __b6 }; Fmt::fmt_(&s!("é"), "", __b5.s()); __b5 };
}
}
S(&l, &s!("StringBuilder"), &(Arr::<Str>::of([sb.ToString(), to_str(&(sb.Length()), "")])));
let mut t: Str = s!("  la Crique, aux  Coques ,x ");
S(&l, &s!("string"), &(Arr::<Str>::of([t.Trim(), t.Substring(3i32), t.Substring_2(2i32, 6i32), to_str(&(t.IndexOf(&s!("aux"))), ""), Str::Join(&s!("|"), (t.Split(44u16, 2i32)).slice()), to_str(&(t.Contains(&s!("Coq"))), ""), to_str(&(s!("château").Length()), ""), to_str(&(s!("château").at(2i32)), "")])));
return l;

unreachable!()
}
}
