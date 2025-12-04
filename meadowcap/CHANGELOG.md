# 0.3.1

Relax the requirements for implementing decoding: the generic arguments need to
implement encoding with error types that implement `Into<Blame>`, not
necessarily with error type `Blame` directly.

# 0.3.0

The first proper release, consider everything before this version as deprecated.
