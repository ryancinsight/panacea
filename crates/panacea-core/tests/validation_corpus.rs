use std::{
    hash::{DefaultHasher, Hash, Hasher},
    num::NonZeroU32,
};

use panacea_core::{ChemblId, InchiKey, ProteinId};
use tracing::info_span;

#[path = "common/validation_corpus.rs"]
mod corpus;
#[path = "common/trace.rs"]
mod trace;
use trace::traced;

#[test]
fn fixed_corpus_preserves_identifiers_and_first_assay_errors() {
    traced(|| {
        let assays = info_span!("arrange").in_scope(|| [corpus::metadata(), corpus::conditions()]);
        for (value, expected) in corpus::CHEMBL {
            let result = info_span!("act").in_scope(|| ChemblId::new(value));
            info_span!("assert").in_scope(|| {
                assert_eq!(result.map(ChemblId::as_str), expected.then_some(*value));
            });
        }
        for (value, expected) in corpus::INCHI_KEYS {
            let result = info_span!("act").in_scope(|| InchiKey::new(value));
            info_span!("assert").in_scope(|| {
                assert_eq!(result.map(InchiKey::as_str), expected.then_some(*value));
            });
        }
        for case in corpus::PROTEINS {
            let result = info_span!("act").in_scope(|| ProteinId::new(case.input));
            info_span!("assert").in_scope(|| {
                assert_eq!(
                    result.map(|id| (id.accession(), id.isoform().map(NonZeroU32::get))),
                    case.expected
                );
            });
        }
        for (context, expected) in assays.into_iter().flatten() {
            let result = info_span!("act").in_scope(|| context.validate());
            info_span!("assert").in_scope(|| assert_eq!(result, expected));
        }
    });
}

#[test]
fn protein_identity_preserves_accessors_hash_and_debug() {
    const fn fields(id: ProteinId<'_>) -> (&str, Option<NonZeroU32>) {
        (id.accession(), id.isoform())
    }

    traced(|| {
        let fixture = info_span!("arrange").in_scope(|| ProteinId::new("A0A023GPI8-2").unwrap());
        let (accession, isoform, debug, actual_hash) = info_span!("act").in_scope(|| {
            let mut hasher = DefaultHasher::new();
            fixture.hash(&mut hasher);
            let (accession, isoform) = fields(fixture);
            (accession, isoform, format!("{fixture:?}"), hasher.finish())
        });
        info_span!("assert").in_scope(|| {
            let expected_isoform = NonZeroU32::new(2);
            let mut reference = DefaultHasher::new();
            "A0A023GPI8".hash(&mut reference);
            expected_isoform.hash(&mut reference);
            assert_eq!(actual_hash, reference.finish());
            assert_eq!(accession, "A0A023GPI8");
            assert_eq!(isoform, expected_isoform);
            assert_eq!(
                debug,
                "ProteinId { accession: \"A0A023GPI8\", isoform: Some(2) }"
            );
        });
    });
}

#[cfg(target_pointer_width = "64")]
#[test]
fn protein_identity_uses_two_machine_words() {
    use std::mem::size_of;

    traced(|| {
        let target_bytes = info_span!("arrange").in_scope(|| 2 * size_of::<usize>());
        let identity_bytes = info_span!("act").in_scope(size_of::<ProteinId<'static>>);
        info_span!("assert").in_scope(|| assert_eq!(identity_bytes, target_bytes));
    });
}

#[test]
fn every_inchikey_position_enforces_its_ascii_class() {
    traced(|| {
        let template = info_span!("arrange").in_scope(|| *b"ABCDEFGHIJKLMN-ABCDEFGHIJ-A");
        info_span!("act").in_scope(|| {
            for index in 0..template.len() {
                for byte in 0..=127_u8 {
                    let mut candidate = template;
                    candidate[index] = byte;
                    let input = std::str::from_utf8(&candidate).unwrap();
                    let actual = InchiKey::new(input).map(InchiKey::as_str);
                    info_span!("assert").in_scope(|| {
                        let valid = if matches!(index, 14 | 25) {
                            byte == b'-'
                        } else {
                            b"ABCDEFGHIJKLMNOPQRSTUVWXYZ".contains(&byte)
                        };
                        assert_eq!(
                            actual,
                            valid.then_some(input),
                            "position {index}, byte {byte}"
                        );
                    });
                }
            }
        });
    });
}
