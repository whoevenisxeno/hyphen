use std::collections::HashMap;
use std::sync::OnceLock;
use std::fmt::Write as _;
use std::io::Write;

pub type Rgb = (u8, u8, u8);

pub fn lerp(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * t).round() as u8;
    (f(a.0, b.0), f(a.1, b.1), f(a.2, b.2))
}

pub fn scale(c: Rgb, k: f64) -> Rgb {
    let f = |x: u8| ((x as f64) * k).clamp(0.0, 255.0) as u8;
    (f(c.0), f(c.1), f(c.2))
}

pub fn parse_hex(s: &str) -> Option<Rgb> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    let p = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).ok();
    Some((p(0)?, p(2)?, p(4)?))
}

pub fn tri(t: f64) -> f64 {
    let f = t.rem_euclid(1.0);
    if f < 0.5 { f * 2.0 } else { 2.0 - f * 2.0 }
}

pub fn hash2(x: i64, y: i64) -> u32 {
    let mut h = (x as u64).wrapping_mul(0x9E3779B97F4A7C15) ^ (y as u64).wrapping_mul(0xC2B2AE3D27D4EB4F);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58476D1CE4E5B9);
    h ^= h >> 32;
    h as u32
}

#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1)
    }
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    pub fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
    pub fn int(&mut self, a: i32, b: i32) -> i32 {
        if b <= a {
            return a;
        }
        a + (self.next() % (b - a) as u64) as i32
    }
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { (self.next() % n as u64) as usize }
    }
    pub fn chance(&mut self, p: f64) -> bool {
        self.f() < p
    }
}

#[derive(Clone)]
pub struct Theme {
    pub name: String,
    pub bg: Rgb,
    pub stops: Vec<Rgb>,
}

impl Theme {
    pub fn grad(&self, t: f64) -> Rgb {
        let n = self.stops.len();
        if n == 1 {
            return self.stops[0];
        }
        let t = t.clamp(0.0, 1.0) * (n - 1) as f64;
        let i = (t.floor() as usize).min(n - 2);
        lerp(self.stops[i], self.stops[i + 1], t - i as f64)
    }
    pub fn accent(&self) -> Rgb {
        self.grad(0.8)
    }
    pub fn bright(&self) -> Rgb {
        self.grad(1.0)
    }
}

const THEMES: &[(&str, &str, &[&str])] = &[
    ("hyphen", "000000", &["12002b", "3b1d8f", "7c4dff", "d946ef", "ff5fb0", "ffe6f4"]),
    ("matrix", "000000", &["001a05", "00561a", "00c040", "6dff8a", "d8ffe0"]),
    ("amber", "0a0500", &["3a1c00", "8a4a00", "e08800", "ffc040", "fff0c0"]),
    ("ice", "000812", &["0a2a4a", "1a6a9a", "4ac0e8", "a8f0ff", "ffffff"]),
    ("sunset", "0d0415", &["3a0a4a", "a01c6a", "f0503a", "ffa040", "ffe080"]),
    ("vapor", "0b0618", &["2a0f5a", "7a2ad0", "e03ac0", "40d0f0", "f0f0ff"]),
    ("dracula", "282a36", &["44475a", "6272a4", "bd93f9", "ff79c6", "f8f8f2"]),
    ("nord", "2e3440", &["3b4252", "5e81ac", "81a1c1", "88c0d0", "eceff4"]),
    ("gruvbox", "1d2021", &["504945", "b16286", "d79921", "fabd2f", "ebdbb2"]),
    ("rose", "191724", &["26233a", "524f67", "c4a7e7", "ebbcba", "f6c177"]),
    ("catppuccin", "1e1e2e", &["313244", "89b4fa", "cba6f7", "f5c2e7", "f9e2af"]),
    ("mono", "000000", &["1a1a1a", "555555", "999999", "dddddd", "ffffff"]),
    ("fire", "050000", &["300000", "900000", "e04000", "ffb000", "ffffd0"]),
    ("ocean", "00060f", &["002040", "005a8a", "00a0b0", "60e0d0", "e0fff8"]),
    ("forest", "050a05", &["0f2a10", "1f5a1a", "4a8a2a", "a0c050", "e8e8a0"]),
    ("cyber", "05010f", &["1a0a40", "ff00a0", "00f0ff", "f0ff00", "ffffff"]),
    ("rainbow", "000000", &["ff0040", "ff9000", "f0f000", "00e060", "00a0ff", "a040ff"]),
    ("aurora", "020912", &["0a3a2a", "10a070", "40f0a0", "8060f0", "e040c0"]),
    ("xeno", "000000", &["2d0057", "5b2d9e", "a855f7", "ff2d9b", "ffe0f0"]),
    ("sakura", "120810", &["3a1a28", "a04a68", "f0a0b8", "ffd8e0", "fff4f4"]),
];

pub fn builtin_themes() -> Vec<Theme> {
    THEMES
        .iter()
        .map(|(n, bg, st)| Theme {
            name: n.to_string(),
            bg: parse_hex(bg).unwrap(),
            stops: st.iter().map(|s| parse_hex(s).unwrap()).collect(),
        })
        .collect()
}

pub fn default_theme_for(effect: &str) -> &'static str {
    match effect {
        "matrix" => "matrix",
        "fire" | "fireworks" => "fire",
        "aurora" => "aurora",
        "waves" => "ocean",
        "rain" | "snow" | "stars" => "ice",
        "bonsai" => "sakura",
        "clock" | "cube" | "tunnel" | "plasma" => "vapor",
        "pipes" | "boids" | "dna" => "cyber",
        "radar" => "matrix",
        "lava" => "sunset",
        "ripple" => "ocean",
        "sand" => "amber",
        "life" => "nord",
        "donut" => "sunset",
        "maze" => "gruvbox",
        "spiro" => "rainbow",
        "mandel" => "rose",
        "badapple" => "mono",
        _ => "matrix",
    }
}

#[derive(Clone, Default)]
pub struct Opts {
    pub table: toml::Table,
    pub over: HashMap<String, String>,
}

impl Opts {
    pub fn raw(&self, k: &str) -> Option<String> {
        if let Some(v) = self.over.get(k) {
            return Some(v.clone());
        }
        self.table.get(k).map(|v| match v {
            toml::Value::String(s) => s.clone(),
            toml::Value::Array(a) => a
                .iter()
                .map(|x| match x {
                    toml::Value::String(s) => s.clone(),
                    o => o.to_string(),
                })
                .collect::<Vec<_>>()
                .join(","),
            o => o.to_string(),
        })
    }
    pub fn f(&self, k: &str, d: f64) -> f64 {
        self.raw(k).and_then(|s| s.trim().parse().ok()).unwrap_or(d)
    }
    pub fn i(&self, k: &str, d: i64) -> i64 {
        self.raw(k)
            .and_then(|s| s.trim().parse::<f64>().ok())
            .map(|v| v as i64)
            .unwrap_or(d)
    }
    pub fn b(&self, k: &str, d: bool) -> bool {
        match self.raw(k) {
            Some(s) => matches!(s.trim().to_lowercase().as_str(), "true" | "1" | "yes" | "on"),
            None => d,
        }
    }
    pub fn s(&self, k: &str, d: &str) -> String {
        self.raw(k).unwrap_or_else(|| d.to_string())
    }
    pub fn list(&self, k: &str) -> Vec<String> {
        self.raw(k)
            .map(|s| s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect())
            .unwrap_or_default()
    }
}

pub struct Ctx {
    pub w: usize,
    pub h: usize,
    pub dt: f64,
    pub t: f64,
    pub rng: Rng,
    pub theme: Theme,
    pub opts: Opts,
}

impl Ctx {
    pub fn ph(&self) -> usize {
        self.h * 2
    }
}

pub trait Effect {
    fn update(&mut self, _c: &mut Ctx) {}
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx);
}

#[derive(Clone, Copy, PartialEq)]
pub struct Cell {
    pub ch: char,
    pub fg: Rgb,
    pub bg: Rgb,
}

pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub bg: Rgb,
    pub cells: Vec<Cell>,
}

pub fn bres(mut x0: i32, mut y0: i32, x1: i32, y1: i32, mut f: impl FnMut(i32, i32)) {
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let mut guard = 0;
    loop {
        f(x0, y0);
        if (x0 == x1 && y0 == y1) || guard > 20000 {
            break;
        }
        guard += 1;
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
}

impl Canvas {
    pub fn new(w: usize, h: usize, bg: Rgb) -> Self {
        Canvas { w, h, bg, cells: vec![Cell { ch: ' ', fg: bg, bg }; w * h] }
    }
    pub fn clear(&mut self) {
        let bg = self.bg;
        for c in &mut self.cells {
            *c = Cell { ch: ' ', fg: bg, bg };
        }
    }
    pub fn put(&mut self, x: i32, y: i32, ch: char, fg: Rgb) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            let c = &mut self.cells[y as usize * self.w + x as usize];
            c.ch = ch;
            c.fg = fg;
        }
    }
    pub fn put_bg(&mut self, x: i32, y: i32, bg: Rgb) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.cells[y as usize * self.w + x as usize].bg = bg;
        }
    }
    pub fn text(&mut self, x: i32, y: i32, s: &str, fg: Rgb) {
        for (i, ch) in s.chars().enumerate() {
            self.put(x + i as i32, y, ch, fg);
        }
    }
    pub fn fill_bg(&mut self, bg: Rgb) {
        for c in &mut self.cells {
            c.bg = bg;
            if c.ch == ' ' {
                c.fg = bg;
            }
        }
    }
    pub fn px(&mut self, x: i32, y: i32, c: Rgb) {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h * 2 {
            return;
        }
        let cell = &mut self.cells[(y as usize / 2) * self.w + x as usize];
        cell.ch = '\u{2580}';
        if y % 2 == 0 {
            cell.fg = c;
        } else {
            cell.bg = c;
        }
    }
    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: Rgb) {
        bres(x0, y0, x1, y1, |x, y| self.px(x, y, c));
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, bg: Rgb) {
        for yy in y..y + h {
            for xx in x..x + w {
                if xx >= 0 && yy >= 0 && (xx as usize) < self.w && (yy as usize) < self.h {
                    self.cells[yy as usize * self.w + xx as usize] = Cell { ch: ' ', fg: bg, bg };
                }
            }
        }
    }
    pub fn dim_fg(&mut self, k: f64) {
        for c in &mut self.cells {
            c.fg = scale(c.fg, k);
        }
    }
    pub fn dim(&mut self, k: f64) {
        for c in &mut self.cells {
            c.fg = scale(c.fg, k);
            c.bg = scale(c.bg, k);
        }
    }
}

pub struct Glow {
    pub w: usize,
    pub h: usize,
    pub buf: Vec<[f32; 3]>,
}

impl Glow {
    pub fn new(w: usize, h2: usize) -> Self {
        Glow { w, h: h2, buf: vec![[0.0; 3]; w * h2] }
    }
    pub fn decay(&mut self, k: f32) {
        for p in &mut self.buf {
            p[0] *= k;
            p[1] *= k;
            p[2] *= k;
        }
    }
    pub fn add(&mut self, x: i32, y: i32, c: Rgb, amt: f32) {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return;
        }
        let p = &mut self.buf[y as usize * self.w + x as usize];
        p[0] = p[0].max(c.0 as f32 * amt);
        p[1] = p[1].max(c.1 as f32 * amt);
        p[2] = p[2].max(c.2 as f32 * amt);
    }
    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: Rgb, amt: f32) {
        bres(x0, y0, x1, y1, |x, y| self.add(x, y, c, amt));
    }
    pub fn draw(&self, cv: &mut Canvas) {
        for y in 0..self.h {
            for x in 0..self.w {
                let p = self.buf[y * self.w + x];
                if p[0] + p[1] + p[2] > 9.0 {
                    cv.px(x as i32, y as i32, (p[0] as u8, p[1] as u8, p[2] as u8));
                }
            }
        }
    }
}

#[repr(C)]
struct Tm {
    sec: i32,
    min: i32,
    hour: i32,
    mday: i32,
    mon: i32,
    year: i32,
    wday: i32,
    yday: i32,
    isdst: i32,
    gmtoff: i64,
    zone: *const u8,
}

unsafe extern "C" {
    fn localtime_r(t: *const i64, out: *mut Tm) -> *mut Tm;
}

pub struct Now {
    pub h: u32,
    pub m: u32,
    pub s: u32,
    pub mday: u32,
    pub mon: u32,
    pub year: i32,
    pub wday: u32,
    pub frac: f64,
}

pub fn now() -> Now {
    let d = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let secs = d.as_secs() as i64;
    let mut tm = Tm { sec: 0, min: 0, hour: 0, mday: 1, mon: 0, year: 70, wday: 0, yday: 0, isdst: 0, gmtoff: 0, zone: std::ptr::null() };
    unsafe {
        localtime_r(&secs, &mut tm);
    }
    Now {
        h: tm.hour as u32,
        m: tm.min as u32,
        s: tm.sec as u32,
        mday: tm.mday as u32,
        mon: tm.mon as u32,
        year: tm.year + 1900,
        wday: tm.wday as u32,
        frac: d.subsec_nanos() as f64 / 1e9,
    }
}

pub const DAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
pub const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December",
];

#[derive(Clone, Copy, PartialEq)]
struct RCell {
    ch: char,
    fg: Rgb,
    bg: Option<Rgb>,
}

pub struct Renderer {
    prev: Vec<RCell>,
    pw: usize,
    ph: usize,
    out: String,
    pub color256: bool,
    pub transparent: bool,
}

fn to256(c: Rgb) -> u8 {
    let (r, g, b) = c;
    if r == g && g == b {
        return if r < 8 { 16 } else if r > 248 { 231 } else { 232 + ((r as u16 - 8) * 24 / 247) as u8 };
    }
    let q = |x: u8| ((x as f32 / 255.0) * 5.0).round() as u8;
    16 + 36 * q(r) + 6 * q(g) + q(b)
}

fn near(a: Rgb, b: Rgb) -> bool {
    (a.0 as i32 - b.0 as i32).abs() + (a.1 as i32 - b.1 as i32).abs() + (a.2 as i32 - b.2 as i32).abs() <= 10
}

impl Renderer {
    pub fn new(color256: bool) -> Self {
        Renderer { prev: vec![], pw: 0, ph: 0, out: String::new(), color256, transparent: false }
    }
    pub fn invalidate(&mut self) {
        self.prev.clear();
    }
    fn conv(&self, c: Cell, t: Rgb) -> RCell {
        if !self.transparent {
            return RCell { ch: c.ch, fg: c.fg, bg: Some(c.bg) };
        }
        let (fg_t, bg_t) = (near(c.fg, t), near(c.bg, t));
        if c.ch == '\u{2580}' {
            return match (fg_t, bg_t) {
                (true, true) => RCell { ch: ' ', fg: t, bg: None },
                (true, false) => RCell { ch: '\u{2584}', fg: c.bg, bg: None },
                (false, true) => RCell { ch: '\u{2580}', fg: c.fg, bg: None },
                _ => RCell { ch: c.ch, fg: c.fg, bg: Some(c.bg) },
            };
        }
        RCell { ch: c.ch, fg: c.fg, bg: if bg_t { None } else { Some(c.bg) } }
    }
    pub fn render(&mut self, cv: &Canvas, o: &mut impl Write) -> std::io::Result<()> {
        let force = self.prev.len() != cv.cells.len() || self.pw != cv.w || self.ph != cv.h;
        self.out.clear();
        if force {
            self.prev = vec![RCell { ch: '\0', fg: (0, 0, 0), bg: Some((1, 1, 1)) }; cv.cells.len()];
            self.pw = cv.w;
            self.ph = cv.h;
            self.out.push_str("\x1b[0m\x1b[2J");
        }
        let mut cur: (usize, usize) = (usize::MAX, usize::MAX);
        let mut lfg: Option<Rgb> = None;
        let mut lbg: Option<Option<Rgb>> = None;
        for y in 0..cv.h {
            for x in 0..cv.w {
                let i = y * cv.w + x;
                let c = self.conv(cv.cells[i], cv.bg);
                if c == self.prev[i] {
                    continue;
                }
                self.prev[i] = c;
                if cur != (x, y) {
                    let _ = write!(self.out, "\x1b[{};{}H", y + 1, x + 1);
                }
                if lfg != Some(c.fg) {
                    if self.color256 {
                        let _ = write!(self.out, "\x1b[38;5;{}m", to256(c.fg));
                    } else {
                        let _ = write!(self.out, "\x1b[38;2;{};{};{}m", c.fg.0, c.fg.1, c.fg.2);
                    }
                    lfg = Some(c.fg);
                }
                if lbg != Some(c.bg) {
                    match c.bg {
                        None => self.out.push_str("\x1b[49m"),
                        Some(b) if self.color256 => {
                            let _ = write!(self.out, "\x1b[48;5;{}m", to256(b));
                        }
                        Some(b) => {
                            let _ = write!(self.out, "\x1b[48;2;{};{};{}m", b.0, b.1, b.2);
                        }
                    }
                    lbg = Some(c.bg);
                }
                self.out.push(c.ch);
                cur = if x + 1 >= cv.w { (usize::MAX, usize::MAX) } else { (x + 1, y) };
            }
        }
        if !self.out.is_empty() {
            self.out.push_str("\x1b[0m");
            o.write_all(self.out.as_bytes())?;
        }
        o.flush()
    }
}

#[repr(C)]
struct PollFd {
    fd: i32,
    events: i16,
    revents: i16,
}

unsafe extern "C" {
    fn poll(fds: *mut PollFd, n: u64, timeout: i32) -> i32;
    fn read(fd: i32, buf: *mut u8, n: usize) -> isize;
    fn isatty(fd: i32) -> i32;
}

struct TermPal {
    fg: Option<Rgb>,
    bg: Option<Rgb>,
    ansi: [Option<Rgb>; 16],
}

fn parse_rgb(s: &str) -> Option<Rgb> {
    let body = s.strip_prefix("rgb:")?;
    let mut it = body.split('/').map(|h| {
        let h: String = h.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
        if h.is_empty() || h.len() > 4 {
            return None;
        }
        let v = u32::from_str_radix(&h, 16).ok()?;
        let max = (1u32 << (4 * h.len())) - 1;
        Some((v * 255 / max) as u8)
    });
    Some((it.next()??, it.next()??, it.next()??))
}

fn query_palette() -> Option<TermPal> {
    use std::io::Write;
    if unsafe { isatty(0) } == 0 || unsafe { isatty(1) } == 0 {
        return None;
    }
    let was_raw = crossterm::terminal::is_raw_mode_enabled().unwrap_or(false);
    if !was_raw {
        crossterm::terminal::enable_raw_mode().ok()?;
    }
    let mut q = String::from("\x1b]10;?\x1b\\\x1b]11;?\x1b\\");
    for i in 0..16 {
        q.push_str(&format!("\x1b]4;{};?\x1b\\", i));
    }
    q.push_str("\x1b[c");
    let mut out = std::io::stdout();
    let _ = out.write_all(q.as_bytes());
    let _ = out.flush();
    let mut buf: Vec<u8> = vec![];
    let start = std::time::Instant::now();
    loop {
        let left = 400i64 - start.elapsed().as_millis() as i64;
        if left <= 0 {
            break;
        }
        let mut pfd = PollFd { fd: 0, events: 1, revents: 0 };
        if unsafe { poll(&mut pfd, 1, left as i32) } <= 0 {
            break;
        }
        let mut chunk = [0u8; 1024];
        let n = unsafe { read(0, chunk.as_mut_ptr(), chunk.len()) };
        if n <= 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n as usize]);
        if let Some(i) = buf.windows(3).rposition(|w| w == b"\x1b[?") {
            if buf[i..].contains(&b'c') {
                break;
            }
        }
    }
    if !was_raw {
        let _ = crossterm::terminal::disable_raw_mode();
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let mut pal = TermPal { fg: None, bg: None, ansi: [None; 16] };
    for part in text.split('\x1b') {
        let Some(rest) = part.strip_prefix(']') else { continue };
        let rest = rest.trim_end_matches(|c| c == '\x07' || c == '\\');
        let fields: Vec<&str> = rest.split(';').collect();
        match fields.as_slice() {
            ["10", c] => pal.fg = parse_rgb(c),
            ["11", c] => pal.bg = parse_rgb(c),
            ["4", i, c] => {
                if let Ok(i) = i.parse::<usize>() {
                    if i < 16 {
                        pal.ansi[i] = parse_rgb(c);
                    }
                }
            }
            _ => {}
        }
    }
    if (1..7).any(|i| pal.ansi[i].is_some()) { Some(pal) } else { None }
}

fn lum(c: Rgb) -> f64 {
    0.2126 * c.0 as f64 + 0.7152 * c.1 as f64 + 0.0722 * c.2 as f64
}

pub fn terminal_theme() -> Option<Theme> {
    static CACHE: OnceLock<Option<Theme>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            let p = query_palette()?;
            let bg = p.bg.or(p.ansi[0]).unwrap_or((0, 0, 0));
            let fg = p.fg.or(p.ansi[7]).unwrap_or((230, 230, 230));
            let mut cs: Vec<Rgb> = (1..7).filter_map(|i| p.ansi[i]).collect();
            cs.sort_by(|a, b| lum(*a).partial_cmp(&lum(*b)).unwrap());
            let mut stops = vec![lerp(bg, cs[0], 0.4)];
            stops.extend(cs);
            stops.push(fg);
            Some(Theme { name: "terminal".into(), bg, stops })
        })
        .clone()
}
