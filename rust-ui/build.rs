use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const ICON_16X16: [&str; 16] = [
    "................",
    "................",
    "KKKKKKKKKKKKKKKK",
    "KWWWWWWWWWWWWWWD",
    "KWTTTTTTTTTTTTDK",
    "KWTTTTKKKKTTTTDK",
    "KWTTTKWWWWKTTTDK",
    "KWTTKWWCCWWKTTDK",
    "KWTTKWWWWSSKTTDK",
    "KWTTTKWSSSKTTTDK",
    "KWTTTTKKKKTTTTDK",
    "KWTTTTTTTTTTTTDK",
    "KDDDDDDDDDDDDDDK",
    "KKKKKKKKKKKKKKKK",
    "................",
    "................",
];

fn palette_bgra(ch: u8) -> [u8; 4] {
    match ch {
        b'K' => [0, 0, 0, 255],
        b'W' => [255, 255, 255, 255],
        b'S' => [223, 223, 223, 255],
        b'G' => [192, 192, 192, 255],
        b'D' => [128, 128, 128, 255],
        b'T' => [128, 128, 0, 255], // BGRA for #008080 teal
        b'N' => [128, 0, 0, 255],   // BGRA for #000080 navy
        b'C' => [224, 224, 0, 255], // BGRA for #00E0E0 cyan
        _ => [0, 0, 0, 0],
    }
}

/// Builds a 32-bit DIB entry (BITMAPINFOHEADER + bottom-up BGRA pixels + AND mask) for Windows ICO
fn build_dib_entry(scale: usize) -> Vec<u8> {
    let w = 16 * scale;
    let h = 16 * scale;
    let and_row_bytes = ((w + 31) / 32) * 4;
    let pixel_bytes = w * h * 4;
    let and_bytes = and_row_bytes * h;

    let mut dib = Vec::with_capacity(40 + pixel_bytes + and_bytes);
    // BITMAPINFOHEADER (40 bytes)
    dib.extend_from_slice(&40u32.to_le_bytes());              // biSize
    dib.extend_from_slice(&(w as i32).to_le_bytes());         // biWidth
    dib.extend_from_slice(&((h * 2) as i32).to_le_bytes());   // biHeight (2x for XOR + AND masks)
    dib.extend_from_slice(&1u16.to_le_bytes());               // biPlanes
    dib.extend_from_slice(&32u16.to_le_bytes());              // biBitCount
    dib.extend_from_slice(&0u32.to_le_bytes());               // biCompression (BI_RGB)
    dib.extend_from_slice(&((pixel_bytes + and_bytes) as u32).to_le_bytes()); // biSizeImage
    dib.extend_from_slice(&0i32.to_le_bytes());               // biXPelsPerMeter
    dib.extend_from_slice(&0i32.to_le_bytes());               // biYPelsPerMeter
    dib.extend_from_slice(&0u32.to_le_bytes());               // biClrUsed
    dib.extend_from_slice(&0u32.to_le_bytes());               // biClrImportant

    // Bottom-up BGRA pixels
    for y in (0..h).rev() {
        let row = ICON_16X16[y / scale].as_bytes();
        for x in 0..w {
            dib.extend_from_slice(&palette_bgra(row[x / scale]));
        }
    }

    // Bottom-up 1bpp AND mask (1 = transparent, 0 = opaque)
    for y in (0..h).rev() {
        let row = ICON_16X16[y / scale].as_bytes();
        let mut mask_row = vec![0u8; and_row_bytes];
        for x in 0..w {
            if row[x / scale] == b'.' {
                mask_row[x / 8] |= 0x80 >> (x % 8);
            }
        }
        dib.extend_from_slice(&mask_row);
    }

    dib
}

fn build_multi_size_ico() -> Vec<u8> {
    let entries: Vec<(u8, Vec<u8>)> = vec![
        (16, build_dib_entry(1)),
        (32, build_dib_entry(2)),
        (48, build_dib_entry(3)),
    ];
    let count = entries.len() as u16;
    let mut ico = Vec::new();
    // ICONDIR header (6 bytes)
    ico.extend_from_slice(&0u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes()); // type = ICO
    ico.extend_from_slice(&count.to_le_bytes());

    let mut offset = 6u32 + (entries.len() as u32) * 16;
    for (dim, dib) in &entries {
        ico.push(*dim);                                    // bWidth
        ico.push(*dim);                                    // bHeight
        ico.push(0);                                       // bColorCount
        ico.push(0);                                       // bReserved
        ico.extend_from_slice(&1u16.to_le_bytes());        // wPlanes
        ico.extend_from_slice(&32u16.to_le_bytes());       // wBitCount
        ico.extend_from_slice(&(dib.len() as u32).to_le_bytes());
        ico.extend_from_slice(&offset.to_le_bytes());
        offset += dib.len() as u32;
    }
    for (_, dib) in entries {
        ico.extend_from_slice(&dib);
    }
    ico
}

fn find_rc_exe() -> Option<PathBuf> {
    if Command::new("rc.exe").arg("/?").output().is_ok() {
        return Some(PathBuf::from("rc.exe"));
    }
    let kits_bin = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(read_dir) = fs::read_dir(kits_bin) {
        let mut versions: Vec<PathBuf> = read_dir
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        versions.sort();
        for v in versions.into_iter().rev() {
            let candidate = v.join("x64").join("rc.exe");
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    None
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR missing"));
    let ico_path = out_dir.join("app.ico");
    let rc_path = out_dir.join("app.rc");
    let res_path = out_dir.join("app.res");

    fs::write(&ico_path, build_multi_size_ico()).expect("failed to write app.ico");
    fs::write(&rc_path, "1 ICON \"app.ico\"\r\n").expect("failed to write app.rc");

    if let Some(rc_exe) = find_rc_exe() {
        let status = Command::new(rc_exe)
            .arg("/nologo")
            .arg("/fo")
            .arg(&res_path)
            .arg(&rc_path)
            .status()
            .expect("failed to execute rc.exe");
        if status.success() {
            println!("cargo:rustc-link-arg-bins={}", res_path.display());
        } else {
            println!("cargo:warning=rc.exe failed with status {status}");
        }
    } else {
        println!("cargo:warning=rc.exe not found; skipping Windows Explorer icon embedding");
    }
}
