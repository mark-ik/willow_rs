default:
    just --list

# Runs a quick check over the codebase, checking linting and formatting.
check:
    #!/usr/bin/env bash
    set +e
    failed=0

    typos . || failed=1
    tombi fmt --check . || failed=1
    tombi lint . || failed=1
    cargo fmt --check || failed=1
    cargo shear --deny-warnings || failed=1
    cargo hack clippy --workspace --feature-powerset --all-targets -- --deny warnings || failed=1

    if [ "$failed" -ne 0 ]; then exit 1; fi

# Automatically fixes linting and formatting issues.
prepare:
    #!/usr/bin/env bash
    set +e

    tombi fmt .
    cargo fmt
    cargo shear --fix
    just check

# Runs all checks over the codebase, including running tests, using `--all-features`.
test:
    #!/usr/bin/env bash
    set +e
    failed=0

    just check || failed=1
    # docs take a long time to build, so we put them in the `test` case instead of `check`
    RUSTDOCFLAGS="--cfg docsrs_dep -Dwarnings" cargo doc --workspace --all-features || failed=1
    # do a nextest run over unit tests
    cargo nextest run --workspace --all-features --no-tests pass || failed=1
    # do a rust test run over doc tests, because nextest doesn't support doc tests
    # see https://github.com/nextest-rs/nextest/issues/16
    cargo test --doc --workspace --all-features || failed=1

    if [ "$failed" -ne 0 ]; then exit 1; fi

# Runs all checks over the codebase, including running tests, using `cargo hack --feature-powerset`, providing more detailed coverage.
test-feature-powerset:
    #!/usr/bin/env bash
    set +e
    failed=0

    just check || failed=1
    # docs take a long time to build, so we put them in the `test` case instead of `check`
    RUSTDOCFLAGS="--cfg docsrs_dep -Dwarnings" cargo hack doc --workspace --feature-powerset || failed=1
    # do a nextest run over unit tests
    cargo hack nextest run --workspace --feature-powerset --no-tests pass || failed=1
    # do a rust test run over doc tests, because nextest doesn't support doc tests
    # see https://github.com/nextest-rs/nextest/issues/16
    cargo hack test --doc --workspace --feature-powerset || failed=1

    if [ "$failed" -ne 0 ]; then exit 1; fi
