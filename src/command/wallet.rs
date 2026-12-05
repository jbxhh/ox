use std::path::Path;
use std::sync::{Arc, Mutex};

use monfluo_oxide::wallet::{Wallet, WalletSyncObserver, WalletSyncState};
use tracing::info;

pub mod create;
pub mod delete;
pub mod execute;
pub mod list;
pub mod open;
pub mod print;
pub mod session;
pub mod start;

#[derive(Clone, Default)]
pub struct MonfluoObserver(Arc<Mutex<Option<WalletSyncState>>>);

impl MonfluoObserver {
    pub fn take_outcome(&self) -> Option<WalletSyncState> {
        self.0
            .lock()
            .expect("Failed to lock wallet sync state")
            .take()
    }
}

impl WalletSyncObserver for MonfluoObserver {
    fn observe(&mut self, state: WalletSyncState) {
        info!("Wallet state: {state:?}");
        *self.0.lock().expect("Failed to lock wallet sync state") = Some(state);
    }
}

pub async fn resolve_wallet_id(monfluo_directory: &Path, name: &str, id: Option<&str>) -> Result<String, String> {
    let wallets = Wallet::list(monfluo_directory)
        .await
        .map_err(|e| format!("Failed to list wallets: {e}"))?;
    if let Some(id) = id {
        let Some(wallet) = wallets.iter().find(|wallet| wallet.id == id) else {
            return Err(format!("No wallet with id '{id}'"));
        };
        if wallet.name != name {
            return Err(format!("Wallet '{id}' is named '{}', not '{name}'", wallet.name));
        }
        return Ok(id.to_owned());
    }
    let matching_wallets = wallets
        .iter()
        .filter(|wallet| wallet.name == name)
        .collect::<Vec<_>>();
    match matching_wallets.as_slice() {
        [] => Err(format!("No wallet named '{name}'")),
        [wallet] => Ok(wallet.id.clone()),
        _ => Err(format!("Multiple wallets named '{name}', pass --id to select one")),
    }
}
