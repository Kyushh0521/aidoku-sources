#!/bin/sh
# Build all sources and generate the source list into public/
set -e
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_PROFILE_RELEASE_OPT_LEVEL=0
export CARGO_PROFILE_RELEASE_LTO=false
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
export CARGO_BUILD_JOBS=2
cd "$(dirname "$0")"
for s in sources/*/; do
  [ -f "$s/Cargo.toml" ] || continue
  echo "=== package $s"
  aidoku package "$s"
done
aidoku build -o public -n "Winston Lab Sources" sources/*/package.aix
echo "Done: public/index.min.json"
