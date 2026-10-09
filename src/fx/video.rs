use crate::core::*;
use std::sync::OnceLock;

const BLOB: &[u8] = include_bytes!("../../assets/badapple.bin");

struct Bits<'a> {
    d: &'a [u8],
    pos: usize,
    val: u32,
    cnt: u32,
}

impl<'a> Bits<'a> {
    fn get(&mut self, need: u32) -> Option<u32> {
        while self.cnt < need {
            let b = *self.d.get(self.pos)? as u32;
            self.pos += 1;
            self.val |= b << self.cnt;
            self.cnt += 8;
        }
        let v = self.val & ((1u32 << need) - 1);
        self.val >>= need;
        self.cnt -= need;
        Some(v)
    }
}

struct Huff {
    counts: [u16; 16],
    syms: Vec<u16>,
}

fn build(lens: &[u16]) -> Huff {
    let mut counts = [0u16; 16];
    for &l in lens {
        counts[(l as usize).min(15)] += 1;
    }
    counts[0] = 0;
    let mut offs = [0u16; 17];
    for i in 1..16 {
        offs[i + 1] = offs[i] + counts[i];
    }
    let mut syms = vec![0u16; lens.len()];
    for (s, &l) in lens.iter().enumerate() {
        if l != 0 {
            syms[offs[l as usize] as usize] = s as u16;
            offs[l as usize] += 1;
        }
    }
    Huff { counts, syms }
}

fn decode(b: &mut Bits, h: &Huff) -> Option<u16> {
    let mut code = 0i32;
    let mut first = 0i32;
    let mut index = 0i32;
    for len in 1..16 {
        code |= b.get(1)? as i32;
        let count = h.counts[len] as i32;
        if code - count < first {
            return h.syms.get((index + code - first) as usize).copied();
        }
        index += count;
        first = (first + count) << 1;
        code <<= 1;
    }
    None
}

const LBASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258,
];
const LEXT: [u16; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const DBASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145,
    8193, 12289, 16385, 24577,
];
const DEXT: [u16; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13,
];

fn codes(b: &mut Bits, out: &mut Vec<u8>, lit: &Huff, dist: &Huff) -> Option<()> {
    loop {
        let sym = decode(b, lit)? as usize;
        if sym < 256 {
            out.push(sym as u8);
            continue;
        }
        if sym == 256 {
            return Some(());
        }
        let s = sym - 257;
        if s >= 29 {
            return None;
        }
        let len = LBASE[s] as usize + b.get(LEXT[s] as u32)? as usize;
        let ds = decode(b, dist)? as usize;
        if ds >= 30 {
            return None;
        }
        let d = DBASE[ds] as usize + b.get(DEXT[ds] as u32)? as usize;
        if d > out.len() {
            return None;
        }
        let from = out.len() - d;
        for i in 0..len {
            let v = out[from + i];
            out.push(v);
        }
    }
}

fn fixed() -> (Huff, Huff) {
    let mut l = [8u16; 288];
    l[144..256].fill(9);
    l[256..280].fill(7);
    (build(&l), build(&[5u16; 30]))
}

fn dynamic(b: &mut Bits) -> Option<(Huff, Huff)> {
    const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
    let nlen = b.get(5)? as usize + 257;
    let ndist = b.get(5)? as usize + 1;
    let ncode = b.get(4)? as usize + 4;
    if nlen > 288 || ndist > 30 {
        return None;
    }
    let mut cl = [0u16; 19];
    for i in 0..ncode {
        cl[ORDER[i]] = b.get(3)? as u16;
    }
    let clh = build(&cl);
    let mut lens = vec![0u16; nlen + ndist];
    let mut i = 0;
    while i < lens.len() {
        let (rep, val) = match decode(b, &clh)? {
            s @ 0..=15 => {
                lens[i] = s;
                i += 1;
                continue;
            }
            16 => {
                if i == 0 {
                    return None;
                }
                (3 + b.get(2)? as usize, lens[i - 1])
            }
            17 => (3 + b.get(3)? as usize, 0),
            18 => (11 + b.get(7)? as usize, 0),
            _ => return None,
        };
        if i + rep > lens.len() {
            return None;
        }
        lens[i..i + rep].fill(val);
        i += rep;
    }
    Some((build(&lens[..nlen]), build(&lens[nlen..])))
}

fn inflate(src: &[u8], cap: usize) -> Option<Vec<u8>> {
    let mut b = Bits { d: src, pos: 0, val: 0, cnt: 0 };
    let mut out = Vec::with_capacity(cap);
    loop {
        let last = b.get(1)?;
        match b.get(2)? {
            0 => {
                b.val = 0;
                b.cnt = 0;
                let len = *src.get(b.pos)? as usize | (*src.get(b.pos + 1)? as usize) << 8;
                b.pos += 4;
                out.extend_from_slice(src.get(b.pos..b.pos + len)?);
                b.pos += len;
            }
            1 => {
                let (l, d) = fixed();
                codes(&mut b, &mut out, &l, &d)?;
            }
            2 => {
                let (l, d) = dynamic(&mut b)?;
                codes(&mut b, &mut out, &l, &d)?;
            }
            _ => return None,
        }
        if last == 1 {
            return Some(out);
        }
    }
}

fn varint(d: &[u8], p: &mut usize) -> Option<usize> {
    let mut v = 0usize;
    let mut shift = 0u32;
    loop {
        let b = *d.get(*p)?;
        *p += 1;
        v |= ((b & 0x7f) as usize) << shift;
        if b & 0x80 == 0 {
            return Some(v);
        }
        shift += 7;
        if shift > 56 {
            return None;
        }
    }
}

struct Clip {
    w: usize,
    h: usize,
    fps: f64,
    frames: usize,
    body: Vec<u8>,
}

fn clip() -> Option<&'static Clip> {
    static C: OnceLock<Option<Clip>> = OnceLock::new();
    C.get_or_init(|| {
        if !BLOB.starts_with(b"HYBA2") {
            return None;
        }
        let mut p = 6;
        let w = varint(BLOB, &mut p)?;
        let h = varint(BLOB, &mut p)?;
        let fps = varint(BLOB, &mut p)?;
        let frames = varint(BLOB, &mut p)?;
        let raw = varint(BLOB, &mut p)?;
        if w == 0 || h == 0 || frames == 0 {
            return None;
        }
        let body = inflate(BLOB.get(p..)?, raw)?;
        if body.len() != raw {
            return None;
        }
        Some(Clip { w, h, fps: (fps.max(1) as f64), frames, body })
    })
    .as_ref()
}

fn axis(i: usize, dst: usize, src: usize) -> (usize, usize) {
    if dst >= src {
        let s = ((i as f64 + 0.5) * src as f64 / dst as f64) as usize;
        let s = s.min(src - 1);
        (s, s + 1)
    } else {
        let a = (i * src / dst).min(src - 1);
        let b = ((i + 1) * src).div_ceil(dst).clamp(a + 1, src);
        (a, b)
    }
}

pub struct BadApple {
    cur: Vec<bool>,
    pos: usize,
    idx: usize,
    acc: f64,
    fps: f64,
    invert: bool,
    fill: bool,
    cycle: f64,
}

impl BadApple {
    pub fn new(c: &mut Ctx) -> Self {
        let cl = clip();
        let mut fx = BadApple {
            cur: vec![false; cl.map(|c| c.w * c.h).unwrap_or(0)],
            pos: 0,
            idx: 0,
            acc: 0.0,
            fps: c.opts.f("fps", cl.map(|c| c.fps).unwrap_or(20.0)).clamp(1.0, 60.0),
            invert: c.opts.b("invert", false),
            fill: c.opts.b("fill", false),
            cycle: c.opts.f("cycle", 0.03),
        };
        if let Some(cl) = cl {
            let skip = (c.opts.f("start", 0.0).max(0.0) * cl.fps) as usize;
            for _ in 0..skip.min(cl.frames.saturating_sub(1)) {
                fx.step(cl);
            }
        }
        fx
    }

    fn step(&mut self, cl: &Clip) {
        if self.idx >= cl.frames || self.pos >= cl.body.len() {
            self.idx = 0;
            self.pos = 0;
            self.cur.fill(false);
        }
        let mut p = self.pos;
        let Some(hdr) = varint(&cl.body, &mut p) else {
            self.idx = cl.frames;
            return;
        };
        let key = hdr & 1 == 1;
        let end = (p + (hdr >> 1)).min(cl.body.len());
        let n = self.cur.len();
        let mut i = 0;
        let mut on = false;
        while i < n && p < end {
            let Some(run) = varint(&cl.body, &mut p) else { break };
            let stop = (i + run).min(n);
            if on && key {
                self.cur[i..stop].fill(true);
            } else if on {
                for b in &mut self.cur[i..stop] {
                    *b = !*b;
                }
            } else if key {
                self.cur[i..stop].fill(false);
            }
            i = stop;
            on = !on;
        }
        self.pos = end;
        self.idx += 1;
    }
}

impl Effect for BadApple {
    fn update(&mut self, c: &mut Ctx) {
        let Some(cl) = clip() else { return };
        let step = 1.0 / self.fps;
        self.acc = (self.acc + c.dt).min(step * 8.0);
        while self.acc >= step {
            self.acc -= step;
            self.step(cl);
        }
    }

    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        let Some(cl) = clip() else {
            cv.text(1, 1, "badapple: frame data missing", c.theme.bright());
            return;
        };
        let (pw, ph) = (c.w, c.ph());
        if pw == 0 || ph == 0 {
            return;
        }
        let (dw, dh) = if self.fill {
            (pw, ph)
        } else {
            let s = (pw as f64 / cl.w as f64).min(ph as f64 / cl.h as f64);
            (((cl.w as f64 * s) as usize).max(1).min(pw), ((cl.h as f64 * s) as usize).max(1).min(ph))
        };
        let (ox, oy) = ((pw - dw) as i32 / 2, (ph - dh) as i32 / 2);
        let lit = c.theme.grad(if self.cycle > 0.0 { 0.78 + 0.22 * tri(c.t * self.cycle) } else { 1.0 });
        let dark = c.theme.grad(0.0);
        let xr: Vec<(usize, usize)> = (0..dw).map(|x| axis(x, dw, cl.w)).collect();
        for y in 0..dh {
            let (y0, y1) = axis(y, dh, cl.h);
            for (x, &(x0, x1)) in xr.iter().enumerate() {
                let mut on = 0;
                let mut total = 0;
                for sy in y0..y1 {
                    let row = &self.cur[sy * cl.w..sy * cl.w + cl.w];
                    for sx in x0..x1 {
                        total += 1;
                        on += row[sx] as usize;
                    }
                }
                let v = (total > 0 && on * 2 >= total) != self.invert;
                cv.px(ox + x as i32, oy + y as i32, if v { lit } else { dark });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_every_frame() {
        let cl = clip().expect("blob header and deflate stream are valid");
        assert_eq!((cl.w, cl.h, cl.frames), (96, 72, 4382));
        let mut fx = BadApple {
            cur: vec![false; cl.w * cl.h],
            pos: 0,
            idx: 0,
            acc: 0.0,
            fps: cl.fps,
            invert: false,
            fill: false,
            cycle: 0.0,
        };
        let want: &[(usize, usize, u64)] = &[
            (0, 0, 1469598103934665603),
            (500, 1100, 2430611762664272186),
            (2000, 1738, 6097833956836802181),
            (4000, 541, 15192816936224581417),
            (4381, 0, 1469598103934665603),
        ];
        let mut rest = want.iter();
        let mut next = rest.next();
        for i in 0..cl.frames {
            fx.step(cl);
            if next.map(|w| w.0) != Some(i) {
                continue;
            }
            let (_, lit, hash) = *next.unwrap();
            let mut h: u64 = 1469598103934665603;
            let mut n = 0;
            for (k, &b) in fx.cur.iter().enumerate() {
                if b {
                    n += 1;
                    h = (h ^ k as u64).wrapping_mul(1099511628211);
                }
            }
            assert_eq!((i, n, h), (i, lit, hash));
            next = rest.next();
        }
        assert!(next.is_none(), "reference frames all checked");
        assert_eq!(fx.pos, cl.body.len(), "stream consumed exactly");
        fx.step(cl);
        assert_eq!(fx.idx, 1, "loops back to the start");
    }
}
