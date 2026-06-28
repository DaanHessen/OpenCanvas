from __future__ import annotations

import json
import re
import shutil
import subprocess
from pathlib import Path
from typing import Any

from PIL import Image, ImageDraw, ImageFont, ImageOps


def detect_display(config: dict[str, Any]) -> tuple[int, int]:
    display = config["display"]
    width = int(display.get("width") or 0)
    height = int(display.get("height") or 0)
    scale = float(display.get("render_scale") or 1.0)
    if width > 0 and height > 0:
        return round(width * scale), round(height * scale)

    if shutil.which("hyprctl"):
        try:
            result = subprocess.run(
                ["hyprctl", "-j", "monitors"],
                text=True,
                capture_output=True,
                timeout=5,
                check=False,
            )
            monitors = json.loads(result.stdout)
            if monitors:
                focused = next((m for m in monitors if m.get("focused")), monitors[0])
                width = int(focused.get("width") or 1920)
                height = int(focused.get("height") or 1200)
                if int(focused.get("transform") or 0) in {1, 3, 5, 7}:
                    width, height = height, width
                return round(width * scale), round(height * scale)
        except Exception:
            pass

    if shutil.which("xrandr"):
        try:
            result = subprocess.run(
                ["xrandr", "--current"],
                text=True,
                capture_output=True,
                timeout=5,
                check=False,
            )
            match = re.search(r" connected primary (\d+)x(\d+)", result.stdout)
            if not match:
                match = re.search(r" connected (\d+)x(\d+)", result.stdout)
            if match:
                return round(int(match.group(1)) * scale), round(int(match.group(2)) * scale)
        except Exception:
            pass

    return round(1920 * scale), round(1200 * scale)


def _font_file(pattern: str) -> str | None:
    if not shutil.which("fc-match"):
        return None
    result = subprocess.run(
        ["fc-match", "-f", "%{file}\n", pattern],
        text=True,
        capture_output=True,
        timeout=5,
        check=False,
    )
    candidate = result.stdout.strip().splitlines()[0] if result.stdout.strip() else ""
    return candidate if candidate and Path(candidate).exists() else None


def _fonts(config: dict[str, Any]) -> tuple[str, str]:
    family = str(config["caption"]["font_family"])
    regular = _font_file(family) or _font_file("DejaVu Sans")
    bold = _font_file(f"{family}:style=Bold") or _font_file("DejaVu Sans:style=Bold")
    if not regular or not bold:
        raise RuntimeError("No suitable system font was found through fontconfig")
    return regular, bold


def _rgba(value: str, alpha: int = 255) -> tuple[int, int, int, int]:
    raw = str(value).lstrip("#")
    if not re.fullmatch(r"[0-9a-fA-F]{6}", raw):
        raise ValueError(f"Invalid colour: {value}")
    return int(raw[:2], 16), int(raw[2:4], 16), int(raw[4:], 16), alpha


def _text_size(draw: ImageDraw.ImageDraw, text: str, font: ImageFont.FreeTypeFont) -> tuple[int, int]:
    box = draw.textbbox((0, 0), text, font=font)
    return box[2] - box[0], box[3] - box[1]


def _wrap(
    draw: ImageDraw.ImageDraw,
    text: str,
    font: ImageFont.FreeTypeFont,
    max_width: int,
    max_lines: int,
) -> list[str]:
    words = text.split()
    if not words:
        return []
    lines: list[str] = []
    current = words.pop(0)
    while words:
        candidate = f"{current} {words[0]}"
        if _text_size(draw, candidate, font)[0] <= max_width:
            current = candidate
            words.pop(0)
            continue
        lines.append(current)
        if len(lines) >= max_lines - 1:
            current = " ".join(words)
            words.clear()
            break
        current = words.pop(0)
    lines.append(current)
    lines = lines[:max_lines]
    last = lines[-1]
    while _text_size(draw, last, font)[0] > max_width and len(last) > 3:
        last = last[:-2].rstrip() + "…"
    lines[-1] = last
    return lines


def render(
    source_path: Path,
    target_path: Path,
    artwork: Any,
    config: dict[str, Any],
) -> tuple[int, int]:
    canvas_size = detect_display(config)
    with Image.open(source_path) as source:
        canvas = ImageOps.fit(
            ImageOps.exif_transpose(source).convert("RGB"),
            canvas_size,
            method=Image.Resampling.LANCZOS,
            centering=(0.5, 0.5),
        )

    if bool(config["caption"].get("enabled", True)):
        canvas = _caption(canvas, artwork, config)

    target_path.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(
        target_path,
        format="JPEG",
        quality=94,
        subsampling=0,
        optimize=True,
        progressive=True,
    )
    return canvas_size


def _caption(image: Image.Image, artwork: Any, config: dict[str, Any]) -> Image.Image:
    caption = config["caption"]
    display_scale = float(config["display"].get("render_scale") or 1.0)
    regular_file, bold_file = _fonts(config)

    title_font = ImageFont.truetype(
        bold_file,
        max(16, round(float(caption["title_size_px"]) * display_scale)),
    )
    meta_font = ImageFont.truetype(
        regular_file,
        max(12, round(float(caption["meta_size_px"]) * display_scale)),
    )

    image = image.convert("RGBA")
    overlay = Image.new("RGBA", image.size, (0, 0, 0, 0))
    draw = ImageDraw.Draw(overlay)
    width, height = image.size

    margin = round(float(caption["margin_px"]) * display_scale)
    padding_x = round(float(caption["padding_x_px"]) * display_scale)
    padding_y = round(float(caption["padding_y_px"]) * display_scale)
    line_gap = round(float(caption["line_gap_px"]) * display_scale)
    radius = round(float(caption["radius_px"]) * display_scale)
    border_width = max(1, round(float(caption["border_width_px"]) * display_scale))
    max_width = round(width * float(caption["max_width_ratio"]))
    text_width = max_width - padding_x * 2

    title = str(artwork["title"] or "Untitled")
    meta_parts: list[str] = []
    if caption.get("show_artist", True) and artwork["artist"]:
        meta_parts.append(str(artwork["artist"]))
    if caption.get("show_date", True) and artwork["artwork_date"]:
        meta_parts.append(str(artwork["artwork_date"]))
    if caption.get("show_place", False) and artwork["place"]:
        meta_parts.append(str(artwork["place"]))
    if caption.get("show_museum", False) and artwork["museum"]:
        meta_parts.append(str(artwork["museum"]))
    meta = "  ·  ".join(meta_parts)

    title_lines = _wrap(draw, title, title_font, text_width, 2)
    meta_lines = _wrap(draw, meta, meta_font, text_width, 1) if meta else []

    title_line_gap = max(2, round(2 * display_scale))
    title_width = max((_text_size(draw, line, title_font)[0] for line in title_lines), default=1)
    meta_width = max((_text_size(draw, line, meta_font)[0] for line in meta_lines), default=0)
    card_width = min(max_width, max(title_width, meta_width) + padding_x * 2)

    title_height = sum(_text_size(draw, line, title_font)[1] for line in title_lines)
    title_height += max(0, len(title_lines) - 1) * title_line_gap
    meta_height = sum(_text_size(draw, line, meta_font)[1] for line in meta_lines)
    card_height = padding_y * 2 + title_height
    if meta_lines:
        card_height += line_gap + meta_height

    position = str(caption["position"])
    left = position.endswith("left")
    top = position.startswith("top")
    x0 = margin if left else width - margin - card_width
    y0 = margin if top else height - margin - card_height
    x1, y1 = x0 + card_width, y0 + card_height

    opacity = max(0, min(255, int(caption["opacity"])))
    background = _rgba(str(caption["background"]), opacity)
    border = _rgba(str(caption["border"]), 230)
    title_color = _rgba(str(caption["title_color"]), 255)
    meta_color = _rgba(str(caption["meta_color"]), 255)

    shadow = max(2, round(1.5 * display_scale))
    draw.rounded_rectangle(
        (x0 + shadow, y0 + shadow, x1 + shadow, y1 + shadow),
        radius=radius,
        fill=(0, 0, 0, 62),
    )
    draw.rounded_rectangle(
        (x0, y0, x1, y1),
        radius=radius,
        fill=background,
        outline=border,
        width=border_width,
    )

    tx, ty = x0 + padding_x, y0 + padding_y
    for index, line in enumerate(title_lines):
        draw.text((tx, ty), line, font=title_font, fill=title_color)
        ty += _text_size(draw, line, title_font)[1]
        if index < len(title_lines) - 1:
            ty += title_line_gap
    if meta_lines:
        ty += line_gap
        draw.text((tx, ty), meta_lines[0], font=meta_font, fill=meta_color)

    image.alpha_composite(overlay)
    return image.convert("RGB")
