# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
cargo build          # Build the project
cargo run -- <cmd>   # Run without installing (e.g. cargo run -- list)
cargo check          # Fast type-check without producing a binary
cargo clippy         # Lint
cargo install --path .  # Install rusters binary globally
```

There are no tests in this project yet. `cargo test` will run but find nothing.

## Architecture

`rusters` is a Rustlings-style CLI tool that fetches Rust exercise repositories and manages/verifies solutions. It is a single binary with five subcommands dispatched from `main.rs`.

**Data flow:**
1. `init` clones a git repo (defaults to rustlings) into an `exercises/` directory via shell `git` invocation.
2. All other commands read `info.toml` (searched first at `./info.toml`, then `./exercises/info.toml`) — this file is provided by the cloned exercise repo, not by rusters itself.
3. `verify` invokes `rustc` directly (not `cargo`) to compile each exercise file to a temp dir. Mode `"compile"` checks compilation only; mode `"test"` adds `--test` and then runs the binary.
4. `state.rs` persists completed exercises to `.rusters_state.toml` (TOML, in the working directory).
5. `watch` uses the `notify` crate to watch the exercise directory and re-runs `verify::run(None)` on any `Modify` event.

**Module responsibilities:**
- `cli.rs` — Clap struct/enum definitions only, no logic
- `config.rs` — `Course`/`Exercise` deserialization from `info.toml`
- `state.rs` — load/save `.rusters_state.toml` tracking completed exercise names
- `init.rs` — shell out to `git clone`
- `verify.rs` — `run`, `list`, `hint` public functions; `find_config` and `verify_exercise` are internal
- `watch.rs` — file watcher loop; duplicates `find_config` from `verify.rs` (known tech debt)

**Known issue:** `find_config` is duplicated between `verify.rs` and `watch.rs`. If extracting it, the natural home is `config.rs`.
