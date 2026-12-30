//! The tiles, the girl and her arrow.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;
use bevy::sprite::Anchor;

use maze::{Dir, Kind, SIZE, TILE, Tile};

use crate::art::Art;
use crate::pointer::Pointer;
use crate::screen::Screen;
use crate::sound::Turned;
use crate::{Session, stage};

/// The girl's pictures, and where her feet's shadow (the sprite's origin) is in them.
const GIRL: Vec2 = Vec2::new(69.0, 139.0);
const GIRL_ORIGIN: Vec2 = Vec2::new(34.36, 108.53);

/// Above the panels (10): at the board's edge it points onto the border.
const ARROW_Z: f32 = 10.5;

#[derive(Component)]
struct TileAt(usize, usize);

#[derive(Component)]
struct Girl;

#[derive(Component)]
struct Arrow;

/// The girl's position in the last two ticks, to draw her between them.
#[derive(Resource, Default)]
struct Steps {
    from: Vec2,
    to: Vec2,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Steps>()
        .add_systems(Startup, spawn)
        .add_systems(FixedPostUpdate, record.run_if(in_state(Screen::Play)))
        .add_systems(
            Update,
            (
                turn.run_if(in_state(Screen::Play)),
                (show_tiles, show_girl),
            )
                .chain(),
        );
}

fn spawn(mut commands: Commands, art: Res<Art>) {
    for x in 0..SIZE {
        for y in 0..SIZE {
            let centre = (Vec2::new(x as f32, y as f32) + 0.5) * TILE as f32;
            commands.spawn((
                TileAt(x, y),
                Sprite::default(),
                stage::picture(stage::BOARD + centre, 1.0),
                Visibility::Hidden,
            ));
        }
    }
    commands.spawn((
        Girl,
        Sprite::from_image(art.sprite(50, 1)),
        Anchor(Vec2::new(
            GIRL_ORIGIN.x / GIRL.x - 0.5,
            0.5 - GIRL_ORIGIN.y / GIRL.y,
        )),
        stage::picture(Vec2::ZERO, 3.0),
        Visibility::Hidden,
    ));
    commands.spawn((
        Arrow,
        Sprite::from_image(art.sprite(53, 1)),
        stage::picture(Vec2::ZERO, ARROW_Z),
        Visibility::Hidden,
    ));
}

fn turn(
    pointer: Res<Pointer>,
    mut session: ResMut<Session>,
    mut turned: MessageWriter<Turned>,
) {
    for &point in &pointer.released {
        let tile = ((point - stage::BOARD) / TILE as f32).floor().as_ivec2();
        let on_board = 0..SIZE as i32;
        if on_board.contains(&tile.x)
            && on_board.contains(&tile.y)
            && session.0.turn(tile.x as usize, tile.y as usize)
        {
            turned.write(Turned);
        }
    }
}

fn record(session: Res<Session>, mut steps: ResMut<Steps>) {
    let girl = &session.0.girl;
    steps.from = steps.to;
    steps.to = Vec2::new(girl.x as f32, girl.y as f32);
    // Only a step is drawn as a movement, not a jump: to the other side, or when she runs.
    if steps.from.distance(steps.to) > maze::STEP as f32 {
        steps.from = steps.to;
    }
}

fn quarter_turns(dir: Dir) -> Quat {
    Quat::from_rotation_z(-f32::from(dir) * FRAC_PI_2)
}

fn show_tiles(
    session: Option<Res<Session>>,
    art: Res<Art>,
    mut tiles: Query<(&TileAt, &mut Sprite, &mut Transform, &mut Visibility)>,
) {
    let Some(session) = session.filter(|s| s.is_changed()) else {
        return;
    };
    for (&TileAt(x, y), mut sprite, mut transform, mut visibility) in &mut tiles {
        let tile = &session.0.tiles[x][y];
        let picture = match tile.kind {
            Kind::Straight => 1,
            Kind::Curve => 2,
            Kind::Tee => 3,
            Kind::Cross => 4,
        };
        sprite.image = art.sprite(12, picture);
        let alpha = 1.0 - f32::from(tile.fade) / f32::from(Tile::FADED);
        sprite.color = Color::WHITE.with_alpha(alpha);
        transform.rotation = quarter_turns(tile.turn);
        *visibility = if session.0.over {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
}

#[allow(clippy::type_complexity)]
fn show_girl(
    session: Option<Res<Session>>,
    screen: Res<State<Screen>>,
    steps: Res<Steps>,
    time: Res<Time<Fixed>>,
    art: Res<Art>,
    girl: Single<(&mut Sprite, &mut Transform, &mut Visibility), (With<Girl>, Without<Arrow>)>,
    arrow: Single<(&mut Transform, &mut Visibility), (With<Arrow>, Without<Girl>)>,
) {
    let (mut sprite, mut transform, mut visibility) = girl.into_inner();
    let (mut arrow, mut arrow_visibility) = arrow.into_inner();
    *visibility = Visibility::Hidden;
    *arrow_visibility = Visibility::Hidden;
    let Some(session) = session.filter(|s| !s.0.over) else {
        return;
    };

    let along = if *screen.get() == Screen::Play {
        time.overstep_fraction()
    } else {
        1.0
    };
    let at = stage::BOARD + steps.from.lerp(steps.to, along);
    sprite.image = art.sprite(50, session.0.girl.anim);
    transform.translation = stage::at(at, 3.0);
    *visibility = Visibility::Inherited;

    // Not over the help page.
    let on_board = matches!(screen.get(), Screen::Play | Screen::Pause);
    if let Some(dir) = session.0.arrow().filter(|_| on_board) {
        // It points from 30 pixels beside its origin, which is above the girl's.
        let origin = stage::at(at - Vec2::new(0.0, 20.0), ARROW_Z);
        arrow.rotation = quarter_turns(dir);
        arrow.translation = origin + arrow.rotation * Vec3::new(30.0, 0.0, 0.0);
        // Up from the top row is half off the stage.
        arrow.translation.y = arrow.translation.y.min(stage::SIZE.y / 2.0 - 8.0);
        *arrow_visibility = Visibility::Inherited;
    }
}
