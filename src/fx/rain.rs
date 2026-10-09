use crate::core::*;

struct Drop {
    x: usize,
    y: f64,
    spd: f64,
    len: usize,
}

pub struct Matrix {
    drops: Vec<Drop>,
    grid: Vec<char>,
    chars: Vec<char>,
    w: usize,
    h: usize,
    density: f64,
    glitch: f64,
    minlen: usize,
    maxlen: usize,
    minspd: f64,
    maxspd: f64,
}

impl Matrix {
    pub fn new(c: &mut Ctx) -> Self {
        let set = c.opts.s("charset", "katakana");
        let chars: Vec<char> = match set.as_str() {
            "binary" => "01".chars().collect(),
            "hex" => "0123456789ABCDEF".chars().collect(),
            "digits" => "0123456789".chars().collect(),
            "ascii" => (33u8..127).map(|b| b as char).collect(),
            "braille" => (0x2801u32..0x2900).filter_map(char::from_u32).collect(),
            "runes" => (0x16A0u32..0x16F0).filter_map(char::from_u32).collect(),
            "custom" => {
                let t = c.opts.s("text", "98k");
                if t.is_empty() { vec!['#'] } else { t.chars().collect() }
            }
            _ => {
                let mut v: Vec<char> = (0xFF66u32..0xFF9E).filter_map(char::from_u32).collect();
                v.extend("0123456789:.=*+-<>".chars());
                v
            }
        };
        let (w, h) = (c.w, c.h);
        let mut m = Matrix {
            drops: vec![],
            grid: (0..w * h).map(|_| chars[c.rng.below(chars.len())]).collect(),
            chars,
            w,
            h,
            density: c.opts.f("density", 1.0),
            glitch: c.opts.f("glitch", 0.02),
            minlen: c.opts.i("min_length", 6).max(2) as usize,
            maxlen: c.opts.i("max_length", (h as i64).max(10)).max(3) as usize,
            minspd: c.opts.f("min_speed", 8.0),
            maxspd: c.opts.f("max_speed", 26.0),
        };
        if m.maxlen < m.minlen {
            m.maxlen = m.minlen;
        }
        let target = m.target();
        for _ in 0..target {
            m.spawn(&mut c.rng, true);
        }
        m
    }
    fn target(&self) -> usize {
        (self.w as f64 * self.density * 0.9) as usize
    }
    fn spawn(&mut self, rng: &mut Rng, anywhere: bool) {
        let len = rng.int(self.minlen as i32, self.maxlen as i32 + 1) as usize;
        let y = if anywhere { rng.range(-(len as f64), self.h as f64) } else { -(len as f64) * rng.f() };
        self.drops.push(Drop { x: rng.below(self.w.max(1)), y, spd: rng.range(self.minspd, self.maxspd), len });
    }
}

impl Effect for Matrix {
    fn update(&mut self, c: &mut Ctx) {
        let dt = c.dt;
        let (w, h) = (self.w, self.h);
        for d in &mut self.drops {
            let before = d.y as i32;
            d.y += d.spd * dt;
            let after = d.y as i32;
            if after != before && after >= 0 && (after as usize) < h {
                self.grid[after as usize * w + d.x] = self.chars[c.rng.below(self.chars.len())];
            }
        }
        self.drops.retain(|d| d.y - d.len as f64 <= h as f64);
        let target = self.target();
        let mut guard = 0;
        while self.drops.len() < target && guard < 8 {
            self.spawn(&mut c.rng, false);
            guard += 1;
        }
        let n = (w * h) as f64 * self.glitch * dt;
        let n = n as usize + usize::from(c.rng.chance(n.fract()));
        for _ in 0..n {
            let i = c.rng.below(w * h);
            self.grid[i] = self.chars[c.rng.below(self.chars.len())];
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        for d in &self.drops {
            let hy = d.y as i32;
            for i in 0..d.len {
                let y = hy - i as i32;
                if y < 0 || y >= self.h as i32 {
                    continue;
                }
                let col = if i == 0 {
                    c.theme.bright()
                } else {
                    let t = 1.0 - i as f64 / d.len as f64;
                    c.theme.grad(0.05 + t.powf(1.3) * 0.8)
                };
                cv.put(d.x as i32, y, self.grid[y as usize * self.w + d.x], col);
            }
        }
    }
}

struct Dr {
    x: f64,
    y: f64,
    v: f64,
}

pub struct Rain {
    drops: Vec<Dr>,
    splash: Vec<(f64, f64)>,
    flash: f64,
    next_bolt: f64,
    wind: f64,
    lightning: bool,
    w: usize,
    h: usize,
}

impl Rain {
    pub fn new(c: &mut Ctx) -> Self {
        let density = c.opts.f("density", 1.0);
        let n = ((c.w * c.h) as f64 * 0.05 * density) as usize;
        let drops = (0..n)
            .map(|_| Dr { x: c.rng.range(0.0, c.w as f64), y: c.rng.range(0.0, c.h as f64), v: c.rng.range(18.0, 40.0) })
            .collect();
        Rain {
            drops,
            splash: vec![],
            flash: 0.0,
            next_bolt: c.rng.range(3.0, 9.0),
            wind: c.opts.f("wind", 0.0),
            lightning: c.opts.b("lightning", true),
            w: c.w,
            h: c.h,
        }
    }
}

impl Effect for Rain {
    fn update(&mut self, c: &mut Ctx) {
        let dt = c.dt;
        let (w, h) = (self.w as f64, self.h as f64);
        for d in &mut self.drops {
            d.y += d.v * dt;
            d.x += self.wind * d.v * 0.05 * dt;
            if d.x < 0.0 {
                d.x += w;
            }
            if d.x >= w {
                d.x -= w;
            }
            if d.y >= h - 1.0 {
                if c.rng.chance(0.5) {
                    self.splash.push((d.x, 0.0));
                }
                d.y = -c.rng.range(0.0, h * 0.5);
                d.x = c.rng.range(0.0, w);
                d.v = c.rng.range(18.0, 40.0);
            }
        }
        for s in &mut self.splash {
            s.1 += dt;
        }
        self.splash.retain(|s| s.1 < 0.4);
        if self.lightning {
            self.next_bolt -= dt;
            if self.next_bolt <= 0.0 {
                self.flash = 1.0;
                self.next_bolt = c.rng.range(5.0, 16.0);
            }
        }
        self.flash = (self.flash - dt * 2.5).max(0.0);
    }
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        if self.flash > 0.0 {
            let k = if (self.flash * 6.0) as i32 % 2 == 0 { self.flash } else { self.flash * 0.4 };
            cv.fill_bg(lerp(c.theme.bg, c.theme.grad(0.45), k * 0.6));
        }
        let ch = if self.wind > 0.5 { '\\' } else if self.wind < -0.5 { '/' } else { '|' };
        for d in &self.drops {
            let t = ((d.v - 18.0) / 22.0).clamp(0.0, 1.0);
            cv.put(d.x as i32, d.y as i32, ch, c.theme.grad(0.35 + t * 0.5));
            if d.v > 32.0 {
                cv.put(d.x as i32, d.y as i32 - 1, ch, c.theme.grad(0.2));
            }
        }
        for s in &self.splash {
            let ch = if s.1 < 0.12 { '.' } else if s.1 < 0.25 { 'o' } else { '\u{b0}' };
            cv.put(s.0 as i32, self.h as i32 - 1, ch, c.theme.grad(0.7 - s.1));
        }
    }
}

struct Flake {
    x: f64,
    y: f64,
    v: f64,
    ph: f64,
    sw: f64,
    ch: char,
}

pub struct Snow {
    flakes: Vec<Flake>,
    pile: Vec<u16>,
    w: usize,
    h: usize,
    wind: f64,
    accumulate: bool,
    pile_max: u16,
    melt: f64,
}

impl Snow {
    pub fn new(c: &mut Ctx) -> Self {
        let density = c.opts.f("density", 1.0);
        let n = ((c.w * c.h) as f64 * 0.02 * density) as usize;
        let glyphs: Vec<char> = c.opts.s("glyphs", "*\u{b7}\u{2022}\u{2744}\u{2745}.").chars().collect();
        let flakes = (0..n)
            .map(|_| Flake {
                x: c.rng.range(0.0, c.w as f64),
                y: c.rng.range(0.0, c.h as f64),
                v: c.rng.range(1.5, 6.0),
                ph: c.rng.range(0.0, 6.28),
                sw: c.rng.range(0.5, 2.0),
                ch: glyphs[c.rng.below(glyphs.len())],
            })
            .collect();
        Snow {
            flakes,
            pile: vec![0; c.w],
            w: c.w,
            h: c.h,
            wind: c.opts.f("wind", 0.0),
            accumulate: c.opts.b("accumulate", true),
            pile_max: (c.h as f64 * c.opts.f("pile_height", 0.2)).max(1.0) as u16,
            melt: 0.0,
        }
    }
}

impl Effect for Snow {
    fn update(&mut self, c: &mut Ctx) {
        let dt = c.dt;
        let w = self.w as f64;
        for f in &mut self.flakes {
            f.y += f.v * dt;
            f.x += ((c.t * f.sw + f.ph).sin() * 2.0 + self.wind) * dt;
            if f.x < 0.0 {
                f.x += w;
            }
            if f.x >= w {
                f.x -= w;
            }
            let col = (f.x as usize).min(self.w - 1);
            let ground = if self.accumulate { self.pile[col] as f64 } else { 0.0 };
            if f.y >= self.h as f64 - ground {
                if self.accumulate && c.rng.chance(0.5) {
                    let mut tgt = col;
                    if col > 0 && self.pile[col - 1] + 1 < self.pile[tgt] {
                        tgt = col - 1;
                    } else if col + 1 < self.w && self.pile[col + 1] + 1 < self.pile[tgt] {
                        tgt = col + 1;
                    }
                    if self.pile[tgt] < self.pile_max {
                        self.pile[tgt] += 1;
                    }
                }
                f.y = -c.rng.range(0.0, 4.0);
                f.x = c.rng.range(0.0, w);
            }
        }
        self.melt += dt;
        if self.melt > 0.35 {
            self.melt = 0.0;
            let i = c.rng.below(self.w);
            if self.pile[i] > 0 && c.rng.chance(0.6) {
                self.pile[i] -= 1;
            }
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        for (x, &p) in self.pile.iter().enumerate() {
            for k in 0..p as i32 {
                let y = self.h as i32 - 1 - k;
                let ch = if k == p as i32 - 1 { '\u{2584}' } else { '\u{2588}' };
                cv.put(x as i32, y, ch, c.theme.grad(0.85 + 0.1 * (hash2(x as i64, k as i64) % 3) as f64 / 3.0));
            }
        }
        for f in &self.flakes {
            let t = (f.v - 1.5) / 4.5;
            cv.put(f.x as i32, f.y as i32, f.ch, c.theme.grad(0.45 + t * 0.55));
        }
    }
}

struct Star {
    x: f64,
    y: f64,
    z: f64,
    pz: f64,
}

pub struct Stars {
    stars: Vec<Star>,
    speed: f64,
    streak: f64,
}

impl Stars {
    pub fn new(c: &mut Ctx) -> Self {
        let n = c.opts.i("count", ((c.w * c.h) as f64 * 0.06) as i64).max(1) as usize;
        let stars = (0..n)
            .map(|_| {
                let z = c.rng.range(0.05, 1.0);
                Star { x: c.rng.range(-1.0, 1.0), y: c.rng.range(-1.0, 1.0), z, pz: z }
            })
            .collect();
        Stars { stars, speed: c.opts.f("warp", 0.35), streak: c.opts.f("streak", 1.0) }
    }
}

impl Effect for Stars {
    fn update(&mut self, c: &mut Ctx) {
        for s in &mut self.stars {
            s.pz = s.z;
            s.z -= self.speed * c.dt;
            if s.z <= 0.02 {
                s.x = c.rng.range(-1.0, 1.0);
                s.y = c.rng.range(-1.0, 1.0);
                s.z = 1.0;
                s.pz = 1.0;
            }
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        let (cx, cy) = (c.w as f64 / 2.0, c.ph() as f64 / 2.0);
        let sc = cy.max(cx * 0.6) * 1.2;
        for s in &self.stars {
            let (x, y) = (cx + s.x / s.z * sc * 0.5, cy + s.y / s.z * sc * 0.5);
            if x < 0.0 || y < 0.0 || x >= c.w as f64 || y >= c.ph() as f64 {
                continue;
            }
            let b = (1.0 - s.z).clamp(0.0, 1.0);
            let col = c.theme.grad(0.15 + b * 0.85);
            if self.streak > 0.0 {
                let pz = s.z + (s.pz - s.z) * self.streak * 3.0;
                let (px, py) = (cx + s.x / pz * sc * 0.5, cy + s.y / pz * sc * 0.5);
                cv.line(px as i32, py as i32, x as i32, y as i32, scale(col, 0.7));
            }
            cv.px(x as i32, y as i32, col);
        }
    }
}

struct Rocket {
    x: f64,
    y: f64,
    vy: f64,
    target: f64,
    color: Rgb,
}

struct Part {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    life: f64,
    max: f64,
    color: Rgb,
}

pub struct Fireworks {
    rockets: Vec<Rocket>,
    parts: Vec<Part>,
    glow: Glow,
    next: f64,
    rate: f64,
    decay: f64,
}

impl Fireworks {
    pub fn new(c: &mut Ctx) -> Self {
        Fireworks {
            rockets: vec![],
            parts: vec![],
            glow: Glow::new(c.w, c.ph()),
            next: 0.2,
            rate: c.opts.f("rate", 1.0),
            decay: c.opts.f("trail", 3.0),
        }
    }
}

impl Effect for Fireworks {
    fn update(&mut self, c: &mut Ctx) {
        let dt = c.dt;
        let (w, h2) = (c.w as f64, c.ph() as f64);
        self.next -= dt;
        if self.next <= 0.0 {
            self.next = c.rng.range(0.4, 1.6) / self.rate.max(0.05);
            let color = c.theme.grad(c.rng.range(0.4, 1.0));
            self.rockets.push(Rocket {
                x: c.rng.range(w * 0.15, w * 0.85),
                y: h2,
                vy: c.rng.range(h2 * 0.9, h2 * 1.3),
                target: c.rng.range(h2 * 0.12, h2 * 0.5),
                color,
            });
        }
        let mut boom: Vec<(f64, f64, Rgb)> = vec![];
        for r in &mut self.rockets {
            r.y -= r.vy * dt * 0.7;
            self.glow.add(r.x as i32, r.y as i32, (255, 240, 200), 0.9);
            if r.y <= r.target {
                boom.push((r.x, r.y, r.color));
            }
        }
        self.rockets.retain(|r| r.y > r.target);
        for (x, y, col) in boom {
            let n = c.rng.int(50, 120);
            let two = c.rng.chance(0.4);
            let col2 = c.theme.grad(c.rng.range(0.3, 1.0));
            let sp = c.rng.range(10.0, 22.0) * (h2 / 60.0).max(0.5);
            let ring = c.rng.chance(0.35);
            for _ in 0..n {
                let a = c.rng.range(0.0, 6.2832);
                let s = if ring { sp } else { sp * c.rng.f().sqrt() };
                let life = c.rng.range(0.8, 1.8);
                self.parts.push(Part {
                    x,
                    y,
                    vx: a.cos() * s,
                    vy: a.sin() * s,
                    life,
                    max: life,
                    color: if two && c.rng.chance(0.5) { col2 } else { col },
                });
            }
        }
        for p in &mut self.parts {
            p.vy += 14.0 * dt;
            p.vx *= 1.0 - 0.9 * dt;
            p.vy *= 1.0 - 0.5 * dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.life -= dt;
            let k = (p.life / p.max).clamp(0.0, 1.0) as f32;
            let mut col = p.color;
            if k > 0.8 {
                col = lerp(col, (255, 255, 255), (k as f64 - 0.8) * 4.0);
            }
            self.glow.add(p.x as i32, p.y as i32, col, k.sqrt());
        }
        self.parts.retain(|p| p.life > 0.0);
        self.glow.decay((-dt * self.decay).exp() as f32);
    }
    fn draw(&mut self, cv: &mut Canvas, _c: &Ctx) {
        self.glow.draw(cv);
    }
}
