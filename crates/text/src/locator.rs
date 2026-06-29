use smallvec::SmallVec;
use std::{iter, u64};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Locator(SmallVec<[u64; 2]>);

impl Locator {
    pub const fn min() -> Self {
        // SAFETY: 1 is <= 2
        Self(unsafe { SmallVec::from_const_with_len_unchecked([u64::MIN; 2], 1) })
    }

    pub const fn max() -> Self {
        // SAFETY: 1 is <= 2
        Self(unsafe { SmallVec::from_const_with_len_unchecked([u64::MAX; 2], 1) })
    }

    pub const fn min_ref() -> &'static Self {
        const { &Self::min() }
    }

    pub const fn max_ref() -> &'static Self {
        const { &Self::max() }
    }

    pub fn assign(&mut self, other: &Self) {
        // first ensure the length of the current locator is the same as the incoming one
        self.0.resize(other.0.len(), 0);
        // copy every element from other to self
        self.0.copy_from_slice(&other.0);
    }

    pub fn between(lhs: &Self, rhs: &Self) -> Self {
        // create infinite iterators to pad space gaps between locators
        let lhs = lhs.0.iter().copied().chain(iter::repeat(u64::MIN));
        let rhs = rhs.0.iter().copied().chain(iter::repeat(u64::MAX));

        let mut result = SmallVec::new();
        // compare each value
        for (lhs, rhs) in lhs.zip(rhs) {
            // calculate the mid value between
            // optimize for insertion for sequential typing
            // every new element will constantly grow near 65536
            // giving practically infinite locators between two locators
            let mid = lhs + (rhs.saturating_sub(lhs) >> 48);
            // add this mid to result locator
            result.push(mid);
            // if the calculated mid is already bigger than lhs
            // then we don't have to calculate another one
            if mid > lhs {
                break;
            }
        }
        Self(result)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Default for Locator {
    fn default() -> Self {
        Self::min()
    }
}

impl Clone for Locator {
    // create a new locator with the same internal values as the current one
    fn clone(&self) -> Self {
        Self(SmallVec::from_slice(&self.0))
    }

    // updates the existing current locator to have the same value as `source`
    fn clone_from(&mut self, source: &Self) {
        self.0.clone_from(&source.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::prelude::*;
    use std::mem;

    #[test]
    fn test_locators() {
        let mut rng = rand::rng();

        let mut lhs = Locator::default();
        let mut rhs = Locator::default();
        // generate two different locators
        while lhs == rhs {
            lhs = Locator(
                (0..rng.random_range(1..=5))
                    .map(|_| rng.random_range(0..100))
                    .collect(),
            );
            rhs = Locator(
                (0..rng.random_range(1..=5))
                    .map(|_| rng.random_range(0..100))
                    .collect(),
            );
        }

        // ensure the generated lhs is less than rhs
        if lhs > rhs {
            mem::swap(&mut lhs, &mut rhs);
        }

        // create a middle locator
        let middle = Locator::between(&lhs, &rhs);
        assert!(middle > lhs);
        assert!(middle < rhs);
        // every element from middle should directly comes from lhs or rhs
        // except the last one (this one might be generated)
        for ix in 0..middle.len() - 1 {
            assert!(
                // each value should equal to lhs value at the given index
                middle.0[ix] == *lhs.0.get(ix).unwrap_or(&0) ||
                // or rhs value
                middle.0[ix] == *rhs.0.get(ix).unwrap_or(&0)
            )
        }
    }

    // for sequential forward appending, the growth should be steady
    // and in normal cases the maximum depth growth should be <= 1
    #[test]
    fn test_sequential_forward_appending_stays_at_depth_1() {
        let mut prev = Locator::min();
        let max = Locator::max();
        for _ in 0..100_000 {
            // current new location
            let loc = Locator::between(&prev, &max);
            assert_eq!(loc.len(), 1, "sequential forward append grew past depth 1");
            prev = loc;
        }
    }

    // stimulate a more common cases where the insertion happens in-between
    #[test]
    fn test_typing_at_cursor_stays_at_depth_2() {
        // create a situation where the depth becomes 2
        // [65535]
        let initial = Locator::between(&Locator::min(), &Locator::max());
        // [0, 65535]
        let prefix = Locator::between(&Locator::min(), &initial);

        let suffix_id = initial;
        let mut prev = prefix;
        for _ in 0..100_100 {
            let loc = Locator::between(&prev, &suffix_id);
            assert_eq!(loc.len(), 2, "forward typing after split grew past depth 2");
            prev = loc;
        }
    }
}
