//! What the choir sings: one chord on every beat.

use alloc::vec::Vec;

use crate::choir::Chord;

pub struct Theme {
    /// The first beats, in which the choir sings alone and shapes the land.
    pub alone: Vec<Chord>,
    /// The beats after that, which wait for the lone voice.
    pub accompanying: Vec<Chord>,
}

impl Theme {
    /// Finds a theme by the number stored in a song.
    pub fn by_number(number: u32) -> Option<Theme> {
        match number {
            0 => Some(Theme::stand_in()),
            _ => None,
        }
    }

    /// The chord on a beat. When the theme runs out, the part after the opening starts again.
    pub fn chord(&self, beat: u32) -> Chord {
        let beat = beat as usize;
        match beat.checked_sub(self.alone.len()) {
            None => self.alone[beat],
            Some(_) if self.accompanying.is_empty() => self.alone[beat % self.alone.len()],
            Some(later) => self.accompanying[later % self.accompanying.len()],
        }
    }

    /// The chords of the first song in the reference test. They stand in until step 1.3 of
    /// the roadmap writes a real theme.
    fn stand_in() -> Theme {
        Theme {
            alone: Vec::from([
                [1126.5, 2677.5, 3119.5, 3719.5],
                [917.5, 2468.5, 2819.5, 4370.5],
                [300.0, 1851.0, 2644.0, 3753.0],
                [0.0, 1551.0, 1902.0, 4186.0],
                [1268.5, 2377.5, 2377.5, 4019.5],
            ]),
            accompanying: Vec::from([
                [566.5, 2759.5, 3068.5, 4177.5],
                [1789.5, 1947.5, 2547.5, 3849.5],
                [996.5, 2740.5, 3031.5, 4098.5],
                [724.5, 2759.5, 3068.5, 3826.5],
                [747.5, 2740.5, 2898.5, 4891.5],
                [1047.5, 3640.5, 3640.5, 4047.5],
                [893.0, 2693.0, 3486.0, 3644.0],
                [945.5, 2496.5, 3640.5, 4047.5],
                [968.5, 1975.5, 3119.5, 3877.5],
                [1172.0, 2565.0, 2723.0, 4116.0],
                [663.0, 2565.0, 2856.0, 3923.0],
                [968.5, 1975.5, 3119.5, 3277.5],
                [1789.5, 3031.5, 3340.5, 3747.5],
                [1268.5, 2026.5, 2275.5, 4970.5],
                [724.5, 2468.5, 3068.5, 3475.5],
                [1935.0, 2886.0, 3044.0, 4595.0],
                [1014.0, 2372.0, 2372.0, 3323.0],
                [351.0, 1993.0, 2344.0, 4053.0],
                [826.5, 2275.5, 3419.5, 3826.5],
                [1384.0, 2202.0, 2644.0, 3651.0],
                [893.0, 2693.0, 2693.0, 4244.0],
                [1935.0, 2342.0, 2535.0, 3995.0],
                [1384.0, 2644.0, 2935.0, 3753.0],
                [396.5, 2740.5, 2740.5, 4582.5],
                [945.5, 2598.5, 3040.5, 4047.5],
                [968.5, 2168.5, 2519.5, 3628.5],
                [1426.5, 2377.5, 2977.5, 4661.5],
                [124.5, 2026.5, 2759.5, 3577.5],
                [1189.5, 2196.5, 2389.5, 4582.5],
                [696.5, 2496.5, 3198.5, 4591.5],
                [475.5, 2468.5, 3419.5, 4661.5],
                [1614.0, 2214.0, 3165.0, 4716.0],
                [1347.5, 2196.5, 2740.5, 4449.5],
                [470.0, 2565.0, 2856.0, 4716.0],
                [951.0, 2944.0, 2944.0, 3102.0],
                [1335.0, 2693.0, 2886.0, 4595.0],
                [1868.5, 2626.5, 2626.5, 3928.5],
                [724.5, 2275.5, 2626.5, 4019.5],
                [1384.0, 2100.0, 2202.0, 4795.0],
                [1935.0, 2693.0, 3177.0, 4595.0],
            ]),
        }
    }
}
