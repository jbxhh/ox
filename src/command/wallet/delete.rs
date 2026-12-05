use std::path::PathBuf;

use crate::command::wallet::resolve_wallet_id;

pub async fn run(monfluo_directory: PathBuf, name: String, id: Option<String>) {
    let id = match resolve_wallet_id(&monfluo_directory, &name, id.as_deref()).await {
        Ok(id) => id,
        Err(e) => {
            println!("{e}");
            return;
        }
    };
    match monfluo_oxide::wallet::Wallet::delete(monfluo_directory, &id).await {
        Ok(true) => println!("Wallet '{}' deleted", name),
        Ok(false) => println!("Wallet '{}' does not exist", name),
        Err(e) => println!("Failed to delete wallet '{}': {}", name, e),
    }
}
