use std::{path::PathBuf, str::FromStr, sync::Arc, time::Duration};

use crate::java::JavaStringHelper;
use jni::{
    Env, EnvUnowned,
    errors::ThrowRuntimeExAndDefault,
    jni_mangle,
    objects::{JClass, JObject, JString},
    sys::jboolean,
};
use monfluo_oxide::transport::MonfluoTransport;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

#[cfg(target_os = "android")]
fn init_certificate_verification(
    env: &mut Env,
    java_context: JObject,
) -> Result<(), jni::errors::Error> {
    rustls_platform_verifier::android::init_with_env(env, java_context)
}

#[cfg(not(target_os = "android"))]
fn init_certificate_verification(
    _env: &mut Env,
    _context: JObject,
) -> Result<(), jni::errors::Error> {
    Ok(())
}

#[jni_mangle("org.monfluo.wallet.lib.Monfluo", "init")]
pub fn init<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    java_context: JObject<'local>,
) {
    env.with_env(|env| init_certificate_verification(env, java_context))
        .resolve::<ThrowRuntimeExAndDefault>();
}

#[jni_mangle("org.monfluo.wallet.lib.Monfluo", "monfluoVersion")]
pub fn monfluo_version<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
) -> JObject<'local> {
    env.with_env(|env| {
        let java_version = create_new_string!(env, monfluo_oxide::VERSION);
        Ok::<JObject<'local>, jni::errors::Error>(java_version.into())
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[jni_mangle("org.monfluo.wallet.lib.Monfluo", "listWallets")]
pub fn list_wallets<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    java_monfluo_directory: JString,
) -> JObject<'local> {
    let cache = crate::java::get_cache();

    env.with_env(|env| {
        crate::RUNTIME.block_on(async {
            let monfluo_directory = PathBuf::from_str(
                &crate::java::JavaStringHelper::from_jstring(env, &java_monfluo_directory)
                    .to_cow_str(),
            )
            .unwrap();
            let wallets = monfluo_oxide::wallet::Wallet::list(monfluo_directory)
                .await
                .expect("Failed to list wallets");
            let java_list = crate::java::new_arraylist(env, cache);
            for wallet in wallets {
                let java_wallet_info = crate::java::new_wallet_info(env, cache, &wallet);
                crate::java::list_add(env, cache, &java_list, &java_wallet_info);
            }
            Ok::<JObject, jni::errors::Error>(java_list)
        })
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[jni_mangle("org.monfluo.wallet.lib.Monfluo", "deleteWallet")]
pub fn delete_wallet<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    java_monfluo_directory: JString,
    java_wallet_id: JString,
) {
    env.with_env(|env| {
        crate::RUNTIME.block_on(async {
            let monfluo_directory = PathBuf::from_str(
                &crate::java::JavaStringHelper::from_jstring(env, &java_monfluo_directory)
                    .to_cow_str(),
            )
            .unwrap();
            let wallet_id = crate::java::JavaStringHelper::from_jstring(env, &java_wallet_id);
            monfluo_oxide::wallet::Wallet::delete(monfluo_directory, &wallet_id.to_cow_str())
                .await
                .expect("Failed to delete wallet");
            Ok::<(), jni::errors::Error>(())
        })
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[jni_mangle("org.monfluo.wallet.lib.Monfluo", "renameWallet")]
pub fn rename_wallet<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    java_monfluo_directory: JString,
    java_wallet_id: JString,
    java_new_wallet_name: JString,
) {
    env.with_env(|env| {
        crate::RUNTIME.block_on(async {
            let monfluo_directory = PathBuf::from_str(
                &crate::java::JavaStringHelper::from_jstring(env, &java_monfluo_directory)
                    .to_cow_str(),
            )
            .unwrap();
            let wallet_id = crate::java::JavaStringHelper::from_jstring(env, &java_wallet_id);
            let new_wallet_name =
                crate::java::JavaStringHelper::from_jstring(env, &java_new_wallet_name);
            monfluo_oxide::wallet::Wallet::rename(
                monfluo_directory,
                &wallet_id.to_cow_str(),
                &new_wallet_name.to_cow_str(),
            )
            .await
            .expect("Failed to rename wallet");
            Ok::<(), jni::errors::Error>(())
        })
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[jni_mangle("org.monfluo.wallet.lib.Monfluo", "createWallet")]
pub fn create_wallet<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    java_monfluo_directory: JString,
    java_network: JObject<'local>,
    java_name: JString,
    java_password: JString,
    java_seed_language: JObject<'local>,
    java_seed_offset: JString<'local>,
) -> JString<'local> {
    let cache = crate::java::get_cache();

    env.with_env(|env| {
        crate::RUNTIME.block_on(async {
            let monfluo_directory = PathBuf::from_str(
                &crate::java::JavaStringHelper::from_jstring(env, &java_monfluo_directory)
                    .to_cow_str(),
            )
            .unwrap();
            let network = crate::java::from_java_network(env, cache, &java_network);
            let wallet_name = crate::java::JavaStringHelper::from_jstring(env, &java_name);
            let password = crate::java::JavaStringHelper::from_jstring(env, &java_password);
            let seed_offset =
                crate::java::JavaStringHelper::from_nullable_jstring(env, &java_seed_offset);

            let seed_type = crate::java::from_java_seed_language(env, cache, &java_seed_language);
            let (seed, birthday) = match seed_type {
                monfluo_oxide::monero_wallet_util::seed::SeedType::Original(language) => {
                    let seed = monfluo_oxide::monero_wallet_util::seed::Seed::Original(
                        monfluo_oxide::generate_seed(language).await,
                    );
                    let birthday = monfluo_oxide::current_timestamp();
                    (seed, birthday)
                }
                monfluo_oxide::monero_wallet_util::seed::SeedType::Polyseed(language) => {
                    let polyseed = monfluo_oxide::generate_polyseed(language).await;
                    let birthday = polyseed.birthday() * 1000;
                    let seed = monfluo_oxide::monero_wallet_util::seed::Seed::Polyseed(polyseed);
                    (seed, birthday)
                }
            };

            let wallet_id = monfluo_oxide::wallet::Wallet::create(
                monfluo_directory,
                network,
                &wallet_name.to_cow_str(),
                &password.to_cow_str(),
                seed,
                seed_offset
                    .as_ref()
                    .map(JavaStringHelper::to_cow_str)
                    .as_deref(),
                None,
                birthday,
            )
            .await
            .expect("Failed to create wallet");

            let java_wallet_id = create_new_string!(env, wallet_id);
            Ok::<JString, jni::errors::Error>(java_wallet_id)
        })
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[jni_mangle("org.monfluo.wallet.lib.Monfluo", "restoreWallet")]
pub fn restore_wallet<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    java_monfluo_directory: JString,
    java_network: JObject<'local>,
    java_name: JString,
    java_password: JString,
    java_seed: JObject<'local>,
    java_seed_offset: JString,
    java_height: JObject<'local>,
) -> JString<'local> {
    let cache = crate::java::get_cache();

    env.with_env(|env| {
        crate::RUNTIME.block_on(async {
            let monfluo_directory = PathBuf::from_str(
                &crate::java::JavaStringHelper::from_jstring(env, &java_monfluo_directory)
                    .to_cow_str(),
            )
            .unwrap();
            let network = crate::java::from_java_network(env, cache, &java_network);
            let wallet_name = crate::java::JavaStringHelper::from_jstring(env, &java_name);
            let password = crate::java::JavaStringHelper::from_jstring(env, &java_password);

            let seed = crate::java::from_java_seed(env, cache, &java_seed);
            let seed_offset = JavaStringHelper::from_nullable_jstring(env, &java_seed_offset);
            let height = crate::java::from_java_number_int_value(env, cache, &java_height)
                .and_then(|height| u32::try_from(height).ok());
            let (restore_height, birthday) = match &seed {
                monfluo_oxide::monero_wallet_util::seed::Seed::Original(_) => {
                    (Some(height.unwrap_or(0)), 0)
                }
                monfluo_oxide::monero_wallet_util::seed::Seed::Polyseed(polyseed) => {
                    (height, polyseed.birthday() * 1000)
                }
            };

            let wallet_id = monfluo_oxide::wallet::Wallet::create(
                monfluo_directory,
                network,
                &wallet_name.to_cow_str(),
                &password.to_cow_str(),
                seed,
                seed_offset
                    .as_ref()
                    .map(JavaStringHelper::to_cow_str)
                    .as_deref(),
                restore_height,
                birthday,
            )
            .await
            .expect("Failed to restore wallet");

            let java_wallet_id = create_new_string!(env, wallet_id);
            Ok::<JString, jni::errors::Error>(java_wallet_id)
        })
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[jni_mangle("org.monfluo.wallet.lib.Monfluo", "openWallet")]
pub fn open_wallet<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    java_monfluo_directory: JString,
    java_wallet_id: JString,
    java_password: JString,
) -> JObject<'local> {
    let cache = crate::java::get_cache();

    env.with_env(|env| {
        crate::RUNTIME.block_on(async {
            let monfluo_directory = PathBuf::from_str(
                &crate::java::JavaStringHelper::from_jstring(env, &java_monfluo_directory)
                    .to_cow_str(),
            )
            .expect("Failed to convert java monfluo directory to PathBuf");
            let wallet_id = crate::java::JavaStringHelper::from_jstring(env, &java_wallet_id);
            let password = crate::java::JavaStringHelper::from_jstring(env, &java_password);

            let wallet = monfluo_oxide::wallet::Wallet::open(
                monfluo_directory,
                &wallet_id.to_cow_str(),
                &password.to_cow_str(),
            )
            .await
            .expect("Failed to open wallet");
            let wallet_handle = crate::bridge::into_java_handle(Arc::new(wallet));
            let java_wallet = crate::java::new_wallet(env, cache, wallet_handle);

            Ok::<JObject, jni::errors::Error>(java_wallet)
        })
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[jni_mangle("org.monfluo.wallet.lib.Monfluo", "createDaemon")]
pub fn create_daemon<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    java_node_name: JString,
    java_node_address: JString,
    java_node_username: JString,
    java_node_password: JString,
    java_node_proxy: JString,
) -> JObject<'local> {
    let cache = crate::java::get_cache();

    env.with_env(|env| {
        crate::RUNTIME.block_on(async {
            let node_name = crate::java::JavaStringHelper::from_jstring(env, &java_node_name);
            let node_address = crate::java::JavaStringHelper::from_jstring(env, &java_node_address);
            let node_username =
                crate::java::JavaStringHelper::from_nullable_jstring(env, &java_node_username);
            let node_password =
                crate::java::JavaStringHelper::from_nullable_jstring(env, &java_node_password);
            let node_proxy =
                crate::java::JavaStringHelper::from_nullable_jstring(env, &java_node_proxy);

            let credentials = match (&node_username, &node_password) {
                (Some(username), Some(password)) => Some((
                    username.to_cow_str().into_owned(),
                    password.to_cow_str().into_owned(),
                )),
                _ => None,
            };
            let daemon = MonfluoTransport::new(
                node_address.to_cow_str().into_owned(),
                credentials,
                node_proxy
                    .as_ref()
                    .map(|proxy| proxy.to_cow_str().into_owned()),
                REQUEST_TIMEOUT,
            )
            .await
            .expect("Failed to create the daemon");
            let daemon_handle = crate::bridge::into_java_handle(Arc::new(daemon));
            let java_daemon = crate::java::new_daemon(
                env,
                cache,
                daemon_handle,
                &node_name.to_cow_str(),
                &node_address.to_cow_str(),
                node_username
                    .as_ref()
                    .map(JavaStringHelper::to_cow_str)
                    .as_deref(),
                node_password
                    .as_ref()
                    .map(JavaStringHelper::to_cow_str)
                    .as_deref(),
                node_proxy
                    .as_ref()
                    .map(JavaStringHelper::to_cow_str)
                    .as_deref(),
            );

            Ok::<JObject, jni::errors::Error>(java_daemon)
        })
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[jni_mangle("org.monfluo.wallet.lib.Monfluo", "isEncryptedPolyseed")]
pub fn is_encrypted_polyseed<'local>(
    mut env: EnvUnowned<'local>,
    _class: JClass<'local>,
    java_polyseed: JString<'local>,
) -> jboolean {
    env.with_env(|env| {
        let polyseed = crate::java::JavaStringHelper::from_jstring(env, &java_polyseed);
        Ok::<jboolean, jni::errors::Error>(monfluo_oxide::seed::polyseed_words_are_encrypted(
            &polyseed.to_cow_str(),
        ) as jboolean)
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}
