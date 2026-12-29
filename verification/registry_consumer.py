"""Check the published panacea-core from a new application outside the workspace."""

import json
from pathlib import Path
import subprocess
import tempfile
import tomllib


def verify(directory, version):
    # Only pin the subject of the check. Cargo must choose all providers itself.
    (directory / "Cargo.toml").write_text(
        f"""[workspace]

[package]
name = "panacea-registry-consumer"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies.panacea-core]
version = "={version}"
features = ["chembl", "compartment-pk", "pharmacodynamics"]
""",
        encoding="utf-8",
    )
    (directory / "src").mkdir()
    (directory / "src/lib.rs").write_text(
        "pub use panacea_core::{chembl, pd, pk::compartment};\n", encoding="utf-8"
    )
    metadata = subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1"], cwd=directory, timeout=120
    )
    graph = json.loads(metadata)
    providers = {"panacea-core", "aequitas", "asclepius", "eunomia", "horae-time"}
    versions = {name: [] for name in sorted(providers)}
    for package in graph["packages"]:
        if package["id"] == graph["resolve"]["root"]:
            continue
        if package["source"] != "registry+https://github.com/rust-lang/crates.io-index":
            raise ValueError(f"Expected a crates.io dependency, got {package['id']}")
        name = package["name"]
        if name == "prometheus-kinetics":
            raise ValueError("Prometheus belongs only in compartment verification")
        if name in versions:
            versions[name].append(package["version"])

    for name, resolved in versions.items():
        if len(resolved) != 1:
            raise ValueError(f"Expected one {name} package, got {resolved}")
        print(name, resolved[0], flush=True)

    # Compile exactly the graph inspected above, including all three public modules.
    subprocess.run(["cargo", "check", "--locked"], cwd=directory, check=True, timeout=180)


if __name__ == "__main__":
    manifest = Path(__file__).resolve().parents[1] / "Cargo.toml"
    workspace = tomllib.loads(manifest.read_text(encoding="utf-8"))["workspace"]
    with tempfile.TemporaryDirectory(prefix="panacea-consumer-") as scratch:
        verify(Path(scratch), workspace["package"]["version"])
