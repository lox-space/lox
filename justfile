# SPDX-FileCopyrightText: 2024 Helge Eichhorn <git@helgeeichhorn.de>
#
# SPDX-License-Identifier: MPL-2.0

_default:
    just -l

# Pyodide release to build the browser wheel against. Pins CPython, Emscripten
# and Rust; `pyodide xbuildenv search` lists the compatible releases.
pyodide_version := "314.0.5"
pyodide_python := "3.14"

# Tests that compare against packages Pyodide does not ship.
pyodide_test_excludes := "--ignore=crates/lox-space/tests/test_astropy_frames.py \
    --ignore=crates/lox-space/tests/test_frames.py \
    --ignore=crates/lox-space/tests/test_teme_frame.py \
    --ignore=crates/lox-space/tests/test_spacelink_comms.py"

build-pyo3 *FLAGS:
    uv run maturin develop --uv {{FLAGS}}

# One-off setup for the Pyodide wheel build (~2 GB download).
pyodide-setup:
    uv venv --python {{pyodide_python}} .venv-pyodide-build
    VIRTUAL_ENV=.venv-pyodide-build uv pip install pyodide-build
    .venv-pyodide-build/bin/pyodide xbuildenv install {{pyodide_version}}
    rustup toolchain install "$(.venv-pyodide-build/bin/pyodide config get rust_toolchain)" \
        --target wasm32-unknown-emscripten --profile minimal

# Build the Pyodide wheel into dist-pyodide/.
build-pyodide *FLAGS:
    rm -rf dist-pyodide
    RUSTUP_TOOLCHAIN="$(.venv-pyodide-build/bin/pyodide config get rust_toolchain)" \
        .venv-pyodide-build/bin/pyodide build -o dist-pyodide {{FLAGS}}

# Run the Python tests against the Pyodide wheel in Node.
pytest-pyodide *FLAGS:
    PATH="$PWD/.venv-pyodide-build/bin:$PATH" \
        .venv-pyodide-build/bin/pyodide venv --clear .venv-pyodide
    .venv-pyodide/bin/pip install pytest dist-pyodide/*.whl
    .venv-pyodide/bin/python -m pytest -m "not benchmark" {{pyodide_test_excludes}} {{FLAGS}}

# Pack the upstream `itur` Python wheel into target/lox-itur-data.npz.
#
# First time:
#   pip download --no-deps itur==0.4.0
#   just lox-itur-pack itur-0.4.0-py2.py3-none-any.whl
lox-itur-pack wheel:
    cargo run -p lox-itur --bin pack -- {{wheel}} target/lox-itur-data.npz

pytest *FLAGS:
    uv run pytest {{FLAGS}}

# Check lox_space.pyi against the extension with mypy.stubtest (also part of `just pytest`).
stubtest *FLAGS:
    uv run pytest crates/lox-space/tests/test_stubs.py {{FLAGS}}

rstest *FLAGS:
    cargo nextest run --all-features --lib --bins --tests --examples {{FLAGS}}

doctest *FLAGS:
    cargo test --doc --all-features {{FLAGS}}

test: rstest doctest pytest

# Lint and test lox-time on wasm32-unknown-unknown (requires wasm-pack and Node)
test-wasm:
    cargo clippy -p lox-time --target wasm32-unknown-unknown -- -D warnings
    cargo clippy -p lox-time --target wasm32-unknown-unknown --features js --all-targets -- -D warnings
    wasm-pack test --node crates/lox-time --features js --test wasm_now

# Run Rust benchmarks
bench *FLAGS:
    cargo bench -p lox-space {{FLAGS}}

# Run Python benchmarks (build the wheel with `just build-pyo3 --release` first)
bench-py *FLAGS:
    uv run pytest --codspeed crates/lox-space/tests/test_*benchmark* {{FLAGS}}

# Run tests with coverage (includes Python integration tests)
coverage *FLAGS:
    uv run --no-project tools/coverage.py {{FLAGS}}

lint-reuse *ARGS:
    git ls-files -z | xargs -0 uvx --from 'reuse[charset-normalizer]' reuse lint-file {{ARGS}}

lint-clippy *ARGS:
    cargo clippy --all-features --all-targets {{ARGS}} -- -D warnings

# Bare-metal (no_std) clippy lint. Requires the thumbv7em-none-eabi target
# (`rustup target add thumbv7em-none-eabi`).
lint-clippy-embedded *ARGS:
    cargo clippy -p lox-core -p lox-approx -p lox-bodies -p lox-time --no-default-features --features libm --target thumbv7em-none-eabi {{ARGS}} -- -D warnings
    cargo clippy -p lox-core -p lox-approx -p lox-bodies -p lox-time --no-default-features --features libm,serde --target thumbv7em-none-eabi {{ARGS}} -- -D warnings

# Check that every lox-space feature compiles on its own, so downstream
# crates can depend on a slice of the toolbox. Requires cargo-hack.
lint-features *ARGS:
    cargo hack check -p lox-space --each-feature --all-targets {{ARGS}}

# Lint and check the formatting of the Python code, stub and Markdown snippets
lint-ruff:
    uv run --only-group lint ruff check
    uv run --only-group lint ruff format --check

# Fix lint findings and format the Python code, stub and Markdown snippets
fmt-py:
    uv run --only-group lint ruff check --fix
    uv run --only-group lint ruff format

lint-rustfmt *ARGS:
    cargo fmt --check {{ARGS}}

# Check that both READMEs match the lox-space crate documentation
lint-readme *ARGS:
    cargo rdme --check {{ARGS}}
    cargo rdme --check --readme-path README.md {{ARGS}}

lint: lint-reuse lint-clippy lint-rustfmt lint-ruff lint-readme

# Regenerate both READMEs from the lox-space crate documentation
readme *ARGS:
    cargo rdme {{ARGS}}
    cargo rdme --readme-path README.md {{ARGS}}

# Add the current author's SPDX header to new or modified files
headers:
    uv run --no-project tools/add_spdx_headers.py

install-hooks:
    lefthook install

# Build Python documentation with zensical
docs-build:
    uv run --group docs zensical build

# Serve Python documentation with live reload
docs-serve:
    uv run --group docs zensical serve

# Serve Python documentation and open in browser
docs-open:
    uv run --group docs zensical serve --open
