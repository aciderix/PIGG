//! System.Numerics.Vector2 (NVector2 here) and Godot's own value types, with the formulas of .NET 9 and of GodotSharp 4.7.2
//! (MIT), in the same order: the same last bits. Laid out in memory as in C#.

use crate::coll::Key;
use crate::maths::*;
use crate::mem::*;
use std::ops::*;

#[macro_export]
macro_rules! plain_val { ($($t:ty),*) => { $(impl $crate::mem::Val for $t { const PLAIN: bool = true; })* } }

macro_rules! ops { ($t:ident { $($f:ident),+ }) => {
    impl Add for $t { type Output = $t; #[inline(always)] fn add(self, o: $t) -> $t { $t { $($f: self.$f + o.$f),+ } } }
    impl Sub for $t { type Output = $t; #[inline(always)] fn sub(self, o: $t) -> $t { $t { $($f: self.$f - o.$f),+ } } }
    impl Mul for $t { type Output = $t; #[inline(always)] fn mul(self, o: $t) -> $t { $t { $($f: self.$f * o.$f),+ } } }
    impl Div for $t { type Output = $t; #[inline(always)] fn div(self, o: $t) -> $t { $t { $($f: self.$f / o.$f),+ } } }
    impl Mul<f32> for $t { type Output = $t; #[inline(always)] fn mul(self, k: f32) -> $t { $t { $($f: self.$f * k),+ } } }
    impl Mul<$t> for f32 { type Output = $t; #[inline(always)] fn mul(self, v: $t) -> $t { v * self } }
    impl Div<f32> for $t { type Output = $t; #[inline(always)] fn div(self, k: f32) -> $t { $t { $($f: self.$f / k),+ } } }
    impl Neg for $t { type Output = $t; #[inline(always)] fn neg(self) -> $t { $t { $($f: -self.$f),+ } } }
    impl AddAssign for $t { #[inline(always)] fn add_assign(&mut self, o: $t) { *self = *self + o } }
    impl SubAssign for $t { #[inline(always)] fn sub_assign(&mut self, o: $t) { *self = *self - o } }
    impl MulAssign<f32> for $t { #[inline(always)] fn mul_assign(&mut self, k: f32) { *self = *self * k } }
    impl DivAssign<f32> for $t { #[inline(always)] fn div_assign(&mut self, k: f32) { *self = *self / k } }
    impl Val for $t { const PLAIN: bool = true; }
    impl Key for $t {
        fn hash_(&self) -> u64 { let mut h = 17u64; $(h = h.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ Key::hash_(&self.$f);)+ h ^ (h >> 31) }
        fn eq_(&self, o: &Self) -> bool { true $(&& Key::eq_(&self.$f, &o.$f))+ }
    }
} }

// ------------------------------------------------------------------ System.Numerics.Vector2

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct NVector2 {
    pub X: f32,
    pub Y: f32,
}
ops!(NVector2 { X, Y });
impl NVector2 {
    #[inline(always)]
    pub fn new(X: f32, Y: f32) -> Self {
        NVector2 { X, Y }
    }
    pub fn new_1(v: f32) -> Self {
        NVector2 { X: v, Y: v }
    }
    pub const Zero: NVector2 = NVector2 { X: 0.0, Y: 0.0 };
    pub const One: NVector2 = NVector2 { X: 1.0, Y: 1.0 };
    pub const UnitX: NVector2 = NVector2 { X: 1.0, Y: 0.0 };
    pub const UnitY: NVector2 = NVector2 { X: 0.0, Y: 1.0 };
    #[inline(always)]
    pub fn Dot(a: Self, b: Self) -> f32 {
        // (.NET adds its four lanes, the last two zeros: never -0)
        a.X * b.X + a.Y * b.Y + 0.0
    }
    #[inline(always)]
    pub fn DistanceSquared(a: Self, b: Self) -> f32 {
        let d = a - b;
        Self::Dot(d, d)
    }
    #[inline(always)]
    pub fn Distance(a: Self, b: Self) -> f32 {
        Self::DistanceSquared(a, b).sqrt()
    }
    #[inline(always)]
    pub fn LengthSquared(self) -> f32 {
        Self::Dot(self, self)
    }
    #[inline(always)]
    pub fn Length(self) -> f32 {
        self.LengthSquared().sqrt()
    }
    #[inline(always)]
    pub fn Normalize(v: Self) -> Self {
        v / v.Length()
    }
    /// (.NET 9: Vector128.Lerp, a single rounding for the first product and the sum)
    #[inline(always)]
    pub fn Lerp(a: Self, b: Self, t: f32) -> Self {
        let u = 1.0 - t;
        NVector2 { X: a.X.mul_add(u, b.X * t), Y: a.Y.mul_add(u, b.Y * t) }
    }
    #[inline(always)]
    pub fn Min(a: Self, b: Self) -> Self {
        NVector2 { X: minf(a.X, b.X), Y: minf(a.Y, b.Y) }
    }
    #[inline(always)]
    pub fn Max(a: Self, b: Self) -> Self {
        NVector2 { X: maxf(a.X, b.X), Y: maxf(a.Y, b.Y) }
    }
}

// ------------------------------------------------------------------ Godot

/// Godot's Mathf.Lerp
#[inline(always)]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + ((b - a) * t)
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Vector2 {
    pub X: f32,
    pub Y: f32,
}
ops!(Vector2 { X, Y });
impl Vector2 {
    #[inline(always)]
    pub fn new(X: f32, Y: f32) -> Self {
        Vector2 { X, Y }
    }
    pub const Zero: Vector2 = Vector2 { X: 0.0, Y: 0.0 };
    pub const One: Vector2 = Vector2 { X: 1.0, Y: 1.0 };
    pub fn Length(self) -> f32 {
        ((self.X * self.X) + (self.Y * self.Y)).sqrt()
    }
    pub fn LengthSquared(self) -> f32 {
        (self.X * self.X) + (self.Y * self.Y)
    }
    pub fn Dot(self, o: Self) -> f32 {
        (self.X * o.X) + (self.Y * o.Y)
    }
    pub fn DistanceTo(self, o: Self) -> f32 {
        (o - self).Length()
    }
    pub fn Lerp(self, to: Self, t: f32) -> Self {
        Vector2 { X: lerp(self.X, to.X, t), Y: lerp(self.Y, to.Y, t) }
    }
    pub fn Normalized(self) -> Self {
        let l = self.LengthSquared();
        if l == 0.0 {
            return Self::Zero;
        }
        self / l.sqrt()
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Vector3 {
    pub X: f32,
    pub Y: f32,
    pub Z: f32,
}
ops!(Vector3 { X, Y, Z });
impl Vector3 {
    #[inline(always)]
    pub fn new(X: f32, Y: f32, Z: f32) -> Self {
        Vector3 { X, Y, Z }
    }
    pub const Zero: Vector3 = Vector3 { X: 0.0, Y: 0.0, Z: 0.0 };
    pub const One: Vector3 = Vector3 { X: 1.0, Y: 1.0, Z: 1.0 };
    pub const Up: Vector3 = Vector3 { X: 0.0, Y: 1.0, Z: 0.0 };
    pub const Down: Vector3 = Vector3 { X: 0.0, Y: -1.0, Z: 0.0 };
    pub const Right: Vector3 = Vector3 { X: 1.0, Y: 0.0, Z: 0.0 };
    pub const Left: Vector3 = Vector3 { X: -1.0, Y: 0.0, Z: 0.0 };
    pub const Forward: Vector3 = Vector3 { X: 0.0, Y: 0.0, Z: -1.0 };
    pub const Back: Vector3 = Vector3 { X: 0.0, Y: 0.0, Z: 1.0 };
    #[inline(always)]
    pub fn Dot(self, o: Self) -> f32 {
        (self.X * o.X) + (self.Y * o.Y) + (self.Z * o.Z)
    }
    #[inline(always)]
    pub fn Cross(self, o: Self) -> Self {
        Vector3 { X: (self.Y * o.Z) - (self.Z * o.Y), Y: (self.Z * o.X) - (self.X * o.Z), Z: (self.X * o.Y) - (self.Y * o.X) }
    }
    #[inline(always)]
    pub fn LengthSquared(self) -> f32 {
        self.X * self.X + self.Y * self.Y + self.Z * self.Z
    }
    #[inline(always)]
    pub fn Length(self) -> f32 {
        self.LengthSquared().sqrt()
    }
    #[inline(always)]
    pub fn DistanceTo(self, to: Self) -> f32 {
        (to - self).Length()
    }
    pub fn DistanceSquaredTo(self, to: Self) -> f32 {
        (to - self).LengthSquared()
    }
    #[inline(always)]
    pub fn Normalized(self) -> Self {
        let l = self.LengthSquared();
        if l == 0.0 {
            return Self::Zero;
        }
        self / l.sqrt()
    }
    #[inline(always)]
    pub fn Lerp(self, to: Self, t: f32) -> Self {
        Vector3 { X: lerp(self.X, to.X, t), Y: lerp(self.Y, to.Y, t), Z: lerp(self.Z, to.Z, t) }
    }
    #[inline(always)]
    pub fn Min(self, o: Self) -> Self {
        Vector3 { X: minf(self.X, o.X), Y: minf(self.Y, o.Y), Z: minf(self.Z, o.Z) }
    }
    #[inline(always)]
    pub fn Max(self, o: Self) -> Self {
        Vector3 { X: maxf(self.X, o.X), Y: maxf(self.Y, o.Y), Z: maxf(self.Z, o.Z) }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Vector4 {
    pub X: f32,
    pub Y: f32,
    pub Z: f32,
    pub W: f32,
}
ops!(Vector4 { X, Y, Z, W });
impl Vector4 {
    pub fn new(X: f32, Y: f32, Z: f32, W: f32) -> Self {
        Vector4 { X, Y, Z, W }
    }
    pub const Zero: Vector4 = Vector4 { X: 0.0, Y: 0.0, Z: 0.0, W: 0.0 };
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Color {
    pub R: f32,
    pub G: f32,
    pub B: f32,
    pub A: f32,
}
ops!(Color { R, G, B, A });
impl Color {
    pub fn new(R: f32, G: f32, B: f32, A: f32) -> Self {
        Color { R, G, B, A }
    }
    pub fn Lerp(self, to: Self, t: f32) -> Self {
        Color { R: lerp(self.R, to.R, t), G: lerp(self.G, to.G, t), B: lerp(self.B, to.B, t), A: lerp(self.A, to.A, t) }
    }
}

/// Godot's Basis: three rows, its X, Y, Z are its columns.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Basis {
    pub Row0: Vector3,
    pub Row1: Vector3,
    pub Row2: Vector3,
}
plain_val!(Basis);
impl Basis {
    pub const Identity: Basis = Basis {
        Row0: Vector3 { X: 1.0, Y: 0.0, Z: 0.0 },
        Row1: Vector3 { X: 0.0, Y: 1.0, Z: 0.0 },
        Row2: Vector3 { X: 0.0, Y: 0.0, Z: 1.0 },
    };
    /// From its columns.
    #[inline(always)]
    pub fn new(x: Vector3, y: Vector3, z: Vector3) -> Self {
        Basis { Row0: Vector3::new(x.X, y.X, z.X), Row1: Vector3::new(x.Y, y.Y, z.Y), Row2: Vector3::new(x.Z, y.Z, z.Z) }
    }
    /// A turn about an axis.
    pub fn turn(axis: Vector3, angle: f32) -> Self {
        let sq = Vector3::new(axis.X * axis.X, axis.Y * axis.Y, axis.Z * axis.Z);
        let (sin, cos) = sincosf(angle);
        let mut b = Basis::default();
        b.Row0.X = sq.X + cos * (1.0 - sq.X);
        b.Row1.Y = sq.Y + cos * (1.0 - sq.Y);
        b.Row2.Z = sq.Z + cos * (1.0 - sq.Z);
        let t = 1.0 - cos;
        let mut xyzt = axis.X * axis.Y * t;
        let mut zyxs = axis.Z * sin;
        b.Row0.Y = xyzt - zyxs;
        b.Row1.X = xyzt + zyxs;
        xyzt = axis.X * axis.Z * t;
        zyxs = axis.Y * sin;
        b.Row0.Z = xyzt + zyxs;
        b.Row2.X = xyzt - zyxs;
        xyzt = axis.Y * axis.Z * t;
        zyxs = axis.X * sin;
        b.Row1.Z = xyzt - zyxs;
        b.Row2.Y = xyzt + zyxs;
        b
    }
    #[inline(always)]
    pub fn X(&self) -> Vector3 {
        Vector3::new(self.Row0.X, self.Row1.X, self.Row2.X)
    }
    #[inline(always)]
    pub fn Y(&self) -> Vector3 {
        Vector3::new(self.Row0.Y, self.Row1.Y, self.Row2.Y)
    }
    #[inline(always)]
    pub fn Z(&self) -> Vector3 {
        Vector3::new(self.Row0.Z, self.Row1.Z, self.Row2.Z)
    }
    pub fn Determinant(&self) -> f32 {
        let c00 = self.Row1.Y * self.Row2.Z - self.Row1.Z * self.Row2.Y;
        let c10 = self.Row1.Z * self.Row2.X - self.Row1.X * self.Row2.Z;
        let c20 = self.Row1.X * self.Row2.Y - self.Row1.Y * self.Row2.X;
        self.Row0.X * c00 + self.Row0.Y * c10 + self.Row0.Z * c20
    }
    pub fn Inverse(&self) -> Self {
        let (a, b, c) = (self.Row0, self.Row1, self.Row2);
        let c00 = b.Y * c.Z - b.Z * c.Y;
        let c10 = b.Z * c.X - b.X * c.Z;
        let c20 = b.X * c.Y - b.Y * c.X;
        let det = a.X * c00 + a.Y * c10 + a.Z * c20;
        if det == 0.0 {
            throw("InvalidOperationException", "Matrix determinant is zero and cannot be inverted.")
        }
        let i = 1.0 / det;
        let c01 = a.Z * c.Y - a.Y * c.Z;
        let c02 = a.Y * b.Z - a.Z * b.Y;
        let c11 = a.X * c.Z - a.Z * c.X;
        let c12 = a.Z * b.X - a.X * b.Z;
        let c21 = a.Y * c.X - a.X * c.Y;
        let c22 = a.X * b.Y - a.Y * b.X;
        Basis { Row0: Vector3::new(c00 * i, c01 * i, c02 * i), Row1: Vector3::new(c10 * i, c11 * i, c12 * i), Row2: Vector3::new(c20 * i, c21 * i, c22 * i) }
    }
    pub fn Orthonormalized(&self) -> Self {
        let x = self.X().Normalized();
        let mut y = self.Y();
        y = y - x * x.Dot(y);
        y = y.Normalized();
        let mut z = self.Z();
        z = z - x * x.Dot(z) - y * y.Dot(z);
        z = z.Normalized();
        Basis::new(x, y, z)
    }
    pub fn Scaled(&self, s: Vector3) -> Self {
        Basis { Row0: self.Row0 * s.X, Row1: self.Row1 * s.Y, Row2: self.Row2 * s.Z }
    }
    pub fn Transposed(&self) -> Self {
        Basis { Row0: self.X(), Row1: self.Y(), Row2: self.Z() }
    }
    #[inline(always)]
    fn tdotx(&self, v: Vector3) -> f32 {
        self.Row0.X * v.X + self.Row1.X * v.Y + self.Row2.X * v.Z
    }
    #[inline(always)]
    fn tdoty(&self, v: Vector3) -> f32 {
        self.Row0.Y * v.X + self.Row1.Y * v.Y + self.Row2.Y * v.Z
    }
    #[inline(always)]
    fn tdotz(&self, v: Vector3) -> f32 {
        self.Row0.Z * v.X + self.Row1.Z * v.Y + self.Row2.Z * v.Z
    }
}
impl Mul for Basis {
    type Output = Basis;
    fn mul(self, r: Basis) -> Basis {
        let f = |v: Vector3| Vector3::new(r.tdotx(v), r.tdoty(v), r.tdotz(v));
        Basis { Row0: f(self.Row0), Row1: f(self.Row1), Row2: f(self.Row2) }
    }
}
impl Mul<Vector3> for Basis {
    type Output = Vector3;
    #[inline(always)]
    fn mul(self, v: Vector3) -> Vector3 {
        Vector3::new(self.Row0.Dot(v), self.Row1.Dot(v), self.Row2.Dot(v))
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Transform3D {
    pub Basis: Basis,
    pub Origin: Vector3,
}
plain_val!(Transform3D);
impl Transform3D {
    pub const Identity: Transform3D = Transform3D { Basis: Basis::Identity, Origin: Vector3::Zero };
    pub fn new(b: Basis, o: Vector3) -> Self {
        Transform3D { Basis: b, Origin: o }
    }
}
impl Mul<Vector3> for Transform3D {
    type Output = Vector3;
    #[inline(always)]
    fn mul(self, v: Vector3) -> Vector3 {
        Vector3::new(self.Basis.Row0.Dot(v) + self.Origin.X, self.Basis.Row1.Dot(v) + self.Origin.Y, self.Basis.Row2.Dot(v) + self.Origin.Z)
    }
}
impl Mul for Transform3D {
    type Output = Transform3D;
    fn mul(self, r: Transform3D) -> Transform3D {
        Transform3D { Origin: self * r.Origin, Basis: self.Basis * r.Basis }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Aabb {
    pub Position: Vector3,
    pub Size: Vector3,
}
plain_val!(Aabb);
impl Aabb {
    pub fn new(p: Vector3, s: Vector3) -> Self {
        Aabb { Position: p, Size: s }
    }
    pub fn End(&self) -> Vector3 {
        self.Position + self.Size
    }
}

// ------------------------------------------------------------------ KeyValuePair, DateTime, TimeSpan

#[derive(Clone, Copy)]
pub struct KeyValuePair<K, V> {
    pub Key: K,
    pub Value: V,
}
impl<K: Val, V: Val> Val for KeyValuePair<K, V> {
    const PLAIN: bool = K::PLAIN && V::PLAIN;
    fn mark(&self, r: &mut Region) {
        self.Key.mark(r);
        self.Value.mark(r)
    }
}
impl<K, V> KeyValuePair<K, V> {
    pub fn new(Key: K, Value: V) -> Self {
        KeyValuePair { Key, Value }
    }
}
