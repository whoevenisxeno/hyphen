use crate::core::*;
use std::collections::VecDeque;

struct Planet {
    r: f64,
    a: f64,
    w: f64,
    col: Rgb,
    x: f64,
    y: f64,
    moon: bool,
}

pub struct Orbit {
    p: Vec<Planet>,
    glow: Glow,
}

impl Orbit {
    pub fn new(c: &mut Ctx) -> Self {
        let n = c.opts.i("planets", 7).max(1) as usize;
        let rmax = (c.w as f64 / 2.0).min(c.ph() as f64 / 2.0) - 1.0;
        let p = (0..n)
            .map(|i| {
                let r = rmax * (0.15 + 0.85 * (i as f64 + 1.0) / n as f64);
                Planet {
                    r,
                    a: c.rng.range(0.0, 6.28),
                    w: 0.55 * (rmax / r).powf(1.5) * c.opts.f("speed_scale", 1.0),
                    col: c.theme.grad(0.35 + 0.65 * i as f64 / n as f64),
                    x: 0.0,
                    y: 0.0,
                    moon: c.rng.chance(0.4),
                }
            })
            .collect();
        Orbit { p, glow: Glow::new(c.w, c.ph()) }
    }
}

impl Effect for Orbit {
    fn update(&mut self, c: &mut Ctx) {
        let (cx, cy) = (c.w as f64 / 2.0, c.ph() as f64 / 2.0);
        self.glow.decay((-c.dt * 1.4).exp() as f32);
        for p in &mut self.p {
            p.a += p.w * c.dt;
            p.x = cx + p.a.cos() * p.r;
            p.y = cy + p.a.sin() * p.r;
            self.glow.add(p.x as i32, p.y as i32, p.col, 0.9);
            if p.moon {
                let m = p.a * 5.0;
                self.glow.add((p.x + m.cos() * 3.0) as i32, (p.y + m.sin() * 3.0) as i32, c.theme.grad(0.9), 0.8);
            }
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        let (cx, cy) = (c.w as f64 / 2.0, c.ph() as f64 / 2.0);
        for p in &self.p {
            for i in 0..(p.r * 6.0) as usize {
                let a = i as f64 / (p.r * 6.0) * 6.2832;
                cv.px((cx + a.cos() * p.r) as i32, (cy + a.sin() * p.r) as i32, lerp(c.theme.bg, c.theme.grad(0.4), 0.22));
            }
        }
        self.glow.draw(cv);
        for y in -5..=5i32 {
            for x in -5..=5i32 {
                let d = ((x * x + y * y) as f64).sqrt();
                if d < 5.0 {
                    let col = if d < 3.0 { c.theme.bright() } else { lerp(c.theme.bg, c.theme.grad(0.8), 1.0 - (d - 3.0) / 2.0) };
                    cv.px(cx as i32 + x, cy as i32 + y, col);
                }
            }
        }
        for p in &self.p {
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                cv.px(p.x as i32 + dx, p.y as i32 + dy, p.col);
            }
        }
    }
}

struct Blk {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    life: f64,
    seed: i64,
    col: f64,
}

pub struct Glitch {
    blocks: Vec<Blk>,
    next: f64,
    rate: f64,
}

impl Glitch {
    pub fn new(c: &mut Ctx) -> Self {
        Glitch { blocks: vec![], next: 0.0, rate: c.opts.f("intensity", 1.0) }
    }
}

impl Effect for Glitch {
    fn update(&mut self, c: &mut Ctx) {
        self.next -= c.dt;
        while self.next <= 0.0 {
            self.next += c.rng.range(0.02, 0.18) / self.rate.max(0.05);
            self.blocks.push(Blk {
                x: c.rng.int(0, c.w as i32),
                y: c.rng.int(0, c.h as i32),
                w: c.rng.int(4, (c.w as i32 / 2).max(6)),
                h: c.rng.int(1, (c.h as i32 / 3).max(2)),
                life: c.rng.range(0.1, 0.9),
                seed: c.rng.int(0, 100000) as i64,
                col: c.rng.f(),
            });
        }
        for b in &mut self.blocks {
            b.life -= c.dt;
        }
        self.blocks.retain(|b| b.life > 0.0);
    }
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        const SET: &[u8] = b"0123456789ABCDEF#%&@";
        let frame = (c.t * 18.0) as i64;
        for b in &self.blocks {
            for y in b.y..b.y + b.h {
                let shift = (hash2(b.seed, y as i64 + frame) % 5) as i32 - 2;
                for x in b.x..b.x + b.w {
                    let h = hash2(x as i64 + b.seed, y as i64 * 31 + frame);
                    let ch = SET[h as usize % SET.len()] as char;
                    let col = c.theme.grad((b.col + (h % 40) as f64 / 120.0).min(1.0));
                    cv.put(x + shift, y, ch, col);
                    if h % 7 == 0 {
                        cv.put_bg(x + shift, y, scale(c.theme.grad(0.3), 0.5));
                    }
                }
            }
        }
        let sy = ((c.t * 7.0) as i32) % (c.h as i32 + 8) - 4;
        for x in 0..c.w as i32 {
            cv.put_bg(x, sy, scale(c.theme.grad(0.55), 0.35));
        }
    }
}

pub struct Spectrum {
    lvl: Vec<f64>,
    peak: Vec<f64>,
    beat: f64,
    last_beat: f64,
}

impl Spectrum {
    pub fn new(c: &mut Ctx) -> Self {
        let n = c.w / 3;
        Spectrum { lvl: vec![0.0; n.max(1)], peak: vec![0.0; n.max(1)], beat: 0.0, last_beat: 0.0 }
    }
}

impl Effect for Spectrum {
    fn update(&mut self, c: &mut Ctx) {
        if c.t - self.last_beat > 0.46 {
            self.last_beat = c.t;
            self.beat = 1.0;
        }
        self.beat = (self.beat - c.dt * 3.0).max(0.0);
        let n = self.lvl.len();
        for i in 0..n {
            let f = i as f64 / n as f64;
            let t = c.t;
            let v = ((t * (1.3 + f * 4.0) + i as f64 * 0.7).sin() * 0.5 + 0.5)
                * ((t * 0.7 + i as f64 * 0.21).sin() * 0.3 + 0.7)
                * (1.0 - f * 0.55)
                + self.beat * (1.0 - f) * 0.55
                + c.rng.f() * 0.08;
            let target = v.clamp(0.0, 1.0);
            let k = if target > self.lvl[i] { 14.0 } else { 5.0 };
            self.lvl[i] += (target - self.lvl[i]) * (k * c.dt).min(1.0);
            self.peak[i] = (self.peak[i] - c.dt * 0.35).max(self.lvl[i]);
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        let h2 = c.ph() as i32;
        let n = self.lvl.len();
        let slot = c.w as f64 / n as f64;
        for i in 0..n {
            let x0 = (i as f64 * slot) as i32;
            let top = h2 - (self.lvl[i] * (h2 as f64 - 2.0)) as i32;
            for y in top..h2 {
                let k = (h2 - y) as f64 / h2 as f64;
                for dx in 0..(slot as i32 - 1).max(1) {
                    cv.px(x0 + dx, y, c.theme.grad(0.2 + k * 0.85));
                }
            }
            let pk = h2 - (self.peak[i] * (h2 as f64 - 2.0)) as i32 - 2;
            for dx in 0..(slot as i32 - 1).max(1) {
                cv.px(x0 + dx, pk, c.theme.bright());
            }
        }
    }
}

pub struct Snake {
    lw: i32,
    lh: i32,
    body: VecDeque<(i32, i32)>,
    food: (i32, i32),
    acc: f64,
    rate: f64,
    dead: f64,
}

impl Snake {
    pub fn new(c: &mut Ctx) -> Self {
        let mut s = Snake {
            lw: (c.w / 2).max(6) as i32,
            lh: c.h.max(6) as i32,
            body: VecDeque::new(),
            food: (0, 0),
            acc: 0.0,
            rate: c.opts.f("rate", 22.0),
            dead: 0.0,
        };
        s.reset(&mut c.rng);
        s
    }
    fn reset(&mut self, rng: &mut Rng) {
        self.body.clear();
        let (x, y) = (self.lw / 2, self.lh / 2);
        for i in 0..3 {
            self.body.push_back((x - i, y));
        }
        self.dead = 0.0;
        self.place_food(rng);
    }
    fn place_food(&mut self, rng: &mut Rng) {
        for _ in 0..500 {
            let f = (rng.int(0, self.lw), rng.int(0, self.lh));
            if !self.body.contains(&f) {
                self.food = f;
                return;
            }
        }
    }
    fn step(&mut self, rng: &mut Rng) {
        let (lw, lh) = (self.lw, self.lh);
        let head = self.body[0];
        let n = (lw * lh) as usize;
        let mut blocked = vec![false; n];
        let len = self.body.len();
        for (i, b) in self.body.iter().enumerate() {
            if i + 1 < len {
                blocked[(b.1 * lw + b.0) as usize] = true;
            }
        }
        let dirs = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        let wrap = |x: i32, y: i32| ((x + lw) % lw, (y + lh) % lh);
        let mut prev = vec![-1i32; n];
        let mut q = VecDeque::new();
        prev[(head.1 * lw + head.0) as usize] = -2;
        q.push_back(head);
        let mut found = false;
        while let Some((x, y)) = q.pop_front() {
            if (x, y) == self.food {
                found = true;
                break;
            }
            for (dx, dy) in dirs {
                let (nx, ny) = wrap(x + dx, y + dy);
                let ni = (ny * lw + nx) as usize;
                if !blocked[ni] && prev[ni] == -1 {
                    prev[ni] = y * lw + x;
                    q.push_back((nx, ny));
                }
            }
        }
        let next = if found {
            let mut cur = (self.food.1 * lw + self.food.0) as i32;
            let hi = head.1 * lw + head.0;
            while prev[cur as usize] != hi {
                cur = prev[cur as usize];
            }
            Some((cur % lw, cur / lw))
        } else {
            let mut opts: Vec<(i32, i32)> = dirs
                .iter()
                .map(|&(dx, dy)| wrap(head.0 + dx, head.1 + dy))
                .filter(|&(x, y)| !blocked[(y * lw + x) as usize])
                .collect();
            if opts.is_empty() { None } else { Some(opts.swap_remove(rng.below(opts.len()))) }
        };
        match next {
            Some(p) => {
                self.body.push_front(p);
                if p == self.food {
                    self.place_food(rng);
                } else {
                    self.body.pop_back();
                }
                if self.body.len() as i32 > lw * lh * 2 / 3 {
                    self.dead = 0.01;
                }
            }
            None => self.dead = 1.0,
        }
    }
}

impl Effect for Snake {
    fn update(&mut self, c: &mut Ctx) {
        if self.dead > 0.0 {
            self.dead -= c.dt;
            if self.dead <= 0.0 {
                self.reset(&mut c.rng);
            }
            return;
        }
        self.acc += c.dt * self.rate;
        let mut n = 0;
        while self.acc >= 1.0 && n < 10 {
            self.acc -= 1.0;
            n += 1;
            self.step(&mut c.rng);
            if self.dead > 0.0 {
                break;
            }
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        let ox = (c.w as i32 - self.lw * 2) / 2;
        let len = self.body.len().max(1) as f64;
        for (i, &(x, y)) in self.body.iter().enumerate() {
            let col = if self.dead > 0.0 { c.theme.grad(0.25) } else { c.theme.grad(1.0 - 0.75 * i as f64 / len) };
            cv.put(ox + x * 2, y, '\u{2588}', col);
            cv.put(ox + x * 2 + 1, y, '\u{2588}', col);
        }
        let pulse = 0.6 + 0.4 * (c.t * 8.0).sin();
        let fc = scale(c.theme.bright(), pulse);
        cv.put(ox + self.food.0 * 2, self.food.1, '\u{25c6}', fc);
        cv.put(ox + self.food.0 * 2 + 1, self.food.1, '\u{25c6}', fc);
    }
}

pub struct Lightning {
    glow: Glow,
    next: f64,
    flash: f64,
    rate: f64,
}

impl Lightning {
    pub fn new(c: &mut Ctx) -> Self {
        Lightning { glow: Glow::new(c.w, c.ph()), next: 0.3, flash: 0.0, rate: c.opts.f("rate", 1.0) }
    }
    fn bolt(&mut self, mut x: f64, mut y: f64, mut ang: f64, depth: u32, col: Rgb, rng: &mut Rng) {
        let h2 = self.glow.h as f64;
        let mut steps = 0;
        while y < h2 && steps < 400 {
            steps += 1;
            let seg = rng.range(1.0, 3.0);
            let (nx, ny) = (x + ang.sin() * seg, y + ang.cos() * seg);
            self.glow.line(x as i32, y as i32, nx as i32, ny as i32, col, 1.0);
            self.glow.line(x as i32 + 1, y as i32, nx as i32 + 1, ny as i32, col, 0.6);
            x = nx;
            y = ny;
            ang = (ang + rng.range(-0.45, 0.45)).clamp(-1.0, 1.0);
            if depth < 3 && rng.chance(0.035) {
                let b = ang + rng.range(-1.0, 1.0);
                self.bolt(x, y, b, depth + 1, scale(col, 0.7), rng);
            }
            if depth > 0 && rng.chance(0.02) {
                break;
            }
        }
    }
}

impl Effect for Lightning {
    fn update(&mut self, c: &mut Ctx) {
        self.glow.decay((-c.dt * 2.0).exp() as f32);
        self.flash = (self.flash - c.dt * 5.0).max(0.0);
        self.next -= c.dt;
        if self.next <= 0.0 {
            self.next = c.rng.range(0.8, 3.5) / self.rate.max(0.05);
            let x = c.rng.range(c.w as f64 * 0.1, c.w as f64 * 0.9);
            let col = c.theme.bright();
            self.bolt(x, 0.0, c.rng.range(-0.3, 0.3), 0, col, &mut c.rng);
            self.flash = 1.0;
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        if self.flash > 0.0 {
            cv.fill_bg(lerp(c.theme.bg, c.theme.grad(0.4), self.flash * 0.28));
        }
        self.glow.draw(cv);
    }
}

pub struct Terrain {
    speed: f64,
}

impl Terrain {
    pub fn new(c: &mut Ctx) -> Self {
        Terrain { speed: c.opts.f("drive", 0.5) }
    }
}

impl Effect for Terrain {
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        let (w, h2) = (c.w as i32, c.ph() as i32);
        let hz = h2 * 11 / 20;
        let cx = w as f64 / 2.0;
        for y in 0..hz {
            let k = (y as f64 / hz as f64).powf(2.0);
            let col = lerp(c.theme.bg, c.theme.grad(0.35), k * 0.8);
            for x in 0..w {
                cv.px(x, y, col);
            }
        }
        let (sr, sy) = (hz as f64 * 0.55, hz as f64 * 0.7);
        for y in (sy - sr) as i32..hz {
            let rel = (y as f64 - (sy - sr)) / (2.0 * sr);
            let band = ((y as f64 * 0.5 - c.t * 2.0).rem_euclid(3.0 + rel * 3.0)) < 0.6 + rel * 1.4;
            if rel > 0.45 && band {
                continue;
            }
            let half = (sr * sr - (y as f64 - sy).powi(2)).max(0.0).sqrt();
            let col = lerp(c.theme.grad(0.95), c.theme.grad(0.6), rel.clamp(0.0, 1.0));
            for x in (cx - half) as i32..(cx + half) as i32 {
                cv.px(x, y, col);
            }
        }
        for x in 0..w {
            let xf = x as f64;
            let ridge = hz as f64 - ((xf * 0.07 + 2.0).sin() * 0.5 + (xf * 0.19).sin() * 0.25 + (xf * 0.43).sin() * 0.1 + 0.5).abs() * hz as f64 * 0.28;
            let edge = (xf - cx).abs() / cx;
            let ridge = hz as f64 - (hz as f64 - ridge) * (0.25 + edge * 0.9);
            for y in ridge as i32..hz {
                cv.px(x, y, if y == ridge as i32 { c.theme.grad(0.7) } else { scale(c.theme.bg, 1.3) });
            }
        }
        for y in hz..h2 {
            let k = (y - hz) as f64 / (h2 - hz) as f64;
            let col = lerp(scale(c.theme.bg, 1.2), c.theme.grad(0.18), (1.0 - k) * 0.7);
            for x in 0..w {
                cv.px(x, y, col);
            }
        }
        let n = 9;
        let mut last_y = -9;
        let mut ys: Vec<(f64, f64)> = (0..n)
            .map(|k| {
                let z = ((k as f64 + c.t * self.speed * 1.5).rem_euclid(n as f64)) / n as f64;
                (hz as f64 + (h2 - hz) as f64 * z * z, z)
            })
            .collect();
        ys.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        for (y, z) in ys {
            if y as i32 - last_y < 2 {
                continue;
            }
            last_y = y as i32;
            cv.line(0, y as i32, w - 1, y as i32, c.theme.grad(0.45 + 0.5 * z));
        }
        let vl = 18;
        for i in -vl..=vl {
            let xb = cx + i as f64 * (w as f64 / 14.0);
            cv.line((cx + i as f64 * 0.8) as i32, hz, xb as i32, h2 - 1, c.theme.grad(0.55));
        }
    }
}

struct Fly {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    ph: f64,
    f: f64,
    col: Rgb,
}

pub struct Fireflies {
    f: Vec<Fly>,
    glow: Glow,
}

impl Fireflies {
    pub fn new(c: &mut Ctx) -> Self {
        let n = c.opts.i("count", ((c.w * c.h) as f64 / 40.0) as i64).clamp(5, 300) as usize;
        let f = (0..n)
            .map(|_| Fly {
                x: c.rng.range(0.0, c.w as f64),
                y: c.rng.range(0.0, c.ph() as f64),
                vx: 0.0,
                vy: 0.0,
                ph: c.rng.range(0.0, 6.28),
                f: c.rng.range(0.4, 1.4),
                col: c.theme.grad(c.rng.range(0.5, 1.0)),
            })
            .collect();
        Fireflies { f, glow: Glow::new(c.w, c.ph()) }
    }
}

impl Effect for Fireflies {
    fn update(&mut self, c: &mut Ctx) {
        self.glow.decay((-c.dt * 5.0).exp() as f32);
        let (w, h) = (c.w as f64, c.ph() as f64);
        for f in &mut self.f {
            f.vx = (f.vx + c.rng.range(-6.0, 6.0) * c.dt) * 0.98;
            f.vy = (f.vy + c.rng.range(-6.0, 6.0) * c.dt) * 0.98;
            f.x = (f.x + f.vx * c.dt).rem_euclid(w);
            f.y = (f.y + f.vy * c.dt).rem_euclid(h);
            let b = ((c.t * f.f + f.ph).sin() * 0.5 + 0.5).powi(3);
            if b > 0.05 {
                for (dx, dy, k) in [(0, 0, 1.0), (1, 0, 0.5), (-1, 0, 0.5), (0, 1, 0.5), (0, -1, 0.5)] {
                    self.glow.add(f.x as i32 + dx, f.y as i32 + dy, f.col, (b * k) as f32);
                }
            }
        }
    }
    fn draw(&mut self, cv: &mut Canvas, _c: &Ctx) {
        self.glow.draw(cv);
    }
}
