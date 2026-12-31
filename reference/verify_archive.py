"""Compare a read-only FishSpace source collection with the two CSV inventories."""

import argparse
import csv
import hashlib
import os
from pathlib import Path


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def rows(name):
    with Path(__file__).with_name(name).open(encoding='utf-8', newline='') as stream:
        yield from csv.DictReader(stream)


def verify(root):
    remaining = set()
    for folder, directories, files in os.walk(root):
        if '.git' in directories:
            directories.remove('.git')
        for name in files:
            remaining.add((Path(folder) / name).relative_to(root).as_posix())
    count = len(remaining)
    failures = []
    for table, column in [('projects.csv', 'toe_sha256'), ('assets.csv', 'sha256')]:
        for row in rows(table):
            key = row['archive_path']
            if key.endswith('/'):
                # The two flat frame sequences are indexed as ordered checksum lists.
                names = sorted(name for name in remaining if name.startswith(key))
                listing = ''.join(f'{digest(root / name)}  {Path(name).name}\n' for name in names)
                actual = hashlib.sha256(listing.encode('utf-8')).hexdigest()
            elif key in remaining:
                names = [key]
                actual = digest(root / key)
            else:
                failures.append(f'Missing or duplicated: {key}')
                continue
            remaining.difference_update(names)
            if actual != row[column]:
                failures.append(f'SHA-256 mismatch: {key}')
            if 'bytes' in row:
                size = sum((root / name).stat().st_size for name in names)
                if size != int(row['bytes']) or len(names) != int(row['files']):
                    failures.append(f'Size or count mismatch: {key}')
    if remaining:
        failures.append(f'{len(remaining)} unindexed files')
    if failures:
        raise SystemExit('\n'.join(failures))
    print(f'OK: {count} files (excluding Git internals)')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('archive', type=Path, help='root containing README_MANIFEST.md')
    args = parser.parse_args()
    if not (args.archive / 'README_MANIFEST.md').is_file():
        parser.error('Expected the directory containing README_MANIFEST.md')
    verify(args.archive)
