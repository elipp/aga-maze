//! The original's stage: 500 × 400 pixels from the top left corner, scaled to the window.

use bevy::camera::ScalingMode;
use bevy::prelude::*;

use crate::art::ART_SCALE;

pub const SIZE: Vec2 = Vec2::new(500.0, 400.0);
/// The board's top left corner.
pub const BOARD: Vec2 = Vec2::new(20.0, 20.0);

pub fn plugin(app: &mut App) {
    app.insert_resource(ClearColor(Color::srgb_u8(0x33, 0x33, 0x66)))
        .add_systems(Startup, spawn_camera);
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: SIZE.x,
                min_height: SIZE.y,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

/// Where a point of the stage is in the world.
pub fn at(point: Vec2, z: f32) -> Vec3 {
    Vec3::new(point.x - SIZE.x / 2.0, SIZE.y / 2.0 - point.y, z)
}

/// The transform of a picture from the export at a point of the stage.
pub fn picture(point: Vec2, z: f32) -> Transform {
    Transform::from_translation(at(point, z)).with_scale(Vec3::splat(1.0 / ART_SCALE))
}
