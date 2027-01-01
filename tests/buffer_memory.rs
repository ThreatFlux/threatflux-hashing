//! The peak memory is counted for the whole process, so this check has a test binary of
//! its own.
#![cfg(target_os = "linux")]

use threatflux_hashing::{calculate_all_hashes_with_config, HashAlgorithms, HashConfig};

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
    // One algorithm, so that only one buffer is reserved
    let config = HashConfig {
        algorithms: HashAlgorithms {
            md5: false,
            sha256: false,
            sha512: false,
            blake3: true,
        },
        buffer_size: 256 * MIB,
        ..Default::default()
    };

    let hashes = calculate_all_hashes_with_config(&path, &config).await;

    let expected = blake3::hash(b"not empty").to_string();
    assert_eq!(hashes.unwrap().blake3, Some(expected));
    let peak = peak_memory();
    assert!(peak < 128 * MIB, "{} MiB used", peak / MIB);
}
