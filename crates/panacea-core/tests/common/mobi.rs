const CAPTURE: &str = include_str!("../fixtures/mobi/simple.csv");
const HEADER: &str = concat!(
    "\"IndividualId\",\"Time [min]\",",
    "\"Organism|Liver|A [µmol]\",\"Organism|Liver|B [µmol]\",",
    "\"Organism|A [µmol]\",\"Organism|B [µmol]\",",
    "\"Organism|Liver|A|Concentration [µmol/l]\",",
    "\"Organism|A|Concentration [µmol/l]\"",
);
pub const SAMPLES: usize = 21;

pub fn parse_capture() -> [[f64; 8]; SAMPLES] {
    let mut lines = CAPTURE.trim_start_matches('\u{feff}').lines();
    assert_eq!(lines.next(), Some(HEADER));
    let rows = core::array::from_fn(|index| {
        let mut fields = lines.next().expect("missing MoBi sample").split(',');
        let row: [f64; 8] = core::array::from_fn(|_| fields.next().unwrap().parse().unwrap());
        assert!(fields.next().is_none());
        assert!(row.iter().all(|value| value.is_finite()));
        assert_eq!(row[0], 0.0, "individual ID");
        assert_eq!(row[1], 15.0 * f64::from(u8::try_from(index).unwrap()));
        row
    });
    assert!(lines.next().is_none(), "unexpected MoBi sample");
    rows
}
