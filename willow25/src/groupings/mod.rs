use willow_data_model as wdm;

use crate::prelude::*;

pub use wdm::groupings::WillowRange;

mod keylike;
pub use keylike::*;

mod coordinatelike;
pub use coordinatelike::*;

mod range_3d;
pub use range_3d::*;

mod area;
pub use area::*;

/// A [`WillowRange`] of [SubspaceIds](https://willowprotocol.org/specs/data-model/index.html#SubspaceId).
///
/// [TODO example]
///
/// [Specification](https://willowprotocol.org/specs/grouping-entries/index.html#SubspaceRange)
pub type SubspaceRange = WillowRange<SubspaceId>;

/// A [`WillowRange`] of [Paths](https://willowprotocol.org/specs/data-model/index.html#Path).
///
/// [TODO example]
///
/// [Specification](https://willowprotocol.org/specs/grouping-entries/index.html#PathRange)
pub type PathRange = WillowRange<Path>;

/// A [`WillowRange`] of [Timestamps](https://willowprotocol.org/specs/data-model/index.html#Timestamp).
///
/// [TODO example]
///
/// [Specification](https://willowprotocol.org/specs/grouping-entries/index.html#TimeRange)
pub type TimeRange = wdm::groupings::TimeRange;
