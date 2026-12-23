# `below` docs call a rejection rare for every `n`

2026-12-23

The doc of `below_u64` in `src/lib.rs` says "again only on the rare rejection",
and that of `XorShift64::below` says "one draw almost always"
(`SplitMix64::below` points at it). The rejected fraction is
`(2^64 mod n) / 2^64`, which is close to one half for `n` just over `2^63`: at
`n = 2^63 + 1`, `2^64 mod n` is `2^63 - 1`. So rejection is not rare for every
`n`, and the worst case is just over `2^63`.

`below_u64`'s doc already states a right bound (below `n / 2^64`), so there only
the word "rare" changes; "almost always" has the same fault. Found by reading,
not measured. Fix the wording only: the number of draws `below` takes is part of
the promised sequence.
