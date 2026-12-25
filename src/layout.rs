//! Where the player and the side panel lie in the window.

/// The panel's width, before the monitor's scale.
pub const PANEL: f64 = 376.0;
/// The player keeps at least this width. In a smaller window the panel covers it.
const PLAYER: f64 = 420.0;

/// Physical pixels, from the window's top left corner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Place {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// The player's place, and the panel's if it were open.
pub fn places((width, height): (i32, i32), scale: f64, panel: bool) -> (Place, Place) {
    let px = |n: f64| (n * scale).round() as i32;
    let height = height.max(1);
    let side = px(PANEL).min(width).max(1);
    let panel_place = Place {
        x: width - side,
        y: 0,
        width: side,
        height,
    };
    let beside = (width - side).max(px(PLAYER).min(width));
    let player = Place {
        x: 0,
        y: 0,
        width: if panel { beside } else { width }.max(1),
        height,
    };
    (player, panel_place)
}

/// Whether the panel lies on a part of the player, because both do not fit.
pub fn covers(player: Place, panel: Place) -> bool {
    player.x + player.width > panel.x
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pages_fill_the_window() {
        let (player, _) = places((1180, 780), 1.0, false);
        assert_eq!(
            player,
            Place {
                x: 0,
                y: 0,
                width: 1180,
                height: 780
            }
        );
        let (player, panel) = places((1770, 1170), 1.5, true);
        assert_eq!((player.width, panel.x, panel.width), (1206, 1206, 564));
        assert_eq!(player.width + panel.width, 1770);
    }

    #[test]
    fn a_small_window_keeps_the_player_usable() {
        let (player, panel) = places((600, 500), 1.0, true);
        assert_eq!((player.width, panel.x), (420, 224));
        assert!(covers(player, panel));
        // From this width on both fit.
        for (width, covered) in [(1193, true), (1194, false), (1770, false)] {
            let (player, panel) = places((width, 900), 1.5, true);
            assert_eq!(covers(player, panel), covered, "{width}");
        }
        // Even smaller than the window can be made.
        for window in [(1, 1), (10, 300), (300, 10)] {
            let (player, panel) = places(window, 1.0, true);
            assert!(player.width > 0 && player.height > 0 && panel.width > 0);
        }
    }
}
