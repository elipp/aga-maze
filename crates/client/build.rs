//! Embeds the used part of the FFDec export (`assets/decomp`): `FILES` and `ART_SCALE`.

use std::fmt::Write;
use std::path::Path;

const DIRS: &[&str] = &[
    "frames",
    "sounds",
    "sprites/DefineSprite_12",
    "sprites/DefineSprite_30",
    "sprites/DefineSprite_50",
    "sprites/DefineSprite_53",
    "sprites/DefineSprite_68",
    "buttons/DefineButton2_35",
    "buttons/DefineButton2_37",
    "buttons/DefineButton2_45",
    "buttons/DefineButton2_60",
    "buttons/DefineButton2_61",
    "buttons/DefineButton2_63",
    "buttons/DefineButton2_64",
    "buttons/DefineButton2_65",
];

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/decomp");
    let root = root
        .canonicalize()
        .expect("the FFDec export is in assets/decomp");
    let mut out = String::from("pub static FILES: &[(&str, &[u8])] = &[\n");
    for dir in DIRS {
        println!("cargo::rerun-if-changed={}", root.join(dir).display());
        let mut names: Vec<String> = std::fs::read_dir(root.join(dir))
            .unwrap_or_else(|e| panic!("{dir}: {e}"))
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            // `-1.wav` is an empty stream.
            .filter(|name| name.ends_with(".png") || name.ends_with(".mp3"))
            .collect();
        names.sort();
        for name in names {
            let path = root.join(dir).join(&name);
            println!("cargo::rerun-if-changed={}", path.display());
            writeln!(out, "({:?}, include_bytes!({path:?})),", format!("{dir}/{name}")).unwrap();
        }
    }
    out.push_str("];\n");

    // The export's zoom: the stage is 500 wide. (A PNG's width is at byte 16.)
    let png = std::fs::read(root.join("frames/6.png")).unwrap();
    let width = u32::from_be_bytes(png[16..20].try_into().unwrap());
    writeln!(out, "pub const ART_SCALE: f32 = {:?};", width as f32 / 500.0).unwrap();

    let dir = std::env::var("OUT_DIR").unwrap();
    std::fs::write(Path::new(&dir).join("art.rs"), out).unwrap();
}
