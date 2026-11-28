"""Exercise scope rejection, link checks and real gate exit propagation."""

import contextlib
import importlib.util
import io
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

ROOT = Path(__file__).resolve().parent.parent


def load(name):
    spec = importlib.util.spec_from_file_location(name.replace('-', '_'), ROOT / 'scripts' / f'{name}.py')
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


scope = load('check-scope')
docs = load('check-docs')


class Repository(unittest.TestCase):
    def setUp(self):
        # Hooks can export Git paths; every fixture must own its repository and trace files.
        environment = {key: value for key, value in os.environ.items()
                       if not key.startswith(('GIT_', 'WF_')) and key != 'DTCG_TRACE'}
        environment.update(GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM='1')
        self.enterContext(patch.dict(os.environ, environment, clear=True))
        self.temp = tempfile.TemporaryDirectory(prefix='dtcg-workflow-')
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        for module in (scope, docs):
            self.enterContext(patch.object(module, 'ROOT', self.root))
        self.write('README.md', '# Test\n')
        self.write('docs/README.md', '# Handbook\n')
        (self.root / '.agents/skills').mkdir(parents=True)
        (self.root / 'crates').mkdir()
        self.git('init', '-q', '-b', 'main')
        self.git('config', 'user.name', 'Workflow test')
        self.git('config', 'user.email', 'workflow@example.invalid')
        self.commit('chore: fixture')

    def write(self, name, text):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
        return path

    def git(self, *args):
        return subprocess.check_output(['git', '-C', str(self.root), *args], text=True, stderr=subprocess.DEVNULL).strip()

    def commit(self, message):
        self.git('add', '.')  # Only the disposable fixture, never the real working tree.
        self.git('commit', '-q', '-m', message)
        return self.git('rev-parse', 'HEAD')

    def quiet_main(self, module, *args):
        with patch.object(sys, 'argv', ['check', *args]), contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            return module.main()


class ScopeTests(Repository):
    def test_ci_uses_whole_push_and_falls_back_for_unknown_ranges(self):
        base = self.git('rev-parse', 'HEAD')
        self.assertEqual(scope.ci_scope(base), 'quick')
        self.write('docs/guide.md', '# Guide\n')
        docs_commit = self.commit('docs: guide')
        self.assertEqual(scope.ci_scope(base), 'docs')
        self.write('web/src/Board.tsx', '// frontend\n')
        web_commit = self.commit('feat: frontend')
        self.assertEqual(scope.ci_scope(docs_commit), 'frontend')
        self.write('crates/example/src/lib.rs', '// backend\n')
        self.commit('feat: backend')
        self.assertEqual(scope.ci_scope(web_commit), 'quick')
        (self.root / 'crates/example/src/lib.rs').unlink()
        self.commit('chore: remove backend file')
        self.assertEqual(scope.ci_scope(docs_commit), 'frontend')
        self.assertEqual(scope.ci_scope(self.git('rev-parse', 'HEAD^')), 'quick')
        for before in (None, '0' * 40, 'f' * 40, 'HEAD'):
            with self.subTest(before=before):
                self.assertEqual(scope.ci_scope(before), 'quick')

    def test_ci_does_not_hide_whitespace_errors(self):
        base = self.git('rev-parse', 'HEAD')
        self.write('crates/example/src/lib.rs', '// trailing space \n')
        self.commit('feat: backend')
        self.assertEqual(self.quiet_main(scope, '--ci', '--base', base), 1)

    def test_contribution_prose_is_docs_but_forms_and_workflows_need_full_gate(self):
        for name in ("CONTRIBUTING.md", "SECURITY.md"):
            with self.subTest(name=name):
                scope.validate("docs", {name})
        for name in (".github/ISSUE_TEMPLATE/bug.yml", ".github/workflows/ci.yml"):
            with self.subTest(name=name), self.assertRaises(ValueError):
                scope.validate("docs", {name})

    def test_empty_and_bad_ref_rejected(self):
        with self.assertRaises(ValueError):
            scope.changed_paths(None)
        self.assertEqual(self.quiet_main(scope, '--scope', 'docs', '--base', 'missing'), 1)

    def test_worktree_staged_committed_and_untracked_all_included(self):
        self.git('switch', '-q', '-c', 'feature')
        self.write('docs/committed.md', '# A\n')
        self.commit('docs: branch')
        self.write('README.md', '# Modified\n')
        self.write('docs/staged.md', '# B\n')
        self.git('add', 'docs/staged.md')
        self.write('unclassified.py', 'pass\n')
        _, paths = scope.changed_paths(None)
        self.assertEqual(paths, {'docs/committed.md', 'README.md', 'docs/staged.md', 'unclassified.py'})
        with self.assertRaises(ValueError):
            scope.validate('docs', paths)

    def test_rename_checks_both_sides(self):
        self.write('crates/a.rs', '// original\n')
        base = self.commit('chore: original')
        self.git('mv', 'crates/a.rs', 'docs/a.md')
        _, paths = scope.changed_paths(base)
        self.assertEqual(paths, {'crates/a.rs', 'docs/a.md'})
        with self.assertRaises(ValueError):
            scope.validate('docs', paths)

    def test_staged_rust_cannot_hide_behind_its_worktree_reversal(self):
        self.write('crates/a.rs', '// original\n')
        self.commit('chore: original')
        self.write('crates/a.rs', '// staged Rust\n')
        self.git('add', 'crates/a.rs')
        self.write('crates/a.rs', '// original\n')
        self.write('README.md', '# Modified\n')
        _, paths = scope.changed_paths(None)
        self.assertIn('crates/a.rs', paths)
        with self.assertRaises(ValueError):
            scope.validate('docs', paths)

    def test_committed_rust_cannot_hide_behind_staged_reversal(self):
        self.write('crates/a.rs', '// original\n')
        self.commit('chore: original')
        self.git('switch', '-q', '-c', 'feature')
        self.write('crates/a.rs', '// committed Rust\n')
        self.commit('chore: branch Rust')
        self.write('crates/a.rs', '// original\n')
        self.git('add', 'crates/a.rs')
        self.write('README.md', '# Modified\n')
        _, paths = scope.changed_paths(None)
        with self.assertRaises(ValueError):
            scope.validate('docs', paths)

    def test_staged_whitespace_failure_cannot_hide_behind_reversal(self):
        self.write('README.md', '# Bad trailing space \n')
        self.git('add', 'README.md')
        self.write('README.md', '# Test\n')
        self.write('docs/README.md', '# Modified\n')
        self.assertEqual(self.quiet_main(scope, '--scope', 'docs'), 1)

    def test_unreadable_untracked_directory_is_not_ignored(self):
        self.write('README.md', '# Modified\n')
        self.write('unknown/hidden.rs', '// unknown input\n')
        directory = self.root / 'unknown'
        directory.chmod(0o111)
        try:
            try:
                list(directory.iterdir())
            except PermissionError:
                pass
            else:
                self.skipTest('OS privileges bypass directory read permissions')
            self.assertEqual(self.quiet_main(scope, '--scope', 'docs'), 1)
        finally:
            directory.chmod(0o755)

    def test_document_scope_protects_formal_and_unknown_inputs(self):
        scope.validate('docs', {'docs/a.md', 'README.md'})
        for path in ['crates/a.rs', 'Cargo.lock', 'scripts/check.sh', 'scripts/check-rule-references.py', 'storage/cards.jsonl', 'docs/rules/a.pdf', 'docs/rules/sources.json', 'docs/official-terms.md', 'docs/official-card-text-overrides.md', 'unknown.md']:
            with self.subTest(path=path), self.assertRaises(ValueError):
                scope.validate('docs', {path})

    def test_frontend_scope_and_contract_exclusions(self):
        scope.validate('frontend', {'web/src/features/battle/Board.tsx', 'web/src/locales/en.json', 'docs/a.md'})
        for path in ['web/package.json', 'web/src/types.ts', 'web/src/api/client.ts', 'web/src/lib/keyword-glossary.json', 'web/src/lib/card-names.json', 'crates/domain/src/lib.rs']:
            with self.subTest(path=path), self.assertRaises(ValueError):
                scope.validate('frontend', {path})
        with self.assertRaises(ValueError):
            scope.validate('frontend', {'docs/a.md'})


class DocumentationTests(Repository):
    def test_contribution_entry_links_are_checked(self):
        paths = {
            self.write("CONTRIBUTING.md", "[bad](missing.md)\n"),
            self.write("SECURITY.md", "[bad](missing.md)\n"),
        }
        self.assertTrue(paths.issubset(docs.documents()))
        self.assertEqual(len(docs.check(docs.documents())[1]), len(paths))
        for path in paths:
            path.write_text("[handbook](docs/README.md#handbook)\n")
        self.assertEqual(docs.check(docs.documents())[1], [])

    def test_repository_readmes_join_the_current_link_check(self):
        crate = self.write('crates/a/README.md', '[bad](missing.md)\n')
        web = self.write('web/README.md', '[bad](missing.md)\n')
        paths = docs.documents()
        self.assertTrue({crate, web}.issubset(paths))
        self.assertEqual(len(docs.check(paths)[1]), 2)

    def test_local_paths_unicode_duplicate_headings_and_code_fences(self):
        self.write('docs/target file.md', '# 規則\n\n## 同題\n## 同題\n')
        self.write('README.md', '# Entry\n[ok](<docs/target file.md#同題-1>)\n![image](docs/target%20file.md)\n```md\n[example](missing.md)\n```\n[external](https://example.invalid/)\n')
        count, errors = docs.check(docs.documents())
        self.assertEqual(count, 2)
        self.assertEqual(errors, [])

    def test_missing_target_anchor_or_required_entry_fails(self):
        self.write('README.md', '# Entry\n[bad](missing.md)\n[bad heading](docs/README.md#absent)\n')
        self.assertEqual(len(docs.check(docs.documents())[1]), 2)
        self.assertEqual(self.quiet_main(docs), 1)
        (self.root / 'docs/README.md').unlink()
        self.assertEqual(self.quiet_main(docs), 1)

    def test_reference_destinations_validate_paths_and_anchors(self):
        self.write('README.md', '# Entry\n[workflow][flow]\n\n[flow]: docs/deleted.md#missing\n')
        self.assertEqual(self.quiet_main(docs), 1)
        self.write('README.md', '# Entry\n[workflow][flow]\n\n[flow]: docs/README.md#missing\n')
        self.assertEqual(self.quiet_main(docs), 1)
        self.write('README.md', '# Entry\n[workflow][flow]\n\n[flow]: docs/README.md#handbook\n')
        self.assertEqual(docs.check(docs.documents()), (1, []))

    def test_unreadable_handbook_directory_is_not_empty(self):
        directory = self.root / 'docs'
        directory.chmod(0o111)
        try:
            try:
                list(directory.iterdir())
            except PermissionError:
                pass
            else:
                self.skipTest('OS privileges bypass directory read permissions')
            self.assertEqual(self.quiet_main(docs), 1)
        finally:
            directory.chmod(0o755)


class GateTests(Repository):
    def setUp(self):
        super().setUp()
        self.write('.gitignore', '.scratch/\nweb/node_modules/\n')
        for name in ['check.sh', 'check-scope.py']:
            path = self.root / 'scripts' / name
            path.parent.mkdir(exist_ok=True)
            shutil.copyfile(ROOT / 'scripts' / name, path)
        self.write('crates/engine-core/src/cards/Test.rs', '// fixture\n')
        self.write('crates/engine-core/src/lib.rs', '// fixture\n')
        self.write('web/src/Board.tsx', '// fixture\n')
        self.log = self.root / '.scratch/commands.log'
        self.bin = self.root / '.scratch/bin'
        self.bin.mkdir(parents=True)
        stub = '#!' + sys.executable + '\n' + '''import os,sys
from pathlib import Path
name=Path(sys.argv[0]).name
command=name+' '+' '.join(sys.argv[1:])
with open(os.environ['WF_LOG'],'a') as f: f.write(command+'\\n')
if name=='python3' and len(sys.argv)>1 and sys.argv[1].endswith('check-scope.py'):
 os.execv(sys.executable,[sys.executable,*sys.argv[1:]])
if os.environ.get('DTCG_TRACE'): Path(os.environ['DTCG_TRACE']).write_text('fixture trace\\n')
needle=os.environ.get('WF_FAIL_MATCH')
sys.exit(7 if needle and needle in command else 0)
'''
        for name in ['python3', 'cargo', 'rustc', 'rustfmt', 'node', 'npm']:
            path = self.write(f'.scratch/bin/{name}', stub)
            path.chmod(0o755)
        for name in ['vitest', 'vite', 'tsc', 'esbuild']:
            path = self.write(f'web/node_modules/.bin/{name}', stub)
            path.chmod(0o755)
        self.base = self.commit('chore: gate fixture')
        self.env = dict(os.environ, PATH=str(self.bin) + os.pathsep + os.environ['PATH'], WF_LOG=str(self.log))

    def run_gate(self, *args, failure=None):
        self.log.unlink(missing_ok=True)
        env = dict(self.env)
        if failure:
            env['WF_FAIL_MATCH'] = failure
        process = subprocess.run(['bash', 'scripts/check.sh', *args], cwd=self.root, env=env, text=True, capture_output=True)
        commands = self.log.read_text() if self.log.exists() else ''
        return process, commands

    def test_docs_route_no_cargo_or_frontend_and_failure_propagates(self):
        self.write('README.md', '# Modified\n')
        process, commands = self.run_gate('--scope', 'docs')
        self.assertEqual(process.returncode, 0, process.stderr)
        self.assertIn('check-docs.py', commands)
        self.assertNotIn('cargo ', commands)
        self.assertNotIn('npm ', commands)
        self.assertNotIn('vitest ', commands)
        for step in ['check-docs.py', 'check-rule-references.py']:
            process, _ = self.run_gate('--scope', 'docs', failure=step)
            self.assertEqual(process.returncode, 1, step)

    def test_frontend_route_and_both_commands_failure_propagation(self):
        self.write('web/src/Board.tsx', '// changed\n')
        process, commands = self.run_gate('--scope', 'frontend')
        self.assertEqual(process.returncode, 0, process.stderr)
        self.assertIn('npm run build', commands)
        self.assertIn('vitest run --silent', commands)
        self.assertNotIn('cargo ', commands)
        self.assertIn('Actual interface verification', process.stdout)
        for step in ['npm run build', 'vitest run', 'check-rule-references.py']:
            process, commands = self.run_gate('--scope', 'frontend', failure=step)
            self.assertEqual(process.returncode, 1)
            self.assertIn('vitest run', commands)

    def test_out_of_scope_empty_bad_base_and_invalid_options_reject(self):
        for args in [('--scope', 'docs'), ('--scope', 'frontend'), ('--scope', 'docs', '--base', 'missing')]:
            process, _ = self.run_gate(*args)
            self.assertEqual(process.returncode, 1)
        self.write('crates/engine-core/src/lib.rs', '// changed\n')
        for value in ['docs', 'frontend']:
            process, _ = self.run_gate('--scope', value)
            self.assertEqual(process.returncode, 1)
        for args in [
            ('--scope', 'unknown'), ('--scope',), ('--base',),
            ('--ci-quick', '--scope', 'full'), ('--base', 'main'),
        ]:
            process, _ = self.run_gate(*args)
            self.assertEqual(process.returncode, 2, args)

    def test_full_keeps_original_checks_and_all_failure_codes(self):
        process, commands = self.run_gate()
        self.assertEqual(process.returncode, 0, process.stderr)
        required = ['cargo fmt --all --check', 'rustfmt --edition 2024 --check', 'import-effect-text.mjs --self-test', 'test-engine-coverage.py', 'import-effect-text.mjs --check', 'snapshot-card-text-notes.mjs', 'cargo clippy --all-targets -- -D warnings', 'cargo test --workspace', 'python3 scripts/engine-coverage.py ', 'npm run build', 'vitest run --silent']
        for command in required:
            self.assertIn(command, commands)
        self.assertIn('test-catalog-assembly.py', commands)
        for command in ['cargo clippy', 'cargo test --workspace', 'engine-coverage.py ', 'import-effect-text.mjs --check', 'rustfmt ', 'test-workflow.py', 'test-rule-references.py', 'check-rule-references.py']:
            process, _ = self.run_gate(failure=command)
            self.assertEqual(process.returncode, 1, command)

    def test_empty_card_scan_and_missing_web_dependency_fail(self):
        (self.root / 'crates/engine-core/src/cards/Test.rs').unlink()
        process, _ = self.run_gate()
        self.assertEqual(process.returncode, 1)
        self.assertIn('none found', process.stderr)
        self.write('crates/engine-core/src/cards/Test.rs', '// fixture\n')
        self.write('web/src/Board.tsx', '// changed\n')
        (self.root / 'web/node_modules/.bin/vitest').unlink()
        process, _ = self.run_gate('--scope', 'frontend')
        self.assertEqual(process.returncode, 1)
        self.assertIn('dependencies are missing', process.stdout)

    def test_quick_ci_keeps_source_and_tool_checks_without_compiling_rust(self):
        process, commands = self.run_gate('--ci-quick')
        self.assertEqual(process.returncode, 0, process.stderr)
        for check in ('cargo fmt --all --check', 'rustfmt --edition 2024 --check',
                      'import-effect-text.mjs --check', 'test-workflow.py',
                      'npm run build', 'vitest run'):
            self.assertIn(check, commands)
        self.assertEqual([command for command in commands.splitlines() if command.startswith('cargo ')],
                         ['cargo fmt --all --check'])
        for check in ('rustc ', 'python3 scripts/engine-coverage.py',
                      'python3 scripts/test-catalog-assembly.py'):
            self.assertNotIn(check, commands)
        process, _ = self.run_gate('--ci-quick', failure='import-effect-text.mjs --check')
        self.assertEqual(process.returncode, 1)


class EnvironmentTests(unittest.TestCase):
    def test_inherited_git_and_trace_paths_cannot_escape_fixtures(self):
        clean = {key: value for key, value in os.environ.items()
                 if not key.startswith('GIT_') and key != 'DTCG_TRACE'}
        clean.update(GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM='1')
        with tempfile.TemporaryDirectory(prefix='dtcg-outside-sentinel-') as directory:
            outside = Path(directory)
            def git(*args):
                return subprocess.check_output(['git', '-C', str(outside), *args], env=clean, stderr=subprocess.DEVNULL)
            git('init', '-q', '-b', 'main')
            git('config', 'user.name', 'Outside sentinel')
            git('config', 'user.email', 'outside@example.invalid')
            original_config = (outside / '.git/config').read_bytes()
            trace = outside / 'trace.txt'
            trace.write_text('preserve outside trace\n')
            scenarios = [
                ('ScopeTests.test_empty_and_bad_ref_rejected', dict(clean, GIT_DIR=str(outside / '.git'), GIT_WORK_TREE=str(outside))),
                ('GateTests.test_docs_route_no_cargo_or_frontend_and_failure_propagates', dict(clean, DTCG_TRACE=str(trace))),
            ]
            for scenario, environment in scenarios:
                process = subprocess.run([sys.executable, str(Path(__file__).resolve()), scenario],
                                         env=environment, text=True, capture_output=True)
                self.assertEqual(process.returncode, 0, process.stdout + process.stderr)
                self.assertEqual((outside / '.git/config').read_bytes(), original_config)
                self.assertEqual(trace.read_text(), 'preserve outside trace\n')


if __name__ == '__main__':
    unittest.main()
