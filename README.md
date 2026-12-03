# Panacea
Computational pharmacology and therapeutic discovery for Atlas. Research use only; no clinical dosing or efficacy claims.

The initial workspace separates assay evidence from predicted or assumed parameters. See [roadmap](docs/ROADMAP.md) and [engineering contract](AGENTS.md).
Run `cargo test --locked --workspace`. The original dimensionless Parkinson feedback model is an exploratory reference, not calibrated PBPK/QSP. Batch replay and model qualification remain backlog items.

Chemical identity uses registry-scoped PubChem CIDs, ChEMBL accessions and full InChIKeys. Syntax validation is not registry verification or molecular equivalence. Registry crosswalks require cited source evidence.

Molecular targets use UniProtKB accession/isoform and NCBI taxonomy identities or Complex Portal identifiers. Gene IDs are distinct and cannot substitute for protein targets. Syntax checks do not establish registry membership or correct organism mapping.

Affinity records carry [structured assay context](docs/adr/0005-structured-assay-context.md):
reported methods and protocols, Aequitas quantities, native-precision pH,
identified reagents and molecular context. Assay conditions preserve missing
values. See the [changelog](CHANGELOG.md) for the 0.2.0 assay-field migration.

The [analytical PK reference](docs/analytical-pk-reference.md) includes a runnable
abstract tracer example with closed-form mass balance.


Affinity concentrations preserve [reported uncertainty and limits](docs/adr/0006-qualified-affinity-evidence.md).
Records with a shared assay can borrow one context. Records with a unique assay
can keep it inline. The [changelog](CHANGELOG.md#030) describes the field and
provider-source migration. Reproduce the validation microbenchmarks with
`cargo bench --locked -p panacea-core --bench validation`.


The optional `chembl` feature imports qualified ChEMBL literature binding
observations and writes [versioned evidence snapshots](docs/adr/0007-chembl-evidence-snapshots.md).
In a POSIX shell, run the example with captured status, activity, assay,
and target JSON objects. Stage the output beside the destination, then
replace the snapshot only if the example succeeds:

```sh
(
  test ! -d ./snapshot.json || exit 1
  staged=$(mktemp ./snapshot.json.XXXXXX) || exit 1
  trap 'rm -f "$staged"' 0
  cargo run --locked -p panacea-core --features chembl --example chembl_snapshot -- \
    status.json activity.json assay.json target.json > "$staged" &&
    mv -f "$staged" ./snapshot.json
)
```

Do not redirect directly into an existing snapshot: the shell truncates it
before Panacea can validate the inputs. Staging preserves the previous file
if validation or writing fails; it does not guarantee power-loss durability.

The [attributed ChEMBL 37 fixture](crates/panacea-core/tests/fixtures/chembl37/README.md)
contains a complete input set. API users can reload the snapshot from a string
and obtain a typed affinity view in the requested scalar precision.
Capture complete source objects so the importer can verify the interval,
text and variant fields. Both import and reload report the source record
when a projected member is missing, duplicated or malformed.
