//! Platform specific helpers.
//!
//! Currently this resolves the private, per-user directory used for the encrypted
//! keystore: `dirs::data_dir()` on desktop and `Context.getFilesDir()` on Android.

use std::fmt;
use std::path::PathBuf;

const APP_DIR_NAME: &str = "DnWallet";
const KEYSTORE_DIR_NAME: &str = "keystore";

/// The platform could not provide a usable application directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformError(String);

impl PlatformError {
    fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for PlatformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for PlatformError {}

/// Directory that holds the encrypted keystore files.
pub fn keystore_dir() -> Result<PathBuf, PlatformError> {
    Ok(app_data_dir()?.join(KEYSTORE_DIR_NAME))
}

#[cfg(not(target_os = "android"))]
/// Private per-user directory of the application.
pub fn app_data_dir() -> Result<PathBuf, PlatformError> {
    dirs::data_dir()
        .map(|dir| dir.join(APP_DIR_NAME))
        .ok_or_else(|| PlatformError::new("user data directory is not available"))
}

#[cfg(target_os = "android")]
/// Private per-user directory of the application.
pub fn app_data_dir() -> Result<PathBuf, PlatformError> {
    android_files_dir().map(|dir| dir.join(APP_DIR_NAME))
}

/// Calls `getAbsolutePath()` on `Context.getFilesDir()` of the running activity.
///
/// `tao` (used by the Dioxus renderer) initialises `ndk_context` with the JavaVM and the
/// activity before the UI starts, so the context is available while components render.
#[cfg(target_os = "android")]
fn android_files_dir() -> Result<PathBuf, PlatformError> {
    use jni::objects::{JObject, JString};
    use jni::JavaVM;

    let fail = |step: &str, error: &dyn fmt::Display| {
        PlatformError::new(format!("android {step} failed: {error}"))
    };

    let context = ndk_context::android_context();

    // SAFETY: `ndk_context` guarantees the pointers refer to the live JavaVM and the
    // activity object for the lifetime of the process. `JObject` does not own the
    // reference, so wrapping it does not release it.
    let vm = unsafe { JavaVM::from_raw(context.vm().cast()) }.map_err(|e| fail("JavaVM", &e))?;
    let mut env = vm
        .attach_current_thread()
        .map_err(|e| fail("attach_current_thread", &e))?;
    let activity = unsafe { JObject::from_raw(context.context().cast()) };

    let files_dir = env
        .call_method(&activity, "getFilesDir", "()Ljava/io/File;", &[])
        .and_then(|value| value.l())
        .map_err(|e| fail("getFilesDir", &e))?;
    let path = env
        .call_method(&files_dir, "getAbsolutePath", "()Ljava/lang/String;", &[])
        .and_then(|value| value.l())
        .map_err(|e| fail("getAbsolutePath", &e))?;
    let path: String = env
        .get_string(&JString::from(path))
        .map_err(|e| fail("get_string", &e))?
        .into();

    Ok(PathBuf::from(path))
}
