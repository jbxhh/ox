use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use monfluo_oxide::{monero_wallet::address::SubaddressIndex, util::HexFormatted};

use crate::command::wallet::resolve_wallet_id;

pub async fn run(monfluo_directory: PathBuf, name: String, id: Option<String>, password: String) {
    let id = match resolve_wallet_id(&monfluo_directory, &name, id.as_deref()).await {
        Ok(id) => id,
        Err(e) => {
            println!("{e}");
            return;
        }
    };
    match monfluo_oxide::wallet::Wallet::open(monfluo_directory, &id, &password).await {
        Ok(wallet) => {
            println!("Wallet id: {}", wallet.id());
            println!("Wallet name: {}", wallet.name());
            println!("Private spend key: {}", HexFormatted::borrowed(&*wallet.spend_key()));
            println!("Private view key: {}", HexFormatted::borrowed(&*wallet.view_key()));
            println!("First address: {}", wallet.address(None));
            println!("Second address: {}", wallet.address(SubaddressIndex::new(0, 1)));
            let wallet_view = wallet.wallet_view().await;
            println!("Current height: {:?}", wallet_view.current_height);
            let used_addresses = wallet_view
                .enotes
                .iter()
                .map(|enote| (enote.account_index, enote.address_index))
                .collect::<HashSet<_>>();
            let mut address_amounts: HashMap<(u32, u32), u64> = HashMap::new();
            for enote in wallet_view.enotes.iter().filter(|enote| !enote.is_spent) {
                *address_amounts
                    .entry((enote.account_index, enote.address_index))
                    .or_default() += enote.amount;
            }
            println!(">>>>>>>>>> Accounts >>>>>>>>>>");
            for account_view in wallet_view.accounts {
                println!("Account #{}", account_view.account_index);
                let last_used_address = account_view
                    .addresses
                    .iter()
                    .enumerate()
                    .rfind(|(_index, address)| used_addresses.contains(&(address.account_index, address.address_index)))
                    .map(|(index, _address)| index)
                    .unwrap_or(0);
                for address_view in account_view
                    .addresses
                    .into_iter()
                    .take(last_used_address + 1)
                {
                    println!("Address #{}.{}: {}", address_view.account_index, address_view.address_index, address_view.value);
                    let key = (address_view.account_index, address_view.address_index);
                    println!("Used: {}, amount: {}", used_addresses.contains(&key), monfluo_oxide::util::atomic_units_to_big_decimal(address_amounts.get(&key).copied().unwrap_or_default()));
                }
            }
            println!("<<<<<<<<<<");

            println!("Transactions\n");
            for transaction in wallet_view.transactions {
                println!("Transaction hash: {}", HexFormatted::borrowed(&transaction.transaction_hash));
                println!("Transaction fee: {}", monfluo_oxide::util::atomic_units_to_big_decimal(transaction.fee));
                println!(
                    "Transaction time: {}",
                    chrono::DateTime::from_timestamp_secs(transaction.timestamp as i64)
                        .expect("Failed to convert transaction timestamp")
                        .with_timezone(&chrono::Local)
                );
                println!("Inputs size: {}", transaction.inputs.len());
                for input in transaction.inputs {
                    println!("{} XMR to {}", monfluo_oxide::util::atomic_units_to_big_decimal(input.amount), input.address);
                }
                println!("Spends size: {}", transaction.spends.len());
                for output in transaction.spends {
                    println!("{} XMR", monfluo_oxide::util::atomic_units_to_big_decimal(output.amount));
                }
                println!();
            }
        }
        Err(e) => println!("Failed to open wallet: {e}"),
    }
}
