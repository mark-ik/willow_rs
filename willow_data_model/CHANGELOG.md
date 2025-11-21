# 0.5.0

#### Breaking

Add a new `Namespaced` trait, and make `Entrylike` depend on it.

#### Non-Breaking

Add `authorisation` module.

Add `test_parameters` module.

Add entry builder payload_digest and payload_size setting from a `BulkProducer`
of the payload bytes.

Add indexing for `Component`s.

Add `nonsemantic_cmp`, `nonsemantic_partial_cmp`, `nonsemantic_eq`, and
`nonsemantic_hash` methods for all groupings, providing an arbitrary but
consistent total order suitable for usage in data structures which require one,
and a compatible way of hashing the groupings.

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
