use willow_data_model::prelude as wdm;

use crate::prelude::*;

/// A keylike value is one that can be used to "address" an [Entry](https://willowprotocol.org/specs/data-model/index.html#Entry) within a [namespace](https://willowprotocol.org/specs/data-model/index.html#namespace).
///
/// Within a namespace, entries can be uniquely identified by their [subspace_id](https://willowprotocol.org/specs/data-model/index.html#entry_subspace_id) (of type `S`) and their [path](https://willowprotocol.org/specs/data-model/index.html#entry_path).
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
