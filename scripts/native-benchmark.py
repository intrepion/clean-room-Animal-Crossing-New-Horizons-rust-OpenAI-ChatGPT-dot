#!/usr/bin/env python3
# Only benchmark the explicit local release binary; no actual window or user data.
import argparse, resource, subprocess, time, json, pathlib, sys
root=pathlib.Path(__file__).resolve().parent.parent
ap=argparse.ArgumentParser(description="Serial synthetic native release benchmark (Unix)")
ap.add_argument("--runs",type=int,choices=range(1,11),default=3)
args=ap.parse_args()
binary=root/"target/release/driftwillow"
for i in range(args.runs):
    before=resource.getrusage(resource.RUSAGE_CHILDREN)
    start=time.monotonic()
    result=subprocess.run([str(binary),"--benchmark-native"],cwd=root,text=True,capture_output=True,timeout=120)
    duration=time.monotonic()-start
    after=resource.getrusage(resource.RUSAGE_CHILDREN)
    print(f"RUN {i+1}\n{result.stdout}{result.stderr}",end="")
    print(json.dumps({"elapsed_seconds":round(duration,4),"user_seconds":round(after.ru_utime-before.ru_utime,4),"sys_seconds":round(after.ru_stime-before.ru_stime,4),"process_cpu_percent":round(100*((after.ru_utime-before.ru_utime)+(after.ru_stime-before.ru_stime))/duration,2),"child_max_rss_kib":after.ru_maxrss,"exit":result.returncode}))
    if result.returncode:sys.exit(result.returncode)
