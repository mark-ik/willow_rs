use willow_data_model::prelude as wdm;

use crate::prelude::*;

/// A coordinatelike value represents a point in the [three-dimensional willow space](https://willowprotocol.org/specs/grouping-entries/index.html#D3Range) (within a given [namespace](https://willowprotocol.org/specs/data-model/index.html#namespace)).
///
/// This trait does not include the namespace id, because our implementation separates entry storage by namespace from the get-go.
pub trait Coordinatelike: Keylike + wdm::Coordinatelike<MCL, MCC, MPL, SubspaceId> {
    /// Returns the [timestamp](https://willowprotocol.org/specs/data-model/index.html#entry_timestamp) of `self`.
    fn timestamp(&self) -> Timestamp;
}

impl<T> Coordinatelike for T
where
    T: Keylike + wdm::Coordinatelike<MCL, MCC, MPL, SubspaceId>,
{
    fn timestamp(&self) -> Timestamp {
        self.wdm_timestamp()
    }
}

// SPT

impl wdm::Keylike<MCL, MCC, MPL, SubspaceId> for (SubspaceId, Path, Timestamp) {
    fn wdm_subspace_id(&self) -> &SubspaceId {
        &self.0
    }

    fn wdm_path(&self) -> &wdm::Path<MCL, MCC, MPL> {
        (&self.1).into()
    }
}

impl wdm::Coordinatelike<MCL, MCC, MPL, SubspaceId> for (SubspaceId, Path, Timestamp) {
    fn wdm_timestamp(&self) -> Timestamp {
        self.2
    }
}

// STP

impl wdm::Keylike<MCL, MCC, MPL, SubspaceId> for (SubspaceId, Timestamp, Path) {
    fn wdm_subspace_id(&self) -> &SubspaceId {
        &self.0
    }

    fn wdm_path(&self) -> &wdm::Path<MCL, MCC, MPL> {
        (&self.2).into()
    }
}

impl wdm::Coordinatelike<MCL, MCC, MPL, SubspaceId> for (SubspaceId, Timestamp, Path) {
    fn wdm_timestamp(&self) -> Timestamp {
        self.1
    }
}

// PST

impl wdm::Keylike<MCL, MCC, MPL, SubspaceId> for (Path, SubspaceId, Timestamp) {
    fn wdm_subspace_id(&self) -> &SubspaceId {
        &self.1
    }

    fn wdm_path(&self) -> &wdm::Path<MCL, MCC, MPL> {
        (&self.0).into()
    }
}

impl wdm::Coordinatelike<MCL, MCC, MPL, SubspaceId> for (Path, SubspaceId, Timestamp) {
    fn wdm_timestamp(&self) -> Timestamp {
        self.2
    }
}

// PTS

impl wdm::Keylike<MCL, MCC, MPL, SubspaceId> for (Path, Timestamp, SubspaceId) {
    fn wdm_subspace_id(&self) -> &SubspaceId {
        &self.2
    }

    fn wdm_path(&self) -> &wdm::Path<MCL, MCC, MPL> {
        (&self.0).into()
    }
}

impl wdm::Coordinatelike<MCL, MCC, MPL, SubspaceId> for (Path, Timestamp, SubspaceId) {
    fn wdm_timestamp(&self) -> Timestamp {
        self.1
    }
}

// TSP

impl wdm::Keylike<MCL, MCC, MPL, SubspaceId> for (Timestamp, SubspaceId, Path) {
    fn wdm_subspace_id(&self) -> &SubspaceId {
        &self.1
    }

    fn wdm_path(&self) -> &wdm::Path<MCL, MCC, MPL> {
        (&self.2).into()
    }
}

impl wdm::Coordinatelike<MCL, MCC, MPL, SubspaceId> for (Timestamp, SubspaceId, Path) {
    fn wdm_timestamp(&self) -> Timestamp {
        self.0
    }
}

// TPS

impl wdm::Keylike<MCL, MCC, MPL, SubspaceId> for (Timestamp, Path, SubspaceId) {
    fn wdm_subspace_id(&self) -> &SubspaceId {
        &self.2
    }

    fn wdm_path(&self) -> &wdm::Path<MCL, MCC, MPL> {
        (&self.1).into()
    }
}

impl wdm::Coordinatelike<MCL, MCC, MPL, SubspaceId> for (Timestamp, Path, SubspaceId) {
    fn wdm_timestamp(&self) -> Timestamp {
        self.0
    }
}
