# tonabis_core

Keep shared helpers deterministic and protocol-independent. Use `ton_core` for
wire types. Give each adapter its own module under `src/adapters/`.

- Widen U256 products to U512 before division. Reject zero divisors even for zero
  numerators. Check rounding and narrowing separately since ceiling can overflow
  when floor fits. Avoid adding the denominator to the numerator.
- Keep the independent BigUint oracle, exhaustive small cases and full-width
  boundaries. For arithmetic changes also run `cargo test -p tonabis_core --release --locked`.
- `NullableInternalAddress` delegates wire encoding to `NullableAddress`. Protocol
  stack decoders handle TVM NULL. `ExpectedBool` checks the literal on read and write.
- `EmptyBodyMsg` accepts zero bits and zero refs only. Report a variant mismatch
  for other cells so derived dispatch can reach `Unknown`. An emptiness error stops it.
