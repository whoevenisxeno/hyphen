use crate::core::*;

const GLYPHS: [[&str; 5]; 10] = [
    ["###", "# #", "# #", "# #", "###"],
    ["## ", " # ", " # ", " # ", "###"],
    ["###", "  #", "###", "#  ", "###"],
    ["###", "  #", "###", "  #", "###"],
    ["# #", "# #", "###", "  #", "  #"],
    ["###", "#  ", "###", "  #", "###"],
    ["###", "#  ", "###", "# #", "###"],
    ["###", "  #", "  #", "  #", "  #"],
    ["###", "# #", "###", "# #", "###"],
    ["###", "# #", "###", "  #", "###"],
];
const COLON: [&str; 5] = [" ", "#", " ", "#", " "];

pub struct Clock {
    mode: String,
    seconds: bool,
    h12: bool,
    date: bool,
    scale: usize,
    cycle: bool,
    blink: bool,
    ch: char,
}

impl Clock {
    pub fn new(c: &mut Ctx) -> Self {
        Clock {
            mode: c.opts.s("mode", "digital"),
            seconds: c.opts.b("seconds", true),
            h12: c.opts.b("12h", false),
            date: c.opts.b("date", true),
            scale: c.opts.i("scale", 2).max(1) as usize,
            cycle: c.opts.b("cycle", true),
            blink: c.opts.b("blink", true),
            ch: c.opts.s("char", "\u{2588}").chars().next().unwrap_or('#'),
        }
    }

    fn digital(&self, cv: &mut Canvas, c: &Ctx, n: &Now) {
        let mut h = n.h;
        if self.h12 {
            h = if h % 12 == 0 { 12 } else { h % 12 };
        }
        let mut text = format!("{:02}:{:02}", h, n.m);
        let mut secs = self.seconds;
        let width = |t: &str, sc: usize| -> usize {
            t.chars().map(|ch| if ch == ':' { 1 * 2 * sc } else { 3 * 2 * sc }).sum::<usize>() + t.chars().count().saturating_sub(1) * sc
        };
        if secs {
            text = format!("{}:{:02}", text, n.s);
        }
        let mut sc = self.scale;
        while sc > 1 && width(&text, sc) > c.w.saturating_sub(2) {
            sc -= 1;
        }
        if secs && width(&text, sc) > c.w.saturating_sub(2) {
            secs = false;
            text = format!("{:02}:{:02}", h, n.m);
        }
        let _ = secs;
        let total = width(&text, sc);
        let height = 5 * sc;
        let ox = (c.w as i32 - total as i32) / 2;
        let oy = (c.h as i32 - height as i32) / 2 - if self.date { 1 } else { 0 };
        let show_colon = !self.blink || n.frac < 0.5;
        let mut x = ox;
        for ch in text.chars() {
            let (pat, gw): (Vec<&str>, usize) = if ch == ':' {
                (COLON.to_vec(), 1)
            } else {
                (GLYPHS[ch as usize - '0' as usize].to_vec(), 3)
            };
            for (gy, row) in pat.iter().enumerate() {
                for (gx, p) in row.chars().enumerate() {
                    if p != '#' || (ch == ':' && !show_colon) {
                        continue;
                    }
                    for yy in 0..sc {
                        for xx in 0..2 * sc {
                            let (px, py) = (x + (gx * 2 * sc + xx) as i32, oy + (gy * sc + yy) as i32);
                            let k = if self.cycle { tri((px - ox) as f64 / total.max(1) as f64 * 0.8 + c.t * 0.12) } else { 0.75 };
                            cv.put(px, py, self.ch, c.theme.grad(0.35 + 0.65 * k));
                        }
                    }
                }
            }
            x += (gw * 2 * sc + sc) as i32;
        }
        if self.date {
            let d = format!("{}, {} {} {}", DAYS[n.wday as usize % 7], n.mday, MONTHS[n.mon as usize % 12], n.year);
            let dx = (c.w as i32 - d.chars().count() as i32) / 2;
            cv.text(dx, oy + height as i32 + 1, &d, c.theme.grad(0.5));
        }
    }

    fn analog(&self, cv: &mut Canvas, c: &Ctx, n: &Now) {
        let (cx, cy) = (c.w as f64 / 2.0, c.ph() as f64 / 2.0);
        let r = (cx / 1.0).min(cy) - 2.0;
        for i in 0..720 {
            let a = i as f64 / 720.0 * std::f64::consts::TAU;
            cv.px((cx + a.cos() * r) as i32, (cy + a.sin() * r) as i32, c.theme.grad(0.35));
        }
        for i in 0..60 {
            let a = i as f64 / 60.0 * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2;
            let major = i % 5 == 0;
            let r0 = r * if major { 0.86 } else { 0.93 };
            cv.line(
                (cx + a.cos() * r0) as i32,
                (cy + a.sin() * r0) as i32,
                (cx + a.cos() * r * 0.98) as i32,
                (cy + a.sin() * r * 0.98) as i32,
                if major { c.theme.grad(0.9) } else { c.theme.grad(0.4) },
            );
        }
        let s = n.s as f64 + n.frac;
        let m = n.m as f64 + s / 60.0;
        let h = (n.h % 12) as f64 + m / 60.0;
        let hand = |cv: &mut Canvas, frac: f64, len: f64, col: Rgb, thick: bool| {
            let a = frac * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2;
            let (x1, y1) = ((cx + a.cos() * r * len) as i32, (cy + a.sin() * r * len) as i32);
            cv.line(cx as i32, cy as i32, x1, y1, col);
            if thick {
                cv.line(cx as i32 + 1, cy as i32, x1 + 1, y1, col);
                cv.line(cx as i32, cy as i32 + 1, x1, y1 + 1, col);
            }
        };
        hand(cv, h / 12.0, 0.5, c.theme.grad(0.8), true);
        hand(cv, m / 60.0, 0.78, c.theme.grad(0.95), true);
        if self.seconds {
            hand(cv, s / 60.0, 0.88, c.theme.grad(0.6), false);
        }
    }

    fn binary(&self, cv: &mut Canvas, c: &Ctx, n: &Now) {
        let digits = [n.h / 10, n.h % 10, n.m / 10, n.m % 10, n.s / 10, n.s % 10];
        let bits = [2, 4, 3, 4, 3, 4];
        let cols = if self.seconds { 6 } else { 4 };
        let sp = 4i32;
        let ox = (c.w as i32 - (cols as i32 * sp - 2)) / 2;
        let oy = (c.h as i32 - 7) / 2;
        for i in 0..cols {
            for b in 0..4usize {
                let bit = 3 - b;
                if bit >= bits[i] {
                    continue;
                }
                let on = digits[i] >> bit & 1 == 1;
                let (ch, col) = if on { ('\u{25cf}', c.theme.grad(0.6 + 0.4 * tri(c.t * 0.3 + i as f64 * 0.1))) } else { ('\u{25cb}', c.theme.grad(0.2)) };
                cv.put(ox + i as i32 * sp, oy + b as i32 * 2, ch, col);
            }
            cv.text(ox + i as i32 * sp, oy + 7, &digits[i].to_string(), c.theme.grad(0.4));
        }
    }
}

impl Effect for Clock {
    fn draw(&mut self, cv: &mut Canvas, c: &Ctx) {
        let n = now();
        match self.mode.as_str() {
            "analog" => self.analog(cv, c, &n),
            "binary" => self.binary(cv, c, &n),
            _ => self.digital(cv, c, &n),
        }
    }
}
