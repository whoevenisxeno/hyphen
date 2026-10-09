use crate::core::*;
use std::path::PathBuf;

pub struct Config {
    pub root: toml::Table,
}

pub fn default_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("hyphen").join("config.toml")
}

impl Config {
    pub fn load(path: Option<PathBuf>) -> Config {
        let explicit = path.is_some();
        let p = path.unwrap_or_else(default_path);
        match std::fs::read_to_string(&p) {
            Ok(s) => match s.parse::<toml::Table>() {
                Ok(root) => Config { root },
                Err(e) => {
                    eprintln!("hyphen: config error in {}: {}", p.display(), e);
                    std::process::exit(2);
                }
            },
            Err(_) => {
                if explicit {
                    eprintln!("hyphen: cannot read config {}", p.display());
                    std::process::exit(2);
                }
                Config { root: toml::Table::new() }
            }
        }
    }
    pub fn section(&self, name: &str) -> toml::Table {
        self.root.get(name).and_then(|v| v.as_table()).cloned().unwrap_or_default()
    }
    pub fn general(&self) -> Opts {
        Opts { table: self.section("general"), over: Default::default() }
    }
    pub fn effect_opts(&self, name: &str) -> toml::Table {
        self.section("effects").get(name).and_then(|v| v.as_table()).cloned().unwrap_or_default()
    }
    pub fn themes(&self) -> Vec<Theme> {
        let mut all = builtin_themes();
        if let Some(t) = terminal_theme() {
            all.insert(1, t);
        }
        for (name, v) in self.section("theme") {
            let Some(t) = v.as_table() else { continue };
            let bg = t.get("bg").and_then(|x| x.as_str()).and_then(parse_hex).unwrap_or((0, 0, 0));
            let stops: Vec<Rgb> = t
                .get("colors")
                .and_then(|x| x.as_array())
                .map(|a| a.iter().filter_map(|c| c.as_str().and_then(parse_hex)).collect())
                .unwrap_or_default();
            if stops.is_empty() {
                continue;
            }
            all.retain(|x| x.name != name);
            all.push(Theme { name, bg, stops });
        }
        all
    }
}

pub const DEFAULT_CONFIG: &str = r##"# hyphen config
# every option is optional. CLI flags and -o key=value override this file.

[general]
default = "cycle"       # "cycle" = random start, you switch with n/b/tab. Or any effect name
theme = "hyphen"        # any theme name, or "auto" = each effect's own theme
fps = 30
speed = 1.0
auto_cycle = false      # auto-advance in the default mode (menu toggles this too)
transparent = false     # use the terminal's own background so opacity/blur shows through (also in the menu)
toast = true            # show effect/theme name briefly on switch
fade = 0.5              # fade in/out seconds (0 = off)
interval = 30           # seconds per effect in cycle mode
shuffle = false         # shuffle the cycle order
playlist = []           # cycle order, empty = all effects
any_key = false         # screensaver mode: any key quits
# truecolor = true      # force 24-bit colour (auto-detected from $COLORTERM)

# ----- per-effect options (all shown with defaults) -----

[effects.matrix]
# theme = "matrix"
density = 1.0
charset = "katakana"    # katakana binary hex digits ascii braille runes custom
# text = "98k"          # used with charset = "custom"
glitch = 0.02
min_length = 6
# max_length = 40
min_speed = 8
max_speed = 26

[effects.clock]
mode = "digital"        # digital analog binary
seconds = true
12h = false
date = true
scale = 2
cycle = true            # colour gradient drifts across digits
blink = true
char = "█"

[effects.bonsai]
rate = 28               # growth steps per second
size = 1.0
branchiness = 1.0
leaves = "&*@%o"
leaf_color = 0.35       # 0..1 where leaves start on the theme gradient
hold = 10               # seconds to admire before regrowing
loop = true

[effects.pipes]
count = 5
style = "light"         # light rounded heavy double ascii dots
turn = 0.15
rate = 40
length = 200
fade = 0.0              # seconds a pipe takes to fade (0 = permanent)

[effects.fire]
height = 0.65
wind = 0

[effects.rain]
density = 1.0
wind = 0.0
lightning = true

[effects.snow]
density = 1.0
wind = 0.0
accumulate = true
pile_height = 0.2
glyphs = "*·•❄❅."

[effects.stars]
count = 0               # 0 = auto
warp = 0.35
streak = 1.0

[effects.fireworks]
rate = 1.0
trail = 3.0

[effects.plasma]
zoom = 1.0
cycle = 0.05

[effects.tunnel]
segments = 12
twist = 0.4
fly = 1.2

[effects.lava]
blobs = 7

[effects.aurora]
layers = 3
stars = true
mountains = true

[effects.waves]
layers = 5
sun = true

[effects.ripple]
rate = 1.0
damping = 0.985

[effects.mandel]
zoom_speed = 0.35
iterations = 90

[effects.radar]
sweep = 1.4
blips = 8

[effects.life]
rule = "B3/S23"        # try B36/S23 (highlife), B3678/S34678 (day&night)
rate = 14
density = 0.25
max_generations = 700

[effects.sand]
flow = 3

[effects.maze]
rate = 120

[effects.boids]
# count = 60
glyph = "arrows"       # arrows dots blocks
trails = true
separation = 1.6
alignment = 1.0
cohesion = 0.8
max_speed = 22

[effects.donut]
size = 1.0
spin_x = 0.9
spin_z = 0.5

[effects.cube]
shape = "cube"         # tetra cube octa dodeca ico
size = 0.8
spin_x = 0.7
spin_y = 1.0
spin_z = 0.3
trail = 5.0

[effects.spiro]
mode = "mixed"         # mixed lissajous spiro rose
period = 14
trail = 0.9

[effects.dna]
count = 1
twist = 0.28
spin = 2.0

[effects.badapple]
fps = 20                # the clip is stored at 20, lower it for a slideshow
invert = false
fill = false            # stretch to the whole terminal instead of keeping 4:3
cycle = 0.03            # how fast the lit colour drifts (0 = steady)
start = 0               # seconds to skip into the clip

# ----- custom themes: bg + gradient from dark to bright -----

[theme.example]
bg = "#0b0618"
colors = ["#2a0f5a", "#7a2ad0", "#e03ac0", "#40d0f0", "#f0f0ff"]

# ----- hyphen info (fastfetch-style) -----

[info]
logo = "auto"           # auto, a distro name (arch debian ubuntu fedora tux hyphen), or a path to a text file
gradient = true         # colour the logo with the theme gradient
theme = "hyphen"
bars = true
modules = ["title", "sep", "os", "host", "kernel", "uptime", "packages", "shell", "de", "terminal", "cpu", "gpu", "memory", "swap", "disk", "battery", "locale", "colors"]
"##;
