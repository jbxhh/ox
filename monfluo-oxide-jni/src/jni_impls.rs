use jni::{
    sys::{JNI_ERR, JNI_VERSION_1_6, jint},
    vm::JavaVM,
};
use tracing::error;
use tracing_subscriber::{
    filter::{EnvFilter, LevelFilter},
    prelude::*,
};

pub mod address;
pub mod daemon;
pub mod monfluo;
pub mod seed;
pub mod wallet;

/// # Safety
///
/// `sys_jvm` must be a valid, non-null pointer to the JVM's `JavaVM`.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn JNI_OnLoad(
    sys_jvm: *mut jni::sys::JavaVM,
    _reserved: *mut std::ffi::c_void,
) -> jint {
    init_tracing();
    handle_panics();

    if sys_jvm.is_null() {
        error!("JNI_OnLoad received a null JavaVM pointer");
        return JNI_ERR;
    }

    let jvm = unsafe { JavaVM::from_raw(sys_jvm) };
    match jvm.with_top_local_frame(|env| {
        crate::java::init_cache(env);
        Ok::<(), jni::errors::Error>(())
    }) {
        Ok(()) => JNI_VERSION_1_6,
        Err(e) => {
            error!("Failed to initialize Java cache: {e:?}");
            JNI_ERR
        }
    }
}

fn init_tracing() {
    let filter = EnvFilter::builder()
        .with_default_directive(LevelFilter::DEBUG.into())
        .from_env_lossy();
    let registry = tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer());

    #[cfg(target_os = "android")]
    {
        registry
            .with(tracing_android::layer("MONFLUO_OXIDE_JNI").unwrap())
            .init();
    }

    #[cfg(not(target_os = "android"))]
    {
        registry.init();
    }
}

fn handle_panics() {
    let default_panic = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        default_panic(info);
        error!(
            "Panic at {:?}, payload as str: {:?}",
            info.location(),
            info.payload_as_str()
        );
    }));
}
