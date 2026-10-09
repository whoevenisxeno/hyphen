#!/usr/bin/env python3
"""Turn a video into the 1-bit frame blob that the badapple effect plays.

usage: encode-badapple.py <video> [out] [--w 96] [--h 72] [--fps 20]

needs ffmpeg and numpy. the blob is a header plus a raw-deflate stream of
per-frame run-length data, decoded by the inflate in src/fx/video.rs.
"""
import subprocess
import sys
import zlib

import numpy as np

MAGIC = b"HYBA2"


def read_gray(path, w, h, fps):
    cmd = ["ffmpeg", "-v", "error", "-i", path,
           "-vf", f"fps={fps},scale={w}:{h}:flags=area,format=gray",
           "-f", "rawvideo", "-pix_fmt", "gray", "-"]
    p = subprocess.Popen(cmd, stdout=subprocess.PIPE)
    n = w * h
    frames = []
    while True:
        buf = p.stdout.read(n)
        if len(buf) < n:
            break
        frames.append(np.frombuffer(buf, np.uint8).reshape(h, w).astype(np.int16))
    p.stdout.close()
    if p.wait() != 0:
        sys.exit("ffmpeg failed")
    return frames


def threshold(gray, lo=100, hi=156):
    """hysteresis: pixels only flip on a clear change, which keeps edges from
    shimmering and makes the inter-frame deltas far smaller."""
    prev = np.zeros(gray[0].shape, bool)
    out = []
    for g in gray:
        cur = np.where(g >= hi, True, np.where(g <= lo, False, prev))
        out.append(cur)
        prev = cur
    return out


def varint(v, o):
    while True:
        b = v & 0x7F
        v >>= 7
        if v:
            o.append(b | 0x80)
        else:
            o.append(b)
            return


def rle(bits):
    flat = bits.reshape(-1)
    edges = np.flatnonzero(np.diff(flat))
    runs = np.diff(np.concatenate(([-1], edges, [len(flat) - 1])))
    out = bytearray()
    if flat[0]:
        varint(0, out)
    for r in runs:
        varint(int(r), out)
    return out


def encode(frames):
    body = bytearray()
    prev = np.zeros(frames[0].shape, bool)
    keys = 0
    for f in frames:
        delta = rle(f ^ prev)
        key = rle(f)
        if len(key) <= len(delta):
            payload, mode = key, 1
            keys += 1
        else:
            payload, mode = delta, 0
        varint(len(payload) * 2 + mode, body)
        body += payload
        prev = f
    return bytes(body), keys


def main():
    args = []
    opt = {}
    rest = sys.argv[1:]
    i = 0
    while i < len(rest):
        if rest[i].startswith("--"):
            if i + 1 >= len(rest):
                sys.exit(f"missing value for {rest[i]}")
            opt[rest[i][2:]] = rest[i + 1]
            i += 2
        else:
            args.append(rest[i])
            i += 1
    if not args:
        sys.exit(__doc__)

    src = args[0]
    out = args[1] if len(args) > 1 else "assets/badapple.bin"
    w = int(opt.get("w", 96))
    h = int(opt.get("h", 72))
    fps = int(opt.get("fps", 20))

    frames = threshold(read_gray(src, w, h, fps))
    if not frames:
        sys.exit("no frames decoded")
    body, keys = encode(frames)
    head = bytearray(MAGIC)
    head.append(0)
    for v in (w, h, fps, len(frames), len(body)):
        varint(v, head)
    blob = bytes(head) + zlib.compress(body, 9)[2:-4]
    with open(out, "wb") as f:
        f.write(blob)
    print(f"{out}: {w}x{h} @{fps}fps, {len(frames)} frames, "
          f"{len(body) / 1024:.0f} KiB rle -> {len(blob) / 1024:.0f} KiB deflated "
          f"({keys} keyframes)")


if __name__ == "__main__":
    main()
