//! The Start orb above size 1 (2026-12-15): one 8x strip (`seven4/orb`, 480x1080: three 480x360
//! frames, resting, under the pointer, pressed or the menu open), sampled straight to the bar's
//! final height with a limited Lanczos 3 (the delivery's reference sampler, ported as it is: safe
//! Rust, f64). The frame's centre (240, 180) in pixel-edge coordinates goes to the bar's middle
//! row and the orb's centre column; the scale is the bar's height over 320 (the visible bar is
//! rows 20..340 of the frame, the disc 304 of them: 0.95 of the bar).
//!
//! The filter: for each output pixel its edges mapped to the source, the taps at the source
//! pixels' centres weighted `sinc(a d) sinc(a d / 3)` for `|a d| <= 3` (a = the scale, at most 1),
//! each axis normalised (taps outside the frame count as see-through black), both passes in f64;
//! then each channel held between the least and the most of the source pixels under the output
//! pixel's own footprint (the "limiter": no light or dark fringe), rounded once with 1e-9 added (so
//! half-level ties round alike whatever `sin` gives), alpha first, each colour no more than alpha.

/// A frame's size in the strip.
pub const FRAME_W: usize = 480;
pub const FRAME_H: usize = 360;
const FRAME: usize = FRAME_W * FRAME_H * 4;

/// The strip, looked up while the program is built (kept in the art file).
pub const STRIP: crate::art::Pic =crate::art::pic_exactly::<{ 3 * FRAME }>("seven4/orb", crate::art::Look::Win7);

struct Span {
    taps: Vec<(usize, f64)>,
    lo: usize,
    hi: usize,
}

fn sinc(t: f64) -> f64 {
    let a = std::f64::consts::PI * t;
    if t.abs() < 1e-10 { 1.0 } else { a.sin() / a }
}

fn axis(len: usize, count: usize, s: f64, origin: f64) -> Vec<Span> {
    let scale = s.min(1.0);
    let bound = |v: f64| (v as usize).min(len - 1);
    (0..count)
        .map(|i| {
            let left = (i as f64 - origin) / s;
            let right = (i as f64 + 1.0 - origin) / s;
            let mid = (left + right) * 0.5 - 0.5;
            let first = (mid - 3.0 / scale).ceil() as isize;
            let last = (mid + 3.0 / scale).floor() as isize;
            let mut taps = Vec::with_capacity((last - first + 1).max(0) as usize);
            let mut norm = 0.0;
            for j in first..=last {
                let t = (mid - j as f64).abs() * scale;
                let weight = sinc(t) * sinc(t / 3.0);
                // Taps outside the frame count as see-through black.
                norm += weight;
                if (0..len as isize).contains(&j) {
                    taps.push((j as usize, weight));
                }
            }
            for (_, weight) in &mut taps {
                *weight /= norm;
            }
            Span { taps, lo: bound((left + 1e-7).floor()), hi: bound((right - 1e-7).ceil() - 1.0) }
        })
        .collect()
}

/// The orb's state `state` (0 resting, 1 under the pointer, 2 pressed or the menu open) of the strip
/// `strip` (480x1080 premultiplied RGBA8) drawn `w` x `h` (the bar's final height), its centre at
/// column `cx` (not rounded): premultiplied RGBA8 rows, not laid over anything.
pub fn sample(strip: &[u8], state: usize, w: usize, h: usize, cx: f64) -> Vec<u8> {
    assert_eq!(strip.len(), 3 * FRAME, "the orb's strip");
    assert!(state < 3 && w > 0 && h > 0 && cx.is_finite());
    let src = &strip[state * FRAME..(state + 1) * FRAME];
    let s = h as f64 / 320.0;
    sample_frame(src, (FRAME_W, FRAME_H), (w, h), s, (cx - 240.0 * s, h as f64 / 2.0 - 180.0 * s))
}

/// One frame `src` (`fw` x `fh` premultiplied RGBA8) drawn `w` x `h` with the limited Lanczos 3 at
/// scale `s` on both axes, the frame's origin at `origin` (in output pixels): the sampler every orb
/// shares (7's above, centred on the bar; Vista's from its top left, `vista4::bar`).
pub fn sample_frame(src: &[u8], (fw, fh): (usize, usize), (w, h): (usize, usize), s: f64, origin: (f64, f64)) -> Vec<u8> {
    sample_axes(src, (fw, fh), (w, h), (s, s), origin)
}

/// One complete glyph fitted to the pixel edges of its destination. At a
/// fractional size the snapped width and height may differ by one pixel.
pub(crate) fn fitted(src: &[u8], (fw, fh): (i32, i32), (w, h): (i32, i32)) -> super::Pm {
    let factors = (f64::from(w) / f64::from(fw), f64::from(h) / f64::from(fh));
    let rgba = sample_axes(src, (fw as usize, fh as usize), (w as usize, h as usize), factors, (0.0, 0.0));
    packed(&rgba, w, h)
}

fn sample_axes(
    src: &[u8],
    (fw, fh): (usize, usize),
    (w, h): (usize, usize),
    (sx, sy): (f64, f64),
    origin: (f64, f64),
) -> Vec<u8> {
    assert_eq!(src.len(), fw * fh * 4, "one frame");
    let cols = axis(fw, w, sx, origin.0);
    let rows = axis(fh, h, sy, origin.1);
    let mut tmp = vec![[0.0; 4]; fh * w];
    for y in 0..fh {
        for (x, col) in cols.iter().enumerate() {
            let p = &mut tmp[y * w + x];
            for &(j, f) in &col.taps {
                let i = 4 * (y * fw + j);
                for c in 0..4 {
                    p[c] += f64::from(src[i + c]) * f;
                }
            }
        }
    }
    let mut out = Vec::with_capacity(w * h * 4);
    for row in &rows {
        for (x, col) in cols.iter().enumerate() {
            let mut p = [0.0; 4];
            for &(j, f) in &row.taps {
                for c in 0..4 {
                    p[c] += tmp[j * w + x][c] * f;
                }
            }
            // The limiter: only the source pixels under the output pixel.
            let (mut lo, mut hi) = ([255u8; 4], [0u8; 4]);
            for y in row.lo..=row.hi {
                for j in col.lo..=col.hi {
                    let i = 4 * (y * fw + j);
                    for c in 0..4 {
                        lo[c] = lo[c].min(src[i + c]);
                        hi[c] = hi[c].max(src[i + c]);
                    }
                }
            }
            let mut rgba = [255u8; 4];
            for c in (0..4).rev() {
                let v = p[c].clamp(f64::from(lo[c]), f64::from(hi[c]));
                rgba[c] = ((v + 1e-9).round() as u8).min(rgba[3]);
            }
            out.extend_from_slice(&rgba);
        }
    }
    out
}

fn packed(rgba: &[u8], w: i32, h: i32) -> super::Pm {
    let px = rgba.as_chunks::<4>().0.iter().map(|&[r, g, b, a]| u32::from_be_bytes([a, r, g, b])).collect();
    super::Pm { w, h, px }
}

/// The three states drawn `w` x `h` with the centre at `cx`, as framebuffer pictures.
pub fn states(w: i32, h: i32, cx: f64) -> [super::Pm; 3] {
    let strip = STRIP.bytes();
    [0, 1, 2].map(|state| {
        let rgba = sample(strip, state, w.max(1) as usize, h.max(1) as usize, cx);
        packed(&rgba, w.max(1), h.max(1))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SHA-256 (FIPS 180-4), for the delivery's hashes; small and plain, tests only.
    fn sha256(data: &[u8]) -> String {
        const K: [u32; 64] = [
            0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
            0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
            0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
            0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
            0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
            0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
        ];
        let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
        let mut msg = data.to_vec();
        msg.push(0x80);
        while msg.len() % 64 != 56 {
            msg.push(0);
        }
        msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
        for block in msg.chunks(64) {
            let mut w = [0u32; 64];
            for i in 0..16 {
                w[i] = u32::from_be_bytes([block[4 * i], block[4 * i + 1], block[4 * i + 2], block[4 * i + 3]]);
            }
            for i in 16..64 {
                let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
                let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
                w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
            }
            let mut v = h;
            for i in 0..64 {
                let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
                let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
                let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
                let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
                let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
                let t2 = s0.wrapping_add(maj);
                v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
            }
            for i in 0..8 {
                h[i] = h[i].wrapping_add(v[i]);
            }
        }
        h.iter().map(|x| format!("{x:08x}")).collect()
    }

    #[test]
    fn sha256_is_right() {
        assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(sha256(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }

    /// The delivery's `orb/Sizes.csv` (29 sizes, 100% to 800%: width, bar height, centre, and the
    /// SHA-256 of each state's picture), as delivered.
    const SIZES: &str = include_str!("orb_sizes.csv");

    /// Every one of the 87 pictures equal, byte for byte, to the delivery's reference.
    #[test]
    fn the_orb_matches_the_deliverys_hashes() {
        let strip = STRIP.bytes();
        let mut wrong = Vec::new();
        for row in SIZES.lines().skip(1).filter(|l| !l.trim().is_empty()) {
            let f: Vec<&str> = row.trim().split(',').collect();
            let (w, h, cx): (usize, usize, f64) = (f[1].parse().unwrap(), f[2].parse().unwrap(), f[5].parse().unwrap());
            for state in 0..3 {
                let got = sha256(&sample(strip, state, w, h, cx));
                if got != f[8 + state] {
                    wrong.push(format!("{}% state {state}", f[0]));
                }
            }
        }
        assert!(wrong.is_empty(), "differ from the delivery: {wrong:?}");
    }

    /// The reference's own smoke test: FNV-1a over every picture in the list's order.
    #[test]
    fn the_orb_matches_the_references_smoke_test() {
        let strip = STRIP.bytes();
        let mut hash = 0x811c_9dc5u32;
        for row in SIZES.lines().skip(1).filter(|l| !l.trim().is_empty()) {
            let f: Vec<&str> = row.trim().split(',').collect();
            for state in 0..3 {
                for byte in sample(strip, state, f[1].parse().unwrap(), f[2].parse().unwrap(), f[5].parse().unwrap()) {
                    hash = (hash ^ u32::from(byte)).wrapping_mul(16_777_619);
                }
            }
        }
        assert_eq!(hash, 0x1af7_78b1);
    }

    /// At rest the outermost rows are see-through, and the disc is centred where it is asked.
    #[test]
    fn the_orb_is_centred_and_its_outer_rows_clear() {
        for (w, h, cx) in [(70usize, 50usize, 33.75f64), (112, 80, 54.0), (224, 160, 108.0)] {
            let p = sample(STRIP.bytes(), 0, w, h, cx);
            let alpha = |x: usize, y: usize| p[(y * w + x) * 4 + 3];
            assert!((0..w).all(|x| alpha(x, 0) == 0 && alpha(x, h - 1) == 0), "{h}");
            // The disc's widest row: its first and last opaque columns balance about cx.
            let y = h / 2;
            let first = (0..w).find(|&x| alpha(x, y) > 127).unwrap() as f64;
            let last = (0..w).rev().find(|&x| alpha(x, y) > 127).unwrap() as f64 + 1.0;
            assert!(((first + last) / 2.0 - cx).abs() <= 1.0, "{h}: {first}..{last} about {cx}");
            // (0.95 of the bar with its soft rim; the more opaque part a little less)
            let disc = last - first;
            assert!(disc > 0.85 * h as f64 && disc <= 0.96 * h as f64, "{h}: the disc {disc}");
        }
    }
}
