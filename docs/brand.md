# hyphen brand

## idea

a hyphen is the smallest thing on the keyboard that still does a job: it joins. so the mark is a dash that is moving, with the light it leaves behind it, the same way a phosphor screen holds an afterimage.

## mark

a thick dash, bright at the leading right edge, trailing off to the left in stepped blocks. in the terminal it is always the same eight characters:

```
░░▒▒▓▓██
```

rules:

- the bright end always points right, the trail always fades to the left. never mirror it.
- the trail is stepped (dither blocks), never a smooth blur.
- the mark can stand alone, or sit left of the word `hyphen`, never above it.

## wordmark

`hyphen`, lowercase, JetBrains Mono regular. no bold, no italics, no custom lettering.

## colors

taken from the default theme, in order of the trail:

| | |
|---|---|
| void | `#000000` |
| deep | `#12002b` |
| indigo | `#3b1d8f` |
| violet | `#7c4dff` |
| orchid | `#d946ef` |
| hot | `#ff5fb0` |
| paper | `#ffe6f4` |

background is always void. the bright end of the mark is paper, the tail is deep.

## voice

short, dry, lowercase. say what a thing does. no exclamation marks, no emoji, no hype words.

## logo prompt

```
A minimal logo for a command line tool called "hyphen". The mark is a single horizontal dash, a thick bar about four times as wide as it is tall, drawn as if it is moving to the right and leaving an afterimage. The right end is solid, almost white pink (#ffe6f4) with a very slight rounded corner. Behind it, to the left, the bar continues as five stepped segments of equal width that fade in discrete steps, like dithered terminal block characters: pink (#ff5fb0), orchid (#d946ef), violet (#7c4dff), indigo (#3b1d8f), then nearly invisible deep purple (#12002b). The steps are hard edged, not smooth, and slightly separated by thin gaps, like pixels. Flat vector, no gradients inside a segment, no glow, no blur, no 3D, no shadow. Pure black (#000000) background, the mark centered with a lot of empty space around it. Next to it on the right, or below it for a square version, the word "hyphen" in lowercase in a clean monospace typeface like JetBrains Mono regular, off white (#ffe6f4), medium size, nothing else on the canvas. No icons, no robots, no sparkles, no neon sign effect. Deliver a 1:1 version with the word below the mark, and a version of just the mark on a transparent background.
```

short version for an icon: "a thick horizontal dash moving right, solid pale pink leading end, trailing left as five hard-edged pixel steps fading from pink to violet to near black, flat vector, pure black background, square, minimal".
