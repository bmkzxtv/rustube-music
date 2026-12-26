// Part of the script that runs inside the YouTube Music page. See mod.rs.

// The Now Playing screen: YouTube's own player page, laid out anew. The cover or
// the video, the name, the buttons and the list of songs stay YouTube's, so its
// menus, links and dragging songs about work as ever. The tabs, the lyrics and
// the two times are ours and lie above it. If YouTube renames a part that this
// needs, its page opens in its normal look.

const nowStyle = sheet(`
html:is(.rustube-now, .rustube-leaving) {
  /* Everything hangs on the size of the cover, and that on the window. */
  --np-edge: clamp(24px, 6.875vw, 160px); --np-gap: var(--np-edge); --np-foot: 122px;
  --np-art: min(100vh - 360px, 36vw, 800px); --np-wide: var(--np-art);
  --np-side: min(1000px, 100vw - 2 * var(--np-edge) - var(--np-gap) - var(--np-wide));
  --np-x: calc((100vw - var(--np-wide) - var(--np-gap) - var(--np-side)) / 2);
  --np-y: calc(52px + (100vh - 266px - var(--np-art)) * .4);
  --np-side-x: calc(var(--np-x) + var(--np-wide) + var(--np-gap)); --np-side-y: var(--np-y);
  --np-middle: 50vw; --np-words: clamp(22px, var(--np-side) * .052, 44px); --np-name: 32px;
  --np-soft: rgba(255, 255, 255, .72);
  scrollbar-width: none;

  &.rustube-video { --np-wide: min(46vw, (100vh - 360px) * 16 / 9, 1200px); --np-art: calc(var(--np-wide) * 9 / 16); }
  @media (max-width: 860px), (max-height: 600px) {
    --np-edge: 32px; --np-art: 128px; --np-wide: 128px; --np-side: calc(100vw - 64px); --np-foot: 112px;
    --np-x: 32px; --np-y: 64px; --np-side-x: 32px; --np-side-y: 212px; --np-name: 28px;
    &.rustube-video { --np-wide: 228px; --np-art: 128px; }
  }
  @media (max-width: 520px) { --np-edge: 20px; --np-x: 20px; --np-side-x: 20px; --np-side: calc(100vw - 40px); --np-name: 22px; &.rustube-video { --np-wide: 171px; --np-art: 96px; } }
  @media (max-height: 520px) { --np-y: 56px; --np-side-y: 194px; }
  /* Onto the monitor's own pixels, or the icons' edges would be soft. */
  @supports (width: round(1px, 1px)) {
    --np-dot: calc(1px / var(--rustube-dots, 1));
    --np-left: round(var(--np-x), var(--np-dot)); --np-top: round(var(--np-y), var(--np-dot)); --np-mid: round(var(--np-middle), var(--np-dot));
    --np-width: round(var(--np-wide), var(--np-dot)); --np-height: round(var(--np-art), var(--np-dot));
  }
  @supports not (width: round(1px, 1px)) { --np-left: var(--np-x); --np-top: var(--np-y); --np-mid: var(--np-middle); --np-width: var(--np-wide); --np-height: var(--np-art); }

  & :is(ytmusic-player-page, ytmusic-player-bar) * { font-family: Rubik, 'Segoe UI', sans-serif !important; }

  /* YouTube slides this page up and down by itself. */
  & ytmusic-app-layout > ytmusic-player-page.ytmusic-app {
    top: 0 !important; left: 0 !important; z-index: 6; width: 100vw; height: 100vh !important; box-sizing: border-box; padding: 0; overflow: hidden; background: #000 !important;
  }
  &.rustube-floating ytmusic-app-layout > ytmusic-player-page.ytmusic-app {
    background: var(--rustube-grain) 0 0 / calc(128px / var(--rustube-dots, 1)), linear-gradient(rgba(0, 0, 0, .45) 0 0), var(--rustube-picture) 0 0 / calc(100vw + var(--rustube-right, 0px)) 100vh var(--rustube-tint) !important;
  }
  & ytmusic-player-page .content.content.ytmusic-player-page { display: block; padding: 0; overflow: visible; }

  /* The cover, or the video. */
  & ytmusic-player-page #main-panel.ytmusic-player-page { position: absolute; left: var(--np-left); top: var(--np-top); width: var(--np-width) !important; height: var(--np-height) !important; max-width: none; min-height: 0; margin: 0 !important; padding: 0 !important; display: block; }
  & ytmusic-player-page #player.ytmusic-player-page:not([player-ui-state='MINIPLAYER'], [player-ui-state='FULLSCREEN']) {
    position: absolute; inset: 0; width: 100% !important; height: 100% !important; max-width: none !important; margin: 0 !important; overflow: hidden; border-radius: 16px; background: none; animation: none !important;
    & :is(#song-image, #song-video).ytmusic-player { position: absolute; inset: 0; padding: 0; }
    & #song-image :is(#thumbnail, #img) { width: 100%; height: 100%; object-fit: cover; }
  }
  /* Song or video: for the few songs that have both, under the mouse. */
  & ytmusic-player-page .av.ytmusic-player-page { position: absolute; z-index: 2; top: 14px; left: 0; right: 0; padding: 0; opacity: 0; pointer-events: none; transition: opacity .15s; }
  & ytmusic-player-page .av ytmusic-av-toggle { pointer-events: auto; }
  & ytmusic-player-page .av .av-toggle.ytmusic-av-toggle { background: rgba(0, 0, 0, .66); }
  & ytmusic-player-page #main-panel:is(:hover, :focus-within) .av.ytmusic-player-page { opacity: 1; }

  /* The songs that follow, and YouTube's other pages about the song. */
  & ytmusic-player-page #side-panel.ytmusic-player-page { position: absolute; left: calc(var(--np-side-x) - 12px); top: calc(var(--np-side-y) + 48px); bottom: calc(var(--np-foot) + 20px); width: calc(var(--np-side) + 24px); max-width: none; min-height: 0; margin: 0; }
  &.rustube-words ytmusic-player-page #side-panel.ytmusic-player-page { visibility: hidden; }
  & #side-panel tp-yt-paper-tabs.ytmusic-player-page { display: none; }
  & #side-panel #tab-renderer.ytmusic-player-page { flex: 1; height: auto; min-height: 0; padding: 0 12px; scrollbar-width: none; mask-image: linear-gradient(transparent, #000 12px, #000 calc(100% - 40px), transparent); }
  & ytmusic-player-queue #contents.ytmusic-player-queue { padding-bottom: var(--np-rest, 0px); }
  & ytmusic-player-queue-item {
    --ytmusic-player-queue-item-thumbnail-size: 52px !important; box-sizing: border-box; height: 68px; margin: 0 -12px; padding: 0 12px; border-bottom: 0; border-radius: 12px;
    & .left-items.ytmusic-player-queue-item { border-radius: 8px; }
    & .thumbnail.ytmusic-player-queue-item, & .thumbnail.ytmusic-player-queue-item img { width: 100%; height: 100%; object-fit: cover; }
    & :is(.song-title, .byline).ytmusic-player-queue-item { overflow: clip visible; }
    & .song-title.ytmusic-player-queue-item { margin: 0; font-size: 16px; line-height: 24px; font-weight: 500; }
    & :is(.byline, .duration).ytmusic-player-queue-item { font-size: 14px; line-height: 20px; color: var(--np-soft); }
    & .duration.ytmusic-player-queue-item { font-variant-numeric: tabular-nums; }
  }
}

/* The rest is there only while the screen is open. */
html.rustube-now {
  /* The top bar stays, empty, to drag the window by. */
  & ytmusic-app-layout > ytmusic-nav-bar.ytmusic-app { left: 0; z-index: 7; box-sizing: border-box; width: 100vw !important; height: 52px !important; background: none !important; }
  & ytmusic-nav-bar :is(.left-content, .center-content).ytmusic-nav-bar { visibility: hidden; }
  & ytmusic-nav-bar .right-content.ytmusic-nav-bar > :not(#rustube-panel) { display: none !important; }
  & #rustube-window { --rb-button: calc(52px / var(--rustube-zoom, 1)); }

  /* YouTube's player bar spans the window, unseen, and its parts lie where they belong. */
  & ytmusic-app-layout > ytmusic-player-bar.ytmusic-app {
    inset: 0 !important; z-index: 8; display: block; width: 100vw; height: 100vh; pointer-events: none; transition: none !important; animation: none !important; background: none !important; color: #fff;
    & :is(.left-controls, .middle-controls, .right-controls, .right-controls-buttons).ytmusic-player-bar { display: contents; }
    & :is(.thumbnail-image-wrapper, .time-info, .toggle-player-page-button, .expand-button, #expanding-menu).ytmusic-player-bar, & #hover-time-info.ytmusic-player-bar, & #rustube-lyrics-button { display: none !important; }
    & yt-icon-button.ytmusic-player-bar.ytmusic-player-bar { width: 40px; height: 40px; margin: 0; padding: 0; color: #fff; pointer-events: auto; --yt-icon-button-icon-width: 24px; --yt-icon-button-icon-height: 24px; }

    & .left-controls-buttons.ytmusic-player-bar { position: absolute; left: calc(var(--np-mid) - 200px); bottom: 36px; width: 400px; height: 48px; display: flex; align-items: center; justify-content: center; gap: 14px; padding: 0; }
    & #play-pause-button.ytmusic-player-bar.ytmusic-player-bar { width: 72px; height: 48px; border-radius: 24px; background: var(--rustube-accent); color: #000; --yt-icon-button-icon-width: 32px; --yt-icon-button-icon-height: 32px; transition: scale .2s cubic-bezier(.3, 1.6, .5, 1); }
    & #play-pause-button.ytmusic-player-bar.ytmusic-player-bar:hover { border-radius: 24px; background: color-mix(in srgb, var(--rustube-accent), #fff 18%); }
    & #play-pause-button.ytmusic-player-bar:active { scale: .92; }
    & #play-pause-button yt-interaction { display: none; }
    & :is(.shuffle, .repeat, .captions, .volume).ytmusic-player-bar.ytmusic-player-bar { position: absolute; bottom: 40px; color: var(--np-soft); }
    & :is(.shuffle, .repeat, .captions, .volume).ytmusic-player-bar.ytmusic-player-bar:hover { color: #fff; }
    & .shuffle.ytmusic-player-bar { display: block; left: calc(var(--np-mid) - 144px); }
    & .repeat.ytmusic-player-bar { display: block; left: calc(var(--np-mid) + 104px); }
    &[shuffle-on] .shuffle.ytmusic-player-bar.ytmusic-player-bar, &:is([repeat-mode='ONE'], [repeat-mode='ALL']) .repeat.ytmusic-player-bar.ytmusic-player-bar { color: var(--rustube-accent); }
    & .captions.ytmusic-player-bar { left: calc(var(--np-left) - 8px); }
    &:not([is-video]) .captions.ytmusic-player-bar { display: none; }
    & .volume.ytmusic-player-bar { display: block; right: calc(var(--np-left) + 148px); }
    & .volume-slider.ytmusic-player-bar { display: flex; position: absolute; right: calc(var(--np-left) + 44px); bottom: 44px; width: 96px; height: 32px; margin: 0; opacity: 1; pointer-events: auto; --paper-slider-container-margin: 0px; --paper-slider-height: 4px; --paper-slider-container-color: rgba(255, 255, 255, .2); --paper-slider-active-color: #fff; --paper-slider-knob-color: #fff; --paper-slider-knob-start-color: #fff; --paper-slider-knob-start-border-color: #fff; }
    & .volume-slider.ytmusic-player-bar:not(:hover, :focus-within, [dragging]) #sliderKnob { opacity: 0; }
    & #rustube-mini-button { position: absolute; right: calc(var(--np-left) - 8px); bottom: 40px; margin: 0; color: var(--np-soft); pointer-events: auto; }
    & #rustube-mini-button:hover { color: #fff; }

    & #progress-bar.ytmusic-player-bar.ytmusic-player-bar {
      position: absolute; inset: auto calc(var(--np-left) + var(--np-clock, 48px)) calc(var(--np-foot) - 17px); width: auto; height: 14px; margin: 0; transform: none; pointer-events: auto; --paper-slider-height: 4px;
      --paper-slider-container-margin: 0px; --paper-slider-bar-container-ring-left: 0px;
      --paper-slider-container-color: rgba(255, 255, 255, .2); --paper-slider-secondary-color: rgba(255, 255, 255, .12); --paper-slider-active-color: var(--rustube-accent) !important;
      --paper-slider-knob-color: var(--rustube-accent) !important; --paper-slider-knob-start-color: var(--rustube-accent) !important; --paper-slider-knob-start-border-color: var(--rustube-accent) !important;
      & #sliderContainer { height: 14px; }
      & #sliderBar { padding: 5px 0 !important; }
      & :is(#progressContainer, #primaryProgress, #secondaryProgress) { border-radius: 2px; }
      & #sliderKnob { top: -9px; opacity: 0; transition: opacity .15s; }
      &:is(:hover, :focus-within, [dragging]) #sliderKnob { opacity: 1; }
    }
    & #rustube-time { position: absolute; bottom: calc(var(--np-foot) + 4px); padding: 4px 8px; border-radius: 8px; background: #33333c; font-size: 13px; line-height: 18px; font-variant-numeric: tabular-nums; transform: translateX(-50%); pointer-events: none; }

    /* The name lies under the cover, or beside a small one. */
    & .content-info-wrapper.ytmusic-player-bar { position: absolute; left: var(--np-left); top: calc(var(--np-top) + var(--np-height) + 22px); width: calc(var(--np-width) - 52px); display: block; margin: 0; pointer-events: auto; text-align: left; }
    /* Only their sides are cut. Arabic letters reach far below their line. */
    & .content-info-wrapper.ytmusic-player-bar, & .content-info-wrapper.ytmusic-player-bar :is(.title, .byline).ytmusic-player-bar { overflow: clip visible; }
    & .content-info-wrapper.ytmusic-player-bar .title.ytmusic-player-bar { font-size: var(--np-name); line-height: 42px; font-weight: 600; color: #fff; }
    & .content-info-wrapper.ytmusic-player-bar .byline-wrapper.ytmusic-player-bar { display: flex; align-items: center; }
    & .content-info-wrapper.ytmusic-player-bar .subtitle.ytmusic-player-bar { min-width: 0; }
    & .content-info-wrapper.ytmusic-player-bar .byline.ytmusic-player-bar { font-size: 18px; line-height: 28px; color: var(--np-soft); --yt-endpoint-color: var(--np-soft); }
    /* After the artist and the album come the year, or how often it was seen. */
    & .byline.ytmusic-player-bar:has(a) > span:not(:has(~ a)) { display: none; }
    & .middle-controls-buttons.ytmusic-player-bar { position: absolute; left: calc(var(--np-left) + var(--np-width) - 132px); top: calc(var(--np-top) + var(--np-height) + 36px); width: 132px; height: 40px; display: flex; flex-direction: row-reverse; align-items: center; justify-content: flex-start; gap: 6px; }
    & .thumbs.ytmusic-player-bar { display: flex; flex-direction: row-reverse; gap: 6px; width: auto; margin: 0; pointer-events: auto; }
    & .thumbs.ytmusic-player-bar > * { margin: 0; }
    & .thumbs.ytmusic-player-bar button { color: #fff; }
    & .thumbs[like-status='LIKE'].ytmusic-player-bar .like button, & .thumbs[like-status='DISLIKE'].ytmusic-player-bar .dislike button { color: var(--rustube-accent); }
    & .menu.ytmusic-player-bar { margin: 0; pointer-events: auto; }
    & .middle-controls.ytmusic-player-bar :is(.dislike, .menu) { opacity: 0; transition: opacity .15s; }
    & .middle-controls.ytmusic-player-bar:is(:hover, :focus-within) :is(.dislike, .menu) { opacity: 1; }
    & .middle-controls.ytmusic-player-bar:is(:hover, :focus-within) .content-info-wrapper { width: calc(var(--np-width) - 140px); }
  }
  @media (max-width: 860px), (max-height: 600px) {
    & ytmusic-app-layout > ytmusic-player-bar.ytmusic-app {
      & .left-controls-buttons.ytmusic-player-bar { bottom: 28px; width: 180px; left: calc(var(--np-mid) - 90px); }
      & :is(.shuffle, .repeat, .captions, .volume).ytmusic-player-bar.ytmusic-player-bar, & #rustube-mini-button { bottom: 32px; }
      & .volume-slider.ytmusic-player-bar { bottom: 36px; }
      & .content-info-wrapper.ytmusic-player-bar { left: calc(var(--np-left) + var(--np-width) + 20px); top: calc(var(--np-top) + 8px); width: calc(100vw - 2 * var(--np-left) - var(--np-width) - 20px) !important; }
      & .content-info-wrapper.ytmusic-player-bar .byline.ytmusic-player-bar { font-size: 17px; line-height: 26px; }
      & .middle-controls-buttons.ytmusic-player-bar { left: calc(var(--np-left) + var(--np-width) + 12px); top: calc(var(--np-top) + 84px); flex-direction: row; }
      & .thumbs.ytmusic-player-bar { flex-direction: row; }
    }
  }
  @media (max-width: 760px) {
    & ytmusic-app-layout > ytmusic-player-bar.ytmusic-app :is(.volume, .volume-slider, .captions).ytmusic-player-bar { display: none; }
  }
  @media (max-width: 400px) { & ytmusic-app-layout > ytmusic-player-bar.ytmusic-app #rustube-mini-button { display: none; } }
}
`);

const LAST_TAB = 'rustube-now-tab';
let now = null; // while the screen is open: its parts, and the tab that shows

const playerPage = () => document.querySelector('ytmusic-app-layout > ytmusic-player-page');
const playerBar = () => document.querySelector('ytmusic-app-layout > ytmusic-player-bar');
// Whether YouTube's page has all the parts that are laid out anew.
const nowFits = () => {
  const page = playerPage(), bar = playerBar();
  return Boolean(page && bar)
    && ['#main-panel', '#player', '#side-panel', '#tab-renderer'].every((part) => page.querySelector(part))
    && ['.left-controls-buttons', '#play-pause-button', '#progress-bar', '.content-info-wrapper .title', '.middle-controls-buttons', '.right-controls-buttons'].every((part) => bar.querySelector(part));
};

const buildNow = () => {
  const host = make('div', { id: 'rustube-now' });
  const root = host.attachShadow({ mode: 'closed' });
  root.adoptedStyleSheets = [sheet(`
    :host { position: fixed; inset: 0; z-index: 9; pointer-events: none; font: 400 14px/20px Rubik, "Segoe UI", sans-serif; color: #fff; user-select: none; }
    button { margin: 0; border: 0; background: none; color: inherit; font: inherit; cursor: pointer; pointer-events: auto; }
    button:focus-visible { outline: 2px solid #fff; outline-offset: 2px; }
    .down { position: absolute; top: 8px; left: 20px; width: 36px; height: 36px; padding: 6px; border-radius: 18px; }
    .down:hover { background: rgba(255, 255, 255, .12); }
    .down svg { display: block; width: 24px; height: 24px; }

    .head { position: absolute; left: var(--np-side-x); top: var(--np-side-y); width: var(--np-side); display: flex; align-items: center; height: 40px; container-type: inline-size; }
    .tabs { display: flex; gap: 28px; font: 500 18px/40px Rubik, "Segoe UI", sans-serif; white-space: nowrap; pointer-events: auto; }
    .tabs button { padding: 0; color: rgba(255, 255, 255, .55); transition: color .15s, opacity .15s; }
    .tabs button:hover { color: rgba(255, 255, 255, .85); }
    .tabs [aria-selected='true'], .tabs [aria-selected='true']:hover { color: #fff; }
    /* What one rarely needs appears under the mouse. */
    .tabs .more { opacity: 0; }
    .tabs:is(:hover, :focus-within) .more, .tabs .more[aria-selected='true'] { opacity: 1; }
    .timing { display: none; align-items: center; gap: 4px; margin-left: auto; color: rgba(255, 255, 255, .72); white-space: nowrap; }
    .synced .timing { display: flex; }
    .timing button { height: 36px; padding: 0 12px; border-radius: 18px; line-height: 36px; }
    .timing button:last-child { margin-right: -12px; }
    .timing button:hover { background: rgba(255, 255, 255, .12); color: #fff; }
    .shift { min-width: 44px; text-align: center; font-variant-numeric: tabular-nums; }
    @container (max-width: 570px) { .tabs { gap: 20px; font-size: 17px; } .timing button { padding: 0 8px; } .timing button:last-child { margin-right: -8px; } }
    @container (max-width: 520px) { .tabs { gap: 16px; font-size: 16px; } .tabs .more { display: none; } .tabs:is(:hover, :focus-within) .more, .tabs .more[aria-selected='true'] { display: block; } .tabs:is(:hover, :focus-within) + .timing { display: none; } }

    .words { position: absolute; left: var(--np-side-x); top: calc(var(--np-side-y) + 48px); bottom: calc(var(--np-foot) + 20px); width: var(--np-side); display: none; pointer-events: auto; }
    .words.shown { display: block; }
    .scroll { position: absolute; inset: 0; overflow: hidden auto; scrollbar-width: none; mask-image: linear-gradient(transparent, #000 40px, #000 70%, transparent); }
    .lines { padding: 90px 0 60vh; }
    .line { display: block; box-sizing: border-box; width: 100%; padding: 10px 0; font-size: var(--np-words); line-height: 1.4; font-weight: 600; text-align: start; opacity: .4; transition: opacity .35s; user-select: text; }
    .line.now { opacity: 1; }
    .line.now + .line, .line:has(+ .now) { opacity: .56; }
    .line:hover { opacity: .8; }
    .line.now:hover { opacity: 1; }
    .line:focus-visible { outline-offset: -2px; border-radius: 8px; }
    .plain .scroll { mask-image: linear-gradient(transparent, #000 12px, #000 calc(100% - 40px), transparent); }
    .plain .lines { padding: 14px 0 60px; }
    .plain .line { padding: 4px 0; font-size: 20px; font-weight: 500; opacity: .92; cursor: default; }
    .source { margin-top: 28px; font-size: 13px; line-height: 18px; color: rgba(255, 255, 255, .55); }
    .source:empty { display: none; }
    .message { position: absolute; inset: 14px 0 auto; font-size: 18px; line-height: 28px; color: rgba(255, 255, 255, .72); }
    .message:empty { display: none; }

    .passed, .length { position: absolute; bottom: calc(var(--np-foot) - 20px); color: rgba(255, 255, 255, .72); font-variant-numeric: tabular-nums; }
    .passed { left: var(--np-left); }
    .length { right: var(--np-left); }
    @media (prefers-reduced-motion: reduce) { * { transition: none !important; } }
  `)];
  const down = make('button', { type: 'button', className: 'down', title: 'Close (Esc)' }, drawn('M5 9l7 7 7-7'));
  down.setAttribute('aria-label', 'Close Now Playing');
  down.addEventListener('click', () => closeNow());
  const parts = {
    host,
    tabs: make('div', { className: 'tabs' }),
    tools: make('div', { className: 'timing' }),
    words: make('div', { className: 'words' }),
    passed: make('span', { className: 'passed' }),
    length: make('span', { className: 'length' }),
    tab: '',
    touched: 0,
  };
  parts.tabs.setAttribute('role', 'tablist');
  parts.head = make('div', { className: 'head' }, parts.tabs, parts.tools);
  root.append(down, parts.head, parts.words, parts.passed, parts.length);
  return parts;
};

const drawSong = () => {
  // A long name is written smaller. During an ad the player shows another one.
  const name = playerBar().querySelector('.content-info-wrapper .title').textContent.trim().length;
  if (name !== now.name) {
    now.name = name;
    const size = name <= 22 ? '' : name <= 32 ? '26px' : '22px', { style } = document.documentElement;
    if (size) style.setProperty('--np-name', size);
    else style.removeProperty('--np-name');
  }
  const { time, length } = songClock();
  const live = isLive();
  now.passed.textContent = live ? 'Live' : clock(time);
  now.length.textContent = live || !length ? '' : clock(length);
  // "1:02:33" needs more room beside the line.
  const long = length >= 3600;
  if (long === now.long) return;
  now.long = long;
  document.documentElement.style.setProperty('--np-clock', long ? '72px' : '48px');
};

// ---------------------------------------------------------------------- tabs
// YouTube's tabs: the queue comes first, then its own lyrics, then the rest.
const ownTabs = () => {
  const page = playerPage(), all = [...page.querySelectorAll('#side-panel tp-yt-paper-tab')];
  return all.map((element, i) => {
    const data = list(page.tabs)[i], renderer = data && data.tabRenderer;
    const leads = String((renderer && renderer.endpoint && renderer.endpoint.browseEndpoint || {}).browseId || '');
    return { element, name: element.textContent.trim(), queue: i === 0, lyrics: leads ? leads.startsWith('MPLY') : i === 1, off: element.getAttribute('aria-disabled') === 'true' };
  });
};

const drawTabs = () => {
  if (!now) return;
  const more = ownTabs().filter((t) => !t.queue && !t.lyrics && !t.off && t.name).map((t) => t.name);
  const names = [['words', 'Lyrics'], ['next', 'Next songs'], ...more.map((name) => [name, name])];
  const key = JSON.stringify([names, now.tab]);
  if (key === now.drawn) return;
  now.drawn = key;
  now.tabs.replaceChildren(...names.map(([id, name], i) => {
    const button = make('button', { type: 'button', className: i > 1 ? 'more' : '', textContent: name });
    button.setAttribute('role', 'tab');
    button.setAttribute('aria-selected', String(id === now.tab));
    button.addEventListener('click', () => showTab(id));
    return button;
  }));
};

// YouTube shows the queue or a page about the song, under what is ours.
const pressTab = (id) => {
  const tab = ownTabs().find((t) => (id === 'next' ? t.queue : t.name === id));
  if (tab && !tab.element.classList.contains('iron-selected')) tab.element.click();
};

const showTab = (id) => {
  if (!now || now.tab === id) return;
  const first = !now.tab;
  now.tab = id;
  now.touched = 0;
  const words = id === 'words';
  document.documentElement.classList.toggle('rustube-words', words);
  now.words.classList.toggle('shown', words);
  if (words) openLyrics();
  else {
    closeLyrics();
    pressTab(id);
    if (id === 'next') followQueue(true);
    if (!first) animate(playerPage().querySelector('#tab-renderer'), FADE_IN, 220, 'ease');
  }
  lyricsButton.setAttribute('aria-pressed', String(words));
  if (words || id === 'next') {
    try { localStorage.setItem(LAST_TAB, id); } catch { /* it opens with the lyrics again */ }
  }
  drawTabs();
};

// ----------------------------------------------------------------- the queue
// YouTube asks for covers of 60 pixels, too few for the size they have here.
let following = 0;
const queueWatch = new MutationObserver((changes) => {
  sharpenQueue();
  if (!changes.some((change) => change.attributeName === 'selected')) return;
  clearTimeout(following);
  following = setTimeout(() => followQueue(false), 250);
});
const sharpenQueue = () => {
  for (const cover of document.querySelectorAll('ytmusic-player-queue ytmusic-player-queue-item .thumbnail img')) sharpen(cover, 120);
};

// The list begins with the song after this one. What was played, and what the
// list was made from, lies above it. After the last song there is empty room, or
// a short list could not be moved up that far.
const followQueue = (jump) => {
  if (!now || now.tab !== 'next') return;
  const scroller = playerPage().querySelector('#tab-renderer');
  const items = queueItems().filter((item) => item.offsetHeight);
  const at = items.findIndex((item) => item.hasAttribute('selected'));
  const next = items[at + 1];
  const style = document.documentElement.style;
  if (at < 0 || !next) {
    style.removeProperty('--np-rest');
    return;
  }
  const top = next.getBoundingClientRect().top - scroller.getBoundingClientRect().top + scroller.scrollTop;
  const rest = items[items.length - 1].getBoundingClientRect().bottom - next.getBoundingClientRect().top;
  style.setProperty('--np-rest', `${Math.max(0, Math.ceil(scroller.clientHeight - rest))}px`);
  if (jump) scroller.scrollTop = top;
  else if (Date.now() - now.touched > 8000 && scroller.firstElementChild) glide(scroller, scroller.firstElementChild, top);
};

// ------------------------------------------------------------- open and close
const sharpenNow = () => {
  const cover = playerPage().querySelector('#song-image img');
  if (cover) sharpen(cover, 1200);
};

// YouTube's player works its size out only when the window's changes.
const measure = () => dispatchEvent(new Event('resize'));

const enterNow = () => {
  const page = document.documentElement;
  page.classList.remove('rustube-leaving');
  page.classList.add('rustube-now');
  now = buildNow();
  document.body.append(now.host);
  drawSong();
  sharpenNow();
  sharpenQueue();
  const queue = document.querySelector('ytmusic-player-queue');
  if (queue) queueWatch.observe(queue, { subtree: true, childList: true, attributes: true, attributeFilter: ['src', 'selected'] });
  placeButtons();
  let tab = nowWanted;
  if (!tab) try { tab = localStorage.getItem(LAST_TAB); } catch { /* then the lyrics */ }
  nowWanted = '';
  showTab(tab === 'next' ? 'next' : 'words');
  measure();
  animate(now.host, FADE_IN, 320, 'ease');
  animate(playerBar(), FADE_IN, 320, 'ease');
  setTimeout(drawTabs, 1200);
};

const leaveNow = () => {
  const { host } = now, page = document.documentElement;
  closeLyrics();
  queueWatch.disconnect();
  now = null;
  stop(playerBar());
  page.classList.remove('rustube-now', 'rustube-words');
  // The page keeps its shape until it is out of sight.
  page.classList.add('rustube-leaving');
  clearTimeout(leaving);
  leaving = setTimeout(() => {
    page.classList.remove('rustube-leaving');
    measure();
  }, 340);
  lyricsButton.setAttribute('aria-pressed', 'false');
  placeButtons();
  animate(host, [{ opacity: 1 }, { opacity: 0 }], 140, 'ease-in', 'forwards').then(() => host.remove());
};
let leaving = 0;
let nowWanted = ''; // the tab for when YouTube has opened its page

// Called whenever YouTube opens or closes its player page, by whatever means.
const syncNow = () => {
  const layout = document.querySelector('ytmusic-app-layout');
  if (!layout) return;
  const open = layout.hasAttribute('player-page-open') && !layout.hasAttribute('player-fullscreened') && nowFits();
  const page = document.documentElement, video = Boolean(playerPage() && playerPage().hasAttribute('video-mode'));
  const other = video !== page.classList.contains('rustube-video');
  page.classList.toggle('rustube-video', video);
  if (open && !now) enterNow();
  else if (!open && now) leaveNow();
  else if (now && other) measure();
};
const nowWatch = new MutationObserver(syncNow);
let nowWatched = null;
const watchPage = () => {
  const layout = document.querySelector('ytmusic-app-layout'), page = playerPage();
  if (!layout || !page || nowWatched === page) return;
  nowWatched = page;
  nowWatch.disconnect();
  nowWatch.observe(layout, { attributeFilter: ['player-page-open', 'player-fullscreened'] });
  nowWatch.observe(page, { attributeFilter: ['video-mode'] });
  page.addEventListener('wheel', () => { if (now) now.touched = Date.now(); }, { passive: true });
  syncNow();
};

const pressPage = () => click('.toggle-player-page-button');
const closeNow = () => { if (now) pressPage(); };
const openNow = (tab) => {
  const layout = document.querySelector('ytmusic-app-layout');
  if (!layout || !layout.hasAttribute('player-visible') || !pressPage()) {
    say('Play a song first.');
    return;
  }
  nowWanted = tab;
};
// The lyrics button, Ctrl+L, the tray and the side panel.
const toggleLyrics = () => {
  if (!now) openNow('words');
  else if (now.tab === 'words') closeNow();
  else showTab('words');
};

// A short note at the lower edge.
let note = null;
const say = async (text) => {
  if (note) note.remove();
  const mine = note = make('div', { id: 'rustube-note', textContent: text });
  mine.setAttribute('role', 'status');
  document.body.append(mine);
  animate(mine, [{ opacity: 0, transform: 'translate(-50%, 8px)' }, { opacity: 1, transform: 'translate(-50%, 0)' }], 220);
  setTimeout(() => mine.remove(), 2600);
};

const nowSongChanged = () => {
  if (!now) return;
  drawSong();
  // YouTube fills its lists a moment later, and then shows the queue again.
  setTimeout(() => {
    if (!now) return;
    drawSong();
    drawTabs();
    if (now.tab === 'next') followQueue(false);
    else if (now.tab !== 'words') pressTab(now.tab);
  }, 1400);
};

// In the bar, a click beside the buttons closes YouTube's player page. Here that
// is the name of the song, and nobody expects it to do that.
window.addEventListener('click', (event) => {
  if (!now || !event.isTrusted || !(event.target instanceof Element)) return;
  const text = event.target.closest('ytmusic-player-bar .content-info-wrapper');
  if (text && !event.target.closest('a')) event.stopImmediatePropagation();
}, true);
window.addEventListener('resize', () => { if (now && now.tab === 'next') followQueue(true); });
