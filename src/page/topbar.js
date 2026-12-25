// Part of the script that runs inside the YouTube Music page. See mod.rs.

// The two buttons Rustube Music adds to the top bar.

const topButton = (id, icon, label, action) => {
  const button = make('button', { id, type: 'button', title: label, className: 'rustube-button' }, svg(icon));
  button.setAttribute('aria-label', label);
  button.addEventListener('click', (event) => {
    event.stopPropagation();
    action();
  });
  return button;
};
const menuButton = topButton('rustube-menu', icons.menu, 'Rustube Music menu', () => post({ type: 'menu' }));
const lyricsButton = topButton('rustube-lyrics-button', icons.lyrics, 'Lyrics (Ctrl+L)', () => toggleLyrics());

const placeButtons = () => {
  if (menuButton.isConnected && lyricsButton.isConnected) return;
  const bar = document.querySelector('ytmusic-nav-bar .right-content, ytmusic-nav-bar #right-content');
  if (bar) bar.prepend(lyricsButton, menuButton);
};
