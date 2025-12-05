# 0.6.0

#### Breaking

Remove mutable access to the parts of an `AuthorisedEntry`.

Automatically implement `EntrylikeExt` and friends on `?Sized` types as well.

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
