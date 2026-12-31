//! The concurrency limit is fixed for the whole process by the first valid call, so
//! this check has a test binary of its own and makes the invalid call first.

use std::io::ErrorKind;
use std::time::Duration;
use threatflux_hashing::{
    calculate_all_hashes, calculate_all_hashes_with_config, HashConfig, HashError,
};

#[tokio::test]
async fn a_zero_limit_does_not_block_later_calls() {
    let file = tempfile::NamedTempFile::new().unwrap();
    let config = HashConfig {
        max_concurrent_operations: 0,
        ..Default::default()
    };

    let wait = Duration::from_secs(30);
    let result = tokio::time::timeout(wait, calculate_all_hashes_with_config(file.path(), &config))
        .await
        .expect("the call with a zero limit must return");
    assert!(
        matches!(&result, Err(HashError::Io(e)) if e.kind() == ErrorKind::InvalidInput),
        "unexpected result: {result:?}"
    );

    let hashes = tokio::time::timeout(wait, calculate_all_hashes(file.path()))
        .await
        .expect("a later call must not wait for the zero limit")
        .unwrap();
    assert!(hashes.sha256.is_some());
}
