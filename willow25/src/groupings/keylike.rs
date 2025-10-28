use willow_data_model::prelude as wdm;

use crate::prelude::{MCC, MCL, MPL, Path, SubspaceId};

/// A keylike value is one that can be used to uniquely identify an [Entry](https://willowprotocol.org/specs/data-model/index.html#Entry) within a [namespace](https://willowprotocol.org/specs/data-model/index.html#namespace)-specific [store](https://willowprotocol.org/specs/data-model/index.html#store).
///
/// Such a key uniquely identifies an entry, because between any two non-equal entries with of equal [subspace_id](https://willowprotocol.org/specs/data-model/index.html#entry_subspace_id), [path](https://willowprotocol.org/specs/data-model/index.html#entry_path), and [namespace_id](https://willowprotocol.org/specs/data-model/index.html#entry_namespace_id), one would overwrite the other.
///
/// This trait does not include the namespace id, because our implementation separates entry storage by namespace form the get-go.
pub trait Keylike: wdm::Keylike<MCL, MCC, MPL, SubspaceId> {
    /// Returns the [subspace_id](https://willowprotocol.org/specs/data-model/index.html#entry_subspace_id) of `self`.
    fn subspace_id(&self) -> &SubspaceId;

    /// Returns the [path](https://willowprotocol.org/specs/data-model/index.html#entry_path) of `self`.
    fn path(&self) -> &Path;
}

impl wdm::Keylike<MCL, MCC, MPL, SubspaceId> for (SubspaceId, Path) {
    fn wdm_subspace_id(&self) -> &SubspaceId {
        &self.0
    }

    fn wdm_path(&self) -> &wdm::Path<MCL, MCC, MPL> {
        self.1.as_ref()
    }
}

impl Keylike for (SubspaceId, Path) {
    fn subspace_id(&self) -> &SubspaceId {
        &self.0
    }

    fn path(&self) -> &Path {
        &self.1
    }
}

impl wdm::Keylike<MCL, MCC, MPL, SubspaceId> for (Path, SubspaceId) {
    fn wdm_subspace_id(&self) -> &SubspaceId {
        &self.1
    }

    fn wdm_path(&self) -> &wdm::Path<MCL, MCC, MPL> {
        self.0.as_ref()
    }
}

impl Keylike for (Path, SubspaceId) {
    fn subspace_id(&self) -> &SubspaceId {
        &self.1
    }

    fn path(&self) -> &Path {
        &self.0
    }
}
