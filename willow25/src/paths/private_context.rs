use core::fmt;

use crate::prelude::*;
use ufotofu::{
    codec::Blame,
    codec_prelude::{RelativeDecodable, RelativeEncodable},
};
use willow_data_model::paths::ComponentsNotRelatedError;

wrapper! {
  /// The [`PrivatePathContext`](https://willowprotocol.org/specs/encodings/index.html#PrivatePathContext) necessary to privately encode a [`Path`] relative to one of its prefixes, while keeping secret all Components that coincide with a third Path.
  #[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Hash)]
  PrivatePathContext; willow_data_model::paths::PrivatePathContext<MCL, MCC, MPL>
}

impl fmt::Debug for PrivatePathContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl PrivatePathContext {
    /// Returns a new [`PrivatePathContext`] with the given private and relative paths.
    ///
    /// Will return a [`ComponentsNotRelatedError`] if the given private and relative paths are not [related](https://willowprotocol.org/specs/data-model/index.html#path_related).
    pub fn new(private: Path, rel: Path) -> Result<Self, ComponentsNotRelatedError> {
        let inner = willow_data_model::paths::PrivatePathContext::new(private.into(), rel.into())?;

        Ok(Self(inner))
    }

    /// Returns a new [`PrivatePathContext`] with the given private and relative paths *without* checking if the given private and relative paths are [related](https://willowprotocol.org/specs/data-model/index.html#path_related).
    ///
    /// #### Safety
    ///
    /// Undefined behaviour if private and rel are not [related](https://willowprotocol.org/specs/data-model/index.html#path_related).
    pub unsafe fn new_unchecked(private: Path, rel: Path) -> Self {
        let inner = unsafe {
            willow_data_model::paths::PrivatePathContext::new_unchecked(private.into(), rel.into())
        };

        Self(inner)
    }

    /// Returns the private path of `&self`.
    pub fn private(&self) -> &Path {
        <&willow_data_model::paths::Path<4096, 4096, 4096> as Into<&Path>>::into(self.0.private())
    }

    /// Returns the relative path of `&self`.
    pub fn rel(&self) -> &Path {
        <&willow_data_model::paths::Path<4096, 4096, 4096> as Into<&Path>>::into(self.0.rel())
    }
}

impl RelativeEncodable<PrivatePathContext> for Path {
    async fn relative_encode<C>(
        &self,
        rel: &PrivatePathContext,
        consumer: &mut C,
    ) -> Result<(), C::Error>
    where
        C: ufotofu::BulkConsumer<Item = u8> + ?Sized,
    {
        self.0
            .relative_encode(
                <&willow_data_model::paths::PrivatePathContext<4096, 4096, 4096>>::from(rel),
                consumer,
            )
            .await
    }

    fn can_be_encoded_relative_to(&self, rel: &PrivatePathContext) -> bool {
        self.0
            .can_be_encoded_relative_to(<&willow_data_model::paths::PrivatePathContext<
                4096,
                4096,
                4096,
            >>::from(rel))
    }
}

impl RelativeDecodable<PrivatePathContext> for Path {
    type ErrorReason = Blame;

    async fn relative_decode<P>(
        rel: &PrivatePathContext,
        producer: &mut P,
    ) -> Result<Self, ufotofu::codec::DecodeError<P::Final, P::Error, Self::ErrorReason>>
    where
        P: ufotofu::BulkProducer<Item = u8> + ?Sized,
        Self: Sized,
    {
        let inner = willow_data_model::paths::Path::<4096, 4096, 4096>::relative_decode(
            <&willow_data_model::paths::PrivatePathContext<4096, 4096, 4096>>::from(rel),
            producer,
        )
        .await?;

        Ok(Self(inner))
    }
}
