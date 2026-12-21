# tonabis-rs

Rust wrappers for TON contracts. This workspace provides typed storage, wire codecs,
local StateInit/address construction and async getters. Keep pricing, simulation,
market adapters, routing and application policy outside the workspace.

## Where to start

Read the [README](README.md) and [workspace spec](docs/specs/workspace.md).
For each affected crate, read its `AGENTS.md` and README. For protocol work,
also read the matching spec and reference guide, including when editing tooling.

- `crates/core` — shared wire adapters, address helpers and checked arithmetic.
- `crates/{dedust,moon,stonks,swap_coffee,tonco}` — one `tonabis_<protocol>` crate per protocol.
- `crates/tonabis` — feature-gated, same-name crate exports with core always available.
- `docs/specs/<protocol>.md` — supported generations and behavior.
- `tools/reference/<protocol>/` — ownership, provenance and any offline generators.
- `tools/reference/integration/` — consumer checks, address inventory and type migration map.

## Rust API

- Use the locked crates.io TON types, errors and macros directly. Constructors and
  codecs are synchronous. Getters borrow the caller's `ContractClient`. No runtime
  ownership, retries, signing, broadcasting, authentication, gas or settlement policy.
- Keep `lib.rs` to docs, attributes and module declarations except for the umbrella.
  No protocol features, universal traits, aliases or flattened exports.
- Register contract modules in `src/contracts.rs`. Under `src/contracts/`, give
  each wrapper one inherent block with constructors before getters. Keep types
  and implementations together in flat `storage.rs`, `msgs.rs` and `method_results.rs`.
- Name public types by protocol, contract or family, and generation where needed.
  Use `Contract`, `Msg` and descriptive `Result` suffixes. Share one owner only for
  identical meaning **and** encoding. Keep generations and message roles distinct.
  Import types at module scope by short name unless they collide. Prefer struct
  literals. No production `unwrap()`, `expect()` or panic-driven control flow.
- Prefer native `TLB`, `FromTVMStack` and `#[ton_methods]`. Preserve selector IDs,
  argument order and stack kinds. Use `#[ton_method(id = ...)]` for unresolved names.
  Omit native-width `bits_len`. Keep prefixes, non-native widths and dictionary key widths.
  Document and regression-test each manual codec or stricter parsing rule.
  Use caller-supplied code and explicit revisions for StateInit. Successful
  parsing alone cannot identify a generation or authenticate a message.

## Addresses and parsing

| Context | Rule |
|---|---|
| Required internal field or dictionary value | `TonAddress` with `InternalAddress` preserves internal zero. |
| Nullable field | `Option<TonAddress>` with `NullableAddress` encodes `None` as `addr_none` without a Maybe bit. |
| Explicit Maybe or reference | Use core `MaybeAddress`, `MaybeRefAddress` or `MaybeRefNullableAddress` to retain selectors and refs. |
| Getter argument | Use `&TonAddress` or `Option<TonAddress>`. Validate int8 workchains before calling. Pack the exact Cell, Slice or TVM NULL. |
| Nullable structured result | Derive with `#[from_tvm_stack(adapter = NullableInternalAddress)]`. Accept encoded absence in Cell/Slice and reject TVM NULL. |
| Explicitly optional nullable result | `Option<Option<TonAddress>>` distinguishes TVM NULL, encoded absence and an internal address, including zero. |

- Standard fields reject external, variable and anycast forms. Retain raw types only
  for documented wider or historical domains. Convert decoded nullable addresses
  with `NullableInternalAddress::from_address`. Preserve native scalar normalization
  and consumption. Structured results require exact stack arity.
- Accept unused bits and refs on ordinary records, references, addresses and
  dictionaries. Re-encoding may drop them. Validate required fields, tags, literal
  flags, phases, explicit suffixes and empty-body matches. Preserve modeled raw
  tails, unknown bodies and unchanged signed graphs.
- End open dispatch with `Unknown(TonCell)`. Native prefix mismatches, including
  nested ones, may fall through. Propagate other errors and retain explicit
  dispatch failures. Use the typed body for [validation](docs/specs/workspace.md#message-dispatch).

## Changing bindings

- Inventory generations, selectors, stack shapes, wire layouts and owners first.
  For new protocols follow the [umbrella guide](crates/tonabis/AGENTS.md).
  Update rustdoc, executable README examples, specs, relevant guides and inventories
  with public changes. Document path changes without renaming upstream evidence.
- Check ownership before editing. DeDust, Moon and swap.coffee generate only
  allowlisted files. Change inputs or generators instead of editing outputs.
  Apply the same Rust rules to generated code. For schema, generator or ownership
  changes, verify pins and run generation and formatting twice. Require identical output
  on the second pass and unchanged hashes for all handwritten files.
  Handwritten edits need no regeneration.
- Register `src/tests/test_*.rs` in `src/tests.rs` and name tests `test_*`.
  Test observable behavior with mock providers and independent, code-free fixtures.
  Keep expected bytes and hashes unchanged without new protocol evidence. Never
  import executable captures or require a live chain or external checkout.

## Checks from the repository root

Use pinned Rust 1.94.0 and Python 3.9+. Stay on the attached branch. Run
`git diff --check`, stage only task changes and run `git diff --cached --check`.

- Instructions or prose only — verify links and referenced paths.
- Rust — start with the affected test filter, then `cargo test -p <package> --locked`
  (includes README doctests), `cargo check -p <package> --examples --locked`
  and `cargo fmt --all -- --check`. For mechanical handwritten moves or renames,
  affected tests, doctests and formatting suffice.

For integration, public API or dependency changes, run the workspace checks.
Schema and generator changes also require the Python suite.

```sh
cargo test --workspace --locked
cargo test -p tonabis --doc --all-features --locked
cargo check --workspace --examples --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked
python3 -m unittest discover -s tools/tests -v
```

## Distribution

Preserve `publish = false`, the proprietary license and upstream notices.
[GitHub releases](docs/specs/workspace.md#github-distribution) use the complete
repository. Validate tagged Git and source archive consumption on an accepted
revision. The first tag is `0.1.0`. Push, tag and publish only on explicit request.

For dependency or registry packaging changes follow the [archive checks](tools/reference/integration/README.md).
Inspect each package and test an extracted consumer outside the workspace. Patch
only unpublished first-party crates locally, keeping TON on crates.io. These
checks give provisional local evidence and are separate from GitHub release checks.
