//! The window around the pages: it can hide its title bar, and it places the
//! player and the side panel.
//!
//! The title bar is not switched off. Windows only gets told that the page
//! begins at the very top. So the window keeps everything else that Windows
//! does: the shadow, the round corners, snapping, resizing at the sides, and
//! the movement when it is minimised.

use crate::layout::{self, Place};
use std::{
    cell::{Cell, RefCell},
    ffi::c_void,
    rc::Rc,
};
use tao::{platform::windows::WindowExtWindows, window::Window};
use webview2_com::{
    FocusChangedEventHandler,
    Microsoft::Web::WebView2::Win32::{
        ICoreWebView2Controller, COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC,
    },
};
use windows::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
    Graphics::Gdi::ScreenToClient,
    UI::{
        HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow, GetSystemMetricsForDpi},
        Shell::{
            DefSubclassProc, RemoveWindowSubclass, SHAppBarMessage, SetWindowSubclass, ABE_BOTTOM,
            ABE_LEFT, ABE_RIGHT, ABE_TOP, ABM_GETAUTOHIDEBAR, APPBARDATA,
        },
        WindowsAndMessaging::{
            EnableMenuItem, GetClientRect, GetCursorPos, GetSystemMenu, GetWindowLongW, IsZoomed,
            PostMessageW, SetForegroundWindow, SetWindowPos, TrackPopupMenu, GWL_EXSTYLE,
            GWL_STYLE, HTCAPTION, HTCLIENT, HTTOP, MF_BYCOMMAND, MF_ENABLED, MF_GRAYED,
            NCCALCSIZE_PARAMS, SC_MAXIMIZE, SC_MOVE, SC_RESTORE, SC_SIZE, SIZE_MINIMIZED,
            SM_CXPADDEDBORDER, SM_CYSIZEFRAME, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
            SWP_NOSIZE, SWP_NOZORDER, TPM_RETURNCMD, TPM_RIGHTBUTTON, WINDOW_EX_STYLE,
            WINDOW_STYLE, WM_MOVE, WM_MOVING, WM_NCCALCSIZE, WM_NCHITTEST, WM_SETFOCUS, WM_SIZE,
            WM_SYSCOMMAND, WS_CAPTION,
        },
    },
};
use wry::{WebView, WebViewExtWindows};

const SUBCLASS_ID: usize = 0x5246;

struct State {
    frameless: Cell<bool>,
    player: ICoreWebView2Controller,
    panel: RefCell<Option<ICoreWebView2Controller>>,
    /// While true, the pages stay as they are although the window changes.
    held: Cell<bool>,
    /// Whether the panel takes its place beside the player.
    docked: Cell<bool>,
    /// Whether the keyboard was last in the panel and not in the player.
    in_panel: Rc<Cell<bool>>,
}

pub struct Frame {
    hwnd: HWND,
    state: Box<State>,
}

impl Frame {
    pub fn new(window: &Window, player: &WebView) -> Self {
        let hwnd = HWND(window.hwnd() as *mut c_void);
        let state = Box::new(State {
            frameless: Cell::new(false),
            player: player.controller(),
            panel: RefCell::new(None),
            held: Cell::new(false),
            docked: Cell::new(false),
            in_panel: Rc::default(),
        });
        note_focus(&state.player, &state.in_panel, false);
        unsafe {
            let data = &raw const *state as usize;
            let _ = SetWindowSubclass(hwnd, Some(listen), SUBCLASS_ID, data);
        }
        Self { hwnd, state }
    }

    /// Takes the title bar away, or brings it back. The window keeps its place.
    pub fn set_frameless(&self, on: bool) {
        if self.state.frameless.replace(on) == on {
            return;
        }
        let flags = SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
        unsafe {
            let _ = SetWindowPos(self.hwnd, None, 0, 0, 0, 0, flags);
        }
        arrange(self.hwnd, &self.state);
    }

    /// How many rows the page gains while there is no title bar.
    pub fn gained_rows(&self) -> u32 {
        if self.state.frameless.get() {
            title_bar(self.hwnd)
        } else {
            0
        }
    }

    pub fn set_panel(&self, panel: Option<&WebView>) {
        let panel = panel.map(|p| p.controller());
        if let Some(panel) = &panel {
            note_focus(panel, &self.state.in_panel, true);
        }
        let is_there = panel.is_some();
        *self.state.panel.borrow_mut() = panel;
        if is_there {
            arrange(self.hwnd, &self.state);
        }
    }

    /// Lets the window become the mini player while the page keeps its size.
    pub fn hold(&self, hold: bool) {
        self.state.held.set(hold);
    }

    pub fn set_docked(&self, docked: bool) {
        if self.state.docked.replace(docked) != docked {
            arrange(self.hwnd, &self.state);
        }
    }

    /// The menu that a right-click on a title bar opens.
    pub fn open_system_menu(&self) {
        unsafe {
            let menu = GetSystemMenu(self.hwnd, false);
            let mut at = POINT::default();
            if menu.is_invalid() || GetCursorPos(&mut at).is_err() {
                return;
            }
            let zoomed = IsZoomed(self.hwnd).as_bool();
            for (item, usable) in [
                (SC_RESTORE, zoomed),
                (SC_MOVE, !zoomed),
                (SC_SIZE, !zoomed),
                (SC_MAXIMIZE, !zoomed),
            ] {
                let state = if usable { MF_ENABLED } else { MF_GRAYED };
                let _ = EnableMenuItem(menu, item, MF_BYCOMMAND | state);
            }
            let _ = SetForegroundWindow(self.hwnd);
            let flags = TPM_RETURNCMD | TPM_RIGHTBUTTON;
            let chosen = TrackPopupMenu(menu, flags, at.x, at.y, None, self.hwnd, None);
            if chosen.0 != 0 {
                let _ = PostMessageW(
                    Some(self.hwnd),
                    WM_SYSCOMMAND,
                    WPARAM(chosen.0 as usize),
                    LPARAM(0),
                );
            }
        }
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        unsafe {
            let _ = RemoveWindowSubclass(self.hwnd, Some(listen), SUBCLASS_ID);
        }
    }
}

/// Remembers that this page has the keyboard whenever it gets it.
fn note_focus(controller: &ICoreWebView2Controller, in_panel: &Rc<Cell<bool>>, panel: bool) {
    let in_panel = in_panel.clone();
    let handler = FocusChangedEventHandler::create(Box::new(move |_, _| {
        in_panel.set(panel);
        Ok(())
    }));
    let mut token = 0;
    unsafe {
        let _ = controller.add_GotFocus(&handler, &mut token);
    }
}

fn scale(hwnd: HWND) -> f64 {
    f64::from(unsafe { GetDpiForWindow(hwnd) }.max(96)) / 96.0
}

fn client_size(hwnd: HWND) -> (i32, i32) {
    let mut rect = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut rect);
    }
    (rect.right, rect.bottom)
}

/// The height of the title bar with the edge above it.
fn title_bar(hwnd: HWND) -> u32 {
    let mut rect = RECT::default();
    unsafe {
        let style = WINDOW_STYLE(GetWindowLongW(hwnd, GWL_STYLE) as u32);
        let extra = WINDOW_EX_STYLE(GetWindowLongW(hwnd, GWL_EXSTYLE) as u32);
        let _ = AdjustWindowRectExForDpi(&mut rect, style, false, extra, GetDpiForWindow(hwnd));
    }
    rect.top.unsigned_abs()
}

/// The part of the window's edge that can be pulled to resize it.
fn edge(hwnd: HWND) -> i32 {
    unsafe {
        let dpi = GetDpiForWindow(hwnd);
        GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi)
    }
}

/// Puts the player and the panel in their places.
fn arrange(hwnd: HWND, state: &State) {
    let size = client_size(hwnd);
    if state.held.get() || size.0 < 1 || size.1 < 1 {
        return;
    }
    let docked = state.docked.get();
    let (player, side) = layout::places(size, scale(hwnd), docked);
    put(&state.player, player);
    let panel = state.panel.borrow().clone();
    if let Some(panel) = panel {
        put(&panel, side);
    }
}

fn put(controller: &ICoreWebView2Controller, place: Place) {
    let mut holder = HWND::default();
    unsafe {
        let _ = controller.SetBounds(RECT {
            left: 0,
            top: 0,
            right: place.width,
            bottom: place.height,
        });
        if controller.ParentWindow(&mut holder).is_ok() {
            let _ = SetWindowPos(
                holder,
                None,
                place.x,
                place.y,
                place.width,
                place.height,
                SWP_NOACTIVATE | SWP_NOZORDER,
            );
        }
    }
}

/// Whether a taskbar that hides itself waits at this edge of the screen.
fn hidden_bar(edge: u32) -> bool {
    let mut data = APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        uEdge: edge,
        ..Default::default()
    };
    unsafe { SHAppBarMessage(ABM_GETAUTOHIDEBAR, &mut data) != 0 }
}

unsafe extern "system" fn listen(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    data: usize,
) -> LRESULT {
    // SAFETY: `Frame` owns the state and removes this function before freeing it.
    let state = unsafe { &*(data as *const State) };
    let next = || unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
    let has_caption =
        || unsafe { GetWindowLongW(hwnd, GWL_STYLE) as u32 & WS_CAPTION.0 == WS_CAPTION.0 };
    match message {
        WM_NCCALCSIZE if wparam.0 != 0 && state.frameless.get() && has_caption() => {
            // SAFETY: Windows passes this structure whenever wparam is not zero.
            let page = unsafe { &mut (*(lparam.0 as *mut NCCALCSIZE_PARAMS)).rgrc[0] };
            let top = page.top;
            let answer = next();
            if answer.0 != 0 {
                return answer;
            }
            page.top = top;
            if unsafe { IsZoomed(hwnd) }.as_bool() {
                // A maximised window is a little larger than the screen on each side.
                page.top += edge(hwnd);
                // A window that covers all of it would keep a hidden taskbar away.
                page.top += i32::from(hidden_bar(ABE_TOP));
                page.bottom -= i32::from(hidden_bar(ABE_BOTTOM));
                page.left += i32::from(hidden_bar(ABE_LEFT));
                page.right -= i32::from(hidden_bar(ABE_RIGHT));
            }
            LRESULT(0)
        }
        // Only for the moment before the pages have their places. They cover it all.
        WM_NCHITTEST if state.frameless.get() => {
            let answer = next();
            if answer.0 != HTCLIENT as isize {
                return answer;
            }
            let mut at = POINT {
                x: i32::from(lparam.0 as i16),
                y: i32::from((lparam.0 >> 16) as i16),
            };
            unsafe {
                let _ = ScreenToClient(hwnd, &mut at);
            }
            let pulls = at.y < edge(hwnd) / 2 && !unsafe { IsZoomed(hwnd) }.as_bool();
            LRESULT(if pulls { HTTOP } else { HTCAPTION } as isize)
        }
        WM_SIZE if wparam.0 != SIZE_MINIMIZED as usize => {
            let answer = next();
            arrange(hwnd, state);
            answer
        }
        // Back from another window: the keyboard returns to where it was.
        WM_SETFOCUS => {
            let in_panel = state.docked.get() && state.in_panel.get();
            let panel = state.panel.borrow().clone().filter(|_| in_panel);
            let answer = next();
            unsafe {
                let _ = panel
                    .as_ref()
                    .unwrap_or(&state.player)
                    .MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
            }
            answer
        }
        // Menus and tooltips of the pages ask where the window is.
        WM_MOVE | WM_MOVING => {
            unsafe {
                let _ = state.player.NotifyParentWindowPositionChanged();
                let panel = state.panel.borrow().clone();
                if let Some(panel) = panel {
                    let _ = panel.NotifyParentWindowPositionChanged();
                }
            }
            next()
        }
        _ => next(),
    }
}
