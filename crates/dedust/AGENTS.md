# tonabis_dedust

## Ownership

- Keep classic Protocol2 separate from CPMM v2. CPMM `Revision::PoolV1` and
  `PoolV2` select library identities. Preserve Uranus V2/V3 deployment differences.
- `classic::asset` owns classic assets and stack traits. CPMM uses a different
  encoding. Both classic V2 vaults import pool and swap continuation records from
  `classic::vault_native_v2::storage`. Native Vault V2 deposits reference their
  parameters. Keep the inline candidate in `excluded_declarations` only.
- Follow the [generator guide](../../tools/reference/dedust/README.md) for
  `bindings-generation.json`, family indexes and the separate getter-test generator.
  Update mappings when getter paths or return types change. Keep authored layouts,
  signed codecs and X1000 V2 runtime/context storage outside generation.

## Wire and getter exceptions

- Pack classic assets as Slice and factory `is_stable` as 0/1. Pool V2 quote
  providers use `NullableAddress` field adapters. Keep native dictionary validation.
- Preserve storage widths independently of getters. CPMM Q120.120 uses
  `VarLenBytes<U256, 5>`. Getter amounts use `Coins`, growth and hashes use
  `U256` without a Q248 cap, and signed values use `I512`. Selector 97376
  treats keys outside uint64 as absent. Do not narrow its argument.
- Classic pools and X1000 V1 explicitly propagate nested prefix errors. Check
  bounce marker handling per generation. Keep raw addresses in historical X1000
  messages and contexts where the original encoding matters.
- `DedustSignatureRef<T>` must reuse the original graph, including alternative
  dictionary labels, until fields change. Mutations require caller re-signing.
  Check `test_signed_encoding` for graph changes and `test_getter_stacks` for getters.
