# Pixel Tavern Heroes ⚔️

An on-chain daily-quest RPG built on **Stellar (Soroban)** for
**Stellar Hacks: Full Orbit**.

Register a hero bound to your Stellar address, then once per UTC day roll a
d20 against a monster — from a humble Slime to the Pixel Dragon. Wins grant
XP and gold, consecutive days build a streak bonus, and every level adds +1
to your future rolls. The leaderboard lives entirely in contract storage.

**Live on Stellar testnet:**
- Contract: `CCRJWLE3NPUAYSOH4RXPR74HXLPFKXQHHZE3KKUU6CBHP6MUWEAZJ5M3`
- Explorer: https://stellar.expert/explorer/testnet/contract/CCRJWLE3NPUAYSOH4RXPR74HXLPFKXQHHZE3KKUU6CBHP6MUWEAZJ5M3
- Demo transactions (register + first quest) are in `deployment.json`.

## Who is it for?

Anyone with a Stellar wallet who wants a 30-second daily on-chain ritual.
It shows how Soroban handles game state, auth, events and pseudo-randomness
(`env.prng()`) in one small, readable contract — a starting point for
on-chain games on Stellar.

## How it works

| Function | Description |
|---|---|
| `register(player, name)` | Create your hero (one per address, `require_auth`) |
| `daily_quest(player)` | Fight today's monster; one quest per UTC day |
| `get_hero(player)` | Read a hero's stats |
| `leaderboard()` | All heroes ranked by XP |
| `hero_count()` | Number of registered heroes |

Monsters: Slime (power 6) → Goblin → Skeleton → Orc → Dark Knight → Hydra →
Pixel Dragon (power 18, 100 XP). Win if `roll + (level - 1) >= power`.
Losing still grants 4 consolation XP. Gold = half the XP reward + streak.

## How to run

Prerequisites: Rust 1.84+, Stellar CLI, Node 20+.

```sh
# 1. Build + test the contract
rustup target add wasm32v1-none
cargo test -p pixel-tavern
stellar contract build --package pixel-tavern

# 2. Play against the live testnet contract (free testnet XLM via Friendbot)
stellar keys generate me --fund --network testnet
stellar contract invoke --id CCRJWLE3NPUAYSOH4RXPR74HXLPFKXQHHZE3KKUU6CBHP6MUWEAZJ5M3 \
  --source-account me --network testnet -- register \
  --player $(stellar keys address me) --name YourHeroName
stellar contract invoke --id CCRJWLE3NPUAYSOH4RXPR74HXLPFKXQHHZE3KKUU6CBHP6MUWEAZJ5M3 \
  --source-account me --network testnet -- daily_quest \
  --player $(stellar keys address me)
stellar contract invoke --id CCRJWLE3NPUAYSOH4RXPR74HXLPFKXQHHZE3KKUU6CBHP6MUWEAZJ5M3 \
  --source-account me --network testnet -- leaderboard

# 3. Frontend (static page, reads the leaderboard live from testnet RPC;
#    writes via Freighter/Varial wallet)
npx serve frontend   # or any static file server

# 4. Redeploy your own instance (testnet, zero cost)
npm install
node scripts/deploy.mjs   # expects a funded testnet secret in ../.keys/secret.txt
```

## Project layout

```
contracts/pixel-tavern/   Soroban contract (Rust) + unit tests
frontend/index.html       Static pixel-style UI (Stellar SDK, testnet RPC)
scripts/deploy.mjs        Deploy + demo flow (upload, create, register, quest)
deployment.json           Live contract ID and demo transaction hashes
```

## Honest status

Working end-to-end on testnet: deployment, registration, daily quest and
leaderboard were all verified with real transactions (see
`deployment.json`). Known simplifications: randomness uses Soroban's
built-in PRNG (fine for a casual game, not for wagering), gold/XP are
in-contract points rather than a token, and the leaderboard sorts in
contract code, which suits small player counts.

Built during Stellar Hacks: Full Orbit (Dec 2026). Testnet only — no real
funds involved.
