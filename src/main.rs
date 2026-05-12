use std::{fmt::{Debug, Display}, io, ops::{Index, IndexMut}};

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

#[derive(Clone, Copy, PartialEq, Eq)]
struct Pos {
    x: usize,
    y: usize,
}

impl Pos {
    fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }
}

impl Display for Pos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Pos({},{})", self.x, self.y)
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
    trees: Vec<Tree>,  // not sure if I am gonna use these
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

        // valid actions:
        // MOVE <id> <x> <y>
        // HARVEST <id> - when you are on the same cell as a tree
        // DROP <id> - when you are next to your shack and carry items
        println!("MOVE 0 7 7");
    }
}
