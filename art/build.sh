#!/bin/sh
# art/build.sh <id> [options of forge.py]: builds one creature and prints only what matters. At most five at a time on this PC.
cd "$(dirname "$0")/.." || exit 1
D="${TEMP:-/tmp}/forge-slots"; mkdir -p "$D"; S=
while [ -z "$S" ]; do
  find "$D" -maxdepth 1 -name 'b*' -mmin +3 -exec rmdir {} + 2>/dev/null
  for i in 1 2 3 4 5; do if mkdir "$D/b$i" 2>/dev/null; then S="$D/b$i"; break; fi; done
  [ -z "$S" ] && sleep 1
done
trap 'rmdir "$S" 2>/dev/null' EXIT
"${BLENDER:-C:/Tools/Blender/blender.exe}" -b --factory-startup --python "art/creatures/$1.py" -- "$@" 2>&1 | grep -E "FORGE|Error|error|Traceback|File .*(creatures|forge)|assert"
