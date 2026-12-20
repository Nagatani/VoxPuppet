#!/usr/bin/env python3
"""
VoxPuppet Layered Avatar Builder

Converts AI-generated chroma-key green (#00FF00) avatar images into a ready-to-use
VoxPuppet layered avatar folder with automatic pupil/eye-mask/blink/mouth extraction.

Required input files in <input_dir>:
  - idle.(jpg|jpeg|png|webp)    : Neutral open-eyes, closed-mouth base image
  - sclera.(jpg|jpeg|png|webp)  : Same image with irises/pupils removed (white sclera only)

Optional input files in <input_dir>:
  - talk.(jpg|jpeg|png|webp)           : Mouth open speaking
  - blink.(jpg|jpeg|png|webp)          : Eyes closed blinking (or idle_blink.*)
  - expr_happy.(jpg|jpeg|png|webp)     : Happy expression
  - expr_surprised.(jpg|jpeg|png|webp) : Surprised expression
  - expr_angry.(jpg|jpeg|png|webp)     : Angry expression
  - expr_<custom>.(jpg|jpeg|png|webp)  : Any additional custom expression

Requirements:
  - Python 3 (standard library only)
  - ffmpeg on PATH (used for chroma-keying, despill, and resizing)
  - cwebp on PATH (optional; outputs .webp if present, otherwise .png)

Usage:
  python3 scripts/build-layered-avatar.py <input_dir> <output_avatar_dir> [--name "My Avatar"] [--size 640]
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import struct
import subprocess
import sys
import tempfile
import zlib
from collections import deque

INPUT_EXTS = (".png", ".jpg", ".jpeg", ".webp")


def find_input(input_dir: str, stems: tuple[str, ...]) -> str | None:
    for stem in stems:
        for ext in INPUT_EXTS:
            path = os.path.join(input_dir, stem + ext)
            if os.path.isfile(path):
                return path
    return None


def load_chroma_rgba(image_path: str, size: int, similarity: float, blend: float) -> bytearray:
    cmd = [
        "ffmpeg",
        "-v",
        "error",
        "-i",
        image_path,
        "-vf",
        (
            f"format=rgba,"
            f"chromakey=0x00FF00:{similarity}:{blend},"
            f"despill=green:mix=0.5,"
            f"scale={size}:{size}:flags=lanczos"
        ),
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgba",
        "-",
    ]
    raw = subprocess.check_output(cmd)
    if len(raw) != size * size * 4:
        raise RuntimeError(f"Unexpected RGBA buffer size for {image_path}")
    return bytearray(raw)


def write_png(path: str, rgba: bytearray, size: int) -> None:
    raw = bytearray()
    stride = size * 4
    for y in range(size):
        raw.append(0)
        raw.extend(rgba[y * stride : (y + 1) * stride])

    def chunk(tag: bytes, data: bytes) -> bytes:
        return (
            struct.pack(">I", len(data))
            + tag
            + data
            + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
        )

    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    png = (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(bytes(raw), 6))
        + chunk(b"IEND", b"")
    )
    with open(path, "wb") as f:
        f.write(png)


def save_image(out_dir: str, stem: str, rgba: bytearray, size: int, use_webp: bool) -> str:
    if not use_webp:
        out_path = os.path.join(out_dir, f"{stem}.png")
        write_png(out_path, rgba, size)
        return out_path

    with tempfile.NamedTemporaryFile(suffix=".png", delete=False) as tmp:
        tmp_png = tmp.name
    try:
        write_png(tmp_png, rgba, size)
        out_path = os.path.join(out_dir, f"{stem}.webp")
        subprocess.check_call(
            ["cwebp", "-quiet", "-q", "90", "-alpha_q", "98", tmp_png, "-o", out_path]
        )
        return out_path
    finally:
        if os.path.exists(tmp_png):
            os.remove(tmp_png)


def find_components(mask: bytearray, size: int, x0: int, y0: int, x1: int, y1: int) -> list[list[int]]:
    visited = bytearray(size * size)
    comps: list[list[int]] = []
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            idx = y * size + x
            if mask[idx] and not visited[idx]:
                comp = []
                q = deque([(x, y)])
                visited[idx] = 1
                while q:
                    cx, cy = q.popleft()
                    comp.append(cy * size + cx)
                    for nx, ny in ((cx - 1, cy), (cx + 1, cy), (cx, cy - 1), (cx, cy + 1)):
                        if x0 <= nx <= x1 and y0 <= ny <= y1:
                            nidx = ny * size + nx
                            if mask[nidx] and not visited[nidx]:
                                visited[nidx] = 1
                                q.append((nx, ny))
                comps.append(comp)
    comps.sort(key=len, reverse=True)
    return comps


def comp_bbox(comp: list[int], size: int) -> tuple[int, int, int, int]:
    xs = [idx % size for idx in comp]
    ys = [idx // size for idx in comp]
    return min(xs), min(ys), max(xs), max(ys)


def fill_holes(mask: bytearray, size: int, x0: int, y0: int, x1: int, y1: int) -> bytearray:
    visited = bytearray(size * size)
    q: deque[tuple[int, int]] = deque()
    for x in range(x0, x1 + 1):
        for y in (y0, y1):
            idx = y * size + x
            if not mask[idx] and not visited[idx]:
                visited[idx] = 1
                q.append((x, y))
    for y in range(y0, y1 + 1):
        for x in (x0, x1):
            idx = y * size + x
            if not mask[idx] and not visited[idx]:
                visited[idx] = 1
                q.append((x, y))
    while q:
        cx, cy = q.popleft()
        for nx, ny in ((cx - 1, cy), (cx + 1, cy), (cx, cy - 1), (cx, cy + 1)):
            if x0 <= nx <= x1 and y0 <= ny <= y1:
                idx = ny * size + nx
                if not mask[idx] and not visited[idx]:
                    visited[idx] = 1
                    q.append((nx, ny))
    out = bytearray(mask)
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            idx = y * size + x
            if not visited[idx]:
                out[idx] = 1
    return out


def dilate(mask: bytearray, size: int, x0: int, y0: int, x1: int, y1: int, radius: int) -> bytearray:
    out = bytearray(mask)
    for _ in range(radius):
        cur = bytearray(out)
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                if cur[y * size + x]:
                    for dy in (-1, 0, 1):
                        for dx in (-1, 0, 1):
                            nx, ny = x + dx, y + dy
                            if x0 <= nx <= x1 and y0 <= ny <= y1:
                                out[ny * size + nx] = 1
    return out


def box_blur_alpha(
    alpha_f: list[float], size: int, x0: int, y0: int, x1: int, y1: int, passes: int = 1
) -> list[float]:
    cur = list(alpha_f)
    for _ in range(passes):
        nxt = list(cur)
        for y in range(max(1, y0), min(size - 1, y1)):
            for x in range(max(1, x0), min(size - 1, x1)):
                s = 0.0
                for dy in (-1, 0, 1):
                    row = (y + dy) * size
                    s += cur[row + x - 1] + cur[row + x] + cur[row + x + 1]
                nxt[y * size + x] = s / 9.0
        cur = nxt
    return cur


def clamp(v: int, lo: int, hi: int) -> int:
    return max(lo, min(hi, v))


def main() -> None:
    parser = argparse.ArgumentParser(
        description="Build a VoxPuppet layered avatar with automatic pupil & eye_mask extraction."
    )
    parser.add_argument("input_dir", help="Directory containing idle.*, sclera.*, talk.*, blink.*, expr_*.*")
    parser.add_argument("output_dir", help="Destination avatar directory (e.g. avatars/my-avatar)")
    parser.add_argument("--name", default=None, help="Display name in avatar.json")
    parser.add_argument("--size", type=int, default=640, help="Output square resolution (default: 640)")
    parser.add_argument("--similarity", type=float, default=0.22, help="Chroma-key similarity (default: 0.22)")
    parser.add_argument("--blend", type=float, default=0.08, help="Chroma-key edge blend (default: 0.08)")
    parser.add_argument("--png", action="store_true", help="Force PNG output instead of WebP")
    args = parser.parse_args()

    if shutil.which("ffmpeg") is None:
        sys.exit("Error: ffmpeg is required on PATH.")

    use_webp = (not args.png) and (shutil.which("cwebp") is not None)
    size = args.size

    idle_path = find_input(args.input_dir, ("idle",))
    sclera_path = find_input(args.input_dir, ("sclera", "eyes_sclera"))
    if not idle_path or not sclera_path:
        sys.exit(
            "Error: input_dir must contain both 'idle.(png|jpg|webp)' and 'sclera.(png|jpg|webp)'."
        )

    os.makedirs(args.output_dir, exist_ok=True)
    print(f"Loading base images ({size}x{size})...")
    idle = load_chroma_rgba(idle_path, size, args.similarity, args.blend)
    sclera = load_chroma_rgba(sclera_path, size, args.similarity, args.blend)

    # 1. Save sclera-only base
    save_image(args.output_dir, "base", sclera, size, use_webp)

    # 2. Auto-detect the two eye regions from idle vs sclera difference
    diff_mask = bytearray(size * size)
    for y in range(size):
        for x in range(size):
            idx = y * size + x
            i = idx * 4
            if idle[i + 3] < 200 or sclera[i + 3] < 200:
                continue
            d = abs(idle[i] - sclera[i]) + abs(idle[i + 1] - sclera[i + 1]) + abs(idle[i + 2] - sclera[i + 2])
            if d > 45:
                diff_mask[idx] = 1

    eye_comps = [c for c in find_components(diff_mask, size, 0, 0, size - 1, size - 1) if len(c) >= 40]
    if len(eye_comps) < 2:
        sys.exit("Error: Could not auto-detect two eyes from idle vs sclera diff.")

    pad_x = int(size * 0.055)
    pad_y = int(size * 0.045)
    eye_boxes = []
    for comp in eye_comps[:2]:
        bx0, by0, bx1, by1 = comp_bbox(comp, size)
        eye_boxes.append((
            clamp(bx0 - pad_x, 1, size - 2),
            clamp(by0 - pad_y, 1, size - 2),
            clamp(bx1 + pad_x, 1, size - 2),
            clamp(by1 + pad_y, 1, size - 2),
        ))

    # 3. Extract eye_mask (white sclera interior inside each eye box)
    eye_mask_bin = bytearray(size * size)
    for x0, y0, x1, y1 in eye_boxes:
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                i = (y * size + x) * 4
                r, g, b, a = sclera[i], sclera[i + 1], sclera[i + 2], sclera[i + 3]
                if a > 200 and r > 180 and g > 175 and b > 175 and (r - b) < 26 and abs(r - g) < 20:
                    eye_mask_bin[y * size + x] = 1
        comps = find_components(eye_mask_bin, size, x0, y0, x1, y1)
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                eye_mask_bin[y * size + x] = 0
        if comps:
            for idx in comps[0]:
                eye_mask_bin[idx] = 1
        eye_mask_bin = fill_holes(eye_mask_bin, size, x0, y0, x1, y1)

    all_ex0 = min(b[0] for b in eye_boxes)
    all_ey0 = min(b[1] for b in eye_boxes)
    all_ex1 = max(b[2] for b in eye_boxes)
    all_ey1 = max(b[3] for b in eye_boxes)

    eye_mask_f = box_blur_alpha(
        [1.0 if b else 0.0 for b in eye_mask_bin], size, all_ex0, all_ey0, all_ex1, all_ey1, passes=1
    )
    eye_mask_rgba = bytearray(size * size * 4)
    for idx in range(size * size):
        a = int(max(0, min(255, round(eye_mask_f[idx] * 255))))
        if a > 0:
            eye_mask_rgba[idx * 4 + 3] = a
    save_image(args.output_dir, "eye_mask", eye_mask_rgba, size, use_webp)

    # 4. Extract pupils (preserving interior specular highlights via hole-fill)
    pupil_bin = bytearray(size * size)
    for x0, y0, x1, y1 in eye_boxes:
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                idx = y * size + x
                if eye_mask_bin[idx] and diff_mask[idx]:
                    pupil_bin[idx] = 1
        comps = find_components(pupil_bin, size, x0, y0, x1, y1)
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                pupil_bin[y * size + x] = 0
        if comps:
            for idx in comps[0]:
                pupil_bin[idx] = 1
        pupil_bin = fill_holes(pupil_bin, size, x0, y0, x1, y1)

    pupil_alpha = box_blur_alpha(
        [1.0 if b else 0.0 for b in pupil_bin], size, all_ex0, all_ey0, all_ex1, all_ey1, passes=1
    )
    pupils_rgba = bytearray(size * size * 4)
    for idx in range(size * size):
        a = int(max(0, min(255, round(pupil_alpha[idx] * 255))))
        if a > 0:
            i = idx * 4
            pupils_rgba[i : i + 3] = idle[i : i + 3]
            pupils_rgba[i + 3] = a
    save_image(args.output_dir, "pupils", pupils_rgba, size, use_webp)
    print(f"Extracted eye_mask ({sum(eye_mask_bin)} px) and pupils ({sum(pupil_bin)} px).")

    # 5. Optional: eyes_blink
    blink_path = find_input(args.input_dir, ("blink", "idle_blink", "eyes_blink"))
    if blink_path:
        blink = load_chroma_rgba(blink_path, size, args.similarity, args.blend)
        bx0 = clamp(all_ex0 - 10, 1, size - 2)
        by0 = clamp(all_ey0 - 10, 1, size - 2)
        bx1 = clamp(all_ex1 + 10, 1, size - 2)
        by1 = clamp(all_ey1 + 10, 1, size - 2)
        blink_bin = bytearray(size * size)
        for y in range(by0, by1 + 1):
            for x in range(bx0, bx1 + 1):
                idx = y * size + x
                i = idx * 4
                d = abs(blink[i] - sclera[i]) + abs(blink[i + 1] - sclera[i + 1]) + abs(blink[i + 2] - sclera[i + 2])
                if eye_mask_bin[idx] or d > 28:
                    blink_bin[idx] = 1
        blink_bin = dilate(blink_bin, size, bx0, by0, bx1, by1, 4)
        blink_alpha = box_blur_alpha(
            [1.0 if b else 0.0 for b in blink_bin], size, bx0, by0, bx1, by1, passes=2
        )
        blink_rgba = bytearray(size * size * 4)
        for idx in range(size * size):
            a = int(max(0, min(255, round(blink_alpha[idx] * 255))))
            if a > 0:
                i = idx * 4
                blink_rgba[i : i + 3] = blink[i : i + 3]
                blink_rgba[i + 3] = a
        save_image(args.output_dir, "eyes_blink", blink_rgba, size, use_webp)
        print("Extracted eyes_blink.")

    # 6. Optional: mouth_open (auto-detected below the eye region)
    talk_path = find_input(args.input_dir, ("talk", "mouth_open"))
    if talk_path:
        talk = load_chroma_rgba(talk_path, size, args.similarity, args.blend)
        eyes_cx = (all_ex0 + all_ex1) // 2
        eye_span = max(20, all_ex1 - all_ex0)
        mx0 = clamp(eyes_cx - int(eye_span * 0.35), 1, size - 2)
        mx1 = clamp(eyes_cx + int(eye_span * 0.35), 1, size - 2)
        my0 = clamp(all_ey1 + int(size * 0.04), 1, size - 2)
        my1 = clamp(all_ey1 + int(size * 0.16), 1, size - 2)

        mouth_bin = bytearray(size * size)
        for y in range(my0, my1 + 1):
            for x in range(mx0, mx1 + 1):
                idx = y * size + x
                i = idx * 4
                d = abs(talk[i] - idle[i]) + abs(talk[i + 1] - idle[i + 1]) + abs(talk[i + 2] - idle[i + 2])
                if d > 25:
                    mouth_bin[idx] = 1
        comps = find_components(mouth_bin, size, mx0, my0, mx1, my1)
        for y in range(my0, my1 + 1):
            for x in range(mx0, mx1 + 1):
                mouth_bin[y * size + x] = 0
        if comps:
            for idx in comps[0]:
                mouth_bin[idx] = 1
        mouth_bin = dilate(mouth_bin, size, mx0, my0, mx1, my1, 3)
        mouth_alpha = box_blur_alpha(
            [1.0 if b else 0.0 for b in mouth_bin], size, mx0, my0, mx1, my1, passes=2
        )
        mouth_rgba = bytearray(size * size * 4)
        for idx in range(size * size):
            a = int(max(0, min(255, round(mouth_alpha[idx] * 255))))
            if a > 0:
                i = idx * 4
                mouth_rgba[i : i + 3] = talk[i : i + 3]
                mouth_rgba[i + 3] = a
        save_image(args.output_dir, "mouth_open", mouth_rgba, size, use_webp)
        print(f"Extracted mouth_open ({sum(mouth_bin)} px).")

    # 7. Optional: expr_*.(png|jpg|webp) full expression overrides
    for entry in sorted(os.listdir(args.input_dir)):
        stem, ext = os.path.splitext(entry)
        if ext.lower() not in INPUT_EXTS or not stem.startswith("expr_"):
            continue
        expr_rgba = load_chroma_rgba(
            os.path.join(args.input_dir, entry), size, args.similarity, args.blend
        )
        save_image(args.output_dir, stem, expr_rgba, size, use_webp)
        print(f"Converted expression {stem}.")

    # 8. Write avatar.json with natural pupil-focused tracking settings
    avatar_name = args.name or os.path.basename(os.path.abspath(args.output_dir))
    config = {
        "name": avatar_name,
        "mode": "layered",
        "animation": {
            "idleBob": True,
            "idleBobAmplitude": 2.0,
            "talkBounce": 4.5,
        },
        "tracking": {
            "tiltDeg": 1.2,
            "backHair": {"x": -2.0, "y": -1.0},
            "base": {"x": 1.5, "y": 1.0},
            "eyes": {"x": 1.5, "y": 1.0},
            "pupils": {"x": 12.5, "y": 7.0},
            "mouth": {"x": 1.5, "y": 1.0},
            "frontHair": {"x": 2.5, "y": 1.5},
        },
    }
    with open(os.path.join(args.output_dir, "avatar.json"), "w", encoding="utf-8") as f:
        json.dump(config, f, ensure_ascii=False, indent=2)
        f.write("\n")

    print(f"Done! Ready-to-use avatar written to: {args.output_dir}")


if __name__ == "__main__":
    main()
