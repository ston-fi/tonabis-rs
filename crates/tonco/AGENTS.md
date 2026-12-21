# tonabis_tonco

- Keep V1/V2 storage and mint/burn flows distinct. V2 uses account orders and
  reforge callbacks. Exclude stale direct SDK mint/burn selectors. Keep payout
  and reforge types separate in `v2::msgs`. Farming messages live in `farming::msgs`.
- Native wallet generations share storage but dispatch separately. Only V2
  recognizes jetton-transfer. Import TEP-89 responses and referenced owners from
  `native::minter::msgs`. Keep StateInit helpers with storage.
- Both pools import tick pages from `v1::pool::method_results`. Validate grouped
  three/five-field tuples and signed 24-bit tick keys. V1 references its dictionary.
  V2 stores it inline and uses signed 224-bit outside growth.
- `ordered_wallets` sorts descending by complete serialized address-cell hash,
  preserving `addr_none` and rejecting equal wallets. `whitelist_key` takes the
  255 bits after the three-bit prefix, including workchain bits. Keep permissions
  referenced. Optional V2 router fields distinguish TVM NULL from `addr_none`.
- Preserve untagged suffixes and separate pool/router timelocks. A tagged
  `Option` would change the wire format. Consult the [handwritten inventory](../../tools/reference/tonco/bindings.json)
  for each exception and its regression test.
- Start wire checks with `test_sdk_wire_vectors`. Keep every getter covered by
  `test_getters` and retain structural checks in mixed flow fixtures.
