#!/usr/bin/env python3
"""Exercise the real catalog builder without compiling the full engine."""
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
HELPER = ROOT / 'crates/engine-core/build_support/catalog.rs'
SPEC = importlib.util.spec_from_file_location('catalog_source', ROOT / 'scripts/catalog-source.py')
SOURCE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(SOURCE)
GLUE = '''macro_rules! items {
    ($($module:ident($owner:literal) {})*) => {
        pub const ALL: &[&str] = &[$($owner),*];
    };
}
'''


class CatalogAssembly(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        (ROOT / '.scratch').mkdir(exist_ok=True)
        cls.workspace = tempfile.TemporaryDirectory(prefix='catalog-tests-中文-', dir=ROOT / '.scratch')
        cls.base = Path(cls.workspace.name)
        source = cls.base / 'assemble.rs'
        source.write_text(f'''#[path = {json.dumps(str(HELPER), ensure_ascii=False)}] mod catalog;
fn main() {{
    let args: Vec<_> = std::env::args().collect();
    if let Err(error) = catalog::generate(args[1].as_ref(), "data".as_ref(), "glue.rs".as_ref(), "items", args[2].as_ref()) {{
        eprintln!("{{error}}"); std::process::exit(1);
    }}
}}
''')
        cls.binary = cls.base / 'assemble'
        subprocess.run(['rustc', '--edition=2024', str(source), '-o', str(cls.binary)], check=True)

    @classmethod
    def tearDownClass(cls):
        cls.workspace.cleanup()

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(dir=self.base)
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.data = self.root / 'data'
        self.out = self.root / 'out'
        self.data.mkdir()
        self.out.mkdir()
        (self.root / 'glue.rs').write_text(GLUE)
        # Creation order deliberately differs from the manifest order.
        (self.data / 'b.inc').write_text('second("second") {}\n')
        (self.data / 'a.inc').write_text('first("first") {}\n')
        (self.data / 'order.txt').write_text('a.inc\nb.inc\n')

    def assemble(self, succeeds=True):
        result = subprocess.run([str(self.binary), str(self.root), str(self.out)], text=True, capture_output=True)
        self.assertEqual(result.returncode == 0, succeeds, result.stdout + result.stderr)
        return result

    def test_order_bytes_determinism_and_mapping(self):
        result = self.assemble()
        generated = self.out / 'items_catalog_data.rs'
        self.assertEqual(generated.read_bytes(), b'items! {\nfirst("first") {}\nsecond("second") {}\n}\n')
        first = generated.read_bytes(), generated.with_suffix('.sources.tsv').read_bytes()
        self.assemble()
        self.assertEqual(first, (generated.read_bytes(), generated.with_suffix('.sources.tsv').read_bytes()))
        self.assertEqual(SOURCE.locate(generated, 2), ('data/a.inc', 1))
        self.assertEqual(SOURCE.locate(generated, 3), ('data/b.inc', 1))
        for line in (0, 1, 4, 99):
            with self.assertRaises(ValueError):
                SOURCE.locate(generated, line)
        self.assertIn('rerun-if-changed=' + str(self.data), result.stdout)
        for name in ('order.txt', 'a.inc', 'b.inc'):
            self.assertIn('rerun-if-changed=' + str(self.data / name), result.stdout)
        (self.data / 'order.txt').write_text('b.inc\na.inc\n')
        self.assemble()
        self.assertIn('second("second") {}\nfirst', generated.read_text())

    def test_manifest_rejections(self):
        for content in ('', '\n', 'a.inc\na.inc\n', '../a.inc\n', '/a.inc\n', 'a.inc\n', 'a.inc\nb.inc', 'a.inc\r\nb.inc\r\n', '\ufeffa.inc\nb.inc\n', 'a.inc\nb.inc\n\n', 'a.rs\n', 'missing.inc\n'):
            with self.subTest(content=repr(content)):
                (self.data / 'order.txt').write_bytes(content.encode())
                self.assemble(False)
        (self.data / 'order.txt').unlink()
        self.assemble(False)

    def test_fragment_and_inventory_rejections(self):
        original = (self.data / 'a.inc').read_bytes()
        for content in (b'', b'\n', b'// no declarations\n', b'\xff\n', b'first("first") {}', b'first("first") {}\r\n', b'\xef\xbb\xbffirst("first") {}\n', b'first("first") {\n', b'first("first") {} garbage\n'):
            with self.subTest(content=content):
                (self.data / 'a.inc').write_bytes(content)
                result = self.assemble(False)
                if content == b'first("first") {\n':
                    self.assertIn('data/a.inc:', result.stderr)
        (self.data / 'a.inc').write_bytes(original)
        extra = self.data / 'unlisted.inc'
        extra.write_text('extra("extra") {}\n')
        self.assertIn('unlisted', self.assemble(False).stderr)
        extra.unlink()
        (self.data / 'a.inc').unlink()
        self.assemble(False)
        (self.data / 'a.inc').symlink_to(self.data / 'b.inc')
        self.assemble(False)
        (self.data / 'a.inc').unlink()
        (self.data / 'a.inc').mkdir()
        self.assemble(False)

    def test_symlinked_manifest_and_directory_are_rejected(self):
        manifest = self.data / 'order.txt'
        saved = self.root / 'saved.txt'
        manifest.rename(saved)
        manifest.symlink_to(saved)
        self.assemble(False)
        manifest.unlink()
        saved.rename(manifest)
        real = self.root / 'real-data'
        self.data.rename(real)
        self.data.symlink_to(real, target_is_directory=True)
        self.assemble(False)

    def test_original_matcher_is_required(self):
        (self.root / 'glue.rs').write_text('// missing matcher\n')
        self.assertIn('original macro matcher', self.assemble(False).stderr)

    def test_source_map_rejects_malformed_ranges(self):
        generated = self.out / 'bad.rs'
        for content in ('', 'unknown\n', 'catalog-sources-v1\n3\t4\tdata/a.inc\n', 'catalog-sources-v1\n2\t1\tdata/a.inc\n', 'catalog-sources-v1\n2\t2\tdata/a.inc\n2\t3\tdata/b.inc\n'):
            generated.with_suffix('.sources.tsv').write_text(content)
            with self.subTest(content=content), self.assertRaises(ValueError):
                SOURCE.locate(generated, 2)

    def test_semantic_rust_error_can_be_located(self):
        (self.data / 'a.inc').write_text('first(23) {}\n')
        self.assemble()
        generated = self.out / 'items_catalog_data.rs'
        source = self.root / 'semantic.rs'
        source.write_text(f'include!({json.dumps(str(self.root / "glue.rs"), ensure_ascii=False)});\ninclude!({json.dumps(str(generated), ensure_ascii=False)});\n')
        result = subprocess.run(['rustc', '--edition=2024', '--crate-type=lib', '--emit=metadata', '--error-format=json', str(source), '-o', str(self.out / 'semantic.rmeta')], text=True, capture_output=True)
        self.assertNotEqual(result.returncode, 0)
        errors = [json.loads(line) for line in result.stderr.splitlines()]
        spans = [span for error in errors if error.get('code', {}) and error['code']['code'] == 'E0308' for span in error['spans'] if span['is_primary'] and Path(span['file_name']) == generated]
        self.assertTrue(spans, result.stderr)
        self.assertEqual(SOURCE.locate(generated, spans[0]['line_start']), ('data/a.inc', 1))

    def test_cargo_rebuilds_when_catalog_inputs_change(self):
        (self.root / 'Cargo.toml').write_text('[package]\nname="catalog-fixture"\nversion="0.0.0"\nedition="2024"\n[workspace]\n')
        (self.root / 'src').mkdir()
        (self.root / 'src/main.rs').write_text('include!("../glue.rs");\ninclude!(concat!(env!("OUT_DIR"), "/items_catalog_data.rs"));\nfn main() { println!("{:?}", ALL); }\n')
        (self.root / 'build.rs').write_text(f'''#[path = {json.dumps(str(HELPER), ensure_ascii=False)}] mod catalog;
fn main() {{
    let root = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let out = std::env::var("OUT_DIR").unwrap();
    catalog::generate(root.as_ref(), "data".as_ref(), "glue.rs".as_ref(), "items", out.as_ref()).unwrap();
}}
''')
        env = os.environ.copy()
        env['CARGO_TARGET_DIR'] = str(self.root / 'target')
        env['CARGO_BUILD_BUILD_DIR'] = str(self.root / 'build-normal')
        def run(ok=True):
            result = subprocess.run(['cargo', 'run', '--offline', '--quiet', '--manifest-path', str(self.root / 'Cargo.toml')], env=env, text=True, capture_output=True)
            self.assertEqual(result.returncode == 0, ok, result.stdout + result.stderr)
            return result
        self.assertIn('["first", "second"]', run().stdout)
        (self.data / 'a.inc').write_text('first("edited") {}\n')
        self.assertIn('["edited", "second"]', run().stdout)
        (self.data / 'order.txt').write_text('b.inc\na.inc\n')
        self.assertIn('["second", "edited"]', run().stdout)
        extra = self.data / 'c.inc'
        extra.write_text('third("third") {}\n')
        self.assertIn('unlisted', run(False).stderr)
        (self.data / 'order.txt').write_text('b.inc\na.inc\nc.inc\n')
        self.assertIn('["second", "edited", "third"]', run().stdout)
        extra.unlink()
        run(False)
        (self.data / 'order.txt').write_text('b.inc\na.inc\n')
        run()


if __name__ == '__main__':
    unittest.main()
