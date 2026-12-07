//! Dialogs. Uses the Windows task dialog, which needs Common Controls v6
//! (enabled by the application manifest, see build.rs). Without it, for
//! example in test binaries, a plain message box is shown instead.

use crate::notice::{Notice, Severity};
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::{HWND, LPARAM, S_OK, WPARAM};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::UI::Controls::{
    TASKDIALOG_BUTTON, TASKDIALOG_NOTIFICATIONS, TASKDIALOGCONFIG, TASKDIALOGCONFIG_0,
    TD_ERROR_ICON, TD_WARNING_ICON, TDCBF_CLOSE_BUTTON, TDF_ALLOW_DIALOG_CANCELLATION,
    TDF_ENABLE_HYPERLINKS, TDF_USE_COMMAND_LINKS, TDN_HYPERLINK_CLICKED,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    IDYES, MB_ICONERROR, MB_ICONWARNING, MB_OK, MB_SETFOREGROUND, MB_YESNO, MessageBoxW,
    SW_SHOWNORMAL,
};
use windows::core::{BOOL, HRESULT, HSTRING, PCWSTR, s, w};

const WINDOW_TITLE: &str = "Gakumas Fast Launcher";
const ID_OPEN_DGP: i32 = 1001;

/// What the user chose in a dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Close,
    OpenDgp,
}

/// Show a notice and wait until the user closes it.
pub fn show(notice: &Notice) -> Choice {
    show_task_dialog(notice).unwrap_or_else(|| show_message_box(notice))
}

type TaskDialogIndirectFn =
    unsafe extern "system" fn(*const TASKDIALOGCONFIG, *mut i32, *mut i32, *mut BOOL) -> HRESULT;

/// TaskDialogIndirect only exists in Common Controls v6, so it is looked up
/// at run time instead of being imported. Importing it would stop any binary
/// without the manifest, such as the test runner, from starting at all.
fn task_dialog_indirect() -> Option<TaskDialogIndirectFn> {
    let module = unsafe { LoadLibraryW(w!("comctl32.dll")) }.ok()?;
    let proc = unsafe { GetProcAddress(module, s!("TaskDialogIndirect")) }?;
    Some(unsafe {
        std::mem::transmute::<unsafe extern "system" fn() -> isize, TaskDialogIndirectFn>(proc)
    })
}

fn show_task_dialog(notice: &Notice) -> Option<Choice> {
    let task_dialog = task_dialog_indirect()?;

    let title = HSTRING::from(WINDOW_TITLE);
    let heading = HSTRING::from(notice.heading.as_str());
    let body = HSTRING::from(notice.body.as_str());
    let details = notice.details.as_deref().map(HSTRING::from);
    let open_label = HSTRING::from(notice.open_dgp_label());
    let buttons = [TASKDIALOG_BUTTON {
        nButtonID: ID_OPEN_DGP,
        pszButtonText: PCWSTR(open_label.as_ptr()),
    }];

    // Offer the log only when there is one to look at.
    let log = crate::diag::log_path().filter(|p| p.is_file());
    let footer = log
        .as_ref()
        .map(|_| HSTRING::from(format!("<a href=\"log\">{}</a>", notice.show_log_label())));

    let mut flags = TDF_ALLOW_DIALOG_CANCELLATION;
    if notice.open_dgp {
        flags |= TDF_USE_COMMAND_LINKS;
    }
    if footer.is_some() {
        flags |= TDF_ENABLE_HYPERLINKS;
    }

    let config = TASKDIALOGCONFIG {
        cbSize: std::mem::size_of::<TASKDIALOGCONFIG>() as u32,
        dwFlags: flags,
        dwCommonButtons: TDCBF_CLOSE_BUTTON,
        pszWindowTitle: PCWSTR(title.as_ptr()),
        Anonymous1: TASKDIALOGCONFIG_0 {
            pszMainIcon: match notice.severity {
                Severity::Error => TD_ERROR_ICON,
                Severity::Warning => TD_WARNING_ICON,
            },
        },
        pszMainInstruction: PCWSTR(heading.as_ptr()),
        pszContent: PCWSTR(body.as_ptr()),
        cButtons: if notice.open_dgp { 1 } else { 0 },
        pButtons: if notice.open_dgp {
            buttons.as_ptr()
        } else {
            std::ptr::null()
        },
        nDefaultButton: if notice.open_dgp { ID_OPEN_DGP } else { 0 },
        pszExpandedInformation: details
            .as_ref()
            .map_or(PCWSTR::null(), |d| PCWSTR(d.as_ptr())),
        pszFooter: footer
            .as_ref()
            .map_or(PCWSTR::null(), |f| PCWSTR(f.as_ptr())),
        pfCallback: Some(task_dialog_callback),
        lpCallbackData: log.as_ref().map_or(0, |p| p as *const PathBuf as isize),
        ..Default::default()
    };

    let mut pressed = 0i32;
    let hr = unsafe {
        task_dialog(
            &config,
            &mut pressed,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    if hr.is_err() {
        crate::diag::error(&format!("TaskDialogIndirect failed: {hr:?}"));
        return None;
    }
    Some(if pressed == ID_OPEN_DGP {
        Choice::OpenDgp
    } else {
        Choice::Close
    })
}

unsafe extern "system" fn task_dialog_callback(
    _dialog: HWND,
    notification: TASKDIALOG_NOTIFICATIONS,
    _wparam: WPARAM,
    _lparam: LPARAM,
    data: isize,
) -> HRESULT {
    if notification == TDN_HYPERLINK_CLICKED && data != 0 {
        // SAFETY: `data` points to the log path owned by `show_task_dialog`,
        // which outlives the modal dialog.
        let path = unsafe { &*(data as *const PathBuf) };
        reveal_in_explorer(path);
    }
    S_OK
}

/// Open File Explorer with the file selected.
fn reveal_in_explorer(path: &Path) {
    let parameters = HSTRING::from(format!("/select,\"{}\"", path.display()));
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            w!("explorer.exe"),
            &parameters,
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

fn show_message_box(notice: &Notice) -> Choice {
    let icon = match notice.severity {
        Severity::Error => MB_ICONERROR,
        Severity::Warning => MB_ICONWARNING,
    };
    let buttons = if notice.open_dgp { MB_YESNO } else { MB_OK };
    let result = unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(notice.plain_text()),
            &HSTRING::from(WINDOW_TITLE),
            icon | buttons | MB_SETFOREGROUND,
        )
    };
    if notice.open_dgp && result == IDYES {
        Choice::OpenDgp
    } else {
        Choice::Close
    }
}
