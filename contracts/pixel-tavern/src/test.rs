#![cfg(test)]

use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    Address, Env, String,
};

fn setup() -> (Env, PixelTavernClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(1_800_000_000); // a fixed UTC day
    let contract_id = env.register(PixelTavern, ());
    let client = PixelTavernClient::new(&env, &contract_id);
    (env, client)
}

#[test]
fn register_and_quest() {
    let (env, client) = setup();
    let player = Address::generate(&env);
    let hero = client.register(&player, &String::from_str(&env, "Ericqw"));
    assert_eq!(hero.level, 1);
    assert_eq!(client.hero_count(), 1);

    let result = client.daily_quest(&player);
    assert!(result.roll >= 1 && result.roll <= 20);
    assert_eq!(result.hero.streak, 1);
    assert_eq!(result.hero.wins + result.hero.losses, 1);
    assert!(result.hero.xp >= CONSOLATION_XP);

    let stored = client.get_hero(&player).unwrap();
    assert_eq!(stored, result.hero);
}

#[test]
#[should_panic(expected = "already quested today")]
fn second_quest_same_day_panics() {
    let (env, client) = setup();
    let player = Address::generate(&env);
    client.register(&player, &String::from_str(&env, "A"));
    client.daily_quest(&player);
    client.daily_quest(&player);
}

#[test]
fn next_day_streak_and_leaderboard() {
    let (env, client) = setup();
    let a = Address::generate(&env);
    let b = Address::generate(&env);
    client.register(&a, &String::from_str(&env, "A"));
    client.register(&b, &String::from_str(&env, "B"));
    client.daily_quest(&a);
    client.daily_quest(&b);

    env.ledger().set_timestamp(1_800_000_000 + SECONDS_PER_DAY);
    let result = client.daily_quest(&a);
    assert_eq!(result.hero.streak, 2);

    let board = client.leaderboard();
    assert_eq!(board.len(), 2);
    assert!(board.get(0).unwrap().xp >= board.get(1).unwrap().xp);
}
