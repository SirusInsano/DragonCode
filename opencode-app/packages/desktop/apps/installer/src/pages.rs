//! The setup's window: one task dialog whose pages follow each other, as Windows' own setups
//! look. Install (with "Create a desktop shortcut"), "is running" when a copy runs from the
//! install, Installing with a marquee while a thread installs, then Installed (with "Launch")
//! or what went wrong.
// Task dialogs are Win32; each block says what it relies on.
#![allow(unsafe_code)]

use std::os::windows::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use windows_sys::Win32::Foundation::{HWND, LPARAM, S_FALSE, S_OK, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::{
    TASKDIALOG_BUTTON, TASKDIALOGCONFIG, TDCBF_CANCEL_BUTTON, TDCBF_CLOSE_BUTTON, TDF_ALLOW_DIALOG_CANCELLATION, TDF_CALLBACK_TIMER,
    TDF_SHOW_MARQUEE_PROGRESS_BAR, TDF_VERIFICATION_FLAG_CHECKED, TDM_ENABLE_BUTTON, TDM_NAVIGATE_PAGE, TDM_SET_PROGRESS_BAR_MARQUEE,
    TDN_BUTTON_CLICKED, TDN_CREATED, TDN_NAVIGATED, TDN_TIMER, TDN_VERIFICATION_CLICKED, TD_ERROR_ICON, TaskDialogIndirect,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{IDCANCEL, MB_ICONWARNING, MB_OK, MessageBoxW, SendMessageW};
use windows_sys::core::{BOOL, HRESULT, PCWSTR};

use win_install::{InstallLocation, Product};

use crate::install::{self, Args};

const INSTALL: i32 = 100;
const CLOSE_AND_INSTALL: i32 = 101;
const FINISH: i32 = 102;
const CHANGE_DIR: i32 = 103;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Welcome,
    Running,
    Installing,
    Done,
    Failed,
}

/// One page: its config, and the strings and buttons it points at.
struct Page {
    config: TASKDIALOGCONFIG,
    _strings: Vec<Vec<u16>>,
    _buttons: Vec<TASKDIALOG_BUTTON>,
}

struct Text<'a> {
    instruction: &'a str,
    content: &'a str,
    footer: &'a str,
    verification: &'a str,
}

fn page(p: &Product, text: Text, buttons: &[(i32, &str)], common: i32, flags: i32, error: bool) -> Page {
    // The title, the four texts and one label per button.
    let mut strings = Vec::with_capacity(5 + buttons.len());
    let mut keep = |s: &str| -> PCWSTR {
        if s.is_empty() {
            return std::ptr::null();
        }
        // One allocation: UTF-16 never takes more units than UTF-8 takes bytes, plus the NUL.
        let mut wide = Vec::with_capacity(s.len() + 1);
        wide.extend(s.encode_utf16());
        wide.push(0);
        let ptr = wide.as_ptr();
        strings.push(wide);
        ptr
    };
    let title = keep(&format!("{} Setup", p.name()));
    let (instruction, content, footer, verification) = (keep(text.instruction), keep(text.content), keep(text.footer), keep(text.verification));
    let buttons: Vec<TASKDIALOG_BUTTON> = buttons.iter().map(|&(id, label)| TASKDIALOG_BUTTON { nButtonID: id, pszButtonText: keep(label) }).collect();
    // SAFETY: a zeroed config is the documented default for every field not set below.
    let mut config: TASKDIALOGCONFIG = unsafe { std::mem::zeroed() };
    config.cbSize = std::mem::size_of::<TASKDIALOGCONFIG>() as u32;
    // SAFETY: this executable's module, whose icon resource 1 is the app's icon.
    config.hInstance = unsafe { GetModuleHandleW(std::ptr::null()) };
    config.dwFlags = flags;
    config.dwCommonButtons = common;
    config.pszWindowTitle = title;
    // MAKEINTRESOURCE(1): the exe's icon.
    config.Anonymous1.pszMainIcon = if error { TD_ERROR_ICON } else { std::ptr::without_provenance(1) };
    config.pszMainInstruction = instruction;
    config.pszContent = content;
    config.pszFooter = footer;
    config.pszVerificationText = verification;
    config.cButtons = buttons.len() as u32;
    config.pButtons = buttons.as_ptr();
    config.nDefaultButton = buttons.first().map_or(0, |b| b.nButtonID);
    config.pfCallback = Some(callback);
    Page { config, _strings: strings, _buttons: buttons }
}

struct Wizard<'a> {
    p: &'a Product,
    location: InstallLocation,
    args: &'a Args,
    stage: Stage,
    desktop: bool,
    launch: bool,
    result: Arc<Mutex<Option<Result<(), String>>>>,
    pages: Vec<(Stage, Page)>,
}

/// The first page: install, desktop shortcut and the destination folder ("Change folder..." opens
/// the native picker here).
fn welcome_page(p: &Product, root: &Path) -> Page {
    let footer: &'static str = Box::leak(format!("Installs in {}", root.display()).into_boxed_str());
    page(
        p,
        Text {
            instruction: &format!("Install {}", p.name()),
            content: &format!("Version {}, for your Windows account only. No administrator rights needed.", p.version()),
            footer: &footer,
            verification: "Create a desktop shortcut",
        },
        &[(INSTALL, "Install"), (CHANGE_DIR, "Change folder...")],
        TDCBF_CANCEL_BUTTON,
        TDF_ALLOW_DIALOG_CANCELLATION | TDF_VERIFICATION_FLAG_CHECKED,
        false,
    )
}

fn done_page(p: &Product, root: &Path) -> Page {
    let footer: &'static str = Box::leak(format!("Installed in {}", root.display()).into_boxed_str());
    page(
        p,
        Text {
            instruction: &format!("{} is installed", p.name()),
            content: "Find it in the Start menu.",
            footer: &footer,
            verification: &format!("Launch {}", p.name()),
        },
        &[(FINISH, "Finish")],
        0,
        TDF_ALLOW_DIALOG_CANCELLATION | TDF_VERIFICATION_FLAG_CHECKED,
        false,
    )
}

/// Native folder picker starting at `initial`. Returns `None` when cancelled.
fn pick_folder(hwnd: HWND, initial: &Path) -> Option<PathBuf> {
    use windows_sys::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize};
    use windows_sys::Win32::UI::Shell::{
        BFFM_INITIALIZED, BFFM_SETSELECTIONW, BIF_EDITBOX, BIF_NEWDIALOGSTYLE, BIF_RETURNONLYFSDIRS, BROWSEINFOW, SHBrowseForFolderW,
        SHGetPathFromIDListW,
    };

    // SHBrowseForFolderW is a shell dialog and wants COM on this thread; the dialog may already
    // have initialised it in another apartment, which is fine.
    let com = unsafe { CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32) };
    let uninit = com == S_OK || com == S_FALSE || com == windows_sys::Win32::Foundation::RPC_E_CHANGED_MODE;

    unsafe extern "system" fn browse_proc(hwnd: HWND, msg: u32, _lp: LPARAM, data: LPARAM) -> i32 {
        if msg == BFFM_INITIALIZED && data != 0 {
            // SAFETY: `data` is the wide initial path kept alive by `pick_folder` for the dialog.
            unsafe { SendMessageW(hwnd, BFFM_SETSELECTIONW as u32, 1, data) };
        }
        0
    }

    let mut wide: Vec<u16> = initial.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let title: Vec<u16> = "Choose the install folder\0".encode_utf16().collect();
    // SAFETY: a zeroed BROWSEINFOW is its documented initial state.
    let mut info: BROWSEINFOW = unsafe { std::mem::zeroed() };
    info.hwndOwner = hwnd;
    info.lpszTitle = title.as_ptr();
    info.ulFlags = BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE | BIF_EDITBOX;
    info.lpfn = Some(browse_proc);
    info.lParam = wide.as_mut_ptr() as LPARAM;
    // SAFETY: valid owner, title, callback and data for the duration of the modal call.
    let pidl = unsafe { SHBrowseForFolderW(&info) };
    if pidl.is_null() {
        if com == S_OK || com == S_FALSE {
            unsafe { CoUninitialize() };
        }
        return None;
    }
    let mut buf = [0u16; 260];
    // SAFETY: `pidl` came from SHBrowseForFolderW; `buf` holds MAX_PATH UTF-16 units.
    let ok = unsafe { SHGetPathFromIDListW(pidl, buf.as_mut_ptr()) };
    // SAFETY: the shell allocates the PIDL with CoTaskMemAlloc, freed by CoTaskMemFree.
    unsafe { CoTaskMemFree(pidl.cast()) };
    if com == S_OK || com == S_FALSE {
        unsafe { CoUninitialize() };
    }
    let _ = uninit;
    if ok == 0 {
        return None;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(PathBuf::from(String::from_utf16_lossy(&buf[..len])))
}

fn alert(hwnd: HWND, message: &str) {
    let text: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
    let caption: Vec<u16> = "Install folder\0".encode_utf16().collect();
    // SAFETY: both strings are NUL-terminated and live across the call.
    unsafe { MessageBoxW(hwnd, text.as_ptr(), caption.as_ptr(), MB_OK | MB_ICONWARNING) };
}

impl Wizard<'_> {
    fn go(&mut self, hwnd: HWND, stage: Stage) {
        self.stage = stage;
        let me = self as *mut Wizard as isize;
        let Some((_, page)) = self.pages.iter_mut().find(|(s, _)| *s == stage) else { return };
        page.config.lpCallbackData = me;
        // SAFETY: the page's config, and everything it points at, lives in `self.pages` for the
        // rest of the dialog.
        unsafe { SendMessageW(hwnd, TDM_NAVIGATE_PAGE as u32, 0, &page.config as *const TASKDIALOGCONFIG as LPARAM) };
    }

    /// Installs on a thread of its own; the page's timer picks up the result.
    fn start(&self) {
        let (p, root, desktop, result) = (self.p.clone(), self.location.root().to_path_buf(), self.desktop, self.result.clone());
        let log = self.args.log.clone();
        std::thread::spawn(move || {
            let args = Args { log, ..Args::default() };
            let done = match InstallLocation::resolve(&p, Some(&root), false) {
                Ok(Some(location)) => install::install(&p, &location, desktop, false, &|line| args.log(line)),
                Ok(None) => Err(format!("Can't install into {}", root.display())),
                Err(e) => Err(e),
            };
            if let Err(e) = &done {
                args.log(&format!("couldn't install: {e}"));
            }
            *result.lock().unwrap_or_else(|e| e.into_inner()) = Some(done);
        });
    }

    fn failed(&mut self, error: &str) {
        let text = Text { instruction: &format!("Couldn't install {}", self.p.name()), content: error, footer: "", verification: "" };
        let failed = page(self.p, text, &[], TDCBF_CLOSE_BUTTON, TDF_ALLOW_DIALOG_CANCELLATION, true);
        self.pages.retain(|(s, _)| *s != Stage::Failed);
        self.pages.push((Stage::Failed, failed));
    }

    /// Replaces a page in place (the next `go` to that stage shows the new text).
    fn replace_page(&mut self, stage: Stage, fresh: Page) {
        if let Some(slot) = self.pages.iter_mut().find(|(s, _)| *s == stage) {
            slot.1 = fresh;
        }
    }
}

unsafe extern "system" fn callback(hwnd: HWND, msg: u32, wparam: WPARAM, _: LPARAM, data: isize) -> HRESULT {
    if data == 0 {
        return S_OK;
    }
    // SAFETY: `data` is the `Wizard` `run` passed, alive while its modal dialog runs.
    let w = unsafe { &mut *(data as *mut Wizard) };
    match msg as i32 {
        TDN_CREATED => w.args.log(&format!("window created {} µs after the process started", since_start_us())),
        TDN_VERIFICATION_CLICKED => match w.stage {
            Stage::Welcome => w.desktop = wparam != 0,
            Stage::Done => w.launch = wparam != 0,
            _ => {}
        },
        TDN_BUTTON_CLICKED => match (w.stage, wparam as i32) {
            (Stage::Welcome, INSTALL) => {
                let next = if w.location.running() { Stage::Running } else { Stage::Installing };
                w.go(hwnd, next);
                return S_FALSE;
            }
            (Stage::Welcome, CHANGE_DIR) => {
                if let Some(dir) = pick_folder(hwnd, w.location.root()) {
                    match InstallLocation::resolve(w.p, Some(&dir), false) {
                        Ok(Some(location)) => {
                            let fresh = welcome_page(w.p, location.root());
                            w.location = location;
                            w.replace_page(Stage::Welcome, fresh);
                            w.go(hwnd, Stage::Welcome);
                        }
                        Ok(None) => alert(hwnd, &format!("Can't install into {}", dir.display())),
                        Err(e) => alert(hwnd, &e),
                    }
                }
                return S_FALSE;
            }
            (Stage::Running, CLOSE_AND_INSTALL) => {
                w.go(hwnd, Stage::Installing);
                return S_FALSE;
            }
            // Nothing stops an install halfway.
            (Stage::Installing, _) => return S_FALSE,
            _ => {}
        },
        TDN_NAVIGATED if w.stage == Stage::Installing => {
            // SAFETY: messages to the dialog that sent this notification.
            unsafe {
                SendMessageW(hwnd, TDM_SET_PROGRESS_BAR_MARQUEE as u32, 1, 0);
                SendMessageW(hwnd, TDM_ENABLE_BUTTON as u32, IDCANCEL as WPARAM, 0);
            }
            w.start();
        }
        TDN_TIMER if w.stage == Stage::Installing => {
            let done = w.result.lock().unwrap_or_else(|e| e.into_inner()).take();
            match done {
                Some(Ok(())) => {
                    w.launch = true;
                    // Windows' check of the new exe, while the person reads the last page.
                    install::first_start(w.location.root(), &w.args.log);
                    let fresh = done_page(w.p, w.location.root());
                    w.replace_page(Stage::Done, fresh);
                    w.go(hwnd, Stage::Done);
                }
                Some(Err(e)) => {
                    w.failed(&e);
                    w.go(hwnd, Stage::Failed);
                }
                None => {}
            }
        }
        _ => {}
    }
    S_OK
}

/// Runs the pages; the exit code is 0 once installed, 1 when it failed, 2 when cancelled.
pub fn run(p: &Product, location: InstallLocation, args: &Args) -> i32 {
    let root = location.root().to_path_buf();
    let name = p.name();
    let welcome = welcome_page(p, &root);
    let running = page(
        p,
        Text {
            instruction: &format!("{name} is running"),
            content: "Setup closes it to install this version. Your windows open where they were the next time you start it.",
            footer: "",
            verification: "",
        },
        &[(CLOSE_AND_INSTALL, "Close and install")],
        TDCBF_CANCEL_BUTTON,
        TDF_ALLOW_DIALOG_CANCELLATION,
        false,
    );
    let installing = page(
        p,
        Text { instruction: &format!("Installing {name}…"), content: "This takes a few seconds.", footer: "", verification: "" },
        &[],
        TDCBF_CANCEL_BUTTON,
        TDF_SHOW_MARQUEE_PROGRESS_BAR | TDF_CALLBACK_TIMER,
        false,
    );
    let done = done_page(p, &root);
    let mut wizard = Wizard {
        p,
        location,
        args,
        stage: Stage::Welcome,
        desktop: true,
        launch: false,
        result: Arc::default(),
        pages: vec![(Stage::Welcome, welcome), (Stage::Running, running), (Stage::Installing, installing), (Stage::Done, done)],
    };
    let me = &mut wizard as *mut Wizard as isize;
    let mut first = wizard.pages[0].1.config;
    first.lpCallbackData = me;
    let mut verified: BOOL = 0;
    // SAFETY: the config and the wizard it hands the callback outlive the modal call.
    unsafe { TaskDialogIndirect(&first, std::ptr::null_mut(), std::ptr::null_mut(), &mut verified) };
    match wizard.stage {
        Stage::Done if wizard.launch => install::launch(wizard.location.root(), args),
        Stage::Done => 0,
        Stage::Failed => 1,
        _ => 2,
    }
}

/// Microseconds since this process was created (`GetProcessTimes`), for the log.
fn since_start_us() -> u64 {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::SystemInformation::GetSystemTimePreciseAsFileTime;
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    let ticks = |f: FILETIME| (u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime);
    let (mut created, mut exited, mut kernel, mut user, mut now) = (FILETIME::default(), FILETIME::default(), FILETIME::default(), FILETIME::default(), FILETIME::default());
    // SAFETY: the pseudo handle needs no closing; every out-pointer is ours.
    unsafe {
        GetProcessTimes(GetCurrentProcess(), &mut created, &mut exited, &mut kernel, &mut user);
        GetSystemTimePreciseAsFileTime(&mut now);
    }
    ticks(now).saturating_sub(ticks(created)) / 10
}
