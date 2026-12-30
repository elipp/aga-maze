//! Aga Maze in Bevy: draws the game of the `maze` crate with the art of the Flash original.

mod art;
mod board;
mod pointer;
mod screen;
mod sound;
mod stage;

use bevy::prelude::*;

/// The game being played, or the last one.
#[derive(Resource)]
pub struct Session(pub maze::Game);

/// What the game reported in its last tick.
#[derive(Message)]
pub struct Happened(pub maze::Event);

pub fn run() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Aga Maze".into(),
                resolution: (1000, 800).into(),
                ..default()
            }),
            ..default()
        }))
        .init_resource::<art::Art>()
        .insert_resource(Time::<Fixed>::from_hz(maze::TICK_HZ))
        .add_message::<Happened>()
        .add_plugins((
            stage::plugin,
            pointer::plugin,
            screen::plugin,
            board::plugin,
            sound::plugin,
        ))
        .run();
}
