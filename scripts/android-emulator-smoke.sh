#!/usr/bin/env bash
# One fresh, app-only hosted emulator. Never point at a physical or personal device.
set -euo pipefail
cd "$(dirname "$0")/.."
test "${GITHUB_ACTIONS:-}" = true
test "${RUNNER_OS:-}" = Linux
test "$(uname -m)" = x86_64
: "${ANDROID_HOME:?}"
: "${RUNNER_TEMP:?}"
scratch=$(mktemp -d "$RUNNER_TEMP/driftwillow-emulator.XXXXXX")
export ANDROID_AVD_HOME="$scratch/avd"
mkdir -p "$ANDROID_AVD_HOME"
serial=emulator-5558
adb="$ANDROID_HOME/platform-tools/adb"
pid=''
cleanup(){
    if [[ -n "$pid" ]];then
        "$adb" -s "$serial" emu kill >/dev/null 2>&1 || true
        kill "$pid" 2>/dev/null || true
        wait "$pid" 2>/dev/null || true
    fi
    rm -rf "$scratch"
}
trap cleanup EXIT
manager=$(command -v sdkmanager || find "$ANDROID_HOME/cmdline-tools" -type f -path '*/bin/sdkmanager' -print | sort -V | tail -1)
avdmanager="$(dirname "$manager")/avdmanager"
test -x "$manager";test -x "$avdmanager"
test -c /dev/kvm
if [[ ! -r /dev/kvm || ! -w /dev/kvm ]];then
    command -v setfacl >/dev/null
    sudo setfacl -m "u:$(id -un):rw" /dev/kvm
fi
"$manager" --sdk_root="$ANDROID_HOME" --list >"$scratch/sdk-index"
image='system-images;android-35;google_apis;x86_64'
grep -Eq "^[[:space:]]*$image[[:space:]]*\|" "$scratch/sdk-index"
"$manager" --sdk_root="$ANDROID_HOME" --install emulator platform-tools "$image"
emulator="$ANDROID_HOME/emulator/emulator"
"$emulator" -accel-check
echo no | "$avdmanager" create avd -n dw-smoke -k "$image" --force
config="$ANDROID_AVD_HOME/dw-smoke.avd/config.ini"
test -f "$config"
python3 - "$config" <<'PY'
import sys
from pathlib import Path
p=Path(sys.argv[1])
values={"hw.lcd.width":"720","hw.lcd.height":"1280","hw.lcd.density":"240","hw.ramSize":"2048","hw.cpu.ncore":"2"}
lines=[line for line in p.read_text().splitlines() if line.split("=",1)[0].strip() not in values]
p.write_text("\n".join(lines+[f"{k}={v}" for k,v in values.items()])+"\n")
PY
# Refuse to attach to any pre-existing emulator or connected device.
"$adb" start-server
test "$("$adb" devices | tail -n +2 | grep -c -E '[[:space:]](device|offline|unauthorized)$' || true)" = 0
"$emulator" -avd dw-smoke -port 5558 -accel on -gpu swiftshader -no-window -no-audio -no-boot-anim -no-snapshot >"$scratch/emulator.log" 2>&1 &
pid=$!
timeout 120 "$adb" -s "$serial" wait-for-device
for i in {1..60};do
    [[ "$("$adb" -s "$serial" shell getprop sys.boot_completed | tr -d '\r')" == 1 ]] && break
    sleep 2
done
test "$("$adb" -s "$serial" shell getprop sys.boot_completed|tr -d '\r')" = 1
"$adb" -s "$serial" shell input keyevent 82
"$adb" -s "$serial" shell settings put global window_animation_scale 0
"$adb" -s "$serial" shell settings put global transition_animation_scale 0
"$adb" -s "$serial" shell settings put global animator_duration_scale 0
echo "Runtime evidence: $(git rev-parse HEAD)"
echo "AVD: $image; GPU backend requested SwiftShader; KVM required"
"$adb" -s "$serial" shell getprop ro.product.cpu.abi
test "$("$adb" -s "$serial" shell getprop ro.product.cpu.abi|tr -d '\r')" = x86_64
"$adb" -s "$serial" shell getprop ro.build.version.sdk
"$adb" -s "$serial" shell wm size
apk=clients/android/build/outputs/apk/debug/Driftwillow-debug.apk
test -f "$apk"
sha256sum "$apk" > "$scratch/apk.sha256"
cat "$scratch/apk.sha256"
"$adb" -s "$serial" install "$apk"
pkg=org.intrepion.driftwillow
a(){ "$adb" -s "$serial" "$@"; }
launch(){ a shell am start -W -n "$pkg/.IslandActivity" | tee "$scratch/launch";grep -q 'Status: ok' "$scratch/launch";sleep 3; }
dump(){
    for i in {1..4};do
        if timeout 20 "$adb" -s "$serial" shell uiautomator dump /sdcard/drift-smoke.xml >/dev/null 2>&1 &&
           a exec-out cat /sdcard/drift-smoke.xml >"$scratch/window.xml" &&
           python3 - "$scratch/window.xml" <<'PY'
import sys,xml.etree.ElementTree as ET
ET.parse(sys.argv[1])
PY
        then return;fi
        sleep 2
    done
    return 1
}
# UI XML is not returned or persisted; use exact observed labels and bounds.
tap_text(){
    local label="$1" coords
    dump
    coords=$(python3 - "$scratch/window.xml" "$label" <<'PY'
import sys,re,xml.etree.ElementTree as ET
for n in ET.parse(sys.argv[1]).iter("node"):
 if n.get("text","").casefold()==sys.argv[2].casefold() and n.get("enabled")=="true":
  a,b,c,d=map(int,re.findall(r"\d+",n.get("bounds","")))
  assert c>a and d>b
  print((a+c)//2,(b+d)//2);break
else: raise SystemExit("Expected app control not available: "+sys.argv[2])
PY
)
    read -r x y <<< "$coords";a shell input tap "$x" "$y"
}
assert_hud(){
    dump
    python3 - "$scratch/window.xml" <<'PY'
import sys,xml.etree.ElementTree as ET
nodes=list(ET.parse(sys.argv[1]).iter("node"))
assert any("Coins " in n.get("text","") and "Pockets " in n.get("text","") for n in nodes),"Native HUD not ready"
assert not any("graphics stopped" in n.get("text","").lower() or "rendering stopped" in n.get("text","").lower() for n in nodes)
PY
}
# Verify nonblank, multi-color central GAME surface from the fresh emulator only.
# A PNG stays in the ephemeral job's scratch directory and is removed without upload.
check_pixels(){
    a exec-out screencap -p >"$scratch/frame.png"
    python3 - "$scratch/frame.png" "$scratch/window.xml" <<'PY'
import sys,struct,zlib,re,xml.etree.ElementTree as ET
from pathlib import Path
p=Path(sys.argv[1]).read_bytes();assert p[:8]==b"\x89PNG\r\n\x1a\n"
idat=[];width=height=ctype=None;i=8
while i<len(p):
 n=struct.unpack(">I",p[i:i+4])[0];kind=p[i+4:i+8];data=p[i+8:i+8+n];i+=n+12
 if kind==b"IHDR":
  width,height,depth,ctype,_,_,interlace=struct.unpack(">IIBBBBB",data)
  assert depth==8 and ctype in (2,6) and interlace==0
 elif kind==b"IDAT":idat.append(data)
 elif kind==b"IEND":break
channels=3 if ctype==2 else 4;stride=width*channels
data=zlib.decompress(b"".join(idat));assert len(data)==(stride+1)*height
# Prefer actual GLSurfaceView bounds when specified; no other app is present.
box=(width//5,height//4,width*4//5,height*2//3)
for node in ET.parse(sys.argv[2]).iter("node"):
 if "GLSurfaceView" in node.get("class",""):
  a,b,c,d=map(int,re.findall(r"\d+",node.get("bounds","")))
  if c-a>50 and d-b>50:box=(a+(c-a)//8,b+(d-b)//8,c-(c-a)//8,d-(d-b)//8);break
x0,y0,x1,y1=box
def paeth(a,b,c):
 p=a+b-c;pa=abs(p-a);pb=abs(p-b);pc=abs(p-c)
 return a if pa<=pb and pa<=pc else b if pb<=pc else c
previous=bytearray(stride);colors=set()
for y in range(height):
 off=y*(stride+1);kind=data[off];row=bytearray(data[off+1:off+stride+1])
 for j in range(stride):
  a=row[j-channels] if j>=channels else 0;b=previous[j];c=previous[j-channels] if j>=channels else 0
  if kind==1:row[j]=(row[j]+a)&255
  elif kind==2:row[j]=(row[j]+b)&255
  elif kind==3:row[j]=(row[j]+((a+b)//2))&255
  elif kind==4:row[j]=(row[j]+paeth(a,b,c))&255
  else:assert kind==0
 if y0<=y<y1 and y%4==0:
  for x in range(x0,x1,4):colors.add(tuple(row[x*channels:x*channels+3]))
 previous=row
assert len(colors)>=12, f"World surface is not demonstrably rendered ({len(colors)} colors)"
print(f"Nonblank game crop {x1-x0}x{y1-y0}: {len(colors)} sampled RGB colors")
PY
    rm -f "$scratch/frame.png"
}
read_save(){
    a shell input keyevent KEYCODE_HOME;sleep 2
    a exec-out run-as "$pkg" cat files/driftwillow-island.hex >"$1"
    python3 - "$1" <<'PY'
import sys
from pathlib import Path
s=Path(sys.argv[1]).read_text().strip();assert len(s)<=8192 and len(s)%2==0
data=bytes.fromhex(s);assert data[:2]==b"DW"
h=2166136261
for b in data[:-4]:h=((h^b)*16777619)&0xffffffff
assert h==int.from_bytes(data[-4:],"little"),"Invalid durable checksum"
PY
}
launch;assert_hud;check_pixels
read_save "$scratch/before.hex"
launch;assert_hud
tap_text Map;dump
read -r x y < <(python3 - "$scratch/window.xml" <<'PY'
import sys,re,xml.etree.ElementTree as ET
for n in ET.parse(sys.argv[1]).iter("node"):
 desc=n.get("content-desc","")
 if desc.startswith("North-up island map."):
  a,b,c,d=map(int,re.findall(r"\d+",n.get("bounds","")))
  side=min(c-a,d-b);print((a+c)//2+side//4,(b+d)//2-side//4);break
else:raise SystemExit("Interactive atlas view not found")
PY
)
python3 - "$scratch/window.xml" >"$scratch/tile-before" <<'PY'
import sys,xml.etree.ElementTree as ET
print(next(n.get("content-desc") for n in ET.parse(sys.argv[1]).iter("node") if n.get("content-desc","").startswith("North-up island map.")))
PY
a shell input tap "$x" "$y";dump
python3 - "$scratch/window.xml" "$scratch/tile-before" <<'PY'
import sys,xml.etree.ElementTree as ET
from pathlib import Path
after=next(n.get("content-desc") for n in ET.parse(sys.argv[1]).iter("node") if n.get("content-desc","").startswith("North-up island map."))
assert after!=Path(sys.argv[2]).read_text().strip(),"Atlas inspection did not change selected tile"
print("Atlas selection changed.")
PY
tap_text Close
read_save "$scratch/after.hex"
a shell am force-stop "$pkg"
launch;assert_hud;check_pixels
read_save "$scratch/reopened.hex"
python3 - "$scratch/before.hex" "$scratch/after.hex" "$scratch/reopened.hex" <<'PY'
from pathlib import Path
import sys
records=[bytes.fromhex(Path(f).read_text().strip()) for f in sys.argv[1:]]
assert records[0][4:16]==records[1][4:16]==records[2][4:16],"Seed or explorer position changed"
print("Atlas inspection and force-stop/relaunch preserve seed and explorer position.")
PY
sha256sum -c "$scratch/apk.sha256"
a shell rm -f /sdcard/drift-smoke.xml
echo "Optional isolated x86_64 Android emulator runtime proof passed; no physical-device claim."
