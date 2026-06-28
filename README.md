# OpenCanvas

OpenCanvas turns public-domain museum paintings into a daily desktop wallpaper without destroying the original composition.

The default selection policy only downloads works whose aspect ratio closely matches the active display. Instead of guessing where to crop a portrait, icon, manuscript page, or landscape, OpenCanvas rejects works that would lose more than a configurable percentage of their image area.

## Features

- Public-domain paintings from the Cleveland Museum of Art Open Access API
- High-resolution 3,400 px print assets
- Aspect-ratio filtering before download
- Daily rotation without repeats
- Compact, configurable title/artist/date caption
- Offline local catalog and image cache
- User-level systemd timer
- Automatic migration from the earlier `museum-wallpaper` prototype
- Backends for:
  - `swww` and `awww`
  - Hyprpaper
  - Swaybg
  - Waypaper
  - GNOME
  - KDE Plasma
  - XFCE
  - `feh`, Nitrogen, and Xwallpaper
  - Any custom shell command

## Install from this repository

The included installer copies a self-contained OpenCanvas runtime into your
XDG data directory and creates `~/.local/bin/opencanvas`. It does not modify
the system Python installation or invoke pip against Arch's externally managed
Python environment:

```bash
sudo pacman -S --needed python-pillow
./install.sh
```

For users who already have `pipx`:

```bash
pipx install .
```

For development:

```bash
python -m venv --system-site-packages .venv
. .venv/bin/activate
python -m pip install -e '.[dev]' --no-build-isolation
```

## First run

```bash
opencanvas doctor
opencanvas bootstrap --count 100 --max-gb 5
opencanvas apply --force
opencanvas install --time 08:00
```

OpenCanvas automatically imports the existing catalog and state from:

```text
~/.local/share/museum-wallpaper/
```

It does not copy large image files. Imported catalog entries continue to reference the original cached images.

## Configuration

The configuration file is generated at:

```text
~/.config/opencanvas/config.toml
```

Create or reset an example file:

```bash
opencanvas config init
```

Open it in your editor:

```bash
opencanvas config edit
```

Every visual value is expressed in display pixels. OpenCanvas scales those values when it renders above native resolution.

Important settings:

```toml
[selection]
mode = "aspect_only"
max_crop_percent = 8.0
min_source_long_edge = 2400

[caption]
enabled = true
position = "bottom-right"
title_size_px = 15.0
meta_size_px = 11.5
margin_px = 12.0
padding_x_px = 12.0
padding_y_px = 9.0
line_gap_px = 4.0
max_width_ratio = 0.34
background = "#1a1b26"
border = "#414868"
title_color = "#c0caf5"
meta_color = "#a9b1d6"

[wallpaper]
backend = "auto"
custom_command = ""
```

A custom backend command may use `{path}`:

```toml
[wallpaper]
backend = "custom"
custom_command = "my-wallpaper-tool --set {path}"
```

## Useful commands

```bash
opencanvas apply --force       # choose another compatible painting
opencanvas rerender            # redraw the current caption
opencanvas current             # show complete metadata
opencanvas current --open      # open the museum page
opencanvas reject-current      # remove the current work from rotation
opencanvas stats               # show library statistics
opencanvas cleanup             # remove old rendered files
opencanvas uninstall           # remove only the systemd units
```

## Selection policy

For a fill crop, the fraction retained is determined from the source and target aspect ratios. With the default `max_crop_percent = 8.0`, at least 92% of the original painting remains visible.

This is intentionally conservative. A wallpaper manager should not silently remove a subject's head, a religious icon's central figure, or the visual balance of a scroll painting.

## Data and licensing

OpenCanvas itself is MIT licensed.

The Cleveland Museum of Art makes eligible images and metadata available under CC0 through its Open Access program. OpenCanvas downloads those assets directly; paintings are not bundled into this repository.

## Development

```bash
python -m pip install -e '.[dev]'
pytest
ruff check .
```

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the module layout and [docs/CONFIGURATION.md](docs/CONFIGURATION.md) for the complete customization reference.
