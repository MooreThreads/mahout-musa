# mahout-musa

`mahout-musa` is the Moore Threads maintained MUSA adaptation of Apache
Mahout's Qumat/QDP source tree. Apache Mahout provides scalable mathematical,
statistical, and machine learning components; this branch keeps the inherited
Qumat Python package, QDP Rust runtime, website, examples, and project
metadata while adding a Moore Threads MUSA path for GPU-oriented QDP code.

The inherited upstream version is `v0.6.0`, taken from the `qumat` project
metadata in `pyproject.toml`. The upstream baseline commit is
`245aad37237f81e224a4883cfd202734a0959aa8`. The MUSA adaptation commit is
`d326c699d9c04e42638727dcf5113bce7d9e2516`.

## MUSA Changes

- Adds MUSA-oriented QDP build support for Moore Threads GPUs.
- Ports retained CUDA-oriented QDP runtime paths to the MUSA toolchain where
  the upstream GPU abstractions allow it.
- Preserves the inherited Python, Rust, documentation, examples, website, and
  project automation layout.
- Keeps upstream Apache Mahout attribution, notices, and development guidance.

See [MIGRATION_REPORT.md](./MIGRATION_REPORT.md) for the public source-level
integration notes.

## Dependencies

Typical development environments need:

- Python 3.10 through 3.12, matching the `pyproject.toml` requirement.
- A recent Rust toolchain for the QDP crate.
- Moore Threads MUSA SDK with the MUSA compiler and runtime libraries.
- The Python and Rust dependencies declared by `pyproject.toml`, `uv.lock`,
  `qdp/Cargo.toml`, and `qdp/Cargo.lock`.
- Node.js only when working on the inherited website under `website/`.

The repository keeps the inherited dependency lock files so CPU, website,
documentation, and QDP development workflows remain reproducible.

## Build

Install the Python package in editable mode from the repository root:

```bash
python -m pip install -e .
```

Build the QDP Rust crate from `qdp/`:

```bash
cd qdp
cargo build --release
```

When building the MUSA path, make sure the Moore Threads SDK is available on
the compiler and linker search paths expected by the QDP build scripts.

## Basic Usage

The inherited Qumat Python package can be imported after installation:

```python
import qumat
```

For examples and project-level usage, see the inherited `examples/`, `docs/`,
and `qdp/` directories.

## Repository Layout

- `qumat/`: Python package sources.
- `qdp/`: Rust QDP runtime and GPU-oriented implementation.
- `examples/`: inherited example workloads.
- `docs/`: inherited documentation sources.
- `website/`: inherited project website.
- `testing/`: inherited test and support assets.

## Contributing

Contributions should keep the MUSA integration close to the inherited QDP
architecture and preserve Apache Mahout source completeness. Follow the
inherited [CONTRIBUTING.md](./CONTRIBUTING.md) guidance for general project
workflow and keep MUSA-specific changes localized where possible.

## Attribution

This project is derived from Apache Mahout. Upstream notices are retained in
[NOTICE](./NOTICE), and project metadata is retained in `doap_Mahout.rdf`.

## License

`mahout-musa` is licensed under the Apache 2.0 license terms listed in the
root [LICENSE](./LICENSE) file.
