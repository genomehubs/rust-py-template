# {{project-name}}

{{project-description}}

[![CI](https://github.com/{{username}}/{{project-name}}/actions/workflows/ci.yml/badge.svg)](https://github.com/{{username}}/{{project-name}}/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

## Overview

<!-- TODO: Replace this section with a description of what this project does. -->

This project exposes its core functionality as both:

- A **Rust CLI binary** (`{{project-name}}`) using the full Rust toolchain.
- A **Python library** (`{{crate_name}}`) via a compiled PyO3 extension module.

## Quick start

### Rust CLI

```bash
cargo build --release
./target/release/{{project-name}} gc-content --sequence ATGCGCTA
```

### Python library

```bash
pip install maturin
maturin develop --features extension-module
python -c "import {{crate_name}}; print({{crate_name}}.gc_content('ATGCGCTA'))"
```

## Development

See [GETTING_STARTED.md](GETTING_STARTED.md) for full environment setup and
the development workflow.

See [CONTRIBUTING.md](CONTRIBUTING.md) for code style, testing requirements,
PR process, and commit conventions.

See [AGENTS.md](AGENTS.md) for AI agent guidelines including the agent-log
convention.

## Project structure

```
src/
  core/         Pure Rust library logic — no PyO3 or clap dependencies.
  lib.rs        PyO3 module: wires core functions to Python.
  main.rs       clap CLI: wires core functions to subcommands.
  cli_meta.rs   CLI name/description constants (generator-controlled).
  generated/    Auto-generated code only. Never edited by hand.
python/
  {{crate_name}}/   Python package re-exporting the Rust extension.
tests/
  python/       pytest + Hypothesis tests.
config/         YAML config snapshots (used by the CLI generator).
agent-logs/     Committed LLM session summaries for transparency.
```
