#!/bin/sh
set -eu

if [ "$#" -lt 1 ]; then
    echo "usage: sh docs/liquid-proto/check-schema.sh <CSF source root>/pkg [definition.json ...]" >&2
    exit 2
fi

schema_dir=docs/liquid-proto
csf_pkg=$1
shift
if [ "$#" -eq 0 ]; then
    set -- "$schema_dir/no-global-keyword/definition.json" \
        "$schema_dir/no-unlabeled-type-ignore/definition.json"
fi

for definition do
    jq -e '
        def require($condition; $message):
            if $condition then . else error($message) end;
        def has_one($first; $second):
            type == "object" and
            ((has($first) and (.[$first] | type == "object") and (has($second) | not)) or
             (has($second) and (.[$second] | type == "object") and (has($first) | not)));
        reduce (["probe", "lean", "rendition", "proof", "checker", "rrsi"][]) as $stage (.;
            require((.[$stage] | type == "object"); "missing stage " + $stage))
        | require((.proof | has_one("noEvidence"; "checked")); "proof requires one evidence state")
        | require((.rrsi | has_one("pending"; "observed")); "rrsi requires one evidence state")
        | require((.checker | has_one("matcher"; "regexMatcher")); "checker requires one matcher")
    ' < "$definition" > /dev/null || {
        echo "Invalid Liquid Proto definition: $definition" >&2
        exit 1
    }
done

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT HUP INT TERM

protoc -I "$schema_dir" -I "$csf_pkg" \
    --include_imports --descriptor_set_out="$work/ratchet.binpb" \
    --liquidproto_out="paths=source_relative:$work" ratchet.proto
test -s "$work/ratchet_liquid.pb.go"
for definition do
    buf convert "$work/ratchet.binpb" --type ratchets.liquid.v1.RatchetDefinition \
        --from "$definition" --to "$work/fixture.binpb"
    buf convert "$work/ratchet.binpb" --type ratchets.liquid.v1.RatchetDefinition \
        --from "$work/fixture.binpb" --to "$work/fixture.json"
    jq -S . < "$definition" > "$work/authored.json"
    jq -S . "$work/fixture.json" > "$work/decoded.json"
    diff -u "$work/authored.json" "$work/decoded.json"
done
