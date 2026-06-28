# Configuration reference

OpenCanvas stores its user configuration at `~/.config/opencanvas/config.toml`.
Run `opencanvas config init` to create it, `opencanvas config edit` to open it,
and `opencanvas config validate` after manual changes.

All caption dimensions are expressed in display pixels. The renderer multiplies
them by `display.render_scale`, so increasing render quality does not change the
visible size of the caption.

## Display

- `width`, `height`: use `0` for automatic detection.
- `render_scale`: internal render multiplier; `2.0` is a crisp default.
- `monitor`: optional output name for backends that support it.

## Selection

- `mode`: currently `aspect_only`.
- `max_crop_percent`: maximum source area lost by a centered fill crop.
- `min_source_long_edge`: reject low-resolution assets before rotation.
- `history_size`: number of recently shown paintings kept out of rotation.

## Caption

The caption can be disabled, moved to any corner, recolored, resized, or
expanded to include place and museum metadata.

Supported positions:

- `top-left`
- `top-right`
- `bottom-left`
- `bottom-right`

Colors are six-digit hexadecimal strings.

## Wallpaper backends

`wallpaper.backend = "auto"` chooses an available backend appropriate to the
current desktop. Explicit values include:

- `awww`, `swww`, `hyprpaper`, `swaybg`, `waypaper`
- `gnome`, `cinnamon`, `mate`, `kde`, `xfce`
- `feh`, `nitrogen`, `xwallpaper`
- `custom`

A custom command is split without invoking a shell and must contain `{path}`:

```toml
[wallpaper]
backend = "custom"
custom_command = "my-wallpaper-command --fill {path}"
```
