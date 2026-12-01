#!/bin/sh
set -eu

if [ "$#" -ne 1 ]; then
    echo "usage: sh docs/liquid-proto/check-schema.sh <CSF source root>/pkg" >&2
    exit 2
fi

schema_dir=docs/liquid-proto
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT HUP INT TERM

protoc -I "$schema_dir" -I "$1" \
    --include_imports --descriptor_set_out="$work/ratchet.binpb" \
    --liquidproto_out="paths=source_relative:$work" ratchet.proto
test -s "$work/ratchet_liquid.pb.go"
buf convert "$work/ratchet.binpb" --type ratchets.liquid.v1.RatchetDefinition \
    --from "$schema_dir/no-global-keyword/definition.json" --to "$work/fixture.binpb"
buf convert "$work/ratchet.binpb" --type ratchets.liquid.v1.RatchetDefinition \
    --from "$work/fixture.binpb" --to "$work/fixture.json"
jq -S . "$schema_dir/no-global-keyword/definition.json" > "$work/authored.json"
jq -S . "$work/fixture.json" > "$work/decoded.json"
diff -u "$work/authored.json" "$work/decoded.json"
