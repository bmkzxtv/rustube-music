//! Taskbar buttons and system-wide shortcuts. Both arrive as window messages,
//! so this file listens in on the main window.

use crate::bridge::Command;
use std::{
    cell::{Cell, RefCell},
    ffi::c_void,
};
use tao::{platform::windows::WindowExtWindows, window::Window};
use windows::{
    core::w,
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER},
        UI::{
            Input::KeyboardAndMouse::{
                RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL,
                MOD_NOREPEAT, VIRTUAL_KEY, VK_DOWN, VK_LEFT, VK_P, VK_RIGHT, VK_UP,
            },
            Shell::{
                DefSubclassProc, ITaskbarList3, RemoveWindowSubclass, SetWindowSubclass,
                TaskbarList, THBF_ENABLED, THBN_CLICKED, THB_FLAGS, THB_ICON, THB_TOOLTIP,
                THUMBBUTTON,
            },
            WindowsAndMessaging::{
                CreateIcon, DestroyIcon, RegisterWindowMessageW, HICON, WM_COMMAND, WM_HOTKEY,
                WM_SIZE,
            },
        },
    },
};

const SUBCLASS_ID: usize = 0x5255;
const GLYPHS: &[u8] = include_bytes!("../../assets/taskbar-32.rgba");
const GLYPH: usize = 32;

/// Taskbar buttons, left to right.
const BUTTONS: [(u32, Command); 3] = [
    (1, Command::Previous),
    (2, Command::Toggle),
    (3, Command::Next),
];

/// Shortcuts that work in every program. The flag allows holding the key down.
const SHORTCUTS: [(i32, VIRTUAL_KEY, bool, &str, Command); 5] = [
    (1, VK_P, false, "Ctrl+Alt+P", Command::Toggle),
    (2, VK_RIGHT, false, "Ctrl+Alt+Right", Command::Next),
    (3, VK_LEFT, false, "Ctrl+Alt+Left", Command::Previous),
    (4, VK_UP, true, "Ctrl+Alt+Up", Command::Volume(4)),
    (5, VK_DOWN, true, "Ctrl+Alt+Down", Command::Volume(-4)),
];

struct Hook {
    taskbar_created: u32,
    on_command: Box<dyn Fn(Command)>,
    on_resize: Box<dyn Fn()>,
    /// While true, the page is not told that the window changed size.
    hold_page_size: Cell<bool>,
    buttons: RefCell<Buttons>,
}

struct Buttons {
    taskbar: Option<ITaskbarList3>,
    /// Previous, play, pause, next.
    icons: [HICON; 4],
    playing: bool,
}

pub struct Shell {
    hwnd: HWND,
    hook: Box<Hook>,
}

impl Shell {
    pub fn new(
        window: &Window,
        on_command: impl Fn(Command) + 'static,
        on_resize: impl Fn() + 'static,
    ) -> Self {
        let hwnd = HWND(window.hwnd() as *mut c_void);
        let taskbar = unsafe {
            CoCreateInstance::<_, ITaskbarList3>(&TaskbarList, None, CLSCTX_INPROC_SERVER)
                .and_then(|t| t.HrInit().map(|()| t))
                .ok()
        };
        let hook = Box::new(Hook {
            taskbar_created: unsafe { RegisterWindowMessageW(w!("TaskbarButtonCreated")) },
            on_command: Box::new(on_command),
            on_resize: Box::new(on_resize),
            hold_page_size: Cell::new(false),
            buttons: RefCell::new(Buttons {
                taskbar,
                icons: std::array::from_fn(glyph),
                playing: false,
            }),
        });
        unsafe {
            let data = &raw const *hook as usize;
            let _ = SetWindowSubclass(hwnd, Some(listen), SUBCLASS_ID, data);
        }
        // The taskbar button may already exist. If not, a message will say when.
        hook.buttons.borrow().add(hwnd);
        Self { hwnd, hook }
    }

    /// Lets the window become small while the page inside keeps its size.
    pub fn hold_page_size(&self, hold: bool) {
        self.hook.hold_page_size.set(hold);
    }

    pub fn set_playing(&self, playing: bool) {
        let mut buttons = self.hook.buttons.borrow_mut();
        if buttons.playing != playing {
            buttons.playing = playing;
            buttons.update(self.hwnd);
        }
    }

    /// Turns the shortcuts on or off. Returns the ones another program has.
    pub fn set_shortcuts(&self, on: bool) -> Vec<&'static str> {
        let mut taken = Vec::new();
        for (id, key, repeats, name, _) in SHORTCUTS {
            unsafe {
                let _ = UnregisterHotKey(Some(self.hwnd), id);
                let mut modifiers = MOD_CONTROL | MOD_ALT;
                if !repeats {
                    modifiers |= MOD_NOREPEAT;
                }
                let modifiers: HOT_KEY_MODIFIERS = modifiers;
                if on && RegisterHotKey(Some(self.hwnd), id, modifiers, u32::from(key.0)).is_err() {
                    taken.push(name);
                }
            }
        }
        taken
    }
}

impl Drop for Shell {
    fn drop(&mut self) {
        self.set_shortcuts(false);
        unsafe {
            let _ = RemoveWindowSubclass(self.hwnd, Some(listen), SUBCLASS_ID);
            for icon in self.hook.buttons.borrow().icons {
                let _ = DestroyIcon(icon);
            }
        }
    }
}

impl Buttons {
    fn list(&self) -> [THUMBBUTTON; 3] {
        let (toggle_icon, toggle_name) = if self.playing {
            (self.icons[2], "Pause")
        } else {
            (self.icons[1], "Play")
        };
        let looks = [
            (self.icons[0], "Previous"),
            (toggle_icon, toggle_name),
            (self.icons[3], "Next"),
        ];
        std::array::from_fn(|i| {
            let mut button = THUMBBUTTON {
                dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS,
                iId: BUTTONS[i].0,
                hIcon: looks[i].0,
                dwFlags: THBF_ENABLED,
                ..Default::default()
            };
            for (to, from) in button.szTip.iter_mut().zip(looks[i].1.encode_utf16()) {
                *to = from;
            }
            button
        })
    }

    fn add(&self, hwnd: HWND) {
        if let Some(taskbar) = &self.taskbar {
            let _ = unsafe { taskbar.ThumbBarAddButtons(hwnd, &self.list()) };
        }
    }

    fn update(&self, hwnd: HWND) {
        if let Some(taskbar) = &self.taskbar {
            let _ = unsafe { taskbar.ThumbBarUpdateButtons(hwnd, &self.list()) };
        }
    }
}

fn glyph(index: usize) -> HICON {
    let size = GLYPH * GLYPH * 4;
    let mut pixels = GLYPHS[index * size..(index + 1) * size].to_vec();
    for p in pixels.chunks_exact_mut(4) {
        p.swap(0, 2); // RGBA to BGRA
    }
    // One bit per pixel. All zero leaves the shape to the picture's own alpha.
    let mask = [0u8; GLYPH * GLYPH / 8];
    unsafe {
        CreateIcon(
            None,
            GLYPH as i32,
            GLYPH as i32,
            1,
            32,
            mask.as_ptr(),
            pixels.as_ptr(),
        )
        .unwrap_or_default()
    }
}

unsafe extern "system" fn listen(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    data: usize,
) -> LRESULT {
    // SAFETY: `Shell` owns the hook and removes this function before freeing it.
    let hook = unsafe { &*(data as *const Hook) };
    match message {
        WM_COMMAND if (wparam.0 >> 16) as u32 == THBN_CLICKED => {
            let id = (wparam.0 & 0xFFFF) as u32;
            if let Some((_, command)) = BUTTONS.iter().find(|(known, _)| *known == id) {
                (hook.on_command)(command.clone());
                return LRESULT(0);
            }
        }
        // Stopping here keeps the news from tao and wry, which would resize the page.
        WM_SIZE if hook.hold_page_size.get() => {
            (hook.on_resize)();
            return LRESULT(0);
        }
        WM_HOTKEY => {
            let id = wparam.0 as i32;
            if let Some((.., command)) = SHORTCUTS.iter().find(|(known, ..)| *known == id) {
                (hook.on_command)(command.clone());
                return LRESULT(0);
            }
        }
        // Sent again each time the window returns from the tray.
        m if m == hook.taskbar_created => {
            if let Ok(buttons) = hook.buttons.try_borrow() {
                buttons.add(hwnd);
            }
        }
        _ => {}
    }
    unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}
