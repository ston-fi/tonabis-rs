# tonabis_stonks

## Selecting a minter

- STON v8/v10/v11 share a getter wrapper. STON and DeDust v7 return eight bonding
  fields. Keep STON-only selectors on the STON wrapper.
- Both newer minters report version 12. TON-quoted DeDust returns twelve bonding
  fields. Jetton-quoted anypair adds a thirteenth, `quote_master`. Quote amounts
  use jetton base units. Leave an absent master uninterpreted. Keep storage
  opaque (`TonCell`). Do not infer a factory, destination DEX or extended getters.
- Preserve v12 fee order in bonding data and selector 71772 — `presale_tax_bps`
  (additional creator tax), `cpmm_fee_bps` (total), destination share, recipient.
- Minter `get_wallet_address` takes a nullable owner Slice. Results map TVM NULL
  and `addr_none` to `None` while keeping internal zero present.

## Shared records and wire checks

- `ston_minter` owns TON-quoted storage, Jetton and eight-field results, init,
  dev-buy, forwarding, burn notification and excess messages. Legacy creation
  belongs to `ston_factory`, v12 creation to `dedust_factory`. DeDust v7 owns
  shared continuations. `dedust_wallet` owns standard wallet results and presale bounces.
- Keep wallet initial states distinct. Presale `ReferencedPayload` requires a true
  flag, then separate payload and context refs. STON contexts carry two addresses,
  DeDust one. Tax and presale bounces accept different opcodes.
- STON v10/v11 sells require a standard recipient. Preserve omitted versus present
  empty forwarding payloads and validate the untagged Either suffix.
- Maintain the [handwritten inventory](../../tools/reference/stonks/bindings.json).
  Check `test_schema` for wire changes and retain independent `initialization.json` hashes.
