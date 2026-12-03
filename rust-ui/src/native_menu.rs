#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextMenuAction {
    Cut,
    Copy,
    Paste,
    SelectAll,
}

#[cfg(windows)]
mod win32 {
    use super::ContextMenuAction;
    use std::ffi::c_void;
    use std::ptr;

    type HMENU = *mut c_void;
    type HWND = *mut c_void;
    type HANDLE = *mut c_void;

    #[repr(C)]
    struct POINT {
        x: i32,
        y: i32,
    }

    const MF_STRING: u32 = 0x0000_0000;
    const MF_SEPARATOR: u32 = 0x0000_0800;
    const MF_GRAYED: u32 = 0x0000_0001;
    const TPM_RETURNCMD: u32 = 0x0100;
    const TPM_RIGHTBUTTON: u32 = 0x0002;
    const CF_UNICODETEXT: u32 = 13;

    const ID_CUT: usize = 1001;
    const ID_COPY: usize = 1002;
    const ID_PASTE: usize = 1003;
    const ID_SELECT_ALL: usize = 1004;

    #[link(name = "user32")]
    extern "system" {
        fn CreatePopupMenu() -> HMENU;
        fn AppendMenuW(hMenu: HMENU, uFlags: u32, uIDNewItem: usize, lpNewItem: *const u16) -> i32;
        fn TrackPopupMenu(
            hMenu: HMENU,
            uFlags: u32,
            x: i32,
            y: i32,
            nReserved: i32,
            hWnd: HWND,
            prcRect: *const c_void,
        ) -> i32;
        fn DestroyMenu(hMenu: HMENU) -> i32;
        fn GetCursorPos(lpPoint: *mut POINT) -> i32;
        fn GetActiveWindow() -> HWND;
        fn GetForegroundWindow() -> HWND;
        fn SetForegroundWindow(hWnd: HWND) -> i32;
        fn OpenClipboard(hWndNewOwner: HWND) -> i32;
        fn GetClipboardData(uFormat: u32) -> HANDLE;
        fn CloseClipboard() -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalLock(hMem: HANDLE) -> *const c_void;
        fn GlobalUnlock(hMem: HANDLE) -> i32;
    }

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn read_clipboard_text() -> Option<String> {
        unsafe {
            if OpenClipboard(ptr::null_mut()) == 0 {
                return None;
            }
            let handle = GetClipboardData(CF_UNICODETEXT);
            let result = if !handle.is_null() {
                let ptr = GlobalLock(handle) as *const u16;
                if !ptr.is_null() {
                    let mut len = 0usize;
                    while *ptr.add(len) != 0 {
                        len += 1;
                    }
                    let slice = std::slice::from_raw_parts(ptr, len);
                    let text = String::from_utf16_lossy(slice);
                    GlobalUnlock(handle);
                    Some(text)
                } else {
                    None
                }
            } else {
                None
            };
            CloseClipboard();
            result
        }
    }

    pub fn show_editable_menu(has_selection: bool, can_paste: bool) -> Option<ContextMenuAction> {
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return None;
            }
            let cut_w = to_wide("剪切(&T)\tCtrl+X");
            let copy_w = to_wide("复制(&C)\tCtrl+C");
            let paste_w = to_wide("粘贴(&P)\tCtrl+V");
            let all_w = to_wide("全选(&A)\tCtrl+A");

            let sel_flag = if has_selection { MF_STRING } else { MF_STRING | MF_GRAYED };
            let paste_flag = if can_paste { MF_STRING } else { MF_STRING | MF_GRAYED };

            AppendMenuW(menu, sel_flag, ID_CUT, cut_w.as_ptr());
            AppendMenuW(menu, sel_flag, ID_COPY, copy_w.as_ptr());
            AppendMenuW(menu, paste_flag, ID_PASTE, paste_w.as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
            AppendMenuW(menu, MF_STRING, ID_SELECT_ALL, all_w.as_ptr());

            let cmd = track_at_cursor(menu);
            DestroyMenu(menu);

            match cmd as usize {
                ID_CUT => Some(ContextMenuAction::Cut),
                ID_COPY => Some(ContextMenuAction::Copy),
                ID_PASTE => Some(ContextMenuAction::Paste),
                ID_SELECT_ALL => Some(ContextMenuAction::SelectAll),
                _ => None,
            }
        }
    }

    pub fn show_readonly_menu(has_selection: bool, has_transcript: bool) -> Option<ContextMenuAction> {
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return None;
            }
            let copy_w = to_wide("复制(&C)\tCtrl+C");
            let all_w = to_wide("全选(&A)\tCtrl+A");

            let copy_flag = if has_selection { MF_STRING } else { MF_STRING | MF_GRAYED };
            let all_flag = if has_transcript { MF_STRING } else { MF_STRING | MF_GRAYED };

            AppendMenuW(menu, copy_flag, ID_COPY, copy_w.as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
            AppendMenuW(menu, all_flag, ID_SELECT_ALL, all_w.as_ptr());

            let cmd = track_at_cursor(menu);
            DestroyMenu(menu);

            match cmd as usize {
                ID_COPY => Some(ContextMenuAction::Copy),
                ID_SELECT_ALL => Some(ContextMenuAction::SelectAll),
                _ => None,
            }
        }
    }

    unsafe fn track_at_cursor(menu: HMENU) -> i32 {
        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        let mut hwnd = GetActiveWindow();
        if hwnd.is_null() {
            hwnd = GetForegroundWindow();
        }
        if !hwnd.is_null() {
            SetForegroundWindow(hwnd);
        }
        TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, hwnd, ptr::null())
    }
}

#[cfg(not(windows))]
mod win32 {
    use super::ContextMenuAction;
    pub fn read_clipboard_text() -> Option<String> { None }
    pub fn show_editable_menu(_has_selection: bool, _can_paste: bool) -> Option<ContextMenuAction> { None }
    pub fn show_readonly_menu(_has_selection: bool, _has_transcript: bool) -> Option<ContextMenuAction> { None }
}

pub use win32::{read_clipboard_text, show_editable_menu, show_readonly_menu};
