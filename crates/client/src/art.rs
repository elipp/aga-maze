//! The embedded art, all decoded at startup: loading on first use leaves blank frames.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::audio::AudioSource;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;

mod files {
    include!(concat!(env!("OUT_DIR"), "/art.rs"));
}
pub use files::ART_SCALE;

#[derive(Resource)]
pub struct Art {
    images: HashMap<&'static str, Handle<Image>>,
    sounds: HashMap<&'static str, Handle<AudioSource>>,
}

impl FromWorld for Art {
    fn from_world(world: &mut World) -> Self {
        let mut art = Art {
            images: HashMap::new(),
            sounds: HashMap::new(),
        };
        for &(path, bytes) in files::FILES {
            if path.ends_with(".png") {
                let image = Image::from_buffer(
                    bytes,
                    ImageType::Extension("png"),
                    CompressedImageFormats::NONE,
                    true,
                    ImageSampler::linear(),
                    RenderAssetUsages::default(),
                )
                .unwrap_or_else(|e| panic!("{path}: {e}"));
                let handle = world.resource_mut::<Assets<Image>>().add(image);
                art.images.insert(path, handle);
            } else {
                let source = AudioSource {
                    bytes: bytes.into(),
                };
                let handle = world.resource_mut::<Assets<AudioSource>>().add(source);
                art.sounds.insert(path, handle);
            }
        }
        art
    }
}

impl Art {
    fn image(&self, path: &str) -> Handle<Image> {
        self.images
            .get(path)
            .unwrap_or_else(|| panic!("{path} is not embedded (build.rs)"))
            .clone()
    }

    pub fn frame(&self, number: u8) -> Handle<Image> {
        self.image(&format!("frames/{number}.png"))
    }

    pub fn sprite(&self, id: u8, frame: u8) -> Handle<Image> {
        self.image(&format!("sprites/DefineSprite_{id}/{frame}.png"))
    }

    pub fn button(&self, id: u8, look: &str) -> Handle<Image> {
        self.image(&format!("buttons/DefineButton2_{id}/{look}.png"))
    }

    pub fn sound(&self, id: u8) -> Handle<AudioSource> {
        self.sounds[format!("sounds/{id}.mp3").as_str()].clone()
    }
}
