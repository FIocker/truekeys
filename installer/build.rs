// Embeds what the installer puts in the game folder, so it is one file to download: the runtime
// built as the stand-in DLL, the icon library, the default truekeys.ini and the earlier defaults
// (for upgrading a user's ini). Build those first (README.md, Build).
use std::path::{Path, PathBuf};

fn main() {
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("..");
    let need = |rel: &str| -> PathBuf {
        let p = root.join(rel);
        println!("cargo:rerun-if-changed={}", p.display());
        if !p.is_file() {
            panic!("{} is missing: build it first (README.md, Build: the stand-in DLL and the icon library)", p.display());
        }
        p.canonicalize().unwrap()
    };
    let standin = need("target/standin/x86_64-pc-windows-msvc/release/truekeys_runtime.dll");
    let library = need("out/input_icons_truekeys.gfx");
    let ini = need("config/truekeys.ini");
    let previous_dir = root.join("config/previous");
    println!("cargo:rerun-if-changed={}", previous_dir.display());
    let mut previous: Vec<PathBuf> = std::fs::read_dir(&previous_dir)
        .map(|d| d.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "ini")).collect())
        .unwrap_or_default();
    previous.sort();
    let lit = |p: &Path| format!("{:?}", p.canonicalize().unwrap().display().to_string());
    let mut code = String::new();
    code.push_str(&format!("pub static STANDIN: &[u8] = include_bytes!({});\n", lit(&standin)));
    code.push_str(&format!("pub static LIBRARY: &[u8] = include_bytes!({});\n", lit(&library)));
    code.push_str(&format!("pub static INI: &str = include_str!({});\n", lit(&ini)));
    code.push_str("pub static PREVIOUS_INIS: &[(&str, &str)] = &[\n");
    for p in &previous {
        let name = p.file_name().unwrap().to_string_lossy();
        code.push_str(&format!("    ({:?}, include_str!({})),\n", name, lit(p)));
    }
    code.push_str("];\n");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("payload.rs");
    std::fs::write(out, code).unwrap();
}
