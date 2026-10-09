mod config;
mod core;
mod fx;
mod info;

use crate::core::*;
use config::Config;
use crossterm::{cursor, event, execute, terminal};
use std::collections::HashMap;
use std::io::{stdout, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const HELP: &str = "\
hyphen: terminal eye candy. matrix, clock, bonsai, pipes and a pile more.

USAGE
  hyphen [EFFECT] [options]      run one effect (default from config)
  hyphen cycle [EFFECT...]       rotate through effects (all if none given)
  hyphen random                  cycle in random order
  hyphen info [--live]           fastfetch-style system info with themed logo
  hyphen list                    list effects
  hyphen themes                  list themes with swatches
  hyphen config init|path|show   write / locate / print the default config

OPTIONS
  -t, --theme NAME      colour theme (see `hyphen themes`)
  -f, --fps N           frames per second (default 30)
  -s, --speed X         time multiplier (default 1.0)
  -o, --opt KEY=VALUE   effect option, repeatable (e.g. -o charset=binary)
  -e, --every SECS      seconds per effect in cycle mode
  -a, --any-key         screensaver mode: any key quits
      --config PATH     use another config file
      --seed N          fixed random seed
      --truecolor|--256 force colour depth
  -T, --transparent     use the terminal's own background (blur/opacity shows through)
      --logo NAME|PATH  logo for `info`
  -l, --live            animated `info`
      --pick-theme      run the first-run theme picker again
  -h, --help            this help
  -V, --version

KEYS (while running)
  q/Esc quit    n/b next/prev effect    t/T next/prev theme    +/- speed
  p/space pause    r restart    h hud    ? help
";

#[derive(Default)]
struct Args {
    pos: Vec<String>,
    theme: Option<String>,
    fps: Option<f64>,
    speed: Option<f64>,
    opts: HashMap<String, String>,
    every: Option<f64>,
    any_key: bool,
    config: Option<PathBuf>,
    seed: Option<u64>,
    live: bool,
    logo: Option<String>,
    color: Option<bool>,
    force: bool,
    transparent: bool,
    pick: bool,
}

fn parse_args() -> Args {
    let mut a = Args::default();
    let mut it = std::env::args().skip(1);
    let die = |m: String| -> ! {
        eprintln!("hyphen: {}", m);
        std::process::exit(2)
    };
    while let Some(x) = it.next() {
        let mut val = |name: &str| it.next().unwrap_or_else(|| die(format!("{} needs a value", name)));
        match x.as_str() {
            "-h" | "--help" => {
                banner();
                print!("{}", HELP);
                std::process::exit(0)
            }
            "-V" | "--version" => {
                banner();
                println!("hyphen {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0)
            }
            "-t" | "--theme" => a.theme = Some(val("--theme")),
            "-f" | "--fps" => a.fps = val("--fps").parse().ok(),
            "-s" | "--speed" => a.speed = val("--speed").parse().ok(),
            "-e" | "--every" => a.every = val("--every").parse().ok(),
            "-a" | "--any-key" => a.any_key = true,
            "--config" => a.config = Some(PathBuf::from(val("--config"))),
            "--seed" => a.seed = val("--seed").parse().ok(),
            "--logo" => a.logo = Some(val("--logo")),
            "-l" | "--live" => a.live = true,
            "--truecolor" => a.color = Some(true),
            "--256" => a.color = Some(false),
            "--pick-theme" => a.pick = true,
            "-T" | "--transparent" => a.transparent = true,
            "--force" => a.force = true,
            "-o" | "--opt" => {
                let kv = val("--opt");
                match kv.split_once('=') {
                    Some((k, v)) => {
                        a.opts.insert(k.trim().to_string(), v.trim().to_string());
                    }
                    None => die(format!("-o expects KEY=VALUE, got '{}'", kv)),
                }
            }
            s if s.starts_with('-') && s.len() > 1 => die(format!("unknown option {} (try --help)", s)),
            _ => a.pos.push(x),
        }
    }
    a
}

fn banner() {
    let t = builtin_themes().into_iter().find(|t| t.name == "hyphen").unwrap();
    let glyph = "\u{2591}\u{2591}\u{2592}\u{2592}\u{2593}\u{2593}\u{2588}\u{2588}";
    let n = glyph.chars().count();
    let mut line = String::new();
    for (i, ch) in glyph.chars().enumerate() {
        let c = t.grad(0.15 + 0.85 * i as f64 / (n - 1) as f64);
        line.push_str(&format!("\x1b[38;2;{};{};{}m{}", c.0, c.1, c.2, ch));
    }
    println!("\n  {}\x1b[0m  \x1b[1mhyphen\x1b[0m\n", line);
}

struct TermGuard;

impl TermGuard {
    fn enter() -> Self {
        let _ = terminal::enable_raw_mode();
        let _ = execute!(stdout(), terminal::EnterAlternateScreen, cursor::Hide, terminal::DisableLineWrap);
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |i| {
            restore();
            prev(i);
        }));
        TermGuard
    }
}

fn restore() {
    let _ = execute!(stdout(), terminal::EnableLineWrap, cursor::Show, terminal::LeaveAlternateScreen);
    let _ = terminal::disable_raw_mode();
}

impl Drop for TermGuard {
    fn drop(&mut self) {
        restore();
    }
}

struct App<'a> {
    cfg: &'a Config,
    args: &'a Args,
    themes: Vec<Theme>,
    nav: Vec<String>,
    idx: usize,
    theme_pick: Option<String>,
    speed: f64,
    base_speed: f64,
    gcfg: Opts,
    seed: u64,
}

impl<'a> App<'a> {
    fn theme_for(&self, name: &str, eopts: &Opts) -> Theme {
        let want = if let Some(t) = &self.args.theme {
            t.clone()
        } else if let Some(t) = &self.theme_pick {
            t.clone()
        } else if let Some(t) = eopts.raw("theme") {
            t
        } else {
            self.gcfg.s("theme", "hyphen")
        };
        let want = if want == "auto" { default_theme_for(name).to_string() } else { want };
        self.themes
            .iter()
            .find(|t| t.name == want)
            .cloned()
            .unwrap_or_else(|| self.themes.iter().find(|t| t.name == "hyphen").cloned().unwrap_or_else(|| self.themes[0].clone()))
    }
    fn build(&mut self, w: usize, h: usize) -> (Ctx, Box<dyn Effect>) {
        let name = self.nav[self.idx].clone();
        let eopts = Opts { table: self.cfg.effect_opts(&name), over: self.args.opts.clone() };
        let theme = self.theme_for(&name, &eopts);
        self.base_speed = eopts.f("speed", 1.0);
        self.seed = self.seed.wrapping_add(0x9E37);
        let mut ctx = Ctx { w, h, dt: 0.0, t: 0.0, rng: Rng::new(self.seed), theme, opts: eopts };
        let fx = fx::make(&name, &mut ctx).expect("known effect");
        (ctx, fx)
    }
}

fn color_mode(cfg: &Config, a: &Args) -> bool {
    if let Some(tc) = a.color {
        return !tc;
    }
    if cfg.general().b("truecolor", false) {
        return false;
    }
    let ct = std::env::var("COLORTERM").unwrap_or_default();
    let term = std::env::var("TERM").unwrap_or_default();
    !(ct.contains("truecolor") || ct.contains("24bit") || term.contains("direct") || term.contains("kitty") || term.contains("alacritty") || term.contains("ghostty"))
}

fn state_path() -> PathBuf {
    config::default_path().with_file_name("state.toml")
}

fn load_state(g: &mut Opts) {
    if let Ok(s) = std::fs::read_to_string(state_path()) {
        if let Ok(t) = s.parse::<toml::Table>() {
            for (k, v) in t {
                g.table.insert(k, v);
            }
        }
    }
}

struct Settings {
    theme: String,
    speed: f64,
    auto: bool,
    interval: f64,
    fade: f64,
    toast: bool,
    transparent: bool,
    fps: f64,
}

fn save_state(st: &Settings) {
    let p = state_path();
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let body = format!(
        "# written by the hyphen menu; delete to reset\ntheme = \"{}\"\nspeed = {:.2}\nauto_cycle = {}\ninterval = {}\nfade = {:.2}\ntoast = {}\ntransparent = {}\nfps = {}\n",
        st.theme, st.speed, st.auto, st.interval as i64, st.fade, st.toast, st.transparent, st.fps as i64
    );
    let _ = std::fs::write(p, body);
}

const SETTING_ROWS: usize = 8;

struct MenuState {
    open: bool,
    cur: usize,
    filter: String,
    filtering: bool,
}

fn visible(names: &[String], filter: &str) -> Vec<usize> {
    let f = filter.to_lowercase();
    (0..names.len())
        .filter(|&i| f.is_empty() || names[i].contains(&f) || desc_of(&names[i]).to_lowercase().contains(&f))
        .collect()
}

fn desc_of(name: &str) -> &'static str {
    fx::LIST.iter().find(|(n, _)| *n == name).map(|(_, d)| *d).unwrap_or("")
}

fn bar(frac: f64, n: usize, on: Rgb, off: Rgb) -> Vec<(char, Rgb)> {
    let filled = (frac.clamp(0.0, 1.0) * n as f64).round() as usize;
    (0..n).map(|i| if i < filled { ('\u{25b0}', on) } else { ('\u{25b1}', off) }).collect()
}

fn draw_menu(cv: &mut Canvas, m: &MenuState, names: &[String], vis: &[usize], active: usize, st: &Settings, theme: &Theme) {
    let acc = theme.accent();
    let dim = theme.grad(0.45);
    let faint = theme.grad(0.28);
    let panel = lerp((0, 0, 0), theme.grad(0.1), 0.55);
    let pw = 62.min(cv.w as i32 - 2);
    let ph = (cv.h as i32 - 2).min(30);
    if pw < 36 || ph < 12 {
        cv.text(1, 1, "terminal too small for the menu", acc);
        return;
    }
    let (x0, y0) = ((cv.w as i32 - pw) / 2, (cv.h as i32 - ph) / 2);
    cv.rect(x0, y0, pw, ph, panel);
    for x in 1..pw - 1 {
        cv.put(x0 + x, y0, '\u{2500}', faint);
        cv.put(x0 + x, y0 + ph - 1, '\u{2500}', faint);
    }
    for y in 1..ph - 1 {
        cv.put(x0, y0 + y, '\u{2502}', faint);
        cv.put(x0 + pw - 1, y0 + y, '\u{2502}', faint);
    }
    cv.put(x0, y0, '\u{256d}', faint);
    cv.put(x0 + pw - 1, y0, '\u{256e}', faint);
    cv.put(x0, y0 + ph - 1, '\u{2570}', faint);
    cv.put(x0 + pw - 1, y0 + ph - 1, '\u{256f}', faint);

    let glyph: Vec<char> = "\u{2591}\u{2591}\u{2592}\u{2592}\u{2593}\u{2593}\u{2588}\u{2588}".chars().collect();
    for (i, ch) in glyph.iter().enumerate() {
        cv.put(x0 + 3 + i as i32, y0 + 1, *ch, theme.grad(0.15 + 0.85 * i as f64 / (glyph.len() - 1) as f64));
    }
    cv.text(x0 + 13, y0 + 1, "hyphen", theme.bright());
    let hint = "tab close";
    cv.text(x0 + pw - 3 - hint.len() as i32, y0 + 1, hint, dim);

    if m.filtering || !m.filter.is_empty() {
        let cursor = if m.filtering { "\u{2581}" } else { "" };
        cv.text(x0 + 3, y0 + 2, &format!("/ {}{}", m.filter, cursor), if m.filtering { theme.bright() } else { acc });
        let cnt = format!("{} found", vis.len());
        cv.text(x0 + pw - 3 - cnt.len() as i32, y0 + 2, &cnt, dim);
    } else {
        cv.text(x0 + 3, y0 + 2, "/ to search", faint);
    }
    for x in 2..pw - 2 {
        cv.put(x0 + x, y0 + 3, '\u{2504}', scale(faint, 0.7));
    }

    let n_eff = vis.len();
    let total = n_eff + 1 + SETTING_ROWS;
    let rows = (ph - 7).max(3) as usize;
    let cur_row = if m.cur < n_eff { m.cur } else { m.cur + 1 };
    let start = if cur_row + 1 > rows { (cur_row + 1 - rows).min(total.saturating_sub(rows)) } else { 0 };
    for r in 0..rows {
        let i = start + r;
        if i >= total {
            break;
        }
        let y = y0 + 4 + r as i32;
        if i == n_eff {
            cv.text(x0 + 3, y, "settings", dim);
            for x in 12..pw - 4 {
                cv.put(x0 + x, y, '\u{2504}', scale(faint, 0.7));
            }
            continue;
        }
        let idx = if i < n_eff { i } else { i - 1 };
        let selected = idx == m.cur;
        if selected {
            cv.rect(x0 + 1, y, pw - 3, 1, lerp(panel, theme.grad(0.35), 0.5));
            cv.put(x0 + 2, y, '\u{25b8}', theme.bright());
        }
        if i < n_eff {
            let ei = vis[i];
            let live = ei == active;
            let col = if selected { theme.bright() } else if live { acc } else { theme.grad(0.72) };
            cv.text(x0 + 4, y, &names[ei], col);
            if live {
                cv.text(x0 + pw - 6, y, "\u{25cf}", acc);
            }
        } else {
            let k = i - n_eff - 1;
            let col = if selected { theme.bright() } else { theme.grad(0.72) };
            let vcol = if selected { theme.bright() } else { acc };
            let (label, val): (&str, String) = match k {
                0 => ("theme", st.theme.clone()),
                1 => ("speed", format!("{:.2}x", st.speed)),
                2 => ("auto-cycle", if st.auto { "on".into() } else { "off".into() }),
                3 => ("cycle every", format!("{}s", st.interval as i64)),
                4 => ("fade", if st.fade > 0.0 { format!("{:.2}s", st.fade) } else { "off".into() }),
                5 => ("name toast", if st.toast { "on".into() } else { "off".into() }),
                6 => ("transparent bg", if st.transparent { "on".into() } else { "off".into() }),
                _ => ("fps", format!("{}", st.fps as i64)),
            };
            cv.text(x0 + 4, y, label, col);
            let v = format!("\u{2039} {} \u{203a}", val);
            let vx = x0 + pw - 5 - v.chars().count() as i32;
            cv.text(vx, y, &v, vcol);
            let widget: Vec<(char, Rgb)> = match k {
                0 => (0..8).map(|j| ('\u{2588}', theme.grad(j as f64 / 7.0))).collect(),
                1 => bar(st.speed / 3.0, 8, vcol, faint),
                3 => bar(st.interval / 120.0, 8, vcol, faint),
                4 => bar(st.fade / 3.0, 8, vcol, faint),
                7 => bar(st.fps / 144.0, 8, vcol, faint),
                _ => vec![],
            };
            let wx = vx - widget.len() as i32 - 1;
            for (j, (ch, c)) in widget.iter().enumerate() {
                cv.put(wx + j as i32, y, *ch, *c);
            }
        }
    }
    if total > rows {
        let th = ((rows * rows) / total).max(1);
        let tp = if total > rows { start * (rows - th) / (total - rows) } else { 0 };
        for r in 0..rows {
            let ch = if r >= tp && r < tp + th { '\u{2503}' } else { '\u{2502}' };
            cv.put(x0 + pw - 3, y0 + 4 + r as i32, ch, if r >= tp && r < tp + th { dim } else { scale(faint, 0.6) });
        }
    }
    let d = if m.cur < n_eff { desc_of(&names[vis[m.cur]]) } else { "" };
    let d: String = d.chars().take((pw - 6) as usize).collect();
    cv.text(x0 + 3, y0 + ph - 2, &d, dim);
    let foot = if m.cur < n_eff { " enter play  / search  s settings " } else { " \u{2190}\u{2192} change  e effects " };
    cv.text(x0 + pw - 2 - foot.chars().count() as i32, y0 + ph - 1, foot, faint);
}

fn draw_picker(cv: &mut Canvas, themes: &[Theme], cur: usize, t: &Theme) {
    let acc = t.accent();
    let dim = t.grad(0.45);
    let faint = t.grad(0.28);
    let panel = lerp((0, 0, 0), t.grad(0.1), 0.6);
    let pw = 46.min(cv.w as i32 - 2);
    let ph = (themes.len() as i32 + 7).min(cv.h as i32 - 2);
    if pw < 30 || ph < 9 {
        cv.text(1, 1, "pick a theme: up/down, enter", acc);
        return;
    }
    let (x0, y0) = ((cv.w as i32 - pw) / 2, (cv.h as i32 - ph) / 2);
    cv.rect(x0, y0, pw, ph, panel);
    for x in 1..pw - 1 {
        cv.put(x0 + x, y0, '\u{2500}', faint);
        cv.put(x0 + x, y0 + ph - 1, '\u{2500}', faint);
    }
    for y in 1..ph - 1 {
        cv.put(x0, y0 + y, '\u{2502}', faint);
        cv.put(x0 + pw - 1, y0 + y, '\u{2502}', faint);
    }
    cv.put(x0, y0, '\u{256d}', faint);
    cv.put(x0 + pw - 1, y0, '\u{256e}', faint);
    cv.put(x0, y0 + ph - 1, '\u{2570}', faint);
    cv.put(x0 + pw - 1, y0 + ph - 1, '\u{256f}', faint);
    cv.text(x0 + 3, y0 + 1, "pick a theme", t.bright());
    cv.text(x0 + 3, y0 + 2, "you can change it later: tab, settings", dim);
    let rows = (ph - 6).max(1) as usize;
    let start = if cur + 1 > rows { cur + 1 - rows } else { 0 };
    for r in 0..rows {
        let i = start + r;
        if i >= themes.len() {
            break;
        }
        let y = y0 + 4 + r as i32;
        let sel = i == cur;
        if sel {
            cv.rect(x0 + 1, y, pw - 2, 1, lerp(panel, t.grad(0.35), 0.5));
            cv.put(x0 + 2, y, '\u{25b8}', t.bright());
        }
        cv.text(x0 + 4, y, &themes[i].name, if sel { t.bright() } else { t.grad(0.72) });
        for j in 0..14 {
            cv.put(x0 + pw - 17 + j, y, '\u{2588}', themes[i].grad(j as f64 / 13.0));
        }
    }
    cv.text(x0 + 3, y0 + ph - 2, "\u{2191}\u{2193} browse   enter keep", faint);
}

fn run(cfg: &Config, a: &Args, start: &str, auto0: bool, shuffle: bool, playlist: Vec<String>, interval0: f64) {
    let mut gcfg = cfg.general();
    let first_run = !state_path().exists() && a.theme.is_none() && gcfg.raw("theme").is_none();
    load_state(&mut gcfg);
    let themes = cfg.themes();
    let mut nav: Vec<String> = if playlist.is_empty() { fx::LIST.iter().map(|(n, _)| n.to_string()).collect() } else { playlist };
    let seed = a.seed.unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1));
    let mut srng = Rng::new(seed ^ 0xABCDEF);
    if shuffle {
        for i in (1..nav.len()).rev() {
            nav.swap(i, srng.below(i + 1));
        }
    }
    let idx = if auto0 {
        0
    } else if start == "cycle" || start == "random" {
        srng.below(nav.len())
    } else {
        nav.iter().position(|n| n == start).unwrap_or(0)
    };
    let mut st = Settings {
        theme: a.theme.clone().unwrap_or_else(|| gcfg.s("theme", "hyphen")),
        speed: a.speed.unwrap_or_else(|| gcfg.f("speed", 1.0)),
        auto: auto0 || gcfg.b("auto_cycle", false),
        interval: a.every.unwrap_or(if auto0 { interval0 } else { gcfg.f("interval", 30.0) }).max(3.0),
        fade: gcfg.f("fade", 0.5),
        toast: gcfg.b("toast", true),
        transparent: a.transparent || gcfg.b("transparent", false),
        fps: a.fps.unwrap_or_else(|| gcfg.f("fps", 30.0)).clamp(5.0, 240.0),
    };
    let mut app = App { cfg, args: a, themes, nav, idx, theme_pick: None, speed: st.speed, base_speed: 1.0, gcfg: gcfg.clone(), seed };
    if a.theme.is_none() && st.theme != "auto" {
        app.theme_pick = Some(st.theme.clone());
    }
    if st.theme == "auto" {
        app.gcfg.table.insert("theme".into(), toml::Value::String("auto".into()));
    }
    let any_key = a.any_key || gcfg.b("any_key", false);

    let _g = TermGuard::enter();
    let (mut w, mut h) = terminal::size().map(|(w, h)| (w as usize, h as usize)).unwrap_or((80, 24));
    let mut out = std::io::BufWriter::with_capacity(1 << 16, stdout());
    let mut rend = Renderer::new(color_mode(cfg, a));
    rend.transparent = st.transparent;
    let mut picker = first_run || a.pick;
    let real_idx = app.idx;
    let mut pcur = 0usize;
    if picker {
        app.idx = app.nav.iter().position(|n| n == "aurora").unwrap_or(0);
        app.theme_pick = Some(app.themes[0].name.clone());
        st.theme = app.themes[0].name.clone();
    }
    let (mut ctx, mut fx) = app.build(w, h);
    let mut cv = Canvas::new(w, h, ctx.theme.bg);
    let mut paused = false;
    let mut hud = false;
    let mut help = false;
    let mut menu = MenuState { open: false, cur: app.idx, filter: String::new(), filtering: false };
    let mut since = Instant::now();
    let mut toast_until = Instant::now() + Duration::from_millis(2500);
    let mut last = Instant::now();
    let mut fps_avg = st.fps;
    let mut rebuild;
    let names: Vec<String> = app.nav.clone();

    'main: loop {
        let fstart = Instant::now();
        let frame = Duration::from_secs_f64(1.0 / st.fps);
        rebuild = false;
        while event::poll(Duration::ZERO).unwrap_or(false) {
            match event::read() {
                Ok(event::Event::Key(k)) if k.kind != event::KeyEventKind::Release => {
                    use event::{KeyCode::*, KeyModifiers};
                    if k.code == Char('c') && k.modifiers.contains(KeyModifiers::CONTROL) {
                        break 'main;
                    }
                    if picker {
                        let m = app.themes.len();
                        let mut pick_changed = false;
                        match k.code {
                            Up | Char('k') => {
                                pcur = (pcur + m - 1) % m;
                                pick_changed = true;
                            }
                            Down | Char('j') => {
                                pcur = (pcur + 1) % m;
                                pick_changed = true;
                            }
                            Home => {
                                pcur = 0;
                                pick_changed = true;
                            }
                            End => {
                                pcur = m - 1;
                                pick_changed = true;
                            }
                            Enter | Char(' ') | Esc => {
                                picker = false;
                                app.idx = real_idx;
                                rebuild = true;
                                save_state(&st);
                                toast_until = Instant::now() + Duration::from_millis(2500);
                            }
                            _ => {}
                        }
                        if pick_changed {
                            st.theme = app.themes[pcur].name.clone();
                            app.theme_pick = Some(st.theme.clone());
                            rebuild = true;
                        }
                    } else if menu.open {
                        let vis = visible(&names, &menu.filter);
                        let n_eff = vis.len();
                        let total = n_eff + SETTING_ROWS;
                        if menu.cur >= total {
                            menu.cur = total - 1;
                        }
                        let adj = |dir: f64, st: &mut Settings, app: &mut App, k: usize| -> bool {
                            match k {
                                0 => {
                                    let mut list: Vec<String> = vec!["auto".into()];
                                    list.extend(app.themes.iter().map(|t| t.name.clone()));
                                    let cur = list.iter().position(|t| *t == st.theme).unwrap_or(1);
                                    let nx = (cur as i64 + dir as i64).rem_euclid(list.len() as i64) as usize;
                                    st.theme = list[nx].clone();
                                    app.theme_pick = Some(st.theme.clone());
                                    return true;
                                }
                                1 => app.speed = (app.speed + dir * 0.1).clamp(0.1, 10.0),
                                2 => st.auto = !st.auto,
                                3 => st.interval = (st.interval + dir * 5.0).clamp(5.0, 600.0),
                                4 => st.fade = (st.fade + dir * 0.25).clamp(0.0, 3.0),
                                5 => st.toast = !st.toast,
                                6 => st.transparent = !st.transparent,
                                _ => st.fps = (st.fps + dir * 5.0).clamp(10.0, 144.0),
                            }
                            false
                        };
                        let close = |menu: &mut MenuState, st: &mut Settings, app: &App| {
                            menu.open = false;
                            menu.filtering = false;
                            st.speed = app.speed;
                            save_state(st);
                        };
                        match k.code {
                            Up => menu.cur = (menu.cur + total - 1) % total,
                            Down => menu.cur = (menu.cur + 1) % total,
                            PageUp => menu.cur = menu.cur.saturating_sub(8),
                            PageDown => menu.cur = (menu.cur + 8).min(total - 1),
                            Home => menu.cur = 0,
                            End => menu.cur = total - 1,
                            Tab => close(&mut menu, &mut st, &app),
                            _ if menu.filtering => match k.code {
                                Esc => {
                                    menu.filtering = false;
                                    menu.filter.clear();
                                    menu.cur = 0;
                                }
                                Enter => {
                                    menu.filtering = false;
                                    menu.cur = 0;
                                }
                                Backspace => {
                                    menu.filter.pop();
                                    menu.cur = 0;
                                }
                                Char(ch) => {
                                    menu.filter.push(ch);
                                    menu.cur = 0;
                                }
                                _ => {}
                            },
                            Esc | Char('q') => {
                                if menu.filter.is_empty() {
                                    close(&mut menu, &mut st, &app);
                                } else {
                                    menu.filter.clear();
                                    menu.cur = 0;
                                }
                            }
                            Char('/') => menu.filtering = true,
                            Char('k') => menu.cur = (menu.cur + total - 1) % total,
                            Char('j') => menu.cur = (menu.cur + 1) % total,
                            Char('s') => menu.cur = n_eff,
                            Char('e') => menu.cur = vis.iter().position(|&i| i == app.idx).unwrap_or(0),
                            Enter | Char(' ') if menu.cur < n_eff => {
                                app.idx = vis[menu.cur];
                                rebuild = true;
                                close(&mut menu, &mut st, &app);
                            }
                            Left | Char('h') | Right | Char('l') | Enter | Char(' ') if menu.cur >= n_eff => {
                                let dir = if matches!(k.code, Left | Char('h')) { -1.0 } else { 1.0 };
                                if adj(dir, &mut st, &mut app, menu.cur - n_eff) {
                                    rebuild = true;
                                }
                                st.speed = app.speed;
                            }
                            _ => {}
                        }
                        if rebuild {
                            toast_until = Instant::now();
                        }
                    } else {
                        if any_key {
                            break 'main;
                        }
                        let n = app.nav.len();
                        match k.code {
                            Char('q') | Esc => break 'main,
                            Tab => {
                                menu.open = true;
                                menu.filter.clear();
                                menu.filtering = false;
                                menu.cur = app.idx;
                            }
                            Char('n') | Right => {
                                app.idx = (app.idx + 1) % n;
                                rebuild = true;
                            }
                            Char('b') | Left | BackTab => {
                                app.idx = (app.idx + n - 1) % n;
                                rebuild = true;
                            }
                            Char('t') | Char('T') => {
                                let cur = app.themes.iter().position(|t| t.name == ctx.theme.name).unwrap_or(0);
                                let m = app.themes.len();
                                let nx = if k.code == Char('t') { (cur + 1) % m } else { (cur + m - 1) % m };
                                app.theme_pick = Some(app.themes[nx].name.clone());
                                st.theme = app.themes[nx].name.clone();
                                rebuild = true;
                            }
                            Char('+') | Char('=') => app.speed = (app.speed * 1.15).min(10.0),
                            Char('-') | Char('_') => app.speed = (app.speed / 1.15).max(0.05),
                            Char('p') | Char(' ') => paused = !paused,
                            Char('r') => rebuild = true,
                            Char('h') => hud = !hud,
                            Char('?') => help = !help,
                            _ => {}
                        }
                        if rebuild {
                            toast_until = Instant::now() + Duration::from_millis(2500);
                        }
                    }
                }
                Ok(event::Event::Resize(nw, nh)) => {
                    w = nw as usize;
                    h = nh as usize;
                    rebuild = true;
                }
                _ => {}
            }
        }
        if st.auto && !menu.open && since.elapsed().as_secs_f64() >= st.interval {
            app.idx = (app.idx + 1) % app.nav.len();
            rebuild = true;
            toast_until = Instant::now() + Duration::from_millis(2500);
        }
        if rebuild {
            let (nw, nh) = terminal::size().map(|(w, h)| (w as usize, h as usize)).unwrap_or((w, h));
            w = nw;
            h = nh;
            let (c, f) = app.build(w.max(10), h.max(5));
            ctx = c;
            fx = f;
            cv = Canvas::new(w.max(10), h.max(5), ctx.theme.bg);
            rend.invalidate();
            since = Instant::now();
            last = Instant::now();
        }

        if rend.transparent != st.transparent {
            rend.transparent = st.transparent;
            rend.invalidate();
        }
        let now = Instant::now();
        let dt = (now - last).as_secs_f64().min(0.1);
        last = now;
        fps_avg = fps_avg * 0.95 + (1.0 / dt.max(1e-4)) * 0.05;
        if !paused {
            ctx.dt = dt * app.speed * app.base_speed;
            ctx.t += ctx.dt;
            fx.update(&mut ctx);
        }
        cv.bg = ctx.theme.bg;
        cv.clear();
        fx.draw(&mut cv, &ctx);

        let name = &app.nav[app.idx];
        let acc = ctx.theme.accent();
        if picker {
            draw_picker(&mut cv, &app.themes, pcur, &ctx.theme);
        } else if menu.open {
            st.speed = app.speed;
            let vis = visible(&names, &menu.filter);
            draw_menu(&mut cv, &menu, &names, &vis, app.idx, &st, &ctx.theme);
        } else if help {
            let lines = [
                " tab    menu        n/b   next/prev effect ",
                " t/T    theme       +/-   speed            ",
                " p/space pause      r     restart          ",
                " h      hud         q/esc quit             ",
            ];
            let (bw, bx) = (lines[0].chars().count() as i32, (cv.w as i32 - lines[0].chars().count() as i32) / 2);
            let by = (cv.h as i32 - lines.len() as i32) / 2;
            for (i, l) in lines.iter().enumerate() {
                cv.rect(bx, by + i as i32, bw, 1, (12, 12, 16));
                cv.text(bx, by + i as i32, l, acc);
            }
        } else if (st.toast && Instant::now() < toast_until) || hud {
            let mut s = format!(" {} \u{b7} {} \u{b7} {:.2}x ", name, ctx.theme.name, app.speed * app.base_speed);
            if paused {
                s.push_str("\u{b7} paused ");
            }
            if st.auto {
                s.push_str("\u{b7} auto ");
            }
            if hud {
                s.push_str(&format!("\u{b7} {:.0} fps ", fps_avg));
            }
            s.push_str("\u{b7} tab: menu ");
            let y = cv.h as i32 - 1;
            for (i, ch) in s.chars().enumerate() {
                cv.put(i as i32, y, ch, acc);
                cv.put_bg(i as i32, y, (10, 10, 14));
            }
        }
        if st.fade > 0.0 {
            let el = since.elapsed().as_secs_f64();
            let mut k = (el / st.fade).min(1.0);
            if st.auto {
                k = k.min(((st.interval - el) / st.fade).clamp(0.0, 1.0));
            }
            if k < 1.0 {
                if st.transparent { cv.dim_fg(k) } else { cv.dim(k) }
            }
        }
        if rend.render(&cv, &mut out).is_err() {
            break;
        }
        let spent = fstart.elapsed();
        if spent < frame {
            let _ = event::poll(frame - spent);
        }
    }
    st.speed = app.speed;
    if !picker {
        save_state(&st);
    }
}

fn cmd_list() {
    for (n, d) in fx::LIST {
        let _ = writeln!(stdout(), "  {}{:<10}\x1b[0m {}", "\x1b[1;38;2;255;81;172m", n, d);
    }
}

fn cmd_themes(cfg: &Config) {
    for t in cfg.themes() {
        let mut sw = String::new();
        for i in 0..24 {
            let c = t.grad(i as f64 / 23.0);
            sw.push_str(&format!("\x1b[48;2;{};{};{}m ", c.0, c.1, c.2));
        }
        sw.push_str("\x1b[0m");
        let _ = writeln!(stdout(), "  {:<11} {}", t.name, sw);
    }
}

fn cmd_config(cfg: &Config, a: &Args) {
    let sub = a.pos.get(1).map(|s| s.as_str()).unwrap_or("path");
    let path = a.config.clone().unwrap_or_else(config::default_path);
    match sub {
        "path" => println!("{}", path.display()),
        "show" => print!("{}", config::DEFAULT_CONFIG),
        "init" => {
            if path.exists() && !a.force {
                eprintln!("hyphen: {} exists (use --force to overwrite)", path.display());
                std::process::exit(1);
            }
            if let Some(p) = path.parent() {
                let _ = std::fs::create_dir_all(p);
            }
            match std::fs::write(&path, config::DEFAULT_CONFIG) {
                Ok(_) => println!("wrote {}", path.display()),
                Err(e) => {
                    eprintln!("hyphen: {}", e);
                    std::process::exit(1)
                }
            }
        }
        _ => {
            let _ = cfg;
            eprintln!("usage: hyphen config init|path|show");
            std::process::exit(2)
        }
    }
}

fn main() {
    let a = parse_args();
    let cfg = Config::load(a.config.clone());
    let gcfg = cfg.general();
    let first = a.pos.first().cloned().unwrap_or_default();
    match first.as_str() {
        "list" | "ls" => return cmd_list(),
        "themes" => return cmd_themes(&cfg),
        "config" => return cmd_config(&cfg, &a),
        "help" => {
            banner();
            return print!("{}", HELP);
        }
        "info" | "fetch" => {
            let themes = cfg.themes();
            return info::run(&cfg, &themes, a.live, a.logo.clone(), a.theme.clone());
        }
        _ => {}
    }
    let interval = a.every.unwrap_or_else(|| gcfg.f("interval", 30.0)).max(3.0);
    let check = |names: &[String]| -> Vec<String> {
        names
            .iter()
            .map(|n| match fx::canonical(n) {
                Some(c) => c.to_string(),
                None => {
                    eprintln!("hyphen: unknown effect '{}'. try `hyphen list`", n);
                    std::process::exit(2)
                }
            })
            .collect()
    };
    match first.as_str() {
        "cycle" | "random" => {
            let given = check(&a.pos[1..]);
            let list = if given.is_empty() { check(&gcfg.list("playlist")) } else { given };
            let shuffle = first == "random" || gcfg.b("shuffle", false);
            run(&cfg, &a, "", true, shuffle, list, interval);
        }
        "" => {
            let d = gcfg.s("default", "cycle");
            let name = if d == "cycle" || d == "random" { d } else { check(&[d]).remove(0) };
            run(&cfg, &a, &name, false, false, vec![], interval);
        }
        e => {
            let name = check(&[e.to_string()]).remove(0);
            run(&cfg, &a, &name, false, false, vec![], interval);
        }
    }
}
