use bevy::prelude::*;

use crate::Happened;
use crate::art::Art;

/// The player turned a tile.
#[derive(Message)]
pub struct Turned;

pub fn plugin(app: &mut App) {
    app.add_message::<Turned>().add_systems(Update, play);
}

fn play(
    mut commands: Commands,
    art: Res<Art>,
    mut happened: MessageReader<Happened>,
    mut turned: MessageReader<Turned>,
) {
    let events = happened.read().filter_map(|Happened(event)| match event {
        maze::Event::Birth => Some(51),
        maze::Event::Fast => Some(54),
        maze::Event::Wing => Some(55),
        maze::Event::Fly => Some(57),
        maze::Event::Fall => Some(58),
        maze::Event::GameOver => None,
    });
    for id in events.chain(turned.read().map(|_| 14)) {
        commands.spawn((
            AudioPlayer::new(art.sound(id)),
            PlaybackSettings::DESPAWN,
        ));
    }
}
