#!/usr/bin/env python3
"""Verify the checked-in original protobuf descriptor with the local protoc."""
from pathlib import Path
import subprocess
import tempfile
root=Path(__file__).resolve().parent.parent
proto=root/"crates/server/proto"
with tempfile.TemporaryDirectory() as tmp:
    output=Path(tmp)/"island.pb"
    subprocess.run(["protoc","-I",str(proto),"--include_imports","--include_source_info",f"--descriptor_set_out={output}",str(proto/"island.proto")],check=True)
    if output.read_bytes()!=(proto/"island.pb").read_bytes():
        raise SystemExit("Island descriptor does not match original schema; regenerate and review.")
print("Original island schema and generated descriptor match.")
