//! The screens (frames of the original's main timeline), their buttons and keys, and the HUD.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use bevy::window::AppLifecycle;

use crate::art::{ART_SCALE, Art};
use crate::pointer::Pointer;
use crate::{Happened, Session, stage};

#[derive(States, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Screen {
    #[default]
    Menu,
    Help,
    Play,
    Pause,
    PauseHelp,
    GameOver,
}

impl Screen {
    /// The frame of the original's main timeline.
    fn frame(self) -> u8 {
        match self {
            Screen::Menu => 3,
            Screen::Help => 4,
            Screen::Play => 6,
            Screen::Pause => 7,
            Screen::PauseHelp => 8,
            Screen::GameOver => 9,
        }
    }

    fn buttons(self) -> &'static [Button] {
        use Action::{Fast, Show, Start};
        use KeyCode::{KeyF, KeyH, KeyP};
        const MENU: &[Button] = &[
            Button::new(35, LEFT, KeyP, Start),
            Button::new(37, RIGHT, KeyH, Show(Screen::Help)),
        ];
        const HELP: &[Button] = &[Button::new(45, LEFT, KeyP, Show(Screen::Menu))];
        const PLAY: &[Button] = &[
            Button::new(63, LEFT, KeyP, Show(Screen::Pause)),
            Button::new(60, RIGHT, KeyH, Show(Screen::PauseHelp)),
            Button::new(61, FAST, KeyF, Fast),
        ];
        const PAUSE: &[Button] = &[
            Button::new(65, LEFT, KeyP, Show(Screen::Play)),
            Button::new(64, RIGHT, KeyH, Show(Screen::PauseHelp)),
        ];
        const PAUSE_HELP: &[Button] = &[Button::new(65, LEFT, KeyP, Show(Screen::Play))];
        match self {
            Screen::Menu => MENU,
            Screen::Help => HELP,
            Screen::Play => PLAY,
            Screen::Pause => PAUSE,
            Screen::PauseHelp => PAUSE_HELP,
            Screen::GameOver => &[],
        }
    }
}

const LEFT: Vec2 = Vec2::new(420.0, 230.0);
const RIGHT: Vec2 = Vec2::new(470.0, 230.0);
const FAST: Vec2 = Vec2::new(445.0, 300.0);

#[derive(Clone, Copy)]
enum Action {
    Start,
    Show(Screen),
    Fast,
}

#[derive(Clone, Copy)]
struct Button {
    /// The number of its `DefineButton2`.
    id: u8,
    centre: Vec2,
    key: KeyCode,
    action: Action,
}

impl Button {
    const fn new(id: u8, centre: Vec2, key: KeyCode, action: Action) -> Self {
        Self {
            id,
            centre,
            key,
            action,
        }
    }

    fn contains(&self, point: Vec2) -> bool {
        let radius = if self.centre == FAST { 39.0 } else { 19.0 };
        (point - self.centre).abs().max_element() <= radius
    }
}

/// A piece of the screen's picture. The board shows through between them.
#[derive(Component)]
struct Panel {
    /// The hearts' box, whose hearts are drawn separately: from a picture without them.
    hearts: bool,
}

#[derive(Component)]
struct Hearts;

/// The button under the mouse, lit up.
#[derive(Component)]
struct Hot;

#[derive(Component)]
enum Number {
    Score,
    Level,
}

/// Counts down the "game over" animation.
#[derive(Resource, Default)]
struct Ending(u8);

const ENDING_TICKS: u8 = 25;

#[derive(Component)]
struct EndingPicture;

/// Game speed in tenths.
#[derive(Resource)]
struct Speed(u8);

impl Speed {
    const MIN: u8 = 5;
    const MAX: u8 = 10;
}

#[derive(Component)]
struct SpeedText;

/// Left half slows down, right half speeds up.
const SPEED: Rect = Rect {
    min: Vec2::new(400.0, 341.0),
    max: Vec2::new(490.0, 385.0),
};

pub fn plugin(app: &mut App) {
    app.init_state::<Screen>()
        .init_resource::<Ending>()
        .insert_resource(Speed(Speed::MAX))
        .add_systems(Startup, spawn)
        .add_systems(FixedUpdate, (tick.run_if(in_state(Screen::Play)), end))
        .add_systems(
            Update,
            (
                press,
                change_speed,
                pause_in_background,
                show_panels,
                show_hearts,
                show_numbers,
                show_ending,
            )
                .chain(),
        );
    for screen in [Screen::Help, Screen::PauseHelp] {
        app.add_systems(OnEnter(screen), show_help);
        app.add_systems(OnExit(screen), hide_help);
    }
}

#[derive(Component)]
struct HelpPage;

/// The picture inside the border, below the tiles; for help, a copy above everything on the board.
fn interior(image: Handle<Image>, z: f32) -> impl Bundle {
    piece(image, Rect::new(20.0, 20.0, 380.0, 380.0), z)
}

fn piece(image: Handle<Image>, rect: Rect, z: f32) -> (Sprite, Transform) {
    (
        Sprite {
            image,
            rect: Some(Rect::from_corners(
                rect.min * ART_SCALE,
                rect.max * ART_SCALE,
            )),
            ..default()
        },
        stage::picture(rect.center(), z),
    )
}

fn spawn(mut commands: Commands, art: Res<Art>) {
    commands.spawn(interior(art.frame(6), 0.0));
    for (rect, hearts) in [
        (Rect::new(0.0, 0.0, 20.0, 400.0), false),
        (Rect::new(20.0, 0.0, 380.0, 20.0), false),
        (Rect::new(20.0, 380.0, 380.0, 400.0), false),
        (Rect::new(380.0, 60.0, 390.0, 400.0), false),
        (Rect::new(390.0, 60.0, 500.0, 350.0), false),
        (Rect::new(380.0, 0.0, 500.0, 60.0), true),
    ] {
        commands.spawn((Panel { hearts }, piece(art.frame(6), rect, 10.0)));
    }
    // (The picture's centre is not quite the sprite's origin.)
    commands.spawn((
        Hearts,
        Sprite::from_image(art.sprite(30, 1)),
        stage::picture(Vec2::new(446.05, 35.8), 11.0),
    ));
    commands.spawn((
        Hot,
        Sprite::default(),
        stage::picture(LEFT, 12.0),
        Visibility::Hidden,
    ));
    for (number, y) in [(Number::Score, 93.0), (Number::Level, 163.0)] {
        commands.spawn((
            number,
            Text2d::default(),
            TextFont {
                font_size: FontSize::Px(26.0),
                ..default()
            },
            TextColor(Color::srgb_u8(0xcc, 0xcc, 0xcc)),
            Anchor::TOP_RIGHT,
            Transform::from_translation(stage::at(Vec2::new(488.0, y), 11.0)),
        ));
    }
    // The logo, moved down to make room for the speed control.
    let (logo, mut transform) = piece(art.frame(6), Rect::new(390.0, 358.0, 500.0, 384.0), 10.0);
    transform.translation.y -= 16.0;
    commands.spawn((Panel { hearts: false }, logo, transform));
    let grey = Color::srgb_u8(0xcc, 0xcc, 0xcc);
    let label = |text: &str, size: f32, y: f32| {
        (
            Text2d::new(text),
            TextFont {
                font_size: FontSize::Px(size),
                ..default()
            },
            TextColor(grey),
            Transform::from_translation(stage::at(Vec2::new(SPEED.center().x, y), 11.0)),
        )
    };
    commands.spawn(label("Game speed", 13.0, 347.0));
    commands.spawn((SpeedText, label("", 17.0, 364.0)));
    // Minus; plus.
    for (x, size) in [
        (412.0, Vec2::new(16.0, 4.0)),
        (478.0, Vec2::new(16.0, 4.0)),
        (478.0, Vec2::new(4.0, 16.0)),
    ] {
        commands.spawn((
            Sprite::from_color(grey, size),
            Transform::from_translation(stage::at(Vec2::new(x, 364.0), 11.0)),
        ));
    }
    commands.spawn((
        EndingPicture,
        Sprite::default(),
        stage::picture(Vec2::new(198.75, 202.85), 5.0),
        Visibility::Hidden,
    ));
}

fn tick(
    mut session: ResMut<Session>,
    mut happened: MessageWriter<Happened>,
    mut next: ResMut<NextState<Screen>>,
    mut ending: ResMut<Ending>,
) {
    for event in session.0.tick() {
        if event == maze::Event::GameOver {
            ending.0 = 0;
            next.set(Screen::GameOver);
        }
        happened.write(Happened(event));
    }
}

fn end(
    screen: Res<State<Screen>>,
    mut ending: ResMut<Ending>,
    mut next: ResMut<NextState<Screen>>,
) {
    if *screen.get() == Screen::GameOver {
        ending.0 += 1;
        if ending.0 == ENDING_TICKS {
            next.set(Screen::Menu);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn press(
    mut commands: Commands,
    pointer: Res<Pointer>,
    keys: Res<ButtonInput<KeyCode>>,
    screen: Res<State<Screen>>,
    mut next: ResMut<NextState<Screen>>,
    session: Option<ResMut<Session>>,
    time: Res<Time<Real>>,
    art: Res<Art>,
    hot: Single<(&mut Sprite, &mut Transform, &mut Visibility), With<Hot>>,
) {
    let buttons = screen.get().buttons();
    let button_at = |point: Vec2| buttons.iter().find(|b| b.contains(point));

    let (mut sprite, mut transform, mut visibility) = hot.into_inner();
    if let Some(button) = pointer.at.and_then(button_at) {
        let look = if pointer.pressed {
            "3_down"
        } else {
            "2_over"
        };
        sprite.image = art.button(button.id, look);
        // The way back from help is the play button, mirrored.
        sprite.flip_x = *screen.get() == Screen::Help;
        *transform = stage::picture(button.centre, 12.0);
        *visibility = Visibility::Inherited;
    } else {
        *visibility = Visibility::Hidden;
    }

    let clicked = pointer.released.iter().find_map(|&point| button_at(point));
    let Some(button) = clicked.or_else(|| buttons.iter().find(|b| keys.just_pressed(b.key))) else {
        return;
    };
    match button.action {
        Action::Start => {
            // The time from launch to the click is as random as a seed needs to be.
            let seed = time.elapsed().as_nanos() as u64;
            commands.insert_resource(Session(maze::Game::new(seed)));
            next.set(Screen::Play);
        }
        Action::Show(screen) => next.set(screen),
        Action::Fast => {
            if let Some(mut session) = session {
                session.0.go_fast();
            }
        }
    }
}

fn change_speed(
    pointer: Res<Pointer>,
    keys: Res<ButtonInput<KeyCode>>,
    mut speed: ResMut<Speed>,
    mut time: ResMut<Time<Virtual>>,
    mut text: Single<&mut Text2d, With<SpeedText>>,
) {
    let clicked = |slower: bool| {
        pointer
            .released
            .iter()
            .any(|&p| SPEED.contains(p) && (p.x < SPEED.center().x) == slower)
    };
    let old = speed.0;
    let mut new = old;
    if clicked(true) || keys.just_pressed(KeyCode::ArrowDown) {
        new = (new - 1).max(Speed::MIN);
    }
    if clicked(false) || keys.just_pressed(KeyCode::ArrowUp) {
        new = (new + 1).min(Speed::MAX);
    }
    if new != old {
        speed.0 = new;
    }
    // Also true on the first run.
    if speed.is_changed() {
        // Scales FixedUpdate's rate too; `Time<Fixed>` runs on virtual time.
        time.set_relative_speed(f32::from(new) / 10.0);
        text.0 = format!("{}.{}x", new / 10, new % 10);
    }
}

/// Android: the app goes to the background.
fn pause_in_background(
    mut lifecycle: MessageReader<AppLifecycle>,
    screen: Res<State<Screen>>,
    mut next: ResMut<NextState<Screen>>,
) {
    let leaving = lifecycle
        .read()
        .any(|&event| event == AppLifecycle::WillSuspend);
    if leaving && *screen.get() == Screen::Play {
        next.set(Screen::Pause);
    }
}

fn show_panels(
    screen: Res<State<Screen>>,
    art: Res<Art>,
    mut panels: Query<(&Panel, &mut Sprite)>,
) {
    if screen.is_changed() {
        for (panel, mut sprite) in &mut panels {
            if !panel.hearts {
                sprite.image = art.frame(screen.get().frame());
            }
        }
    }
}

fn show_help(mut commands: Commands, screen: Res<State<Screen>>, art: Res<Art>) {
    commands.spawn((HelpPage, interior(art.frame(screen.get().frame()), 9.0)));
}

fn hide_help(mut commands: Commands, pages: Query<Entity, With<HelpPage>>) {
    for page in &pages {
        commands.entity(page).despawn();
    }
}

fn show_hearts(
    session: Option<Res<Session>>,
    art: Res<Art>,
    mut hearts: Single<&mut Sprite, With<Hearts>>,
) {
    if let Some(session) = session.filter(|s| s.is_changed()) {
        let missing = maze::LIVES - session.0.lives;
        hearts.image = art.sprite(30, missing + 1);
    }
}

fn show_numbers(session: Option<Res<Session>>, mut numbers: Query<(&Number, &mut Text2d)>) {
    if let Some(session) = session.filter(|s| s.is_changed()) {
        for (number, mut text) in &mut numbers {
            text.0 = match number {
                Number::Score => session.0.score,
                Number::Level => session.0.level,
            }
            .to_string();
        }
    }
}

fn show_ending(
    screen: Res<State<Screen>>,
    ending: Res<Ending>,
    art: Res<Art>,
    picture: Single<(&mut Sprite, &mut Visibility), With<EndingPicture>>,
) {
    let (mut sprite, mut visibility) = picture.into_inner();
    if *screen.get() == Screen::GameOver {
        let number = (ending.0 + 1).min(ENDING_TICKS);
        sprite.image = art.sprite(68, number);
        *visibility = Visibility::Inherited;
    } else {
        *visibility = Visibility::Hidden;
    }
}
