# tonabis_swap_coffee

## Shared owners under `contracts`

- `pool_constant_product` owns common pool assets, proofs and message values.
  Keep proofs with different nested AMM settings separate.
- `vault_native` owns vault initialization, assets and common message values.
  `vault_proof` owns sender identities. Keep transport-specific bodies distinct.
- `staking` owns periods, configuration and schedules. `staking_item::storage`
  owns asset and position data. Separate deployment from runtime and two-ref
  staking masters from three-ref masters.
- CrossDex, MEV and staking vault import the TEP-74 notification from
  `cross_dex::msgs`. Keep role-specific dispatch even for identical opcodes.
- Follow the [generation guide](../../tools/reference/swap_coffee/README.md).
  Use `canonical_path` for shared values and `bindings-generation.json` for
  writable files. Protect whole modules with authored codecs or constructors.

## Wire and getter exceptions

- Factory and pool assets pack tagged Slices. Owner arguments use `InternalAddress`
  Slices. Pool wallet results retain native zero normalization. CrossDex
  `get_admin` accepts TVM NULL as absence.
- Keep derived dispatch variants unboxed. The locked `Box<T>` codec hides opcode
  prefixes. Factory dispatch must propagate nested proof errors. Accept empty
  funding only in supported incoming roles. Preserve phase flags, bounded untagged
  suffixes, TEP-89 owner states and full uint32 extra-currency IDs.
- MEV batches use signed 16-bit keys. Validate the entire unsigned envelope and
  reuse its original graph for signature-only changes. Canonicalize after logical
  changes. Check `test_mev_external` and `test_wire_boundaries`.
