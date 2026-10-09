use crate::config::Config;
use crate::core::*;
use std::fmt::Write as _;
use std::process::Command;

const ARCH: &str = r#"      /\
     /  \
    /    \
   /      \
  /   ,,   \
 /   |  |   -\
/_-''    ''-_\"#;
const DEBIAN: &str = r#"  _____
 /  __ \
|  /    |
|  \___-
-_
  --_"#;
const UBUNTU: &str = r#"         _
     ---(_)
 _/  ---  \
(_) |   |
  \  --- _/
     ---(_)"#;
const FEDORA: &str = r#"        ,'''''.
       |   ,.  |
       |  |  '_'
  ,....|  |..
.'  ,_;|   ..'
|  |   |  |
|  ',_,'  |
 '.     ,'
   '''''"#;
const TUX: &str = r#"    .--.
   |o_o |
   |:_/ |
 (|     | )
/'\_   _/`\
\___)=(___/"#;
const HYPHEN: &str = r#"
 ░░░▒▒▒▒▓▓▓▓▓████████
 ░░░▒▒▒▒▓▓▓▓▓████████
"#;

fn read(p: &str) -> Option<String> {
    std::fs::read_to_string(p).ok().map(|s| s.trim().to_string())
}

fn cmd(prog: &str, args: &[&str]) -> Option<String> {
    let o = Command::new(prog).args(args).output().ok()?;
    if !o.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&o.stdout).trim().to_string())
}

fn os_release(key: &str) -> Option<String> {
    let s = read("/etc/os-release")?;
    s.lines().find_map(|l| l.strip_prefix(&format!("{}=", key)).map(|v| v.trim_matches('"').to_string()))
}

fn gib(kb: f64) -> f64 {
    kb / 1024.0 / 1024.0
}

fn meminfo(key: &str) -> Option<f64> {
    read("/proc/meminfo")?
        .lines()
        .find_map(|l| l.strip_prefix(&format!("{}:", key)).and_then(|v| v.trim().trim_end_matches("kB").trim().parse().ok()))
}

fn bar(pct: f64, theme: &Theme) -> String {
    let n = 10;
    let filled = ((pct / 100.0) * n as f64).round() as usize;
    let mut s = String::new();
    for i in 0..n {
        if i < filled {
            let (r, g, b) = theme.grad(0.3 + 0.7 * i as f64 / n as f64);
            let _ = write!(s, "\x1b[38;2;{};{};{}m\u{25b0}", r, g, b);
        } else {
            s.push_str("\x1b[38;2;70;70;80m\u{25b1}");
        }
    }
    s.push_str("\x1b[0m");
    s
}

fn uptime() -> Option<String> {
    let secs: f64 = read("/proc/uptime")?.split_whitespace().next()?.parse().ok()?;
    let s = secs as u64;
    let (d, h, m) = (s / 86400, s % 86400 / 3600, s % 3600 / 60);
    let mut out = vec![];
    if d > 0 { out.push(format!("{}d", d)); }
    if h > 0 { out.push(format!("{}h", h)); }
    out.push(format!("{}m", m));
    Some(out.join(" "))
}

fn packages() -> Option<String> {
    let mut v = vec![];
    if let Ok(rd) = std::fs::read_dir("/var/lib/pacman/local") {
        let n = rd.filter_map(|e| e.ok()).filter(|e| e.path().is_dir()).count();
        if n > 0 { v.push(format!("{} (pacman)", n)); }
    }
    if let Some(s) = read("/var/lib/dpkg/status") {
        let n = s.matches("Status: install ok installed").count();
        if n > 0 { v.push(format!("{} (dpkg)", n)); }
    }
    let fp = std::fs::read_dir("/var/lib/flatpak/app").map(|r| r.count()).unwrap_or(0);
    if fp > 0 { v.push(format!("{} (flatpak)", fp)); }
    if v.is_empty() { None } else { Some(v.join(", ")) }
}

fn terminal() -> String {
    if let Ok(t) = std::env::var("TERM_PROGRAM") {
        return t;
    }
    let shells = ["bash", "zsh", "fish", "sh", "nu", "dash", "tmux", "tmux: server", "screen", "sudo", "hyphen", "su"];
    let mut pid = std::os::unix::process::parent_id();
    for _ in 0..6 {
        let Some(stat) = read(&format!("/proc/{}/stat", pid)) else { break };
        let (Some(a), Some(b)) = (stat.find('('), stat.rfind(')')) else { break };
        let comm = stat[a + 1..b].to_string();
        let ppid: u32 = stat[b + 2..].split_whitespace().nth(1).and_then(|x| x.parse().ok()).unwrap_or(0);
        if !shells.contains(&comm.as_str()) {
            return comm.trim_start_matches('.').trim_end_matches("-wrapped").to_string();
        }
        if ppid == 0 { break; }
        pid = ppid;
    }
    std::env::var("TERM").unwrap_or_else(|_| "unknown".into())
}

fn cpu() -> Option<String> {
    let s = read("/proc/cpuinfo")?;
    let name = s.lines().find(|l| l.starts_with("model name"))?.split(':').nth(1)?.trim().to_string();
    let cores = s.lines().filter(|l| l.starts_with("processor")).count();
    let name = name.replace("(R)", "").replace("(TM)", "").replace("CPU ", "");
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let ghz = read("/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq").and_then(|f| f.parse::<f64>().ok()).map(|k| k / 1e6);
    Some(match ghz {
        Some(g) => format!("{} ({}) @ {:.2} GHz", name, cores, g),
        None => format!("{} ({})", name, cores),
    })
}

fn gpu() -> Option<String> {
    let out = cmd("lspci", &["-mm"])?;
    let mut gpus = vec![];
    for l in out.lines() {
        if l.contains("VGA") || l.contains("3D controller") || l.contains("Display controller") {
            let q: Vec<&str> = l.split('"').collect();
            if q.len() >= 6 {
                let vendor = q[3].replace("Corporation", "").replace("Advanced Micro Devices, Inc.", "").replace("[AMD/ATI]", "AMD");
                let dev = q[5];
                let dev = match (dev.find('['), dev.rfind(']')) {
                    (Some(a), Some(b)) if b > a => &dev[a + 1..b],
                    _ => dev,
                };
                let (v, d) = (vendor.trim(), dev.trim());
                gpus.push(if d.starts_with(v) { d.to_string() } else { format!("{} {}", v, d) });
            }
        }
    }
    if gpus.is_empty() { None } else { Some(gpus.join(", ")) }
}

fn disk(theme: &Theme, bars: bool) -> Option<String> {
    let out = cmd("df", &["-B1", "--output=size,used", "/"])?;
    let l = out.lines().nth(1)?;
    let mut it = l.split_whitespace().map(|x| x.parse::<f64>().ok());
    let (size, used) = (it.next()??, it.next()??);
    let g = |b: f64| b / 1024.0 / 1024.0 / 1024.0;
    let pct = used / size * 100.0;
    let mut s = format!("{:.1} / {:.1} GiB ({:.0}%)", g(used), g(size), pct);
    if bars { s = format!("{} {}", s, bar(pct, theme)); }
    Some(s)
}

fn battery() -> Option<String> {
    for i in 0..3 {
        let base = format!("/sys/class/power_supply/BAT{}", i);
        if let Some(cap) = read(&format!("{}/capacity", base)) {
            let st = read(&format!("{}/status", base)).unwrap_or_default();
            return Some(format!("{}% ({})", cap, st));
        }
    }
    None
}

fn logo_for(spec: &str) -> String {
    let text = |p: &str| std::fs::read_to_string(p).ok();
    let name = if spec == "auto" {
        let id = os_release("ID").unwrap_or_default();
        let like = os_release("ID_LIKE").unwrap_or_default();
        if id == "arch" || like.contains("arch") { "arch".to_string() }
        else if id == "debian" || like.contains("debian") && id != "ubuntu" { "debian".to_string() }
        else if id == "ubuntu" { "ubuntu".to_string() }
        else if id == "fedora" { "fedora".to_string() }
        else { "tux".to_string() }
    } else {
        spec.to_string()
    };
    match name.as_str() {
        "arch" | "cachyos" | "endeavouros" | "manjaro" => ARCH.into(),
        "debian" => DEBIAN.into(),
        "ubuntu" => UBUNTU.into(),
        "fedora" => FEDORA.into(),
        "hyphen" => HYPHEN.into(),
        "tux" | "linux" => TUX.into(),
        p => text(p).unwrap_or_else(|| TUX.into()),
    }
}

fn gather(cfg: &Opts, theme: &Theme) -> Vec<(String, String)> {
    let bars = cfg.b("bars", true);
    let user = std::env::var("USER").unwrap_or_else(|_| "user".into());
    let host = read("/proc/sys/kernel/hostname").unwrap_or_else(|| "localhost".into());
    let mods = {
        let l = cfg.list("modules");
        if l.is_empty() {
            "title,sep,os,host,kernel,uptime,packages,shell,de,terminal,cpu,gpu,memory,swap,disk,battery,locale,colors"
                .split(',').map(String::from).collect()
        } else { l }
    };
    let mut out = vec![];
    for m in mods {
        let item: Option<(String, String)> = match m.as_str() {
            "title" => Some((String::new(), format!("\x1b[1m{}\x1b[0m@\x1b[1m{}\x1b[0m", user, host))),
            "sep" => Some((String::new(), "\u{2500}".repeat(user.chars().count() + host.chars().count() + 1))),
            "os" => os_release("PRETTY_NAME").map(|v| ("OS".into(), v)),
            "host" => {
                let n = read("/sys/devices/virtual/dmi/id/product_name");
                let v = read("/sys/devices/virtual/dmi/id/product_version");
                n.filter(|n| n != "Default string").map(|n| ("Host".into(), match v { Some(v) if v != "None" && v != "Default string" && !n.contains(&v) => format!("{} {}", n, v), _ => n }))
            }
            "kernel" => read("/proc/sys/kernel/osrelease").map(|v| ("Kernel".into(), v)),
            "uptime" => uptime().map(|v| ("Uptime".into(), v)),
            "packages" => packages().map(|v| ("Packages".into(), v)),
            "shell" => std::env::var("SHELL").ok().map(|s| ("Shell".into(), s.rsplit('/').next().unwrap_or("").to_string())),
            "de" => {
                let de = std::env::var("XDG_CURRENT_DESKTOP").ok();
                let ses = std::env::var("XDG_SESSION_TYPE").ok();
                de.map(|d| ("DE/WM".into(), match ses { Some(s) => format!("{} ({})", d, s), None => d }))
            }
            "terminal" => Some(("Terminal".into(), terminal())),
            "cpu" => cpu().map(|v| ("CPU".into(), v)),
            "gpu" => gpu().map(|v| ("GPU".into(), v)),
            "memory" => {
                match (meminfo("MemTotal"), meminfo("MemAvailable")) {
                    (Some(t), Some(a)) => {
                        let pct = (t - a) / t * 100.0;
                        let mut s = format!("{:.1} / {:.1} GiB ({:.0}%)", gib(t - a), gib(t), pct);
                        if bars { s = format!("{} {}", s, bar(pct, theme)); }
                        Some(("Memory".into(), s))
                    }
                    _ => None,
                }
            }
            "swap" => {
                let (t, f) = (meminfo("SwapTotal").unwrap_or(0.0), meminfo("SwapFree").unwrap_or(0.0));
                if t > 0.0 {
                    let pct = (t - f) / t * 100.0;
                    let mut s = format!("{:.1} / {:.1} GiB ({:.0}%)", gib(t - f), gib(t), pct);
                    if bars { s = format!("{} {}", s, bar(pct, theme)); }
                    Some(("Swap".into(), s))
                } else { None }
            }
            "disk" => disk(theme, bars).map(|v| ("Disk".into(), v)),
            "battery" => battery().map(|v| ("Battery".into(), v)),
            "locale" => std::env::var("LANG").ok().map(|v| ("Locale".into(), v)),
            "datetime" => {
                let n = now();
                Some(("Time".into(), format!("{:02}:{:02} {} {} {}", n.h, n.m, DAYS[n.wday as usize % 7], n.mday, MONTHS[n.mon as usize % 12])))
            }
            "colors" => {
                let mut a = String::new();
                let mut b = String::new();
                for i in 0..8 {
                    let _ = write!(a, "\x1b[4{}m   ", i);
                    let _ = write!(b, "\x1b[10{}m   ", i);
                }
                a.push_str("\x1b[0m");
                b.push_str("\x1b[0m");
                out.push((String::new(), String::new()));
                out.push((String::new(), a));
                Some((String::new(), b))
            }
            _ => None,
        };
        if let Some(i) = item {
            out.push(i);
        }
    }
    out
}

fn render(logo: &[Vec<char>], logo_w: usize, info: &[(String, String)], theme: &Theme, gradient: bool, phase: f64) -> Vec<String> {
    let rows = logo.len().max(info.len());
    let accent = theme.accent();
    let mut lines = vec![];
    for i in 0..rows {
        let mut s = String::new();
        if let Some(l) = logo.get(i) {
            for (x, ch) in l.iter().enumerate() {
                if *ch == ' ' {
                    s.push(' ');
                    continue;
                }
                let col = if gradient {
                    let t = tri(i as f64 / logo.len().max(1) as f64 * 0.5 + x as f64 / logo_w.max(1) as f64 * 0.35 + phase);
                    theme.grad(0.25 + 0.75 * t)
                } else {
                    accent
                };
                let _ = write!(s, "\x1b[38;2;{};{};{}m{}", col.0, col.1, col.2, ch);
            }
            s.push_str("\x1b[0m");
            s.push_str(&" ".repeat(logo_w.saturating_sub(l.len())));
        } else {
            s.push_str(&" ".repeat(logo_w));
        }
        s.push_str("   ");
        if let Some((k, v)) = info.get(i) {
            if k.is_empty() {
                s.push_str(v);
            } else {
                let _ = write!(s, "\x1b[1;38;2;{};{};{}m{}\x1b[0m: {}", accent.0, accent.1, accent.2, k, v);
            }
        }
        lines.push(s);
    }
    lines
}

pub fn run(cfg: &Config, themes: &[Theme], live: bool, logo_override: Option<String>, theme_override: Option<String>) {
    let o = Opts { table: cfg.section("info"), over: Default::default() };
    let saved = std::fs::read_to_string(crate::config::default_path().with_file_name("state.toml"))
        .ok()
        .and_then(|t| t.parse::<toml::Table>().ok())
        .and_then(|t| t.get("theme").and_then(|v| v.as_str().map(String::from)))
        .filter(|t| t != "auto");
    let tname = theme_override.or_else(|| o.raw("theme")).or(saved).unwrap_or_else(|| "hyphen".into());
    let theme = themes.iter().find(|t| t.name == tname).cloned().unwrap_or_else(|| themes[0].clone());
    let gradient = o.b("gradient", true);
    let spec = logo_override.unwrap_or_else(|| o.s("logo", "auto"));
    let logo_text = logo_for(&spec);
    let logo: Vec<Vec<char>> = logo_text.lines().map(|l| l.trim_end().chars().collect()).collect();
    let logo_w = logo.iter().map(|l| l.len()).max().unwrap_or(0);
    let mut info = gather(&o, &theme);

    if !live {
        for l in render(&logo, logo_w, &info, &theme, gradient, 0.0) {
            println!("{}", l);
        }
        return;
    }
    use crossterm::{cursor, event, execute, terminal};
    use std::io::Write;
    let mut out = std::io::stdout();
    let _ = terminal::enable_raw_mode();
    let _ = execute!(out, terminal::EnterAlternateScreen, cursor::Hide);
    let mut phase = 0.0;
    let mut last_refresh = std::time::Instant::now();
    loop {
        if last_refresh.elapsed().as_secs() >= 2 {
            info = gather(&o, &theme);
            last_refresh = std::time::Instant::now();
        }
        let lines = render(&logo, logo_w, &info, &theme, gradient, phase);
        let _ = write!(out, "\x1b[H\x1b[2J");
        for (i, l) in lines.iter().enumerate() {
            let _ = write!(out, "\x1b[{};2H{}", i + 2, l);
        }
        let _ = out.flush();
        phase += 0.012;
        if event::poll(std::time::Duration::from_millis(50)).unwrap_or(false) {
            if let Ok(event::Event::Key(_)) = event::read() {
                break;
            }
        }
    }
    let _ = execute!(out, cursor::Show, terminal::LeaveAlternateScreen);
    let _ = terminal::disable_raw_mode();
    for l in render(&logo, logo_w, &info, &theme, gradient, phase) {
        println!("{}", l);
    }
}
