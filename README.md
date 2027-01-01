# ThreatFlux Hashing

[![CI](https://github.com/ThreatFlux/threatflux-hashing/actions/workflows/ci.yml/badge.svg)](https://github.com/ThreatFlux/threatflux-hashing/actions/workflows/ci.yml)
[![Security](https://github.com/ThreatFlux/threatflux-hashing/actions/workflows/security.yml/badge.svg)](https://github.com/ThreatFlux/threatflux-hashing/actions/workflows/security.yml)
[![Crates.io](https://img.shields.io/crates/v/threatflux-hashing.svg)](https://crates.io/crates/threatflux-hashing)
[![Documentation](https://docs.rs/threatflux-hashing/badge.svg)](https://docs.rs/threatflux-hashing)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.95%2B-orange.svg)](https://www.rust-lang.org)

An async file hashing library for Rust. It calculates MD5, SHA256, SHA512, and BLAKE3 digests of a file concurrently.

## Table of Contents

- [Features](#features)
- [Installation](#installation)
- [Quick Start](#quick-start)
- [Advanced Usage](#advanced-usage)
- [Performance Tips](#performance-tips)
- [Supported Algorithms](#supported-algorithms)
- [Error Handling](#error-handling)
- [Cargo features](#cargo-features)
- [Benchmarks](#benchmarks)
- [Contributing](#contributing)
- [License](#license)

## Features

- **Async API** - Built on Tokio; files are read on its blocking thread pool
- **Concurrent hashing** - Each enabled algorithm reads the file in its own blocking task
- **Selective hashing** - Choose which algorithms to calculate
- **Configurable** - Set the read buffer size and a concurrency limit
- **Optional serde support** - Serialize and deserialize hash results

## Installation

```bash
cargo add threatflux-hashing
```

The examples below also use Tokio with its `macros` and `rt-multi-thread`
features.

The minimum supported Rust version is 1.95.0.

## Quick Start

```rust
use threatflux_hashing::calculate_all_hashes;
use std::path::Path;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let hashes = calculate_all_hashes(Path::new("file.bin")).await?;

    println!("MD5:    {:?}", hashes.md5);
    println!("SHA256: {:?}", hashes.sha256);
    println!("SHA512: {:?}", hashes.sha512);
    println!("BLAKE3: {:?}", hashes.blake3);

    Ok(())
}
```

## Advanced Usage

### Custom Configuration

```rust
use threatflux_hashing::{calculate_all_hashes_with_config, HashConfig, HashAlgorithms};
use std::path::Path;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = HashConfig {
        algorithms: HashAlgorithms {
            md5: true,
            sha256: true,
            sha512: false,  // Skip SHA512 for speed
            blake3: true,
        },
        buffer_size: 16384,  // 16KB buffer
        max_concurrent_operations: 20,
    };

    let hashes = calculate_all_hashes_with_config(Path::new("file.bin"), &config).await?;
    println!("BLAKE3: {:?}", hashes.blake3);
    Ok(())
}
```

| Field | Default | Meaning |
|-------|---------|---------|
| `algorithms` | all four | Algorithms to run; the others are `None` in the result |
| `buffer_size` | 8192 | Read buffer in bytes for each algorithm, from 1 to `isize::MAX` |
| `max_concurrent_operations` | 10 | Files hashed at the same time, from 1 to `tokio::sync::Semaphore::MAX_PERMITS` |

The concurrency limit is shared by the whole process and is fixed by its first
hashing call. `calculate_all_hashes` and `calculate_md5` take no configuration, so
if one of them is first, the limit is 10. For another limit, make the call with your
configuration first: later calls keep the limit, whatever valid value they have. A
call with an invalid configuration returns an error and fixes nothing. The largest value is about 2.3 × 10^18 on
64-bit and 536,870,911 on 32-bit platforms. A call that you drop before it ends, as
after a timeout, still counts until its file is read.

### Single Hash Calculation

```rust
use threatflux_hashing::calculate_md5;
use std::path::Path;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let md5 = calculate_md5(Path::new("file.bin")).await?;
    println!("MD5: {}", md5);
    Ok(())
}
```

`HashAlgorithms::only_md5()` selects the same single algorithm for
`calculate_all_hashes_with_config`.

### Concurrent File Processing

```rust
use threatflux_hashing::calculate_all_hashes;
use tokio::task::JoinSet;
use std::path::Path;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let files = vec!["file1.bin", "file2.bin", "file3.bin"];
    let mut tasks = JoinSet::new();

    for file in files {
        tasks.spawn(async move {
            calculate_all_hashes(Path::new(file)).await
        });
    }

    while let Some(result) = tasks.join_next().await {
        match result {
            Ok(Ok(hashes)) => println!("Hashes: {:?}", hashes),
            Ok(Err(e)) => eprintln!("Hash error: {}", e),
            Err(e) => eprintln!("Task error: {}", e),
        }
    }

    Ok(())
}
```

## Performance Tips

1. **Buffer size**: Try a larger buffer (16KB-64KB) for large files, and measure it with the `buffer_sizes` benchmark
2. **Algorithm selection**: Each enabled algorithm reads the whole file again, so skip the ones you do not need
3. **Concurrency**: Set `max_concurrent_operations` in the first hashing call, before any `calculate_all_hashes` or `calculate_md5`, to suit your storage

## Supported Algorithms

| Algorithm | Hash Length | Use Case |
|-----------|-------------|----------|
| MD5       | 128 bits    | Legacy compatibility and corruption checks; not collision resistant |
| SHA256    | 256 bits    | General purpose |
| SHA512    | 512 bits    | Where a 512-bit digest is required |
| BLAKE3    | 256 bits    | New applications |

Digests are lowercase hexadecimal strings.

## Error Handling

Every function returns `HashError::Io` when an enabled algorithm cannot open or
read the file:

```rust
use threatflux_hashing::{calculate_all_hashes, HashError};
use std::path::Path;

#[tokio::main]
async fn main() {
    match calculate_all_hashes(Path::new("nonexistent.bin")).await {
        Ok(hashes) => println!("SHA256: {:?}", hashes.sha256),
        Err(HashError::Io(e)) => eprintln!("IO error: {}", e),
        Err(e) => eprintln!("Other error: {}", e),
    }
}
```

`calculate_all_hashes_with_config` returns no digests if any enabled algorithm
fails. After a success, a digest is `None` only when its algorithm was disabled.
With every algorithm disabled the file is not opened, so a missing file is not an
error. A `buffer_size` or `max_concurrent_operations` outside its range returns
`HashError::Io` with the kind `InvalidInput`. If reserving the memory for a buffer
fails, the kind is `OutOfMemory`. Some systems grant more memory than they have, and
can end the process when a large file fills the buffer, so keep `buffer_size` well
below the memory that is free. Each algorithm has a buffer of its own.

## Cargo features

- `serde` (default): derive `Serialize`/`Deserialize` for [`Hashes`].

Opt out to drop the `serde` dependency:

```bash
cargo add threatflux-hashing --no-default-features
```

[`Hashes`]: https://docs.rs/threatflux-hashing/latest/threatflux_hashing/hasher/struct.Hashes.html

## Benchmarks

```bash
cargo bench
```

The suite measures all four algorithms together at three file sizes, each
algorithm alone, and buffer sizes from 4KB to 64KB. Results depend on the CPU,
the storage and the file size.

## Contributing

Contributions are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) for the
development setup, checks and release process. Report vulnerabilities privately
as described in [SECURITY.md](SECURITY.md); participation is covered by the
[Code of Conduct](CODE_OF_CONDUCT.md).

## License

Licensed under the MIT License. See [LICENSE](LICENSE) for details.
