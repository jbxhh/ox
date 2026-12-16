// this module contains structs suitable for wallet frontend (presenting data to the user)

pub mod account;
pub mod address;
pub mod enote;
pub mod seed;
pub mod transaction;

use std::collections::HashMap;

use monero_wallet::{address::SubaddressIndex, transaction::PotentiallyPruned};

use crate::{
    MoneroBytes,
    wallet::{
        TransactionWrapper, Wallet,
        state::{OutgoingPaymentType, WalletOutputWrapper, WalletState},
        view::{
            enote::EnoteView,
            transaction::{TransactionBlockInfoView, TransactionViewInput, TransactionViewSpend, TransactionViewSpendType},
        },
    },
};

#[derive(Debug, Clone)]
pub struct WalletView {
    pub current_height: Option<u32>,
    pub restore_height: Option<u32>,
    pub adjusted_restore_height: Option<u32>,
    pub accounts: Vec<account::AccountView>,
    pub enotes: Vec<enote::EnoteView>,
    pub transactions: Vec<transaction::TransactionView>,
}

pub(crate) fn wallet_view(state: &WalletState, wallet: &Wallet) -> WalletView {
    let restore_height = wallet.restore_height().or(state.effective_restore_height);
    WalletView {
        current_height: state.current_height(),
        restore_height,
        adjusted_restore_height: adjusted_restore_height(state).or(restore_height),
        accounts: accounts_view(state, wallet),
        enotes: enote_views(state),
        transactions: transaction_views(state, wallet),
    }
}

// the height of the earliest output the wallet still holds, which is how far back a restore has to scan
fn adjusted_restore_height(state: &WalletState) -> Option<u32> {
    state
        .outputs
        .values()
        .filter(|output| {
            !state
                .cache
                .key_image_to_spend_transaction_input
                .contains_key(&output.cached_key_image)
        })
        .filter_map(|output| {
            state.transactions[&output.inner.transaction()]
                .block_info
                .map(|block_info| block_info.block.height)
        })
        .min()
}

fn accounts_view(state: &WalletState, wallet: &Wallet) -> Vec<account::AccountView> {
    let last_address_index = (state.account_addresses().addresses().len() - 1) as u32;
    (0..=last_address_index)
        .map(|account_index| account_view(state, wallet, account_index))
        .collect()
}

fn account_view(state: &WalletState, wallet: &Wallet, account_index: u32) -> account::AccountView {
    let last_address_index = state
        .account_addresses()
        .addresses()
        .get(account_index as usize)
        .copied();
    account::AccountView {
        account_index,
        addresses: last_address_index
            .map(|last_address_index| {
                (0..=last_address_index)
                    .map(|address_index| address_view(wallet, account_index, address_index))
                    .collect()
            })
            .unwrap_or_default(),
    }
}

fn address_view(wallet: &Wallet, account_index: u32, address_index: u32) -> address::AddressView {
    address::AddressView {
        account_index,
        address_index,
        value: wallet
            .address(SubaddressIndex::new(account_index, address_index))
            .to_string(),
    }
}

fn enote_views(state: &WalletState) -> Vec<enote::EnoteView> {
    let current_height = state.current_height();
    let current_timestamp = crate::current_timestamp();
    let mut enotes = state
        .outputs
        .values()
        .map(|output| enote_view(state, output, current_height, current_timestamp))
        .collect::<Vec<_>>();
    enotes.sort_by_key(|enote| {
        let height = state.transactions[&enote.id.transaction_hash]
            .block_info
            .map(|block_info| block_info.block.height);
        (height.unwrap_or(u32::MAX), enote.id.transaction_hash, enote.id.output_index)
    });
    enotes
}

fn enote_view(state: &WalletState, output: &WalletOutputWrapper, current_height: Option<u32>, current_timestamp: u64) -> EnoteView {
    let transaction_hash = output.inner.transaction();
    let block_height = state.transactions[&transaction_hash]
        .block_info
        .map(|block_info| block_info.block.height);
    let required_confirmations = state.required_confirmations(&transaction_hash);
    let is_spent = state
        .cache
        .key_image_to_spend_transaction_input
        .contains_key(&output.cached_key_image);
    let is_unlocked = block_height
        .zip(current_height)
        .is_some_and(|(block_height, current_height)| !output.is_locked(block_height, current_height, current_timestamp, required_confirmations));
    let (account_index, address_index) = output
        .inner
        .subaddress()
        .map_or((0, 0), |subaddress| (subaddress.account(), subaddress.address()));
    EnoteView {
        id: output.id(),
        account_index,
        address_index,
        amount: output.inner.commitment().amount,
        is_spent,
        is_unlocked,
        global_output_index: output.inner.index_on_blockchain(),
        public_key: output.inner.key().compress().to_bytes(),
    }
}

fn transaction_views(state: &WalletState, wallet: &Wallet) -> Vec<transaction::TransactionView> {
    let mut raw_transactions = state.transactions.values().collect::<Vec<_>>();
    raw_transactions.sort_by_key(|raw_transaction| (raw_transaction.first_seen_timestamp, raw_transaction.hash));
    transaction_views_of(state, wallet, raw_transactions)
}

pub(crate) fn transaction_view_of<P: PotentiallyPruned>(state: &WalletState, wallet: &Wallet, raw_transaction: &TransactionWrapper<P>) -> transaction::TransactionView {
    transaction_views_of(state, wallet, vec![raw_transaction]).remove(0)
}

fn transaction_views_of<P: PotentiallyPruned>(state: &WalletState, wallet: &Wallet, raw_transactions: Vec<&TransactionWrapper<P>>) -> Vec<transaction::TransactionView> {
    let current_height = state.current_height();

    let mut wallet_inputs = HashMap::<MoneroBytes, Vec<&WalletOutputWrapper>>::new();
    let mut wallet_outputs = HashMap::<MoneroBytes, Vec<&WalletOutputWrapper>>::new();

    for output in state.outputs.values() {
        wallet_inputs
            .entry(output.inner.transaction())
            .or_default()
            .push(output);
    }

    for (key_image, &(transaction_hash, _input_index)) in state.cache.key_image_to_spend_transaction_input.iter() {
        wallet_outputs
            .entry(transaction_hash)
            .or_default()
            .push(&state.cache.key_image_to_output[key_image]);
    }

    raw_transactions
        .into_iter()
        .map(|raw_transaction| {
            let inputs = wallet_inputs
                .get(&raw_transaction.hash)
                .map(Vec::as_slice)
                .unwrap_or_default()
                .iter()
                .map(|wallet_output| TransactionViewInput {
                    address: wallet.address(wallet_output.inner.subaddress()).to_string(),
                    amount: wallet_output.inner.commitment().amount,
                    address_index: wallet_output.inner.subaddress().into(),
                })
                .collect();

            let spent_address_indices = wallet_outputs
                .get(&raw_transaction.hash)
                .map(Vec::as_slice)
                .unwrap_or_default()
                .iter()
                .map(|wallet_output| wallet_output.inner.subaddress().into())
                .collect();

            let spends = raw_transaction
                .outgoing_transfer
                .as_ref()
                .map(|outgoing_transfer| {
                    outgoing_transfer
                        .payments
                        .iter()
                        .map(|outgoing_payment| TransactionViewSpend {
                            address: Some(outgoing_payment.address.clone()),
                            amount: outgoing_payment.amount,
                            r#type: match outgoing_payment.r#type {
                                OutgoingPaymentType::Payment => TransactionViewSpendType::Payment,
                                OutgoingPaymentType::Change => TransactionViewSpendType::Change,
                            },
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_else(|| {
                    wallet_outputs
                        .get(&raw_transaction.hash)
                        .map(Vec::as_slice)
                        .unwrap_or_default()
                        .iter()
                        .map(|wallet_output| TransactionViewSpend {
                            address: None,
                            amount: wallet_output.inner.commitment().amount,
                            r#type: TransactionViewSpendType::Unknown,
                        })
                        .collect()
                });

            let is_coinbase = state.is_coinbase(&raw_transaction.hash);
            transaction::TransactionView {
                transaction_hash: raw_transaction.hash,
                timestamp: raw_transaction
                    .block_info
                    .as_ref()
                    .map_or(raw_transaction.first_seen_timestamp, |block_info| block_info.timestamp),
                fee: raw_transaction.inner.fee(),
                confirmations: raw_transaction
                    .block_info
                    .as_ref()
                    .zip(current_height)
                    .map_or(0, |(block_info, current_height)| current_height.saturating_sub(block_info.block.height - 1)),
                required_confirmations: crate::required_confirmations(is_coinbase),
                is_coinbase,
                block_info: raw_transaction
                    .block_info
                    .map(|block_info| TransactionBlockInfoView {
                        block_height: block_info.block.height,
                        block_hash: block_info.block.hash,
                    }),
                inputs,
                spends,
                spent_address_indices,
                outgoing_view_key: raw_transaction
                    .outgoing_transfer
                    .as_ref()
                    .map(|outgoing_transfer| outgoing_transfer.outgoing_view_key),
            }
        })
        .collect()
}
