#!/usr/bin/env python3
"""Collect component-specific instrumented coverage with matching LLVM tools."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
p=argparse.ArgumentParser()
p.add_argument("--minimums",type=Path,default=Path("docs/coverage-minimums.json"))
p.add_argument("--report-only",action="store_true")
p.add_argument("--details",action="store_true")
p.add_argument("--rpc",action="store_true",help="Include optional ConnectRPC transport in server coverage")
a=p.parse_args()
root=Path(__file__).resolve().parent.parent
tc="nightly-2026-12-16"
def output(cmd,**kwargs):
    return subprocess.check_output(cmd,cwd=root,text=True,**kwargs)
host=next(l.split(": ",1)[1] for l in output(["rustc","+"+tc,"-vV"]).splitlines() if l.startswith("host:"))
tools=Path(output(["rustc","+"+tc,"--print","sysroot"]).strip())/"lib/rustlib"/host/"bin"
minimums=json.loads((root/a.minimums).read_text()) if not a.report_only else {}
with tempfile.TemporaryDirectory(prefix="driftwillow-coverage-") as d:
    d=Path(d)
    env=dict(os.environ,CARGO_TARGET_DIR=str(d/"target"),LLVM_PROFILE_FILE=str(d/"%p-%m.profraw"),RUSTFLAGS="-C instrument-coverage -Z coverage-options=branch",CARGO_PROFILE_DEV_DEBUG="0")
    log=output(["cargo","+"+tc,"test","--locked","--workspace","--message-format=json"]+(["--features","driftwillow-server/rpc"] if a.rpc else []),env=env)
    exes=[]
    for line in log.splitlines():
        try: item=json.loads(line)
        except json.JSONDecodeError: continue
        if item.get("reason")=="compiler-artifact" and item.get("executable") and (item["profile"]["test"] or item["target"]["name"]=="driftwillow-replay"):
            exes.append(item["executable"])
    assert len(exes)>=2,exes
    prof=d/"coverage.profdata"
    subprocess.run([str(tools/"llvm-profdata"),"merge","-sparse",*[str(f) for f in d.glob("*.profraw")],"-o",str(prof)],check=True)
    cmd=[str(tools/"llvm-cov"),"export",f"-instr-profile={prof}",exes[0]]
    if not a.details:cmd.append("-summary-only")
    for exe in exes[1:]: cmd+=["-object",exe]
    files=json.loads(output(cmd))["data"][0]["files"]
    for crate in ["world","wasm","replay","desktop","server","mobile","scene"]:
        selection=[f for f in files if f"/crates/{crate}/src/" in f["filename"] and not (crate=="server" and f["filename"].endswith("/src/main.rs"))]
        assert selection,crate
        if a.details:
            for f in selection:
                for branch in f.get("branches",[]):
                    if not branch[4] or not branch[5]:print(f"{Path(f['filename']).name}:{branch[0]}:{branch[1]} branch true={branch[4]} false={branch[5]}")
        for metric in ["lines","branches"]:
            total=sum(f["summary"][metric]["count"] for f in selection)
            covered=sum(f["summary"][metric]["covered"] for f in selection)
            if not total:
                assert minimums.get(crate,{}).get(metric,0)==0,(crate,metric)
                print(f"{crate} {metric}: N/A (no instrumented regions)")
                continue
            pct=100*covered/total
            print(f"{crate} {metric}: {covered}/{total} ({pct:.2f}%)")
            if pct<minimums.get(crate,{}).get(metric,0): raise SystemExit(f"Regression: {crate} {metric}")
