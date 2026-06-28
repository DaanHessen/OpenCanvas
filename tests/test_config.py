from opencanvas.config import DEFAULT_CONFIG, deep_merge, validate_config


def test_deep_merge_preserves_unrelated_defaults():
    merged = deep_merge(DEFAULT_CONFIG, {"caption": {"margin_px": 24.0}})
    assert merged["caption"]["margin_px"] == 24.0
    assert merged["caption"]["position"] == "bottom-right"


def test_default_config_validates():
    validate_config(DEFAULT_CONFIG)
