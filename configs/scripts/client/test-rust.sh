#!/bin/bash

# The published Rust crate is the program crate itself (programs/token-auth-rules,
# with the `no-entrypoint` feature), so its tests are the program's tests.
SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" &>/dev/null && pwd)
PROGRAM=token-auth-rules exec "${SCRIPT_DIR}/../program/test.sh" "$@"
