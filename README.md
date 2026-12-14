<p align="center"><img src="docs/brand/hyphen-logo.png" width="360" alt="hyphen"></p>

terminal animations in one small binary. cmatrix, tty-clock, cbonsai, pipes.sh and fastfetch are all in here, plus 28 more that i wanted on my screen and couldn't find. 33 effects in total.

![aurora](docs/img/aurora.png)

one rust binary, no ncurses, about 1 MB. truecolor with a 256 color fallback, and it can use your terminal's real background so opacity and blur show through.

## install

```
git clone https://github.com/whoevenisxeno/hyphen
cd hyphen
cargo build --release
cp target/release/hyphen ~/.local/bin/
```

no sudo anywhere. cargo can also install it straight from GitHub:

```
cargo install --git https://github.com/whoevenisxeno/hyphen
```

for fish, `extras/fish/functions/hy.fish` is a tiny wrapper that gives you a short `hy` command. copy it to `~/.config/fish/functions/`.

## use

```
hyphen                  random effect, you switch with n / b
hyphen bonsai           one effect
hyphen cycle -e 20      rotate every 20 seconds
hyphen random -a        shuffled screensaver, any key quits
hyphen fire -t ice -T   theme and transparent background
hyphen matrix -o charset=binary -o density=1.5
hyphen info             fetch with a themed logo (-l animates it)
```

keys: `tab` menu, `n` `b` next/prev, `t` `T` theme, `+` `-` speed, `p` pause, `r` restart, `h` hud, `?` help, `q` quit.

## first run

the first time it starts it asks which theme you want, with the background changing live as you move.

![theme picker](docs/img/picker.png)

`hyphen --pick-theme` shows it again.

## the menu

`tab` opens it. pick an effect, search with `/`, and change theme, speed, auto cycle, interval, fade, name toast, transparent background and fps with the arrow keys. choices are remembered in `~/.config/hyphen/state.toml`.

![menu](docs/img/menu.png)

## effects

all 33, in the order they appear in the menu:

1. **matrix**: falling glyph rain. katakana, binary, hex, braille, runes or your own text (cmatrix)
2. **clock**: big clock, digital, analog or binary (tty-clock)
3. **bonsai**: grows a bonsai tree, sheds its leaves, grows another (cbonsai)
4. **pipes**: pipes that wander and turn, six line styles (pipes.sh)
5. **fire**: doom style flames
6. **rain**: rainfall with splashes, wind and lightning flashes
7. **snow**: drifting snow that piles up on the ground and melts
8. **stars**: warp speed starfield
9. **fireworks**: rockets and glowing bursts with trails
10. **plasma**: classic sine plasma
11. **tunnel**: flying through a checkered tunnel
12. **lava**: metaball lava lamp
13. **aurora**: northern lights over mountains
14. **waves**: layered ocean with a sun
15. **ripple**: water ripples from random drops
16. **mandel**: endless mandelbrot zoom
17. **radar**: sweeping radar with blips
18. **life**: conway's game of life, any B/S rule
19. **sand**: falling sand that piles up and drains
20. **maze**: generates a maze then solves it
21. **boids**: flocking birds with trails
22. **donut**: spinning ascii torus
23. **cube**: rotating wireframe polyhedra: tetra, cube, octa, dodeca, ico
24. **spiro**: lissajous, spirograph and rose curves
25. **dna**: twisting double helix
26. **orbit**: planets circling a sun, glowing trails
27. **glitch**: corrupted data blocks and scan bars
28. **spectrum**: audio visualizer style bars
29. **snake**: a snake that plays itself
30. **lightning**: branching lightning storm
31. **terrain**: synthwave sun and neon grid
32. **fireflies**: blinking fireflies drifting in the dark
33. **badapple**: the whole bad apple!! shadow art pv, all 3:39 of it, in 1-bit

`hyphen list` prints the same list in your terminal.

| | |
|---|---|
| ![terrain](docs/img/terrain.png) | ![bonsai](docs/img/bonsai.png) |

## themes

21 built in when your terminal supports color queries, 20 otherwise. `hyphen` is the default, `xeno` goes black into purple into pink, and `terminal` is built from your own terminal colors (see below). `hyphen themes` prints swatches. ### terminal theme

pick `terminal` and hyphen asks your terminal for its background, foreground and ansi colors, then builds the gradient from your palette, so it always matches whatever color scheme you already use. this uses the standard OSC 4/10/11 queries. kitty, ghostty, alacritty, foot, wezterm and most others answer them. if yours does not, the theme just does not show up. with `transparent` on, the background is your real terminal background.

### custom themes

add your own in the config:

```toml
[theme.mine]
bg = "#0b0618"
colors = ["#2a0f5a", "#7a2ad0", "#e03ac0", "#40d0f0", "#f0f0ff"]
```

## config

`hyphen config init` writes `~/.config/hyphen/config.toml` with every option and its default. any option can also be set for one run with `-o key=value`. menu choices live in `state.toml` next to it and win over the config file, and command line flags win over both.

## transparent background

turn on `transparent` (menu, config, or `-T`) and hyphen stops painting the background, so your terminal's opacity or blur shows through. effects that fill the whole screen (plasma, lava and friends) stay solid, the rest float over your wallpaper.

## notes

- needs truecolor for the good look. kitty, ghostty, alacritty, foot and wezterm are all fine.
- linux only for now, `info` reads /proc and /sys.
- katakana and braille need a font that has them.

## credits

all the code here is written from scratch, nothing is copied. but a lot of the ideas are not mine:

- **matrix** is [cmatrix](https://github.com/abishekvashok/cmatrix), and the newer [neo](https://github.com/st3w/neo) for the truecolor take.
- **clock** is [tty-clock](https://github.com/xorg62/tty-clock).
- **bonsai** is [cbonsai](https://gitlab.com/jallbrit/cbonsai) by jallbrit.
- **pipes** is [pipes.sh](https://github.com/pipeseroni/pipes.sh) by pipeseroni.
- **info** is [fastfetch](https://github.com/fastfetch-cli/fastfetch), which came from neofetch.
- **fire** follows the doom fire algorithm, as written up by [fabien sanglard](https://fabiensanglard.net/doom_fire_psx/).
- **donut** is andy sloane's [donut.c](https://www.a1k0n.net/2011/07/20/donut-math.html).
- **boids** is craig reynolds' flocking model, **life** is conway's game, **mandel** is the mandelbrot set.
- **badapple** plays the shadow art pv by anira (song by alstroemeria records, vocals nomico, from touhou). the frames ship as 96x72 1-bit data, hysteresis thresholded, run-length coded and deflated to 397 KiB, unpacked by a small inflate in `src/fx/video.rs`. regenerate the blob from your own copy of the video with `tools/encode-badapple.py`. no audio, this is a terminal.
- **ripple** is the classic two buffer water ripple (hugo elias), **lava** is metaballs, **plasma**, **tunnel** and **stars** are old demoscene effects, **sand** is falling sand games, **snake** and **maze** are textbook, and **terrain** is the outrun / synthwave look.
- themes **dracula**, **nord**, **gruvbox**, **rose** (rose pine) and **catppuccin** use colors from those projects' palettes.
- built on [crossterm](https://github.com/crossterm-rs/crossterm) and [toml](https://github.com/toml-rs/toml).

the rest (orbit, glitch, spectrum, lightning, fireflies, waves, aurora, radar, spiro, dna, cube, fireworks, rain, snow) are just things that looked good in a terminal.

MIT licensed.
