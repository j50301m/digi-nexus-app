#!/usr/bin/env bash
# Explicit acceptance scopes; the default remains the complete project gate.
#
# No `set -e`: checks in the selected tier report together, so a formatting slip
# does not hide a clippy error behind a second round-trip in the full gate.
set -uo pipefail
cd "$(dirname "$0")/.."
fail=0

# Cap cargo's parallelism unless the caller already chose. engine-core is ONE crate holding ~4,000
# card files and peaks around 7.4G on its own; a 16G box with no swap loses the container when a
# workspace-wide clippy or test build stacks more of those on top of it. Only speed is affected —
# no check's answer depends on how many jobs produced it.
if [ -z "${CARGO_BUILD_JOBS:-}" ]; then
	cpus="$(nproc 2>/dev/null || echo 4)"
	export CARGO_BUILD_JOBS=$((cpus < 4 ? cpus : 4))
fi

ci_quick=0
scope=full
scope_set=0
base=""
while [ $# -gt 0 ]; do
	case "$1" in
	--ci-quick) ci_quick=1 ;;
	--scope)
		[ $# -ge 2 ] || { echo "!! --scope needs docs, frontend or full" >&2; exit 2; }
		shift
		scope="$1"
		scope_set=1
		;;
	--base)
		[ $# -ge 2 ] || { echo "!! --base needs a commit/ref" >&2; exit 2; }
		shift
		base="$1"
		;;
	*)
		echo "usage: check.sh [--scope full | --scope docs|frontend [--base REF] | --ci-quick]" >&2
		exit 2
		;;
	esac
	shift
done
case "$scope" in full | docs | frontend) ;; *) echo "!! unknown scope: $scope" >&2; exit 2 ;; esac
if [ "$ci_quick" -eq 1 ] && [ "$scope_set" -eq 1 ]; then
	echo "!! --ci-quick cannot be combined with --scope" >&2
	exit 2
fi
if [ "$scope" = full ] && [ -n "$base" ]; then
	echo "!! --base requires --scope docs or frontend" >&2
	exit 2
fi

web_checks() {
	echo "── web (tsc + vite build, vitest)"
	if [ -x web/node_modules/.bin/tsc ] && [ -x web/node_modules/.bin/vite ] && [ -x web/node_modules/.bin/vitest ]; then
		(cd web && npm run build >/dev/null) || fail=1
		(cd web && ./node_modules/.bin/vitest run --silent) || fail=1
	else
		fail=1
		echo "   SKIPPED: frontend dependencies are missing — run \`npm install --prefix web\` (a gate that"
		echo "   quietly skips is not a gate, so this counts as a failure rather than a pass)"
	fi
}

document_checks() {
	echo "── current documentation and local references"
	python3 scripts/check-docs.py || fail=1
	python3 scripts/check-rule-references.py || fail=1
}

if [ "$scope" != full ]; then
	scope_args=(--scope "$scope")
	[ -z "$base" ] || scope_args+=(--base "$base")
	python3 scripts/check-scope.py "${scope_args[@]}" || exit 1
	document_checks
	[ "$scope" != frontend ] || web_checks
	echo "── $scope automated acceptance finished (exit $fail); not the full project gate"
	[ "$scope" != frontend ] || echo "   Actual interface verification is still required."
	exit "$fail"
fi

echo "── workflow tooling tests and documentation"
python3 scripts/test-workflow.py || fail=1
python3 scripts/check-docs.py || fail=1
python3 scripts/test-rule-references.py || fail=1
python3 scripts/check-rule-references.py || fail=1

echo "── cargo fmt"
cargo fmt --all --check || fail=1

echo "── rustfmt (card files)"
# rustfmt walks `mod` declarations lexically and does not expand `include!`, so every
# card file behind cards/mod.rs's `include!(… /cards_registry.rs)` is invisible to
# `cargo fmt` — 90% of engine-core. Hand them to rustfmt directly.
# --edition must track Cargo.toml [workspace.package] edition; bare rustfmt assumes 2015.
#
# The count is load-bearing, not decoration: `find | xargs` over an existing but empty
# directory exits 0 having formatted nothing — the same silent pass this gate exists to
# remove. (A *missing* directory is already caught: find fails and pipefail propagates.)
cards=$(find crates/engine-core/src/cards -name '*.rs' | wc -l | tr -d ' ')
echo "   $cards card files"
if [ "$cards" -eq 0 ]; then
	echo "   !! none found — this check would have passed without looking" >&2
	fail=1
fi
find crates/engine-core/src/cards -name '*.rs' -print0 |
	xargs -0 rustfmt --edition 2024 --check --files-with-diff || fail=1
node tools/import-effect-text.mjs --self-test || fail=1
python3 scripts/test-engine-coverage.py || fail=1
node tools/import-effect-text.mjs --check || fail=1
node tools/snapshot-card-text-notes.mjs || fail=1

if [ "$ci_quick" -eq 1 ]; then
	web_checks
	echo "── quick CI finished (exit $fail); full acceptance requires ./scripts/check.sh"
	exit "$fail"
fi

python3 scripts/test-catalog-assembly.py || fail=1

echo "── cargo clippy"
cargo clippy --all-targets -- -D warnings || fail=1

echo "── cargo test"
# The trace costs the run about nothing (12.5k tests in ~1s either way) and turns the same test
# pass into a coverage measurement: which cards' effects the engine actually executed.
# `mktemp -t PREFIX` is BSD-only: GNU coreutils rejects a template with no X's, leaving $trace
# empty — the suite then ran with DTCG_TRACE="" and only the coverage step noticed. An explicit
# template works on both, and the guard turns a broken temp dir into a stop instead of a skip.
trace="$(mktemp "${TMPDIR:-/tmp}/dtcg-trace.XXXXXX")" || {
	echo "!! mktemp failed — cannot record the coverage trace" >&2
	exit 1
}
# The trace reaches ~30MB mid-run; without this an interrupted check.sh leaves it in $TMPDIR.
trap 'rm -f "$trace"' EXIT INT TERM
rm -f "$trace"
if DTCG_TRACE="$trace" cargo test --workspace; then
	echo "── engine coverage (traced)"
	# A partial trace under-reports coverage, so this only runs on a green suite — otherwise one
	# failing test would report every card it covers as never executed.
	python3 scripts/engine-coverage.py "$trace" || fail=1
else
	fail=1
	echo "── engine coverage: SKIPPED (tests failed; a partial trace proves nothing)"
fi
rm -f "$trace"


web_checks

exit $fail
