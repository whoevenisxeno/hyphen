use crate::core::*;

pub struct Plasma {
    zoom: f64,
    shift: f64,
}

impl Plasma {
    pub fn new(c: &mut Ctx) -> Self {
        Plasma { zoom: c.opts.f("zoom", 1.0), shift: c.opts.f("cycle", 0.05) }
    }
}

impl Effect for Plasma {
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        let ph = c.ph() as f64;
        let t = c.t;
        let z = self.zoom;
        for y in 0..c.ph() {
            let ys = y as f64 / ph * z;
            for x in 0..c.w {
                let xs = x as f64 / ph * z;
                let v = (xs * 6.0 + t).sin()
                    + (ys * 5.0 - t * 1.3).sin()
                    + ((xs + ys) * 4.0 + t * 0.7).sin()
                    + (((xs - 0.9).powi(2) + (ys - 0.5).powi(2)).sqrt() * 9.0 - t * 1.1).sin();
                let k = (v + 4.0) / 8.0;
                let k = tri(k * 0.5 + t * self.shift);
                cv.px(x as i32, y as i32, c.theme.grad(k));
            }
        }
    }
}

pub struct Fire {
    heat: Vec<f32>,
    w: usize,
    h2: usize,
    acc: f64,
    cool: f32,
    wind: i32,
}

impl Fire {
    pub fn new(c: &mut Ctx) -> Self {
        let h2 = c.ph();
        let height = c.opts.f("height", 0.65).clamp(0.1, 1.0);
        Fire {
            heat: vec![0.0; c.w * (h2 + 1)],
            w: c.w,
            h2,
            acc: 0.0,
            cool: (2.0 / (h2 as f64 * height)) as f32,
            wind: c.opts.i("wind", 0) as i32,
        }
    }
}

impl Effect for Fire {
    fn update(&mut self, c: &mut Ctx) {
        self.acc += c.dt;
        let step = 1.0 / 40.0;
        while self.acc >= step {
            self.acc -= step;
            let (w, h2) = (self.w, self.h2);
            for x in 0..w {
                self.heat[h2 * w + x] = if c.rng.chance(0.08) { 0.5 } else { 1.0 };
            }
            for y in 0..h2 {
                for x in 0..w {
                    let dx = c.rng.int(-1, 2) + self.wind;
                    let sx = (x as i32 + dx).clamp(0, w as i32 - 1) as usize;
                    let src = self.heat[(y + 1) * w + sx];
                    self.heat[y * w + x] = (src - c.rng.f() as f32 * self.cool).max(0.0);
                }
            }
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        for y in 0..self.h2 {
            for x in 0..self.w {
                let h = self.heat[y * self.w + x] as f64;
                if h > 0.01 {
                    cv.px(x as i32, y as i32, lerp(c.theme.bg, c.theme.grad(h), (h * 6.0).min(1.0)));
                }
            }
        }
    }
}

pub struct Tunnel {
    ang: Vec<f32>,
    rad: Vec<f32>,
    segs: f64,
    twist: f64,
    speed: f64,
}

impl Tunnel {
    pub fn new(c: &mut Ctx) -> Self {
        let (w, h2) = (c.w, c.ph());
        let mut ang = Vec::with_capacity(w * h2);
        let mut rad = Vec::with_capacity(w * h2);
        for y in 0..h2 {
            for x in 0..w {
                let px = (x as f64 - w as f64 / 2.0) / (h2 as f64 / 2.0);
                let py = (y as f64 - h2 as f64 / 2.0) / (h2 as f64 / 2.0);
                ang.push(py.atan2(px) as f32);
                rad.push((px * px + py * py).sqrt().max(0.001) as f32);
            }
        }
        Tunnel { ang, rad, segs: c.opts.f("segments", 12.0), twist: c.opts.f("twist", 0.4), speed: c.opts.f("fly", 1.2) }
    }
}

impl Effect for Tunnel {
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        let w = c.w;
        for y in 0..c.ph() {
            for x in 0..w {
                let i = y * w + x;
                let (a, r) = (self.ang[i] as f64, self.rad[i] as f64);
                let u = a / std::f64::consts::PI * self.segs / 2.0 + c.t * self.twist + r * 0.8;
                let v = 0.35 / r + c.t * self.speed;
                let chk = ((u.floor() as i64 + v.floor() as i64) & 1) as f64;
                let fog = (r * 1.6).min(1.0);
                let col = c.theme.grad(tri(v * 0.07 + 0.2) * 0.8 + chk * 0.2);
                cv.px(x as i32, y as i32, lerp(c.theme.bg, col, fog * (0.45 + chk * 0.55)));
            }
        }
    }
}

struct Ball {
    fx: f64,
    fy: f64,
    px: f64,
    py: f64,
    r: f64,
}

pub struct Lava {
    balls: Vec<Ball>,
}

impl Lava {
    pub fn new(c: &mut Ctx) -> Self {
        let n = c.opts.i("blobs", 7).max(1) as usize;
        let balls = (0..n)
            .map(|_| Ball {
                fx: c.rng.range(0.1, 0.5),
                fy: c.rng.range(0.15, 0.6),
                px: c.rng.range(0.0, 6.28),
                py: c.rng.range(0.0, 6.28),
                r: c.rng.range(0.07, 0.17),
            })
            .collect();
        Lava { balls }
    }
}

impl Effect for Lava {
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        let (w, h2) = (c.w as f64, c.ph() as f64);
        let pos: Vec<(f64, f64, f64)> = self
            .balls
            .iter()
            .map(|b| {
                (
                    w / 2.0 + (c.t * b.fx + b.px).sin() * w * 0.32,
                    h2 / 2.0 + (c.t * b.fy + b.py).sin() * h2 * 0.38,
                    (b.r * h2).powi(2),
                )
            })
            .collect();
        for y in 0..c.ph() {
            for x in 0..c.w {
                let (fx, fy) = (x as f64, y as f64);
                let mut f = 0.0;
                for &(bx, by, r2) in &pos {
                    let d = (fx - bx).powi(2) + (fy - by).powi(2) + 1.0;
                    f += r2 / d;
                }
                let col = if f < 0.9 {
                    lerp(c.theme.bg, c.theme.grad(0.2), (f * 0.6).min(1.0))
                } else {
                    c.theme.grad(0.35 + ((f - 0.9) * 0.5).min(0.65))
                };
                cv.px(x as i32, y as i32, col);
            }
        }
    }
}

pub struct Aurora {
    layers: usize,
    stars: bool,
    mountains: bool,
}

impl Aurora {
    pub fn new(c: &mut Ctx) -> Self {
        Aurora { layers: c.opts.i("layers", 3).clamp(1, 6) as usize, stars: c.opts.b("stars", true), mountains: c.opts.b("mountains", true) }
    }
}

impl Effect for Aurora {
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        let (w, h2) = (c.w, c.ph());
        let ph = h2 as f64;
        let t = c.t;
        for x in 0..w {
            let xf = x as f64;
            let ridge = if self.mountains {
                ph * 0.88 - ((xf * 0.05 + 1.0).sin() * 0.04 + (xf * 0.13).sin() * 0.025 + (xf * 0.31).sin() * 0.01) * ph
            } else {
                ph + 1.0
            };
            let centers: Vec<f64> = (0..self.layers)
                .map(|l| {
                    let lf = l as f64;
                    ph * (0.2 + 0.17 * lf)
                        + (xf * 0.035 + t * 0.25 + lf * 2.0).sin() * ph * 0.12
                        + (xf * 0.13 - t * 0.45 + lf).sin() * ph * 0.04
                })
                .collect();
            let ray = 0.82 + 0.18 * (xf * 0.6 + (t * 0.4 + xf * 0.07).sin() * 2.5).sin();
            for y in 0..h2 {
                let yf = y as f64;
                if yf >= ridge {
                    cv.px(x as i32, y as i32, scale(c.theme.bg, 0.4));
                    continue;
                }
                let mut v: f64 = 0.0;
                for (l, &cen) in centers.iter().enumerate() {
                    let d = (yf - cen) / (ph * 0.075);
                    let up = if d < 0.0 { (d * 0.32).powi(2) } else { d.powi(2) * 3.0 };
                    v = v.max((-up).exp() * ray * (0.9 - l as f64 * 0.1));
                }
                let mut col = c.theme.bg;
                if self.stars {
                    let hsh = hash2(x as i64, y as i64);
                    if hsh % 260 == 0 {
                        let tw = 0.5 + 0.5 * (t * 2.0 + (hsh >> 8) as f64).sin();
                        col = lerp(col, c.theme.grad(0.6), 0.15 + 0.25 * tw);
                    }
                }
                if v > 0.04 {
                    let g = c.theme.grad((v * 0.75 + (yf / ph) * 0.3).min(1.0));
                    col = lerp(col, g, v.min(1.0));
                }
                cv.px(x as i32, y as i32, col);
            }
        }
    }
}

pub struct Waves {
    layers: usize,
    sun: bool,
}

impl Waves {
    pub fn new(c: &mut Ctx) -> Self {
        Waves { layers: c.opts.i("layers", 5).clamp(1, 10) as usize, sun: c.opts.b("sun", true) }
    }
}

impl Effect for Waves {
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        let (w, h2) = (c.w, c.ph());
        let ph = h2 as f64;
        for y in 0..h2 {
            let col = lerp(c.theme.bg, c.theme.grad(0.35), (y as f64 / ph).powf(1.5) * 0.7);
            for x in 0..w {
                cv.px(x as i32, y as i32, col);
            }
        }
        if self.sun {
            let (sx, sy, r) = (w as f64 * 0.7, ph * (0.38 + 0.03 * (c.t * 0.1).sin()), ph * 0.14);
            for y in 0..h2 {
                for x in 0..w {
                    let d = ((x as f64 - sx).powi(2) + (y as f64 - sy).powi(2)).sqrt();
                    if d < r {
                        cv.px(x as i32, y as i32, c.theme.grad(0.95));
                    } else if d < r * 2.2 {
                        let k = 1.0 - (d - r) / (r * 1.2);
                        cv.px(x as i32, y as i32, lerp(c.theme.grad(0.35), c.theme.grad(0.8), k.clamp(0.0, 1.0) * 0.5));
                    }
                }
            }
        }
        let n = self.layers;
        for l in 0..n {
            let lf = l as f64 / n.max(1) as f64;
            let base = ph * (0.5 + 0.45 * lf);
            let amp = 1.0 + lf * ph * 0.05;
            let freq = 0.06 - lf * 0.03;
            let sp = 0.6 + lf * 0.8;
            let body = lerp(c.theme.grad(0.25), c.theme.bg, lf * 0.3 + 0.1);
            let body = scale(body, 0.5 + lf * 0.6);
            for x in 0..w {
                let xf = x as f64;
                let s = base + ((xf * freq + c.t * sp + l as f64 * 1.7).sin() + (xf * freq * 2.3 - c.t * sp * 1.4).sin() * 0.4) * amp;
                let top = s.max(0.0) as i32;
                for y in top..h2 as i32 {
                    cv.px(x as i32, y, body);
                }
                cv.px(x as i32, top, c.theme.grad(0.55 + lf * 0.4));
            }
        }
    }
}

pub struct Ripple {
    cur: Vec<f32>,
    prev: Vec<f32>,
    w: usize,
    h2: usize,
    acc: f64,
    next: f64,
    rate: f64,
    damp: f32,
}

impl Ripple {
    pub fn new(c: &mut Ctx) -> Self {
        Ripple {
            cur: vec![0.0; c.w * c.ph()],
            prev: vec![0.0; c.w * c.ph()],
            w: c.w,
            h2: c.ph(),
            acc: 0.0,
            next: 0.0,
            rate: c.opts.f("rate", 1.0),
            damp: c.opts.f("damping", 0.985) as f32,
        }
    }
}

impl Effect for Ripple {
    fn update(&mut self, c: &mut Ctx) {
        self.next -= c.dt;
        if self.next <= 0.0 {
            self.next = c.rng.range(0.15, 0.9) / self.rate.max(0.05);
            let (x, y) = (c.rng.below(self.w) as i32, c.rng.below(self.h2) as i32);
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let (xx, yy) = (x + dx, y + dy);
                    if xx >= 0 && yy >= 0 && (xx as usize) < self.w && (yy as usize) < self.h2 {
                        self.cur[yy as usize * self.w + xx as usize] = -2.5;
                    }
                }
            }
        }
        self.acc += c.dt;
        let step = 1.0 / 50.0;
        let (w, h) = (self.w, self.h2);
        while self.acc >= step {
            self.acc -= step;
            for y in 1..h - 1 {
                for x in 1..w - 1 {
                    let i = y * w + x;
                    let n = (self.cur[i - 1] + self.cur[i + 1] + self.cur[i - w] + self.cur[i + w]) * 0.5 - self.prev[i];
                    self.prev[i] = n * self.damp;
                }
            }
            std::mem::swap(&mut self.cur, &mut self.prev);
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        let (w, h) = (self.w, self.h2);
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let i = y * w + x;
                let hgt = self.cur[i] as f64;
                let slope = (self.cur[i + 1] - self.cur[i - 1]) as f64 + (self.cur[i + w] - self.cur[i - w]) as f64;
                let k = (0.3 + hgt * 0.12 - slope * 0.18).clamp(0.0, 1.0);
                cv.px(x as i32, y as i32, lerp(c.theme.bg, c.theme.grad(k), (k * 1.6).min(1.0)));
            }
        }
    }
}

pub struct Mandel {
    targets: Vec<(f64, f64)>,
    ti: usize,
    scale: f64,
    speed: f64,
    iters: usize,
}

impl Mandel {
    pub fn new(c: &mut Ctx) -> Self {
        let targets = vec![
            (-0.743643887037151, 0.131825904205330),
            (-0.7453, 0.1127),
            (-1.25066, 0.02012),
            (-0.160568, 1.037589),
            (0.2549870375144766, -0.0005679790528465),
            (-1.7685, -0.0013),
        ];
        let ti = c.rng.below(targets.len());
        Mandel { targets, ti, scale: 3.0, speed: c.opts.f("zoom_speed", 0.35), iters: c.opts.i("iterations", 90) as usize }
    }
}

impl Effect for Mandel {
    fn update(&mut self, c: &mut Ctx) {
        self.scale *= (-self.speed * c.dt).exp();
        if self.scale < 1e-11 {
            self.scale = 3.0;
            self.ti = (self.ti + 1) % self.targets.len();
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        let (w, h2) = (c.w, c.ph());
        let (cx, cy) = self.targets[self.ti];
        let maxit = self.iters + (-(self.scale.log10()) * 35.0).max(0.0) as usize;
        for y in 0..h2 {
            for x in 0..w {
                let re = cx + (x as f64 - w as f64 / 2.0) / h2 as f64 * self.scale;
                let im = cy + (y as f64 - h2 as f64 / 2.0) / h2 as f64 * self.scale;
                let (mut zr, mut zi) = (0.0f64, 0.0f64);
                let mut i = 0;
                while i < maxit && zr * zr + zi * zi <= 256.0 {
                    let t = zr * zr - zi * zi + re;
                    zi = 2.0 * zr * zi + im;
                    zr = t;
                    i += 1;
                }
                if i >= maxit {
                    cv.px(x as i32, y as i32, c.theme.bg);
                } else {
                    let sm = i as f64 + 1.0 - ((zr * zr + zi * zi).ln() / 2.0).ln() / std::f64::consts::LN_2;
                    cv.px(x as i32, y as i32, c.theme.grad(tri(sm * 0.02 + c.t * 0.03)));
                }
            }
        }
    }
}

struct Blip {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    lit: f64,
}

pub struct Radar {
    ang: Vec<f32>,
    dist: Vec<f32>,
    blips: Vec<Blip>,
    r: f64,
    last: f64,
    speed: f64,
}

impl Radar {
    pub fn new(c: &mut Ctx) -> Self {
        let (w, h2) = (c.w, c.ph());
        let (cx, cy) = (w as f64 / 2.0, h2 as f64 / 2.0);
        let r = cx.min(cy) - 1.0;
        let mut ang = Vec::with_capacity(w * h2);
        let mut dist = Vec::with_capacity(w * h2);
        for y in 0..h2 {
            for x in 0..w {
                let (dx, dy) = (x as f64 - cx, y as f64 - cy);
                ang.push(dy.atan2(dx).rem_euclid(std::f64::consts::TAU) as f32);
                dist.push((dx * dx + dy * dy).sqrt() as f32);
            }
        }
        let n = c.opts.i("blips", 8) as usize;
        let blips = (0..n)
            .map(|_| {
                let a = c.rng.range(0.0, 6.28);
                let d = c.rng.range(0.15, 0.9) * r;
                Blip { x: cx + a.cos() * d, y: cy + a.sin() * d, vx: c.rng.range(-0.8, 0.8), vy: c.rng.range(-0.8, 0.8), lit: 0.0 }
            })
            .collect();
        Radar { ang, dist, blips, r, last: 0.0, speed: c.opts.f("sweep", 1.4) }
    }
}

impl Effect for Radar {
    fn update(&mut self, c: &mut Ctx) {
        let a = (c.t * self.speed).rem_euclid(std::f64::consts::TAU);
        let (cx, cy) = (c.w as f64 / 2.0, c.ph() as f64 / 2.0);
        for b in &mut self.blips {
            b.x += b.vx * c.dt;
            b.y += b.vy * c.dt;
            if ((b.x - cx).powi(2) + (b.y - cy).powi(2)).sqrt() > self.r {
                b.vx = -b.vx;
                b.vy = -b.vy;
            }
            b.lit = (b.lit - c.dt * 0.45).max(0.0);
            let ba = (b.y - cy).atan2(b.x - cx).rem_euclid(std::f64::consts::TAU);
            let crossed = if a >= self.last { self.last <= ba && ba < a } else { ba >= self.last || ba < a };
            if crossed {
                b.lit = 1.0;
            }
        }
        self.last = a;
    }
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        let (w, h2) = (c.w, c.ph());
        let a = (c.t * self.speed).rem_euclid(std::f64::consts::TAU);
        let (cx, cy) = (w as f64 / 2.0, h2 as f64 / 2.0);
        let ring = c.theme.grad(0.28);
        for y in 0..h2 {
            for x in 0..w {
                let i = y * w + x;
                let d = self.dist[i] as f64;
                if d > self.r {
                    continue;
                }
                let mut diff = a - self.ang[i] as f64;
                if diff < 0.0 {
                    diff += std::f64::consts::TAU;
                }
                let inten = (-diff * 2.6).exp();
                let mut col = lerp(c.theme.bg, c.theme.grad(0.45), inten * 0.75);
                let rr = self.r / 4.0;
                let nearest = (d / rr).round();
                if (d - nearest * rr).abs() < 0.55 && nearest >= 1.0 {
                    col = lerp(col, ring, 0.8);
                }
                if ((x as f64 - cx).abs() < 0.5 || (y as f64 - cy).abs() < 0.5) && d > 1.0 {
                    col = lerp(col, ring, 0.5);
                }
                if diff < 0.025 {
                    col = c.theme.bright();
                }
                cv.px(x as i32, y as i32, col);
            }
        }
        for b in &self.blips {
            if b.lit > 0.02 {
                let col = lerp(c.theme.bg, c.theme.bright(), b.lit);
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    cv.px(b.x as i32 + dx, b.y as i32 + dy, col);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fire_dump() {
        let mut c = Ctx { w: 40, h: 15, dt: 0.033, t: 0.0, rng: Rng::new(5), theme: builtin_themes().remove(0), opts: Opts::default() };
        let mut f = Fire::new(&mut c);
        for _ in 0..300 {
            f.update(&mut c);
        }
        for y in 0..f.h2 + 1 {
            let row: String = (0..f.w).map(|x| { let h = f.heat[y * f.w + x]; if h < 0.01 { '.' } else { (b'0' + (h * 9.0) as u8) as char } }).collect();
            println!("{}", row);
        }
    }
}
