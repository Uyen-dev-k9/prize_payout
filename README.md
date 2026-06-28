# prize_payout

## Project Title
prize_payout

## Project Description
`prize_payout` is a Soroban smart contract that manages tournament prize pools for competitive gaming events. Today, esports organizers, hackathon hosts, and small tournament runners rely on centralized payment processors or trust-based IOUs to distribute winnings, which is slow, opaque, and exposes winners to fraud. `prize_payout` solves this by letting an organizer open an on-chain pool, letting sponsors top it up, and letting winners independently claim a transparent, predefined share once results are final — all with cryptographic authorization, no custodial intermediary, and no off-chain bookkeeping.

## Project Vision
To become a foundational primitive for fair, on-chain prize distribution in competitive gaming. The long-term vision is a composable building block that any tournament platform (esports leagues, hackathons, fantasy leagues, university competitions) can plug into, so that "where do winners get paid?" stops being a trust problem and becomes a verifiable on-chain fact.

## Key Features
- **Open a pool** (`open_pool`) — the organizer seeds a prize pool with an initial amount and is recorded as its owner.
- **Sponsor a pool** (`add_sponsor`) — anyone can top up an open pool; each contribution increases the total prize and the sponsor count.
- **Declare winners & tiers** (`declare_winners`) — the organizer sets a list of winners and a basis-point split that must sum to exactly 10000 bps (100%).
- **Claim a share** (`claim_prize`) — each declared winner authorizes the call once and receives their tier share, computed on-chain from `total_prize * tier_bps / 10000`. Double-claim is rejected.
- **View helpers** (`pool_size`, `has_claimed`) — read-only functions to inspect pool state and a winner's claim status.
- **Explicit authorization** — every state-changing function calls `require_auth()` on the relevant party (organizer, sponsor, or winner).

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** gaming dApp — see `contracts/prize_payout/src/lib.rs` for the full prize_payout business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** `CDOHD3URCCGZSDB5PYOQY6S6CCATER7JZCQZDGSKFXXZOFIE3DN4CJFQ`
- **Explorer template:** `https://stellar.expert/explorer/testnet/tx/92a356fe49a2cb45d23b30a146f47079c4fe3cb6341d772b817e3d3a53a13d64`

## Future Scope
- **Native asset payouts** — wire the contract to a Stellar asset (XLM or a custom game token) so `claim_prize` triggers a real on-chain transfer instead of returning a number.
- **Multi-organizer pools** — support shared organizer keys or a multisig threshold for declaring winners, useful for leagues with co-organizers.
- **Time-bounded pools** — add an `end_time` so pools auto-close and revert sponsor contributions if the organizer never declares winners.
- **Per-tier metadata** — let `tier_bps` carry a label (e.g. `1st`, `2nd`, `3rd-4th`) and store it alongside the winner for richer off-chain indexing.
- **Frontend integration** — build a small web UI (Freighter + StellarSdk) so organizers can create pools and winners can claim with one click.
- **Indexer & analytics** — a read-side indexer that surfaces total prize volume, top sponsors, and tournament history per organizer.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `prize_payout` (gaming)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
