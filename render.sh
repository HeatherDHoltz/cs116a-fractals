#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --release --locked
mkdir -p images
render() {
    target/release/renderer-project "$1" "$2" "$3" "$4" "images/$5.png"
}
render analytic 1440 1 base analytic
render sphere 1440 1 base sphere
render bulb 1440 1 base before
render bulb 1440 1 metal single
render bulb 1440 4 metal hero
render sponge 1440 4 metal sponge
render bulb 1440 3 hard hard
render bulb 1440 3 soft soft
render bulb 1440 3 metal reflective
render ridge 1440 3 metal ridge
render coarse 1440 3 metal coarse
render detail 1440 3 metal detail
