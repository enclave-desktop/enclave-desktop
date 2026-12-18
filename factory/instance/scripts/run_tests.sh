#!/bin/sh
# Verification signal for enclave-desktop: run the PR gate in the current worktree, until the repo's CI
# reports it (then turn ci_green back on and drop this). Usage: run_tests.sh <pr number>
if [ ! -f Cargo.toml ]; then
  echo "gate: SKIP (no Cargo.toml yet)"
  exit 0
fi
status=PASS
for step in "cargo fmt --all -- --check" "cargo clippy --all-targets -- -D warnings" "cargo test"; do
  if out=$($step 2>&1); then
    echo "$step: PASS"
  else
    printf '%s\n' "$out" | tail -n 40
    echo "$step: FAIL"
    status=FAIL
  fi
done
echo "gate: $status"
