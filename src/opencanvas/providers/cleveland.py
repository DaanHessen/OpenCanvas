from __future__ import annotations

import json
import time
import urllib.parse
import urllib.request
from typing import Any

from ..selection import crop_loss_fraction

API_URL = "https://openaccess-api.clevelandart.org/api/artworks/"
USER_AGENT = "OpenCanvas/0.1 (+https://github.com/DaanHessen/OpenCanvas)"


def _clean(value: Any, fallback: str = "") -> str:
    if value is None:
        return fallback
    text = " ".join(str(value).split())
    return text or fallback


class ClevelandProvider:
    name = "cleveland"

    def build_url(self, *, skip: int, limit: int, highlight: bool = False) -> str:
        params: dict[str, Any] = {
            "type": "Painting",
            "has_image": 1,
            "skip": max(0, skip),
            "limit": max(1, min(1000, limit)),
        }
        if highlight:
            params["highlight"] = 1
        return f"{API_URL}?{urllib.parse.urlencode(params)}&cc0"

    def fetch_page(
        self,
        *,
        skip: int,
        limit: int,
        target_ratio: float,
        maximum_crop_fraction: float,
        highlight: bool = False,
    ) -> tuple[list[dict[str, Any]], int]:
        request = urllib.request.Request(
            self.build_url(skip=skip, limit=limit, highlight=highlight),
            headers={"User-Agent": USER_AGENT, "Accept": "application/json"},
        )
        with urllib.request.urlopen(request, timeout=45) as response:
            payload = json.load(response)
        records = payload.get("data") or []
        total = int((payload.get("info") or {}).get("total") or 0)
        normalized: list[dict[str, Any]] = []
        for record in records:
            artwork = self.normalize(
                record,
                target_ratio=target_ratio,
                maximum_crop_fraction=maximum_crop_fraction,
            )
            if artwork:
                normalized.append(artwork)
        return normalized, total

    def normalize(
        self,
        record: dict[str, Any],
        *,
        target_ratio: float,
        maximum_crop_fraction: float,
    ) -> dict[str, Any] | None:
        if _clean(record.get("share_license_status")).upper() != "CC0":
            return None
        if _clean(record.get("type")).casefold() != "painting":
            return None

        images = record.get("images") or {}
        print_image = images.get("print") or {}
        image_url = _clean(print_image.get("url"))
        try:
            width = int(print_image.get("width") or 0)
            height = int(print_image.get("height") or 0)
        except (TypeError, ValueError):
            return None
        if not image_url or width <= 0 or height <= 0:
            return None
        if crop_loss_fraction(width, height, target_ratio) > maximum_crop_fraction:
            return None

        source_id = _clean(record.get("id"))
        if not source_id:
            return None

        creators = record.get("creators") or []
        artist = "Unknown artist"
        for creator in creators:
            if isinstance(creator, dict):
                artist = _clean(
                    creator.get("description") or creator.get("name"),
                    artist,
                )
                if artist != "Unknown artist":
                    break

        culture = record.get("culture") or []
        if isinstance(culture, list):
            place = ", ".join(_clean(value) for value in culture if _clean(value))
        else:
            place = _clean(culture)

        return {
            "key": f"cma:{source_id}",
            "source": "cma",
            "source_id": source_id,
            "title": _clean(record.get("title"), "Untitled"),
            "artist": artist,
            "artwork_date": _clean(record.get("creation_date") or record.get("date_text")),
            "place": place,
            "museum": "Cleveland Museum of Art",
            "object_url": _clean(record.get("url")),
            "image_url": image_url,
            "source_width": width,
            "source_height": height,
            "is_highlight": 1 if record.get("is_highlight") else 0,
        }

    @staticmethod
    def polite_delay(seconds: float) -> None:
        time.sleep(max(0.0, seconds))
