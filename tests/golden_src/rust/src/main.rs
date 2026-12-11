// Generates tests/golden_rust.txt for tigr-random. Run: cargo run --release > ../../golden_rust.txt
// Crates (pinned in Cargo.toml): rand 0.10.5, rand_core 0.10.1, rand_chacha 0.10.0, rand_pcg 0.10.3, rand_xoshiro 0.8.2.
use rand::distr::{Distribution, Uniform};
use rand::rngs::{SmallRng, StdRng};
use rand::seq::SliceRandom;
use rand::{Rng, RngExt, SeedableRng};
use rand_chacha::{ChaCha12Rng, ChaCha20Rng, ChaCha8Rng};
use rand_pcg::{Lcg128CmDxsm64, Lcg128Xsl64, Lcg64Xsh32, Mcg128Xsl64};
use rand_xoshiro::{SplitMix64, Xoshiro128PlusPlus, Xoshiro256PlusPlus, Xoshiro256StarStar};

fn line<T: std::fmt::Display>(name: &str, v: &[T]) {
    let mut s = String::from(name);
    for x in v {
        s.push(' ');
        s.push_str(&x.to_string());
    }
    println!("{}", s);
}

fn words<R: Rng>(name: &str, mut r: R) {
    let a: Vec<u32> = (0..24).map(|_| r.next_u32()).collect();
    line(&format!("{}.u32", name), &a);
}
fn words64<R: Rng>(name: &str, mut r: R) {
    let a: Vec<u64> = (0..24).map(|_| r.next_u64()).collect();
    line(&format!("{}.u64", name), &a);
}
fn mixed<R: Rng>(name: &str, mut r: R) {
    // interleaved u32 / u64 / u32 / u64 calls: checks how buffered generators combine words
    let mut a: Vec<u64> = Vec::new();
    for i in 0..30 {
        if i % 3 == 1 {
            a.push(r.next_u64());
        } else {
            a.push(r.next_u32() as u64);
        }
    }
    line(&format!("{}.mixed", name), &a);
}
fn bytes<R: Rng>(name: &str, mut r: R) {
    for n in [1usize, 7, 8, 13, 64, 67] {
        let mut b = vec![0u8; n];
        r.fill_bytes(&mut b);
        line(&format!("{}.bytes{}", name, n), &b);
    }
}
fn all<R: Rng, F: Fn() -> R>(name: &str, f: F) {
    words(name, f());
    words64(name, f());
    mixed(name, f());
    bytes(name, f());
}

fn derived<R: Rng>(name: &str, mut r: R) {
    let f: Vec<f64> = (0..8).map(|_| r.random::<f64>()).collect();
    line(&format!("{}.f64", name), &f.iter().map(|x| x.to_bits()).collect::<Vec<u64>>());
    let f: Vec<f32> = (0..8).map(|_| r.random::<f32>()).collect();
    line(&format!("{}.f32", name), &f.iter().map(|x| x.to_bits()).collect::<Vec<u32>>());
    let a: Vec<u8> = (0..12).map(|_| r.random::<u8>()).collect();
    line(&format!("{}.u8", name), &a);
    let a: Vec<u16> = (0..12).map(|_| r.random::<u16>()).collect();
    line(&format!("{}.u16", name), &a);
    let a: Vec<i32> = (0..12).map(|_| r.random::<i32>()).collect();
    line(&format!("{}.i32", name), &a);
    let a: Vec<i64> = (0..12).map(|_| r.random::<i64>()).collect();
    line(&format!("{}.i64", name), &a);
    let a: Vec<bool> = (0..40).map(|_| r.random::<bool>()).collect();
    line(&format!("{}.bool", name), &a.iter().map(|b| *b as u8).collect::<Vec<u8>>());

    // random_range (single-sample path, Canon's method) over 32-bit types
    for n in [1u32, 2, 3, 6, 7, 10, 100, 1000, 65537, 1 << 31, 3_000_000_000, 4_000_000_000, u32::MAX] {
        let a: Vec<u32> = (0..16).map(|_| r.random_range(0..n)).collect();
        line(&format!("{}.range_u32.{}", name, n), &a);
    }
    let a: Vec<u32> = (0..16).map(|_| r.random_range(0..=u32::MAX)).collect();
    line(&format!("{}.range_u32.incl_max", name), &a);
    for (lo, hi) in [(-5i32, 5i32), (-1000, 7), (i32::MIN, i32::MAX), (i32::MIN, 0), (-3, -2)] {
        let a: Vec<i32> = (0..16).map(|_| r.random_range(lo..hi)).collect();
        line(&format!("{}.range_i32.{}.{}", name, lo, hi), &a);
    }
    let a: Vec<i32> = (0..16).map(|_| r.random_range(i32::MIN..=i32::MAX)).collect();
    line(&format!("{}.range_i32.incl_full", name), &a);
    for (lo, hi) in [(0u8, 255u8), (10, 20), (0, 3)] {
        let a: Vec<u8> = (0..16).map(|_| r.random_range(lo..=hi)).collect();
        line(&format!("{}.range_u8.{}.{}", name, lo, hi), &a);
    }
    for (lo, hi) in [(0u16, 1000u16), (100, 65535)] {
        let a: Vec<u16> = (0..16).map(|_| r.random_range(lo..=hi)).collect();
        line(&format!("{}.range_u16.{}.{}", name, lo, hi), &a);
    }
    // 64-bit
    for n in [1u64, 2, 3, 10, 1000, 1 << 32, (1 << 32) + 1, 1 << 40, 1_000_000_007_000_000, 1 << 62, (1 << 63) + 5, u64::MAX] {
        let a: Vec<u64> = (0..16).map(|_| r.random_range(0..n)).collect();
        line(&format!("{}.range_u64.{}", name, n), &a);
    }
    let a: Vec<u64> = (0..16).map(|_| r.random_range(0..=u64::MAX)).collect();
    line(&format!("{}.range_u64.incl_max", name), &a);
    for (lo, hi) in [(-5i64, 5i64), (i64::MIN, i64::MAX), (-(1i64 << 40), 1 << 41), (i64::MIN, 0), (0, i64::MAX)] {
        let a: Vec<i64> = (0..16).map(|_| r.random_range(lo..hi)).collect();
        line(&format!("{}.range_i64.{}.{}", name, lo, hi), &a);
    }
    // usize: 32-bit mode below 2^32, 64-bit mode above
    for n in [1usize, 5, 1000, 1 << 32, (1 << 32) + 7, 1 << 50] {
        let a: Vec<usize> = (0..16).map(|_| r.random_range(0..n)).collect();
        line(&format!("{}.range_usize.{}", name, n), &a);
    }

    // Uniform (Lemire widening multiply with rejection, exact) over the same kinds
    for n in [1u32, 3, 6, 10, 1000, 3_000_000_000, 4_000_000_000] {
        let d = Uniform::new(0u32, n).unwrap();
        let a: Vec<u32> = (0..16).map(|_| d.sample(&mut r)).collect();
        line(&format!("{}.uni_u32.{}", name, n), &a);
    }
    let d = Uniform::new_inclusive(0u32, u32::MAX).unwrap();
    let a: Vec<u32> = (0..8).map(|_| d.sample(&mut r)).collect();
    line(&format!("{}.uni_u32.incl_max", name), &a);
    for (lo, hi) in [(-5i32, 5i32), (-1000, 7), (i32::MIN, i32::MAX)] {
        let d = Uniform::new(lo, hi).unwrap();
        let a: Vec<i32> = (0..16).map(|_| d.sample(&mut r)).collect();
        line(&format!("{}.uni_i32.{}.{}", name, lo, hi), &a);
    }
    for n in [3u64, 10, 1000, 1 << 32, (1 << 32) + 1, 1_000_000_007_000_000, (1 << 63) + 5] {
        let d = Uniform::new(0u64, n).unwrap();
        let a: Vec<u64> = (0..16).map(|_| d.sample(&mut r)).collect();
        line(&format!("{}.uni_u64.{}", name, n), &a);
    }
    for (lo, hi) in [(-5i64, 5i64), (i64::MIN, i64::MAX), (-(1i64 << 40), 1 << 41)] {
        let d = Uniform::new(lo, hi).unwrap();
        let a: Vec<i64> = (0..16).map(|_| d.sample(&mut r)).collect();
        line(&format!("{}.uni_i64.{}.{}", name, lo, hi), &a);
    }

    // shuffle, partial_shuffle, choose
    for n in [0usize, 1, 2, 3, 5, 10, 33, 100, 1000] {
        let mut v: Vec<u32> = (0..n as u32).collect();
        v.shuffle(&mut r);
        line(&format!("{}.shuffle.{}", name, n), &v);
    }
    for (n, amount) in [(10usize, 3usize), (10, 10), (10, 0), (100, 5), (7, 20)] {
        let mut v: Vec<u32> = (0..n as u32).collect();
        let _ = v.partial_shuffle(&mut r, amount);
        line(&format!("{}.partial.{}.{}", name, n, amount), &v);
    }
    let v: Vec<u32> = (100..110).collect();
    let a: Vec<u32> = (0..12).map(|_| *v.choose(&mut r).unwrap()).collect();
    line(&format!("{}.choose", name), &a);
    use rand::seq::IndexedRandom;
    let a: Vec<bool> = (0..40).map(|_| r.random_bool(0.3)).collect();
    line(&format!("{}.bool03", name), &a.iter().map(|b| *b as u8).collect::<Vec<u8>>());
    let a: Vec<bool> = (0..40).map(|_| r.random_ratio(2, 3)).collect();
    line(&format!("{}.ratio23", name), &a.iter().map(|b| *b as u8).collect::<Vec<u8>>());
    let a: Vec<bool> = (0..8).map(|_| r.random_bool(1.0)).collect();
    line(&format!("{}.bool10", name), &a.iter().map(|b| *b as u8).collect::<Vec<u8>>());
}

fn main() {
    let seed32: [u8; 32] = core::array::from_fn(|i| i as u8);
    let seed16: [u8; 16] = core::array::from_fn(|i| (i * 3 + 1) as u8);

    for s in [0u64, 1, 42, 0xdead_beef_cafe_f00d, u64::MAX] {
        all(&format!("splitmix64.seed{}", s), || SplitMix64::seed_from_u64(s));
    }
    // SeedableRng::seed_from_u64 via rand_core's pcg32 expander, for every type
    for s in [0u64, 1, 42, 0xdead_beef_cafe_f00d, u64::MAX] {
        all(&format!("pcg32.seed{}", s), || Lcg64Xsh32::seed_from_u64(s));
        all(&format!("pcg64.seed{}", s), || Lcg128Xsl64::seed_from_u64(s));
        all(&format!("pcg64mcg.seed{}", s), || Mcg128Xsl64::seed_from_u64(s));
        all(&format!("pcg64cm.seed{}", s), || Lcg128CmDxsm64::seed_from_u64(s));
        all(&format!("xoshiro256pp.seed{}", s), || Xoshiro256PlusPlus::seed_from_u64(s));
        all(&format!("xoshiro256ss.seed{}", s), || Xoshiro256StarStar::seed_from_u64(s));
        all(&format!("xoshiro128pp.seed{}", s), || Xoshiro128PlusPlus::seed_from_u64(s));
        all(&format!("small.seed{}", s), || SmallRng::seed_from_u64(s));
        all(&format!("chacha8.seed{}", s), || ChaCha8Rng::seed_from_u64(s));
        all(&format!("chacha12.seed{}", s), || ChaCha12Rng::seed_from_u64(s));
        all(&format!("chacha20.seed{}", s), || ChaCha20Rng::seed_from_u64(s));
        all(&format!("std.seed{}", s), || StdRng::seed_from_u64(s));
    }
    // explicit constructors
    all("pcg32.new42_54", || Lcg64Xsh32::new(42, 54));
    all("pcg64.new42_54", || Lcg128Xsl64::new(42, 54));
    all("pcg64mcg.new42", || Mcg128Xsl64::new(42));
    all("pcg64cm.new42_54", || Lcg128CmDxsm64::new(42, 54));
    all("pcg32.fromseed", || Lcg64Xsh32::from_seed(seed16));
    all("pcg64.fromseed", || Lcg128Xsl64::from_seed(seed32));
    all("pcg64mcg.fromseed", || Mcg128Xsl64::from_seed(seed16));
    all("pcg64cm.fromseed", || Lcg128CmDxsm64::from_seed(seed32));
    all("xoshiro256pp.fromseed", || Xoshiro256PlusPlus::from_seed(seed32));
    all("xoshiro256ss.fromseed", || Xoshiro256StarStar::from_seed(seed32));
    all("xoshiro128pp.fromseed", || Xoshiro128PlusPlus::from_seed(seed16));
    all("small.smallzero", || SmallRng::from_seed([0u8; 32]));
    all("xoshiro256pp.zero", || Xoshiro256PlusPlus::from_seed([0u8; 32]));
    all("chacha8.fromseed", || ChaCha8Rng::from_seed(seed32));
    all("chacha12.fromseed", || ChaCha12Rng::from_seed(seed32));
    all("chacha20.fromseed", || ChaCha20Rng::from_seed(seed32));
    all("chacha20.zeroseed", || ChaCha20Rng::from_seed([0u8; 32]));
    all("std.fromseed", || StdRng::from_seed(seed32));

    // pcg advance, chacha stream / word position
    {
        let mut a = Lcg64Xsh32::new(42, 54);
        a.advance(1000);
        words("pcg32.adv1000", a);
        let mut b = Lcg128Xsl64::new(42, 54);
        b.advance(123456789);
        words64("pcg64.adv123456789", b);
        let mut c = Lcg128CmDxsm64::new(42, 54);
        c.advance(77);
        words64("pcg64cm.adv77", c);
        let mut d = Mcg128Xsl64::new(42);
        d.advance(99);
        words64("pcg64mcg.adv99", d);
        let mut x = Xoshiro256PlusPlus::seed_from_u64(5);
        x.jump();
        words64("xoshiro256pp.jump", x);
        let mut x = Xoshiro256PlusPlus::seed_from_u64(5);
        x.long_jump();
        words64("xoshiro256pp.longjump", x);
        let mut x = Xoshiro256StarStar::seed_from_u64(5);
        x.jump();
        words64("xoshiro256ss.jump", x);
    }
    for (n, f) in [(8, 0), (12, 1), (20, 2)] {
        macro_rules! go {
            ($t:ty) => {{
                let mut r = <$t>::from_seed(seed32);
                r.set_stream(0x0123_4567_89ab_cdef);
                words(&format!("chacha{}.stream", n), r.clone());
                let mut r2 = <$t>::from_seed(seed32);
                r2.set_word_pos(1000);
                words(&format!("chacha{}.wordpos1000", n), r2);
                let mut r3 = <$t>::from_seed(seed32);
                r3.set_word_pos((1u128 << 40) + 3);
                words(&format!("chacha{}.wordpos2e40", n), r3.clone());
                let mut r4 = <$t>::from_seed(seed32);
                for _ in 0..37 { r4.next_u32(); }
                line(&format!("chacha{}.getwordpos37", n), &[r4.get_word_pos() as u64]);
                let _ = &mut r;
            }};
        }
        match f {
            0 => go!(ChaCha8Rng),
            1 => go!(ChaCha12Rng),
            _ => go!(ChaCha20Rng),
        }
    }

    // derived algorithms on four different generators
    derived("d.pcg64", Lcg128Xsl64::seed_from_u64(9));
    derived("d.pcg32", Lcg64Xsh32::seed_from_u64(9));
    derived("d.chacha8", ChaCha8Rng::seed_from_u64(9));
    derived("d.xoshiro256pp", Xoshiro256PlusPlus::seed_from_u64(9));
    derived("d.std", StdRng::seed_from_u64(9));
}
