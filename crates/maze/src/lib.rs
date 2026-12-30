//! The rules of Aga Maze, ported from the ActionScript of the Flash original.
//!
//! The original runs on the frames of a movie clip (`DefineSprite_59`, "girls"): scripts on its
//! frames move the girl and jump between frames. [`Game::tick`] keeps that structure and its frame
//! numbers, so that it can be read against the decompiled scripts and has the same timing.

mod rng;

pub use rng::Rng;

/// The original's frame rate: one [`Game::tick`] each.
pub const TICK_HZ: f64 = 15.0;
/// The board is `SIZE` × `SIZE` tiles.
pub const SIZE: usize = 6;
/// The side of a tile, in stage pixels.
pub const TILE: i32 = 60;
/// The girl's step per tick, in stage pixels.
pub const STEP: i32 = 5;
pub const LIVES: u8 = 3;

const LAST: i32 = SIZE as i32 - 1;

/// A direction: clockwise from the right, as y points down. Also a tile's quarter turns.
pub type Dir = u8;
pub const RIGHT: Dir = 0;
pub const DOWN: Dir = 1;
pub const LEFT: Dir = 2;
pub const UP: Dir = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Open to the left and right when unturned.
    Straight,
    /// Open to the left and down.
    Curve,
    /// Open to the left, right and down.
    Tee,
    Cross,
}

impl Kind {
    fn score(self) -> u32 {
        match self {
            Kind::Straight | Kind::Curve => 10,
            Kind::Tee => 30,
            Kind::Cross => 50,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Fresh,
    /// Walked on: may come back when the girl next wraps around the board.
    Used,
    /// Walked on, and gone for the rest of the level.
    Gone,
}

#[derive(Clone, Copy, Debug)]
pub struct Tile {
    pub kind: Kind,
    pub turn: Dir,
    pub state: State,
    /// Steps faded out: 0 is opaque, [`Tile::FADED`] invisible.
    pub fade: u8,
}

impl Tile {
    pub const FADED: u8 = 4;

    /// Whether a girl walking in direction `dir` can step onto the tile.
    pub fn admits(&self, dir: Dir) -> bool {
        let rel = (self.turn + 4 - dir) % 4;
        self.state == State::Fresh
            && match self.kind {
                Kind::Straight => rel.is_multiple_of(2),
                Kind::Curve => rel <= 1,
                Kind::Tee => rel != 3,
                Kind::Cross => true,
            }
    }

    /// The direction in which a girl who came in direction `dir` leaves the tile's centre.
    fn leave(&self, dir: Dir, rng: &mut Rng) -> Dir {
        let right = (dir + 1) % 4;
        let left = (dir + 3) % 4;
        match self.kind {
            Kind::Straight => dir,
            Kind::Curve if self.turn == dir => right,
            Kind::Curve => left,
            Kind::Tee => {
                let first = rng.below(2) == 0;
                if self.turn == dir {
                    if first { right } else { dir }
                } else if self.turn == (dir + 2) % 4 {
                    if first { left } else { dir }
                } else if first {
                    right
                } else {
                    left
                }
            }
            Kind::Cross => match rng.below(3) {
                0 => right,
                1 => left,
                _ => dir,
            },
        }
    }
}

/// What happened in a tick, for sounds and screens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Birth,
    Fast,
    Wing,
    Fly,
    Fall,
    GameOver,
}

pub struct Girl {
    /// The tile she is on, or about to step onto.
    pub gx: i32,
    pub gy: i32,
    pub dir: Dir,
    /// Her position in stage pixels from the board's corner.
    pub x: i32,
    pub y: i32,
    /// The frame (from 1) of her animation, `DefineSprite_50`.
    pub anim: u8,
}

/// Frames of the girl's animation.
mod anim {
    pub const BIRTH: u8 = 1;
    pub const JUMP: u8 = 21;
    pub const WING: u8 = 26;
    pub const FLY: u8 = 31;
    pub const FALL: u8 = 51;
    pub const END: u8 = 70;
}

pub struct Game {
    /// By column, then row.
    pub tiles: [[Tile; SIZE]; SIZE],
    pub girl: Girl,
    pub lives: u8,
    pub level: u32,
    pub score: u32,
    pub fast: bool,
    pub wing: bool,
    pub over: bool,
    /// The score when the level began.
    prescore: u32,
    /// The bonus on the next tile, which grows until tiles come back.
    addscore: u32,
    frame: u8,
    time: i32,
    rng: Rng,
}

impl Game {
    pub fn new(seed: u64) -> Self {
        let blank = Tile {
            kind: Kind::Curve,
            turn: 0,
            state: State::Fresh,
            fade: 0,
        };
        let mut game = Self {
            tiles: [[blank; SIZE]; SIZE],
            girl: Girl {
                gx: 0,
                gy: 0,
                dir: 0,
                x: 0,
                y: 0,
                anim: anim::BIRTH,
            },
            lives: LIVES,
            level: 1,
            score: 0,
            fast: false,
            wing: false,
            over: false,
            prescore: 0,
            addscore: 0,
            frame: 1,
            time: 0,
            rng: Rng::new(seed),
        };
        game.start_level();
        game
    }

    /// Turns a tile clockwise, unless the girl is on it. Returns whether it turned.
    pub fn turn(&mut self, x: usize, y: usize) -> bool {
        if (x as i32, y as i32) == (self.girl.gx, self.girl.gy) {
            return false;
        }
        let tile = &mut self.tiles[x][y];
        tile.turn = (tile.turn + 1) % 4;
        true
    }

    /// Runs, for double score, until a used tile comes back.
    pub fn go_fast(&mut self) {
        self.fast = true;
        self.time = 0;
    }

    /// The direction of the arrow that tells where the girl will go, when it is lit.
    pub fn arrow(&self) -> Option<Dir> {
        ((21..=40).contains(&self.frame) && (self.frame - 21) % 5 < 3).then_some(self.girl.dir)
    }

    pub fn tick(&mut self) -> Vec<Event> {
        let mut events = Vec::new();
        if self.over {
            return events;
        }
        for tile in self.tiles.iter_mut().flatten() {
            if tile.state != State::Fresh && tile.fade < Tile::FADED {
                tile.fade += 1;
            }
        }
        self.girl.anim = match self.girl.anim {
            24 => anim::JUMP,
            29 => anim::WING,
            end @ (50 | anim::END) => end,
            frame => frame + 1,
        };
        self.frame += 1;
        // As in Flash, the script of a frame that is jumped to runs in the same tick.
        while let Some(frame) = self.run_frame(&mut events) {
            self.frame = frame;
        }
        events
    }

    fn start_level(&mut self) {
        self.fast = false;
        self.wing = false;
        self.prescore = self.score;
        self.addscore = 0;

        let rng = &mut self.rng;
        let mut kinds = [[Kind::Curve; SIZE]; SIZE];
        let mut scatter = |count: u32, kind| {
            for _ in 0..count {
                let x = rng.below(SIZE as u32) as usize;
                let y = rng.below(SIZE as u32) as usize;
                kinds[x][y] = kind;
            }
        };
        scatter((self.level + 1) / 4, Kind::Tee);
        scatter((self.level - 1) / 4, Kind::Cross);
        for (tile, mut kind) in self.tiles.iter_mut().flatten().zip(kinds.into_iter().flatten()) {
            if kind == Kind::Curve && self.rng.below(3) == 0 {
                kind = Kind::Straight;
            }
            *tile = Tile {
                kind,
                turn: self.rng.below(4) as Dir,
                state: State::Fresh,
                fade: 0,
            };
        }

        let gx = self.rng.below(SIZE as u32) as i32;
        let gy = self.rng.below(SIZE as u32) as i32;
        self.girl = Girl {
            gx,
            gy,
            dir: (self.tiles[gx as usize][gy as usize].turn + 2) % 4,
            x: centre(gx),
            y: centre(gy),
            anim: anim::BIRTH,
        };
        self.frame = 1;
        self.time = 0;
    }

    /// The script of the current frame. Returns the frame it jumps to.
    fn run_frame(&mut self, events: &mut Vec<Event>) -> Option<u8> {
        match self.frame {
            6 => events.push(Event::Birth),
            40 if !self.fast => self.time = 6,
            // To the tile's edge, into the next tile, and on to its centre.
            41 | 43 | 45 => {
                self.step();
                self.time -= 1;
            }
            42 | 44 | 46 if self.time > 0 => return Some(self.frame - 1),
            42 => return Some(self.leave_tile(events)),
            44 => return Some(self.enter_tile()),
            46 => return Some(self.reach_centre(events)),
            49 => return Some(42),
            51 => self.girl.anim = anim::FLY,
            56 => events.push(Event::Fly),
            70 => {
                self.level += 1;
                self.start_level();
            }
            71 => self.girl.anim = anim::FALL,
            76 => events.push(Event::Fall),
            90 => {
                self.lives -= 1;
                if self.lives > 0 {
                    self.start_level();
                } else {
                    self.over = true;
                    events.push(Event::GameOver);
                }
            }
            _ => {}
        }
        None
    }

    fn step(&mut self) {
        let (dx, dy) = delta(self.girl.dir);
        self.girl.x += dx * STEP;
        self.girl.y += dy * STEP;
    }

    fn here(&mut self) -> &mut Tile {
        &mut self.tiles[self.girl.gx as usize][self.girl.gy as usize]
    }

    fn leave_tile(&mut self, events: &mut Vec<Event>) -> u8 {
        let tile = self.here();
        tile.state = State::Used;
        let points = tile.kind.score() + self.addscore;
        self.score += if self.fast { points * 2 } else { points };
        if self.score - self.prescore > 1000 + self.level * 100 && !self.wing {
            self.wing = true;
            self.girl.anim = anim::WING;
            events.push(Event::Wing);
        }
        self.addscore += 5;

        let (dx, dy) = delta(self.girl.dir);
        self.girl.gx += dx;
        self.girl.gy += dy;
        let far = SIZE as i32 * TILE;
        let wrapped = wrap(&mut self.girl.gx, &mut self.girl.x, far)
            | wrap(&mut self.girl.gy, &mut self.girl.y, far);
        if wrapped {
            self.restore_tiles();
        }
        if self.fast {
            44
        } else {
            self.time = 2;
            43
        }
    }

    /// The girl went around the board: most used tiles come back, fewer at higher levels.
    fn restore_tiles(&mut self) {
        let odds = 5u32.saturating_sub(self.level / 5);
        for tile in self.tiles.iter_mut().flatten() {
            if tile.state != State::Used {
                continue;
            }
            if self.rng.below(odds) == 0 {
                tile.state = State::Gone;
            } else {
                tile.state = State::Fresh;
                tile.fade = 0;
                tile.turn = self.rng.below(4) as Dir;
                self.fast = false;
                self.addscore = 0;
            }
        }
    }

    fn enter_tile(&mut self) -> u8 {
        let dir = self.girl.dir;
        if self.here().admits(dir) {
            if self.fast {
                return 46;
            }
            self.time = 4;
            return 45;
        }
        if self.fast {
            // She stops just inside the tile.
            let (dx, dy) = delta(dir);
            if dx != 0 {
                self.girl.x = centre(self.girl.gx) - dx * 20;
            } else {
                self.girl.y = centre(self.girl.gy) - dy * 20;
            }
        }
        if self.wing { 51 } else { 71 }
    }

    fn reach_centre(&mut self, events: &mut Vec<Event>) -> u8 {
        let tile = *self.here();
        self.girl.dir = tile.leave(self.girl.dir, &mut self.rng);
        if self.fast {
            self.girl.x = centre(self.girl.gx);
            self.girl.y = centre(self.girl.gy);
            events.push(Event::Fast);
            47
        } else {
            self.time = 6;
            41
        }
    }
}

fn centre(tile: i32) -> i32 {
    tile * TILE + TILE / 2
}

fn delta(dir: Dir) -> (i32, i32) {
    match dir {
        RIGHT => (1, 0),
        DOWN => (0, 1),
        LEFT => (-1, 0),
        _ => (0, -1),
    }
}

/// Brings a tile coordinate that left the board in at the other side, and the position with it.
fn wrap(tile: &mut i32, position: &mut i32, far: i32) -> bool {
    if *tile > LAST {
        (*tile, *position) = (0, 0);
    } else if *tile < 0 {
        (*tile, *position) = (LAST, far);
    } else {
        return false;
    }
    true
}

#[cfg(test)]
mod tests;
