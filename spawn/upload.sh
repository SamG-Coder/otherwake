# Puts the longer recordings into the store of a Spawn game: spawn/upload.sh <its clone>
from="$(cd "$(dirname "$0")/../web/audio" && pwd)"; cd "$1" || exit 1
command -v cygpath > /dev/null && from="$(cygpath -m "$from")"
for f in "$from"/*.mp3; do
  sum="$(sha256sum "$f" | cut -c1-64)"
  grep -qs "$sum" .git/uploaded && continue
  # Six at a time.
  while [ "$(jobs -rp | wc -l)" -ge 6 ]; do sleep 0.2; done
  (spawn upload "$f" --name "otherwake $(basename "$f" .mp3)" 2>&1 | grep -o "cdn/value.$sum.mp3" >> .git/uploaded || echo "not uploaded: $f") &
done
wait; echo "$(sort -u .git/uploaded | wc -l) recordings are there"
