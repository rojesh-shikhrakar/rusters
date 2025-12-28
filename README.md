# Rusters

🦀 Rust exercises to Practices DSA and More

Recommended after you graduate from [Rustlings](https://github.com/rust-lang/rustlings)

Ruster works by fetching exercises from git repositories and providing commands to verify your solutions.

## Installation

To install `rusters`, you can build it from source:

```bash
cargo install --path .
```

Or run it directly using `cargo run`.

## Usage

### 1. Initialize Exercises

First, you need to download the exercises. You can use the official `rustlings` repository or any compatible git repository.

```bash
# Clone the default rustlings repo
rusters init

# Or clone a specific repository
rusters init <repository-url>
```

This will clone the repository into an `exercises` directory in your current path.

### 2. List Exercises

To see the list of available exercises:

```bash
rusters list
```

### 3. Verify Exercises

To check your solution for a specific exercise:

```bash
rusters verify <exercise-name>
```

To verify all exercises:

```bash
rusters verify
```

### 4. Watch Mode

The most convenient way to work is using watch mode. This command will watch the `exercises` directory for file changes and automatically run verification.

```bash
rusters watch
```

### 5. Hints

If you are stuck on an exercise, you can request a hint:

```bash
rusters hint <exercise-name>
```

## Creating Custom Exercises

You can create your own course by creating a git repository with an `info.toml` file in the root.

### `info.toml` Format

```toml
title = "My Rust Course"

[[exercises]]
name = "intro"
path = "exercises/intro.rs"
mode = "compile" # or "test"
hint = "Make sure to print Hello World!"
```

- **name**: A unique identifier for the exercise.
- **path**: Relative path to the Rust file.
- **mode**:
    - `"compile"`: Checks if the code compiles successfully.
    - `"test"`: Compiles and runs the tests defined in the file.
- **hint**: A helpful message shown when verification fails.
