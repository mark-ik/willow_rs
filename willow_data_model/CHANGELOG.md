# 0.4.0

#### Breaking

Move `Keylike` from `crate::entry` to `crate::groupings`.

Remove `EntrylikeExt::entry_eq` (in favour of a more generic `Eq` impl for
`Entry`).

#### Non-Breaking

Add `groupings` module.

# 0.3.0

First proper release.
