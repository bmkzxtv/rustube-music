//! Colours from the cover of the song that plays: a dark tint, a bright accent
//! and a small blurred picture for the Floating look.
//!
//! All of it is worked out once per song from a thumbnail. The page and the
//! panel get the finished picture and only stretch it, so nothing is blurred
//! while the window draws.

use crate::settings::Blur;
use zune_jpeg::JpegDecoder;

/// The blurred picture is this small, because a blur has no detail to lose.
const WIDTH: usize = 64;
const HEIGHT: usize = 40;
/// The cover is first averaged down to this many cells each way.
const GRID: usize = 32;

type Rgb = [u8; 3];
/// OKLab: lightness, and two axes of colour. Equal steps look equally large.
type Lab = [f32; 3];

#[derive(Clone, Debug, PartialEq)]
pub struct Colours {
    /// Dark, for surfaces under white text.
    pub tint: Rgb,
    /// Bright, for small details on black.
    pub accent: Rgb,
    /// The cover, blurred. `None` when nothing plays.
    soft: Option<Vec<Lab>>,
}

/// A small picture that is stretched over the whole window.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture(Vec<Rgb>);

impl Default for Colours {
    /// When nothing plays, or the cover cannot be read.
    fn default() -> Self {
        Self {
            tint: [28, 28, 32],
            accent: [255, 154, 98],
            soft: None,
        }
    }
}

/// The address of a small JPEG version of a cover on Google's servers.
pub fn thumbnail(art: &str) -> String {
    let plain = art.split('?').next().unwrap_or(art);
    if art.contains("ytimg.com/") {
        // These also come as WebP, under a path of its own. What follows the question
        // mark is signed for that very path, so it cannot come along.
        return if plain.contains("/vi_webp/") || plain.ends_with(".webp") {
            plain.replace("/vi_webp/", "/vi/").replace(".webp", ".jpg")
        } else {
            art.to_owned()
        };
    }
    let size = "=w120-h120-l90-rj";
    match plain.rsplit_once('=') {
        Some((picture, options)) if !options.contains('/') => format!("{picture}{size}"),
        _ => format!("{plain}{size}"),
    }
}

impl Colours {
    pub fn of_jpeg(bytes: &[u8]) -> Option<Self> {
        let mut decoder = JpegDecoder::new(zune_jpeg::zune_core::bytestream::ZCursor::new(bytes));
        let pixels = decoder.decode().ok()?;
        let info = decoder.info()?;
        let (width, height) = (usize::from(info.width), usize::from(info.height));
        let channels = pixels.len().checked_div(width * height)?;
        if channels != 1 && channels != 3 {
            return None;
        }
        Self::of_pixels(width, height, |x, y| {
            let at = (y * width + x) * channels;
            [
                pixels[at],
                pixels[at + channels / 2],
                pixels[at + channels - 1],
            ]
        })
    }

    fn of_pixels(width: usize, height: usize, pixel: impl Fn(usize, usize) -> Rgb) -> Option<Self> {
        if width < 8 || height < 8 {
            return None;
        }
        // Old video thumbnails are 4:3 with black bars above and below.
        let bars = width * 3 == height * 4;
        let (top, rows) = if bars {
            (height / 8, height * 3 / 4)
        } else {
            (0, height)
        };
        let cells: Vec<Lab> = (0..GRID * GRID)
            .map(|cell| {
                let (column, row) = (cell % GRID, cell / GRID);
                let span = |i: usize, all: usize| {
                    let from = i * all / GRID;
                    from..((i + 1) * all / GRID).max(from + 1)
                };
                let (mut sum, mut count) = ([0f32; 3], 0f32);
                for y in span(row, rows) {
                    for x in span(column, width) {
                        let p = pixel(x, top + y).map(to_linear);
                        sum = std::array::from_fn(|i| sum[i] + p[i]);
                        count += 1.0;
                    }
                }
                to_lab(sum.map(|s| s / count))
            })
            .collect();
        let (tint, accent) = palette(&cells);
        // Behind the cards a face would be a brown spot in the middle. It takes the
        // cover's own colour there, unless that is like skin itself.
        let main = to_lab(tint.map(to_linear));
        let strength = main[1].hypot(main[2]);
        let mut around = cells;
        if strength > 0.02 && !like_skin(&[0.5, main[1], main[2]]) {
            for cell in around.iter_mut().filter(|c| like_skin(c)) {
                let chroma = cell[1].hypot(cell[2]) / strength;
                *cell = [cell[0], main[1] * chroma, main[2] * chroma];
            }
        }
        Some(Self {
            tint,
            accent,
            soft: Some(soften(&around)),
        })
    }

    /// What lies behind the Floating look.
    pub fn backdrop(&self, blur: Blur) -> Picture {
        let tint = to_lab(self.tint.map(to_linear));
        let cells = match (&self.soft, blur) {
            (None, _) | (_, Blur::Off) => vec![self.tint; WIDTH * HEIGHT],
            (Some(soft), Blur::Reduced) => soft
                .iter()
                .map(|c| to_rgb(mix(tint, [c[0].min(0.40), c[1], c[2]], 0.45)))
                .collect(),
            (Some(soft), Blur::Full) => soft
                .iter()
                // Bright covers are held back more, so that text stays readable.
                .map(|c| {
                    let lightness = 0.14 + 0.42 * (c[0] / (c[0] + 0.35)) * 1.35;
                    // Blurring turns neighbouring colours grey, so the main one is added.
                    let colour = |i: usize| c[i] + tint[i] * 0.55;
                    to_rgb([lightness.min(0.52), colour(1), colour(2)])
                })
                .collect(),
        };
        Picture(cells)
    }
}

impl Picture {
    /// The colour at a place between 0 and 1 each way, with soft steps between
    /// cells. A browser stretches the picture in the same way.
    ///
    /// `grain` between 0 and 1 decides which way the last digit is rounded. A
    /// different one for each pixel hides the steps that a dark, wide gradient
    /// shows on a good screen.
    pub fn at(&self, x: f32, y: f32, grain: f32) -> Rgb {
        let place = |v: f32, cells: usize| {
            let v = (v.clamp(0.0, 1.0) * cells as f32 - 0.5).clamp(0.0, (cells - 1) as f32);
            let low = v as usize;
            (low, (low + 1).min(cells - 1), v - low as f32)
        };
        let ((left, right, fx), (up, down, fy)) = (place(x, WIDTH), place(y, HEIGHT));
        let get = |x: usize, y: usize, i: usize| f32::from(self.0[y * WIDTH + x][i]);
        std::array::from_fn(|i| {
            let above = get(left, up, i) * (1.0 - fx) + get(right, up, i) * fx;
            let below = get(left, down, i) * (1.0 - fx) + get(right, down, i) * fx;
            (above * (1.0 - fy) + below * fy + grain).min(255.0) as u8
        })
    }

    /// As a small BMP inside an address, which needs no picture library.
    pub fn address(&self) -> String {
        const { assert!(WIDTH % 4 == 0, "rows need no filling up") };
        let size = 54 + WIDTH * 3 * HEIGHT;
        let mut file = Vec::with_capacity(size);
        file.extend(b"BM");
        for number in [size as u32, 0, 54, 40, WIDTH as u32, HEIGHT as u32] {
            file.extend(number.to_le_bytes());
        }
        file.extend([1, 0, 24, 0]); // one plane, 24 bits
        file.resize(54, 0);
        for y in (0..HEIGHT).rev() {
            for [r, g, b] in &self.0[y * WIDTH..(y + 1) * WIDTH] {
                file.extend([b, g, r]);
            }
        }
        format!("data:image/bmp;base64,{}", base64(&file))
    }
}

/// `#rrggbb`
pub fn hex([r, g, b]: Rgb) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Whether this may be skin, of any tone. Many covers are a face, and a face says
/// less about a song than the light, the clothes or the letters around it.
fn like_skin([lightness, a, b]: &Lab) -> bool {
    let hue = b.atan2(*a).to_degrees();
    (0.28..0.95).contains(lightness)
        && (0.02..0.135).contains(&a.hypot(*b))
        && (12.0..78.0).contains(&hue)
}

/// A dark and a bright colour that belong to the picture.
fn palette(cells: &[Lab]) -> (Rgb, Rgb) {
    /// Skin counts this much, so it only wins where there is hardly anything else.
    const SKIN: f32 = 0.15;
    const HUES: usize = 24;
    let mut area = [0f32; HUES];
    let mut vivid = [0f32; HUES];
    let mut sums = [[0f32; 2]; HUES];
    let mut coloured = 0f32;
    for cell in cells {
        let [lightness, a, b] = cell;
        let chroma = a.hypot(*b);
        let part = if like_skin(cell) { SKIN } else { 1.0 };
        // Greys, near black and near white have no hue worth counting.
        if chroma < 0.03 || *lightness < 0.12 || *lightness > 0.97 {
            continue;
        }
        let turn = b.atan2(*a).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU;
        let hue = ((turn * HUES as f32) as usize).min(HUES - 1);
        coloured += chroma.sqrt();
        area[hue] += chroma.sqrt() * part;
        // A small bright spot makes a better accent than a large dark area.
        vivid[hue] += chroma * lightness.powi(3) * part * part;
        sums[hue][0] += a * part;
        sums[hue][1] += b * part;
    }
    // A colour often lies on the line between two of them.
    let around =
        |of: &[f32; HUES], i: usize| of[i] + 0.5 * (of[(i + 1) % HUES] + of[(i + HUES - 1) % HUES]);
    let best = |of: &[f32; HUES]| {
        (0..HUES)
            .max_by(|x, y| around(of, *x).total_cmp(&around(of, *y)))
            .filter(|i| of[*i] > 0.0)
    };
    let average: f32 = cells.iter().map(|c| c[0]).sum::<f32>() / cells.len() as f32;
    coloured /= cells.len() as f32;
    // The direction of a hue, as a pair of length one.
    let direction = |i: usize| {
        let pair = [-1i32, 0, 1].map(|d| sums[(i as i32 + d).rem_euclid(HUES as i32) as usize]);
        let (a, b) = pair
            .iter()
            .fold((0.0, 0.0), |s, p| (s.0 + p[0], s.1 + p[1]));
        let length = a.hypot(b).max(1e-6);
        [a / length, b / length]
    };
    let at =
        |lightness: f32, chroma: f32, [a, b]: [f32; 2]| to_rgb([lightness, a * chroma, b * chroma]);
    // A black and white cover, or one with only a trace of colour.
    let main = best(&area);
    if let Some(main) = main {
        // Next to a blue cover's blue, its yellow stands out more than another blue.
        for (i, weight) in vivid.iter_mut().enumerate() {
            let apart = i.abs_diff(main).min(HUES - i.abs_diff(main));
            *weight *= 1.0 + 2.0 * apart as f32 / (HUES / 2) as f32;
        }
    }
    let (Some(main), Some(bright), true) = (main, best(&vivid), coloured > 0.012) else {
        let grey = 0.20 + 0.06 * average;
        return (at(grey, 0.0, [0.0, 0.0]), at(0.93, 0.0, [0.0, 0.0]));
    };
    (
        at(0.25 + 0.05 * average, 0.085, direction(main)),
        at(0.83, 0.145, direction(bright)),
    )
}

/// The middle of the cover, as wide as a window, and blurred.
fn soften(cells: &[Lab]) -> Vec<Lab> {
    let rows = GRID as f32 * HEIGHT as f32 / WIDTH as f32;
    let mut picture: Vec<Lab> = (0..WIDTH * HEIGHT)
        .map(|i| {
            let x = (i % WIDTH) * GRID / WIDTH;
            let y = (GRID as f32 - rows) / 2.0 + (i / WIDTH) as f32 * rows / HEIGHT as f32;
            cells[(y as usize).min(GRID - 1) * GRID + x]
        })
        .collect();
    // Three plain averages in a row come very close to a real Gaussian blur.
    for _ in 0..3 {
        picture = average(&picture, 7, true);
        picture = average(&picture, 7, false);
    }
    picture
}

fn average(picture: &[Lab], reach: isize, across: bool) -> Vec<Lab> {
    let (width, height) = (WIDTH as isize, HEIGHT as isize);
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .map(|(x, y)| {
            let mut sum = [0f32; 3];
            for step in -reach..=reach {
                // The edge colour goes on outside the picture.
                let (x, y) = if across {
                    ((x + step).clamp(0, width - 1), y)
                } else {
                    (x, (y + step).clamp(0, height - 1))
                };
                let cell = picture[(y * width + x) as usize];
                sum = std::array::from_fn(|i| sum[i] + cell[i]);
            }
            sum.map(|s| s / (2 * reach + 1) as f32)
        })
        .collect()
}

fn mix(from: Lab, to: Lab, part: f32) -> Lab {
    std::array::from_fn(|i| from[i] + (to[i] - from[i]) * part)
}

fn to_linear(value: u8) -> f32 {
    let v = f32::from(value) / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn to_lab([r, g, b]: [f32; 3]) -> Lab {
    let l = (0.412_221_47 * r + 0.536_332_54 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

/// Takes colour away until a screen can show the result.
fn to_rgb([lightness, mut a, mut b]: Lab) -> Rgb {
    for _ in 0..40 {
        let l = (lightness + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
        let m = (lightness - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
        let s = (lightness - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
        let rgb = [
            4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
            -1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s,
            -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
        ];
        if rgb.iter().all(|v| (-0.001..=1.001).contains(v)) {
            return rgb.map(|v| {
                let v = v.clamp(0.0, 1.0);
                let v = if v <= 0.003_130_8 {
                    v * 12.92
                } else {
                    1.055 * v.powf(1.0 / 2.4) - 0.055
                };
                (v * 255.0).round() as u8
            });
        }
        (a, b) = (a * 0.93, b * 0.93);
    }
    [(lightness.clamp(0.0, 1.0) * 255.0) as u8; 3]
}

pub fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for group in bytes.chunks(3) {
        let n = group
            .iter()
            .chain([0, 0].iter())
            .take(3)
            .fold(0u32, |n, b| n << 8 | u32::from(*b));
        for place in 0..4 {
            if place <= group.len() {
                text.push(LETTERS[(n >> (18 - 6 * place) & 63) as usize] as char);
            } else {
                text.push('=');
            }
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cover(pixel: impl Fn(usize, usize) -> Rgb) -> Colours {
        Colours::of_pixels(120, 120, pixel).unwrap()
    }

    /// Contrast as WCAG counts it.
    fn contrast(one: Rgb, two: Rgb) -> f32 {
        let light = |c: Rgb| {
            let [r, g, b] = c.map(to_linear);
            0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05
        };
        (light(one) / light(two)).max(light(two) / light(one))
    }

    fn lightest(picture: &Picture) -> Rgb {
        let all = picture.0.iter().copied();
        all.max_by(|a, b| contrast(*a, [0; 3]).total_cmp(&contrast(*b, [0; 3])))
            .unwrap()
    }

    #[test]
    fn a_blue_cover_with_a_yellow_sun() {
        let c = cover(|x, y| {
            let sun = (x as f32 - 60.0).hypot(y as f32 - 50.0) < 30.0;
            if sun {
                [245, 198, 46]
            } else {
                [29, 69, 184]
            }
        });
        let [r, g, b] = c.tint;
        assert!(b > r + 40 && b > g + 20, "dark blue: {:?}", c.tint);
        let [r, g, b] = c.accent;
        assert!(r > 200 && g > 170 && b < 150, "yellow: {:?}", c.accent);
    }

    #[test]
    fn every_cover_gives_readable_colours() {
        for r in (0..=255).step_by(51) {
            for g in (0..=255).step_by(51) {
                for b in (0..=255).step_by(51) {
                    let c = cover(|x, y| {
                        if (x / 20 + y / 20) % 3 == 0 {
                            [255 - r, g, b].map(|v: usize| v as u8)
                        } else {
                            [r, g, b].map(|v| v as u8)
                        }
                    });
                    let name = format!("{r} {g} {b}: {c:?}");
                    assert!(contrast(c.tint, [255; 3]) > 9.0, "tint {name}");
                    assert!(contrast(c.accent, [0; 3]) > 7.0, "accent {name}");
                    let full = lightest(&c.backdrop(Blur::Full));
                    // The page lies on it with 45% black in between.
                    let under = full.map(|v| (f32::from(v) * 0.55) as u8);
                    assert!(contrast(under, [255; 3]) > 7.0, "{full:?} {name}");
                    // The top bar has only 15% between.
                    let bar = full.map(|v| (f32::from(v) * 0.85) as u8);
                    assert!(contrast(bar, [255; 3]) > 4.5, "{full:?} {name}");
                }
            }
        }
    }

    #[test]
    fn a_face_does_not_make_everything_brown() {
        const FACES: [Rgb; 4] = [
            [236, 188, 162],
            [214, 156, 126],
            [160, 106, 78],
            [96, 62, 46],
        ];
        for skin in FACES {
            // Mostly face, dark hair, and a little turquoise light behind.
            let c = cover(|x, y| match (x, y) {
                (100.., _) => [40, 170, 190],
                (_, 0..=25) => [18, 14, 16],
                _ => skin,
            });
            for [r, g, b] in [c.tint, c.accent] {
                assert!(b > r + 30 && g > r + 25, "{skin:?} {c:?}");
            }
            let [r, _, b] = c.backdrop(Blur::Full).at(0.4, 0.5, 0.5);
            assert!(b > r + 10, "the middle too: {skin:?} {r} {b}");
            // With nothing else on it, the skin's own warm colour is right.
            let [r, g, b] = cover(|_, _| skin).tint;
            assert!(r > g && g > b, "{skin:?} {r} {g} {b}");
        }
        // An orange cover is not a face.
        let [r, g, b] = cover(|x, _| {
            if x < 90 {
                [240, 120, 20]
            } else {
                [30, 90, 200]
            }
        })
        .tint;
        assert!(r > g + 20 && g > b, "{r} {g} {b}");
    }

    #[test]
    fn grey_covers_stay_grey() {
        let c = cover(|x, _| [(x * 2) as u8; 3]);
        let spread = |c: Rgb| c.iter().max().unwrap() - c.iter().min().unwrap();
        assert!(spread(c.tint) < 4 && spread(c.accent) < 4, "{c:?}");
    }

    #[test]
    fn the_blur_can_be_turned_down_and_off() {
        let c = cover(|x, _| if x < 60 { [200, 30, 30] } else { [20, 60, 200] });
        let range = |blur| {
            let p = c.backdrop(blur);
            let (left, right) = (p.at(0.05, 0.5, 0.5), p.at(0.95, 0.5, 0.5));
            (0..3).map(|i| left[i].abs_diff(right[i]) as u32).sum()
        };
        let [off, reduced, full]: [u32; 3] = [Blur::Off, Blur::Reduced, Blur::Full].map(range);
        assert!(
            off == 0 && reduced > 20 && full > reduced + 20,
            "{off} {reduced} {full}"
        );
        assert_eq!(c.backdrop(Blur::Off).at(0.3, 0.7, 0.5), c.tint);
        // Nothing jumps from one cell to the next.
        let p = c.backdrop(Blur::Full);
        for i in 1..200 {
            let (a, b) = (
                p.at((i - 1) as f32 / 200.0, 0.4, 0.5),
                p.at(i as f32 / 200.0, 0.4, 0.5),
            );
            assert!((0..3).all(|k| a[k].abs_diff(b[k]) <= 6), "{a:?} {b:?}");
        }
    }

    #[test]
    fn black_bars_of_old_thumbnails_are_left_out() {
        let bars = Colours::of_pixels(480, 360, |_, y| {
            if (45..315).contains(&y) {
                [180, 40, 60]
            } else {
                [0; 3]
            }
        });
        let plain = Colours::of_pixels(480, 270, |_, _| [180, 40, 60]);
        assert_eq!(bars, plain);
        assert!(plain.is_some());
    }

    #[test]
    fn reads_a_real_jpeg_and_nothing_else() {
        let file = include_bytes!("../assets/test-cover.jpg");
        let c = Colours::of_jpeg(file).unwrap();
        assert!(c.tint[2] > c.tint[0] + 40, "{c:?}");
        assert_eq!(Colours::of_jpeg(b"<html>not a picture"), None);
        assert_eq!(Colours::of_jpeg(&file[..file.len() / 40]), None);
    }

    #[test]
    fn asks_for_small_jpegs() {
        assert_eq!(
            thumbnail("https://lh3.googleusercontent.com/abc=w544-h544-l90-rj"),
            "https://lh3.googleusercontent.com/abc=w120-h120-l90-rj"
        );
        assert_eq!(
            thumbnail("https://lh3.googleusercontent.com/abc"),
            "https://lh3.googleusercontent.com/abc=w120-h120-l90-rj"
        );
        assert_eq!(
            thumbnail("https://i.ytimg.com/vi_webp/x/hqdefault.webp?a=b"),
            "https://i.ytimg.com/vi/x/hqdefault.jpg"
        );
        // This one is what its signature is for.
        let signed = "https://i.ytimg.com/vi/x/hq720.jpg?sqp=a&rs=b=";
        assert_eq!(thumbnail(signed), signed);
        assert_eq!(
            thumbnail("https://lh3.googleusercontent.com/abc=w60-h60?x=1"),
            "https://lh3.googleusercontent.com/abc=w120-h120-l90-rj"
        );
    }

    #[test]
    fn the_picture_becomes_an_address() {
        assert_eq!(base64(b"Rust"), "UnVzdA==");
        assert_eq!(base64(b"Rus"), "UnVz");
        let address = Colours::default().backdrop(Blur::Full).address();
        assert!(address.starts_with("data:image/bmp;base64,Qk"));
        assert_eq!(
            address.len(),
            22 + (54 + WIDTH * 3 * HEIGHT).div_ceil(3) * 4
        );
    }
}
