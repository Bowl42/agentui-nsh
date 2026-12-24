//! The QR encoder agentui's QrCode uses (uqr 0.1.3's `encode`, itself
//! Project Nayuki's QR Code generator), ported to Rust: the same segment
//! choice, versions, error correction, masks and penalty rules, so a text
//! gives the same matrix as agentui's.
//!
//! MIT License. Copyright (c) Project Nayuki.
//! Copyright (c) 2023 Anthony Fu <https://github.com/antfu>.
//! See `THIRD_PARTY_NOTICES.md`.
//!
//! Permission is hereby granted, free of charge, to any person obtaining a
//! copy of this software and associated documentation files (the
//! "Software"), to deal in the Software without restriction, including
//! without limitation the rights to use, copy, modify, merge, publish,
//! distribute, sublicense, and/or sell copies of the Software, and to permit
//! persons to whom the Software is furnished to do so, subject to the
//! following conditions:
//!
//! The above copyright notice and this permission notice shall be included in
//! all copies or substantial portions of the Software.
//!
//! THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
//! IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
//! FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
//! AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
//! LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
//! FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
//! DEALINGS IN THE SOFTWARE.

/// Error correction: more of it, a denser code (uqr's `ecc`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ecc {
    /// About 7% of the code can be lost.
    Low,
    /// About 15%.
    Medium,
    /// About 25%.
    Quartile,
    /// About 30%.
    High,
}

impl Ecc {
    /// uqr's letter (`"L"`, `"M"`, `"Q"`, `"H"`); anything else is `L`, uqr's default.
    pub fn from_letter(letter: &str) -> Self {
        match letter {
            "M" => Ecc::Medium,
            "Q" => Ecc::Quartile,
            "H" => Ecc::High,
            _ => Ecc::Low,
        }
    }

    /// Its row in the tables, and its two format bits.
    fn ordinal(self) -> usize {
        match self {
            Ecc::Low => 0,
            Ecc::Medium => 1,
            Ecc::Quartile => 2,
            Ecc::High => 3,
        }
    }

    fn format_bits(self) -> u32 {
        match self {
            Ecc::Low => 1,
            Ecc::Medium => 0,
            Ecc::Quartile => 3,
            Ecc::High => 2,
        }
    }
}

/// What `encode` gives: the code's version, mask and dark modules by row.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QrEncoded {
    /// 1 to 40.
    pub version: u8,
    /// The mask chosen (0 to 7).
    pub mask: u8,
    /// Its side, in modules (no border).
    pub size: usize,
    /// Dark modules, `data[y][x]`.
    pub data: Vec<Vec<bool>>,
}

/// `encode(text, { ecc, border: 0, boostEcc: false })`: the smallest version
/// that holds `text` at `ecc`, the mask with the lowest penalty. A text too
/// long for version 40 gives an empty matrix.
pub fn encode(text: &str, ecc: Ecc) -> QrEncoded {
    let segs = make_segments(text);
    match encode_segments(&segs, ecc) {
        Some(qr) => QrEncoded {
            version: qr.version,
            mask: qr.mask,
            size: qr.size,
            data: qr.modules,
        },
        None => QrEncoded::default(),
    }
}

const PENALTY_N1: i32 = 3;
const PENALTY_N2: i32 = 3;
const PENALTY_N3: i32 = 40;
const PENALTY_N4: i32 = 10;

#[rustfmt::skip]
const ECC_CODEWORDS_PER_BLOCK: [[i16; 41]; 4] = [
    [-1, 7, 10, 15, 20, 26, 18, 20, 24, 30, 18, 20, 24, 26, 30, 22, 24, 28, 30, 28, 28, 28, 28, 30, 30, 26, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30],
    [-1, 10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26, 26, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28],
    [-1, 13, 22, 18, 26, 18, 24, 18, 22, 20, 24, 28, 26, 24, 20, 30, 24, 28, 28, 26, 30, 28, 30, 30, 30, 30, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30],
    [-1, 17, 28, 22, 16, 22, 28, 26, 26, 24, 28, 24, 28, 22, 24, 24, 30, 28, 28, 26, 28, 30, 24, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30],
];

#[rustfmt::skip]
const NUM_ERROR_CORRECTION_BLOCKS: [[i16; 41]; 4] = [
    [-1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 4, 4, 4, 4, 4, 6, 6, 6, 6, 7, 8, 8, 9, 9, 10, 12, 12, 12, 13, 14, 15, 16, 17, 18, 19, 19, 20, 21, 22, 24, 25],
    [-1, 1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16, 17, 17, 18, 20, 21, 23, 25, 26, 28, 29, 31, 33, 35, 37, 38, 40, 43, 45, 47, 49],
    [-1, 1, 1, 2, 2, 4, 4, 6, 6, 8, 8, 8, 10, 12, 16, 12, 17, 16, 18, 21, 20, 23, 23, 25, 27, 29, 34, 34, 35, 38, 40, 43, 45, 48, 51, 53, 56, 59, 62, 65, 68],
    [-1, 1, 1, 2, 4, 4, 4, 5, 6, 8, 8, 11, 11, 16, 16, 18, 16, 19, 21, 25, 25, 25, 34, 30, 32, 35, 37, 40, 42, 45, 48, 51, 54, 57, 60, 63, 66, 70, 74, 77, 81],
];

const ALPHANUMERIC_CHARSET: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";

/// A segment's mode: its indicator and its count bits per version range.
#[derive(Clone, Copy)]
struct Mode([u32; 4]);

const MODE_NUMERIC: Mode = Mode([1, 10, 12, 14]);
const MODE_ALPHANUMERIC: Mode = Mode([2, 9, 11, 13]);
const MODE_BYTE: Mode = Mode([4, 8, 16, 16]);

impl Mode {
    fn count_bits(self, ver: u8) -> u32 {
        self.0[(ver as usize + 7) / 17 + 1]
    }
}

struct Segment {
    mode: Mode,
    chars: usize,
    bits: Vec<bool>,
}

fn append_bits(val: u32, len: u32, bb: &mut Vec<bool>) {
    for i in (0..len).rev() {
        bb.push((val >> i) & 1 != 0);
    }
}

fn get_bit(x: u32, i: u32) -> bool {
    (x >> i) & 1 != 0
}

fn make_segments(text: &str) -> Vec<Segment> {
    if text.is_empty() {
        return Vec::new();
    }
    if text.bytes().all(|b| b.is_ascii_digit()) {
        let mut bb = Vec::new();
        let digits = text.as_bytes();
        let mut i = 0;
        while i < digits.len() {
            let n = (digits.len() - i).min(3);
            let v = text[i..i + n].parse::<u32>().unwrap_or(0);
            append_bits(v, n as u32 * 3 + 1, &mut bb);
            i += n;
        }
        return vec![Segment {
            mode: MODE_NUMERIC,
            chars: digits.len(),
            bits: bb,
        }];
    }
    if text.chars().all(|c| ALPHANUMERIC_CHARSET.contains(c)) {
        let at = |c: u8| {
            ALPHANUMERIC_CHARSET
                .bytes()
                .position(|x| x == c)
                .unwrap_or(0) as u32
        };
        let t = text.as_bytes();
        let mut bb = Vec::new();
        let mut i = 0;
        while i + 2 <= t.len() {
            append_bits(at(t[i]) * 45 + at(t[i + 1]), 11, &mut bb);
            i += 2;
        }
        if i < t.len() {
            append_bits(at(t[i]), 6, &mut bb);
        }
        return vec![Segment {
            mode: MODE_ALPHANUMERIC,
            chars: t.len(),
            bits: bb,
        }];
    }
    // encodeURI's bytes are the text's UTF-8.
    let bytes = text.as_bytes();
    let mut bb = Vec::with_capacity(bytes.len() * 8);
    for &b in bytes {
        append_bits(b as u32, 8, &mut bb);
    }
    vec![Segment {
        mode: MODE_BYTE,
        chars: bytes.len(),
        bits: bb,
    }]
}

fn total_bits(segs: &[Segment], ver: u8) -> Option<usize> {
    let mut result = 0;
    for s in segs {
        let cc = s.mode.count_bits(ver);
        if s.chars >= 1 << cc {
            return None;
        }
        result += 4 + cc as usize + s.bits.len();
    }
    Some(result)
}

fn num_raw_data_modules(ver: u8) -> usize {
    let v = ver as usize;
    let mut result = (16 * v + 128) * v + 64;
    if v >= 2 {
        let num_align = v / 7 + 2;
        result -= (25 * num_align - 10) * num_align - 55;
        if v >= 7 {
            result -= 36;
        }
    }
    result
}

fn num_data_codewords(ver: u8, ecc: Ecc) -> usize {
    let e = ecc.ordinal();
    num_raw_data_modules(ver) / 8
        - ECC_CODEWORDS_PER_BLOCK[e][ver as usize] as usize
            * NUM_ERROR_CORRECTION_BLOCKS[e][ver as usize] as usize
}

fn rs_multiply(x: u8, y: u8) -> u8 {
    let mut z: u32 = 0;
    for i in (0..8).rev() {
        z = (z << 1) ^ ((z >> 7) * 0x11d);
        z ^= ((y as u32 >> i) & 1) * x as u32;
    }
    z as u8
}

fn rs_divisor(degree: usize) -> Vec<u8> {
    let mut result = vec![0u8; degree - 1];
    result.push(1);
    let mut root: u8 = 1;
    for _ in 0..degree {
        for j in 0..result.len() {
            result[j] = rs_multiply(result[j], root);
            if j + 1 < result.len() {
                result[j] ^= result[j + 1];
            }
        }
        root = rs_multiply(root, 2);
    }
    result
}

fn rs_remainder(data: &[u8], divisor: &[u8]) -> Vec<u8> {
    let mut result = vec![0u8; divisor.len()];
    for &b in data {
        let factor = b ^ result.remove(0);
        result.push(0);
        for (i, &coef) in divisor.iter().enumerate() {
            result[i] ^= rs_multiply(coef, factor);
        }
    }
    result
}

struct Qr {
    version: u8,
    ecc: Ecc,
    size: usize,
    mask: u8,
    modules: Vec<Vec<bool>>,
    /// A function module (finder, timing, alignment, format, version): masks skip it.
    function: Vec<Vec<bool>>,
}

fn encode_segments(segs: &[Segment], ecc: Ecc) -> Option<Qr> {
    let mut version = 1u8;
    let used = loop {
        let capacity = num_data_codewords(version, ecc) * 8;
        if let Some(used) = total_bits(segs, version)
            && used <= capacity
        {
            break used;
        }
        if version >= 40 {
            return None;
        }
        version += 1;
    };
    let mut bb = Vec::with_capacity(used + 16);
    for s in segs {
        append_bits(s.mode.0[0], 4, &mut bb);
        append_bits(s.chars as u32, s.mode.count_bits(version), &mut bb);
        bb.extend_from_slice(&s.bits);
    }
    let capacity = num_data_codewords(version, ecc) * 8;
    append_bits(0, 4.min(capacity - bb.len()) as u32, &mut bb);
    append_bits(0, ((8 - bb.len() % 8) % 8) as u32, &mut bb);
    let mut pad = 0xec;
    while bb.len() < capacity {
        append_bits(pad, 8, &mut bb);
        pad ^= 0xec ^ 0x11;
    }
    let mut codewords = vec![0u8; bb.len().div_ceil(8)];
    for (i, &b) in bb.iter().enumerate() {
        codewords[i >> 3] |= (b as u8) << (7 - (i & 7));
    }
    Some(Qr::new(version, ecc, &codewords))
}

impl Qr {
    fn new(version: u8, ecc: Ecc, data: &[u8]) -> Self {
        let size = version as usize * 4 + 17;
        let mut qr = Qr {
            version,
            ecc,
            size,
            mask: 0,
            modules: vec![vec![false; size]; size],
            function: vec![vec![false; size]; size],
        };
        qr.draw_function_patterns();
        let all = qr.add_ecc_and_interleave(data);
        qr.draw_codewords(&all);
        let mut best = 0u8;
        let mut min_penalty = i32::MAX;
        for i in 0..8u8 {
            qr.apply_mask(i);
            qr.draw_format_bits(i);
            let p = qr.penalty_score();
            if p < min_penalty {
                best = i;
                min_penalty = p;
            }
            qr.apply_mask(i);
        }
        qr.mask = best;
        qr.apply_mask(best);
        qr.draw_format_bits(best);
        qr
    }

    fn set_function(&mut self, x: usize, y: usize, dark: bool) {
        self.modules[y][x] = dark;
        self.function[y][x] = true;
    }

    fn draw_function_patterns(&mut self) {
        for i in 0..self.size {
            self.set_function(6, i, i % 2 == 0);
            self.set_function(i, 6, i % 2 == 0);
        }
        let s = self.size as i32;
        self.draw_finder(3, 3);
        self.draw_finder(s - 4, 3);
        self.draw_finder(3, s - 4);
        let pos = self.alignment_positions();
        let n = pos.len();
        for i in 0..n {
            for j in 0..n {
                if !((i == 0 && j == 0) || (i == 0 && j == n - 1) || (i == n - 1 && j == 0)) {
                    self.draw_alignment(pos[i], pos[j]);
                }
            }
        }
        self.draw_format_bits(0);
        self.draw_version();
    }

    fn draw_format_bits(&mut self, mask: u8) {
        let data = (self.ecc.format_bits() << 3) | mask as u32;
        let mut rem = data;
        for _ in 0..10 {
            rem = (rem << 1) ^ ((rem >> 9) * 0x537);
        }
        let bits = ((data << 10) | rem) ^ 0x5412;
        for i in 0..=5 {
            self.set_function(8, i, get_bit(bits, i as u32));
        }
        self.set_function(8, 7, get_bit(bits, 6));
        self.set_function(8, 8, get_bit(bits, 7));
        self.set_function(7, 8, get_bit(bits, 8));
        for i in 9..15 {
            self.set_function(14 - i, 8, get_bit(bits, i as u32));
        }
        let s = self.size;
        for i in 0..8 {
            self.set_function(s - 1 - i, 8, get_bit(bits, i as u32));
        }
        for i in 8..15 {
            self.set_function(8, s - 15 + i, get_bit(bits, i as u32));
        }
        self.set_function(8, s - 8, true);
    }

    fn draw_version(&mut self) {
        if self.version < 7 {
            return;
        }
        let mut rem = self.version as u32;
        for _ in 0..12 {
            rem = (rem << 1) ^ ((rem >> 11) * 0x1f25);
        }
        let bits = ((self.version as u32) << 12) | rem;
        for i in 0..18 {
            let dark = get_bit(bits, i);
            let a = self.size - 11 + (i as usize % 3);
            let b = i as usize / 3;
            self.set_function(a, b, dark);
            self.set_function(b, a, dark);
        }
    }

    fn draw_finder(&mut self, x: i32, y: i32) {
        for dy in -4..=4i32 {
            for dx in -4..=4i32 {
                let dist = dx.abs().max(dy.abs());
                let (xx, yy) = (x + dx, y + dy);
                if xx >= 0 && xx < self.size as i32 && yy >= 0 && yy < self.size as i32 {
                    self.set_function(xx as usize, yy as usize, dist != 2 && dist != 4);
                }
            }
        }
    }

    fn draw_alignment(&mut self, x: usize, y: usize) {
        for dy in -2..=2i32 {
            for dx in -2..=2i32 {
                let xx = (x as i32 + dx) as usize;
                let yy = (y as i32 + dy) as usize;
                self.set_function(xx, yy, dx.abs().max(dy.abs()) != 1);
            }
        }
    }

    fn alignment_positions(&self) -> Vec<usize> {
        if self.version == 1 {
            return Vec::new();
        }
        let v = self.version as usize;
        let num = v / 7 + 2;
        let step = if v == 32 {
            26
        } else {
            (v * 4 + 4).div_ceil(num * 2 - 2) * 2
        };
        let mut result = vec![6];
        let mut pos = self.size - 7;
        while result.len() < num {
            result.insert(1, pos);
            pos -= step;
        }
        result
    }

    fn add_ecc_and_interleave(&self, data: &[u8]) -> Vec<u8> {
        let (e, v) = (self.ecc.ordinal(), self.version as usize);
        let num_blocks = NUM_ERROR_CORRECTION_BLOCKS[e][v] as usize;
        let block_ecc_len = ECC_CODEWORDS_PER_BLOCK[e][v] as usize;
        let raw = num_raw_data_modules(self.version) / 8;
        let num_short = num_blocks - raw % num_blocks;
        let short_len = raw / num_blocks;
        let div = rs_divisor(block_ecc_len);
        let mut blocks: Vec<Vec<u8>> = Vec::with_capacity(num_blocks);
        let mut k = 0;
        for i in 0..num_blocks {
            let len = short_len - block_ecc_len + usize::from(i >= num_short);
            let mut dat = data[k..k + len].to_vec();
            k += len;
            let ecc = rs_remainder(&dat, &div);
            if i < num_short {
                dat.push(0);
            }
            dat.extend(ecc);
            blocks.push(dat);
        }
        let mut result = Vec::with_capacity(raw);
        for i in 0..blocks[0].len() {
            for (j, block) in blocks.iter().enumerate() {
                if i != short_len - block_ecc_len || j >= num_short {
                    result.push(block[i]);
                }
            }
        }
        result
    }

    fn draw_codewords(&mut self, data: &[u8]) {
        let mut i = 0usize;
        let mut right = self.size as i32 - 1;
        while right >= 1 {
            if right == 6 {
                right = 5;
            }
            for vert in 0..self.size {
                for j in 0..2 {
                    let x = (right - j) as usize;
                    let upward = ((right + 1) & 2) == 0;
                    let y = if upward { self.size - 1 - vert } else { vert };
                    if !self.function[y][x] && i < data.len() * 8 {
                        self.modules[y][x] = get_bit(data[i >> 3] as u32, 7 - (i as u32 & 7));
                        i += 1;
                    }
                }
            }
            right -= 2;
        }
    }

    fn apply_mask(&mut self, mask: u8) {
        for y in 0..self.size {
            for x in 0..self.size {
                let invert = match mask {
                    0 => (x + y) % 2 == 0,
                    1 => y % 2 == 0,
                    2 => x % 3 == 0,
                    3 => (x + y) % 3 == 0,
                    4 => (x / 3 + y / 2) % 2 == 0,
                    5 => (x * y) % 2 + (x * y) % 3 == 0,
                    6 => ((x * y) % 2 + (x * y) % 3) % 2 == 0,
                    _ => ((x + y) % 2 + (x * y) % 3) % 2 == 0,
                };
                if !self.function[y][x] && invert {
                    self.modules[y][x] = !self.modules[y][x];
                }
            }
        }
    }

    fn penalty_score(&self) -> i32 {
        let s = self.size;
        let mut result = 0;
        for horizontal in [true, false] {
            for a in 0..s {
                let mut run_color = false;
                let mut run = 0i32;
                let mut history = [0i32; 7];
                for b in 0..s {
                    let m = if horizontal {
                        self.modules[a][b]
                    } else {
                        self.modules[b][a]
                    };
                    if m == run_color {
                        run += 1;
                        if run == 5 {
                            result += PENALTY_N1;
                        } else if run > 5 {
                            result += 1;
                        }
                    } else {
                        self.add_history(run, &mut history);
                        if !run_color {
                            result += self.count_patterns(&history) * PENALTY_N3;
                        }
                        run_color = m;
                        run = 1;
                    }
                }
                result += self.terminate_and_count(run_color, run, &mut history) * PENALTY_N3;
            }
        }
        for y in 0..s - 1 {
            for x in 0..s - 1 {
                let c = self.modules[y][x];
                if c == self.modules[y][x + 1]
                    && c == self.modules[y + 1][x]
                    && c == self.modules[y + 1][x + 1]
                {
                    result += PENALTY_N2;
                }
            }
        }
        let dark = self.modules.iter().flatten().filter(|&&m| m).count() as i32;
        let total = (s * s) as i32;
        // JS's Math.ceil(|dark·20 − total·10| / total) − 1.
        let k = ((dark * 20 - total * 10).abs() + total - 1) / total - 1;
        result + k * PENALTY_N4
    }

    fn count_patterns(&self, h: &[i32; 7]) -> i32 {
        let n = h[1];
        let core = n > 0 && h[2] == n && h[3] == n * 3 && h[4] == n && h[5] == n;
        i32::from(core && h[0] >= n * 4 && h[6] >= n)
            + i32::from(core && h[6] >= n * 4 && h[0] >= n)
    }

    fn terminate_and_count(&self, color: bool, mut run: i32, h: &mut [i32; 7]) -> i32 {
        if color {
            self.add_history(run, h);
            run = 0;
        }
        run += self.size as i32;
        self.add_history(run, h);
        self.count_patterns(h)
    }

    fn add_history(&self, mut run: i32, h: &mut [i32; 7]) {
        if h[0] == 0 {
            run += self.size as i32;
        }
        h.copy_within(0..6, 1);
        h[0] = run;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_and_sizes_follow_the_text_and_the_correction() {
        // "https://example.com": 19 bytes; version 2 at L and M, 3 at Q and H.
        let l = encode("https://example.com", Ecc::Low);
        let h = encode("https://example.com", Ecc::High);
        assert_eq!((l.version, l.size), (2, 25));
        assert_eq!((h.version, h.size), (3, 29));
        assert_eq!(l.data.len(), 25);
        assert!(l.data.iter().all(|r| r.len() == 25));
        // Finder patterns' corners are dark, their separators light.
        for (x, y) in [(0, 0), (24, 0), (0, 24)] {
            assert!(l.data[y][x]);
        }
        assert!(!l.data[7][7]);
        // A number is a numeric segment: version 1 holds 41 digits at L.
        assert_eq!(encode(&"7".repeat(41), Ecc::Low).version, 1);
        assert_eq!(encode("", Ecc::Medium).version, 1);
    }

    /// Matrices uqr's encoder gives (the TSX library's vendored copy), module for module.
    #[test]
    #[rustfmt::skip]
    fn the_matrices_are_uqrs() {
        let cases: [(&str, Ecc, u8, u8, &[&str]); 4] = [
        ("https://example.com", Ecc::Low, 2, 5, &["1111111000011010001111111", "1000001001100110101000001", "1011101000001010001011101", "1011101010001100101011101", "1011101011000100101011101", "1000001000011010001000001", "1111111010101010101111111", "0000000000110011100000000", "1100011101010000000011000", "1000100111001111110111110", "1011001010100111100101011", "0110010001001100101101001", "1110011111011101101100001", "1100000110000001100100010", "1001111100111001001111011", "1011100100010000011101101", "1000111110110000111110100", "0000000010001110100010000", "1111111010010000101010001", "1000001011101101100010010", "1011101001101011111110101", "1011101000100010111000011", "1011101001011001000001101", "1000001011010011110110001", "1111111010100110101001001"]),
        ("https://example.com", Ecc::High, 3, 3, &["11111110001111001000001111111", "10000010011111000100001000001", "10111010010101010011001011101", "10111010001101111100001011101", "10111010111010111001001011101", "10000010000110101111001000001", "11111110101010101010101111111", "00000000100111011000100000000", "00110011111101110010011010000", "00101001011000000110111111101", "01000111000101000011101010110", "01101000001110111110100110001", "01100111110001100111110100111", "11100000011010001011001101101", "10000110101111010011110111011", "01011000111000110000100011010", "11111010000100011000000111000", "00000101111011110101001100000", "10000111101100000110101101000", "00011101111101000100111100111", "01100011001000011011111111101", "00000000110001011010100011001", "11111110101111001011101010110", "10000010001001100100100010011", "10111010010101111100111111101", "10111010101111110111000011010", "10111010111001101110100101101", "10000010011110010010001011010", "11111110001010101111001100010"]),
        ("HELLO WORLD", Ecc::Quartile, 1, 0, &["111111101100001111111", "100000101001001000001", "101110101001101011101", "101110101000001011101", "101110101010001011101", "100000100010001000001", "111111101010101111111", "000000001000000000000", "011010110000101011111", "010000001111000010001", "001101110110001011000", "011011010011010101110", "100010101011101110101", "000000001101001000101", "111111101010000101100", "100000100101101101000", "101110101010001111111", "101110100101010100010", "101110101001011101001", "100000101011110001011", "111111100001011100001"]),
        ("sam@example.com 日本", Ecc::Medium, 2, 6, &["1111111010101101101111111", "1000001011011001001000001", "1011101010010010001011101", "1011101001000110101011101", "1011101011101010101011101", "1000001001100011101000001", "1111111010101010101111111", "0000000000101000000000000", "1001111111001011110010111", "1111000001100011100111000", "0001011011111101100010001", "0111100000110100011001101", "0000011001010110101001111", "1001010010001001100010000", "1111111010100111011001111", "1001000001001111011101110", "1000101101011110111111111", "0000000010110100100011100", "1111111010001100101010101", "1000001011010111100011000", "1011101011110101111110011", "1011101010001111001000011", "1011101001010101010111011", "1000001000011100000101111", "1111111010011100110111001"]),
        ];
        for (text, ecc, version, mask, rows) in cases {
            let qr = encode(text, ecc);
            assert_eq!((qr.version, qr.mask), (version, mask), "{text}");
            let got: Vec<String> = qr.data.iter().map(|r| r.iter().map(|&b| if b { '1' } else { '0' }).collect()).collect();
            assert_eq!(got, rows.iter().map(|r| r.to_string()).collect::<Vec<_>>(), "{text}");
        }
    }
}
