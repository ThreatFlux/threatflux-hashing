//! The peak memory is counted for the whole process, so this check has a test binary of
//! its own.
#![cfg(target_os = "linux")]

use threatflux_hashing::{calculate_all_hashes, calculate_all_hashes_with_config, HashConfig};

const MIB: usize = 1 << 20;

fn peak_memory() -> usize {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let line = status.lines().find_map(|line| line.strip_prefix("VmHWM:"));
    let number = line.and_then(|line| line.trim().strip_suffix("kB"));
    number.unwrap().trim().parse::<usize>().unwrap() * 1024
}

#[tokio::test]
async fn test_a_large_buffer_uses_no_more_memory_than_the_file() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("file");
    std::fs::write(&path, b"not empty").unwrap();
    let expected = calculate_all_hashes(&path).await.unwrap();
    let config = HashConfig {
        buffer_size: 256 * MIB,
        ..Default::default()
    };

    let hashes = calculate_all_hashes_with_config(&path, &config).await;

    assert_eq!(hashes.unwrap().sha256, expected.sha256);
    let peak = peak_memory();
    assert!(peak < 128 * MIB, "{} MiB used", peak / MIB);
}
