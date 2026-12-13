# Source evidence in a private Spore reader

[CellScript 80a5738be](https://github.com/CellScript-Labs/CellScript/commit/80a5738be328a58a0de06cd9413f7893b9cff894)
accepts the [original two group selectors](../../docs/ISSUE_SOURCE_EVIDENCE.md)
when each caller supplies an unmodified source. The check uses the v16
action spelling `pub action` in both examples. The earlier observation
remains reproducible with its own compiler pin.

| CKB target, independent assurance | Result |
| --- | --- |
| Pass selectors via a private `u64` parameter | 1,760 ELF bytes |
| Select the source inside a Boolean branch | 1,872 ELF bytes |
| Read from `loc + 1` | E1016 at line 4, column 30, the expression |
| Replace one group selector with `42` | E1016 at line 3, column 18, the parameter |

The compiler checks source evidence at every reached call. To select an
adjacent Cell, compute the index before calling the source constructor.
For an exported reader, use a `SourceView` parameter and pass a value
such as `source::group_input_view(i)`.

Build `cellc` at [the pin](compiler.rev) with Rust 1.97.1 and run from
this repository with Node 22.18 or later.

```sh
CELLC=/absolute/path/to/cellc research/selector-diagnostics/check.sh
```

The [check](check.sh) verifies both positive artifacts against their
sources and [recorded hashes](programs.sha256). It checks the two
diagnostics and independently verifies the three translated entries
against the [source coordinate measurements](../source-coordinate/entries.json).
All three retained their ELF bytes, EffectFacts and ProofPlan digests.
The 112-byte difference is specific to the small reader. This check
does not rerun the signed node trials or measure cycles.
