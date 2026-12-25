#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod bridge;
mod cover;
mod discord;
mod font;
mod layout;
mod log;
mod lyrics;
mod nav;
mod page;
mod panel;
mod platform;
mod remote;
mod settings;
mod timing;
mod tray;
mod update;
mod web;

use app::App;
use log::log;
use settings::Settings;
use std::{error::Error, sync::Arc};
use tao::{
    dpi::{LogicalSize, PhysicalPosition},
    event::{Event, StartCause},
    event_loop::{ControlFlow, EventLoop, EventLoopBuilder},
    window::{Icon, Theme, Window, WindowBuilder},
};
use tray::Tray;
use tray_icon::{menu::MenuEvent, MouseButton, MouseButtonState, TrayIconEvent};
use wry::WebContext;

pub const ICON_RGBA: &[u8] = include_bytes!("../assets/icon-64.rgba");
pub const ICON_SIZE: u32 = 64;

pub enum UserEvent {
    Player(bridge::Message),
    /// From a taskbar button or a system-wide shortcut.
    Command(bridge::Command),
    /// A phone wants something.
    Phone(remote::Order),
    /// The page moved to another site, or back to the player.
    Page(String),
    Open(String),
    Menu(MenuEvent),
    TrayClicked,
    SecondLaunch,
    Fullscreen(bool),
    /// The page ended by itself and has to be loaded again.
    Crashed,
    /// The mini window was resized or minimised.
    Resized,
    /// The side panel wants something.
    Panel(panel::Ask),
    /// The colours of the cover at this address.
    Cover(String, Option<cover::Colours>),
    Lyrics(lyrics::Song, lyrics::Lyrics),
    Discord(discord::Status),
    /// A phone connected for the first time.
    PhoneSeen,
    /// The name phones can use for this PC, if there is one.
    PhoneName(Option<String>),
    Update(update::Status),
    /// Another copy of the app is taking over.
    HandOver,
}

fn main() {
    log::start();
    let hidden = std::env::args().any(|a| a == "--hidden");
    let Some(instance) = platform::Instance::claim(hidden) else {
        return;
    };
    log(format_args!(
        "version {} starting",
        env!("CARGO_PKG_VERSION")
    ));
    if !platform::runtime_ready() {
        return;
    }
    if let Err(error) = run(instance, hidden) {
        platform::show_error(&format!("Rustube Music could not start.\n\n{error}"));
    }
}

fn run(instance: platform::Instance, start_hidden: bool) -> Result<(), Box<dyn Error>> {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let data_dir = settings::data_dir();
    let mut settings = Settings::load(&data_dir.join("settings.json"));
    if let Some(monitor) = event_loop.primary_monitor() {
        let size = monitor.size().to_logical::<f64>(monitor.scale_factor());
        settings.fit_to(size.width, size.height);
    }

    let window = build_window(&event_loop, &settings, !start_hidden)?;
    platform::style_window(&window);
    log(format_args!(
        "window open, monitor at {:?} Hz",
        platform::refresh_rate(&window)
    ));

    let mut context = WebContext::new(Some(data_dir.join("WebView2")));
    let webview = web::build(&window, &mut context, &proxy)?;
    log(format_args!("web view ready"));
    let tray = Tray::new(&settings)?;

    let p = proxy.clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |e| {
        let _ = p.send_event(UserEvent::Menu(e));
    })));
    let p = proxy.clone();
    TrayIconEvent::set_event_handler(Some(move |e| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = e
        {
            let _ = p.send_event(UserEvent::TrayClicked);
        }
    }));
    let (show, quit) = (proxy.clone(), proxy.clone());
    instance.listen(
        move || {
            let _ = show.send_event(UserEvent::SecondLaunch);
        },
        move || {
            let _ = quit.send_event(UserEvent::HandOver);
        },
    );

    let mut app = App::new(
        window,
        webview,
        tray,
        proxy,
        settings,
        data_dir,
        !start_hidden,
    );

    event_loop.run(move |event, _, flow| {
        let quit = match event {
            Event::UserEvent(event) => app.on_user_event(event, &mut context),
            Event::WindowEvent { event, .. } => app.on_window_event(event),
            Event::LoopDestroyed => {
                app.finish();
                return;
            }
            // A timer that `tick` asked for.
            Event::NewEvents(StartCause::Init | StartCause::ResumeTimeReached { .. }) => false,
            _ => return, // nothing that changes the app
        };
        let next = app.tick();
        *flow = if quit {
            ControlFlow::Exit
        } else {
            next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil)
        };
    })
}

fn build_window(
    event_loop: &EventLoop<UserEvent>,
    settings: &Settings,
    visible: bool,
) -> Result<Window, Box<dyn Error>> {
    let builder = match platform::with_icons(WindowBuilder::new()) {
        Some(builder) => builder,
        None => WindowBuilder::new().with_window_icon(Some(Icon::from_rgba(
            ICON_RGBA.to_vec(),
            ICON_SIZE,
            ICON_SIZE,
        )?)),
    };
    let mut builder = builder
        .with_title("Rustube Music")
        .with_theme(Some(Theme::Dark))
        .with_background_color((3, 3, 3, 255))
        .with_inner_size(LogicalSize::new(settings.width, settings.height))
        .with_min_inner_size(LogicalSize::new(settings::MIN_WIDTH, settings::MIN_HEIGHT))
        .with_maximized(settings.maximized)
        .with_visible(visible);
    if let Some((x, y)) = settings.position {
        if app::on_screen(event_loop.available_monitors(), (x, y)) {
            builder = builder.with_position(PhysicalPosition::new(x, y));
        }
    }
    Ok(builder.build(event_loop)?)
}
