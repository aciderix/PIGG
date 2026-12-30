//! World/KitAssembler.Rich.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// KitAssembler.Rich.cs:443
pub static KitAssembler__casters: Lazy<CDict<i32, Arr<Vector3>>> = Lazy::new(|| unsafe { CDictV::<i32, Arr<Vector3>>::new() });
impl KitAssembler {
/// KitAssembler.Rich.cs:447
pub unsafe fn CasterFor(piece: i32) -> Arr<Vector3> {
let mut c: Arr<Vector3> = zero::<Arr<Vector3>>();
if (*KitAssembler__casters.p()).TryGetValue(&piece, (&raw const c).cast_mut()) {
return c;
}
let mut it: Ref<MegaPack_Item> = TownKit::PackItem(piece);
let mut size: Vector3 = { let __c1 = { let __q2 = it.clone(); if !__q2.is_null() { Nullable::some(MegaPack_Item::get_Box(&*__q2).Size) } else { zero::<Nullable<Vector3>>() } }; if __c1.has { __c1.v } else { Vector3::Zero } };
let mut arch: bool = ((!(it.is_null())) && (!(*it.Family.p()).is_null() && ((*it.Family.p()) == s!("arch"))));
let mut cast: bool = ((!(it.is_null())) && (if arch { ((((((((MegaPack_Item::Has(&*it, &s!("balcony")) || MegaPack_Item::Has(&*it, &s!("run"))) || MegaPack_Item::Has(&*it, &s!("awning"))) || MegaPack_Item::Has(&*it, &s!("canopy"))) || MegaPack_Item::Has(&*it, &s!("chimney"))) || ((((!(*it.Name.p()).is_null() && ((*it.Name.p()) == s!("a_sunblind"))) || (!(*it.Name.p()).is_null() && ((*it.Name.p()) == s!("a_shut_bahama")))) || (!(*it.Name.p()).is_null() && ((*it.Name.p()) == s!("a_loft")))) || (!(*it.Name.p()).is_null() && ((*it.Name.p()) == s!("a_dormer"))))) || (*it.Name.p()).StartsWith(&s!("a_arch"))) || (*it.Name.p()).StartsWith(&s!("a_pergola"))) || (*it.Name.p()).StartsWith(&s!("a_arcade"))) } else { (((((!(!(*it.Family.p()).is_null() && ((*it.Family.p()) == s!("climb")))) && (!MegaPack_Item::Has(&*it, &s!("ware")))) && (!MegaPack_Item::Has(&*it, &s!("foot")))) && (m::maxf((size.X), m::maxf((size.Y), (size.Z))) > 0.55f32)) && (size.Y > 0.22f32)) }));
if !cast {
(*KitAssembler__casters.p()).set(piece, zero::<Arr<Vector3>>());
return zero::<Arr<Vector3>>();
}
let mut d: Ref<TownKit_Piece> = crate::hand::MegaPack_Item_Lod(&*it, 2i32);
let mut res: List<Vector3> = ListV::<Vector3>::new();
let mut lo: Vector3 = Vector3::new((1E+09f32), (1E+09f32), (1E+09f32));
let mut hi: Vector3 = (-lo);
{
let mut t: i32 = 0i32;
'l3: while (t + 2i32) < (*d.I.p()).Length() {
'c3: {
if (*(*d.Uv2.p()).at((*(*d.I.p()).at(t)))).X > 79.5f32 {
{
let mut e: i32 = 0i32;
'l4: while e < 3i32 {
lo = lo.Min((*(*d.V.p()).at((*(*d.I.p()).at((t + e))))));
hi = hi.Max((*(*d.V.p()).at((*(*d.I.p()).at((t + e))))));
e += 1;
}
}
break 'c3;
}
{
let mut e: i32 = 0i32;
'l5: while e < 3i32 {
res.Add((*(*d.V.p()).at((*(*d.I.p()).at((t + e))))));
e += 1;
}
}
}
t += 3i32;
}
}
if (hi.X > lo.X) && ((hi.Y - lo.Y) > 0.25f32) {
let mut m_: Vector3 = ((lo + hi) / 2f32);
let mut r: Vector3 = (((hi - lo) / 2f32) * 0.8f32);
let mut n: i32 = 8i32;
#[inline]
unsafe fn Ring(m_: Vector3, r: Vector3, n: i32, i: i32, y: f32, k: f32) -> Vector3 {
(m_ + Vector3::new(((r.X * k) * m::cosf(((6.2831855f32 * (i as f32)) / 8f32))), (r.Y * y), ((r.Z * k) * m::sinf(((6.2831855f32 * (i as f32)) / 8f32)))))
}
{
let mut i: i32 = 0i32;
'l6: while i < 8i32 {
{
let mut a0: Vector3 = Ring(m_, r, n, i, (-0.45f32), 0.85f32);
let mut a1: Vector3 = Ring(m_, r, n, (i + 1i32), (-0.45f32), 0.85f32);
let mut b0: Vector3 = Ring(m_, r, n, i, 0.45f32, 0.85f32);
let mut b1: Vector3 = Ring(m_, r, n, (i + 1i32), 0.45f32, 0.85f32);
res.AddRange((Arr::<Vector3>::of([a0, a1, b1, a0, b1, b0, b0, b1, (m_ + Vector3::new(0f32, (r.Y), 0f32)), a1, a0, (m_ - Vector3::new(0f32, (r.Y), 0f32))])).slice());
}
i += 1;
}
}
}
return { let __v7 = (if res.Count() > 0i32 { res.ToArray() } else { zero::<Arr<Vector3>>() }); (*KitAssembler__casters.p()).set(piece, __v7.clone()); __v7 };

unreachable!()
}
}
