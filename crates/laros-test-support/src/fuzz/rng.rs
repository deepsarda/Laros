//! A small seeded random number generator (SplitMix64), so every fuzz case is a pure function
//! of its seed and index and reproduces exactly.

/// SplitMix64: one 64-bit state, advanced by a fixed odd constant and mixed on output.
#[derive(Debug, Clone)]
pub struct Rng {
    state: u64,
}

const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;

impl Rng {
    /// A generator starting from `seed`.
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// The generator of case `index` of a run seeded with `seed`: each case has a stream of
    /// its own, so one case reproduces without generating the cases before it.
    #[must_use]
    pub fn for_case(seed: u64, index: usize) -> Self {
        let mut mixer = Self::new(seed ^ (index as u64).wrapping_mul(0xD1B5_4A32_D192_ED03));
        Self::new(mixer.next_u64())
    }

    /// The next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(GOLDEN);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0..n`.
    ///
    /// # Panics
    /// Panics if `n` is `0`.
    pub fn below(&mut self, n: usize) -> usize {
        assert!(n > 0, "Rng::below(0)");
        (self.next_u64() % n as u64) as usize
    }

    /// A number in `lo..=hi`.
    pub fn between(&mut self, lo: usize, hi: usize) -> usize {
        lo + self.below(hi - lo + 1)
    }

    /// `true` with probability `1 / n`.
    pub fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }

    /// `true` with probability `per_mille / 1000`.
    pub fn per_mille(&mut self, per_mille: usize) -> bool {
        self.below(1000) < per_mille
    }

    /// One of `items`, chosen uniformly.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }

    /// A character boundary of `text`, from `0` to `text.len()` inclusive.
    pub fn char_boundary(&mut self, text: &str) -> usize {
        let count = text.chars().count();
        let nth = self.below(count + 1);
        text.char_indices()
            .nth(nth)
            .map_or(text.len(), |(at, _)| at)
    }
}

/// A 64-bit FNV-1a hash of `text`: a fixed, platform-independent seed for a named test.
#[must_use]
pub fn seed_of(text: &str) -> u64 {
    text.bytes().fold(0xCBF2_9CE4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01B3)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_case_stream_depends_only_on_the_seed_and_the_index() {
        let draw = |seed, index| {
            let mut rng = Rng::for_case(seed, index);
            (0..4).map(|_| rng.next_u64()).collect::<Vec<_>>()
        };
        assert_eq!(draw(7, 3), draw(7, 3));
        assert_ne!(draw(7, 3), draw(7, 4));
        assert_ne!(draw(7, 3), draw(8, 3));
    }

    #[test]
    fn splitmix_matches_its_reference_output() {
        // The reference SplitMix64 from seed 0 (Steele, Lea and Flood, 2014).
        let mut rng = Rng::new(0);
        assert_eq!(rng.next_u64(), 0xE220_A839_7B1D_CDAF);
        assert_eq!(rng.next_u64(), 0x6E78_9E6A_A1B9_65F4);
        assert_eq!(rng.next_u64(), 0x06C4_5D18_8009_454F);
    }

    #[test]
    fn char_boundaries_never_split_a_character() {
        let mut rng = Rng::new(1);
        let text = "aé名😀\r\n";
        for _ in 0..200 {
            let at = rng.char_boundary(text);
            assert!(text.is_char_boundary(at), "{at}");
        }
        assert_eq!(rng.char_boundary(""), 0);
    }

    #[test]
    fn fnv_seed_is_stable() {
        assert_eq!(seed_of(""), 0xCBF2_9CE4_8422_2325);
        assert_eq!(seed_of("a"), 0xAF63_DC4C_8601_EC8C);
    }
}
