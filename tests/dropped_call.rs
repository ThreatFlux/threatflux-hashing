//! The concurrency limit is fixed for the whole process by the first valid call, here to
//! one, so this check has a test binary of its own.
#![cfg(unix)]

use std::fs::{File, OpenOptions};
use std::future::Future;
use std::path::Path;
use std::time::Duration;
use threatflux_hashing::{
    calculate_all_hashes_with_config, calculate_md5, HashAlgorithms, HashConfig,
};

/// Start hashing the pipe, drop the call once its worker reads, and return the open pipe.
/// The worker reads until the pipe is closed.
async fn drop_while_reading<T>(pipe: &Path, call: impl Future<Output = T>) -> File {
    let path = pipe.to_path_buf();
    // This waits until the pipe is opened to read it
    let writer = tokio::task::spawn_blocking(move || {
        let options = OpenOptions::new().write(true).open(path);
        options.unwrap()
    });
    tokio::select! {
        _ = call => panic!("the call must wait for the end of the pipe"),
        open = writer => open.unwrap(),
    }
}

#[tokio::test]
async fn a_dropped_call_counts_until_its_file_is_read() {
    let folder = tempfile::tempdir().unwrap();
    let (pipe, file) = (folder.path().join("pipe"), folder.path().join("file"));
    std::fs::write(&file, "data").unwrap();
    let status = std::process::Command::new("mkfifo").arg(&pipe).status();
    assert!(status.unwrap().success());
    let config = HashConfig {
        algorithms: HashAlgorithms {
            md5: false,
            sha256: true,
            sha512: false,
            blake3: false,
        },
        max_concurrent_operations: 1,
        ..Default::default()
    };

    for single_hash in [false, true] {
        let open_pipe = if single_hash {
            drop_while_reading(&pipe, calculate_md5(&pipe)).await
        } else {
            drop_while_reading(&pipe, calculate_all_hashes_with_config(&pipe, &config)).await
        };

        let next = calculate_all_hashes_with_config(&file, &config);
        tokio::pin!(next);
        let early = tokio::time::timeout(Duration::from_millis(300), &mut next).await;
        assert!(early.is_err(), "the next file was read at the same time");

        drop(open_pipe);
        let result = tokio::time::timeout(Duration::from_secs(30), next).await;
        assert!(result.expect("the next file is read now").is_ok());
    }
}
