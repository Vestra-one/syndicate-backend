//! Rent reclaim: `close_seat` and `close_match`.
//!
//! A finished match used to leave its match account and vault on chain for good, so every
//! table cost its creator rent that never came back. These tests pin the rules for getting
//! it back without ever stranding a player's funds: a match closes only when every seat has
//! been collected and the vault is empty, and the rent returns to whoever paid it.

mod common;

use common::{vault_pda, MatchConfig, MatchHarness, SeatPayout};
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::Signer;

const SETTLED: u8 = 3;
const PRICE_WAD: u128 = 1_000_000_000_000_000_000;

fn commitment(seed: u8) -> [u8; 32] {
    [seed; 32]
}

/// Create, fill, lock, seal, go live and settle a two-seat match: seat 0 takes the pot,
/// seat 1 gets nothing.
fn settled(entry_fee: u64) -> MatchHarness {
    let cfg = MatchConfig {
        num_players: 2,
        max_players: 2,
        min_players: 2,
        entry_fee,
        ..Default::default()
    };
    let mut h = MatchHarness::bare(cfg);
    h.create_match();
    h.deposit_all();
    h.lock_match(&[0, 1]);
    let tlt = h.valid_timelock_target();
    for s in [0usize, 1] {
        h.register_prediction_commitment(s, commitment(s as u8 + 1), tlt)
            .expect("seal");
    }
    let m = h.match_account();
    h.set_clock(m.seal_deadline_ts + 1);
    h.begin_live().expect("begin_live");
    let payouts = vec![
        SeatPayout { engine_seat: 0, amount: 200 },
        SeatPayout { engine_seat: 1, amount: 0 },
    ];
    h.submit_settlement(0, payouts, PRICE_WAD)
        .expect("submit_settlement");
    assert_eq!(h.match_account().status, SETTLED);
    h
}

fn lamports(h: &MatchHarness, key: &Pubkey) -> u64 {
    h.svm.get_account(key).map(|a| a.lamports).unwrap_or(0)
}

#[test]
fn seats_are_counted_as_they_open_and_close() {
    let mut h = settled(0);
    let m = h.match_account();
    assert!(m.seats_tracked);
    assert_eq!(m.seats_open, 2);
    h.claim(0).expect("claim winner");
    assert_eq!(h.match_account().seats_open, 1);
    h.claim(1).expect("claim loser");
    assert_eq!(h.match_account().seats_open, 0);
}

#[test]
fn close_returns_match_and_vault_rent_to_the_creator() {
    let mut h = settled(2);
    let creator = h.match_account().authority;
    let treasury = h.new_treasury_token();
    h.claim(0).expect("claim winner");
    h.claim(1).expect("claim loser");

    let (vault, _) = vault_pda(&h.match_key);
    let rent = lamports(&h, &h.match_key) + lamports(&h, &vault);
    assert!(rent > 0);
    let before = lamports(&h, &creator);
    let admin_pays_fee = creator == h.admin.pubkey();

    // Fees were never withdrawn: the close sends them to the treasury on its way out.
    h.close_match(&creator, &treasury).expect("close_match");

    assert_eq!(h.token_balance(&treasury), 4, "uncollected fees reach the treasury");
    assert!(h.svm.get_account(&h.match_key).map_or(true, |a| a.lamports == 0));
    assert!(h.svm.get_account(&vault).map_or(true, |a| a.lamports == 0));
    let gained = lamports(&h, &creator) as i128 - before as i128;
    if admin_pays_fee {
        assert!(gained > rent as i128 - 100_000, "creator gets the rent, less the tx fee");
    } else {
        assert_eq!(gained, rent as i128, "creator gets exactly the rent back");
    }
}

#[test]
fn close_is_refused_while_a_seat_is_open() {
    let mut h = settled(0);
    let creator = h.match_account().authority;
    let treasury = h.new_treasury_token();
    h.claim(0).expect("claim winner");
    // Seat 1 is owed nothing, so the vault is already empty, but its seat is still open.
    assert_eq!(h.vault_balance(), 0);
    let err = h.close_match(&creator, &treasury).unwrap_err();
    assert!(err.contains("SeatsStillOpen"), "{err}");
}

#[test]
fn close_is_refused_while_a_payout_is_uncollected() {
    let mut h = settled(0);
    let creator = h.match_account().authority;
    let treasury = h.new_treasury_token();
    h.claim(1).expect("claim loser");
    assert!(h.close_match(&creator, &treasury).is_err());
    assert_eq!(h.vault_balance(), 200, "the winner's payout is untouched");
    h.claim(0).expect("winner can still claim");
}

#[test]
fn close_seat_tidies_a_zero_payout_seat_but_never_an_owed_one() {
    let mut h = settled(0);
    let creator = h.match_account().authority;
    let treasury = h.new_treasury_token();

    // The winner is owed 200: nobody else may close that seat.
    let err = h.close_seat(0).unwrap_err();
    assert!(err.contains("SeatStillOwed"), "{err}");

    // The loser is owed nothing: anyone may close it, and the rent goes to the loser.
    let loser = h.players[1].pubkey();
    let before = lamports(&h, &loser);
    h.close_seat(1).expect("close_seat loser");
    assert!(lamports(&h, &loser) > before, "seat rent returns to its player");
    assert!(h.claim(1).is_err(), "a closed seat cannot be claimed");

    h.claim(0).expect("claim winner");
    h.close_match(&creator, &treasury).expect("close_match");
}

#[test]
fn close_is_refused_before_the_match_finishes() {
    let cfg = MatchConfig { num_players: 2, ..Default::default() };
    let mut h = MatchHarness::bare(cfg);
    h.create_match();
    h.deposit_all();
    let creator = h.match_account().authority;
    let treasury = h.new_treasury_token();
    let err = h.close_match(&creator, &treasury).unwrap_err();
    assert!(err.contains("MatchNotFinished"), "{err}");
}

#[test]
fn rent_cannot_be_redirected_and_fees_cannot_be_diverted() {
    let mut h = settled(2);
    let creator = h.match_account().authority;
    let treasury = h.new_treasury_token();
    h.claim(0).expect("claim winner");
    h.claim(1).expect("claim loser");

    // Rent to someone other than the creator.
    let thief = h.players[1].pubkey();
    assert!(h.close_match(&thief, &treasury).is_err());
    // Fees to a token account the treasury admin does not own.
    let not_treasury = h.player_tokens[1];
    assert!(h.close_match(&creator, &not_treasury).is_err());

    h.close_match(&creator, &treasury).expect("the honest close still works");
}

#[test]
fn voided_match_closes_after_every_refund() {
    let cfg = MatchConfig {
        num_players: 3,
        fill_deadline_ts: 2_000_000_000,
        ..Default::default()
    };
    let mut h = MatchHarness::bare(cfg);
    h.create_match();
    h.deposit_all();
    let creator = h.match_account().authority;
    let treasury = h.new_treasury_token();
    h.set_clock(cfg.fill_deadline_ts + 1);
    h.void_before_start().expect("void");

    h.refund(0).expect("refund");
    h.refund(1).expect("refund");
    assert!(h.close_match(&creator, &treasury).is_err(), "one refund outstanding");
    h.refund(2).expect("refund");
    h.svm.expire_blockhash(); // the retry is otherwise byte-identical to the refused close
    h.close_match(&creator, &treasury).expect("close_match");
}
