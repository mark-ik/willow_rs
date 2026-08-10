## 0.8.0

Deprecate this crate. See [here](https://worm-blossom.org/archive/full/#y2026w9a4) for the reasoning.

## 0.7.0

Remove the `storage` module again; storage will only be provided in the `willow25` crate going forward.

Update ufotofu to `0.12.1`.

Change how the builders work (typesafe construction without requiring `.unwrap()`).

## 0.6.1

Add the `storage` module, with the most basic `Store` trait and a `MemoryStore`
implementing it.

# 0.6.0

#### Breaking

Automatically implement `EntrylikeExt` and friends on `?Sized` types as well.

Rename `into_components` to `into_parts` everywhere for consistency.

Remove mutable access to the parts of an `AuthorisedEntry`.

Rename `AuthorisedEntry::as_entry` and `AuthorisedEntry::as_authorisation_token`
to `AuthorisedEntry::entry` and `AuthorisedEntry::authorisation_token`
respectively.

#### Non-Breaking

Add suffix and slice creation to `Path`.

# 0.5.0

#### Breaking

Disallow empty groupings, adjust `Grouping` trait and all implementors
accordingly.

Remove compatibility between `WillowRange` and arbitrary ranges.

Add a new `Namespaced` trait, and make `Entrylike` depend on it.

#### Non-Breaking

Add `authorisation` module.

Add `test_parameters` module.

Add entry builder payload_digest and payload_size setting from a `BulkProducer`
of the payload bytes.

Add indexing for `Component`s.

Remove trait bound requirements for `Area::full` and `Area::is_full`.

## 0.4.1

Add `Component::new_mut`, `Component::new_mut_unchecked`, and
`Component::as_bytes_mut`.

# 0.4.0

#### Breaking

Move `Keylike` from `crate::entry` to `crate::groupings`.

#### Non-Breaking

Add `groupings` module.

# 0.3.0

First proper release.
