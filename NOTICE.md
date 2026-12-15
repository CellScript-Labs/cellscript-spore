# Attribution

The new code in this repository is licensed under [MIT](LICENSE). Existing works and external dependencies retain their own notices and terms.

Spore is the work of Team Spore Protocol, including Code Monad, liyukun and ashuralyk. See [the reference tree](https://github.com/sporeprotocol/spore-contract/tree/9e577ea6b5f2fb9cbf555e9e86effcc037c78039) and the [author history](https://github.com/sporeprotocol/spore-contract/commits/9e577ea6b5f2fb9cbf555e9e86effcc037c78039). MIT, copyright 2023 Team Spore Protocol. A [verbatim license copy](licenses/upstream) is included.

The test harness imports the pinned compiler's measurement and memory observer code under the [CellScript Core Team MIT notice](licenses/CellScript-MIT). The experiment does not redistribute the upstream contract source or binaries.

Rust Spore and Cluster contracts, Molecule, Co-Build and separately executed extensions such as the Lua extension have different evidence boundaries.

The disposable node harness adapts [the Nervina DEX runner](https://github.com/CellScript-Labs/cellscript-nervina-dex/tree/2b8dfef792685256ae507d7c6b1dfc1036c25c5c/node) under the same MIT license, copyright 2026 CellScript Grand Translation Programme contributors.

The mixed transaction helpers adapt the [Co-Build admission study](https://github.com/CellScript-Labs/cellscript-cobuild/tree/b6193d6cbd96a90a421d0d40a0239efa633f5a27/research/mixed-bundle) and [Nervina DEX ledger](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/27482e2da393f1a4e153cf0286fce3740d60b0e8/tests/support/native_ledger.rs) under the same MIT license, copyright 2026 CellScript Grand Translation Programme contributors.

The [checked byte comparison](research/checked-bytes-v17/) includes the
[CellScript checked byte library](https://github.com/CellScript-Labs/CellScript/blob/ecdb980f6aa275bb1df6ba03a6d614eec483c67f/examples/checked-bytes/checked.cell)
under the [CellScript MIT notice](licenses/CellScript-MIT).

The [registration evaluator](scripts/lua.sh) adapts the upstream MIT-licensed dynamic loader, instance handling and Lua error conversion in a temporary source archive. The pinned libckblua.so and upstream extension program stay external. The [upstream comparison](scripts/upstream.sh) changes the test deployment of those programs in an isolated archive.
