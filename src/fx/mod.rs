use crate::core::*;

pub mod clock;
pub mod extra;
pub mod geo;
pub mod pixel;
pub mod rain;
pub mod sim;
pub mod video;

pub const LIST: &[(&str, &str)] = &[
    ("matrix", "falling glyph rain (cmatrix)"),
    ("clock", "big digital / analog / binary clock (tty-clock)"),
    ("bonsai", "growing bonsai tree that sheds leaves (cbonsai)"),
    ("pipes", "wandering pipes (pipes.sh)"),
    ("fire", "doom-style flames"),
    ("rain", "rainfall with splashes and lightning"),
    ("snow", "drifting snow that piles up and melts"),
    ("stars", "warp-speed starfield"),
    ("fireworks", "rockets and glowing bursts"),
    ("plasma", "classic sine plasma"),
    ("tunnel", "flying through a checkered tunnel"),
    ("lava", "metaball lava lamp"),
    ("aurora", "northern lights over mountains"),
    ("waves", "layered ocean with a sun"),
    ("ripple", "water ripple simulation"),
    ("mandel", "endless mandelbrot zoom"),
    ("radar", "sweeping radar with blips"),
    ("life", "conway's game of life (any B/S rule)"),
    ("sand", "falling sand hourglass"),
    ("maze", "maze generator and BFS solver"),
    ("boids", "flocking birds with trails"),
    ("donut", "spinning ascii torus"),
    ("cube", "rotating wireframe polyhedra"),
    ("spiro", "lissajous / spirograph / rose curves"),
    ("dna", "twisting double helix"),
    ("orbit", "planets circling a sun with glowing trails"),
    ("glitch", "corrupted data blocks and scan bars"),
    ("spectrum", "audio-visualizer style bars"),
    ("snake", "self-playing snake"),
    ("lightning", "branching lightning storm"),
    ("terrain", "synthwave sun and neon grid"),
    ("fireflies", "blinking fireflies drifting in the dark"),
    ("badapple", "the whole bad apple!! shadow art pv in 1-bit"),
];

pub fn canonical(name: &str) -> Option<&'static str> {
    let n = match name {
        "cmatrix" | "rain-matrix" => "matrix",
        "tty-clock" | "ttyclock" => "clock",
        "cbonsai" | "tree" => "bonsai",
        "pipes.sh" | "pipe" => "pipes",
        "doom" | "flame" => "fire",
        "warp" | "starfield" => "stars",
        "fractal" | "mandelbrot" => "mandel",
        "gol" | "conway" => "life",
        "torus" => "donut",
        "lissajous" | "spirograph" => "spiro",
        "helix" => "dna",
        "water" => "ripple",
        "ocean" => "waves",
        "northern-lights" => "aurora",
        "synthwave" | "retro" => "terrain",
        "visualizer" | "eq" => "spectrum",
        "solar" => "orbit",
        "storm" => "lightning",
        "bad-apple" | "bad_apple" | "apple" => "badapple",
        o => o,
    };
    LIST.iter().find(|(l, _)| *l == n).map(|(l, _)| *l)
}

pub fn make(name: &str, c: &mut Ctx) -> Option<Box<dyn Effect>> {
    Some(match canonical(name)? {
        "matrix" => Box::new(rain::Matrix::new(c)),
        "rain" => Box::new(rain::Rain::new(c)),
        "snow" => Box::new(rain::Snow::new(c)),
        "stars" => Box::new(rain::Stars::new(c)),
        "fireworks" => Box::new(rain::Fireworks::new(c)),
        "plasma" => Box::new(pixel::Plasma::new(c)),
        "fire" => Box::new(pixel::Fire::new(c)),
        "tunnel" => Box::new(pixel::Tunnel::new(c)),
        "lava" => Box::new(pixel::Lava::new(c)),
        "aurora" => Box::new(pixel::Aurora::new(c)),
        "waves" => Box::new(pixel::Waves::new(c)),
        "ripple" => Box::new(pixel::Ripple::new(c)),
        "mandel" => Box::new(pixel::Mandel::new(c)),
        "radar" => Box::new(pixel::Radar::new(c)),
        "life" => Box::new(sim::Life::new(c)),
        "sand" => Box::new(sim::Sand::new(c)),
        "maze" => Box::new(sim::Maze::new(c)),
        "boids" => Box::new(sim::Boids::new(c)),
        "pipes" => Box::new(sim::Pipes::new(c)),
        "bonsai" => Box::new(sim::Bonsai::new(c)),
        "donut" => Box::new(geo::Donut::new(c)),
        "cube" => Box::new(geo::Cube::new(c)),
        "spiro" => Box::new(geo::Spiro::new(c)),
        "dna" => Box::new(geo::Dna::new(c)),
        "clock" => Box::new(clock::Clock::new(c)),
        "orbit" => Box::new(extra::Orbit::new(c)),
        "glitch" => Box::new(extra::Glitch::new(c)),
        "spectrum" => Box::new(extra::Spectrum::new(c)),
        "snake" => Box::new(extra::Snake::new(c)),
        "lightning" => Box::new(extra::Lightning::new(c)),
        "terrain" => Box::new(extra::Terrain::new(c)),
        "fireflies" => Box::new(extra::Fireflies::new(c)),
        "badapple" => Box::new(video::BadApple::new(c)),
        _ => return None,
    })
}
