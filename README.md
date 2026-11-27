# Satoshi's Table

**A prediction market you play as a poker hand.** Seal a price call nobody can read, bet on
it through three fast rounds while the live market moves, and the closest call takes the pot.

- **Play it now (Solana devnet, free test chips, no wallet needed):** https://app.satoshitable.fun
- **X:** [@SatoshiTableHQ](https://x.com/SatoshiTableHQ)
- **Program (devnet):** `EQsNZV4bBqaXFSSDkYKxuu57eBB9s83ouTjC4imDNvTv`

Built for the Solana *Perps and Prediction Markets* hackathon.

## How a hand works

1. **Sit down.** Two to five players buy in with the same stake. A house table with labelled
   bots is always open; friends-only tables are joined by a six-letter code.
2. **Seal.** Each player predicts where BTC/USD will be when the hand ends (about two minutes
   out). The call is timelock-encrypted to a drand round, so nobody can open it before the
   hand is over: not the other players, not the server.
3. **Bet.** Three betting rounds, poker rules: check, call, raise, fold. The only information
   at the table is the live chart and how the others bet.
4. **Reveal.** At the scheduled end the drand round publishes, every call opens, and the
   closest call among the players still in takes the pot (3% rake, capped).

Most prediction markets are one player against an order book. This is the multiplayer
version: the market is the river card, and reading the other players matters as much as
reading the chart.

## What is on-chain, and what you are trusting

On-chain (the Anchor program in `services/programs`):

- **Custody.** Buy-ins sit in a per-match escrow from deposit until claim.
- **Sealed calls.** A commitment to each sealed prediction is registered before betting starts.
- **Settlement price.** The program accepts a settlement only with a price signed by the
  configured price signer for exactly the scheduled end time.
- **Conservation.** Payouts plus rake must equal what was deposited; nothing can be minted or
  skimmed at settlement.
- **Exits that need nobody's permission.** If a table never starts, or a live hand is not
  settled by its deadline, any player can void it and take a full refund.

Off-chain, and trusted in this version:

- **Who won.** The betting engine and the payout split are computed by the backend and
  submitted to the program, which checks conservation and the signed price but does not
  re-run the hand.
- **The price signer.** One key attests the settlement price.

So the operator cannot take more than the pot or change the settlement price, but in this
version you do trust it to rank the calls honestly. Every hand's sealed calls, bets and
result are published after the reveal so that ranking can be checked by anyone.

## Status

Live on devnet with test chips only. Desktop gets a 3D table; phones and slower machines get
a flat one. House bots are labelled as bots. Not audited; not for real funds.

## Layout

| Path | What |
|---|---|
| `apps/web` | The game client (Vite + React + Three.js) |
| `services/programs` | Solana program (Anchor): custody, seating, seals, settlement, voids |
| `services/game-server` | REST + WebSocket API, lobby, match actors, betting engine |
| `services/chain-worker` | Signs lock / begin-live / settle / void, runs settlement |
| `services/signed-price-server` | Signed price feed (Go) |
| `services/{engine-core,match-engine,shared,chain,store,timelock}` | Libraries |
| `services/e2e` | Lifecycle + fund-theft suite against a running stack |
| `scripts/localnet` | The whole system on one machine, offline |
| `docs/frontend/INTEGRATION.md` | Client protocol (single source, with the IDL beside it) |
| `docs/deployment/DEPLOYMENT.md` | Deploy and operate |

## Run everything locally

```bash
scripts/localnet/up.sh                     # validator + program + Postgres + services
scripts/localnet/e2e.sh                    # backend lifecycle + theft suite
(cd apps/web && npm install && npm run e2e:localnet)   # two browsers play a full hand
scripts/localnet/down.sh
```

`scripts/test-all.sh` runs the unit, contract and lint suites.
