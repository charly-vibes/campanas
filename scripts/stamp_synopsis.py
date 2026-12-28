"""Stamp the README's CLI synopsis from the campanas binary itself.

The README must not hand-maintain facts the binary already states (the
same discipline as `just census-check`: derived, never hand-maintained).
The synopsis block is fenced by the markers below; this script replaces
its contents with `campanas --help` output. `--check` exits 1 on drift
without writing (the gate mode).
"""

import pathlib
import subprocess
import sys

README = pathlib.Path("README.md")
BEGIN = "<!-- synopsis:stamp begin -->"
END = "<!-- synopsis:stamp end -->"


def help_text() -> str:
    for candidate in ("target/release/campanas", str(pathlib.Path.home() / ".local/bin/campanas")):
        binary = pathlib.Path(candidate)
        if binary.exists():
            return subprocess.run([str(binary), "--help"], capture_output=True, text=True, check=True).stdout
    raise SystemExit("no campanas binary: run `just campanas-install` or `cargo build --release -p campanas-checker`")


def main() -> None:
    check = "--check" in sys.argv
    text = README.read_text()
    start = text.index(BEGIN) + len(BEGIN)
    end = text.index(END)
    stamped = "\n```sh\n$ campanas --help\n" + help_text().rstrip() + "\n```\n"
    if check:
        if text[start:end] != stamped:
            print("REFUSED: README CLI synopsis drifted from `campanas --help` — run `just readme-synopsis`")
            raise SystemExit(1)
        print("ok: README CLI synopsis matches the binary")
        return
    README.write_text(text[:start] + stamped + text[end:])
    print("stamped README CLI synopsis from the binary")


if __name__ == "__main__":
    main()
