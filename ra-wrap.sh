#!/bin/sh
export RA_LOG=info RUST_BACKTRACE=1
~/.cargo/bin/rust-analyzer "$@" 2>>"$HOME/ra-stderr.log"
code=$?
echo "$(date -Is) rust-analyzer exited $code" >> "$HOME/ra-stderr.log"
exit $code
