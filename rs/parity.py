"""Compare the Rust and the Python readers on profile directories.

    python parity.py <dump binary> '<template params as JSON>' <dir>...

Each directory is read by ``process_yaml_dirs`` in both languages;
the two trees must be equal, lists in the same order.
"""
import json
import subprocess
import sys

from apconf import process_yaml


def main() -> int:
    binary, params, dirs = sys.argv[1], sys.argv[2], sys.argv[3:]
    differing = 0
    for path in dirs:
        expected = json.loads(json.dumps(
            process_yaml.process_yaml_dirs(
                [path], json.loads(params)), default=str))
        made = subprocess.run(
            [binary, params, path], capture_output=True, text=True,
            check=False)
        if made.returncode != 0:
            print(f"{path}: Rust refuses it: {made.stderr.strip()}")
            differing += 1
        elif json.loads(made.stdout) != expected:
            print(f"{path}: the trees differ")
            differing += 1
    print(f"{len(dirs)} directories, {differing} differing")
    return 1 if differing else 0


if __name__ == '__main__':
    sys.exit(main())
