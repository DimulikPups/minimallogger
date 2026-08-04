# rustlogger

A small Rust logger for colored terminal output and plain-text file logging.

The project provides a fluent API for common log levels, nested messages, and grouped log output. It is intentionally compact and serves as a foundation for experimenting with logging features in Rust.

## Features

- `trace`, `debug`, `warning`, and `error` log levels;
- nested messages with `sublog`;
- group completion with `lastlog`;
- colored terminal output;
- plain-text file output without terminal color escape codes;
- UTC timestamps with millisecond precision;
- `std::io::Result`-based error handling;
- chainable logger methods.

## Requirements

- Rust and Cargo;
- Rust edition 2024.

Install Rust from the official website: <https://www.rust-lang.org/tools/install>.

## Running the Example

```bash
git clone <repository-url>
cd rustlogger
cargo run
```

The example application demonstrates a complete workflow: loading configuration, connecting to a database, starting an HTTP server, processing requests, recovering from an error, running health checks, and shutting down.

Messages are printed to the terminal. A `log.txt` file is created in the project directory and opened in append mode.

## Usage

```rust
mod minimallogger;

use minimallogger::{Logger, MinimalLogger};

fn main() -> std::io::Result<()> {
    let mut logger = MinimalLogger::new("log.txt")?;

    logger
        .trace("Application startup")?
        .sublog("Loading configuration")?
        .sublog("Connecting to database")?
        .lastlog("Application is ready")?;

    logger.debug("Request processed")?;
    logger.warning("Response time exceeded threshold")?;
    logger.error("Background worker stopped")?;

    Ok(())
}
```

Every logging method returns `std::io::Result`, so file creation and write errors can be propagated with the `?` operator.

## Example Output

```text
  [TRACE]
  -> | 2026-08-04 16:26:32.499 UTC | Application startup
    | 2026-08-04 16:26:32.500 UTC | Loading configuration
    | 2026-08-04 16:26:32.500 UTC | Connecting to database
  <- | 2026-08-04 16:26:32.501 UTC | Application is ready

  [WARNING]
  -> | 2026-08-04 16:26:33.100 UTC | Response time exceeded threshold
```

Colors are applied only to terminal output. The log file contains plain-text messages.

## Development Commands

```bash
cargo check
cargo fmt -- --check
cargo clippy -- -D warnings
cargo test
```

## Project Structure

```text
.
├── Cargo.toml
├── main.rs
├── minimallogger.rs
└── log.txt
```

`log.txt` is created automatically when the application runs and may not exist in a clean checkout.

## Status

This project is in an early development stage. Possible future improvements include configurable log formats, additional levels, file rotation, and automated tests.

## License

No license has been selected yet.
