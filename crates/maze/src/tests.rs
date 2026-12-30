use super::*;

fn tile(kind: Kind, turn: Dir) -> Tile {
    Tile {
        kind,
        turn,
        state: State::Fresh,
        fade: 0,
    }
}

/// A board of unturned tiles of one kind, with the girl walking right from the centre of (0, 0).
fn walking(kind: Kind) -> Game {
    let mut game = Game::new(1);
    game.tiles = [[tile(kind, 0); SIZE]; SIZE];
    game.girl = Girl {
        gx: 0,
        gy: 0,
        dir: RIGHT,
        x: 30,
        y: 30,
        anim: 21,
    };
    game.frame = 40;
    game.time = 6;
    game
}

fn ticks(game: &mut Game, n: usize) -> Vec<Event> {
    (0..n).flat_map(|_| game.tick()).collect()
}

/// The sides on which the art of an unturned tile is open.
fn open(kind: Kind) -> &'static [Dir] {
    match kind {
        Kind::Straight => &[LEFT, RIGHT],
        Kind::Curve => &[LEFT, DOWN],
        Kind::Tee => &[LEFT, RIGHT, DOWN],
        Kind::Cross => &[LEFT, RIGHT, DOWN, UP],
    }
}

#[test]
fn girl_enters_and_leaves_by_open_sides() {
    let mut rng = Rng::new(7);
    for kind in [Kind::Straight, Kind::Curve, Kind::Tee, Kind::Cross] {
        for turn in 0..4 {
            let sides: Vec<Dir> = open(kind).iter().map(|d| (d + turn) % 4).collect();
            for dir in 0..4 {
                let t = tile(kind, turn);
                let from = (dir + 2) % 4;
                assert_eq!(t.admits(dir), sides.contains(&from), "{kind:?} {turn} {dir}");
                if t.admits(dir) {
                    for _ in 0..50 {
                        let to = t.leave(dir, &mut rng);
                        assert!(sides.contains(&to) && to != from, "{kind:?} {turn} {dir}");
                    }
                }
            }
        }
    }
}

#[test]
fn walks_five_pixels_every_tick() {
    let mut game = walking(Kind::Straight);
    for n in 1..=60 {
        game.tick();
        assert_eq!((game.girl.x, game.girl.y), (30 + 5 * n, 30));
    }
}

#[test]
fn runs_a_tile_in_two_ticks_for_double_score() {
    let mut game = walking(Kind::Straight);
    game.go_fast();
    ticks(&mut game, 2);
    assert_eq!((game.girl.gx, game.girl.x, game.score), (1, 90, 20));
    ticks(&mut game, 2);
    assert_eq!((game.girl.gx, game.girl.x, game.score), (2, 150, 20 + 30));
}

#[test]
fn wraps_and_restores_tiles() {
    let mut game = walking(Kind::Straight);
    while game.girl.gx != 5 {
        game.tick();
    }
    game.girl.gy = 0;
    while game.girl.gx == 5 {
        game.tick();
    }
    assert_eq!((game.girl.gx, game.girl.x), (0, 5));
    let used = (0..SIZE).filter(|&x| game.tiles[x][0].state == State::Used);
    assert_eq!(used.count(), 0);
}

#[test]
fn does_not_turn_the_tile_under_the_girl() {
    let mut game = walking(Kind::Straight);
    assert!(!game.turn(0, 0));
    assert!(game.turn(1, 0));
    assert_eq!(game.tiles[1][0].turn, 1);
}

#[test]
fn falls_at_a_closed_tile_and_loses_a_life() {
    let mut game = walking(Kind::Straight);
    game.turn(1, 0);
    let events = ticks(&mut game, 40);
    assert_eq!(events[0], Event::Fall);
    assert_eq!((game.lives, game.level), (2, 1));
}

#[test]
fn flies_to_the_next_level_with_wings() {
    let mut game = walking(Kind::Straight);
    game.score = 1100;
    game.turn(2, 0);
    let events = ticks(&mut game, 60);
    assert_eq!(events[..2], [Event::Wing, Event::Fly]);
    assert_eq!((game.lives, game.level), (3, 2));
}

#[test]
fn unattended_games_end() {
    for seed in 0..500 {
        let mut game = Game::new(seed);
        // High levels too, whose odds of a tile coming back reach zero.
        game.level = 1 + (seed as u32 % 40);
        let mut overs = 0;
        for n in 0..200_000 {
            if n % 200 == 0 {
                game.go_fast();
            }
            overs += game.tick().iter().filter(|&&e| e == Event::GameOver).count();
            assert!((0..=360).contains(&game.girl.x) && (0..=360).contains(&game.girl.y));
            if game.over {
                break;
            }
        }
        assert_eq!((overs, game.lives), (1, 0), "seed {seed}");
    }
}
