# Changelog

## 0.2.0

### Breaking

- Replace `Affinity::assay: &str` with `AssayContext<'_, T>`. To migrate an
  existing description, set `method: None`, `protocol: Some(description)`,
  and `conditions: AssayConditions::default()`. Populate structured fields
  from reported evidence and use `AssayContext::validate` for field-specific
  errors. `Affinity::is_valid` now includes assay validation.

### Added

- Record conditions with typed quantities, finite pH, identified substrate
  and inhibitor lists, expression host, reported protein conformation,
  inhibition mode, binding site, and measurement notes.
- Include the analytical one-compartment PK reference and its typed tracer example.
