# tonabis_moon

- Keep SDK CPMM, CLMM and mempad separate from catalog contracts. SDK messages
  live in family `msgs`, catalog messages in each wrapper's `msgs`. Shared TEP-74
  and bounce envelopes live in `contracts::msgs`.
- Check [generation ownership](../../tools/reference/moon/README.md) in
  `bindings.json` under `generated_files`. Review independent wire evidence before
  updating `bindings.sha256`. Keep `test_wire_vectors` independent of generation.
- Preserve SDK camel-case and catalog snake-case selectors. Keep numeric IDs
  112561 for `get_account_address` and 78683 for `get_null`.
  CLMM factory `get_pool_address` packs absent masters as TVM NULL. Order factory
  `get_pipe` packs absence as an `addr_none` Slice. Internal zero stays a Slice.
  Mempad admin results distinguish NULL from encoded absence.
- Preserve CPMM legacy/current and init/live discriminators, booster mode and
  funding constraints, and restricted launch lifecycle tags. Check transfer
  payload flags on read and write. Mempad mint dispatch must propagate a bad
  nested transfer opcode. Preserve opaque trigger bodies and bounce diagnostics.
- Keep `MoonPrefixedString` for zero-prefixed, byte-aligned linear snakes.
  Preserve arbitrary bytes and empty continuation cells that `SnakeData` drops.
- Use `address::mempad_wallet` for launch wallets. StateInit uses split depth
  eight, then the owner's first hash byte replaces the derived prefix.
