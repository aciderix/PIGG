// TerraForge's libm entry points map to the host C on Linux. For WebAssembly,
// evaluate the single-precision transcendental functions in f64 first:
// the final rounding affects the order of cells in the river solver.
pub use libm::*;
macro_rules! float {
    ($f:ident,$d:ident) => {
        pub fn $f(x: f32) -> f32 {
            libm::$d(x as f64) as f32
        }
    };
}
float!(expf, exp);
float!(logf, log);
float!(tanf, tan);
pub fn atan2f(y: f32, x: f32) -> f32 {
    libm::atan2(y as f64, x as f64) as f32
}

// Match the binary32 trigonometric polynomials of the native Linux build.
// Range reduction and coefficients adapted from Arm optimized-routines,
// math/scalar/sincosf{.h,_data.c}. Copyright (c) 2018-2026 Arm Limited.
// Distributed under the MIT license. See THIRD-PARTY.txt.
fn trig(value: f32, cosine: bool) -> f32 {
    use core::f64::consts::{FRAC_2_PI, FRAC_PI_2};
    if !value.is_finite() {
        return f32::NAN;
    }
    if value == 0. {
        return if cosine { 1. } else { value };
    }
    let a = value.abs() as f64;
    let (r, n) = if a < 120.0 {
        let q = (a * FRAC_2_PI).round();
        (a - q * FRAC_PI_2, q as u32)
    } else {
        const INV: [u32; 24] = [
            0xa2, 0xa2f9, 0xa2f983, 0xa2f9836e, 0xf9836e4e, 0x836e4e44, 0x6e4e4415, 0x4e441529,
            0x441529fc, 0x1529fc27, 0x29fc2757, 0xfc2757d1, 0x2757d1f5, 0x57d1f534, 0xd1f534dd,
            0xf534ddc0, 0x34ddc0db, 0xddc0db62, 0xc0db6295, 0xdb629599, 0x6295993c, 0x95993c43,
            0x993c4390, 0x3c439041,
        ];
        let bits = value.to_bits();
        let k = ((bits >> 26) & 15) as usize;
        let m = (((bits & 0x7fffff) | 0x800000) << ((bits >> 23) & 7)) as u64;
        let fraction = ((m * INV[k] as u64) << 32 | (m * INV[k + 8] as u64) >> 32)
            .wrapping_add(m * INV[k + 4] as u64);
        let q = fraction.wrapping_add(1 << 61) >> 62;
        let reduced = fraction.wrapping_sub(q << 62) as i64;
        (reduced as f64 * (FRAC_PI_2 / (1u64 << 62) as f64), q as u32)
    };
    let quadrant = n + cosine as u32;
    let t = r * r;
    let result = if quadrant & 1 == 0 {
        r + r * t * (-0.16666654943701084)
            + r * t * t * (0.008332178146138854 - t * 0.00019517298981385725)
    } else {
        1. - t * 0.49999999725108224
            + t * t * 0.041666623324344516
            + t * t * t * (-0.001388676379437604 + t * 2.4390450703564542e-05)
    };
    if (quadrant & 2 != 0) ^ (value < 0. && !cosine) {
        -result as f32
    } else {
        result as f32
    }
}
pub fn sinf(x: f32) -> f32 {
    trig(x, false)
}
pub fn cosf(x: f32) -> f32 {
    trig(x, true)
}

// Binary32 power for positive normal inputs. The Linux polynomial and
// rounding order matter even when the height is sampled far downstream.
// Adapted from Arm optimized-routines, math/scalar/ha/powf.c,
// powf_log2_data.c and exp2f_data.c. See THIRD-PARTY.txt.
pub fn powf(x: f32, y: f32) -> f32 {
    if !x.is_normal() || x < 0. || !y.is_finite() {
        return libm::pow(x as f64, y as f64) as f32;
    }
    const LOG: [(f64, f64); 16] = [
        (1.398907162146528, -0.48430022186289673),
        (1.3403141896637998, -0.42257122959194704),
        (1.286432210124115, -0.3633754347673556),
        (1.2367150214269895, -0.30651309567405577),
        (1.1906977166711752, -0.25180720160537634),
        (1.1479821020556429, -0.19910014943794563),
        (1.1082251448272158, -0.14825100623281615),
        (1.0711297413057381, -0.09913323807318392),
        (1.036437278977283, -0.051632812977629436),
        (1.0, 0.0),
        (0.9492859795739057, 0.07508531937943004),
        (0.8951049428609004, 0.15987125980713107),
        (0.8476821620351103, 0.2384046664317681),
        (0.8050314851692001, 0.31288288605863257),
        (0.7664671008843108, 0.38370422656453185),
        (0.731428603316328, 0.451211048935815),
    ];
    const A: [f64; 5] = [
        0.288457581109214,
        -0.36092606229713164,
        0.480898481472577,
        -0.7213474675006291,
        1.4426950408774342,
    ];
    const E: [u64; 32] = [
        0x3ff0000000000000,
        0x3fefd9b0d3158574,
        0x3fefb5586cf9890f,
        0x3fef9301d0125b51,
        0x3fef72b83c7d517b,
        0x3fef54873168b9aa,
        0x3fef387a6e756238,
        0x3fef1e9df51fdee1,
        0x3fef06fe0a31b715,
        0x3feef1a7373aa9cb,
        0x3feedea64c123422,
        0x3feece086061892d,
        0x3feebfdad5362a27,
        0x3feeb42b569d4f82,
        0x3feeab07dd485429,
        0x3feea47eb03a5585,
        0x3feea09e667f3bcd,
        0x3fee9f75e8ec5f74,
        0x3feea11473eb0187,
        0x3feea589994cce13,
        0x3feeace5422aa0db,
        0x3feeb737b0cdc5e5,
        0x3feec49182a3f090,
        0x3feed503b23e255d,
        0x3feee89f995ad3ad,
        0x3feeff76f2fb5e47,
        0x3fef199bdd85529c,
        0x3fef3720dcef9069,
        0x3fef5818dcfba487,
        0x3fef7c97337b9b5f,
        0x3fefa4afa2a490da,
        0x3fefd0765b6e4540,
    ];
    const C: [f64; 3] = [0.05550361559341535, 0.2402284522445722, 0.6931471806916203];
    let bits = x.to_bits();
    let tmp = bits.wrapping_sub(0x3f330000);
    let exponent = tmp & 0xff800000;
    let (inv, base) = LOG[((tmp >> 19) & 15) as usize];
    let z = f32::from_bits(bits.wrapping_sub(exponent)) as f64;
    let r = z * inv - 1.;
    let square = r * r;
    let offset = base + ((exponent as i32) >> 23) as f64;
    let log = ((A[0] * r + A[1]) * (square * square))
        + ((A[2] * r + A[3]) * square + (A[4] * r + offset));
    let power = log * y as f64;
    if !(-150.0..128.0).contains(&power) {
        return libm::pow(x as f64, y as f64) as f32;
    }
    let n = (power * 32.).round_ties_even() as i64;
    let rem = power - (n as f64) / 32.;
    let factor = f64::from_bits(E[(n & 31) as usize].wrapping_add((n as u64) << 47));
    (((C[0] * rem + C[1]) * (rem * rem) + (C[2] * rem + 1.)) * factor) as f32
}
