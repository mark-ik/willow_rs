# 0.8.0

#### Breaking

Convert drop format export payload producer to opaque `ExportSlice` type.

#### Non-Breaking

Improve throughput of some codecs using `ufotofu` bulk processing APIs.

Update `bab_rs` dependency to version `0.8.3` for improved throughput of `PersistentStore` payload operations.

# 0.7.12

Fix possible under/overflows when decoding ill-formed drop format data, reporting errors in these cases.

# 0.7.12-alpha.1

Add `SummarisableStore` trait and implementations for `PersistentStore` and `MemoryStore`.

Add `SplittableStore` trait and implementations for `PersistentStore` and `MemoryStore`.

Add `LengthyAuthorisedEntry`, `Fingerprint`, and `Summary` structs, which are
the core data types used to determine store reconciliation.

Add `AreaSlice`,`ReconciliationRange`, and `ReconciliationIndex` structs, which
describe groupings useful for store reconciliation.

Add `Monoid` trait describing combination operations for `Fingerprint` and
`Summary` values.

Update `bab_rs` dependency to `0.8.2`, and enable its `ufotofu-compat` feature.

# 0.7.11

Fix a bug in timestamp creation that dated the "present moment" one day into the future.

Fix
[`EncodePrivateAreaAlmostInArea`](https://willowprotocol.org/specs/encodings/index.html#EncodePrivateAreaAlmostInArea)
decoding implementation.

Unconstrain the `Final` type of the consumer argument to
`PersistentStore::subspaces`.

Add `MemoryStore::subspaces` and `MemoryStore::namespaces`.

Add `authorisation::authorised_entry::AuthorisedEntryWithPayload`, a
`dev`-feature-gated struct with an `Arbitrary` impl for generating authorised
Entries and a matching payload.

# 0.7.10

Add `Area::almost_includes_area`.

Improve some `Arbitrary` implementations.

Implement
[`EncodeEntryInNamespaceArea`](https://willowprotocol.org/specs/encodings/index.html#encsec_EncodeEntryInNamespaceArea),
[`EncodeMeadowcapAuthorisationToken`](https://willowprotocol.org/specs/encodings/index.html#EncodeMeadowcapAuthorisationToken),
and
[`EncodeMeadowcapAuthorisedEntry`](https://willowprotocol.org/specs/encodings/index.html#EncodeMeadowcapAuthorisedEntry)
encoding relations.

Adjust the private area encoding implementation to do tie-breaking of how to
encode timeranges analogously to how it is done by `area_in_area`.

# 0.7.9

Add absolute Range3d encoding and decoding.

Fix the `Arbitrary` implementation of `AuthorisedEntry` even more (it will not
attempt to create entries whose timestamp is equal to the excluded end of a
closed time range of the granted area), so as to not occasionally panic.

Fix a bug in canonic absolute Area decoding.

Change an erroneous `Blame::OurFault` to the more appropriate `Blame::TheirFault`
in `impl RelativeDecodable<PriorCapEntryPair> for WriteCapability`.

# 0.7.8

Fix the `Arbitrary` implementation of `AuthorisedEntry` (it now only produces
authorised entries whose authorisation tokens have a valid signature and
actually include the entry).

# 0.7.7

Update the `Encodable` implementation of `Area`, hopefully for the final time.

# 0.7.6

Update the `Encodable` implementation of `Area`, and add decoding and the
canonic codec.

Change the `Arbitrary` implementation of `Path` to generate the greatest path
more often (and even if the fuzzer does not create sufficiently long inputs to
generate it through normal means).

# 0.7.5

Fix `PrivateAreaContext::arbitrary`, it now does not produce values that would
result in an `AreaNotAlmostIncludedError`.

# 0.7.4

Improve the `Arbitrary` impls on types containing (or themselves being)
`ReadCapability` or `WriteCapability`; they now construct valid capabilities.

# 0.7.3

Fix missing meadowcap validity checks: communal capabilities now verify that
their granted namespace is communal, owned capabilities now verify that their
granted namespace is owned.

# 0.7.2

Fix panics in some canonic decoding functions.

# 0.7.1

Implement `Encodable`, `Decodable`, and `DecodableCanonnic` for
`willow25::paths::path_extends_path::CodecPathExtendsPath`.

# 0.7.0

Deprecate the `willow_data_model` and `meadowcap` crates, and implement willow25
directly instead of delegating to a generic implementation. See
[here](https://worm-blossom.org/archive/full/#y2026w9a4) for the reasoning
behind this apparent regression.

This is a breaking change for the `willow25` crate because it stops implementing
several interfaces from the now-deprecated crates.

Additionally, enable the `alloc` feature of `ufotofu`.

# 0.6.0-alpha.4

Update `bab_rs` dependency to `0.8.1`, with corresponding bug fix to entry
deletion for `PersistentStore`.

# 0.6.0-alpha.3

Fix identification of existing entries in `PersistentStore::insert_entry` and
`MemoryStore::insert_entry`.

# 0.6.0-alpha.2

Avoid redundantly importing duplicate entries from drops.

Correctly retain payloads from verifiable slice streams when working with
`PersistentStore`s.

# 0.6.0-alpha.1

#### Breaking

Update `bab_rs` dependency to `0.8.0`, with corresponding updates to all
digests.

#### Non-Breaking

Add the `drop_format` module.

# 0.5.0

Update `bab_rs` dependency to `0.6.0`.

# 0.5.0-alpha.1

#### Breaking

Remove the `Arbitrary` impl of `McAuthorisationToken`.

Update `ufotofu` dependency to `0.12.1`.

#### Non-Breaking

Add the `defaults` module.

Add the `storage` module.

Add various encodings.

# 0.4.0

#### Breaking

Remove `Successor` and `Predecessor` trait impls (and impls for the traits
extending them) from `NamespaceId` and `SubspaceId`.

Implement `Entrylike`, `EntrylikeExt` and friends on `?Sized` types.

Rename `into_components` to `into_parts` everywhere for consistency.

#### Non-Breaking

Add suffix and slice creation to `Path`.

Add the `authorisation` module, providing an implementation of Meadowcap for the
willow25 parameters.

# 0.3.0

#### Breaking

Disallow empty groupings, adjust `Grouping` trait and all implementors
accordingly.

Add a new `Namespaced` trait, and make `Entrylike` depend on it.

#### Non-Breaking

Add entry builder payload_digest and payload_size setting from a `BulkProducer`
of the payload bytes.

Add indexing for `Component`s.

## 0.2.1

Add `Component::new_mut`, `Component::new_mut_unchecked`, and
`Component::as_bytes_mut`.

# 0.2.0

#### Breaking

Move `Keylike` to `crate::groupings`.

Remove some `AsRef<willow_data_model::SomeType>` impls.

#### Non-Breaking

Add `groupings` module.

Make wrapper types more consistent in always implementing `From` by value,
reference, and mutable reference (we do not use `AsRef` and `AsMut` in order to
not interfere with more useful `AsRef` and `AsMut` impls).

## 0.1.1

Move the readme to the correct location, so that it is displayed on crates.io.
No changes to the code.

# 0.1.0

Initial release.
