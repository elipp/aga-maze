//! Mouse and touch as one, in stage coordinates.

use bevy::input::InputSystems;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::stage;

#[derive(Resource, Default)]
pub struct Pointer {
    /// The mouse, or a finger that is down.
    pub at: Option<Vec2>,
    pub pressed: bool,
    /// Where it was let go this frame: several with several fingers.
    pub released: Vec<Vec2>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Pointer>()
        .add_systems(PreUpdate, read.after(InputSystems));
}

fn read(
    window: Query<&Window, With<PrimaryWindow>>,
    camera: Query<(&Camera, &GlobalTransform)>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut pointer: ResMut<Pointer>,
) {
    *pointer = Pointer::default();
    let (Ok(window), Ok((camera, transform))) = (window.single(), camera.single()) else {
        return;
    };
    let on_stage = |point: Vec2| {
        let world = camera.viewport_to_world_2d(transform, point).ok()?;
        Some(Vec2::new(
            world.x + stage::SIZE.x / 2.0,
            stage::SIZE.y / 2.0 - world.y,
        ))
    };
    let finger = touches.iter().next().map(|touch| touch.position());
    pointer.pressed = finger.is_some() || mouse.pressed(MouseButton::Left);
    pointer.at = finger.or(window.cursor_position()).and_then(on_stage);
    pointer.released = touches
        .iter_just_released()
        .map(|touch| touch.position())
        .chain(
            window
                .cursor_position()
                .filter(|_| mouse.just_released(MouseButton::Left)),
        )
        .filter_map(on_stage)
        .collect();
}
