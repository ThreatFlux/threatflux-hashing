//! The concurrency limit is fixed for the whole process by the first valid call, so
//! this check has a test binary of its own and makes the invalid calls first.

use std::io::ErrorKind;
use std::time::Duration;
#[cfg(unix)]
use threatflux_hashing::HashAlgorithms;
use threatflux_hashing::{
    calculate_all_hashes, calculate_all_hashes_with_config, HashConfig, HashError,
};
use tokio::sync::Semaphore;

/// Hash two pipes, of which the first gets its data only after the second was read.
/// This ends only if both calls run at the same time.
#[cfg(unix)]
async fn assert_two_calls_run_at_the_same_time() {
    let folder = tempfile::tempdir().unwrap();
    let [first, second] = ["first", "second"].map(|name| folder.path().join(name));
    let status = std::process::Command::new("mkfifo")
        .args([&first, &second])
        .status();
    assert!(status.unwrap().success());
    let config = HashConfig {
        algorithms: HashAlgorithms {
            md5: false,
            sha512: false,
            blake3: false,
            sha256: true,
        },
        ..Default::default()
    };
    let pipes = [second.clone(), first.clone()];
    // Each write waits until the pipe is opened to read it
    let writer = std::thread::spawn(move || pipes.map(|pipe| std::fs::write(pipe, "data")));
    let calls = async {
        tokio::join!(
            calculate_all_hashes_with_config(&first, &config),
            calculate_all_hashes_with_config(&second, &config),
        )
    };
    let result = tokio::time::timeout(Duration::from_secs(10), calls).await;
    if result.is_err() {
        // Let every waiting thread go on, or the test would not end
        for pipe in [&first, &second] {
            let mut options = std::fs::OpenOptions::new();
            options.read(true).write(true).open(pipe).unwrap();
        }
    }
    let (first, second) = result.expect("the calls must not wait for each other");
    assert_eq!(first.unwrap().sha256, second.unwrap().sha256);
    for written in writer.join().unwrap() {
        written.unwrap();
    }
}

#[tokio::test]
async fn invalid_settings_do_not_affect_later_calls() {
    let file = tempfile::NamedTempFile::new().unwrap();
    let wait = Duration::from_secs(30);
    let with_limit = |max_concurrent_operations| HashConfig {
        max_concurrent_operations,
        ..Default::default()
    };

    for limit in [Semaphore::MAX_PERMITS + 1, usize::MAX, 0] {
        let config = with_limit(limit);
        let call = calculate_all_hashes_with_config(file.path(), &config);
        let result = tokio::time::timeout(wait, call)
            .await
            .expect("a call with an invalid limit must return");
        assert!(
            matches!(&result, Err(HashError::Io(e)) if e.kind() == ErrorKind::InvalidInput),
            "unexpected result for {limit}: {result:?}"
        );
    }

    // Neither does a buffer that cannot exist fix the shared limit, here to one call
    for buffer_size in [usize::MAX, isize::MAX.unsigned_abs() + 1, 0] {
        let config = HashConfig {
            buffer_size,
            ..with_limit(1)
        };
        let result = calculate_all_hashes_with_config(file.path(), &config).await;
        assert!(
            matches!(&result, Err(HashError::Io(e)) if e.kind() == ErrorKind::InvalidInput),
            "unexpected result for {buffer_size}: {result:?}"
        );
    }

    // The largest limit is valid, and fixes the shared limit here
    let config = with_limit(Semaphore::MAX_PERMITS);
    calculate_all_hashes_with_config(file.path(), &config)
        .await
        .unwrap();

    #[cfg(unix)]
    assert_two_calls_run_at_the_same_time().await;

    // An invalid limit stays an error once the shared limit is fixed
    let config = with_limit(usize::MAX);
    let result = calculate_all_hashes_with_config(file.path(), &config).await;
    assert!(matches!(result, Err(HashError::Io(_))), "{result:?}");

    let hashes = tokio::time::timeout(wait, calculate_all_hashes(file.path()))
        .await
        .expect("a later call must not wait")
        .unwrap();
    assert!(hashes.sha256.is_some());
}
