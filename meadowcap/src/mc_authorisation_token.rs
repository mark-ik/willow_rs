use willow_data_model::prelude::*;

use crate::WriteCapability;

/// The Willow [authorisation token](https://willowprotocol.org/specs/meadowcap/index.html#MeadowcapAuthorisationToken) provided by Meadowcap.
pub struct McAuthorisationToken<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
> {
    capability: WriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >,
    signature: UserSignature,
}

impl<
    const MCL: usize,
    const MCC: usize,
    const MPL: usize,
    NamespacePublicKey,
    NamespaceSignature,
    UserPublicKey,
    UserSignature,
>
    McAuthorisationToken<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    >
{
    /// Returns a reference to the write capability.
    pub fn capability(
        &self,
    ) -> &WriteCapability<
        MCL,
        MCC,
        MPL,
        NamespacePublicKey,
        NamespaceSignature,
        UserPublicKey,
        UserSignature,
    > {
        &self.capability
    }

    /// Returns a reference to the signature.
    pub fn signature(&self) -> &UserSignature {
        &self.signature
    }

    /// Takes ownership of the authorisation token and returns its capability and signature by value.
    pub fn into_components(
        self,
    ) -> (
        WriteCapability<
            MCL,
            MCC,
            MPL,
            NamespacePublicKey,
            NamespaceSignature,
            UserPublicKey,
            UserSignature,
        >,
        UserSignature,
    ) {
        (self.capability, self.signature)
    }
}

// impl<
//     const MCL: usize,
//     const MCC: usize,
//     const MPL: usize,
//     NamespacePublicKey,
//     NamespaceSignature,
//     UserPublicKey,
//     UserSignature,
//     PD,
// > AuthorisationToken<MCL, MCC, MPL, NamespacePublicKey, UserPublicKey, PD>
//     for McAuthorisationToken<
//         MCL,
//         MCC,
//         MPL,
//         NamespacePublicKey,
//         NamespaceSignature,
//         UserPublicKey,
//         UserSignature,
//     >
// {
//     type Ingredients;

//     type CreationError;

//     fn new_for_entry<E>(
//         entry: &E,
//         ingredients: &Self::Ingredients,
//     ) -> Result<Self, Self::CreationError>
//     where
//         E: Entrylike<MCL, MCC, MPL, NamespacePublicKey, UserPublicKey, PD> + ?Sized,
//     {
//         todo!()
//     }

//     fn does_authorise<E>(&self, entry: &E) -> bool
//     where
//         E: Entrylike<MCL, MCC, MPL, NamespacePublicKey, UserPublicKey, PD> + ?Sized,
//     {
//         todo!()
//     }
// }
