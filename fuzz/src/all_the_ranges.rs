use arbitrary::Arbitrary;
use std::ops::{Range, RangeFrom, RangeInclusive, RangeTo, RangeToInclusive};

#[derive(Arbitrary, Debug)]
pub enum Ranges {
    Range(Range<usize>),
    RangeFrom(RangeFrom<usize>),
    RangeFull,
    RangeTo(RangeTo<usize>),
    RangeInclusive(RangeInclusive<usize>),
    RangeToInclusive(RangeToInclusive<usize>),
}
