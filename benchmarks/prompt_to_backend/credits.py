"""Platform-credit equivalents for measured LLM spend.

Method (see README.md, Methodology):

    usd_saved_avg       = mean_usd(traditional arm) - mean_usd(ekodb arm)
    credits_saved[P]    = usd_saved_avg / usd_per_unit[P]

Each platform's rate is a dated, sourced price for one of its own units (see
assumptions/platform_rates.json). A negative saving is reported as a negative
value, never clamped to zero.
"""

from __future__ import annotations

import json
import math
import re
from dataclasses import dataclass
from pathlib import Path
from typing import Any

RATES_PATH = Path(__file__).resolve().parent / "assumptions" / "platform_rates.json"

_DATE = re.compile(r"^\d{4}-\d{2}-\d{2}$")


class RateError(ValueError):
    """Raised when the rates file is missing a field or holds an unusable value."""


@dataclass(frozen=True)
class PlatformRate:
    platform_id: str
    display_name: str
    unit_label: str
    usd_per_unit: float
    basis: str
    source_urls: tuple[str, ...]


@dataclass(frozen=True)
class RateTable:
    as_of: str
    platforms: tuple[PlatformRate, ...]


def _require(condition: bool, message: str) -> None:
    if not condition:
        raise RateError(message)


def _parse_platform(platform_id: str, entry: Any) -> PlatformRate:
    _require(isinstance(entry, dict), f"{platform_id}: entry must be an object")
    for key in ("display_name", "unit_label", "basis", "usd_per_unit", "sources"):
        _require(key in entry, f"{platform_id}: missing {key!r}")
    _require(
        isinstance(entry["display_name"], str) and entry["display_name"],
        f"{platform_id}: display_name must be a non-empty string",
    )
    _require(
        isinstance(entry["unit_label"], str) and entry["unit_label"],
        f"{platform_id}: unit_label must be a non-empty string",
    )
    _require(
        isinstance(entry["basis"], str) and entry["basis"],
        f"{platform_id}: basis must be a non-empty string",
    )
    rate = entry["usd_per_unit"]
    _require(
        isinstance(rate, (int, float))
        and not isinstance(rate, bool)
        and math.isfinite(rate)
        and rate > 0,
        f"{platform_id}: usd_per_unit must be a positive number",
    )
    sources = entry["sources"]
    _require(
        isinstance(sources, list) and sources,
        f"{platform_id}: sources must be a non-empty list",
    )
    urls: list[str] = []
    for source in sources:
        _require(
            isinstance(source, dict), f"{platform_id}: each source must be an object"
        )
        url = source.get("url", "")
        _require(
            isinstance(url, str) and url.startswith("https://"),
            f"{platform_id}: source url must be an https URL",
        )
        retrieved = source.get("retrieved", "")
        _require(
            isinstance(retrieved, str) and _DATE.match(retrieved) is not None,
            f"{platform_id}: source retrieved date must be YYYY-MM-DD",
        )
        urls.append(url)
    return PlatformRate(
        platform_id=platform_id,
        display_name=entry["display_name"],
        unit_label=entry["unit_label"],
        usd_per_unit=float(rate),
        basis=entry["basis"],
        source_urls=tuple(urls),
    )


def _reject_constant(token: str) -> float:
    """Standard JSON has no Infinity or NaN; refuse them rather than load them."""
    raise RateError(f"non-standard JSON constant {token!r} is not allowed")


def load_rates(path: Path = RATES_PATH) -> RateTable:
    """Load and validate the dated platform rates file."""
    data = json.loads(
        path.read_text(encoding="utf-8"), parse_constant=_reject_constant
    )
    _require(isinstance(data, dict), "rates file must be a JSON object")
    as_of = data.get("as_of", "")
    _require(
        isinstance(as_of, str) and _DATE.match(as_of) is not None,
        "as_of must be a YYYY-MM-DD date",
    )
    platforms = data.get("platforms")
    _require(
        isinstance(platforms, dict) and platforms,
        "platforms must be a non-empty object",
    )
    parsed = tuple(
        _parse_platform(platform_id, entry)
        for platform_id, entry in sorted(platforms.items())
    )
    return RateTable(as_of=as_of, platforms=parsed)


def credits_saved(usd_saved: float, rate: PlatformRate) -> float:
    """Convert a dollar saving into the platform's own units at its sourced price."""
    return usd_saved / rate.usd_per_unit
