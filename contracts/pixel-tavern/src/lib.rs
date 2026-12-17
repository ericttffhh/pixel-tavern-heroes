#![no_std]
//! Pixel Tavern Heroes — an on-chain daily-quest RPG on Stellar (Soroban).
//!
//! Players register a hero bound to their Stellar address, then once per UTC
//! day roll a d20 against a monster. Wins grant XP and gold, consecutive
//! days build a streak bonus, and levels add to future rolls. All state
//! lives in contract storage; the leaderboard is a pure read.

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, Address, Env, String, Vec,
};

const SECONDS_PER_DAY: u64 = 86_400;
const XP_PER_LEVEL: u32 = 100;
const CONSOLATION_XP: u32 = 4;

/// Monster table: (name, power to beat, XP reward). Gold is half the XP.
const MONSTERS: [(&str, u32, u32); 7] = [
    ("Slime", 6, 10),
    ("Goblin", 8, 15),
    ("Skeleton", 10, 20),
    ("Orc", 12, 30),
    ("Dark Knight", 14, 40),
    ("Hydra", 16, 60),
    ("Pixel Dragon", 18, 100),
];

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct Hero {
    pub name: String,
    pub xp: u32,
    pub gold: u32,
    pub level: u32,
    pub wins: u32,
    pub losses: u32,
    pub streak: u32,
    pub last_quest_day: u64,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct QuestResult {
    pub monster: String,
    pub roll: u32,
    pub monster_power: u32,
    pub won: bool,
    pub xp_gained: u32,
    pub gold_gained: u32,
    pub hero: Hero,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct LeaderboardEntry {
    pub player: Address,
    pub name: String,
    pub xp: u32,
    pub gold: u32,
    pub level: u32,
    pub wins: u32,
    pub losses: u32,
    pub streak: u32,
}

#[contracttype]
enum DataKey {
    Hero(Address),
    Players,
}

#[contract]
pub struct PixelTavern;

#[contractimpl]
impl PixelTavern {
    /// Register a new hero for `player`. One hero per address.
    pub fn register(env: Env, player: Address, name: String) -> Hero {
        player.require_auth();
        if env.storage().persistent().has(&DataKey::Hero(player.clone())) {
            panic!("hero already registered");
        }
        let hero = Hero {
            name,
            xp: 0,
            gold: 0,
            level: 1,
            wins: 0,
            losses: 0,
            streak: 0,
            last_quest_day: 0,
        };
        env.storage()
            .persistent()
            .set(&DataKey::Hero(player.clone()), &hero);
        let mut players: Vec<Address> = env
            .storage()
            .persistent()
            .get(&DataKey::Players)
            .unwrap_or(Vec::new(&env));
        players.push_back(player.clone());
        env.storage().persistent().set(&DataKey::Players, &players);
        env.events()
            .publish((symbol_short!("register"), player), hero.name.clone());
        hero
    }

    /// Fight today's monster. One quest per hero per UTC day.
    pub fn daily_quest(env: Env, player: Address) -> QuestResult {
        player.require_auth();
        let key = DataKey::Hero(player.clone());
        let mut hero: Hero = env
            .storage()
            .persistent()
            .get(&key)
            .expect("hero not registered");

        let today = env.ledger().timestamp() / SECONDS_PER_DAY;
        if hero.last_quest_day == today {
            panic!("already quested today");
        }
        hero.streak = if hero.last_quest_day + 1 == today {
            hero.streak + 1
        } else {
            1
        };
        hero.last_quest_day = today;

        let prng = env.prng();
        let monster_idx = prng.gen_range::<u64>(0..MONSTERS.len() as u64) as usize;
        let (monster_name, power, xp_reward) = MONSTERS[monster_idx];
        let roll: u32 = prng.gen_range::<u64>(1..=20) as u32;
        // Each level above 1 adds +1 to the roll.
        let won = roll + (hero.level - 1) >= power;

        let (xp_gained, gold_gained) = if won {
            hero.wins += 1;
            (xp_reward, xp_reward / 2 + hero.streak)
        } else {
            hero.losses += 1;
            (CONSOLATION_XP, 0)
        };
        hero.xp += xp_gained;
        hero.gold += gold_gained;
        hero.level = 1 + hero.xp / XP_PER_LEVEL;

        env.storage().persistent().set(&key, &hero);
        env.events().publish(
            (symbol_short!("quest"), player),
            (roll, won, xp_gained, gold_gained),
        );

        QuestResult {
            monster: String::from_str(&env, monster_name),
            roll,
            monster_power: power,
            won,
            xp_gained,
            gold_gained,
            hero,
        }
    }

    /// Read a hero by address, if registered.
    pub fn get_hero(env: Env, player: Address) -> Option<Hero> {
        env.storage().persistent().get(&DataKey::Hero(player))
    }

    /// All heroes ranked by XP (descending).
    pub fn leaderboard(env: Env) -> Vec<LeaderboardEntry> {
        let players: Vec<Address> = env
            .storage()
            .persistent()
            .get(&DataKey::Players)
            .unwrap_or(Vec::new(&env));
        let mut entries: Vec<LeaderboardEntry> = Vec::new(&env);
        for player in players.iter() {
            if let Some(hero) = env
                .storage()
                .persistent()
                .get::<_, Hero>(&DataKey::Hero(player.clone()))
            {
                entries.push_back(LeaderboardEntry {
                    player,
                    name: hero.name,
                    xp: hero.xp,
                    gold: hero.gold,
                    level: hero.level,
                    wins: hero.wins,
                    losses: hero.losses,
                    streak: hero.streak,
                });
            }
        }
        // Insertion sort by XP descending; player counts are small.
        let n = entries.len();
        for i in 1..n {
            let mut j = i;
            while j > 0 && entries.get(j).unwrap().xp > entries.get(j - 1).unwrap().xp {
                let a = entries.get(j).unwrap();
                let b = entries.get(j - 1).unwrap();
                entries.set(j, b);
                entries.set(j - 1, a);
                j -= 1;
            }
        }
        entries
    }

    /// Number of registered heroes.
    pub fn hero_count(env: Env) -> u32 {
        let players: Vec<Address> = env
            .storage()
            .persistent()
            .get(&DataKey::Players)
            .unwrap_or(Vec::new(&env));
        players.len()
    }
}

mod test;
