#!/usr/bin/env python3
"""Locate an assembled catalog diagnostic in its authored fragment."""
import argparse
from pathlib import Path


def locate(generated: Path, line: int) -> tuple[str, int]:
    mapping = generated.with_suffix('.sources.tsv').read_text(encoding='utf-8').splitlines()
    if not mapping or mapping[0] != 'catalog-sources-v1' or line < 1:
        raise ValueError('invalid catalog source map or line number')
    previous = 1
    result = None
    for row in mapping[1:]:
        start, end, source = row.split('\t')
        start, end = int(start), int(end)
        if start != previous + 1 or end < start or not source:
            raise ValueError('invalid catalog source map range')
        if start <= line <= end:
            result = (source, line - start + 1)
        previous = end
    if result is None:
        raise ValueError('line belongs to the generated wrapper, not an authored fragment')
    return result


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('generated', type=Path)
    parser.add_argument('line', type=int)
    args = parser.parse_args()
    try:
        source, line = locate(args.generated, args.line)
    except (OSError, ValueError) as error:
        parser.exit(1, f'{error}\n')
    print(f'crates/engine-core/{source}:{line}')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
