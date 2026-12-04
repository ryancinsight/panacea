# ADR 0002: Eunomia owns scalar vocabulary

Status: Accepted

Use Eunomia RealField for affinity validation over native f32/f64. Do not widen to f64, duplicate numeric traits, or introduce dynamic dispatch. Aequitas owns concentration storage and conversion. Use the same registry Eunomia 0.12.1 as the pinned Aequitas lockfile to avoid duplicate crate identities; review upgrades together. Generic affinity retains f64 as its default type for source compatibility. Reduced precision, accelerator execution and performance claims require separate evidence.
