#!/usr/bin/env python3
"""Reject unsafe tokens even in cfg-disabled Rust; ignore comments and literals."""

import pathlib
import re
import sys
import tomllib

RAW_STRING = re.compile(r'(?:br|cr|r)(#*)"')
CHARACTER = re.compile(r"'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])'")
IDENTIFIER = re.compile(r'\w+')
ALLOWLIST = (pathlib.Path('crates/jit'), pathlib.Path('crates/value-repr'))
SAFETY = re.compile(r'// SAFETY:[ \t]*\S')


def unsafe_offsets(source, proofs):
    offset = 0
    while offset < len(source):
        if source.startswith('//', offset):
            end = source.find('\n', offset)
            if SAFETY.match(source, offset) and not source[source.rfind('\n', 0, offset)+1:offset].strip():
                proofs.add(end + 1)
            offset = len(source) if end == -1 else end
        elif source.startswith('/*', offset):
            depth = 1
            offset += 2
            while depth and offset < len(source):
                if source.startswith('/*', offset):
                    depth += 1
                    offset += 2
                elif source.startswith('*/', offset):
                    depth -= 1
                    offset += 2
                else:
                    offset += 1
        elif raw := RAW_STRING.match(source, offset):
            terminator = '"' + raw[1]
            end = source.find(terminator, raw.end())
            if end == -1:
                raise ValueError('unterminated Rust raw string')
            offset = end + len(terminator)
        elif source[offset] == '"':
            offset += 1
            while offset < len(source):
                if source[offset] == '\\':
                    offset += 2
                elif source[offset] == '"':
                    offset += 1
                    break
                else:
                    offset += 1
        elif char := CHARACTER.match(source, offset):
            # A lifetime has no closing quote and must remain code.
            offset = char.end()
        elif identifier := IDENTIFIER.match(source, offset):
            if identifier[0] == 'unsafe':
                yield offset
            offset = identifier.end()
        else:
            offset += 1


def violations(path, source):
    proofs = set()
    allowed = any(root in path.parents for root in ALLOWLIST)
    for offset in unsafe_offsets(source, proofs):
        line = source.count('\n', 0, offset) + 1
        start = source.rfind('\n', 0, offset) + 1
        if not allowed:
            yield f'{path}:{line}: unsafe Rust is forbidden outside crates/jit and crates/value-repr'
        elif not re.match(r'unsafe\s*\{', source[offset:]):
            yield f'{path}:{line}: only isolated unsafe blocks are allowed'
        elif start not in proofs:
            yield f'{path}:{line}: missing immediately preceding // SAFETY: proof'
        proofs.discard(start)


def main():
    failed = False
    for root in ALLOWLIST:
        manifest = tomllib.loads((root / 'Cargo.toml').read_text())
        rust = manifest.get('lints', {}).get('rust', {})
        if rust.get('unsafe_op_in_unsafe_fn') not in ('deny', 'forbid'):
            print(f'{root}: must deny unsafe_op_in_unsafe_fn', file=sys.stderr)
            failed = True
    audit = pathlib.Path('crates/value-repr/SAFETY.md')
    if not audit.is_file() or not audit.read_text().strip():
        print('Missing value representation safety invariants', file=sys.stderr)
        failed = True
    for path in sorted(pathlib.Path('crates').rglob('*.rs')):
        for error in violations(path, path.read_text()):
            print(error, file=sys.stderr)
            failed = True
    return int(failed)


if __name__ == '__main__':
    sys.exit(main())
