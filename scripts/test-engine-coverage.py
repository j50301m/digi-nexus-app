#!/usr/bin/env python3
"""Exercise the trace consumer through its enforcing CLI entry point."""
import contextlib
import importlib.util
import io
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("coverage_gate", Path(__file__).with_name("engine-coverage.py"))
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)


class PersistentCoverage(unittest.TestCase):
    def run_gate(self, records, flags=(), extra_cards=()):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            trace = root / "trace.tsv"
            trace.write_text("".join(f"card_test\t0\t{kind}\t{key}\t{detail}\n" for kind, key, detail in records))
            output = io.StringIO()
            with (patch.object(sys, "argv", ["engine-coverage.py", str(trace), *flags]),
                  patch.object(gate, "card_paths", return_value={number: gate.ROOT / f"{number}.rs" for number in ("AD1-012", *extra_cards)}),
                  contextlib.redirect_stdout(output), contextlib.redirect_stderr(output)):
                status = gate.main()
            return status, output.getvalue()

    def test_mixed_card_requires_each_persistent_entry(self):
        records = [("REG", "AD1-012", '["handler", "rules"]'),
                   ("UNIV", "AD1-012#0", "OnPlay"),
                   ("UNIV", "AD1-012#p0", "Inherited"),
                   ("UNIV", "AD1-012#p1", "Top"),
                   ("OP", "AD1-012#0", "Draw"),
                   ("FLD", "AD1-012", "rules"),
                   ("MOD", "AD1-012#p0", "persistent")]
        complete = records + [("MOD", "AD1-012#p1", "persistent")]
        status, output = self.run_gate(records)
        self.assertEqual(status, 1)
        self.assertIn("AD1-012#p1", output)
        self.assertEqual(self.run_gate(complete)[0], 0)
        self.assertEqual(self.run_gate(complete + [("MOD", "AD1-012#p99", "persistent")])[0], 1)

    def test_persistent_cannot_vouch_for_handler(self):
        records = [("REG", "AD1-012", '["handler", "rules"]'), ("UNIV", "AD1-012#0", "OnPlay"),
                   ("UNIV", "AD1-012#p0", "Inherited"),
                   ("FLD", "AD1-012", "rules"), ("MOD", "AD1-012#p0", "persistent")]
        status, output = self.run_gate(records)
        self.assertEqual(status, 1)
        self.assertIn("AD1-012#0", output)
        self.assertIn("0 of 1 exercised", output)

    def test_each_dimension_requires_its_own_execution_without_exemptions(self):
        records = [("REG", "AD1-012", '["handler", "rules"]'),
                   ("UNIV", "AD1-012#0", "OnPlay"),
                   ("UNIV", "AD1-012#1", "WhenAttacking"),
                   ("UNIV", "AD1-012#p0", "Inherited"),
                   ("OP", "AD1-012#0", "Draw"), ("OP", "AD1-012#1", "Draw"),
                   ("FLD", "AD1-012", "rules"), ("MOD", "AD1-012#p0", "persistent")]
        self.assertEqual(self.run_gate(records)[0], 0)
        for missing in [("FLD", "AD1-012"), ("OP", "AD1-012#0"), ("MOD", "AD1-012#p0")]:
            with self.subTest(missing=missing):
                partial = [row for row in records if row[:2] != missing]
                # Keep a trace of a different persistent when testing missing coverage.
                if missing[0] == "MOD":
                    partial += [("UNIV", "AD1-012#p1", "Inherited"), ("MOD", "AD1-012#p1", "persistent")]
                self.assertEqual(self.run_gate(partial)[0], 1)
        for flag in [("--list", "old.tsv"), ("--enforce-box",), ("--enforce-mod",)]:
            with self.subTest(flag=flag), self.assertRaises(SystemExit) as caught:
                self.run_gate(records, flags=flag)
            self.assertEqual(caught.exception.code, 2)
        status, output = self.run_gate(records[:-1] + [("MOD", "AD1-012#p9", "persistent")], flags=("--census",))
        self.assertEqual(status, 0)
        self.assertIn("REPORT ONLY", output)

    def test_missing_persistent_population_is_not_a_pass(self):
        with self.assertRaisesRegex(SystemExit, "no persistent entries"):
            self.run_gate([("REG", "AD1-012", '["handler", "rules"]'), ("UNIV", "AD1-012#0", "OnPlay"),
                           ("FLD", "AD1-012", "rules"), ("OP", "AD1-012#0", "Draw"),
                           ("MOD", "AD1-012#p0", "persistent")])

    def test_registry_population_is_required_and_is_not_execution(self):
        records = [("REG", "AD1-012", '["handler", "rules"]'),
                   ("UNIV", "AD1-012#0", "OnPlay"),
                   ("UNIV", "AD1-012#p0", "Inherited"),
                   ("MOD", "AD1-012#p0", "persistent")]
        status, output = self.run_gate(records)
        self.assertEqual(status, 1)
        self.assertIn("0 of 1 exercised", output)
        for payload in ('""', '{}', '["handler", "handler"]'):
            with self.subTest(payload=payload), self.assertRaisesRegex(SystemExit, "invalid REG"):
                self.run_gate([("REG", "AD1-012", payload), *records[1:]])
        with self.assertRaisesRegex(SystemExit, "REG population differs"):
            self.run_gate(records + [("REG", "MISSING-001", '[]')])

    def test_keyword_only_token_does_not_claim_a_card_program_ran(self):
        records = [("REG", "AD1-012", '["handler", "rules"]'),
                   ("REG", "BT23-Hinukamuy", '[]'),
                   ("UNIV", "AD1-012#0", "OnPlay"),
                   ("UNIV", "AD1-012#p0", "Inherited"),
                   ("OP", "AD1-012#0", "Draw"),
                   ("FLD", "AD1-012", "rules"),
                   ("MOD", "AD1-012#p0", "persistent"),
                   ("OP", "BT23-Hinukamuy#kw", "Alliance")]
        self.assertEqual(self.run_gate(records, extra_cards=("BT23-Hinukamuy",))[0], 0)
        status, output = self.run_gate(records[:-1] + [("OP", "BT23-Hinukamuy#0", "Draw")], extra_cards=("BT23-Hinukamuy",))
        self.assertEqual(status, 1)
        self.assertIn("records name a box the registry does not have", output)

    def test_a_keyword_cannot_vouch_for_the_same_cards_unrun_handler(self):
        records = [("REG", "AD1-012", '["handler", "rules"]'),
                   ("UNIV", "AD1-012#0", "OnPlay"),
                   ("UNIV", "AD1-012#p0", "Inherited"),
                   ("FLD", "AD1-012", "rules"),
                   ("MOD", "AD1-012#p0", "persistent"),
                   ("OP", "AD1-012#kw", "Alliance")]
        status, output = self.run_gate(records)
        self.assertEqual(status, 1)
        self.assertIn("0 of 1 exercised", output.split("── field dimension")[0])


if __name__ == "__main__":
    unittest.main()
