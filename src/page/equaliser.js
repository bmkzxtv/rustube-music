// Part of the script that runs inside the YouTube Music page. See mod.rs.

// A ten-band equaliser. Nothing is connected until it is first turned on, so
// the player's sound path is untouched for everyone who does not use it.

const BANDS = [32, 64, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
let equaliser = null;
let equaliserSettings = { on: false, gains: BANDS.map(() => 0) };

const makeFilters = (context) => BANDS.map((frequency, i) => {
  const filter = context.createBiquadFilter();
  filter.type = i === 0 ? 'lowshelf' : i === BANDS.length - 1 ? 'highshelf' : 'peaking';
  // A shelf reaches half its boost at its own frequency, so the outer two are
  // moved inwards to give what their sliders say.
  filter.frequency.value = { 32: 46, 16000: 11200 }[frequency] || frequency;
  filter.Q.value = 1.41;
  return filter;
});

const buildEqualiser = () => {
  const context = new AudioContext({ latencyHint: 'playback' });
  const input = context.createGain();
  const filters = makeFilters(context);
  filters.reduce((from, to) => { from.connect(to); return to; }, input).connect(context.destination);
  // A second set that plays nothing, only to work out the loudest point.
  const model = makeFilters(new OfflineAudioContext(1, 1, 48000));
  return { context, input, filters, model, connected: new WeakSet() };
};

// The highest point of all bands together, in decibels. Neighbours overlap, so
// it is above the highest slider.
const POINTS = Float32Array.from({ length: 200 }, (_, i) => 20 * 1000 ** (i / 199));
const loudest = (model, gains) => {
  const total = new Float32Array(POINTS.length);
  const size = new Float32Array(POINTS.length);
  const phase = new Float32Array(POINTS.length);
  model.forEach((filter, i) => {
    filter.gain.value = gains[i];
    filter.getFrequencyResponse(POINTS, size, phase);
    size.forEach((value, n) => { total[n] += 20 * Math.log10(value); });
  });
  return Math.max(0, ...total);
};

const attachEqualiser = () => {
  const m = media();
  if (!equaliser || !m || equaliser.connected.has(m)) return;
  try {
    equaliser.context.createMediaElementSource(m).connect(equaliser.input);
    equaliser.connected.add(m);
  } catch (error) {
    post({ type: 'eq-failed' });
  }
};

const setEqualiser = (settings) => {
  equaliserSettings = settings;
  if (!settings.on && !equaliser) return;
  if (!equaliser) equaliser = buildEqualiser();
  attachEqualiser();
  wakeSound();
  const { context, input, filters, model } = equaliser;
  const gains = settings.on ? settings.gains : BANDS.map(() => 0);
  const set = (parameter, value) => parameter.setTargetAtTime(value, context.currentTime, 0.03);
  filters.forEach((filter, i) => set(filter.gain, gains[i]));
  // Make room for the loudest point, so that it does not distort.
  set(input.gain, 10 ** (-loudest(model, gains) / 20));
  if (!track().playing) restSound();
};

// Once the player is connected, its sound only flows while this runs. While the
// music is paused it rests, or Windows would think that sound is still playing.
let resting = 0;
const wakeSound = () => {
  clearTimeout(resting);
  if (equaliser) equaliser.context.resume().catch(() => {});
};
const restSound = () => {
  clearTimeout(resting);
  resting = setTimeout(() => {
    if (equaliser && !track().playing) equaliser.context.suspend().catch(() => {});
  }, 1500);
};
for (const type of ['play', 'playing']) {
  document.addEventListener(type, () => {
    if (equaliserSettings.on && !equaliser) setEqualiser(equaliserSettings);
    attachEqualiser();
    wakeSound();
  }, true);
}
for (const type of ['pause', 'ended', 'emptied']) document.addEventListener(type, restSound, true);
