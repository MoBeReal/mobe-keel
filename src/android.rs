//! What ties the game to its Android app (android/java/MainActivity.java). Much of it comes
//! from MoBe Capsize.

use crate::{touch, update};
use macroquad::miniquad::native::android::{attach_jni_env, ndk_sys, ndk_utils, ACTIVITY};
use std::ffi::{c_void, CString};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

static CAN_GO_BACK: AtomicBool = AtomicBool::new(false);
static SAMPLES: AtomicI32 = AtomicI32::new(0);
static IN_FRONT: AtomicBool = AtomicBool::new(true);

/// Tell the app, once per frame, whether the Back button has something to do in the game.
pub fn set_can_go_back(yes: bool) {
    CAN_GO_BACK.store(yes, Ordering::Relaxed);
}

/// Is the game being used, rather than put aside?
pub fn in_front() -> bool {
    IN_FRONT.load(Ordering::Relaxed)
}

/// How many samples a pixel can have on this phone.
pub fn samples() -> i32 {
    SAMPLES.load(Ordering::Relaxed)
}

// ----- From the game to the app ----------------------------------------------------

/// Read the file about the latest release, in the background.
pub fn check_for_update(url: &str) {
    let env = env();
    // SAFETY: the method exists in MainActivity with these parameters, and doesn't throw.
    // (The same goes for the others below.)
    unsafe {
        let url = java_text(env, url);
        ndk_utils::call_void_method!(env, ACTIVITY, "checkForUpdate", "(Ljava/lang/String;)V", url);
        (**env).DeleteLocalRef.unwrap()(env, url);
    }
}

/// Download a new version, and have Android ask the player to install it.
pub fn install_update(url: &str, size: u64, checksum: &str) {
    let env = env();
    let kinds = "(Ljava/lang/String;JLjava/lang/String;)V";
    unsafe {
        let (url, checksum) = (java_text(env, url), java_text(env, checksum));
        ndk_utils::call_void_method!(env, ACTIVITY, "installUpdate", kinds, url, size as i64, checksum);
        (**env).DeleteLocalRef.unwrap()(env, url);
        (**env).DeleteLocalRef.unwrap()(env, checksum);
    }
}

/// Shake the phone: from 1 to 255, and for how many milliseconds.
pub fn vibrate(strength: i32, ms: i32) {
    let env = env();
    unsafe { ndk_utils::call_void_method!(env, ACTIVITY, "vibrate", "(II)V", strength, ms) };
}

/// Draw fewer pixels than the screen has, or all of them.
pub fn draw_coarsely(yes: bool) {
    let env = env();
    unsafe { ndk_utils::call_void_method!(env, ACTIVITY, "drawCoarsely", "(Z)V", yes as i32) };
}

/// The way to Java for the thread that draws the game, which stays attached to it.
fn env() -> *mut ndk_sys::JNIEnv {
    unsafe { attach_jni_env() }
}

unsafe fn java_text(env: *mut ndk_sys::JNIEnv, text: &str) -> ndk_sys::jobject {
    let text = CString::new(text).unwrap_or_default();
    (**env).NewStringUTF.unwrap()(env, text.as_ptr())
}

// ----- From the app to the game ----------------------------------------------------

/// Called by miniquad when the app starts.
#[no_mangle]
extern "C" fn quad_main() {
    crate::main();
}

/// `MainActivity.canGoBack()`: whether the game wants the Back button for itself.
#[no_mangle]
extern "C" fn Java_io_github_mobereal_keel_MainActivity_canGoBack(_env: *mut c_void, _class: *mut c_void) -> u8 {
    CAN_GO_BACK.load(Ordering::Relaxed) as u8
}

/// `MainActivity.setInFront()`
#[no_mangle]
extern "C" fn Java_io_github_mobereal_keel_MainActivity_setInFront(_env: *mut c_void, _class: *mut c_void, yes: u8) {
    IN_FRONT.store(yes != 0, Ordering::Relaxed);
}

/// `MainActivity.setSamples()`
#[no_mangle]
extern "C" fn Java_io_github_mobereal_keel_MainActivity_setSamples(_env: *mut c_void, _class: *mut c_void, n: i32) {
    SAMPLES.store(n, Ordering::Relaxed);
}

/// `MainActivity.setDensity()`: how many of the pixels drawn make one of Android's units.
#[no_mangle]
extern "C" fn Java_io_github_mobereal_keel_MainActivity_setDensity(_env: *mut c_void, _class: *mut c_void, d: f32) {
    touch::set_density(d);
}

/// `MainActivity.updateChecked()`: what android.txt says, or null if it can't be read.
#[no_mangle]
unsafe extern "C" fn Java_io_github_mobereal_keel_MainActivity_updateChecked(
    env: *mut ndk_sys::JNIEnv,
    _class: *mut c_void,
    answer: ndk_sys::jbyteArray,
) {
    let text = (!answer.is_null()).then(|| {
        let len = (**env).GetArrayLength.unwrap()(env, answer);
        let mut bytes = vec![0u8; len as usize];
        (**env).GetByteArrayRegion.unwrap()(env, answer, 0, len, bytes.as_mut_ptr() as *mut _);
        String::from_utf8_lossy(&bytes).into_owned()
    });
    update::checked(text);
}

/// `MainActivity.updateStatus()`
#[no_mangle]
extern "C" fn Java_io_github_mobereal_keel_MainActivity_updateStatus(
    _env: *mut c_void,
    _class: *mut c_void,
    code: i32,
) {
    update::status(code);
}
