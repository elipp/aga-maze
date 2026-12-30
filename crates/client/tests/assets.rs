//! The exported files that the game loads by number are there, and the sounds decode.
//! They need the export in `assets/decomp`, which `needs_assets_…` says.

use std::path::Path;

use bevy::audio::{AudioSource, Decodable};

const ASSETS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/decomp");

#[test]
fn needs_assets_sounds_decode() {
    for id in [14, 51, 54, 55, 57, 58] {
        let bytes = std::fs::read(format!("{ASSETS}/sounds/{id}.mp3")).unwrap();
        let source = AudioSource {
            bytes: bytes.into(),
        };
        let samples: Vec<_> = source.decoder().collect();
        let peak = samples.iter().fold(0.0f32, |a, s| a.max(s.abs()));
        println!("{id}: {} samples, peak {peak}", samples.len());
        assert!(peak > 0.01, "sound {id} is silent");
    }
}

#[test]
fn needs_assets_pictures_exist() {
    let mut files: Vec<String> = Vec::new();
    files.extend([3, 4, 6, 7, 8, 9].map(|n| format!("frames/{n}.png")));
    for (sprite, frames) in [(12, 4), (30, 4), (50, 70), (53, 1), (68, 25)] {
        files.extend((1..=frames).map(|n| format!("sprites/DefineSprite_{sprite}/{n}.png")));
    }
    for button in [35, 37, 45, 60, 61, 63, 64, 65] {
        files.extend(["2_over", "3_down"].map(|l| format!("buttons/DefineButton2_{button}/{l}.png")));
    }
    for file in files {
        assert!(Path::new(ASSETS).join(&file).exists(), "{file}");
    }
}
