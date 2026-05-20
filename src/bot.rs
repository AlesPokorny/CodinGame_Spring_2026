#![allow(dead_code)]
#![allow(clippy::non_canonical_partial_ord_impl)]
use std::{
    cmp::Ordering,
    collections::VecDeque,
    fmt::{Debug, Display},
    io, mem,
    ops::{Index, IndexMut},
    time::Instant,
};

use itertools::Itertools;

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

const TREE_TYPES: [TreeType; 4] = [
    TreeType::Plum,
    TreeType::Lemon,
    TreeType::Apple,
    TreeType::Banana,
];

const TROLL_STATS: [[u8; 4]; 5] = [
    [1, 1, 1, 1], // First guy - farmer
    [2, 2, 0, 2], // Miner
    [1, 0, 0, 2], // Destroyer
    [2, 2, 2, 0], // Harvester 1
    [3, 3, 3, 0], // Harvester 2 - 2, 3, 3, 2?
];

const RESOURCE_INDICES_FOR_TRAINING: [usize; 4] = [0, 1, 2, 4];

const MAX_PLANTING_DISTANCE: u8 = 3;

const NOT_PASSABLE_FIELDS: [Field; 4] = [Field::Iron, Field::Rock, Field::Water, Field::EnemyShack];

#[derive(PartialEq, Eq, Clone, Copy)]
enum GamePhase {
    Early,
    Mid,
    Late,
}

impl From<u16> for GamePhase {
    fn from(value: u16) -> Self {
        if value < 100 {
            return Self::Early;
        }

        if value < 200 {
            return Self::Mid;
        }
        Self::Late
    }
}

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

#[derive(Clone, Copy)]
enum GameMove {
    Move((TrollID, Pos, Pos)), // Troll ID, target position, next position
    Harvest(TrollID),
    Drop(TrollID),
    Wait,
    Plant((TrollID, TreeType)),
    Pick((TrollID, TreeType)),
    Train([u8; 4]),
    Mine(TrollID),
    Chop(TrollID),
}

impl Ord for GameMove {
    fn cmp(&self, other: &Self) -> Ordering {
        self.partial_cmp(other).unwrap()
    }
}

impl PartialOrd for GameMove {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match self {
            Self::Move(_) => match other {
                Self::Move(_) => Some(Ordering::Equal),
                _ => Some(Ordering::Greater),
            },
            _ => match other {
                Self::Move(_) => Some(Ordering::Less),
                _ => Some(Ordering::Equal),
            },
        }
    }
}

impl PartialEq for GameMove {
    fn eq(&self, other: &Self) -> bool {
        mem::discriminant(self) == mem::discriminant(other)
    }
}

impl Eq for GameMove {}

impl Display for GameMove {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Move((id, pos, _)) => format!("MOVE {} {} {}", id, pos.x, pos.y),
            Self::Harvest(id) => format!("HARVEST {}", id),
            Self::Drop(id) => format!("DROP {}", id),
            Self::Wait => "WAIT".to_owned(),
            Self::Plant((id, tree_type)) => format!("PLANT {} {}", id, tree_type),
            Self::Pick((id, tree_type)) => format!("PICK {} {}", id, tree_type),
            Self::Train(stats) => {
                format!("TRAIN {} {} {} {}", stats[0], stats[1], stats[2], stats[3])
            }
            Self::Mine(id) => format!("MINE {}", id),
            Self::Chop(id) => format!("CHOP {}", id),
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

impl Default for Tree {
    fn default() -> Self {
        Self {
            pos: Pos::new(0, 0),
            kind: TreeType::Banana,
            size: 0,
            health: 0,
            fruits: 0,
            cooldown: 0,
        }
    }
}

#[derive(PartialEq, Eq, Clone, Copy)]
struct TrollID(u8);

impl From<u8> for TrollID {
    fn from(value: u8) -> Self {
        Self(value)
    }
}

impl Display for TrollID {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum TrollType {
    Farmer,
    Miner,
    GerthrudeDestroyerOfWorlds,
    Harvester1,
    Harvester2,
    NotMineAnyway,
}

impl TrollType {
    fn get_type_from_stats(stats: &[u8; 4]) -> Self {
        for (index, troll_stats) in TROLL_STATS.into_iter().enumerate() {
            if troll_stats == *stats {
                return match index {
                    0 => Self::Farmer,
                    1 => Self::Miner,
                    2 => Self::GerthrudeDestroyerOfWorlds,
                    3 => Self::Harvester1,
                    4 => Self::Harvester2,
                    _ => unreachable!(),
                };
            }
        }

        Self::NotMineAnyway
    }
}

struct Troll {
    id: TrollID,
    player: u8,
    troll_type: TrollType,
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

        let stats = [vec[4], vec[5], vec[6], vec[7]];

        let troll_type = TrollType::get_type_from_stats(&stats);

        Self {
            id: TrollID(vec[0]),
            player: vec[1],
            troll_type,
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
    #[allow(clippy::too_many_arguments)]
    fn calculate_move(
        &self,
        game_phase: GamePhase,
        world: &World,
        stash: &Stash,
        miner_exists: bool,
        harvester_exists: bool,
        requires_iron: bool,
        harvesting_priority: &[TreeType],
        fields_to_avoid: &[Vec<bool>],
    ) -> GameMove {
        match game_phase {
            GamePhase::Early | GamePhase::Mid => match self.troll_type {
                TrollType::Farmer => {
                    if requires_iron & !miner_exists {
                        return self.calculate_mining_move(world, fields_to_avoid);
                    }
                    if !harvester_exists {
                        return self.calculate_harvesting_move(
                            world,
                            Some(harvesting_priority[0]),
                            fields_to_avoid,
                        );
                    }
                    self.calculate_planting_move(world, stash, fields_to_avoid, false)
                }
                TrollType::Harvester1 => self.calculate_harvesting_move(
                    world,
                    Some(harvesting_priority[0]),
                    fields_to_avoid,
                ),
                TrollType::Harvester2 => self.calculate_harvesting_move(
                    world,
                    Some(harvesting_priority[1]),
                    fields_to_avoid,
                ),
                TrollType::Miner => {
                    if requires_iron {
                        return self.calculate_mining_move(world, fields_to_avoid);
                    }
                    self.calculate_chopping_move(world, false, fields_to_avoid)
                }
                _ => self.calculate_chopping_move(world, true, fields_to_avoid),
            },
            GamePhase::Late => match self.troll_type {
                TrollType::Farmer => {
                    self.calculate_planting_move(world, stash, fields_to_avoid, true)
                }
                TrollType::Harvester1 => {
                    self.calculate_harvesting_move(world, None, fields_to_avoid)
                }
                TrollType::Harvester2 => {
                    self.calculate_harvesting_move(world, None, fields_to_avoid)
                }
                TrollType::Miner => self.calculate_chopping_move(world, false, fields_to_avoid),
                _ => self.calculate_chopping_move(world, true, fields_to_avoid),
            },
        }
    }

    fn calculate_planting_move(
        &self,
        world: &World,
        stash: &Stash,
        fields_to_avoid: &[Vec<bool>],
        is_endgame: bool,
    ) -> GameMove {
        if let Some((closest_grass, next_pos, _)) = world.find_closest_field_from_pos(
            &world.home,
            self.speed,
            fields_to_avoid,
            &Field::Grass,
            None,
            Some(MAX_PLANTING_DISTANCE),
            false,
        ) {
            let (tree_type, n_seeds) = self.get_most_carrying_seeds();
            if n_seeds > 0 {
                // go and plant it
                if closest_grass == self.pos {
                    // plant
                    return GameMove::Plant((self.id, tree_type));
                }
                // go there
                return GameMove::Move((self.id, closest_grass, next_pos));
            }

            if let Some(seed) = stash.choose_best_seed_to_plant(world, is_endgame) {
                // return home and refill
                if world.home.distance(&self.pos) <= 1 {
                    // refill
                    return GameMove::Pick((self.id, seed));
                }
                // go home
                let (target_pos, next_pos, _) =
                    world.find_home(&self.pos, self.speed, fields_to_avoid);
                return GameMove::Move((self.id, target_pos, next_pos));
            }
        }

        self.calculate_harvesting_move(world, None, fields_to_avoid)
    }

    fn calculate_mining_move(&self, world: &World, fields_to_avoid: &[Vec<bool>]) -> GameMove {
        if self.has_space() {
            for dir in DIRECTIONS.iter() {
                if let Ok(new_pos) = self.pos.add_direction(dir, world.size) {
                    if world[new_pos] == Field::Iron {
                        return GameMove::Mine(self.id);
                    }
                }
            }

            if (self.pos.distance(&world.home) == 1) & (self.filled_capacity() > 0) {
                return GameMove::Drop(self.id);
            }
            if let Some((target_pos, next_pos, _)) = world.find_closest_field_from_pos(
                &self.pos,
                self.speed,
                fields_to_avoid,
                &Field::Iron,
                None,
                None,
                false,
            ) {
                return GameMove::Move((self.id, target_pos, next_pos));
            }
        }
        self.go_home(world, fields_to_avoid)
    }

    fn calculate_chopping_move(
        &self,
        world: &World,
        closest_to_enemy: bool,
        fields_to_avoid: &[Vec<bool>],
    ) -> GameMove {
        if self.has_space() | closest_to_enemy {
            match world[self.pos] {
                Field::Tree(_) => return GameMove::Chop(self.id),
                _ => {
                    if (self.pos.distance(&world.home) == 1) & (self.filled_capacity() > 0) {
                        return GameMove::Drop(self.id);
                    }
                    let (from_pos, prio) = if closest_to_enemy {
                        (world.enemy_home, None)
                    } else {
                        (self.pos, Some(TreeType::Banana))
                    };
                    if let Some((target_pos, next_pos, _)) = world.find_closest_field_from_pos(
                        &from_pos,
                        self.speed,
                        fields_to_avoid,
                        &Field::Tree(Tree::default()),
                        // Did you parents never teach you anything? Always chop bananas
                        prio,
                        None,
                        true,
                    ) {
                        return GameMove::Move((self.id, target_pos, next_pos));
                    }
                    if let Some((target_pos, next_pos, _)) = world.find_closest_field_from_pos(
                        &from_pos,
                        self.speed,
                        fields_to_avoid,
                        &Field::Tree(Tree::default()),
                        // Did you parents never teach you anything? Always chop bananas
                        None,
                        None,
                        true,
                    ) {
                        return GameMove::Move((self.id, target_pos, next_pos));
                    }
                }
            }
        }
        self.go_home(world, fields_to_avoid)
    }

    fn calculate_harvesting_move(
        &self,
        world: &World,
        priority: Option<TreeType>,
        fields_to_avoid: &[Vec<bool>],
    ) -> GameMove {
        if self.has_space() {
            match world[self.pos] {
                Field::Tree(tree) => {
                    if tree.fruits > 0 {
                        if let Some(prio) = priority {
                            if tree.kind == prio {
                                return GameMove::Harvest(self.id);
                            }
                        } else {
                            return GameMove::Harvest(self.id);
                        }
                    }
                }
                _ => {
                    if (self.pos.distance(&world.home) == 1) & (self.filled_capacity() > 0) {
                        return GameMove::Drop(self.id);
                    }
                }
            }
            if let Some((target_pos, next_pos, _)) = world.find_closest_field_from_pos(
                &self.pos,
                self.speed,
                fields_to_avoid,
                &Field::Tree(Tree::default()),
                priority,
                None,
                false,
            ) {
                return GameMove::Move((self.id, target_pos, next_pos));
            }
        }
        self.go_home(world, fields_to_avoid)
    }

    fn get_most_carrying_seeds(&self) -> (TreeType, u8) {
        let max_seeds = [self.apple, self.banana, self.plum, self.lemon]
            .into_iter()
            .max()
            .unwrap();

        if max_seeds == self.apple {
            return (TreeType::Apple, self.apple);
        }

        if max_seeds == self.banana {
            return (TreeType::Banana, self.banana);
        }

        if max_seeds == self.plum {
            return (TreeType::Plum, self.plum);
        }

        (TreeType::Lemon, self.lemon)
    }

    fn go_home(&self, world: &World, fields_to_avoid: &[Vec<bool>]) -> GameMove {
        if self.pos.distance(&world.home) == 1 {
            if self.filled_capacity() > 0 {
                GameMove::Drop(self.id)
            } else {
                // move away
                eprintln!("Going away");
                GameMove::Move((self.id, world.enemy_home, world.enemy_home))
            }
        } else {
            let (target, next, _) = world.find_home(&self.pos, self.speed, fields_to_avoid);
            GameMove::Move((self.id, target, next))
        }
    }

    fn filled_capacity(&self) -> u8 {
        self.plum + self.lemon + self.apple + self.banana + self.iron + self.wood
    }

    fn has_space(&self) -> bool {
        self.capacity > self.filled_capacity()
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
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
    EnemyShack,
    Water,
    Rock,
    Iron,
}

impl PartialEq for Field {
    fn eq(&self, other: &Self) -> bool {
        mem::discriminant(self) == mem::discriminant(other)
    }
}

impl Display for Field {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Grass => ".",
            Self::Tree(t) => &t.to_string(),
            Self::Home => "⌂",
            Self::EnemyShack => "x",
            Self::Water => "~",
            Self::Rock => "#",
            Self::Iron => "+",
        };
        write!(f, "{}", s)
    }
}

impl From<char> for Field {
    fn from(value: char) -> Self {
        match value {
            '.' => Self::Grass,
            '~' => Self::Water,
            '#' => Self::Rock,
            '+' => Self::Iron,
            '0' => Self::Home,
            '1' => Self::EnemyShack,
            _ => panic!("Unexpected field char. Got `{}`", value),
        }
    }
}

struct World {
    size: (usize, usize),
    map: Vec<Vec<Field>>,
    home: Pos,
    enemy_home: Pos,
    plantable_spaces_next_to_home: Vec<Pos>,
}

impl World {
    fn new(width: usize, height: usize) -> Self {
        Self {
            size: (width, height),
            map: Vec::with_capacity(height),
            home: Pos::new(0, 0),
            enemy_home: Pos::new(0, 0),
            plantable_spaces_next_to_home: Vec::with_capacity(4),
        }
    }

    fn set_map(&mut self) {
        for y in 0..self.size.1 {
            let line = get_input!(String);
            let row = line
                .trim_matches('\n')
                .chars()
                .enumerate()
                .map(|(x, c)| {
                    let field = Field::from(c);

                    match field {
                        Field::Home => self.home = Pos::new(x, y),
                        Field::EnemyShack => self.enemy_home = Pos::new(x, y),
                        _ => {}
                    };
                    field
                })
                .collect::<Vec<Field>>();
            self.map.push(row)
        }
    }

    fn print(&self) {
        for row in self.map.iter() {
            for field in row.iter() {
                eprint!("{}", field);
            }
            eprintln!();
        }
    }

    fn update_trees(&mut self, old_trees: &Vec<Tree>, trees: &Vec<Tree>) {
        for tree in old_trees {
            self[tree.pos] = Field::Grass
        }

        for tree in trees {
            self[tree.pos] = Field::Tree(*tree)
        }
    }

    fn set_plantable_spaces_next_to_home(&mut self) {
        for dir in DIRECTIONS.iter() {
            if let Ok(pos_next_to_home) = self.home.add_direction(dir, self.size) {
                match self[pos_next_to_home] {
                    Field::Grass => self.plantable_spaces_next_to_home.push(pos_next_to_home),
                    _ => continue,
                }
            }
        }
    }

    fn find_home(
        &self,
        from_pos: &Pos,
        troll_speed: u8,
        fields_to_avoid: &[Vec<bool>],
    ) -> (Pos, Pos, u8) {
        let mut queue: VecDeque<(Pos, Pos, u8)> = VecDeque::new();
        let mut seen = fields_to_avoid.to_owned();

        for dir in DIRECTIONS.iter() {
            if let Ok(new_pos) = from_pos.add_direction(dir, self.size) {
                if NOT_PASSABLE_FIELDS.contains(&self[new_pos]) {
                    continue;
                }
                if (new_pos.distance(&self.home) == 1) & !seen[new_pos.y][new_pos.x] {
                    return (new_pos, new_pos, 1);
                }
                queue.push_back((new_pos, new_pos, 1));
            }
        }

        while let Some((pos, mut first_pos, distance)) = queue.pop_front() {
            let was_field_seen = seen.get_mut(pos.y).unwrap().get_mut(pos.x).unwrap();
            if *was_field_seen {
                continue;
            }
            *was_field_seen = true;

            let field = &self[pos];

            if field == &Field::Home {
                panic!(
                    "Should have not gotten here. We are already standing next to home. Troll that killed it is at {}",
                    from_pos
                )
            }

            if NOT_PASSABLE_FIELDS.contains(field) {
                continue;
            }

            if pos.distance(&self.home) == 1 {
                return (pos, first_pos, distance + 1);
            }
            for dir in DIRECTIONS.iter() {
                if let Ok(new_pos) = pos.add_direction(dir, self.size) {
                    if distance <= troll_speed {
                        first_pos = new_pos;
                    }
                    queue.push_back((new_pos, first_pos, distance + 1));
                }
            }
        }
        eprintln!("Could not find path home. Letting game decide");
        (self.home, self.home, u8::MAX)
    }

    #[allow(clippy::too_many_arguments)]
    fn find_closest_field_from_pos(
        &self,
        from_pos: &Pos,
        troll_speed: u8,
        fields_to_avoid: &[Vec<bool>],
        field_type_target: &Field,
        tree_priority: Option<TreeType>,
        max_distance: Option<u8>,
        is_chopping: bool,
    ) -> Option<(Pos, Pos, u8)> {
        let mut queue: VecDeque<(Pos, Pos, u8)> = VecDeque::new();
        let mut seen = fields_to_avoid.to_owned();

        for dir in DIRECTIONS.iter() {
            if let Ok(new_pos) = from_pos.add_direction(dir, self.size) {
                queue.push_back((new_pos, new_pos, 1));
            }
        }

        while let Some((pos, mut first_pos, distance)) = queue.pop_front() {
            let was_field_seen = seen.get_mut(pos.y).unwrap().get_mut(pos.x).unwrap();
            if *was_field_seen {
                continue;
            }
            *was_field_seen = true;

            let field = &self[pos];

            if field == field_type_target {
                match field {
                    Field::Tree(tree) => match tree_priority {
                        Some(tree_prio) => {
                            if (tree.kind == tree_prio) & ((tree.fruits > 0) | is_chopping) {
                                return Some((pos, first_pos, distance));
                            }
                        }
                        None => {
                            if tree.fruits > 0 {
                                return Some((pos, first_pos, distance));
                            }
                        }
                    },
                    // only plant away from opponents
                    Field::Grass => {
                        if self.enemy_home.distance(&pos) > 4 {
                            return Some((pos, first_pos, distance));
                        }
                    }
                    _ => return Some((pos, first_pos, distance)),
                }
            }

            if NOT_PASSABLE_FIELDS.contains(field) {
                continue;
            }

            for dir in DIRECTIONS.iter() {
                if let Ok(new_pos) = pos.add_direction(dir, self.size) {
                    if distance < max_distance.unwrap_or(u8::MAX) {
                        if distance <= troll_speed {
                            first_pos = new_pos;
                        }
                        queue.push_back((new_pos, first_pos, distance + 1));
                    }
                }
            }
        }

        None
    }

    fn find_closest_trees_to_home(&self) -> [u8; 3] {
        let mut queue: VecDeque<(Pos, u8)> = VecDeque::new();
        let mut seen = (0..self.size.1)
            .map(|_| (0..self.size.0).map(|_| false).collect())
            .collect::<Vec<Vec<bool>>>();

        let mut output = [u8::MAX; 3];

        for dir in DIRECTIONS.iter() {
            if let Ok(new_pos) = self.home.add_direction(dir, self.size) {
                if NOT_PASSABLE_FIELDS.contains(&self[new_pos]) {
                    continue;
                }
                queue.push_back((new_pos, 0));
            }
        }

        while let Some((pos, distance)) = queue.pop_front() {
            let was_field_seen = seen.get_mut(pos.y).unwrap().get_mut(pos.x).unwrap();
            if *was_field_seen {
                continue;
            }
            *was_field_seen = true;

            let field = &self[pos];

            if let Field::Tree(tree) = field {
                match tree.kind {
                    TreeType::Plum => output[0] = output[0].min(distance),
                    TreeType::Lemon => output[1] = output[1].min(distance),
                    TreeType::Apple => output[2] = output[2].min(distance),
                    _ => {}
                }
            }

            if NOT_PASSABLE_FIELDS.contains(field) {
                continue;
            }

            for dir in DIRECTIONS.iter() {
                if let Ok(new_pos) = pos.add_direction(dir, self.size) {
                    queue.push_back((new_pos, distance + 1));
                }
            }
            if output.iter().all(|d| *d < u8::MAX) {
                return output;
            }
        }
        output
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

struct Stash([[u8; 6]; 2]);

impl Stash {
    fn new() -> Self {
        Self([[0; 6]; 2])
    }

    fn update(&mut self) {
        for i in 0..2_usize {
            let inputs = get_input_vector!();
            for (j, n) in inputs.iter().enumerate() {
                self.0[i][j] = parse_number!(n)
            }
        }
    }

    fn get_highest_fruit(&self) -> TreeType {
        let (tree_i, _) = self.0[0][..4]
            .iter()
            .enumerate()
            .max_by_key(|(_, n)| **n)
            .unwrap();
        TREE_TYPES[tree_i]
    }

    fn calculate_harvesting_priority(&self, n_trolls: u8, stats: &[u8; 4]) -> Vec<TreeType> {
        self.0[0][..3]
            .iter()
            .enumerate()
            .sorted_by_key(|(i, n)| **n as i8 - n_trolls as i8 - stats[*i] as i8)
            .map(|(i, _)| TREE_TYPES[i])
            .collect::<Vec<TreeType>>()
    }

    fn is_training_affordable(&self, n_trolls: u8, stats: &[u8; 4]) -> bool {
        let my_stash = self.0[0];
        for i in 0..4 {
            let stat = stats[i];
            let n = my_stash[if i == 3 { 4 } else { i }];
            if n < n_trolls + stat * stat {
                return false;
            }
        }

        true
    }

    /// Returns max possible stats in this order:
    /// Speed, Capacity, Harvest Power, Chop Power
    /// (plums, lemons, apple, iron)
    fn get_best_affordable_stats(&self, n_trolls: u8) -> Option<[u8; 4]> {
        let my_stash = self.0[0];
        let mut stats = [0; 4];

        for (i, resource_i) in RESOURCE_INDICES_FOR_TRAINING.iter().enumerate() {
            let resource = my_stash[*resource_i];

            if resource < n_trolls {
                return None;
            }
            stats[i] = self.stats_math(resource, n_trolls);
        }
        Some(stats)
    }

    fn stats_math(&self, n_fruits: u8, n_trolls: u8) -> u8 {
        (n_fruits - n_trolls).isqrt()
    }

    /// One point for each fruit, 0 for iron, 4 for each wood
    fn calculate_final_score(&self, stash: [u8; 6]) -> u16 {
        stash[0] as u16
            + stash[1] as u16
            + stash[2] as u16
            + stash[3] as u16
            + (stash[5] as u16 * 4)
    }

    fn n_iron(&self) -> u8 {
        self.0[0][4]
    }

    fn choose_best_seed_to_plant(&self, world: &World, is_endgame: bool) -> Option<TreeType> {
        let my_stash = self.0[0];
        if is_endgame & (my_stash[3] > 0) {
            return Some(TreeType::Banana);
        }

        if let Some((i, _)) = world
            .find_closest_trees_to_home()
            .iter()
            .zip(&my_stash[..3])
            .enumerate()
            .filter(|(_, (distance, n))| (**distance > 2) & (**n > 0))
            .sorted_by_key(|(_, (d, _))| **d)
            .nth_back(0)
        {
            return Some(TREE_TYPES[i]);
        }
        if my_stash[3] > 0 {
            return Some(TreeType::Banana);
        }
        None
    }
}

struct Game {
    world: World,
    friendly_trolls: Vec<Troll>,
    opponent_trolls: Vec<Troll>,
    trees: Vec<Tree>, // not sure if I am gonna use these
    stash: Stash,
    round: u16,
}

impl Game {
    fn new(world_width: usize, world_height: usize) -> Self {
        Self {
            world: World::new(world_width, world_height),
            friendly_trolls: Vec::new(),
            opponent_trolls: Vec::new(),
            trees: Vec::new(),
            stash: Stash::new(),
            round: 0,
        }
    }

    fn set_map(&mut self) {
        self.world.set_map();
    }

    fn update_stash(&mut self) {
        self.stash.update()
    }

    fn get_trees(&mut self) {
        let trees_count = get_input!(usize);
        let mut trees = Vec::with_capacity(trees_count);
        for _ in 0..trees_count {
            let inputs = get_input_vector!();
            let tree = Tree::from(inputs);
            trees.push(tree);
        }
        self.world.update_trees(&self.trees, &trees);
        self.trees = trees;
    }

    fn get_trolls(&mut self) {
        let trolls_count = get_input!(usize);
        let mut friendly_trolls: Vec<Troll> = Vec::with_capacity(self.friendly_trolls.len().max(3));
        let mut opponent_trolls: Vec<Troll> = Vec::with_capacity(friendly_trolls.capacity());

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

    fn calculate_troll_moves(&mut self) -> Vec<GameMove> {
        let n_trolls = self.friendly_trolls.len();
        let mut fields_to_avoid = (0..self.world.size.1)
            .map(|_| (0..self.world.size.0).map(|_| false).collect())
            .collect::<Vec<Vec<bool>>>();

        let next_troll_stats_option = TROLL_STATS.get(n_trolls);

        let game_phase = if next_troll_stats_option.is_none() {
            GamePhase::Late
        } else {
            GamePhase::from(self.round)
        };
        let next_troll_stats = next_troll_stats_option.unwrap_or(&[0; 4]);

        // Move the first troll out of the way
        if self.round == 0 {
            let mut moves = Vec::with_capacity(n_trolls + 1);
            let troll = &self.friendly_trolls[0];
            moves.push(troll.calculate_mining_move(&self.world, &fields_to_avoid));
            if let Some(train_move) = self.train_troll(n_trolls, next_troll_stats) {
                moves.push(train_move)
            }
            return moves;
        }

        let harvesting_priority = self
            .stash
            .calculate_harvesting_priority(n_trolls as u8, next_troll_stats);

        let next_required_chopping_stat = next_troll_stats[3];
        let requires_iron = next_required_chopping_stat * next_required_chopping_stat
            + n_trolls as u8
            >= self.stash.n_iron();

        let mut miner_exists = false;
        let mut harvester_exists = false;

        for troll in self.friendly_trolls.iter() {
            if troll.troll_type == TrollType::Miner {
                miner_exists = true;
                continue;
            }
            if troll.troll_type == TrollType::Harvester1 {
                harvester_exists = true;
                continue;
            }
        }

        let temp_moves: Vec<(&Troll, GameMove)> = self
            .friendly_trolls
            .iter()
            .map(|troll| {
                (
                    troll,
                    troll.calculate_move(
                        game_phase,
                        &self.world,
                        &self.stash,
                        miner_exists,
                        harvester_exists,
                        requires_iron,
                        &harvesting_priority,
                        &fields_to_avoid,
                    ),
                )
            })
            .collect();

        let mut moves: Vec<GameMove> = temp_moves
            .iter()
            .sorted_by_key(|(_, m)| m)
            .map(|(troll, troll_move)| match troll_move {
                GameMove::Move((_, _, next_pos)) => {
                    if fields_to_avoid[next_pos.y][next_pos.x] {
                        let new_move = troll.calculate_move(
                            game_phase,
                            &self.world,
                            &self.stash,
                            miner_exists,
                            harvester_exists,
                            requires_iron,
                            &harvesting_priority,
                            &fields_to_avoid,
                        );
                        match new_move {
                            GameMove::Move((_, _, new_next_pos)) => {
                                fields_to_avoid[new_next_pos.y][new_next_pos.x] = true
                            }
                            _ => fields_to_avoid[troll.pos.y][troll.pos.x] = true,
                        }
                        new_move
                    } else {
                        fields_to_avoid[next_pos.y][next_pos.x] = true;
                        *troll_move
                    }
                }
                _ => {
                    fields_to_avoid[troll.pos.y][troll.pos.x] = true;
                    *troll_move
                }
            })
            .collect();

        if game_phase != GamePhase::Late {
            if let Some(train_move) = self.train_troll(n_trolls, next_troll_stats) {
                moves.push(train_move)
            }
        }
        moves
    }

    fn train_troll(&self, n_trolls: usize, stats: &[u8; 4]) -> Option<GameMove> {
        if self.stash.is_training_affordable(n_trolls as u8, stats) {
            return Some(GameMove::Train(*stats));
        }
        None
    }
}

pub fn main() {
    let inputs = get_input_vector!();
    let mut game = Game::new(parse_type!(inputs[0], usize), parse_type!(inputs[1], usize));
    game.set_map();

    // game loop
    loop {
        let start_time = Instant::now();
        game.update_stash();
        game.get_trees();
        game.get_trolls();

        if game.round == 0 {
            // we have a second here. can we use it?
            game.world.set_plantable_spaces_next_to_home();
        }

        let moves = game.calculate_troll_moves();

        let moves_str = moves
            .into_iter()
            .map(|game_move| game_move.to_string())
            .join(";");
        println!("{}", moves_str);

        eprintln!("turn took {} ms", start_time.elapsed().as_millis());
        game.round += 1;
    }
}
