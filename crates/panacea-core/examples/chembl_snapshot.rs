//! Validate four captures and write a versioned snapshot.
use std::{
    env,
    error::Error,
    fs,
    io::{self, Write},
    path::Path,
};

use panacea_core::chembl::{ChemblEvidence, ChemblSources};
use tempfile::NamedTempFile;

fn main() -> Result<(), Box<dyn Error>> {
    let files: Vec<_> = env::args_os().skip(1).collect();
    let [status, activity, assay, target, output @ ..] = files.as_slice() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected status.json activity.json assay.json target.json [snapshot.json]",
        )
        .into());
    };
    if output.len() > 1 {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "expected one output path").into());
    }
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
    match output {
        [path] => replace_snapshot(&evidence, Path::new(path)),
        _ => write_snapshot(&evidence, io::stdout().lock()),
    }
}

fn write_snapshot(evidence: &ChemblEvidence<'_>, writer: impl Write) -> Result<(), Box<dyn Error>> {
    let mut output = io::BufWriter::new(writer);
    evidence.write_snapshot(&mut output)?;
    output.flush()?;
    Ok(())
}

fn replace_snapshot(
    evidence: &ChemblEvidence<'_>,
    destination: &Path,
) -> Result<(), Box<dyn Error>> {
    let directory = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut staged = NamedTempFile::new_in(directory)?;
    write_snapshot(evidence, staged.as_file_mut())?;
    staged.persist(destination).map_err(|error| error.error)?;
    Ok(())
}
