from __future__ import annotations

from typing import Mapping, Any


def crop_loss_fraction(source_width: int, source_height: int, target_ratio: float) -> float:
    if source_width <= 0 or source_height <= 0 or target_ratio <= 0:
        return 1.0
    source_ratio = source_width / source_height
    retained = min(source_ratio / target_ratio, target_ratio / source_ratio)
    return max(0.0, min(1.0, 1.0 - retained))


def is_compatible(
    row: Mapping[str, Any],
    target_ratio: float,
    maximum_crop_fraction: float,
) -> bool:
    try:
        width = int(row["source_width"] or 0)
        height = int(row["source_height"] or 0)
    except (KeyError, TypeError, ValueError):
        return False
    return crop_loss_fraction(width, height, target_ratio) <= maximum_crop_fraction
