use std::collections::HashMap;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use rand::Rng;

pub const GRID_ROWS: u16 = 5;
pub const GRID_COLS: u16 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProvinceId {
    Liang, Yong, Si, Bing, Ji, You,
    Yan, Qing, Yu, Xu,
    Yi, Jing, Yang, Jiao, Nanman,
}

impl ProvinceId {
    pub fn all() -> [ProvinceId; 15] {
        [
            Self::Liang, Self::Yong, Self::Si, Self::Bing, Self::Ji,
            Self::You, Self::Yan, Self::Qing, Self::Yu, Self::Xu,
            Self::Yi, Self::Jing, Self::Yang, Self::Jiao, Self::Nanman,
        ]
    }

    pub fn name_ja(&self) -> &'static str {
        match self {
            Self::Liang => "涼州",
            Self::Yong => "雍州",
            Self::Si => "司隷",
            Self::Bing => "并州",
            Self::Ji => "冀州",
            Self::You => "幽州",
            Self::Yan => "兗州",
            Self::Qing => "青州",
            Self::Yu => "豫州",
            Self::Xu => "徐州",
            Self::Yi => "益州",
            Self::Jing => "荊州",
            Self::Yang => "揚州",
            Self::Jiao => "交州",
            Self::Nanman => "南中",
        }
    }

    pub fn row(&self) -> u16 {
        match self {
            Self::Liang | Self::Yong | Self::Si | Self::Ji | Self::You => 0,
            Self::Bing | Self::Yan | Self::Qing => 1,
            Self::Yu | Self::Xu => 2,
            Self::Yi | Self::Jing | Self::Yang => 3,
            Self::Nanman | Self::Jiao => 4,
        }
    }

    pub fn col(&self) -> u16 {
        match self {
            Self::Liang => 0,
            Self::Yong => 1,
            Self::Si => 2,
            Self::Ji => 3,
            Self::You => 4,
            Self::Bing => 1,
            Self::Yan => 2,
            Self::Qing => 3,
            Self::Yu => 2,
            Self::Xu => 3,
            Self::Yi => 0,
            Self::Jing => 1,
            Self::Yang => 2,
            Self::Nanman => 0,
            Self::Jiao => 2,
        }
    }

    pub fn connections(&self) -> Vec<ProvinceId> {
        match self {
            Self::Liang => vec![Self::Yong, Self::Yi],
            Self::Yong => vec![Self::Liang, Self::Si, Self::Bing],
            Self::Si => vec![Self::Yong, Self::Ji, Self::Bing, Self::Yan],
            Self::Bing => vec![Self::Yong, Self::Si, Self::Yan, Self::Ji],
            Self::Ji => vec![Self::Si, Self::You, Self::Bing, Self::Yan, Self::Qing],
            Self::You => vec![Self::Ji, Self::Qing],
            Self::Yan => vec![Self::Si, Self::Ji, Self::Bing, Self::Qing, Self::Yu],
            Self::Qing => vec![Self::Ji, Self::You, Self::Yan, Self::Yu, Self::Xu],
            Self::Yu => vec![Self::Yan, Self::Qing, Self::Xu, Self::Jing, Self::Yang],
            Self::Xu => vec![Self::Qing, Self::Yu, Self::Yang],
            Self::Yi => vec![Self::Liang, Self::Jing, Self::Nanman],
            Self::Jing => vec![Self::Yi, Self::Yu, Self::Yang, Self::Nanman, Self::Jiao],
            Self::Yang => vec![Self::Jing, Self::Yu, Self::Xu, Self::Jiao],
            Self::Nanman => vec![Self::Yi, Self::Jing],
            Self::Jiao => vec![Self::Jing, Self::Yang],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WarlordId {
    CaoCao,
    LiuBei,
    SunQuan,
    DongZhuo,
}

impl WarlordId {
    pub fn name_ja(&self) -> &'static str {
        match self {
            Self::CaoCao => "曹操",
            Self::LiuBei => "劉備",
            Self::SunQuan => "孫権",
            Self::DongZhuo => "董卓",
        }
    }

    pub fn short_ja(&self) -> &'static str {
        match self {
            Self::CaoCao => "曹",
            Self::LiuBei => "劉",
            Self::SunQuan => "孫",
            Self::DongZhuo => "董",
        }
    }

    pub fn all() -> [Self; 4] {
        [Self::CaoCao, Self::LiuBei, Self::SunQuan, Self::DongZhuo]
    }

    pub fn ai_players() -> [Self; 3] {
        [Self::LiuBei, Self::SunQuan, Self::DongZhuo]
    }
}

#[derive(Debug, Clone)]
pub struct Province {
    pub id: ProvinceId,
    pub owner: Option<WarlordId>,
    pub troops: u32,
    pub income: u32,
}

#[derive(Debug, Clone)]
pub struct Warlord {
    pub gold: u32,
    pub alive: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameMode {
    Normal,
    AiTurn,
    GameOver { winner: Option<WarlordId> },
}

#[derive(Debug, Clone)]
pub struct GameState {
    pub provinces: HashMap<ProvinceId, Province>,
    pub warlords: HashMap<WarlordId, Warlord>,
    pub current_warlord: WarlordId,
    pub turn: u32,
    pub selected: ProvinceId,
    pub mode: GameMode,
    pub messages: Vec<String>,
}

impl GameState {
    pub fn new() -> Self {
        let mut state = Self {
            provinces: HashMap::new(),
            warlords: HashMap::new(),
            current_warlord: WarlordId::CaoCao,
            turn: 1,
            selected: ProvinceId::Yu,
            mode: GameMode::Normal,
            messages: Vec::new(),
        };
        state.init_warlords();
        state.init_provinces();
        state.add_message("三国志の世界へようこそ！");
        state.add_message("貴方は曹操です。全土を統一せよ！");
        state
    }

    fn init_warlords(&mut self) {
        for wid in WarlordId::all() {
            let gold = match wid {
                WarlordId::CaoCao => 120,
                WarlordId::LiuBei => 100,
                WarlordId::SunQuan => 100,
                WarlordId::DongZhuo => 100,
            };
            self.warlords.insert(wid, Warlord { gold, alive: true });
        }
    }

    fn init_provinces(&mut self) {
        for pid in ProvinceId::all() {
            let (owner, troops, income) = match pid {
                ProvinceId::Yu => (Some(WarlordId::CaoCao), 12000, 25),
                ProvinceId::Yan => (Some(WarlordId::CaoCao), 8000, 20),
                ProvinceId::Si => (Some(WarlordId::CaoCao), 7000, 22),
                ProvinceId::Qing => (Some(WarlordId::CaoCao), 6000, 18),
                ProvinceId::Xu => (Some(WarlordId::CaoCao), 6000, 18),
                ProvinceId::Yi => (Some(WarlordId::LiuBei), 12000, 22),
                ProvinceId::Nanman => (Some(WarlordId::LiuBei), 7000, 15),
                ProvinceId::Liang => (Some(WarlordId::LiuBei), 6000, 16),
                ProvinceId::Yong => (Some(WarlordId::LiuBei), 6000, 17),
                ProvinceId::Yang => (Some(WarlordId::SunQuan), 12000, 24),
                ProvinceId::Jing => (Some(WarlordId::SunQuan), 8000, 20),
                ProvinceId::Jiao => (Some(WarlordId::SunQuan), 6000, 14),
                ProvinceId::Ji => (Some(WarlordId::DongZhuo), 12000, 22),
                ProvinceId::Bing => (Some(WarlordId::DongZhuo), 7000, 17),
                ProvinceId::You => (Some(WarlordId::DongZhuo), 6000, 15),
            };
            self.provinces.insert(pid, Province { id: pid, owner, troops, income });
        }
    }

    pub fn get_province(&self, pid: ProvinceId) -> &Province {
        &self.provinces[&pid]
    }

    pub fn get_warlord(&self, wid: WarlordId) -> &Warlord {
        &self.warlords[&wid]
    }

    pub fn find_province_at(&self, row: u16, col: u16) -> Option<&Province> {
        self.provinces.values().find(|p| p.id.row() == row && p.id.col() == col)
    }

    fn warlord_provinces(&self, wid: WarlordId) -> Vec<ProvinceId> {
        self.provinces.values()
            .filter(|p| p.owner == Some(wid))
            .map(|p| p.id)
            .collect()
    }

    pub fn province_count(&self, wid: WarlordId) -> usize {
        self.provinces.values().filter(|p| p.owner == Some(wid)).count()
    }

    fn add_message(&mut self, msg: &str) {
        self.messages.push(msg.to_string());
        if self.messages.len() > 50 {
            self.messages.remove(0);
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        match &self.mode {
            GameMode::GameOver { .. } => {
                if matches!(key.code, KeyCode::Char('q') | KeyCode::Char('Q')) {
                    std::process::exit(0);
                }
                return;
            }
            GameMode::AiTurn => return,
            _ => {}
        }

        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.move_cursor(-1, 0),
            KeyCode::Down | KeyCode::Char('j') => self.move_cursor(1, 0),
            KeyCode::Left | KeyCode::Char('h') => self.move_cursor(0, -1),
            KeyCode::Right | KeyCode::Char('l') => self.move_cursor(0, 1),
            KeyCode::Tab => self.cycle_cursor(true),
            KeyCode::BackTab => self.cycle_cursor(false),
            KeyCode::Char('r') | KeyCode::Char('R') => self.cmd_recruit(),
            KeyCode::Char('a') | KeyCode::Char('A') => self.cmd_attack(),
            KeyCode::Char('m') | KeyCode::Char('M') => self.cmd_move(),
            KeyCode::Char('t') | KeyCode::Char('T') => self.cmd_end_turn(),
            KeyCode::Char('q') | KeyCode::Char('Q') => {
                if key.modifiers.contains(KeyModifiers::CONTROL) {
                    std::process::exit(0);
                }
                self.add_message("Ctrl+Q で終了");
            }
            _ => {}
        }
    }

    fn move_cursor(&mut self, dr: i16, dc: i16) {
        let current = self.selected;
        let cur_row = current.row() as i16;
        let cur_col = current.col() as i16;
        let target_row = (cur_row + dr).clamp(0, (GRID_ROWS - 1) as i16);
        let target_col = (cur_col + dc).clamp(0, (GRID_COLS - 1) as i16);

        let best = ProvinceId::all().iter()
            .filter(|p| self.provinces.contains_key(p))
            .min_by_key(|p| {
                let dr2 = (p.row() as i16 - target_row).abs();
                let dc2 = (p.col() as i16 - target_col).abs();
                dr2 + dc2
            })
            .copied()
            .unwrap_or(current);
        self.selected = best;
    }

    fn cycle_cursor(&mut self, forward: bool) {
        let mut all: Vec<ProvinceId> = ProvinceId::all().iter()
            .filter(|p| self.provinces.contains_key(p))
            .copied()
            .collect();
        all.sort_by_key(|p| (p.row(), p.col()));

        if let Some(pos) = all.iter().position(|&p| p == self.selected) {
            let next = if forward {
                (pos + 1) % all.len()
            } else {
                (pos + all.len() - 1) % all.len()
            };
            self.selected = all[next];
        }
    }

    fn cmd_recruit(&mut self) {
        let pid = self.selected;
        let owner = self.provinces.get(&pid).map(|p| p.owner).unwrap_or(None);
        if owner != Some(self.current_warlord) {
            self.add_message("自軍の領土を選択してください");
            return;
        }
        let cost = 10;
        if !self.warlords.get(&self.current_warlord).map_or(false, |w| w.gold >= cost) {
            self.add_message("資金が不足しています (必要: 10)");
            return;
        }
        self.warlords.get_mut(&self.current_warlord).unwrap().gold -= cost;
        self.provinces.get_mut(&pid).unwrap().troops += 1000;
        let name = self.provinces.get(&pid).unwrap().id.name_ja();
        self.add_message(&format!("{} で募兵! +1000 (現在: {})", name, self.provinces.get(&pid).unwrap().troops));
    }

    fn cmd_attack(&mut self) {
        let pid = self.selected;
        let (owner, troops) = {
            let p = self.provinces.get(&pid).unwrap();
            (p.owner, p.troops)
        };
        if owner != Some(self.current_warlord) {
            self.add_message("自軍の領土を選択してください");
            return;
        }
        if troops < 1000 {
            self.add_message("兵力が少なすぎます (1000以上必要)");
            return;
        }

        let targets: Vec<ProvinceId> = pid.connections().into_iter()
            .filter(|&nid| {
                self.provinces.get(&nid).map_or(false, |np| {
                    np.owner.is_some() && np.owner != Some(self.current_warlord)
                })
            })
            .collect();

        if targets.is_empty() {
            self.add_message("攻撃可能な隣接領土がありません");
            return;
        }

        let target = targets[0];
        let msg = self.execute_combat(pid, target);
        self.add_message(&msg);
        self.check_eliminations();
        self.check_game_over();
    }

    fn cmd_move(&mut self) {
        let pid = self.selected;
        let (owner, troops) = {
            let p = self.provinces.get(&pid).unwrap();
            (p.owner, p.troops)
        };
        if owner != Some(self.current_warlord) {
            self.add_message("自軍の領土を選択してください");
            return;
        }
        if troops < 2000 {
            self.add_message("移動可能な兵力が不足しています");
            return;
        }

        let targets: Vec<ProvinceId> = pid.connections().into_iter()
            .filter(|&nid| {
                self.provinces.get(&nid).map_or(false, |np| {
                    np.owner == Some(self.current_warlord)
                })
            })
            .collect();

        if targets.is_empty() {
            self.add_message("移動可能な隣接領土がありません");
            return;
        }

        let target = targets[0];
        let moved = troops / 2;
        let from_name = self.provinces.get(&pid).unwrap().id.name_ja().to_string();
        let to_name = self.provinces.get(&target).unwrap().id.name_ja().to_string();

        self.provinces.get_mut(&pid).unwrap().troops -= moved;
        self.provinces.get_mut(&target).unwrap().troops += moved;
        self.add_message(&format!("{} → {} に {} 移動", from_name, to_name, moved));
    }

    fn execute_combat(&mut self, from: ProvinceId, to: ProvinceId) -> String {
        let mut rng = rand::thread_rng();
        let (atk_troops, def_troops, from_name, to_name) = {
            let fp = self.provinces.get(&from).unwrap();
            let tp = self.provinces.get(&to).unwrap();
            (fp.troops, tp.troops, fp.id.name_ja().to_string(), tp.id.name_ja().to_string())
        };

        let atk_eff = atk_troops as f64 * (0.75 + rng.gen::<f64>() * 0.5);
        let def_eff = def_troops as f64 * (0.75 + rng.gen::<f64>() * 0.5);

        if atk_eff > def_eff {
            let atk_loss = (atk_troops as f64 * (0.15 + 0.1 * rng.gen::<f64>())).max(100.0) as u32;
            let def_loss = (def_troops as f64 * (0.4 + 0.2 * rng.gen::<f64>())).max(100.0) as u32;
            let atk_survivors = atk_troops.saturating_sub(atk_loss).max(100);
            let def_survivors = def_troops.saturating_sub(def_loss);

            let captured = def_survivors == 0;
            if captured {
                let garrison = atk_survivors / 3;
                self.provinces.get_mut(&to).unwrap().owner = Some(self.current_warlord);
                self.provinces.get_mut(&to).unwrap().troops = garrison.max(100);
                self.provinces.get_mut(&from).unwrap().troops = atk_survivors - garrison;
                format!("{} 攻略! {} → {} を占領! (残: {})", from_name, from_name, to_name, garrison)
            } else {
                self.provinces.get_mut(&from).unwrap().troops = atk_survivors;
                self.provinces.get_mut(&to).unwrap().troops = def_survivors;
                format!("{} 攻撃! {} → {}: 勝利 (敵:{} 減)", from_name, from_name, to_name, def_loss)
            }
        } else {
            let atk_loss = (atk_troops as f64 * (0.3 + 0.15 * rng.gen::<f64>())).max(100.0) as u32;
            let def_loss = (def_troops as f64 * (0.1 + 0.1 * rng.gen::<f64>())).max(100.0) as u32;
            let atk_survivors = atk_troops.saturating_sub(atk_loss).max(100);
            let def_survivors = def_troops.saturating_sub(def_loss).max(100);

            self.provinces.get_mut(&from).unwrap().troops = atk_survivors;
            self.provinces.get_mut(&to).unwrap().troops = def_survivors;
            format!("{} 攻撃! {} → {}: 敗北 (兵:{} 失う)", from_name, from_name, to_name, atk_loss)
        }
    }

    fn cmd_end_turn(&mut self) {
        self.collect_income();
        self.add_message(&format!("--- ターン {} 終了 ---", self.turn));
        self.mode = GameMode::AiTurn;
        self.process_ai_turns();
        self.turn += 1;
        self.mode = GameMode::Normal;
        self.check_eliminations();
        self.check_game_over();
        if !matches!(self.mode, GameMode::GameOver { .. }) {
            self.add_message(&format!("--- ターン {} ---", self.turn));
        }
    }

    fn collect_income(&mut self) {
        let incomes: Vec<(WarlordId, u32)> = self.provinces.values()
            .filter_map(|p| p.owner.map(|o| (o, p.income)))
            .collect();
        let mut gold_delta: HashMap<WarlordId, u32> = HashMap::new();
        for (wid, income) in incomes {
            *gold_delta.entry(wid).or_insert(0) += income;
        }
        for (wid, amount) in gold_delta {
            if let Some(w) = self.warlords.get_mut(&wid) {
                w.gold += amount;
            }
        }
    }

    fn process_ai_turns(&mut self) {
        for &wid in &WarlordId::ai_players() {
            if !self.is_alive(wid) { continue; }
            self.current_warlord = wid;
            self.ai_take_turn(wid);
        }
        self.current_warlord = WarlordId::CaoCao;
    }

    fn is_alive(&self, wid: WarlordId) -> bool {
        self.provinces.values().any(|p| p.owner == Some(wid))
    }

    fn ai_take_turn(&mut self, wid: WarlordId) {
        let own_provinces: Vec<ProvinceId> = self.warlord_provinces(wid);
        if own_provinces.is_empty() { return; }

        let wname = wid.name_ja();
        self.add_message(&format!("{} のターン...", wname));

        if self.warlords.get(&wid).map_or(false, |w| w.gold >= 10) {
            if let Some(&capital) = own_provinces.first() {
                self.warlords.get_mut(&wid).unwrap().gold -= 10;
                self.provinces.get_mut(&capital).unwrap().troops += 1000;
                let pname = self.provinces.get(&capital).unwrap().id.name_ja();
                self.add_message(&format!("  {} 募兵: {} +1000", wname, pname));
            }
        }

        for &pid in &own_provinces {
            let troop_count = self.provinces.get(&pid).unwrap().troops;
            if troop_count < 3000 { continue; }

            let targets: Vec<ProvinceId> = pid.connections().into_iter()
                .filter(|&nid| {
                    self.provinces.get(&nid).map_or(false, |np| {
                        np.owner.is_some() && np.owner != Some(wid)
                    })
                })
                .collect();

            if !targets.is_empty() {
                let target = targets[0];
                let msg = self.execute_combat_ai(pid, target, wid);
                self.add_message(&format!("  {}", msg));
                break;
            }
        }

        let own_provinces2 = self.warlord_provinces(wid);
        if own_provinces2.len() > 1 {
            for &pid in &own_provinces2 {
                let troops = self.provinces.get(&pid).unwrap().troops;
                if troops < 5000 { continue; }

                let allies: Vec<ProvinceId> = pid.connections().into_iter()
                    .filter(|&nid| {
                        self.provinces.get(&nid).map_or(false, |np| {
                            np.owner == Some(wid) && np.troops < 5000
                        })
                    })
                    .collect();

                if let Some(&target) = allies.first() {
                    let moved = troops / 3;
                    let tname = self.provinces.get(&target).unwrap().id.name_ja().to_string();
                    self.provinces.get_mut(&pid).unwrap().troops -= moved;
                    self.provinces.get_mut(&target).unwrap().troops += moved;
                    self.add_message(&format!("  {} 移動: {}", wname, tname));
                    break;
                }
            }
        }
    }

    fn execute_combat_ai(&mut self, from: ProvinceId, to: ProvinceId, attacker: WarlordId) -> String {
        let mut rng = rand::thread_rng();
        let (atk_troops, def_troops, from_name, to_name) = {
            let fp = self.provinces.get(&from).unwrap();
            let tp = self.provinces.get(&to).unwrap();
            (fp.troops, tp.troops, fp.id.name_ja().to_string(), tp.id.name_ja().to_string())
        };

        let atk_eff = atk_troops as f64 * (0.75 + rng.gen::<f64>() * 0.5);
        let def_eff = def_troops as f64 * (0.75 + rng.gen::<f64>() * 0.5);

        if atk_eff > def_eff {
            let atk_loss = (atk_troops as f64 * (0.15 + 0.1 * rng.gen::<f64>())).max(100.0) as u32;
            let def_loss = (def_troops as f64 * (0.4 + 0.2 * rng.gen::<f64>())).max(100.0) as u32;
            let atk_surv = atk_troops.saturating_sub(atk_loss).max(100);
            let def_surv = def_troops.saturating_sub(def_loss);

            if def_surv == 0 {
                let garrison = atk_surv / 3;
                self.provinces.get_mut(&to).unwrap().owner = Some(attacker);
                self.provinces.get_mut(&to).unwrap().troops = garrison.max(100);
                self.provinces.get_mut(&from).unwrap().troops = atk_surv - garrison;
                format!("{}攻撃! {}→{} 占領!", from_name, from_name, to_name)
            } else {
                self.provinces.get_mut(&from).unwrap().troops = atk_surv;
                self.provinces.get_mut(&to).unwrap().troops = def_surv;
                format!("{}→{} 勝利", from_name, to_name)
            }
        } else {
            let atk_loss = (atk_troops as f64 * (0.3 + 0.15 * rng.gen::<f64>())).max(100.0) as u32;
            let def_loss = (def_troops as f64 * (0.1 + 0.1 * rng.gen::<f64>())).max(100.0) as u32;
            self.provinces.get_mut(&from).unwrap().troops = atk_troops.saturating_sub(atk_loss).max(100);
            self.provinces.get_mut(&to).unwrap().troops = def_troops.saturating_sub(def_loss).max(100);
            format!("{}→{} 敗北", from_name, to_name)
        }
    }

    fn check_eliminations(&mut self) {
        for &wid in &WarlordId::all() {
            if wid == WarlordId::CaoCao { continue; }
            if !self.is_alive(wid) {
                if self.warlords.get(&wid).map_or(false, |w| w.alive) {
                    self.warlords.get_mut(&wid).unwrap().alive = false;
                    self.add_message(&format!("{} は滅亡した!", wid.name_ja()));
                }
            }
        }
        if !self.is_alive(WarlordId::CaoCao) {
            self.warlords.get_mut(&WarlordId::CaoCao).unwrap().alive = false;
        }
    }

    fn check_game_over(&mut self) {
        let alive: Vec<WarlordId> = WarlordId::all().iter()
            .filter(|&&wid| self.is_alive(wid))
            .copied()
            .collect();

        if alive.len() <= 1 {
            let winner = alive.first().copied();
            self.mode = GameMode::GameOver { winner };
            if winner == Some(WarlordId::CaoCao) {
                self.add_message("🎉 天下統一! 曹操の勝利!");
            } else if let Some(w) = winner {
                self.add_message(&format!("{} が天下を統一した...", w.name_ja()));
            } else {
                self.add_message("全ての勢力が滅亡した...");
            }
        }
    }
}
