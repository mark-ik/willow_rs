use crate::prelude::*;

#[cfg(feature = "dev")]
use arbitrary::Arbitrary;
use core::cmp::Ordering::{self, Equal, Greater, Less};
use order_theory::{GreatestElement, LeastElement};

//TODO: If we define a dedicated ReconciliationDiscriminant (ew, name) struct,
// we can make use of order theory traits

/// The range of [scoped area indices](TODO:) whithin which [region based set reconcilliation](TODO:) is to be performed.
pub type ReconciliationRange = WillowRange<(Timestamp, Path, SubspaceId)>;

impl Default for ReconciliationRange {
    fn default() -> Self {
        ReconciliationRange::Open((Timestamp::least(), Path::least(), SubspaceId::least()))
    }
}

impl Grouping for ReconciliationRange {
    fn includes<Coord>(&self, coord: &Coord) -> bool
    where
        Coord: Coordinatelike + ?Sized,
    {
        let (timestamp, path, subspace_id) = self.start();

        match coord.timestamp().cmp(timestamp) {
            Less => return false,
            Equal => match coord.path().cmp(path) {
                Less => return false,
                Equal if coord.subspace_id() < subspace_id => return false,
                _ => {}
            },
            _ => {}
        }

        match self.end() {
            Some((timestamp, path, subspace_id)) => match coord.timestamp().cmp(timestamp) {
                Greater => false,
                Equal => match coord.path().cmp(path) {
                    Greater => false,
                    Equal => coord.subspace_id() < subspace_id,
                    Less => true,
                },
                Less => true,
            },
            None => true,
        }
    }

    fn intersection(&self, other: &Self) -> Result<Self, EmptyGrouping> {
        self.intersection_willow_range(other)
    }
}

impl From<TimeRange> for ReconciliationRange {
    fn from(value: TimeRange) -> Self {
        let (start, end) = value.into_parts();
        let start = (start, Path::least(), SubspaceId::least());
        match end {
            Some(timestamp) => ReconciliationRange::new_closed(
                start,
                (timestamp, Path::greatest(), SubspaceId::greatest()),
            ),
            None => ReconciliationRange::new_open(start),
        }
    }
}

#[derive(Default, Debug, PartialEq, Eq, Clone)]
#[cfg_attr(feature = "dev", derive(Arbitrary))]
pub struct AreaSlice {
    subspace: Option<SubspaceId>,
    path: Path,
    reconciliation_range: ReconciliationRange,
}

impl AreaSlice {
    pub fn new(
        subspace: Option<SubspaceId>,
        path: Path,
        reconciliation_range: ReconciliationRange,
    ) -> Self {
        Self {
            subspace,
            path,
            reconciliation_range,
        }
    }

    pub fn full() -> Self {
        AreaSlice::default()
    }

    pub fn enclosing_area(&self) -> Area {
        let start_time = self.reconciliation_range.start().timestamp();
        let times = match self.reconciliation_range.end() {
            Some((end, _, _)) => WillowRange::new_closed(start_time, end.clone()),
            None => WillowRange::new_open(start_time),
        };
        Area::new(self.subspace.clone(), self.path.clone(), times)
    }

    pub fn reconciliation_range(&self) -> &ReconciliationRange {
        &self.reconciliation_range
    }
}

impl PartialOrd for AreaSlice {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        if self == other {
            return Some(Ordering::Equal);
        }

        match (self.subspace.as_ref(), other.subspace.as_ref()) {
            (Some(a), Some(b)) if a != b => return None,
            (None, Some(_)) if !self.path.is_prefix_of(&other.path) => return None,
            (Some(_), None) if !other.path.is_prefix_of(&self.path) => return None,
            _ => {}
        }

        self.reconciliation_range
            .partial_cmp(&other.reconciliation_range)
    }
}

impl Grouping for AreaSlice {
    fn includes<Coord>(&self, coord: &Coord) -> bool
    where
        Coord: Coordinatelike + ?Sized,
    {
        subspace_includes_subspace(self.subspace.as_ref(), Some(coord.subspace_id()))
            && self.path.is_prefix_of(coord.path())
            && self.reconciliation_range.includes(coord)
    }

    fn intersection(&self, other: &Self) -> Result<Self, EmptyGrouping> {
        let path = if !self.path.is_related_to(&other.path) {
            return Err(EmptyGrouping);
        } else {
            self.path.clone().max(other.path.clone())
        };

        let subspace = match (self.subspace.as_ref(), other.subspace.as_ref()) {
            (Some(a), Some(b)) if a != b => return Err(EmptyGrouping),
            (a, b) => a.max(b).cloned(),
        };

        let reconciliation_range = self
            .reconciliation_range
            .intersection(&other.reconciliation_range)?;

        Ok(Self {
            subspace,
            path,
            reconciliation_range,
        })
    }
}
