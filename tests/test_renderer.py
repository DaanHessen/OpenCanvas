from pathlib import Path

from PIL import Image

from opencanvas.renderer import render


class Artwork(dict):
    pass


def test_renderer_creates_requested_canvas(tmp_path: Path):
    source = tmp_path / "source.jpg"
    target = tmp_path / "target.jpg"
    Image.new("RGB", (1600, 1000), "white").save(source)
    config = {
        "display": {"width": 800, "height": 500, "render_scale": 1.0, "monitor": ""},
        "caption": {
            "enabled": False,
            "position": "bottom-right",
            "font_family": "DejaVu Sans",
            "title_size_px": 16.0,
            "meta_size_px": 12.0,
            "margin_px": 18.0,
            "padding_x_px": 12.0,
            "padding_y_px": 9.0,
            "line_gap_px": 5.0,
            "radius_px": 7.0,
            "border_width_px": 1.0,
            "max_width_ratio": 0.3,
            "opacity": 246,
            "background": "#1a1b26",
            "border": "#414868",
            "title_color": "#c0caf5",
            "meta_color": "#a9b1d6",
            "show_artist": True,
            "show_date": True,
            "show_place": False,
            "show_museum": False,
        },
    }
    artwork = Artwork(
        title="Test",
        artist="Artist",
        artwork_date="1900",
        place="",
        museum="Museum",
    )
    assert render(source, target, artwork, config) == (800, 500)
    with Image.open(target) as image:
        assert image.size == (800, 500)
