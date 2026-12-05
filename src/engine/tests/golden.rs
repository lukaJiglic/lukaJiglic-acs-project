//! Spec 020, criteria 19 to 21 and 23: the Rust forward pass against PyTorch
//! on golden files written by `python -m tarok_train.golden`.
//!
//! `TAROK_GOLDEN_DIR` names a folder with one subfolder per network (each
//! with `model-f32.safetensors`, `model-f16.safetensors` and
//! `golden.safetensors`). Without it the test is skipped and says so; with
//! `TAROK_REQUIRE_GOLDEN=1` (forward.yml) a missing folder fails (criterion 37).

use std::path::Path;
use std::process::Command;

#[test]
fn c19_c20_c21_rust_against_pytorch_on_the_golden_files() {
    let Ok(dir) = std::env::var("TAROK_GOLDEN_DIR") else {
        if std::env::var("TAROK_REQUIRE_GOLDEN").as_deref() == Ok("1") {
            panic!("TAROK_GOLDEN_DIR is not set and TAROK_REQUIRE_GOLDEN=1");
        }
        eprintln!(
            "skipped: TAROK_GOLDEN_DIR is not set (write the files with python -m tarok_train.golden)"
        );
        return;
    };
    let mut checked = 0;
    let mut entries: Vec<_> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{dir}: {e}"))
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("golden.safetensors").is_file())
        .collect();
    entries.sort();
    for folder in entries {
        for file in ["model-f32.safetensors", "model-f16.safetensors"] {
            let weights = folder.join(file);
            let out = Command::new(env!("CARGO_BIN_EXE_net_golden"))
                .args([
                    "--weights",
                    path(&weights),
                    "--golden",
                    path(&folder.join("golden.safetensors")),
                ])
                .output()
                .expect("net_golden runs");
            let text = String::from_utf8_lossy(&out.stdout);
            assert!(
                out.status.success(),
                "{}: {}\n{}",
                weights.display(),
                text,
                String::from_utf8_lossy(&out.stderr)
            );
            assert!(text.contains("\"passed\": true"), "{text}");
            checked += 1;
        }
    }
    assert!(checked >= 2, "no golden folder under {dir}");
}

fn path(p: &Path) -> &str {
    p.to_str().expect("a UTF-8 path")
}
