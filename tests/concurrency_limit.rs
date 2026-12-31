//! The concurrency limit is fixed for the whole process by the first valid call, so
//! this check has a test binary of its own and makes the invalid calls first.

use std::io::ErrorKind;
use std::time::Duration;
use threatflux_hashing::{
    calculate_all_hashes, calculate_all_hashes_with_config, HashConfig, HashError,
};
use tokio::sync::Semaphore;

#[tokio::test]
async fn invalid_limits_do_not_affect_later_calls() {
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

    // The largest limit is valid, and fixes the shared limit here
    let config = with_limit(Semaphore::MAX_PERMITS);
    calculate_all_hashes_with_config(file.path(), &config)
        .await
        .unwrap();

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
