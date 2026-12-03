"""Verify the replay example against the attributed ChEMBL 37 capture."""

import errno
import json
import os
from pathlib import Path
import resource
import signal
import subprocess
import sys
import tempfile


def limit_file_size():
    """Cause a real short write followed by EFBIG in the child."""
    signal.signal(signal.SIGXFSZ, signal.SIG_IGN)
    resource.setrlimit(resource.RLIMIT_FSIZE, (1024, 1024))


def verify(executable):
    fixture = Path(__file__).resolve().parent / "fixtures/chembl37"
    sources = [fixture / f"{name}.json" for name in ("status", "activity", "assay", "target")]

    def replay(inputs, output=None, **options):
        args = [executable, *inputs]
        if output is not None:
            args.append(output)
        return subprocess.run(args, capture_output=True, timeout=10, **options)

    with tempfile.TemporaryDirectory(prefix="panacea-replay-") as scratch:
        directory = Path(scratch)
        output = directory / "evidence.json"
        legacy = replay(sources, check=True).stdout
        assert len(legacy) > 1024
        record = json.loads(legacy)["records"]["activity"]
        assert record["activity_id"] == 2697089
        assert record["standard_value"] == "18100.0"

        # Exercise new-file output and repeat imports into the same destination.
        for _ in range(2):
            assert replay(sources, output, check=True).stdout == b""
            assert output.read_bytes() == legacy
            assert list(directory.iterdir()) == [output]

        malformed = directory / "incomplete.json"
        del record["standard_relation"]
        malformed.write_text(json.dumps(record), encoding="utf-8")
        incomplete_sources = [sources[0], malformed, *sources[2:]]
        rejection = replay(incomplete_sources, output)
        assert rejection.returncode != 0
        assert b"standard_relation" in rejection.stderr
        assert output.read_bytes() == legacy

        # Replace a different, valid capture. An OS write error must retain the
        # earlier complete archive and remove its staging file.
        updated = directory / "limit.json"
        record["standard_relation"] = "<="
        updated.write_text(json.dumps(record), encoding="utf-8")
        revised = [sources[0], updated, *sources[2:]]
        before = set(directory.iterdir())
        failed = replay(revised, output, preexec_fn=limit_file_size)
        assert failed.returncode > 0, failed.stderr
        assert os.strerror(errno.EFBIG).encode() in failed.stderr or b"FileTooLarge" in failed.stderr
        assert output.read_bytes() == legacy
        assert set(directory.iterdir()) == before

        expected = replay(revised, check=True).stdout
        for _ in range(2):
            replay(revised, output, check=True)
            assert output.read_bytes() == expected
        assert json.loads(expected)["records"]["activity"]["standard_relation"] == "<="
        assert set(directory.iterdir()) == before

        # The destination can be relative to the current directory.
        replay(revised, Path("relative.json"), cwd=directory, check=True)
        assert (directory / "relative.json").read_bytes() == expected


if __name__ == "__main__":
    verify(Path(sys.argv[1]).resolve(strict=True))
