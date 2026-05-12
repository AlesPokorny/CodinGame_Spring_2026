use std::{
    collections::{HashSet, VecDeque},
    fmt::{Debug, Display},
    io,
    ops::{Index, IndexMut},
};

macro_rules! parse_type {
    ($x:expr, $t:ident) => {
        $x.parse::<$t>().unwrap()
    };
}

macro_rules! parse_number {
    ($x:expr) => {
        parse_type!($x, u8)
    };
}

macro_rules! get_input {
    ($t:ident) => {{
        let mut line = String::new();
        io::stdin().read_line(&mut line).unwrap();
        line.trim().parse::<$t>().unwrap()
    }};
}

macro_rules! get_input_vector {
    () => {{
        let mut input_line = String::new();
        io::stdin().read_line(&mut input_line).unwrap();
        input_line
            .split(" ")
            .map(|x| x.trim().to_owned())
            .collect::<Vec<String>>()
    }};
}

#[derive(Debug)]
pub struct OutOfBoundsError;

const DIRECTIONS: [Direction; 4] = [
    Direction::Right,
    Direction::Down,
    Direction::Left,
    Direction::Up,
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    pub fn is_opposite(&self, other: &Self) -> bool {
        match self {
            Self::Down => other == &Self::Up,
            Self::Up => other == &Self::Down,
            Self::Left => other == &Self::Right,
            Self::Right => other == &Self::Left,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Pos {
    x: usize,
    y: usize,
}

impl Pos {
    fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }

    fn add_direction(
        &self,
        dir: &Direction,
        max_size: (usize, usize),
    ) -> Result<Pos, OutOfBoundsError> {
        match dir {
            Direction::Up => {
                if self.y > 0 {
                    Ok(Self::new(self.x, self.y - 1))
                } else {
                    Err(OutOfBoundsError)
                }
            }
            Direction::Right => {
                if self.x + 1 < max_size.0 {
                    Ok(Self::new(self.x + 1, self.y))
                } else {
                    Err(OutOfBoundsError)
                }
            }
            Direction::Down => {
                if self.y + 1 < max_size.1 {
                    Ok(Self::new(self.x, self.y + 1))
                } else {
                    Err(OutOfBoundsError)
                }
            }
            Direction::Left => {
                if self.x > 0 {
                    Ok(Self::new(self.x - 1, self.y))
                } else {
                    Err(OutOfBoundsError)
                }
            }
        }
    }

    fn distance(&self, pos: &Pos) -> usize {
        self.x.abs_diff(pos.x) + self.y.abs_diff(pos.y)
    }
}

impl Display for Pos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Pos({},{})", self.x, self.y)
    }
}

enum GameMove {
    Move((u8, Pos)),
    Harvest(u8),
    Drop(u8),
    Wait,
}

impl Display for GameMove {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Move((id, pos)) => format!("MOVE {} {} {}", id, pos.x, pos.y),
            Self::Harvest(id) => format!("HARVEST {}", id),
            Self::Drop(id) => format!("DROP {}", id),
            Self::Wait => "WAIT".to_owned(),
        };
        write!(f, "{}", s)
    }
}

#[derive(Copy, Clone)]
struct Tree {
    pos: Pos,
    kind: TreeType,
    size: u8,
    health: u8,
    fruits: u8,
    cooldown: u8,
}

impl From<Vec<String>> for Tree {
    fn from(value: Vec<String>) -> Self {
        Self {
            pos: Pos::new(parse_type!(value[1], usize), parse_type!(value[2], usize)),
            kind: TreeType::from(value[0].as_str()),
            size: parse_number!(value[3]),
            health: parse_number!(value[4]),
            fruits: parse_number!(value[5]),
            cooldown: parse_number!(value[6]),
        }
    }
}

impl Debug for Tree {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}({},{})", self.kind, self.pos.x, self.pos.y)
    }
}

impl Display for Tree {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = self.kind.to_string().chars().nth(0).unwrap();

        if self.size < 4 {
            s = s.to_ascii_lowercase();
        }
        write!(f, "{}", s)
    }
}

struct Troll {
    id: u8,
    player: u8,
    pos: Pos,
    speed: u8,
    capacity: u8,
    harvest_power: u8,
    chop_power: u8,
    plum: u8,
    lemon: u8,
    apple: u8,
    banana: u8,
    iron: u8,
    wood: u8,
}

impl From<Vec<String>> for Troll {
    fn from(value: Vec<String>) -> Self {
        let vec = value
            .into_iter()
            .map(|x| parse_number!(x))
            .collect::<Vec<u8>>();

        Self {
            id: vec[0],
            player: vec[1],
            pos: Pos::new(vec[2] as usize, vec[3] as usize),
            speed: vec[4],
            capacity: vec[5],
            harvest_power: vec[6],
            chop_power: vec[7],
            plum: vec[8],
            lemon: vec[9],
            apple: vec[10],
            banana: vec[11],
            iron: vec[12],
            wood: vec[13],
        }
    }
}

impl Troll {
    fn find_closes_fruity_tree(&self, world: &World) -> Pos {
        let mut queue = VecDeque::with_capacity(4);
        let mut seen: HashSet<Pos> = HashSet::new();

        let mut closest_fruitless_tree = None;

        for dir in DIRECTIONS.iter() {
            if let Ok(new_pos) = self.pos.add_direction(dir, world.size) {
                queue.push_back(new_pos);
            }
        }

        while let Some(pos) = queue.pop_front() {
            seen.insert(pos);
            let field = &world[pos];
            match field {
                Field::Tree(tree) => {
                    if tree.fruits > 0 {
                        return pos;
                    }
                    if closest_fruitless_tree.is_none() {
                        closest_fruitless_tree = Some(pos);
                    }
                }
                _ => {}
            }

            for dir in DIRECTIONS.iter() {
                if let Ok(new_pos) = pos.add_direction(dir, world.size) {
                    if seen.contains(&new_pos) {
                        continue;
                    }
                    queue.push_back(new_pos);
                }
            }
        }

        closest_fruitless_tree.unwrap()
    }

    fn filled_capacity(&self) -> u8 {
        self.plum + self.lemon + self.apple + self.banana + self.iron + self.wood
    }

    fn has_space(&self) -> bool {
        self.capacity > self.filled_capacity()
    }
}

#[derive(Copy, Clone)]
enum TreeType {
    Plum,
    Lemon,
    Apple,
    Banana,
}

impl From<&str> for TreeType {
    fn from(value: &str) -> Self {
        match value {
            "PLUM" => Self::Plum,
            "LEMON" => Self::Lemon,
            "APPLE" => Self::Apple,
            "BANANA" => Self::Banana,
            _ => panic!("Got `{}` for TreeType", value),
        }
    }
}

impl Display for TreeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Plum => "PLUM",
            Self::Lemon => "LEMON",
            Self::Apple => "APPLE",
            Self::Banana => "BANANA",
        };
        write!(f, "{}", s)
    }
}

enum Field {
    Grass,
    Tree(Tree),
    Home,
}

impl Display for Field {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Grass => ".",
            Self::Tree(t) => &t.to_string(),
            Self::Home => "⌂",
        };
        write!(f, "{}", s)
    }
}

struct World {
    size: (usize, usize),
    map: Vec<Vec<Field>>,
    home: Pos,
}

impl World {
    fn new(width: usize, height: usize) -> Self {
        let map = (0..height)
            .map(|_| (0..width).map(|_| Field::Grass).collect())
            .collect::<Vec<Vec<Field>>>();
        Self {
            size: (width, height),
            map,
            home: Pos::new(0, 0),
        }
    }

    fn set_home(&mut self, pos: Pos) {
        self.home = pos;
        self.map[pos.y][pos.x] = Field::Home;
    }

    fn print(&self) {
        for row in self.map.iter() {
            for field in row.iter() {
                eprint!("{}", field);
            }
            eprintln!();
        }
    }

    fn update_trees(&mut self, trees: &Vec<Tree>) {
        for tree in trees {
            self[tree.pos] = Field::Tree(*tree)
        }
    }
}

impl Index<Pos> for World {
    type Output = Field;

    fn index(&self, index: Pos) -> &Self::Output {
        &self.map[index.y][index.x]
    }
}

impl IndexMut<Pos> for World {
    fn index_mut(&mut self, index: Pos) -> &mut Self::Output {
        &mut self.map[index.y][index.x]
    }
}

struct Score([[u8; 6]; 2]);

impl Score {
    fn new() -> Self {
        Self([[0; 6]; 2])
    }

    fn update(&mut self) {
        for i in 0..2 as usize {
            let inputs = get_input_vector!();
            for (j, n) in inputs.iter().enumerate() {
                self.0[i][j] = parse_number!(n)
            }
        }
    }
}

struct Game {
    world: World,
    friendly_trolls: Vec<Troll>,
    opponent_trolls: Vec<Troll>,
    trees: Vec<Tree>, // not sure if I am gonna use these
    score: Score,
}

impl Game {
    fn new(world_width: usize, world_height: usize) -> Self {
        Self {
            world: World::new(world_width, world_height),
            friendly_trolls: Vec::new(),
            opponent_trolls: Vec::new(),
            trees: Vec::new(),
            score: Score::new(),
        }
    }

    fn set_home(&mut self) {
        // TODO: Maybe we will have to know where opponent home is
        // TODO: If trolls are boomers, we might get more than one home
        // Dont break this loop early if you find the homes. Ugh
        for i in 0..self.world.size.1 as usize {
            let line = get_input!(String);
            for (j, c) in line.trim_matches('\n').chars().enumerate() {
                if c == '0' {
                    self.world.set_home(Pos::new(j, i));
                }
            }
        }
    }

    fn get_score(&mut self) {
        self.score.update()
    }

    fn get_trees(&mut self) {
        let trees_count = get_input!(usize);
        let mut trees = Vec::with_capacity(trees_count);
        for _ in 0..trees_count {
            let inputs = get_input_vector!();
            let tree = Tree::from(inputs);
            trees.push(tree);
        }
        self.world.update_trees(&trees);
        self.trees = trees;
    }

    fn get_trolls(&mut self) {
        let trolls_count = get_input!(usize);
        let mut friendly_trolls = Vec::with_capacity(self.friendly_trolls.len().max(3));
        let mut opponent_trolls = Vec::with_capacity(friendly_trolls.capacity());

        for _ in 0..trolls_count {
            let inputs = get_input_vector!();
            let troll = Troll::from(inputs);
            // TODO: this might not be true
            match troll.player {
                0 => friendly_trolls.push(troll),
                1 => opponent_trolls.push(troll),
                _ => panic!("how many players are in this game?!"),
            }
        }
        self.friendly_trolls = friendly_trolls;
        self.opponent_trolls = opponent_trolls;
    }

    fn calculate_troll_moves(&self) -> Vec<GameMove> {
        let mut moves = Vec::with_capacity(self.friendly_trolls.len());
        for troll in self.friendly_trolls.iter() {
            let game_move;
            if troll.has_space() {
                match self.world[troll.pos] {
                    Field::Grass => {
                        let target_pos = troll.find_closes_fruity_tree(&self.world);
                        game_move = GameMove::Move((troll.id, target_pos));
                    }
                    Field::Tree(tree) => {
                        game_move = if tree.fruits > 0 {
                            GameMove::Harvest(troll.id)
                        } else {
                            let target_pos = troll.find_closes_fruity_tree(&self.world);
                            GameMove::Move((troll.id, target_pos))
                        };
                    }
                    Field::Home => {
                        game_move = if troll.filled_capacity() > 0 {
                            GameMove::Drop(troll.id)
                        } else {
                            let target_pos = troll.find_closes_fruity_tree(&self.world);
                            GameMove::Move((troll.id, target_pos))
                        }
                    }
                }
            } else {
                eprintln!("{} {}", troll.pos, self.world.home);
                game_move = if troll.pos.distance(&self.world.home) == 1 {
                    GameMove::Drop(troll.id)
                } else {
                    GameMove::Move((troll.id, self.world.home))
                }
            }
            moves.push(game_move)
        }

        moves
    }
}

fn main() {
    let inputs = get_input_vector!();
    let mut game = Game::new(parse_type!(inputs[0], usize), parse_type!(inputs[1], usize));
    game.set_home();

    // game loop
    loop {
        game.get_score();
        game.get_trees();
        game.world.print();
        game.get_trolls();

        let moves = game.calculate_troll_moves();

        for game_move in moves {
            println!("{}", game_move);
        }
    }
}
