use monero_wallet::address::SubaddressIndex;

use crate::MoneroBytes;

#[derive(Debug, Clone, Copy, Default)]
pub struct AddressIndexView {
    pub account_index: u32,
    pub address_index: u32,
}

impl From<SubaddressIndex> for AddressIndexView {
    fn from(subaddress_index: SubaddressIndex) -> Self {
        Self {
            account_index: subaddress_index.account(),
            address_index: subaddress_index.address(),
        }
    }
}

impl From<Option<SubaddressIndex>> for AddressIndexView {
    fn from(subaddress_index: Option<SubaddressIndex>) -> Self {
        match subaddress_index {
            Some(subaddress_index) => subaddress_index.into(),
            None => Self::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct TransactionBlockInfoView {
    pub block_height: u32,
    pub block_hash: MoneroBytes,
}

#[derive(Debug, Clone)]
pub struct TransactionView {
    pub transaction_hash: MoneroBytes,
    pub timestamp: u64,
    pub fee: u64,
    pub confirmations: u32,
    pub required_confirmations: u32,
    pub is_coinbase: bool,
    pub block_info: Option<TransactionBlockInfoView>,
    pub inputs: Vec<TransactionViewInput>,
    pub spends: Vec<TransactionViewSpend>,
    pub spent_address_indices: Vec<AddressIndexView>,
    pub outgoing_view_key: Option<MoneroBytes>,
}

#[derive(Debug, Clone)]
pub struct TransactionViewInput {
    pub address: String,
    pub amount: u64,
    pub address_index: AddressIndexView,
}

#[derive(Debug, Clone, Copy, Default)]
pub enum TransactionViewSpendType {
    Payment,
    Change,
    #[default]
    Unknown,
}

#[derive(Debug, Clone)]
pub struct TransactionViewSpend {
    pub address: Option<String>,
    pub amount: u64,
    pub r#type: TransactionViewSpendType,
}
