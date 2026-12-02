#!/usr/bin/env python3
"""Verify an isolated propagation mutation fails the independent enumeration campaign."""
from pathlib import Path
import re
import runpy
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[4]
STORE = ROOT / "target" / "constraint_mutation"
KERNEL = Path("crates/sc-constraints/src/solve.rs")
PREDICATE = b"Tri::False => return Ok(false),"
MUTATION = b"Tri::False => continue,"
TEST = "the_kernel_agrees_with_enumeration_on_every_seed"


def command(directory, environment):
    return subprocess.run(
        ["cargo", "test", "--offline", "-j", "2", "-p", "sc-constraints",
         "--test", "differential", TEST, "--", "--exact", "--nocapture"],
        cwd=directory, env=environment, text=True, capture_output=True, check=False,
    )


def main():
    profile = runpy.run_path(str(ROOT / "scripts/local_environment.py"))
    paths = subprocess.check_output(
        ["git", "ls-files", "-z", "--", "crates/sc-constraints", "Cargo.toml",
         "rust-toolchain.toml", "docs/book/src/spec/constraints.md"],
        cwd=ROOT,
    ).decode().split("\0")
    sources = [ROOT / path for path in paths if path]
    profile["prepare_producer"](ROOT, sources=(Path(__file__), *sources), directories=(STORE,))
    source = (ROOT / KERNEL).read_bytes()
    if source.count(PREDICATE) != 1:
        raise SystemExit("propagation control: expected one false-rule propagation branch")

    with tempfile.TemporaryDirectory(dir=STORE, prefix="run-") as directory:
        isolated = Path(directory)
        build = isolated / "build"
        environment = profile["prepare_producer"](ROOT, directories=(build,))
        environment["CARGO_TARGET_DIR"] = str(build)
        for path in sources:
            copied = isolated / path.relative_to(ROOT)
            copied.parent.mkdir(parents=True, exist_ok=True)
            copied.write_bytes(path.read_bytes())

        baseline = command(isolated, environment)
        campaign = next(
            (line for line in baseline.stdout.splitlines() if "kernel and enumeration agree" in line),
            None,
        )
        if baseline.returncode != 0 or campaign is None:
            raise SystemExit("propagation control: baseline failed\n" + baseline.stdout + baseline.stderr)
        print(f"propagation control baseline: {campaign}", flush=True)

        (isolated / KERNEL).write_bytes(source.replace(PREDICATE, MUTATION))
        mutant = command(isolated, environment)
        diagnostic = re.search(
            r"seed (\d+): enumeration finds no solution, the kernel says Satisfied",
            mutant.stdout + mutant.stderr,
        )
        if mutant.returncode == 0 or diagnostic is None or f"test {TEST} ... FAILED" not in mutant.stdout:
            raise SystemExit("propagation control: missing differential failure\n" + mutant.stdout + mutant.stderr)
        if (ROOT / KERNEL).read_bytes() != source:
            raise SystemExit("propagation control: source checkout changed during the run")
        print(f"propagation control: seed {diagnostic[1]} caught false feasibility (mutant exit {mutant.returncode})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
