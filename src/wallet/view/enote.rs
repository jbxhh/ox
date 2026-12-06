use crate::wallet::state::EnoteId;

#[derive(Debug, Clone)]
pub struct EnoteView {
    pub id: EnoteId,
    pub account_index: u32,
    pub address_index: u32,
    pub amount: u64,
    pub is_coinbase: bool,
    pub is_spent: bool,
    pub is_unlocked: bool,
    pub height: Option<u32>,
    pub global_output_index: u64,
    pub public_key: String,
}
