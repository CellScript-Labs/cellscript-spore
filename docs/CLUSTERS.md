# Cluster, Proxy and Agent

The [default source](../src/spore.cell) exposes three additional Type entries. They use the same typed Witness projections as the Spore Type. The signed Spore replay and the isolated Cluster fixtures exercise different deployments.

| Program | Implementation | Cases | Accepted | Group cycles | Transaction bytes | ELF bytes | Peak stack B | Peak touched B |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| cluster | upstream | 17 | 4 | 1017047 | 14013 | 46272 | 2592 | 593920 |
| cluster | cellscript | 17 | 4 | 571010 | 14013 | 24680 | 4480 | 36864 |
| cluster_proxy | upstream | 14 | 4 | 868265 | 11706 | 46176 | 2704 | 593920 |
| cluster_proxy | cellscript | 14 | 4 | 559149 | 11706 | 27344 | 4496 | 40960 |
| cluster_agent | upstream | 15 | 4 | 1012781 | 12522 | 51240 | 2368 | 598016 |
| cluster_agent | cellscript | 15 | 4 | 539501 | 12522 | 18000 | 3664 | 28672 |

Cycles and serialized transaction sizes are sums across the same inputs, including rejections. Peak stack is the maximum displacement from entry SP. Touched guest pages include initialization. [The 46 paired rows](clusters.json) retain program identity and per-path cost. Each [fixture](../tests/support/cluster.rs) checks the full Script verdict, observed group exit and equal transaction length. Run the pinned reference build, then the default Cargo build and the replay test.

* Cluster creation binds the absolute output position, serialized data and destination Lock. Compatible extension fields retain their bytes. Transfers preserve the entire data table.
* Proxy creation resolves the pinned Cluster identity before checking args and ownership. Its action carries the cluster ID and proxy ID separately.
* Agent creation resolves the full proxy Type hash. Paid creation accounts for capacity going to the proxy Lock and checks for another agent with identical proxy data. The tests include a one-shannon shortfall and a second group with the same proxy data.

Fixtures reference the original scripts by their pinned code hashes. Deploying a different code hash requires a new explicit identity binding. No new chain receipt for a Cluster, Proxy or Agent group is claimed. Lua execution and general MIME support remain outside these entries.
