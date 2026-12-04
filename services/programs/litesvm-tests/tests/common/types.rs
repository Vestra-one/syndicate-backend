//! Wire-compatible instruction arg types (mirror Anchor v2 layouts in the on-chain program).

use borsh::{BorshDeserialize, BorshSerialize};
use solana_sdk::pubkey::Pubkey;

pub const DEFAULT_TAG_CHECK_FOLD: u8 = 0;

#[derive(BorshSerialize, BorshDeserialize, Clone)]
pub struct ProtocolRoles {
    pub protocol_admin: Pubkey,
    pub settlement_admin: Pubkey,
    pub emergency_void_admin: Pubkey,
    pub pause_admin: Pubkey,
    pub config_admin: Pubkey,
    pub fee_admin: Pubkey,
    pub treasury_admin: Pubkey,
    pub upgrade_authority: Pubkey,
    pub price_signer: [u8; 20],
}

#[derive(BorshSerialize, BorshDeserialize, Clone)]
pub struct MatchBounds {
    pub buy_in_min: u64,
    pub buy_in_max: u64,
    pub fill_window_min_sec: u64,
    pub fill_window_max_sec: u64,
    pub total_betting_duration_min_sec: u64,
    pub total_betting_duration_max_sec: u64,
}

/// v2 CreateParams (171 bytes Borsh).
#[derive(BorshSerialize, BorshDeserialize, Clone)]
pub struct CreateParams {
    pub match_id: u64,
    pub buy_in: u64,
    pub entry_fee: u64,
    pub rake_bps: u32,
    pub rake_cap: u64,
    pub min_players: u8,
    pub max_players: u8,
    pub is_private: bool,
    pub room_commitment: [u8; 32],
    pub config_hash: [u8; 32],
    pub price_token: [u8; 20],
    pub total_betting_duration_sec: u64,
    pub seal_window_sec: u64,
    pub begin_live_window_sec: u64,
    pub fill_window_sec: u64,
    pub max_oracle_confidence: u64,
    pub oracle_exponent: i32,
}

#[derive(BorshSerialize, BorshDeserialize, Clone)]
pub struct RegisterPredictionCommitmentArgs {
    pub commitment: [u8; 32],
    pub timelock_target: u64,
}

#[derive(BorshSerialize, BorshDeserialize, Clone)]
pub struct SignedPriceDto {
    pub token: [u8; 20],
    pub price_in_wad: [u8; 32],
    pub timestamp_ms: u64,
    pub v: u8,
    pub r: [u8; 32],
    pub s: [u8; 32],
}

#[derive(BorshSerialize, BorshDeserialize, Clone)]
pub struct SeatPayout {
    pub engine_seat: u8,
    pub amount: u64,
}

#[derive(BorshSerialize, BorshDeserialize, Clone)]
pub struct SettleArgs {
    pub signed_price: SignedPriceDto,
    pub rake_collected: u64,
    pub payouts: Vec<SeatPayout>,
}

/// Borsh mirror of the on-chain v2 `MatchAccount` (state.rs), field order identical, used
/// to decode account data after stripping the 8-byte Anchor discriminator.
#[derive(BorshSerialize, BorshDeserialize, Clone)]
pub struct MatchAccountData {
    pub authority: Pubkey,
    pub mint: Pubkey,
    pub vault: Pubkey,
    pub match_id: u64,
    pub buy_in: u64,
    pub status: u8,
    pub config_hash: [u8; 32],
    pub price_token: [u8; 20],
    pub is_private: bool,
    pub room_commitment: [u8; 32],
    pub fill_deadline_ts: u64,
    pub lock_ts: u64,
    pub seal_deadline_ts: u64,
    pub live_start_ts: u64,
    pub scheduled_end_ts: u64,
    pub total_betting_duration_sec: u64,
    pub seal_window_sec: u64,
    pub begin_live_window_sec: u64,
    pub max_oracle_confidence: u64,
    pub oracle_exponent: i32,
    pub signed_price_hash: [u8; 32],
    pub signed_price_timestamp_ms: u64,
    pub entry_fee: u64,
    pub rake_bps: u32,
    pub rake_cap: u64,
    pub min_players: u8,
    pub max_players: u8,
    pub candidate_count: u8,
    pub confirmed_count: u8,
    pub sealed_count: u8,
    pub total_deposited: u64,
    pub total_fees: u64,
    pub settled_payout: u64,
    pub button_seed: [u8; 32],
    pub button: u8,
    pub button_set: bool,
    pub vault_bump: u8,
    pub bump: u8,
    pub fees_withdrawn: bool,
    pub void_kind: u8,
    pub seats_open: u8,
    pub seats_tracked: bool,
    pub reserved: [u8; 30],
}

/// Borsh mirror of the on-chain v2 `SeatAccount` (state.rs) for decoding seat data.
#[derive(BorshSerialize, BorshDeserialize, Clone)]
pub struct SeatAccountData {
    pub match_key: Pubkey,
    pub player: Pubkey,
    pub deposit: u64,
    pub entry_fee_paid: u64,
    pub payout: u64,
    pub claimed: bool,
    pub bump: u8,
    pub room_commitment: [u8; 32],
    pub confirmed: bool,
    pub engine_seat: u8,
    pub prediction_commitment: [u8; 32],
    pub timelock_target: u64,
    pub commitment_set: bool,
    pub reserved: [u8; 8],
}
