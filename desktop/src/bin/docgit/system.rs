//! What Linux and Windows do in their own way.
use serde_json::Value;
use std::{
    env,
    path::{Path, PathBuf},
};
use tao::window::Window;
use wry::{WebView, WebViewBuilder};

/// The folder for the list of projects and the recovery copies. `DOCGIT_FOLDER` replaces it, for
/// tests and for a portable copy on a removable disk.
pub fn folder() -> Option<PathBuf> {
    let from = |name: &str| {
        env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    from("DOCGIT_FOLDER").or_else(|| {
        if cfg!(windows) {
            Some(from("APPDATA")?.join("DocGit"))
        } else {
            let data = from("XDG_DATA_HOME").or_else(|| Some(from("HOME")?.join(".local/share")));
            Some(data?.join("docgit"))
        }
    })
}

#[cfg(target_os = "linux")]
pub fn attach(builder: WebViewBuilder, window: &Window) -> Result<WebView, String> {
    use tao::platform::unix::WindowExtUnix;
    use wry::WebViewBuilderExtUnix;
    let place = window.default_vbox().ok_or("no place for the page")?;
    builder.build_gtk(place).map_err(|e| e.to_string())
}
#[cfg(not(target_os = "linux"))]
pub fn attach(builder: WebViewBuilder, window: &Window) -> Result<WebView, String> {
    builder.build(window).map_err(|e| e.to_string())
}

fn french() -> bool {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|name| env::var(name).ok().filter(|v| !v.is_empty()))
        .is_some_and(|v| v.starts_with("fr"))
}

/// Ask for a place with the system's own dialog.
pub fn choose(ask: &Value) -> Option<PathBuf> {
    let name = ask["name"].as_str().unwrap_or_default();
    let dialog = rfd::FileDialog::new();
    match ask["kind"].as_str()? {
        "folder" => dialog.pick_folder(),
        "open" if name == "docgit" => dialog.add_filter("DocGit", &["docgit"]).pick_file(),
        "open" if name == "program" => dialog.pick_file(),
        "open" => dialog
            .add_filter(
                "Word, Writer, Markdown, TXT",
                &["docx", "odt", "md", "markdown", "txt"],
            )
            .pick_file(),
        "save" => {
            let end = Path::new(name).extension()?.to_str()?.to_owned();
            let ends: &[&str] = match &*end {
                "md" | "markdown" => &["md", "docx"],
                "docx" => &["docx", "md"],
                "txt" => &["txt", "docx"],
                end => &[end],
            };
            let mut path = dialog
                .set_file_name(name)
                .add_filter(ends.join(", "), ends)
                .save_file()?;
            // Not every system adds the ending that the person left out.
            if path.extension().is_none() {
                path.set_extension(&end);
                if path.exists() {
                    // The person was not asked about this file.
                    return None;
                }
            }
            Some(path)
        }
        _ => None,
    }
}

fn question(title: &str, text: &str, buttons: rfd::MessageButtons) -> rfd::MessageDialogResult {
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Warning)
        .set_title(title)
        .set_description(text)
        .set_buttons(buttons)
        .show()
}

pub fn close_anyway(french: bool) -> bool {
    let text = if french {
        "Le dernier texte saisi n’a pas pu être enregistré. Fermer la fenêtre le supprime. Fermer quand même\u{a0}?"
    } else {
        "The last text you typed could not be saved. Closing the window loses it. Close anyway?"
    };
    question("DocGit", text, rfd::MessageButtons::YesNo) == rfd::MessageDialogResult::Yes
}

pub fn failed(reason: &str) {
    let text = if french() {
        format!("DocGit n’a pas pu démarrer. {reason}")
    } else {
        format!("DocGit could not start. {reason}")
    };
    // Without a display there is nobody to tell.
    #[cfg(target_os = "linux")]
    if gtk::init().is_err() {
        return;
    }
    question("DocGit", &text, rfd::MessageButtons::Ok);
}

/// Move a file to the trash. It is never deleted when that fails.
#[cfg(target_os = "linux")]
pub fn trash(path: &Path) -> bool {
    use gtk::{gio, prelude::FileExt};
    gio::File::for_path(path)
        .trash(gio::Cancellable::NONE)
        .is_ok()
}
#[cfg(windows)]
pub fn trash(path: &Path) -> bool {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::{
        FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_SILENT, FOF_WANTNUKEWARNING,
        SHFILEOPSTRUCTW, SHFileOperationW,
    };
    // The shell does not accept the long form that `canonicalize` gives.
    let text = path.to_string_lossy();
    let plain = text.strip_prefix(r"\\?\").unwrap_or(&text);
    let plain = match plain.strip_prefix(r"UNC\") {
        Some(share) => format!(r"\\{share}"),
        None => plain.to_owned(),
    };
    let mut from: Vec<u16> = Path::new(&plain).as_os_str().encode_wide().collect();
    from.extend([0, 0]);
    // SAFETY: zero is valid for every field, and the list of names ends with two zeros.
    let mut operation: SHFILEOPSTRUCTW = unsafe { std::mem::zeroed() };
    operation.wFunc = FO_DELETE;
    operation.pFrom = from.as_ptr();
    // Without a recycle bin, as on some removable disks, Windows asks before it deletes.
    let flags = FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_WANTNUKEWARNING;
    operation.fFlags = flags as u16;
    let done = unsafe { SHFileOperationW(&mut operation) };
    done == 0 && operation.fAnyOperationsAborted == 0
}
#[cfg(not(any(target_os = "linux", windows)))]
pub fn trash(_: &Path) -> bool {
    false
}
