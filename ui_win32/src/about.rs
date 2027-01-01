// SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>
//
// SPDX-License-Identifier: MIT

//! Help ▸ About: which build this is, and every third-party component with its licence.
//!
//! A message box cannot scroll three hundred kilobytes, so this is a small window filled by a
//! read-only `EDIT`. It is the one text control in this shell, and it breaks no rule: what it
//! holds is a constant, never the document. Modeless, so no borrow can be alive across it.

use std::cell::{Cell, RefCell};
use std::ffi::c_void;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{COLOR_WINDOW, HBRUSH};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, ES_AUTOVSCROLL, ES_MULTILINE, ES_READONLY,
    GW_CHILD, GetClientRect, GetWindow, IDC_ARROW, IDCANCEL, IsDialogMessageW, LoadCursorW, MSG,
    RegisterClassW, SWP_NOZORDER, SendMessageW, SetForegroundWindow, SetWindowPos, SetWindowTextW,
    WINDOW_EX_STYLE, WINDOW_STYLE, WM_COMMAND, WM_DESTROY, WM_SETFOCUS, WM_SETFONT, WM_SIZE,
    WNDCLASSW, WS_CAPTION, WS_CHILD, WS_POPUP, WS_SYSMENU, WS_THICKFRAME, WS_VISIBLE, WS_VSCROLL,
};
use windows::core::{PCWSTR, w};

use crate::gdi::Fonts;

thread_local! {
    /// The window while it is open: the message loop hands it its keys, and a second About
    /// brings it forward instead of opening another.
    static OPEN: Cell<isize> = const { Cell::new(0) };
    /// The font the text is drawn in, which has to outlive the control using it.
    static FONTS: RefCell<Option<Fonts>> = const { RefCell::new(None) };
}

/// Open the window over `owner`, or bring the open one forward.
pub fn show(owner: HWND) {
    let open = HWND(OPEN.get() as *mut c_void);
    if !open.is_invalid() {
        // SAFETY: `OPEN` is cleared when the window is destroyed, so this one is alive.
        unsafe {
            let _ = SetForegroundWindow(open);
        }
        return;
    }
    // SAFETY: every pointer passed lives to the end of its call, and Windows copies the text.
    // Failing to open an About window is no reason to fail the program, so errors are dropped.
    unsafe {
        let _ = open_window(owner);
    }
}

/// Whether `message` was the About window's — Escape closes it, as in every dialog.
pub fn took(message: &MSG) -> bool {
    let open = HWND(OPEN.get() as *mut c_void);
    // SAFETY: as above, a handle in `OPEN` is a live window.
    !open.is_invalid() && unsafe { IsDialogMessageW(open, message) }.as_bool()
}

unsafe fn open_window(owner: HWND) -> windows::core::Result<()> {
    // SAFETY: the caller's promise above covers every call here.
    unsafe {
        let instance = GetModuleHandleW(None)?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: instance.into(),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hbrBackground: HBRUSH((COLOR_WINDOW.0 + 1) as usize as *mut c_void),
            lpszClassName: w!("QuillAbout"),
            ..Default::default()
        };
        // Registering it a second time fails and changes nothing.
        let _ = RegisterClassW(&raw const class);

        let dpi = GetDpiForWindow(owner).max(96);
        let scaled = |pixels: i32| pixels * dpi as i32 / 96;
        let window = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("QuillAbout"),
            w!("About Quill"),
            WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_THICKFRAME,
            // Sized by `place` once the `EDIT` is there: `WM_SIZE` is what fits it to the window,
            // and a window already that size is not sent another.
            0,
            0,
            0,
            0,
            Some(owner),
            None,
            Some(instance.into()),
            None,
        )?;
        // An `EDIT` breaks lines at CRLF and draws a bare LF as nothing at all.
        let text: Vec<u16> = quill_core::third_party::about()
            .replace("\r\n", "\n")
            .replace('\n', "\r\n")
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let style = (ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32;
        let edit = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("EDIT"),
            PCWSTR::null(),
            WS_CHILD | WS_VISIBLE | WS_VSCROLL | WINDOW_STYLE(style),
            0,
            0,
            0,
            0,
            Some(window),
            None,
            Some(instance.into()),
            None,
        )?;
        let fonts = Fonts::new(dpi);
        SendMessageW(
            edit,
            WM_SETFONT,
            Some(WPARAM(fonts.text.0 as usize)),
            Some(LPARAM(1)),
        );
        FONTS.replace(Some(fonts));
        OPEN.set(window.0 as isize);
        place(owner, window, scaled(720), scaled(520));
        // Only now that it has its width: wrapped at none, the text is a row per character.
        SetWindowTextW(edit, PCWSTR(text.as_ptr()))?;
        let _ = SetFocus(Some(edit));
        Ok(())
    }
}

/// Over the owner's top left corner, and shown.
unsafe fn place(owner: HWND, window: HWND, width: i32, height: i32) {
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowRect, SWP_SHOWWINDOW};
    let mut rect = RECT::default();
    // SAFETY: both handles are live windows and `rect` outlives the call.
    unsafe {
        let _ = GetWindowRect(owner, &raw mut rect);
        let (x, y) = (rect.left + 32, rect.top + 32);
        let _ = SetWindowPos(
            window,
            None,
            x,
            y,
            width,
            height,
            SWP_NOZORDER | SWP_SHOWWINDOW,
        );
    }
}

extern "system" fn wndproc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // SAFETY: called by Windows with a live `hwnd`; the only child is the `EDIT`.
    unsafe {
        match message {
            WM_SIZE => {
                let mut rect = RECT::default();
                let _ = GetClientRect(hwnd, &raw mut rect);
                if let Ok(edit) = GetWindow(hwnd, GW_CHILD) {
                    let _ = SetWindowPos(edit, None, 0, 0, rect.right, rect.bottom, SWP_NOZORDER);
                }
            }
            WM_SETFOCUS => {
                if let Ok(edit) = GetWindow(hwnd, GW_CHILD) {
                    let _ = SetFocus(Some(edit));
                }
            }
            WM_COMMAND if (wparam.0 & 0xFFFF) as i32 == IDCANCEL.0 => {
                let _ = DestroyWindow(hwnd);
            }
            // The font stays for the next opening: the `EDIT` is destroyed after this message.
            WM_DESTROY => OPEN.set(0),
            _ => return DefWindowProcW(hwnd, message, wparam, lparam),
        }
        LRESULT(0)
    }
}
