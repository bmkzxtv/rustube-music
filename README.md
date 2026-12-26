<img src="assets/logo.svg" width="112" alt="">

# Rustube Music

A small Windows app, written in Rust, that runs the official YouTube Music web
player in its own window. It is the same idea as Rustify for Spotify: no
Electron and no bundled browser, only the WebView2 engine Windows already has.

Made by [Faisal Al-Mutairi](https://github.com/bmkzxtv), Claude and Gemini.

Unofficial. Not affiliated with Google or YouTube.

## Install it

Open `Rustube-Music-Setup-<version>.exe`. It installs for your Windows account only, so
it does not ask for administrator rights. To run it without installing, unzip the
folder instead, keep `WebView2Loader.dll` next to `rustube-music.exe`, and open that.

Neither is code-signed, so Windows SmartScreen may warn about them the first time.

## What it does

- **One top bar**: YouTube Music's own bar has the window's buttons and drags the window. On
  Google's sign-in page, while loading, or if YouTube changes its bar, the normal title bar
  is back, so there is always a way to close the window and to see whose page it is.
- **Side panel** beside the player with everything in one place: sleep timer, equaliser,
  switches, phone, appearance and updates. The sliders button at the top right opens it.
- **Two looks**: Black frame leaves YouTube Music as it is, with black bars around it.
  Floating tidies it up: a slim menu, one rounded card, and a small player that floats above
  it, on a picture made from the song's cover. The player shows shuffle, repeat, like and the
  song's menu when the mouse is on it. Under Library are your playlists with their covers:
  a click opens one, its play button starts it. The menu button at the top left brings
  YouTube's wide menu. The blur can be off, reduced or full.
- Remembers your sign-in, window size and position.
- Keeps playing from the tray when you close the window. You can turn this off.
- **Now Playing**: click the cover in the player for a screen with a large cover, or the
  video, and beside it the lyrics or the songs that follow. Esc or the arrow closes it.
  Drag songs to change their order. YouTube's other tabs appear when the mouse is on the tabs.
- **Lyrics** (Ctrl+L) that follow the song, from LRCLIB. Click a line to jump to it,
  and use Earlier and Later if a video starts sooner or later than the album version.
  The PC and your phone remember this together, for each song.
- **Mini player** (Ctrl+M) that stays above other windows: a small strip, or a square that is
  all cover and shows its buttons when the mouse is on it. Choose under Appearance. Drag it
  anywhere, turn the mouse wheel over it for the volume, and like the song from it.
  Ctrl+M, Esc or a double-click brings the full window back.
- **Song names in Arabic**, if you want: Arabic songs, albums and artists are written in Arabic,
  while the menu stays as it is. The switch is under Appearance.
- **Equaliser** with ten bands, presets, and room for your own.
- **Phone control**: scan a QR code and use YouTube Music on your phone while it plays on the PC: Home,
  Explore, Library, search, albums, artists, playlists, the queue, lyrics and the player. Same network only.
  The phone opens `rustube.local`, which stays right when the router gives the PC another address.
  Tap the cover to play or pause, swipe it to change song, pull the player down to close it.
  Covers, colours and pages move with your finger, or hold still if the phone asks for less motion.
  The menu at its top right has the sleep timer and the equaliser presets.
- **Discord status**: shows the song as "Listening to". Off until you turn it
  on. With an application ID of your own it can carry another name.
- **Automatic updates** from this project's GitHub releases. One switch turns them off.
- **Taskbar buttons**: previous, play/pause and next when you point at the icon.
- **Sleep timer**: 15 minutes to 2 hours with a gentle fade, or the end of this song.
- **Shortcuts in every app**, off until you turn them on in the side panel:

  | Keys | Action |
  | --- | --- |
  | Ctrl+Alt+P | Play or pause |
  | Ctrl+Alt+Right / Left | Next / previous |
  | Ctrl+Alt+Up / Down | Volume |

- Keyboard media keys and the Windows media panel work through WebView2.
- Slim scrollbars that stay out of the way, and real full screen for videos.
- Starting it again brings back the open window. Starting a newer version replaces
  the older one.
- Opens links to other sites in your normal browser.
- Checks that YouTube's page still has everything Rustube Music needs. If something is
  gone, Updates in the side panel says what may not work.

Playback, the sleep timer and the settings are also in the tray icon's menu (right-click).

## How it saves memory

| Window | What happens |
| --- | --- |
| Open | Full speed |
| Hidden or minimised | Drawing stops and WebView2 is asked to give memory back |

The picture behind the Floating look is worked out once for each song, not while the window
draws. A side panel that stays closed for a minute and a half gives its memory back.

The page itself keeps running, so your phone, the media keys and the tray can start
the music at any time.

## Limits

- Without Premium, ads play as they do on the website. There is no ad blocker or downloader.
- Google sometimes refuses sign-in inside embedded browsers ("This browser or app
  may not be secure"). Rustube Music does not try to get around that check.
- Windows 10 and 11, 64-bit.

## Privacy

There is no telemetry, and these are all off until you use them:

- Opening lyrics sends the song's name, artist and length to lrclib.net.
- Discord status goes to the Discord app on this PC, which shows it to others.
- Phone control opens a small web server on your network (ports 47810 and, if it is free, 80)
  and answers when a device on it asks who `rustube.local` is. A phone needs
  the key in the QR code. It can control playback and see what the player shows you, such as
  Home and your Library, but nothing else on the PC. The connection is not encrypted, so use it
  on a network you trust.
- Updates ask api.github.com about this repository. The installer is only
  used if its checksum matches the one GitHub lists.

Sign-in happens on Google's own page, and the window title
shows the address of any page that is not the player. Rustube Music only receives
what is playing and your queue from the page, and the pages your phone opens. Everything is stored in
`%LOCALAPPDATA%\Rustube Music`. Delete that folder to sign out and reset the app.

Until version 0.7 the app was called Rustune. The installer replaces it and keeps your
sign-in and settings. Phones have to scan the code once more.

## Build from source

On Windows, with [Rust](https://rustup.rs) and the Visual Studio C++ build tools:

    cargo build --release

The result is `target\release\rustube-music.exe`. This build has the loader built in, so
it does not need the DLL. On Linux, `installer/build.sh` makes both the program and
its installer.

## Publish an update

1. Raise `version` in `Cargo.toml`, for example to 0.9.4.
2. On GitHub, make a release with the tag `v0.9.4`. The installer has to be attached as
   `Rustube-Music-Setup-0.9.4.exe`. Until it is there, copies of the app wait for it.

Every copy from 0.8.0 on finds it within half a day, with nothing to type in. If you
publish your own version, put your repository in `SOURCE` in `src/update.rs`.

## Tests

    cargo test                      # everything written in Rust, with a real phone connection
    python tests/bridge_test.py     # the page script, in Chromium (needs playwright)
    python tests/phone_test.py      # the phone page at real screen sizes
    python tests/panel_test.py      # the side panel
    python tests/frame_test.py      # the top bar as a title bar
    python tests/floating_test.py   # the Floating look at many window sizes
    python tests/now_test.py        # the Now Playing screen in both looks
    python tests/names_test.py      # song names in Arabic

## Finding problems

Put a file named `debug.txt` containing `on` next to `rustube-music.exe` and start the
app again. It writes `debug.log` there with timings, memory changes and frame
rates. It contains no song names or account details. Change `on` to `off` when done.

## Code map

| File | Job |
| --- | --- |
| `src/main.rs` | Start-up |
| `src/app/` | Reacts to the window, menu and player, and runs the extras |
| `src/web.rs`, `src/nav.rs` | Creates the web view and limits what pages may do |
| `src/page/` | The script inside the page: controls, mini player, lyrics, equaliser, and the check for changes |
| `src/page/floating.js`, `src/page/playlists.js` | The Floating look: style on top of YouTube's own page, and the playlists in its slim menu |
| `src/page/now.js` | The Now Playing screen: YouTube's own player page, laid out anew |
| `src/page/names.js` | Asks YouTube for the names of songs in Arabic, and for the English ones that lyrics are found by |
| `src/bridge.rs` | Messages between the page and the app |
| `src/panel/` | The side panel, a page of its own that YouTube's page cannot reach |
| `src/cover.rs`, `src/font.rs`, `src/layout.rs` | The cover's colours and blurred picture, the typeface, and where the two pages lie |
| `src/remote/` | The phone's server, its name on the network, and its page (`phone.html`, `.css`, `.js`) |
| `src/lyrics.rs`, `src/timing.rs`, `src/discord.rs`, `src/update.rs` | One extra each |
| `src/tray.rs` | The menu |
| `src/platform/` | The window's frame, WebView2, registry, taskbar, network and other Windows calls |
| `installer/` | The Windows installer |

MIT licence.
