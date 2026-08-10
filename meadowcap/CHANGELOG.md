# 0.6.0

Deprecate this crate. See [here](https://worm-blossom.org/archive/full/#y2026w9a4) for the reasoning.

# 0.5.0

Update ufotofu dependency to `0.12.1`.

# 0.4.0

#### Breaking

Rename `into_components` to `into_parts` everywhere for consistency.

#### Non-Breaking

Add missing `Debug` impls for some types.

# 0.3.2

Add missing trait derives (`#[derive(Clone, PartialEq, Eq, Hash)]`) for
`McAuthorisationToken` and `McIngredients`.

# 0.3.1

Relax the requirements for implementing decoding: the generic arguments need to
implement encoding with error types that implement `Into<Blame>`, not
necessarily with error type `Blame` directly.

# 0.3.0

The first proper release, consider everything before this version as deprecated.
