# Apache Mahout QDP MUSA Integration Notes

## Source Baseline

- Upstream project: Apache Mahout
- Inherited source version: `v0.6.0`
- Upstream baseline commit: `245aad37237f81e224a4883cfd202734a0959aa8`
- MUSA integration commit: `d326c699d9c04e42638727dcf5113bce7d9e2516`
- Publication branch pattern: `musa-<inherited-version>`

## Integration Scope

The MUSA adaptation focuses on the QDP runtime and keeps the inherited Apache
Mahout Qumat source layout intact. The repository continues to include the
Python package, Rust QDP crate, examples, documentation, and website sources.

The source-level integration is organized around:

- MUSA build selection for retained GPU-oriented QDP code.
- Runtime and compiler wiring for Moore Threads GPU software.
- Minimal changes around the existing QDP module boundaries so upstream source
  updates can be reviewed cleanly.
- Preservation of inherited CPU, Python, Rust, documentation, and website
  assets.

## Changed Areas

- `qdp/`: MUSA-oriented QDP runtime and build changes.
- `pyproject.toml`: inherited Python package metadata for the `qumat` package.
- `uv.lock` and `qdp/Cargo.lock`: inherited reproducible dependency metadata.
- `docs/`, `examples/`, and `website/`: retained upstream project assets.

## Build Entry Points

Python package:

```bash
python -m pip install -e .
```

QDP Rust crate:

```bash
cd qdp
cargo build --release
```

MUSA builds require the Moore Threads SDK and runtime libraries to be visible to
the QDP build scripts.

## Maintenance Notes

Keep MUSA-specific changes localized to the QDP integration path where
possible. Do not remove inherited dependency lock files, examples, website
sources, or documentation solely because a MUSA-only build path does not use
them; they are part of the retained upstream source distribution.
