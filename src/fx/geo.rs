use crate::core::*;

pub struct Donut {
    a: f64,
    b: f64,
    size: f64,
    sa: f64,
    sb: f64,
}

impl Donut {
    pub fn new(c: &mut Ctx) -> Self {
        Donut { a: 0.0, b: 0.0, size: c.opts.f("size", 1.0), sa: c.opts.f("spin_x", 0.9), sb: c.opts.f("spin_z", 0.5) }
    }
}

impl Effect for Donut {
    fn update(&mut self, c: &mut Ctx) {
        self.a += self.sa * c.dt;
        self.b += self.sb * c.dt;
    }
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        let (w, h) = (c.w as i32, c.h as i32);
        let mut z = vec![0.0f64; (w * h) as usize];
        let mut lum = vec![-1.0f64; (w * h) as usize];
        let k1 = (c.h as f64 * 0.75).min(c.w as f64 * 0.375) * self.size;
        let (ca, sa, cb, sb) = (self.a.cos(), self.a.sin(), self.b.cos(), self.b.sin());
        let mut th = 0.0f64;
        while th < 6.283 {
            let (ct, st) = (th.cos(), th.sin());
            let mut ph = 0.0f64;
            while ph < 6.283 {
                let (cp, sp) = (ph.cos(), ph.sin());
                let cx = 2.0 + ct;
                let cy = st;
                let x = cx * (cb * cp + sa * sb * sp) - cy * ca * sb;
                let y = cx * (sb * cp - sa * cb * sp) + cy * ca * cb;
                let zz = 5.0 + ca * cx * sp + cy * sa;
                let ooz = 1.0 / zz;
                let xp = (w as f64 / 2.0 + 2.0 * k1 * ooz * x) as i32;
                let yp = (h as f64 / 2.0 - k1 * ooz * y) as i32;
                let l = cp * ct * sb - ca * ct * sp - sa * st + cb * (ca * st - ct * sa * sp);
                if l > 0.0 && xp >= 0 && xp < w && yp >= 0 && yp < h {
                    let i = (yp * w + xp) as usize;
                    if ooz > z[i] {
                        z[i] = ooz;
                        lum[i] = l;
                    }
                }
                ph += 0.02;
            }
            th += 0.07;
        }
        const RAMP: &[u8] = b".,-~:;=!*#$@";
        for y in 0..h {
            for x in 0..w {
                let l = lum[(y * w + x) as usize];
                if l >= 0.0 {
                    let idx = ((l * 8.0) as usize).min(RAMP.len() - 1);
                    cv.put(x, y, RAMP[idx] as char, c.theme.grad(0.2 + (l / 1.41).min(1.0) * 0.8));
                }
            }
        }
    }
}

pub struct Cube {
    verts: Vec<[f64; 3]>,
    edges: Vec<(usize, usize)>,
    ax: f64,
    ay: f64,
    az: f64,
    sx: f64,
    sy: f64,
    sz: f64,
    size: f64,
    glow: Glow,
    trail: f64,
}

impl Cube {
    pub fn new(c: &mut Ctx) -> Self {
        let phi = (1.0 + 5f64.sqrt()) / 2.0;
        let mut v: Vec<[f64; 3]> = vec![];
        match c.opts.s("shape", "cube").as_str() {
            "tetra" => v = vec![[1., 1., 1.], [1., -1., -1.], [-1., 1., -1.], [-1., -1., 1.]],
            "octa" => {
                for s in [-1.0, 1.0] {
                    v.push([s * 1.4, 0., 0.]);
                    v.push([0., s * 1.4, 0.]);
                    v.push([0., 0., s * 1.4]);
                }
            }
            "ico" => {
                for a in [-1.0, 1.0] {
                    for b in [-phi, phi] {
                        v.push([0., a, b]);
                        v.push([a, b, 0.]);
                        v.push([b, 0., a]);
                    }
                }
            }
            "dodeca" => {
                for x in [-1.0, 1.0] {
                    for y in [-1.0, 1.0] {
                        for z in [-1.0, 1.0] {
                            v.push([x, y, z]);
                        }
                    }
                }
                for a in [-1.0, 1.0] {
                    for b in [-1.0, 1.0] {
                        v.push([0., a / phi, b * phi]);
                        v.push([a / phi, b * phi, 0.]);
                        v.push([b * phi, 0., a / phi]);
                    }
                }
            }
            _ => {
                for x in [-1.0, 1.0] {
                    for y in [-1.0, 1.0] {
                        for z in [-1.0, 1.0] {
                            v.push([x, y, z]);
                        }
                    }
                }
            }
        }
        let dist = |a: &[f64; 3], b: &[f64; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
        let mut min = f64::MAX;
        for i in 0..v.len() {
            for j in i + 1..v.len() {
                min = min.min(dist(&v[i], &v[j]));
            }
        }
        let mut edges = vec![];
        for i in 0..v.len() {
            for j in i + 1..v.len() {
                if (dist(&v[i], &v[j]) - min).abs() < 1e-6 {
                    edges.push((i, j));
                }
            }
        }
        let maxr = v.iter().map(|p| (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt()).fold(0.0, f64::max);
        for p in &mut v {
            for k in p.iter_mut() {
                *k /= maxr;
            }
        }
        Cube {
            verts: v,
            edges,
            ax: 0.3,
            ay: 0.0,
            az: 0.0,
            sx: c.opts.f("spin_x", 0.7),
            sy: c.opts.f("spin_y", 1.0),
            sz: c.opts.f("spin_z", 0.3),
            size: c.opts.f("size", 0.8),
            glow: Glow::new(c.w, c.ph()),
            trail: c.opts.f("trail", 5.0),
        }
    }
}

impl Effect for Cube {
    fn update(&mut self, c: &mut Ctx) {
        self.ax += self.sx * c.dt;
        self.ay += self.sy * c.dt;
        self.az += self.sz * c.dt;
        let (w, h2) = (c.w as f64, c.ph() as f64);
        let r = (h2.min(w) / 2.0) * self.size;
        let (cx, cy) = (w / 2.0, h2 / 2.0);
        let (sa, ca, sb, cb, sc, cc) = (self.ax.sin(), self.ax.cos(), self.ay.sin(), self.ay.cos(), self.az.sin(), self.az.cos());
        let proj: Vec<(f64, f64, f64)> = self
            .verts
            .iter()
            .map(|p| {
                let (x, y, z) = (p[0], p[1], p[2]);
                let (y, z) = (y * ca - z * sa, y * sa + z * ca);
                let (x, z) = (x * cb + z * sb, -x * sb + z * cb);
                let (x, y) = (x * cc - y * sc, x * sc + y * cc);
                let k = 3.0 / (3.0 + z);
                (cx + x * r * k * 1.35, cy + y * r * k * 1.35, z)
            })
            .collect();
        self.glow.decay((-c.dt * self.trail).exp() as f32);
        for &(a, b) in &self.edges {
            let depth = ((proj[a].2 + proj[b].2) / 2.0 + 1.0) / 2.0;
            let col = c.theme.grad(1.0 - depth * 0.7);
            self.glow.line(proj[a].0 as i32, proj[a].1 as i32, proj[b].0 as i32, proj[b].1 as i32, col, 1.0);
        }
        for p in &proj {
            let col = c.theme.bright();
            self.glow.add(p.0 as i32, p.1 as i32, col, 1.0);
            self.glow.add(p.0 as i32 + 1, p.1 as i32, col, 1.0);
        }
    }
    fn draw(&mut self, cv: &mut Canvas, _c: &Ctx) {
        self.glow.draw(cv);
    }
}

pub struct Spiro {
    glow: Glow,
    mode: String,
    cur: String,
    p: f64,
    a: f64,
    b: f64,
    d: f64,
    k: f64,
    since: f64,
    period: f64,
    decay: f64,
    hue: f64,
}

impl Spiro {
    pub fn new(c: &mut Ctx) -> Self {
        let mut s = Spiro {
            glow: Glow::new(c.w, c.ph()),
            mode: c.opts.s("mode", "mixed"),
            cur: String::new(),
            p: 0.0,
            a: 3.0,
            b: 2.0,
            d: 0.0,
            k: 5.0,
            since: 0.0,
            period: c.opts.f("period", 14.0),
            decay: c.opts.f("trail", 0.9),
            hue: 0.0,
        };
        s.reroll(&mut c.rng);
        s
    }
    fn reroll(&mut self, rng: &mut Rng) {
        self.a = rng.int(1, 8) as f64;
        self.b = rng.int(1, 8) as f64;
        if self.a == self.b {
            self.b += 1.0;
        }
        self.d = rng.range(0.0, 3.0);
        self.k = rng.int(2, 9) as f64 / rng.int(1, 4) as f64;
        self.since = 0.0;
        self.cur = if self.mode == "mixed" { ["lissajous", "spiro", "rose"][rng.below(3)].to_string() } else { self.mode.clone() };
    }
}

impl Effect for Spiro {
    fn update(&mut self, c: &mut Ctx) {
        self.since += c.dt;
        if self.since > self.period {
            self.reroll(&mut c.rng);
        }
        self.glow.decay((-c.dt * self.decay).exp() as f32);
        let (w, h2) = (c.w as f64, c.ph() as f64);
        let (cx, cy) = (w / 2.0, h2 / 2.0);
        let r = (h2.min(w) / 2.0) * 0.92;
        let steps = (900.0 * c.dt) as usize + 1;
        for _ in 0..steps {
            self.p += 0.012;
            self.hue += 0.0008;
            let (x, y) = match self.cur.as_str() {
                "spiro" => {
                    let (big, small) = (5.0, self.a.min(4.0).max(1.0) + 0.5);
                    let k = (big - small) / small;
                    let d = 3.0 + self.d;
                    let norm = big - small + d;
                    (((big - small) * self.p.cos() + d * (k * self.p).cos()) / norm, ((big - small) * self.p.sin() - d * (k * self.p).sin()) / norm)
                }
                "rose" => {
                    let rr = (self.k * self.p).cos();
                    (rr * self.p.cos(), rr * self.p.sin())
                }
                _ => ((self.a * self.p + self.d).sin(), (self.b * self.p).sin()),
            };
            self.glow.add((cx + x * r * 1.5) as i32, (cy + y * r) as i32, c.theme.grad(tri(self.hue)), 1.0);
        }
    }
    fn draw(&mut self, cv: &mut Canvas, _c: &Ctx) {
        self.glow.draw(cv);
    }
}

pub struct Dna {
    count: usize,
    speed: f64,
    freq: f64,
    amp: f64,
}

impl Dna {
    pub fn new(c: &mut Ctx) -> Self {
        Dna { count: c.opts.i("count", 1).max(1) as usize, speed: c.opts.f("spin", 2.0), freq: c.opts.f("twist", 0.28), amp: c.opts.f("width", 0.0) }
    }
}

impl Effect for Dna {
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        let slot = c.w as f64 / self.count as f64;
        let amp = if self.amp > 0.0 { self.amp } else { (slot * 0.3).min(14.0) };
        const PAIRS: [(char, char); 4] = [('A', 'T'), ('T', 'A'), ('C', 'G'), ('G', 'C')];
        for hx in 0..self.count {
            let cx = slot * (hx as f64 + 0.5);
            for y in 0..c.h as i32 {
                let phase = y as f64 * self.freq + c.t * self.speed + hx as f64 * 1.3;
                let (s, z) = (phase.sin(), phase.cos());
                let (x1, x2) = ((cx + s * amp) as i32, (cx - s * amp) as i32);
                let (lo, hi) = (x1.min(x2), x1.max(x2));
                let pair = PAIRS[(hash2(y as i64 / 2, hx as i64) % 4) as usize];
                let (front_x, back_x) = if z > 0.0 { (x1, x2) } else { (x2, x1) };
                if y % 2 == 0 {
                    for x in lo + 1..hi {
                        let k = (x - lo) as f64 / (hi - lo).max(1) as f64;
                        cv.put(x, y, if k < 0.5 { '-' } else { '=' }, c.theme.grad(0.3 + 0.2 * tri(k)));
                    }
                    cv.put(lo, y, if x1 < x2 { pair.0 } else { pair.1 }, c.theme.grad(0.55));
                    cv.put(hi, y, if x1 < x2 { pair.1 } else { pair.0 }, c.theme.grad(0.55));
                }
                let d = z.abs();
                cv.put(back_x, y, 'o', c.theme.grad(0.2 + 0.2 * d));
                cv.put(front_x, y, '@', c.theme.grad(0.65 + 0.35 * d));
            }
        }
    }
}
