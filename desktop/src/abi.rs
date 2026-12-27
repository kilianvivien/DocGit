//! The C interface used by the Mac app. Messages are JSON in UTF-8.
use crate::Desk;
use serde_json::{Value, json};
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    path::Path,
    ptr, slice,
};

/// # Safety
/// `data` must point to `length` readable bytes, or be null.
unsafe fn bytes<'a>(data: *const u8, length: usize) -> &'a [u8] {
    match data.is_null() {
        true => &[],
        false => unsafe { slice::from_raw_parts(data, length) },
    }
}

fn give(answer: &Value, length: *mut usize) -> *mut u8 {
    let bytes = answer.to_string().into_bytes().into_boxed_slice();
    unsafe { *length = bytes.len() };
    Box::into_raw(bytes).cast()
}

/// Null when the folder cannot be used.
///
/// # Safety
/// `folder` must point to `length` bytes of UTF-8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn docgit_open(folder: *const u8, length: usize) -> *mut Desk {
    let folder = unsafe { bytes(folder, length) };
    let desk = std::str::from_utf8(folder)
        .ok()
        .and_then(|folder| Desk::new(Path::new(folder)).ok());
    desk.map_or(ptr::null_mut(), |mut desk| {
        desk.keychain = true;
        Box::into_raw(Box::new(desk))
    })
}

/// Answer a message. `path` is what the person chose in a dialog, or null. Free the answer with
/// `docgit_free`. Only one call may run at a time.
///
/// # Safety
/// `desk` comes from `docgit_open`, both slices are readable, and `out` can be written.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn docgit_call(
    desk: *mut Desk,
    window: u64,
    message: *const u8,
    length: usize,
    path: *const u8,
    path_length: usize,
    out: *mut usize,
) -> *mut u8 {
    let desk = unsafe { &mut *desk };
    let message = unsafe { bytes(message, length) };
    let path = (!path.is_null()).then(|| unsafe { bytes(path, path_length) });
    give(&desk.answer(window, message, path), out)
}

/// Files that arrived in watched folders, as a list.
///
/// # Safety
/// As for `docgit_call`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn docgit_arrivals(desk: *mut Desk, out: *mut usize) -> *mut u8 {
    let desk = unsafe { &mut *desk };
    let found = catch_unwind(AssertUnwindSafe(|| desk.arrivals()));
    give(&json!(found.unwrap_or_default()), out)
}

/// A window has closed.
///
/// # Safety
/// As for `docgit_call`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn docgit_leave(desk: *mut Desk, window: u64) {
    let desk = unsafe { &mut *desk };
    if catch_unwind(AssertUnwindSafe(|| desk.leave(window))).is_err() {
        desk.reset();
    }
}

/// The app ends now, and a new version takes its place.
///
/// # Safety
/// As for `docgit_call`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn docgit_restart(desk: *const Desk) {
    unsafe { &*desk }.restart();
}

/// The app was started with `--update` and this folder: put a new version in place.
///
/// # Safety
/// `folder` must point to `length` bytes of UTF-8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn docgit_update(folder: *const u8, length: usize) {
    if let Ok(folder) = std::str::from_utf8(unsafe { bytes(folder, length) }) {
        crate::update::finish(Path::new(folder), crate::update::PATIENCE);
    }
}

/// # Safety
/// `data` and `length` come from one answer, which is freed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn docgit_free(data: *mut u8, length: usize) {
    drop(unsafe { Box::from_raw(ptr::slice_from_raw_parts_mut(data, length)) });
}

impl Desk {
    /// The same for every shell: bytes in, and never a panic out.
    pub fn answer(&mut self, window: u64, message: &[u8], path: Option<&[u8]>) -> Value {
        let run = || {
            let message: Value = serde_json::from_slice(message).map_err(|_| "storage")?;
            let path = path.map(std::str::from_utf8).transpose();
            let path = path.map_err(|_| "storage")?;
            Ok::<_, &str>(self.call(window, &message, path.map(Path::new)))
        };
        match catch_unwind(AssertUnwindSafe(run)) {
            Ok(Ok(answer)) => answer,
            Ok(Err(error)) => json!({"error": error}),
            Err(_) => {
                self.reset();
                json!({"error": "storage"})
            }
        }
    }
}
