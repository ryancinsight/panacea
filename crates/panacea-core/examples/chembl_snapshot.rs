//! Validate four captures and stream a versioned snapshot to stdout.
use std::{
    env,
    error::Error,
    fs,
    io::{self, Write},
};

use panacea_core::chembl::{ChemblEvidence, ChemblSources};

fn main() -> Result<(), Box<dyn Error>> {
    let files: Vec<_> = env::args_os().skip(1).collect();
    let [status, activity, assay, target] = files.as_slice() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected status.json activity.json assay.json target.json",
        )
        .into());
    };
    let status = fs::read_to_string(status)?;
    let activity = fs::read_to_string(activity)?;
    let assay = fs::read_to_string(assay)?;
    let target = fs::read_to_string(target)?;
    let evidence = ChemblEvidence::<f64>::ingest(ChemblSources {
        status: &status,
        activity: &activity,
        assay: &assay,
        target: &target,
    })?;
    let mut output = io::BufWriter::new(io::stdout().lock());
    evidence.write_snapshot(&mut output)?;
    output.flush()?;
    Ok(())
}
