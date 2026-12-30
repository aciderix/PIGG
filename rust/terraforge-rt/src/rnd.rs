//! System.Random with a seed: Knuth's subtractive generator, as .NET has kept it for given seeds.

use crate::maths::{f64_i32, f64_i64};
use crate::mem::*;
use std::cell::UnsafeCell;

pub struct RandomV {
    s: UnsafeCell<([i32; 56], usize, usize)>,
}
pub type Random = Ref<RandomV>;
impl Body for RandomV {
    fn mark(&self, _r: &mut Region) {}
}
impl RandomV {
    pub fn new(seed: i32) -> Random {
        let mut a = [0i32; 56];
        let sub = if seed == i32::MIN { i32::MAX } else { seed.abs() };
        let mut mj = 161803398i32.wrapping_sub(sub);
        a[55] = mj;
        let mut mk = 1i32;
        let mut ii = 0usize;
        for _ in 1..55 {
            ii += 21;
            if ii >= 55 {
                ii -= 55
            }
            a[ii] = mk;
            mk = mj.wrapping_sub(mk);
            if mk < 0 {
                mk = mk.wrapping_add(i32::MAX)
            }
            mj = a[ii]
        }
        for _ in 1..5 {
            for i in 1..56usize {
                let mut n = i + 30;
                if n >= 55 {
                    n -= 55
                }
                a[i] = a[i].wrapping_sub(a[1 + n]);
                if a[i] < 0 {
                    a[i] = a[i].wrapping_add(i32::MAX)
                }
            }
        }
        Ref::new(RandomV { s: UnsafeCell::new((a, 0, 21)) })
    }
    fn internal(&self) -> i32 {
        let (a, n, np) = unsafe { &mut *self.s.get() };
        *n += 1;
        if *n >= 56 {
            *n = 1
        }
        *np += 1;
        if *np >= 56 {
            *np = 1
        }
        let mut r = a[*n].wrapping_sub(a[*np]);
        if r == i32::MAX {
            r -= 1
        }
        if r < 0 {
            r = r.wrapping_add(i32::MAX)
        }
        a[*n] = r;
        r
    }
    fn large(&self) -> f64 {
        let mut r = self.internal();
        if self.internal() % 2 == 0 {
            r = -r
        }
        let d = r as f64 + (i32::MAX - 1) as f64;
        d / (2u32 * i32::MAX as u32 - 1) as f64
    }
    pub fn NextDouble(&self) -> f64 {
        self.internal() as f64 * (1.0 / i32::MAX as f64)
    }
    pub fn Next(&self) -> i32 {
        self.internal()
    }
    pub fn Next_1(&self, max: i32) -> i32 {
        if max < 0 {
            throw("ArgumentOutOfRangeException", "maxValue")
        }
        f64_i32(self.NextDouble() * max as f64)
    }
    pub fn Next_2(&self, min: i32, max: i32) -> i32 {
        if min > max {
            throw("ArgumentOutOfRangeException", "minValue")
        }
        let range = max as i64 - min as i64;
        if range <= i32::MAX as i64 {
            f64_i32(self.NextDouble() * range as f64).wrapping_add(min)
        } else {
            (f64_i64(self.large() * range as f64) + min as i64) as i32
        }
    }
    pub fn NextSingle(&self) -> f32 {
        // (.NET: as many draws as it takes not to round up to 1)
        loop {
            let f = self.NextDouble() as f32;
            if f < 1.0 {
                return f;
            }
        }
    }
}
