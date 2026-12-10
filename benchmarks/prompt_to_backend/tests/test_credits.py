"""Credit-conversion math and the rates-file contract."""

from __future__ import annotations

import copy
import json
import tempfile
import unittest
from pathlib import Path

from benchmarks.prompt_to_backend.credits import (
    RATES_PATH,
    PlatformRate,
    RateError,
    credits_saved,
    load_rates,
)

_VALID = {
    "schema_version": "1.0",
    "as_of": "2026-12-10",
    "platforms": {
        "example": {
            "display_name": "Example",
            "unit_label": "credit",
            "usd_per_unit": 0.5,
            "basis": "Test basis.",
            "sources": [
                {
                    "url": "https://example.com/pricing",
                    "retrieved": "2026-12-10",
                    "note": "n",
                }
            ],
        }
    },
}


def _rate(usd_per_unit: float) -> PlatformRate:
    return PlatformRate(
        platform_id="p",
        display_name="P",
        unit_label="unit",
        usd_per_unit=usd_per_unit,
        basis="b",
        source_urls=("https://example.com",),
    )


class CreditsMathTest(unittest.TestCase):
    def test_converts_dollars_at_the_platform_price(self) -> None:
        self.assertAlmostEqual(credits_saved(10.0, _rate(0.25)), 40.0)

    def test_bolt_token_unit_scales_by_price_per_token(self) -> None:
        # $2.50 per million tokens: $10 of saving is 4,000,000 tokens.
        self.assertAlmostEqual(credits_saved(10.0, _rate(0.0000025)), 4_000_000.0)

    def test_negative_saving_stays_negative(self) -> None:
        self.assertAlmostEqual(credits_saved(-2.0, _rate(0.25)), -8.0)

    def test_zero_saving_is_zero(self) -> None:
        self.assertEqual(credits_saved(0.0, _rate(0.25)), 0.0)


class LoadRatesTest(unittest.TestCase):
    def test_committed_rates_file_loads_all_three_platforms(self) -> None:
        table = load_rates(RATES_PATH)
        self.assertEqual(table.as_of, "2026-12-10")
        self.assertEqual(
            [platform.platform_id for platform in table.platforms],
            ["bolt", "cursor", "lovable"],
        )
        by_id = {platform.platform_id: platform for platform in table.platforms}
        self.assertAlmostEqual(by_id["lovable"].usd_per_unit, 0.25)
        self.assertAlmostEqual(by_id["bolt"].usd_per_unit, 0.0000025)
        self.assertAlmostEqual(by_id["cursor"].usd_per_unit, 1.0)
        for platform in table.platforms:
            self.assertTrue(platform.source_urls)
            for url in platform.source_urls:
                self.assertTrue(url.startswith("https://"), url)

    def _load_mutated(self, mutate) -> None:
        data = copy.deepcopy(_VALID)
        mutate(data)
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "rates.json"
            path.write_text(json.dumps(data), encoding="utf-8")
            load_rates(path)

    def test_valid_fixture_loads(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "rates.json"
            path.write_text(json.dumps(_VALID), encoding="utf-8")
            table = load_rates(path)
        self.assertEqual(table.platforms[0].usd_per_unit, 0.5)

    def test_rejects_each_invalid_field(self) -> None:
        cases = {
            "bad as_of": lambda d: d.update(as_of="10/12/2026"),
            "missing platforms": lambda d: d.pop("platforms"),
            "zero price": lambda d: d["platforms"]["example"].update(usd_per_unit=0),
            "negative price": lambda d: d["platforms"]["example"].update(
                usd_per_unit=-1
            ),
            "boolean price": lambda d: d["platforms"]["example"].update(
                usd_per_unit=True
            ),
            "no sources": lambda d: d["platforms"]["example"].update(sources=[]),
            "http source": lambda d: d["platforms"]["example"]["sources"][0].update(
                url="http://example.com"
            ),
            "bad retrieved date": lambda d: d["platforms"]["example"]["sources"][
                0
            ].update(retrieved="yesterday"),
            "missing basis": lambda d: d["platforms"]["example"].pop("basis"),
        }
        for name, mutate in cases.items():
            with self.subTest(case=name), self.assertRaises(RateError):
                self._load_mutated(mutate)


if __name__ == "__main__":
    unittest.main()
