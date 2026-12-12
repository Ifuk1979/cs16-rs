//! CN build: fetch the embedded CJK fallback font (Noto Sans CJK SC Regular,
//! SIL OFL 1.1) at compile time so Chinese UI text never renders as tofu boxes.
//! The font binary is not committed to the repository; CI runners have network
//! access. Any failure leaves an empty file and the client simply runs without
//! the embedded font (build must not break).

use std::path::PathBuf;
use std::process::Command;

const FONT_URL: &str = "https://raw.githubusercontent.com/notofonts/noto-cjk/main/Sans/OTF/SimplifiedChinese/NotoSansCJKsc-Regular.otf";
const FONT_SIZE: u64 = 16_437_364;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap_or_default());
    let dest = out_dir.join("NotoSansCJKsc-Regular.otf");

    let valid = |p: &PathBuf| -> bool {
        let Ok(meta) = std::fs::metadata(p) else {
            return false;
        };
        if meta.len() != FONT_SIZE {
            return false;
        }
        let Ok(mut f) = std::fs::File::open(p) else {
            return false;
        };
        use std::io::Read;
        let mut magic = [0u8; 4];
        f.read_exact(&mut magic).is_ok() && &magic == b"OTTO"
    };

    if valid(&dest) {
        return;
    }

    // Try curl (present on GitHub windows/ubuntu/macos runners), then wget.
    let tmp = out_dir.join("NotoSansCJKsc-Regular.otf.part");
    let attempts: Vec<Vec<String>> = vec![
        vec![
            "curl".into(),
            "-fsSL".into(),
            "--retry".into(),
            "3".into(),
            "-o".into(),
            tmp.to_string_lossy().into_owned(),
            FONT_URL.into(),
        ],
        vec![
            "wget".into(),
            "-q".into(),
            "-O".into(),
            tmp.to_string_lossy().into_owned(),
            FONT_URL.into(),
        ],
    ];
    for args in attempts {
        let ok = Command::new(&args[0])
            .args(&args[1..])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok && valid(&tmp) {
            let _ = std::fs::rename(&tmp, &dest);
            if valid(&dest) {
                return;
            }
        }
    }

    // Fallback: empty placeholder; embedded_cjk_font_bytes() returns an empty
    // slice and callers skip registration.
    println!("cargo:warning=CN build: CJK font download failed; building without embedded font");
    let _ = std::fs::write(&dest, []);
}
