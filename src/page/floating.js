// Part of the script that runs inside the YouTube Music page. See mod.rs.

// The Floating look: a slim menu, one card for the page and a player that floats
// above it, on a picture made from the song's cover. It only moves, hides and
// colours what YouTube built, so everything keeps working the way it did. If
// YouTube renames something, that part falls back to its normal look.

const floatingStyle = sheet(`
html.rustube-floating {
  --rb-top: 52px; --rb-edge: 10px; --rb-round: 18px; --rb-menu: 104px; --rb-raised: #1f1f26; --rb-soft: #c6c6cc;
  --rb-font: Rubik;
  --rb-wide: calc(100vw + var(--rustube-right, 0px));
  /* From the window's lower edge up to where nothing lies under the player. */
  --rb-foot: 98px;
  --rb-under: linear-gradient(rgba(0, 0, 0, .45) 0 0);
  background: var(--rustube-tint) !important; scrollbar-width: thin;
  @supports (animation-timeline: scroll()) { scrollbar-width: none; }

  &:has(ytmusic-app:not([guide-collapsed])) { --rb-menu: 250px; }
  @media (max-width: 935px) { --rb-menu: 104px !important; }
  @media (max-width: 615px) { --rb-menu: 10px !important; }
  &:has(ytmusic-app[is-hidden-guide-page]) { --rb-menu: 10px !important; }

  & * { scrollbar-color: rgba(255, 255, 255, .24) transparent; }
  & body { background: transparent !important; }
  & body * { font-family: Rubik, 'Segoe UI', sans-serif !important; }

  & ytmusic-app.ytmusic-app, & ytmusic-app {
    --ytmusic-guide-width: var(--rb-menu) !important; --ytmusic-nav-bar-height: var(--rb-top); --ytmusic-player-bar-height: 108px; --ytmusic-scrollbar-width: 0px;
    --ytmusic-content-width: calc(100vw - var(--rb-menu) - var(--rb-edge) - 56px); --ytmusic-divider: transparent; --ytmusic-shelf-item-divider: none;
  }

  /* The picture lies behind the page, and again in front of it with a hole for
     the card. So the page scrolls under the round corners. */
  & #rustube-backdrop, & #rustube-front { position: fixed; inset: 0; pointer-events: none; background: var(--rustube-grain) 0 0 / calc(128px / var(--rustube-dots, 1)), var(--rustube-picture) 0 0 / var(--rb-wide) 100vh var(--rustube-tint); }
  & #rustube-backdrop { z-index: -1; background: var(--rustube-grain) 0 0 / calc(128px / var(--rustube-dots, 1)), var(--rb-under), var(--rustube-picture) 0 0 / var(--rb-wide) 100vh var(--rustube-tint); }
  & #rustube-front {
    z-index: 3; --x: var(--rb-menu); --y: var(--rb-top); --e: var(--rb-edge); --q: var(--rb-round);
    /* An older WebView2 gets a card with square corners. */
    clip-path: polygon(evenodd, 0 0, 100% 0, 100% 100%, 0 100%, 0 0, var(--x) var(--y), calc(100% - var(--e)) var(--y), calc(100% - var(--e)) calc(100% - var(--e)), var(--x) calc(100% - var(--e)), var(--x) var(--y), 0 0);
    @supports (clip-path: shape(from 0 0, hline to 1px)) {
      clip-path: shape(evenodd from 0 0, hline to 100%, vline to 100%, hline to 0, close,
        move to calc(var(--x) + var(--q)) var(--y),
        hline to calc(100% - var(--e) - var(--q)), arc to calc(100% - var(--e)) calc(var(--y) + var(--q)) of var(--q) cw,
        vline to calc(100% - var(--e) - var(--q)), arc to calc(100% - var(--e) - var(--q)) calc(100% - var(--e)) of var(--q) cw,
        hline to calc(var(--x) + var(--q)), arc to var(--x) calc(100% - var(--e) - var(--q)) of var(--q) cw,
        vline to calc(var(--y) + var(--q)), arc to calc(var(--x) + var(--q)) var(--y) of var(--q) cw, close);
    }
  }

  /* YouTube's own bars and the glow at the top of its pages. */
  & #nav-bar-background.ytmusic-app-layout, & #nav-bar-divider.ytmusic-app-layout, & #mini-guide-background.ytmusic-app-layout,
  & #player-bar-background.ytmusic-app-layout, & .immersive-background.ytmusic-browse-response { display: none !important; }
  & .background-gradient.ytmusic-browse-response { background: transparent !important; }
  & #content.ytmusic-app { box-sizing: border-box; padding-right: var(--rb-edge); }

  /* The top bar: menu and name, search in the middle, then only what is needed. */
  & ytmusic-nav-bar {
    display: grid !important; grid-template-columns: minmax(max-content, 1fr) minmax(120px, 420px) minmax(max-content, 1fr); align-items: center; gap: 16px;
    box-sizing: border-box; padding: 0 !important; width: 100% !important; height: var(--rb-top) !important;
    & .left-content.left-content { width: auto !important; min-width: 0; height: 100%; display: flex; align-items: center; }
    & #guide-button.ytmusic-nav-bar { margin: 0 0 0 32px; }
    & ytmusic-logo.ytmusic-nav-bar { margin: 0; padding: 0 0 0 32px; height: auto; }
    & ytmusic-logo picture { display: none; }
    & ytmusic-logo a { display: block; }
    & ytmusic-logo a::after { content: 'Rustube Music'; color: #fff; font-size: 15px; line-height: 20px; font-weight: 600; white-space: nowrap; }
    & .center-content.center-content { position: static !important; width: 100%; height: auto; padding: 0 !important; margin: 0; transform: none !important; }
    & .right-content.right-content { position: static !important; justify-self: end; margin: 0; padding: 0 10px 0 0 !important; display: flex; align-items: center; }
    & ytmusic-cast-button { display: none !important; }
  }
  &.rustube-buttons ytmusic-nav-bar .right-content.right-content { padding-right: calc(156px * var(--rustube-zoom, 1)) !important; }
  & #rustube-panel { width: 44px; height: 36px; margin: 0 10px 0 0; padding: 6px 10px; border-radius: 18px; }
  & #rustube-panel[aria-pressed='true'] { color: #fff; background: rgba(255, 255, 255, .16); }
  & ytmusic-search-box.ytmusic-search-box, & ytmusic-search-box {
    width: 100% !important; max-width: none !important; --ytmusic-search-box-height: 38px;
    &, & .search-container.ytmusic-search-box { background: none !important; box-shadow: none !important; }
    & .search-box.ytmusic-search-box { height: 38px !important; box-sizing: border-box; padding: 0 6px !important; background: rgba(0, 0, 0, .4) !important; border: 0 !important; border-radius: 19px !important; box-shadow: none !important; }
    & .search-box.ytmusic-search-box:focus-within { background: rgba(0, 0, 0, .6) !important; }
    & input.ytmusic-search-box { font-size: 14px !important; }
    & #suggestion-list.ytmusic-search-box { top: 44px !important; padding: 8px 0; border: 0; border-radius: var(--rb-round); background: var(--rb-raised); --ytmusic-search-background: transparent; box-shadow: 0 16px 44px rgba(0, 0, 0, .5); }
  }
  @media (max-width: 800px) {
    & ytmusic-nav-bar ytmusic-logo { display: none !important; }
    & ytmusic-nav-bar { gap: 8px; }
  }
  @media (max-width: 615px) { & ytmusic-nav-bar #guide-button.ytmusic-nav-bar { margin-left: 10px; } }
  /* The search gives way before the account's button gets under the window's. */
  @media (max-width: 520px) {
    & ytmusic-nav-bar { grid-template-columns: max-content minmax(44px, 1fr) max-content; gap: 4px; }
    & #rustube-panel { margin-right: 4px; }
  }

  /* The menu. */
  & ytmusic-app #mini-guide.ytmusic-app, & ytmusic-app #guide-wrapper.ytmusic-app {
    top: var(--rb-top); left: var(--rb-edge); bottom: var(--rb-edge); height: auto; width: calc(var(--rb-menu) - 20px); overflow: hidden;
    background: rgba(0, 0, 0, .4) !important; border: 0; border-radius: var(--rb-round);
  }
  & ytmusic-app #mini-guide-spacer.ytmusic-app, & ytmusic-app #guide-spacer.ytmusic-app { display: none; }
  & ytmusic-guide-renderer.ytmusic-app { width: 100%; height: 100%; padding: 10px 0; }
  /* The three pages stay in their place; the playlists scroll under them. */
  @media (min-width: 616px) { & ytmusic-app:not([is-hidden-guide-page]) #mini-guide.ytmusic-app { display: flex; flex-direction: column; } }
  & #mini-guide ytmusic-guide-renderer.ytmusic-app { flex: none; height: auto; padding-bottom: 0; }
  & #mini-guide #sections.ytmusic-guide-renderer { height: auto; }
  & ytmusic-guide-entry-renderer {
    --ytmusic-guide-hover: rgba(255, 255, 255, .08);
    & tp-yt-paper-item.ytmusic-guide-entry-renderer, & tp-yt-paper-item.ytmusic-guide-entry-renderer::before { border-radius: 12px; }
    &[active] tp-yt-paper-item.ytmusic-guide-entry-renderer { background-color: rgba(255, 255, 255, .14); }
    &[is-collapsed] { margin-bottom: 6px; }
    &[is-collapsed] tp-yt-paper-item.ytmusic-guide-entry-renderer { height: 64px; padding: 10px 0 0; box-sizing: border-box; }
    &[is-collapsed] .title.ytmusic-guide-entry-renderer { font-size: 12px; line-height: 16px; font-weight: 400; }
    &[is-collapsed][active] .title.ytmusic-guide-entry-renderer { font-weight: 500; }
    &[is-primary]:not([is-collapsed]) .title.ytmusic-guide-entry-renderer { font-size: 15px; }
  }
  & #divider.ytmusic-guide-section-renderer { margin: 10px auto; }
  & ytmusic-guide-signin-promo-renderer[is-collapsed] { border-top: 0; }
  @media (max-width: 935px) {
    & ytmusic-app #guide-wrapper.ytmusic-app { top: var(--rb-edge); width: 240px; background: var(--rb-raised) !important; }
  }

  /* What is on a page. */
  & ytmusic-carousel-shelf-basic-header-renderer .title.ytmusic-carousel-shelf-basic-header-renderer, & ytmusic-shelf-renderer .title.ytmusic-shelf-renderer,
  & ytmusic-immersive-carousel-shelf-renderer .title { font-size: 24px !important; line-height: 30px !important; font-weight: 600 !important; }
  & .strapline.ytmusic-carousel-shelf-basic-header-renderer { font-size: 13px; line-height: 18px; text-transform: none; color: var(--rb-soft); }
  & ytmusic-two-row-item-renderer:not([has-circle-cropped-thumbnail]) :is(.image-wrapper, .image, .thumbnail-overlay, .ripple).ytmusic-two-row-item-renderer { border-radius: 14px; }
  & ytmusic-chip-cloud-chip-renderer a.ytmusic-chip-cloud-chip-renderer { border-radius: 18px !important; }
  & ytmusic-chip-cloud-chip-renderer .text.ytmusic-chip-cloud-chip-renderer { margin: 0 14px; }
  & ytmusic-responsive-list-item-renderer {
    border-radius: 12px;
    & .left-items.ytmusic-responsive-list-item-renderer, & .thumbnail.ytmusic-responsive-list-item-renderer { border-radius: 8px; }
  }
  @media (max-width: 935px) { & ytmusic-carousel.ytmusic-carousel-shelf-renderer:not([fullbleed-style='MUSIC_CAROUSEL_SHELF_FULLBLEED_STYLE_CONTENT_NOT_INSET'], [is-playlist-detail-page]) { --ytmusic-carousel-content-inset: 28px; } }
  @media (min-width: 1900px) { & ytmusic-carousel:not([is-album-detail-page], [is-playlist-detail-page]) { --ytmusic-carousel-item-base-width: calc((var(--ytmusic-content-width) - 7 * var(--ytmusic-carousel-item-margin-right)) / 8); } }
  & .content.ytmusic-tabbed-search-results-renderer { padding-top: 14px; }
  & .tab.ytmusic-tabs { text-transform: none; }
  & ytmusic-tabs.stuck { background: var(--rb-under), var(--rustube-picture) 0 0 / var(--rb-wide) 100vh fixed !important; }
  & .card-container.ytmusic-card-shelf-renderer { border-radius: 16px; }
  & #background.ytmusic-card-shelf-renderer { display: none; }
  & ytmusic-app, & ytmusic-popup-container { --ytmusic-menu-popup-background: #2a2a32; --ytmusic-dialog-background-color: #2a2a32; }
  & tp-yt-paper-listbox.ytmusic-menu-popup-renderer, & #container.ytmusic-multi-select-menu-renderer { border: 0; border-radius: 16px; padding: 8px 0; box-shadow: 0 16px 44px rgba(0, 0, 0, .5); }

  /* The player: cover and title, the buttons over the time line, then the rest.
     What one rarely needs appears under the mouse. */
  &:not(.rustube-now) ytmusic-app-layout > ytmusic-player-bar.ytmusic-app {
    --w: min(calc(100vw - var(--rb-menu) - var(--rb-edge) - 40px), clamp(860px, 61vw, 1180px));
    --keys: 228px; --middle: clamp(300px, calc(var(--w) * .36), 380px);
    --gap: calc((var(--middle) - var(--keys)) / 2); --side: calc((var(--w) - 28px - var(--keys)) / 2 - var(--gap));
    --left: calc(var(--rb-menu) + (100vw - var(--rb-menu) - var(--rb-edge) - var(--w)) / 2);
    /* Onto the monitor's own pixels. Between two of them the icons' edges would be
       soft; for the same reason most sizes here are even. */
    @supports (width: round(1px, 1px)) {
      --dot: calc(1px / var(--rustube-dots, 1));
      --gap: round(calc((var(--middle) - var(--keys)) / 2), var(--dot)); --side: round(down, calc((var(--w) - 28px - var(--keys)) / 2 - var(--gap)), var(--dot));
      --left: round(calc(var(--rb-menu) + (100vw - var(--rb-menu) - var(--rb-edge) - var(--w)) / 2), var(--dot));
    }
    left: var(--left); bottom: 22px; width: var(--w); height: 76px;
    box-sizing: border-box; padding: 0 14px 0 12px; display: grid; align-content: center; align-items: center;
    grid-template-rows: 44px 12px; grid-template-columns: var(--side) var(--gap) 36px 156px 36px var(--gap) calc(var(--side) - 160px) repeat(4, 40px);
    grid-template-areas: "info captions shuffle keys repeat . time volume lyrics mini up" "info line line line line line time volume lyrics mini up";
    background: var(--rb-raised) !important; border-radius: 24px; box-shadow: 0 16px 44px rgba(0, 0, 0, .5); color: #fff;

    & :is(.left-controls, .right-controls, .right-controls-buttons).ytmusic-player-bar { display: contents; }
    & yt-icon-button.ytmusic-player-bar.ytmusic-player-bar { width: 36px; height: 36px; margin: 0; padding: 0; color: #fff; --yt-icon-button-icon-width: 24px; --yt-icon-button-icon-height: 24px; }
    & .rustube-button { width: 36px; height: 36px; margin: 0; padding: 6px; justify-self: center; }

    & .left-controls-buttons.ytmusic-player-bar { grid-area: keys; padding: 0 6px; gap: 8px; }
    & #play-pause-button.ytmusic-player-bar.ytmusic-player-bar { width: 56px; height: 40px; border-radius: 20px; background: var(--rustube-accent); color: #000; --yt-icon-button-icon-width: 32px; --yt-icon-button-icon-height: 32px; transition: scale .2s cubic-bezier(.3, 1.6, .5, 1); }
    & #play-pause-button.ytmusic-player-bar.ytmusic-player-bar:hover { border-radius: 20px; background: color-mix(in srgb, var(--rustube-accent), #fff 18%); }
    & #play-pause-button.ytmusic-player-bar:active { scale: .92; }
    & #play-pause-button yt-interaction { display: none; }

    & #progress-bar.ytmusic-player-bar.ytmusic-player-bar {
      grid-area: line; position: relative; inset: auto; width: auto; height: 14px; margin: 0; transform: none; --paper-slider-height: 4px;
      /* The slider keeps free room around its line, which would push it aside here. */
      --paper-slider-container-margin: 0px; --paper-slider-bar-container-ring-left: 0px;
      --paper-slider-container-color: rgba(255, 255, 255, .2); --paper-slider-secondary-color: rgba(255, 255, 255, .12); --paper-slider-active-color: var(--rustube-accent) !important;
      --paper-slider-knob-color: var(--rustube-accent) !important; --paper-slider-knob-start-color: var(--rustube-accent) !important; --paper-slider-knob-start-border-color: var(--rustube-accent) !important;
      & #sliderContainer { height: 14px; }
      & #sliderBar { padding: 5px 0 !important; }
      & :is(#progressContainer, #primaryProgress, #secondaryProgress) { border-radius: 2px; }
      & #sliderKnob { top: -9px; opacity: 0; transition: opacity .15s; }
    }
    /* YouTube works its place out for a line as wide as the window. */
    & #hover-time-info.ytmusic-player-bar { display: none !important; }
    & #rustube-time { position: absolute; top: -14px; padding: 4px 8px; border-radius: 8px; background: #33333c; font-size: 13px; line-height: 18px; font-variant-numeric: tabular-nums; transform: translateX(-50%); pointer-events: none; }

    & .middle-controls.ytmusic-player-bar { grid-area: info; position: relative; justify-content: flex-start; padding-right: 8px; }
    & .thumbnail-image-wrapper.ytmusic-player-bar { display: block; flex: none; width: 52px; height: 52px; }
    & .image.ytmusic-player-bar { display: block; width: 52px; height: 52px; object-fit: cover; border-radius: 14px; }
    & .content-info-wrapper.ytmusic-player-bar { flex: 1; min-width: 0; margin: 0 0 0 12px; }
    /* Only their sides are cut. Arabic letters reach far below their line. */
    & .content-info-wrapper.ytmusic-player-bar, & .content-info-wrapper.ytmusic-player-bar :is(.title, .byline).ytmusic-player-bar { overflow: clip visible; }
    & .content-info-wrapper.ytmusic-player-bar .title.ytmusic-player-bar { font-size: 15px; line-height: 20px; font-weight: 600; }
    & .content-info-wrapper.ytmusic-player-bar .byline.ytmusic-player-bar { font-size: 13px; line-height: 20px; color: var(--rb-soft); }
    & .middle-controls-buttons.ytmusic-player-bar { position: absolute; right: 8px; opacity: 0; pointer-events: none; }
    & .thumbs.ytmusic-player-bar { display: block; }
    & .menu.ytmusic-player-bar { margin: 0; }

    & .captions.ytmusic-player-bar { grid-area: captions; justify-self: start; }
    & .shuffle.ytmusic-player-bar { grid-area: shuffle; display: block; }
    & .repeat.ytmusic-player-bar { grid-area: repeat; display: block; }
    & :is(.captions, .shuffle, .repeat).ytmusic-player-bar { opacity: 0; }
    &:is(:hover, :has(:focus-visible)) {
      & #progress-bar.ytmusic-player-bar.ytmusic-player-bar #sliderKnob { opacity: 1; }
      & :is(.captions, .shuffle, .repeat).ytmusic-player-bar { opacity: .75; }
      & .content-info-wrapper.ytmusic-player-bar { margin-right: 122px; }
      & .middle-controls-buttons.ytmusic-player-bar { opacity: 1; pointer-events: auto; }
    }
    &[shuffle-on] .shuffle.ytmusic-player-bar.ytmusic-player-bar, &:is([repeat-mode='ONE'], [repeat-mode='ALL']) .repeat.ytmusic-player-bar.ytmusic-player-bar { opacity: 1; color: var(--rustube-accent); }

    & .time-info.ytmusic-player-bar { display: block; grid-area: time; justify-self: end; margin: 0 8px 0 0; font-size: 13px; color: var(--rb-soft); font-variant-numeric: tabular-nums; }
    /* The volume's line takes the place of the time while it is wanted. */
    & .volume-slider.ytmusic-player-bar { display: flex; grid-area: time; justify-self: end; width: 96px; margin-right: 8px; opacity: 0; pointer-events: none; --paper-slider-container-margin: 0px; }
    & :is(.volume-slider, .time-info).ytmusic-player-bar { transition: opacity .15s .2s; }
    &:has(.volume:hover, .volume-slider:is(:hover, :active, :focus-visible, [dragging])) {
      & .volume-slider.ytmusic-player-bar { opacity: 1; pointer-events: auto; transition-delay: 0s; }
      & .time-info.ytmusic-player-bar { opacity: 0; transition-delay: 0s; }
    }
    & .volume.ytmusic-player-bar { display: block; grid-area: volume; justify-self: center; }
    & #rustube-lyrics-button { grid-area: lyrics; }
    & #rustube-mini-button { grid-area: mini; }
    & .toggle-player-page-button.ytmusic-player-bar { display: block; grid-area: up; justify-self: center; }
    & .expand-button.ytmusic-player-bar, & ytmusic-player-expanding-menu.ytmusic-player-bar { display: none !important; }
  }
  &:not(.rustube-now) ytmusic-network-status-banner[current-state='OFFLINE'] ~ ytmusic-player-bar.ytmusic-app { bottom: 40px !important; }
  /* No room for everything: the rarer things go first. */
  @media (max-width: 1000px) {
    &:not(.rustube-now) ytmusic-app-layout > ytmusic-player-bar.ytmusic-app { grid-template-columns: var(--side) var(--gap) 36px 156px 36px var(--gap) calc(var(--side) - 108px) 36px 36px 0 36px; }
    &:not(.rustube-now) #rustube-mini-button { display: none; }
  }
  @media (max-width: 860px) {
    &:not(.rustube-now) ytmusic-app-layout > ytmusic-player-bar.ytmusic-app {
      --keys: 136px; --middle: 200px; grid-template-columns: var(--side) var(--gap) 0 136px 0 var(--gap) calc(var(--side) - 108px) 36px 36px 0 36px;
      & :is(.time-info, .shuffle, .repeat, .captions, .volume-slider).ytmusic-player-bar { display: none; }
      & .left-controls-buttons.ytmusic-player-bar { padding: 0; gap: 4px; }
    }
  }
  @media (max-width: 720px) {
    &:not(.rustube-now) ytmusic-app-layout > ytmusic-player-bar.ytmusic-app {
      grid-template-columns: minmax(0, 1fr) 0 0 auto 0 0 0 0 36px 0 36px;
      & .volume.ytmusic-player-bar { display: none; }
      & .left-controls-buttons.ytmusic-player-bar { gap: 2px; }
      & .content-info-wrapper.ytmusic-player-bar { margin-left: 8px; }
      & .middle-controls-buttons.ytmusic-player-bar { display: none; }
      &:is(:hover, :has(:focus-visible)) .content-info-wrapper.ytmusic-player-bar { margin-right: 0; }
    }
  }

  /* The open player page is laid out in now.js. This is for the case that it does
     not have the parts for that. */
  &:not(.rustube-now, .rustube-leaving) ytmusic-app-layout > ytmusic-player-page.ytmusic-app {
    height: calc(100vh - var(--rb-top) - var(--rb-edge)) !important; box-sizing: border-box; padding-bottom: calc(var(--rb-foot) - var(--rb-edge) + 10px);
    background: var(--rb-under), var(--rustube-picture) calc(-1 * var(--rb-menu)) calc(-1 * var(--rb-top)) / var(--rb-wide) 100vh var(--rustube-tint) !important;
  }
  & ytmusic-player-page tp-yt-paper-tab { text-transform: none; font-size: 14px; font-weight: 500; }
  & ytmusic-player-queue-item { border-radius: 12px; }
  & ytmusic-player[player-ui-state='MINIPLAYER'] { border-radius: 16px; right: 24px; bottom: calc(100vh + var(--rb-foot) + 4px); }
  @media (min-width: 2080px) { & ytmusic-player[player-ui-state='MINIPLAYER'] { bottom: calc(100vh + 12px); } }

  /* As high as the bar they stand in, so that the icons are in one line. */
  & #rustube-window { --rb-button: calc(52px / var(--rustube-zoom, 1)); }

  /* A slim scroll bar in the space beside the card. */
  & #rustube-scroll { display: none; @supports (animation-timeline: scroll()) { display: block; } position: fixed; z-index: 4; top: var(--rb-top); right: 0; bottom: var(--rb-edge); width: var(--rb-edge); }
  & #rustube-scroll div { position: absolute; right: 2px; width: 6px; height: 72px; border-radius: 3px; background: rgba(255, 255, 255, .28); opacity: 0; animation: rustube-scroll linear both; animation-timeline: scroll(root block); }
  & #rustube-scroll:is(:hover, .held) div { background: rgba(255, 255, 255, .5); }
  &:has(ytmusic-app-layout[player-page-open]) #rustube-scroll { display: none; }
}
@keyframes rustube-scroll { from { top: 0; opacity: 1; } to { top: calc(100% - 72px); opacity: 1; } }
`);

// ------------------------------------------------ the parts that are not style
const front = make('div', { id: 'rustube-front' });

// Its thumb follows the page by itself; this only lets the mouse take it.
const scrollThumb = make('div');
const scrollBar = make('div', { id: 'rustube-scroll' }, scrollThumb);
scrollBar.addEventListener('pointerdown', (event) => {
  if (event.button !== 0) return;
  event.preventDefault();
  const box = scrollBar.getBoundingClientRect(), thumb = scrollThumb.getBoundingClientRect();
  const inside = event.clientY >= thumb.top && event.clientY <= thumb.bottom;
  const grip = inside ? event.clientY - thumb.top : thumb.height / 2;
  const follow = (e) => {
    const part = (e.clientY - box.top - grip) / (box.height - thumb.height);
    const page = document.scrollingElement;
    page.scrollTop = Math.max(0, Math.min(1, part)) * (page.scrollHeight - page.clientHeight);
  };
  scrollBar.classList.add('held');
  scrollBar.setPointerCapture(event.pointerId);
  scrollBar.onpointermove = follow;
  scrollBar.onpointerup = scrollBar.onpointercancel = () => {
    scrollBar.onpointermove = null;
    scrollBar.classList.remove('held');
  };
  follow(event);
});

// The time under the mouse, over the time line.
const hoverTime = make('div', { id: 'rustube-time', hidden: true });
const clock = (seconds) => {
  const [h, m, s] = [seconds / 3600, (seconds / 60) % 60, seconds % 60].map(Math.floor);
  return `${h ? `${h}:${String(m).padStart(2, '0')}` : m}:${String(s).padStart(2, '0')}`;
};
window.addEventListener('mousemove', (event) => {
  const line = (frame.look === 'floating' || now) && event.target instanceof Element && event.target.closest('ytmusic-player-bar #progress-bar');
  const { length } = line ? songClock() : { length: 0 };
  hoverTime.hidden = !(length > 0);
  if (hoverTime.hidden) return;
  const track = (line.querySelector('#progressContainer') || line).getBoundingClientRect();
  const part = Math.max(0, Math.min(1, (event.clientX - track.left) / track.width));
  hoverTime.textContent = clock(part * length);
  hoverTime.style.left = `${track.left + part * track.width - line.closest('ytmusic-player-bar').getBoundingClientRect().left}px`;
}, { passive: true });

// YouTube loads covers in the sizes of its own layout. Where they are larger here
// they would look stretched, so this asks for them in `size`.
const sharpened = new WeakMap();
const sharpen = (cover, size) => {
  const better = () => {
    const { src } = cover, large = src.replace(/=w\d+-h\d+/, `=w${size}-h${size}`).replace(/=s\d+(?=-|$)/, `=s${size}`);
    if (sharpened.get(cover) === src) return;
    sharpened.set(cover, src);
    if (large !== src) cover.srcset = `${large} 1x`;
    else cover.removeAttribute('srcset');
  };
  if (!sharpened.has(cover)) new MutationObserver(better).observe(cover, { attributeFilter: ['src'] });
  better();
};
// The small one in the bar is 60 pixels wide.
const sharpenCover = () => {
  const cover = document.querySelector('ytmusic-player-bar img.image');
  if (cover) sharpen(cover, 208);
};

// The typeface, sent by the app once for each page.
const useFont = (files) => {
  for (const { data, range } of files) {
    const bytes = Uint8Array.from(atob(data), (c) => c.charCodeAt(0));
    document.fonts.add(new FontFace('Rubik', bytes, { weight: '300 900', unicodeRange: range }));
  }
};

// The look is made for the slim menu, and YouTube starts with the wide one. What
// the listener chooses with the menu button is kept for the next time. Where there
// is no room, for example beside the side panel, YouTube would leave the wide menu
// lying over the page. So it goes slim there, and comes back with the room.
const MENU = 'rustube-menu';
const cramped = matchMedia('(max-width: 935px)');
let menuFor = null, menuKey = null;
const setMenu = () => {
  const app = document.querySelector('ytmusic-app'), button = document.querySelector('ytmusic-nav-bar #guide-button');
  if (!app || !button) return;
  const isWide = () => !app.hasAttribute('guide-collapsed');
  if (menuFor !== cramped.matches) {
    menuFor = cramped.matches;
    let wide = false;
    try { wide = localStorage.getItem(MENU) === 'wide'; } catch { /* then it is slim */ }
    if (isWide() !== (wide && !cramped.matches)) button.click();
  }
  if (menuKey === button) return;
  menuKey = button;
  button.addEventListener('click', (event) => {
    setTimeout(() => {
      placeButtons();
      // Only what the listener does counts, and not a menu opened for a moment.
      if (!event.isTrusted || cramped.matches) return;
      try { localStorage.setItem(MENU, isWide() ? 'wide' : 'slim'); } catch { /* it starts slim again */ }
    }, 400);
  });
};
cramped.addEventListener('change', () => setTimeout(() => { if (frame.look === 'floating' && !mini) placeButtons(); }, 60));
