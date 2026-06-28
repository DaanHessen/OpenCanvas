from __future__ import annotations

import json
import os
import subprocess
import shutil
import tomllib
from copy import deepcopy
from pathlib import Path
from typing import Any

from .paths import AppPaths

DEFAULT_CONFIG_TOML = """\
[display]
width = 0
height = 0
render_scale = 2.0
monitor = ""

[provider]
name = "cleveland"

[selection]
mode = "aspect_only"
max_crop_percent = 8.0
min_source_long_edge = 2400
history_size = 5000

[caption]
enabled = true
position = "bottom-right"
font_family = "JetBrainsMonoNL Nerd Font"
title_size_px = 15.0
meta_size_px = 11.5
margin_px = 12.0
padding_x_px = 12.0
padding_y_px = 9.0
line_gap_px = 4.0
radius_px = 7.0
border_width_px = 1.0
max_width_ratio = 0.34
opacity = 246
background = "#1a1b26"
border = "#414868"
title_color = "#c0caf5"
meta_color = "#a9b1d6"
show_artist = true
show_date = true
show_place = false
show_museum = false

[wallpaper]
backend = "auto"
fit = "fill"
transition_duration = 2.0
custom_command = ""

[schedule]
daily_time = "08:00"
notify = true

[download]
max_gb = 5.0
request_delay_seconds = 0.55
"""

DEFAULT_CONFIG = tomllib.loads(DEFAULT_CONFIG_TOML)


def deep_merge(base: dict[str, Any], override: dict[str, Any]) -> dict[str, Any]:
    result = deepcopy(base)
    for key, value in override.items():
        if isinstance(value, dict) and isinstance(result.get(key), dict):
            result[key] = deep_merge(result[key], value)
        else:
            result[key] = value
    return result


def ensure_config(paths: AppPaths) -> None:
    paths.ensure()
    if not paths.config_file.exists():
        paths.config_file.write_text(DEFAULT_CONFIG_TOML, encoding="utf-8")
        migrate_legacy_config(paths)


def load_config(paths: AppPaths) -> dict[str, Any]:
    ensure_config(paths)
    with paths.config_file.open("rb") as handle:
        user = tomllib.load(handle)
    config = deep_merge(DEFAULT_CONFIG, user)
    validate_config(config)
    return config


def validate_config(config: dict[str, Any]) -> None:
    selection = config["selection"]
    crop = float(selection["max_crop_percent"])
    if not 0 <= crop <= 45:
        raise ValueError("selection.max_crop_percent must be between 0 and 45")

    caption = config["caption"]
    if caption["position"] not in {
        "top-left", "top-right", "bottom-left", "bottom-right"
    }:
        raise ValueError("caption.position is invalid")

    if not 0.10 <= float(caption["max_width_ratio"]) <= 0.90:
        raise ValueError("caption.max_width_ratio must be between 0.10 and 0.90")

    backend = str(config["wallpaper"]["backend"])
    allowed = {
        "auto", "awww", "swww", "hyprpaper", "swaybg", "waypaper",
        "gnome", "cinnamon", "mate", "kde", "xfce", "feh", "nitrogen", "xwallpaper", "custom",
    }
    if backend not in allowed:
        raise ValueError(f"wallpaper.backend must be one of: {', '.join(sorted(allowed))}")


def migrate_legacy_config(paths: AppPaths) -> None:
    if not paths.legacy_config_file.exists():
        return
    try:
        old = json.loads(paths.legacy_config_file.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return

    replacements: dict[str, str] = {
        "max_crop_percent": "max_crop_percent",
        "font_family": "font_family",
        "card_opacity": "opacity",
        "card_max_width_ratio": "max_width_ratio",
        "daily_time": "daily_time",
        "transition_duration": "transition_duration",
        "notify": "notify",
        "min_source_long_edge": "min_source_long_edge",
        "history_size": "history_size",
    }

    text = paths.config_file.read_text(encoding="utf-8")
    for old_key, new_key in replacements.items():
        if old_key not in old:
            continue
        value = old[old_key]
        formatted = json.dumps(value)
        text = _replace_toml_assignment(text, new_key, formatted)
    paths.config_file.write_text(text, encoding="utf-8")


def _replace_toml_assignment(text: str, key: str, value: str) -> str:
    lines = text.splitlines()
    for index, line in enumerate(lines):
        if line.strip().startswith(f"{key} ="):
            lines[index] = f"{key} = {value}"
            break
    return "\n".join(lines) + "\n"


def show_config(paths: AppPaths) -> str:
    ensure_config(paths)
    return paths.config_file.read_text(encoding="utf-8")


def reset_config(paths: AppPaths, force: bool = False) -> None:
    paths.ensure()
    if paths.config_file.exists() and not force:
        raise FileExistsError(f"Config already exists: {paths.config_file}")
    paths.config_file.write_text(DEFAULT_CONFIG_TOML, encoding="utf-8")


def edit_config(paths: AppPaths) -> int:
    ensure_config(paths)
    editor = os.environ.get("VISUAL") or os.environ.get("EDITOR")
    if not editor:
        for candidate in ("micro", "nano", "vim", "vi"):
            if shutil.which(candidate):
                editor = candidate
                break
    if not editor:
        raise RuntimeError("Set $VISUAL or $EDITOR before using `opencanvas config edit`")
    return subprocess.call([editor, str(paths.config_file)])
