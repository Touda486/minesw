use rand::{SeedableRng, rngs::SmallRng, seq::SliceRandom};
use serde::{Deserialize, Serialize};

#[repr(u8)]
#[derive(Clone, Serialize, Deserialize)]
pub enum MineswVal {
    Bomb = 9,
    Num(u8),
}

#[repr(u8)]
#[derive(Clone, Serialize, Deserialize)]
pub enum MineswVis {
    Flag,
    Hidden,
    Shown,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct MineswBlock {
    pub visibility: MineswVis,
    pub value: MineswVal,
}

pub enum GameState {
    Begin,
    Current,
    Finish{_success: bool}
}

pub struct MineSweeper {
    state: GameState,
    blocks: Vec<MineswBlock>,
    width_n: usize,
    height_n: usize,
    bomb_n: usize,
}

#[derive(Serialize, Deserialize)]
pub struct MineSweeperData {
    visibilities: Vec<MineswVis>,
    values: Vec<MineswVal>,
    width_n: usize,
    height_n: usize,
    bomb_n: usize,
}

impl From<MineSweeperData> for MineSweeper {
    fn from(value: MineSweeperData) -> Self {
        let blocks = value.visibilities
            .into_iter()
            .zip(value.values)
            .map(|(vis, val)| MineswBlock { value: val, visibility: vis, })
            .collect();

        Self {
            state: GameState::Current,
            blocks,
            width_n: value.width_n,
            height_n: value.height_n,
            bomb_n: value.bomb_n,
        }
    }
}

impl From<&MineSweeper> for MineSweeperData {
    fn from(value: &MineSweeper) -> Self {
        let (visibilities, values) = value.blocks
            .iter()
            .cloned()
            .map(|block| (block.visibility, block.value))
            .collect();
        
        Self {
            visibilities,
            values,
            width_n: value.width_n,
            height_n: value.height_n,
            bomb_n: value.bomb_n,
        }
    }
}

impl MineSweeper {
    pub fn new(width_n: usize, height_n: usize, bomb_n: usize) -> Self {
        let state = GameState::Begin;

        let blocks = vec![MineswBlock {
            visibility: MineswVis::Hidden,
            value: MineswVal::Num(0),
        }; width_n * height_n];

        Self {
            state, blocks, width_n, height_n, bomb_n,
        }
    }

    pub fn get_blocks(&self) -> &Vec<MineswBlock> {
        &self.blocks
    }
    pub fn get_width_n(&self) -> usize {
        self.width_n
    }
    pub fn get_height_n(&self) -> usize {
        self.height_n
    }
    pub fn get_state(&self) -> &GameState {
        &self.state
    }

    fn neighbor_idx(&self, idx: usize) -> impl Iterator<Item = usize> + use<> {
        let mut v = Vec::with_capacity(9);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let cx = (idx % self.width_n) as isize + dx;
                let cy = (idx / self.width_n) as isize + dy;
                if cx < 0 || cy < 0 || cx >= self.width_n as isize || cy >= self.height_n as isize {
                    continue;
                }
                v.push(cy as usize * self.width_n + cx as usize);
            }
        }
        let size = self.blocks.len();
        v.into_iter().filter(move |i| *i < size)
    }
    fn neighbor(&self, idx: usize) -> impl Iterator<Item = &MineswBlock> {
        let v = self.neighbor_idx(idx);
        v.map(|i| &self.blocks[i])
    }

    pub fn on_lclick(&mut self, block_x: usize, block_y: usize) {
        let idx = block_y * self.width_n + block_x;
        if idx >= self.blocks.len() {
            return;
        }
        match self.state {
            GameState::Begin => {
                self.place_bomb(idx);
                self.open_block(idx);
                self.try_finish();
            }
            GameState::Current => {
                self.open_block(idx);
                self.try_finish();
            }
            GameState::Finish{..} => {
                *self = MineSweeper::new(self.width_n, self.get_height_n(), self.bomb_n);
            }
        }
    }
    pub fn on_rclick(&mut self, block_x: usize, block_y: usize) {
        let idx = block_y * self.width_n + block_x;
        if idx >= self.blocks.len() {
            return;
        }
        match self.state {
            GameState::Current => {
                self.toggle_flag(idx);
            }
            _ => (),
        }
    }

    fn try_finish(&mut self) {
        let not_shown = self.blocks.iter()
            .filter(|b| !matches!(b.visibility, MineswVis::Shown))
            .count();
        if not_shown == self.bomb_n {
            self.state = GameState::Finish { _success: true };
        }
    }

    fn place_bomb(&mut self, idx: usize) {
        let size = self.blocks.len();
        let exclusion: Vec<_> = self.neighbor_idx(idx).collect();
        let mut candidates: Vec<_> = (0..size).filter(|i| !exclusion.contains(i)).collect();

        let mut rng = SmallRng::seed_from_u64(getrandom::u64().unwrap());
        candidates.shuffle(&mut rng);

        candidates.into_iter().take(self.bomb_n).for_each(|i| {
            self.blocks[i].value = MineswVal::Bomb;
        });

        for i in 0..size {
            let b = self.neighbor(i)
                .filter(|b| matches!(b.value, MineswVal::Bomb))
                .count();
            let block = &mut self.blocks[i];
            if let MineswVal::Num(ref mut n) = block.value {
                *n = b as u8;
            }
        }
        self.state = GameState::Current;
    }

    fn open_block(&mut self, idx: usize) {
        let block = &self.blocks[idx];
        match block.visibility {
            MineswVis::Flag => (),
            MineswVis::Shown => {
                let flagged = self.neighbor(idx)
                    .filter(|b| matches!(b.visibility, MineswVis::Flag))
                    .count() as u8;
                if let MineswVal::Num(n) = block.value && n == flagged {
                    for i in self.neighbor_idx(idx) {
                        if matches!(self.blocks[i].visibility, MineswVis::Hidden) && i != idx {
                            self.open_block(i);
                        }
                    }
                }
            }
            MineswVis::Hidden => match block.value {
                MineswVal::Num(n) => {
                    self.blocks[idx].visibility = MineswVis::Shown;
                    if n == 0 {
                        for i in self.neighbor_idx(idx) {
                            if !matches!(self.blocks[i].visibility, MineswVis::Shown) {
                                self.open_block(i);
                            }
                        }
                    }
                }
                MineswVal::Bomb => {
                    self.blocks.iter_mut().for_each(|block| {
                        block.visibility = MineswVis::Shown;
                    });
                    self.state = GameState::Finish{_success: false};
                }
            }
        }
    }

    fn toggle_flag(&mut self, idx: usize) {
        let block = &self.blocks[idx];
        match block.visibility {
            MineswVis::Hidden => {
                self.blocks[idx].visibility = MineswVis::Flag;
            }
            MineswVis::Flag => {
                self.blocks[idx].visibility = MineswVis::Hidden;
            }
            MineswVis::Shown => {
                let not_shown = self.neighbor(idx)
                    .filter(|b| !matches!(b.visibility, MineswVis::Shown))
                    .count() as u8;
                if let MineswVal::Num(n) = block.value && n == not_shown {
                    for i in self.neighbor_idx(idx) {
                        if matches!(self.blocks[i].visibility, MineswVis::Hidden) {
                            self.blocks[i].visibility = MineswVis::Flag;
                        }
                    }
                }
            }
        }
    }
}
