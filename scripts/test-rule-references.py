"""Exercise offline rule extraction and citation parsing."""

import importlib.util
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("rule_references", ROOT / "scripts/check-rule-references.py")
guard = importlib.util.module_from_spec(spec)
spec.loader.exec_module(guard)
SECTION = chr(167)


class Expressions(unittest.TestCase):
    def test_lists_ranges_and_relative_suffixes(self):
        cases = {
            "4-7-9/10": ["4-7-9", "4-7-10"],
            "4-7-9／10": ["4-7-9", "4-7-10"],
            "2-2-3 … 2-2-6": ["2-2-3", "2-2-4", "2-2-5", "2-2-6"],
            "3-4-7-3～8": ["3-4-7-3", "3-4-7-4", "3-4-7-5", "3-4-7-6", "3-4-7-7", "3-4-7-8"],
            "15-7-4/-5": ["15-7-4", "15-7-5"],
            "15-4-1-1/-1-2": ["15-4-1-1", "15-4-1-2"],
            "15-11-2-3-2/-3-3": ["15-11-2-3-2", "15-11-2-3-3"],
            f"11-5-1-1 / {SECTION}13": ["11-5-1-1", "13"],
            f"15-3-3 … {SECTION} 15-3-4": ["15-3-3", "15-3-4"],
            f"15-3-3 … {SECTION}\t15-3-4": ["15-3-3", "15-3-4"],
            "15-1-6, 15-4-1-1": ["15-1-6", "15-4-1-1"],
        }
        for text, expected in cases.items():
            with self.subTest(text=text):
                actual, end = guard.expression(text)
                self.assertEqual(actual, expected)
                self.assertEqual(end, len(text))

    def test_bad_ranges_do_not_expand_or_hide_endpoints(self):
        for text in ["4-7-10～9", "4-7-1～5-1-3", "4-7-1～99999", "4-7/-4-7", "4-7--1", "4.7",
                     "1-1～", "1-1/--999", "1-1/-", "1-1-", "1-1 through", "-1"]:
            with self.subTest(text=text), self.assertRaises(ValueError):
                guard.expression(text)

    def test_offline_rules_ignore_history_and_reject_incomplete_input(self):
        self.assertEqual(guard.official_ids("1-1. Current\n更新履歴\n9-9. Old"), {"1", "1-1"})
        for text in ("1-1. Missing history", "\n更新履歴", "1-1. Rule\n1-1. Duplicate\n更新履歴"):
            with self.assertRaises(ValueError):
                guard.official_ids(text)


if __name__ == "__main__":
    unittest.main()
