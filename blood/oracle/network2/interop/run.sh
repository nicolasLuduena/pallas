#!/bin/sh
# Runs the Blood node of this folder against the Rust one, in both directions, over loopback.
# usage: run.sh SCRATCH_DIR RUST_NODE   (build the latter with `cargo build --bin node`)
set -eu
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$1"
dir=$(cd "$1" && pwd)
node=$2
rm -rf "$dir/app" "$dir/pkg"
mkdir -p "$dir/app"
cp "$here/main.blood" "$here/package.blood" "$dir/app/"
cp -r "$here/../../../pkg" "$dir/pkg"
printf 'Workspace {\n    members: ["app", "pkg/*"]\n}\n' > "$dir/workspace.blood"
cd "$dir"
blood pkg lock > /dev/null
blood build interop.main -o "$dir/bnode"

echo "Blood dials Rust"
timeout 20 "$node" serve > rust.log 2>&1 &
pid=$!
sleep 1
timeout 15 ./bnode dial "$(head -1 rust.log)"
kill "$pid"

echo "Rust dials Blood"
timeout 20 ./bnode serve > blood.log 2>&1 &
pid=$!
sleep 1
timeout 15 "$node" dial "$(head -1 blood.log)"
wait "$pid"
cat blood.log
echo "both directions passed"
