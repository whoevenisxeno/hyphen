use crate::core::*;
use std::collections::VecDeque;

pub struct Life {
    cells: Vec<u16>,
    ghost: Vec<f32>,
    w: usize,
    h: usize,
    acc: f64,
    rate: f64,
    birth: u16,
    survive: u16,
    density: f64,
    max_gens: u32,
    gens: u32,
    hist: VecDeque<u64>,
    stale: u32,
}

fn parse_rule(s: &str) -> (u16, u16) {
    let (mut b, mut sv) = (0u16, 0u16);
    let mut target = 0;
    for ch in s.chars() {
        match ch {
            'B' | 'b' => target = 1,
            'S' | 's' => target = 2,
            d if d.is_ascii_digit() => {
                let bit = 1u16 << (d as u8 - b'0');
                if target == 1 {
                    b |= bit
                } else {
                    sv |= bit
                }
            }
            _ => {}
        }
    }
    (b, sv)
}

impl Life {
    pub fn new(c: &mut Ctx) -> Self {
        let (birth, survive) = parse_rule(&c.opts.s("rule", "B3/S23"));
        let mut l = Life {
            cells: vec![],
            ghost: vec![],
            w: c.w,
            h: c.ph(),
            acc: 0.0,
            rate: c.opts.f("rate", 14.0),
            birth,
            survive,
            density: c.opts.f("density", 0.25),
            max_gens: c.opts.i("max_generations", 700) as u32,
            gens: 0,
            hist: VecDeque::new(),
            stale: 0,
        };
        l.seed(&mut c.rng);
        l
    }
    fn seed(&mut self, rng: &mut Rng) {
        self.cells = (0..self.w * self.h).map(|_| u16::from(rng.chance(self.density))).collect();
        self.ghost = vec![0.0; self.w * self.h];
        self.gens = 0;
        self.stale = 0;
        self.hist.clear();
    }
    fn step(&mut self, rng: &mut Rng) {
        let (w, h) = (self.w, self.h);
        let mut next = vec![0u16; w * h];
        let mut pop = 0u64;
        let mut hash = 1469598103934665603u64;
        for y in 0..h {
            let (ym, yp) = ((y + h - 1) % h, (y + 1) % h);
            for x in 0..w {
                let (xm, xp) = ((x + w - 1) % w, (x + 1) % w);
                let n = [(xm, ym), (x, ym), (xp, ym), (xm, y), (xp, y), (xm, yp), (x, yp), (xp, yp)]
                    .iter()
                    .filter(|&&(a, b)| self.cells[b * w + a] > 0)
                    .count();
                let i = y * w + x;
                let alive = self.cells[i] > 0;
                let live = if alive { self.survive >> n & 1 == 1 } else { self.birth >> n & 1 == 1 };
                if live {
                    next[i] = if alive { self.cells[i].saturating_add(1) } else { 1 };
                    pop += 1;
                    hash = (hash ^ i as u64).wrapping_mul(1099511628211);
                } else if alive {
                    self.ghost[i] = 1.0;
                }
            }
        }
        self.cells = next;
        self.gens += 1;
        if self.hist.contains(&hash) {
            self.stale += 1;
        } else {
            self.stale = 0;
        }
        self.hist.push_back(hash);
        if self.hist.len() > 14 {
            self.hist.pop_front();
        }
        if pop == 0 || self.stale > 30 || self.gens > self.max_gens {
            self.seed(rng);
        }
    }
}

impl Effect for Life {
    fn update(&mut self, c: &mut Ctx) {
        self.acc += c.dt;
        let step = 1.0 / self.rate.max(0.5);
        let mut n = 0;
        while self.acc >= step && n < 4 {
            self.acc -= step;
            self.step(&mut c.rng);
            n += 1;
        }
        for g in &mut self.ghost {
            *g = (*g - c.dt as f32 * 1.2).max(0.0);
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        for y in 0..self.h {
            for x in 0..self.w {
                let i = y * self.w + x;
                let a = self.cells[i];
                if a > 0 {
                    let k = 1.0 - (a as f64 / 40.0).min(1.0) * 0.55;
                    cv.px(x as i32, y as i32, c.theme.grad(k));
                } else if self.ghost[i] > 0.04 {
                    cv.px(x as i32, y as i32, lerp(c.theme.bg, c.theme.grad(0.3), self.ghost[i] as f64 * 0.7));
                }
            }
        }
    }
}

pub struct Sand {
    grid: Vec<u8>,
    w: usize,
    h: usize,
    acc: f64,
    pal: Vec<Rgb>,
    draining: bool,
    count: usize,
    flow: usize,
}

impl Sand {
    pub fn new(c: &mut Ctx) -> Self {
        let n = 24;
        Sand {
            grid: vec![0; c.w * c.ph()],
            w: c.w,
            h: c.ph(),
            acc: 0.0,
            pal: (0..n).map(|i| c.theme.grad(0.25 + 0.75 * i as f64 / (n - 1) as f64)).collect(),
            draining: false,
            count: 0,
            flow: c.opts.i("flow", 3).max(1) as usize,
        }
    }
}

impl Effect for Sand {
    fn update(&mut self, c: &mut Ctx) {
        self.acc += c.dt;
        let step = 1.0 / 60.0;
        let (w, h) = (self.w, self.h);
        let mut tick = 0;
        while self.acc >= step && tick < 3 {
            self.acc -= step;
            tick += 1;
            let ltr = c.rng.chance(0.5);
            for y in (0..h - 1).rev() {
                for xi in 0..w {
                    let x = if ltr { xi } else { w - 1 - xi };
                    let v = self.grid[y * w + x];
                    if v == 0 {
                        continue;
                    }
                    let below = (y + 1) * w + x;
                    if self.grid[below] == 0 {
                        self.grid[below] = v;
                        self.grid[y * w + x] = 0;
                    } else {
                        let dir: i32 = if c.rng.chance(0.5) { 1 } else { -1 };
                        for d in [dir, -dir] {
                            let nx = x as i32 + d;
                            if nx >= 0 && (nx as usize) < w {
                                let t = (y + 1) * w + nx as usize;
                                if self.grid[t] == 0 && self.grid[y * w + nx as usize] == 0 {
                                    self.grid[t] = v;
                                    self.grid[y * w + x] = 0;
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            if !self.draining {
                let ex = (w as f64 / 2.0 + (c.t * 0.7).sin() * w as f64 * 0.35) as i32;
                let idx = 1 + ((c.t * 2.0) as usize % self.pal.len()) as u8;
                for _ in 0..self.flow {
                    let x = (ex + c.rng.int(-1, 2)).clamp(0, w as i32 - 1) as usize;
                    if self.grid[x] == 0 {
                        self.grid[x] = idx;
                    }
                }
            } else {
                for _ in 0..(w / 3).max(2) {
                    let x = c.rng.below(w);
                    self.grid[(h - 1) * w + x] = 0;
                }
            }
        }
        self.count = self.grid.iter().filter(|&&v| v != 0).count();
        if !self.draining && self.grid[..w * 3].iter().any(|&v| v != 0) && self.count > w * h / 3 {
            self.draining = true;
        }
        if self.draining && self.count < w * h / 12 {
            self.draining = false;
        }
    }
    fn draw(&mut self, cv: &mut Canvas, _c: &Ctx) {
        for y in 0..self.h {
            for x in 0..self.w {
                let v = self.grid[y * self.w + x];
                if v != 0 {
                    let j = (hash2(x as i64, y as i64) % 7) as f64 / 7.0;
                    cv.px(x as i32, y as i32, scale(self.pal[(v as usize - 1) % self.pal.len()], 0.82 + 0.25 * j));
                }
            }
        }
    }
}

#[derive(PartialEq)]
enum MazeState {
    Gen,
    Solve,
    Trace,
    Hold(f64),
}

pub struct Maze {
    lw: usize,
    lh: usize,
    wall: Vec<bool>,
    stack: Vec<(usize, usize)>,
    dist: Vec<i32>,
    parent: Vec<usize>,
    queue: VecDeque<usize>,
    path: Vec<usize>,
    on_path: Vec<bool>,
    traced: usize,
    state: MazeState,
    acc: f64,
    rate: f64,
    max_d: i32,
}

impl Maze {
    pub fn new(c: &mut Ctx) -> Self {
        let mut lw = c.w / 2;
        if lw % 2 == 0 {
            lw -= 1;
        }
        let mut lh = c.h;
        if lh % 2 == 0 {
            lh -= 1;
        }
        let (lw, lh) = (lw.max(5), lh.max(5));
        let mut m = Maze {
            lw,
            lh,
            wall: vec![],
            stack: vec![],
            dist: vec![],
            parent: vec![],
            queue: VecDeque::new(),
            path: vec![],
            on_path: vec![],
            traced: 0,
            state: MazeState::Gen,
            acc: 0.0,
            rate: c.opts.f("rate", 120.0),
            max_d: 1,
        };
        m.reset();
        m
    }
    fn reset(&mut self) {
        let n = self.lw * self.lh;
        self.wall = vec![true; n];
        self.dist = vec![-1; n];
        self.parent = vec![usize::MAX; n];
        self.on_path = vec![false; n];
        self.queue.clear();
        self.path.clear();
        self.traced = 0;
        self.wall[self.lw + 1] = false;
        self.stack = vec![(1, 1)];
        self.state = MazeState::Gen;
        self.max_d = 1;
    }
    fn gen_step(&mut self, rng: &mut Rng) {
        let Some(&(x, y)) = self.stack.last() else {
            self.dist[self.lw + 1] = 0;
            self.queue.push_back(self.lw + 1);
            self.state = MazeState::Solve;
            return;
        };
        let mut opts = vec![];
        for (dx, dy) in [(0i32, -2i32), (2, 0), (0, 2), (-2, 0)] {
            let (nx, ny) = (x as i32 + dx, y as i32 + dy);
            if nx > 0 && ny > 0 && (nx as usize) < self.lw - 1 && (ny as usize) < self.lh - 1 && self.wall[ny as usize * self.lw + nx as usize] {
                opts.push((nx as usize, ny as usize));
            }
        }
        if opts.is_empty() {
            self.stack.pop();
        } else {
            let (nx, ny) = opts[rng.below(opts.len())];
            self.wall[((y + ny) / 2) * self.lw + (x + nx) / 2] = false;
            self.wall[ny * self.lw + nx] = false;
            self.stack.push((nx, ny));
        }
    }
    fn solve_step(&mut self) {
        let goal = (self.lh - 2) * self.lw + self.lw - 2;
        let Some(cur) = self.queue.pop_front() else {
            self.state = MazeState::Hold(2.0);
            return;
        };
        if cur == goal {
            let mut p = cur;
            while p != usize::MAX {
                self.path.push(p);
                p = self.parent[p];
            }
            self.path.reverse();
            self.state = MazeState::Trace;
            return;
        }
        let (x, y) = (cur % self.lw, cur / self.lw);
        for (dx, dy) in [(0i32, -1i32), (1, 0), (0, 1), (-1, 0)] {
            let (nx, ny) = (x as i32 + dx, y as i32 + dy);
            if nx < 0 || ny < 0 || nx as usize >= self.lw || ny as usize >= self.lh {
                continue;
            }
            let ni = ny as usize * self.lw + nx as usize;
            if !self.wall[ni] && self.dist[ni] < 0 {
                self.dist[ni] = self.dist[cur] + 1;
                self.max_d = self.max_d.max(self.dist[ni]);
                self.parent[ni] = cur;
                self.queue.push_back(ni);
            }
        }
    }
}

impl Effect for Maze {
    fn update(&mut self, c: &mut Ctx) {
        if let MazeState::Hold(t) = self.state {
            let t = t - c.dt;
            if t <= 0.0 {
                self.reset();
            } else {
                self.state = MazeState::Hold(t);
            }
            return;
        }
        self.acc += c.dt * self.rate;
        let mut n = 0;
        while self.acc >= 1.0 && n < 2000 {
            self.acc -= 1.0;
            n += 1;
            match self.state {
                MazeState::Gen => self.gen_step(&mut c.rng),
                MazeState::Solve => {
                    self.solve_step();
                    self.solve_step();
                }
                MazeState::Trace => {
                    if let Some(&p) = self.path.get(self.traced) {
                        self.on_path[p] = true;
                        self.traced += 1;
                    } else {
                        self.state = MazeState::Hold(3.0);
                    }
                }
                MazeState::Hold(_) => {}
            }
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        let ox = (c.w as i32 - self.lw as i32 * 2) / 2;
        let oy = (c.h as i32 - self.lh as i32) / 2;
        let wall = c.theme.grad(0.4);
        let head = self.stack.last().copied();
        for y in 0..self.lh {
            for x in 0..self.lw {
                let i = y * self.lw + x;
                let col = if self.wall[i] {
                    Some(wall)
                } else if self.on_path[i] {
                    Some(c.theme.bright())
                } else if self.dist[i] >= 0 {
                    Some(scale(c.theme.grad(0.45 + 0.5 * (self.dist[i] as f64 / self.max_d as f64)), 0.55))
                } else if self.state == MazeState::Gen && !self.wall[i] {
                    Some(scale(c.theme.grad(0.7), 0.25))
                } else {
                    None
                };
                if let Some(col) = col {
                    cv.put(ox + x as i32 * 2, oy + y as i32, '\u{2588}', col);
                    cv.put(ox + x as i32 * 2 + 1, oy + y as i32, '\u{2588}', col);
                }
            }
        }
        if let Some((hx, hy)) = head {
            for k in 0..2 {
                cv.put(ox + hx as i32 * 2 + k, oy + hy as i32, '\u{2588}', c.theme.bright());
            }
        }
    }
}

struct Boid {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
}

pub struct Boids {
    b: Vec<Boid>,
    glow: Glow,
    w: f64,
    h: f64,
    trails: bool,
    glyph: String,
    sep: f64,
    ali: f64,
    coh: f64,
    maxv: f64,
}

impl Boids {
    pub fn new(c: &mut Ctx) -> Self {
        let n = c.opts.i("count", (((c.w * c.h) as f64 / 55.0) as i64).clamp(10, 140)) as usize;
        let (w, h) = (c.w as f64, c.ph() as f64);
        let b = (0..n)
            .map(|_| {
                let a = c.rng.range(0.0, 6.28);
                Boid { x: c.rng.range(0.0, w), y: c.rng.range(0.0, h), vx: a.cos() * 10.0, vy: a.sin() * 10.0 }
            })
            .collect();
        Boids {
            b,
            glow: Glow::new(c.w, c.ph()),
            w,
            h,
            trails: c.opts.b("trails", true),
            glyph: c.opts.s("glyph", "arrows"),
            sep: c.opts.f("separation", 1.6),
            ali: c.opts.f("alignment", 1.0),
            coh: c.opts.f("cohesion", 0.8),
            maxv: c.opts.f("max_speed", 22.0),
        }
    }
}

impl Effect for Boids {
    fn update(&mut self, c: &mut Ctx) {
        let n = self.b.len();
        let (w, h) = (self.w, self.h);
        let mut acc = vec![(0.0f64, 0.0f64); n];
        for i in 0..n {
            let (mut sx, mut sy, mut ax, mut ay, mut cx, mut cy, mut cnt) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
            for j in 0..n {
                if i == j {
                    continue;
                }
                let mut dx = self.b[j].x - self.b[i].x;
                let mut dy = self.b[j].y - self.b[i].y;
                if dx > w / 2.0 { dx -= w } else if dx < -w / 2.0 { dx += w }
                if dy > h / 2.0 { dy -= h } else if dy < -h / 2.0 { dy += h }
                let d2 = dx * dx + dy * dy;
                if d2 < 196.0 {
                    cnt += 1.0;
                    ax += self.b[j].vx;
                    ay += self.b[j].vy;
                    cx += dx;
                    cy += dy;
                    if d2 < 20.0 {
                        sx -= dx / (d2 + 0.5);
                        sy -= dy / (d2 + 0.5);
                    }
                }
            }
            if cnt > 0.0 {
                acc[i].0 += sx * self.sep * 30.0 + (ax / cnt - self.b[i].vx) * self.ali * 1.2 + cx / cnt * self.coh * 1.2;
                acc[i].1 += sy * self.sep * 30.0 + (ay / cnt - self.b[i].vy) * self.ali * 1.2 + cy / cnt * self.coh * 1.2;
            }
            acc[i].0 += c.rng.range(-3.0, 3.0);
            acc[i].1 += c.rng.range(-3.0, 3.0);
        }
        self.glow.decay((-c.dt * 2.2).exp() as f32);
        for (i, b) in self.b.iter_mut().enumerate() {
            b.vx += acc[i].0 * c.dt;
            b.vy += acc[i].1 * c.dt;
            let sp = (b.vx * b.vx + b.vy * b.vy).sqrt().max(0.001);
            let s = sp.clamp(self.maxv * 0.4, self.maxv);
            b.vx *= s / sp;
            b.vy *= s / sp;
            b.x = (b.x + b.vx * c.dt).rem_euclid(w);
            b.y = (b.y + b.vy * c.dt).rem_euclid(h);
            if self.trails {
                let hue = b.vy.atan2(b.vx).rem_euclid(6.2832) / 6.2832;
                self.glow.add(b.x as i32, b.y as i32, c.theme.grad(tri(hue)), 0.8);
            }
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        if self.trails {
            self.glow.draw(cv);
        }
        const ARROWS: [char; 8] = ['\u{2192}', '\u{2198}', '\u{2193}', '\u{2199}', '\u{2190}', '\u{2196}', '\u{2191}', '\u{2197}'];
        for b in &self.b {
            let a = b.vy.atan2(b.vx).rem_euclid(6.2832);
            let k = ((a / 6.2832 * 8.0).round() as usize) % 8;
            let ch = match self.glyph.as_str() {
                "dots" => '\u{25cf}',
                "blocks" => '\u{25a0}',
                _ => ARROWS[k],
            };
            cv.put(b.x as i32, (b.y / 2.0) as i32, ch, c.theme.grad(0.35 + 0.65 * tri(a / 6.2832)));
        }
    }
}

struct Pipe {
    x: i32,
    y: i32,
    d: usize,
    col: Rgb,
    left: u32,
}

pub struct Pipes {
    grid: Vec<Option<(char, Rgb, f64)>>,
    pipes: Vec<Pipe>,
    w: i32,
    h: i32,
    set: [char; 6],
    turn: f64,
    acc: f64,
    rate: f64,
    fade: f64,
    life: u32,
    drawn: usize,
    t: f64,
}

const DX: [i32; 4] = [0, 1, 0, -1];
const DY: [i32; 4] = [-1, 0, 1, 0];

impl Pipes {
    pub fn new(c: &mut Ctx) -> Self {
        let set: [char; 6] = match c.opts.s("style", "light").as_str() {
            "rounded" => ['\u{2500}', '\u{2502}', '\u{256d}', '\u{256e}', '\u{2570}', '\u{256f}'],
            "heavy" => ['\u{2501}', '\u{2503}', '\u{250f}', '\u{2513}', '\u{2517}', '\u{251b}'],
            "double" => ['\u{2550}', '\u{2551}', '\u{2554}', '\u{2557}', '\u{255a}', '\u{255d}'],
            "ascii" => ['-', '|', '+', '+', '+', '+'],
            "dots" => ['\u{2022}'; 6],
            _ => ['\u{2500}', '\u{2502}', '\u{250c}', '\u{2510}', '\u{2514}', '\u{2518}'],
        };
        let n = c.opts.i("count", 5).max(1) as usize;
        let mut p = Pipes {
            grid: vec![None; c.w * c.h],
            pipes: vec![],
            w: c.w as i32,
            h: c.h as i32,
            set,
            turn: c.opts.f("turn", 0.15),
            acc: 0.0,
            rate: c.opts.f("rate", 40.0),
            fade: c.opts.f("fade", 0.0),
            life: c.opts.i("length", 200) as u32,
            drawn: 0,
            t: 0.0,
        };
        for _ in 0..n {
            let pp = p.spawn(c);
            p.pipes.push(pp);
        }
        p
    }
    fn spawn(&self, c: &mut Ctx) -> Pipe {
        Pipe {
            x: c.rng.int(0, self.w),
            y: c.rng.int(0, self.h),
            d: c.rng.below(4),
            col: c.theme.grad(c.rng.range(0.3, 1.0)),
            left: self.life / 2 + c.rng.int(0, self.life as i32) as u32,
        }
    }
}

impl Effect for Pipes {
    fn update(&mut self, c: &mut Ctx) {
        self.t += c.dt;
        self.acc += c.dt * self.rate;
        let mut n = 0;
        while self.acc >= 1.0 && n < 400 {
            self.acc -= 1.0;
            n += 1;
            for i in 0..self.pipes.len() {
                let (d, nd) = {
                    let p = &self.pipes[i];
                    let nd = if c.rng.chance(self.turn) {
                        if c.rng.chance(0.5) { (p.d + 1) % 4 } else { (p.d + 3) % 4 }
                    } else {
                        p.d
                    };
                    (p.d, nd)
                };
                let ch = if d == nd {
                    if d % 2 == 0 { self.set[1] } else { self.set[0] }
                } else {
                    match (d, nd) {
                        (0, 1) | (3, 2) => self.set[2],
                        (0, 3) | (1, 2) => self.set[3],
                        (2, 1) | (3, 0) => self.set[4],
                        _ => self.set[5],
                    }
                };
                let (x, y, col) = (self.pipes[i].x, self.pipes[i].y, self.pipes[i].col);
                self.grid[(y * self.w + x) as usize] = Some((ch, col, self.t));
                self.drawn += 1;
                let p = &mut self.pipes[i];
                p.d = nd;
                p.x = (p.x + DX[nd]).rem_euclid(self.w);
                p.y = (p.y + DY[nd]).rem_euclid(self.h);
                p.left = p.left.saturating_sub(1);
                if p.left == 0 {
                    let np = self.spawn(c);
                    self.pipes[i] = np;
                }
            }
        }
        if self.fade <= 0.0 && self.drawn > (self.w * self.h) as usize * 3 {
            self.grid.iter_mut().for_each(|g| *g = None);
            self.drawn = 0;
        }
    }
    fn draw(&mut self, cv: &mut Canvas, _c: &Ctx) {
        for y in 0..self.h {
            for x in 0..self.w {
                if let Some((ch, col, born)) = self.grid[(y * self.w + x) as usize] {
                    let k = if self.fade > 0.0 { (-(self.t - born) / self.fade).exp() } else { 1.0 };
                    if k > 0.03 {
                        cv.put(x, y, ch, scale(col, k));
                    }
                }
            }
        }
        for p in &self.pipes {
            cv.put(p.x, p.y, '\u{25cf}', (255, 255, 255));
        }
    }
}

struct Tip {
    x: i32,
    y: i32,
    life: i32,
    kind: u8,
    dir: i32,
    since: i32,
}

struct Falling {
    x: f64,
    y: f64,
    v: f64,
    ph: f64,
    ch: char,
    col: Rgb,
}

pub struct Bonsai {
    grid: Vec<Option<(char, Rgb)>>,
    tips: Vec<Tip>,
    fall: Vec<Falling>,
    w: i32,
    h: i32,
    acc: f64,
    rate: f64,
    hold: f64,
    wait: f64,
    looping: bool,
    leaf_chars: Vec<char>,
    leaf_lo: f64,
    life: f64,
    branchy: f64,
    done: bool,
}

impl Bonsai {
    pub fn new(c: &mut Ctx) -> Self {
        let mut b = Bonsai {
            grid: vec![None; c.w * c.h],
            tips: vec![],
            fall: vec![],
            w: c.w as i32,
            h: c.h as i32,
            acc: 0.0,
            rate: c.opts.f("rate", 28.0),
            hold: c.opts.f("hold", 10.0),
            wait: 0.0,
            looping: c.opts.b("loop", true),
            leaf_chars: c.opts.s("leaves", "&*@%o").chars().collect(),
            leaf_lo: c.opts.f("leaf_color", 0.35),
            life: c.opts.f("size", 1.0),
            branchy: c.opts.f("branchiness", 1.0),
            done: false,
        };
        b.reset(c);
        b
    }
    fn set(&mut self, x: i32, y: i32, ch: char, col: Rgb) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.grid[(y * self.w + x) as usize] = Some((ch, col));
        }
    }
    fn reset(&mut self, c: &mut Ctx) {
        self.grid.iter_mut().for_each(|g| *g = None);
        self.tips.clear();
        self.fall.clear();
        self.done = false;
        self.wait = 0.0;
        let (w, h) = (self.w, self.h);
        let pot = (200, 110, 75);
        let pw = 15.min(w - 2).max(5);
        let x0 = w / 2 - pw / 2;
        self.set(x0, h - 2, '\u{250c}', pot);
        self.set(x0 + pw - 1, h - 2, '\u{2510}', pot);
        for i in 1..pw - 1 {
            self.set(x0 + i, h - 2, '\u{2500}', pot);
            self.set(x0 + i, h - 3, '~', (90, 70, 50));
        }
        self.set(x0 + 1, h - 1, '\u{2514}', pot);
        self.set(x0 + pw - 2, h - 1, '\u{2518}', pot);
        for i in 2..pw - 2 {
            self.set(x0 + i, h - 1, '\u{2500}', pot);
        }
        let life = ((h as f64) * 0.5 * self.life) as i32 + c.rng.int(-2, 3);
        self.tips.push(Tip { x: w / 2, y: h - 3, life: life.max(6), kind: 0, dir: 0, since: 0 });
    }
    fn leaves(&mut self, x: i32, y: i32, rng: &mut Rng, theme: &Theme, r: i32) {
        for dy in -r + 1..=r - 1 {
            for dx in -r - 1..=r + 1 {
                let d = ((dx as f64 / 2.0).powi(2) + (dy as f64).powi(2)).sqrt();
                if d < r as f64 && rng.chance(0.85 - d * 0.18) {
                    let (lx, ly) = (x + dx, y + dy);
                    if lx >= 0 && ly >= 0 && lx < self.w && ly < self.h - 3 {
                        let cell = self.grid[(ly * self.w + lx) as usize];
                        if cell.map_or(true, |(ch, _)| self.leaf_chars.contains(&ch)) {
                            let ch = self.leaf_chars[rng.below(self.leaf_chars.len())];
                            self.set(lx, ly, ch, theme.grad(rng.range(self.leaf_lo, 1.0)));
                        }
                    }
                }
            }
        }
    }
    fn grow(&mut self, c: &mut Ctx) {
        let mut spawn: Vec<Tip> = vec![];
        let mut tips = std::mem::take(&mut self.tips);
        for t in &mut tips {
            if t.life <= 0 {
                continue;
            }
            let (dx, dy) = if t.kind == 0 {
                let r = c.rng.f();
                (if r < 0.1 { -1 } else if r < 0.2 { 1 } else { 0 }, -1)
            } else {
                let r = c.rng.f();
                (t.dir, if r < 0.42 { -1 } else if r < 0.52 && t.life < 6 { 1 } else { 0 })
            };
            let ch = match (dx, dy) {
                (0, _) => '|',
                (_, 0) => '~',
                (1, -1) | (-1, 1) => '/',
                _ => '\\',
            };
            let wood = if t.kind == 0 { (126, 84, 48) } else if t.kind == 1 { (150, 104, 62) } else { (172, 128, 80) };
            let j = 0.9 + 0.2 * c.rng.f();
            self.set(t.x, t.y, ch, scale(wood, j));
            t.x += dx;
            t.y += dy;
            t.life -= 1;
            t.since += 1;
            if t.x < 1 || t.x >= self.w - 1 || t.y < 1 {
                t.life = 0;
            }
            if t.kind >= 1 && c.rng.chance(0.5) {
                self.leaves(t.x, t.y, &mut c.rng, &c.theme, 2);
            }
            let lim = if t.kind == 0 { 4 } else { 5 };
            if t.life > 5 && t.since >= lim && t.kind < 2 && c.rng.chance(0.4 * self.branchy) {
                t.since = 0;
                let dir = if t.kind == 0 { if c.rng.chance(0.5) { 1 } else { -1 } } else { t.dir };
                let life = if t.kind == 0 { c.rng.int(t.life / 3 + 4, t.life / 2 + 9) } else { c.rng.int(3, t.life / 2 + 4) };
                spawn.push(Tip { x: t.x, y: t.y, life, kind: t.kind + 1, dir, since: 0 });
                if t.kind == 0 && c.rng.chance(0.3 * self.branchy) {
                    spawn.push(Tip { x: t.x, y: t.y, life: life / 2 + 2, kind: 1, dir: -dir, since: 0 });
                }
            }
            if t.life <= 0 {
                let r = if t.kind == 0 { 5 } else { 4 };
                self.leaves(t.x, t.y, &mut c.rng, &c.theme, r);
            }
        }
        tips.retain(|t| t.life > 0);
        tips.extend(spawn);
        self.tips = tips;
    }
}

impl Effect for Bonsai {
    fn update(&mut self, c: &mut Ctx) {
        if !self.done {
            self.acc += c.dt * self.rate;
            let mut n = 0;
            while self.acc >= 1.0 && n < 200 {
                self.acc -= 1.0;
                n += 1;
                self.grow(c);
                if self.tips.is_empty() {
                    self.done = true;
                    break;
                }
            }
        } else {
            self.wait += c.dt;
            if c.rng.chance(c.dt * 6.0) {
                let leaves: Vec<usize> =
                    (0..self.grid.len()).filter(|&i| self.grid[i].map_or(false, |(ch, _)| self.leaf_chars.contains(&ch))).collect();
                if !leaves.is_empty() {
                    let i = leaves[c.rng.below(leaves.len())];
                    let (ch, col) = self.grid[i].unwrap();
                    if c.rng.chance(0.5) {
                        self.grid[i] = None;
                    }
                    self.fall.push(Falling {
                        x: (i as i32 % self.w) as f64,
                        y: (i as i32 / self.w) as f64,
                        v: c.rng.range(1.5, 3.5),
                        ph: c.rng.range(0.0, 6.0),
                        ch,
                        col,
                    });
                }
            }
            if self.looping && self.wait > self.hold {
                self.reset(c);
            }
        }
        for f in &mut self.fall {
            f.y += f.v * c.dt;
            f.x += (c.t * 1.5 + f.ph).sin() * 1.5 * c.dt;
        }
        let h = self.h as f64;
        self.fall.retain(|f| f.y < h - 3.0);
    }
    fn draw(&mut self, cv: &mut Canvas, _c: &Ctx) {
        for y in 0..self.h {
            for x in 0..self.w {
                if let Some((ch, col)) = self.grid[(y * self.w + x) as usize] {
                    cv.put(x, y, ch, col);
                }
            }
        }
        for f in &self.fall {
            cv.put(f.x as i32, f.y as i32, f.ch, f.col);
        }
    }
}
