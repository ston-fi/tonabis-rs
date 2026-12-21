# tonabis umbrella

- Export whole crates under their original names only. Keep `tonabis_core`
  unconditional, even with `--no-default-features`. Leave `default` empty.
- For a new protocol, register the workspace member and dependency, then add an
  optional umbrella dependency, independent folder-name feature and matching
  gated re-export. Include the feature in `all`. Update the root and umbrella
  inventories, workspace spec and consumer matrix.
- For export or feature changes run `cargo test -p tonabis --doc --all-features --locked`
  and `python3 tools/reference/integration/check_consumers.py` from the root.
  The [external consumer](../../tools/reference/integration/README.md) checks
  every subset, defaults, `all`, dependency selection and TON type identity.
  Its `--no-default-features` applies to the consumer. Also verify the dependency
  with `default-features = false`. Avoid unit tests that repeat export declarations.
