# ADR 0002: Eunomia owns scalar vocabulary

Status: Accepted

Use Eunomia `RealField` for affinity validation over native f32/f64. Do not
widen to f64, duplicate numeric traits, or introduce dynamic dispatch.
Aequitas owns concentration storage and conversion. Panacea and Aequitas
must resolve the same Eunomia package for their scalar traits to agree.
Review [provider upgrades](0006-qualified-affinity-evidence.md#provider-resolution)
together and check for duplicate identities with `cargo tree --locked --workspace --all-features -i eunomia`.

Generic affinity retains f64 as its default type for source compatibility.
Reduced precision, accelerator execution and performance claims require
separate evidence.
