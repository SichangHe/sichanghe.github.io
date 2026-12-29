#!/bin/sh
# Download the website's binary assets from the `assets` GitHub release into place.
# Binaries are not committed; add new ones to the release and list them here.
set -eu
cd "$(dirname "$0")/.."
base=https://github.com/SichangHe/sichanghe.github.io/releases/download/assets
while read -r name path; do
    mkdir -p "$(dirname "$path")"
    [ -f "$path" ] || curl -fsSL -o "$path" "$base/$name"
done <<'LIST'
avatar.svg src/avatar.svg
cmu-latin-500-italic.woff2 theme/vendor/fonts/cmu-latin-500-italic.woff2
cmu-latin-500-roman.woff2 theme/vendor/fonts/cmu-latin-500-roman.woff2
cmu-latin-700-italic.woff2 theme/vendor/fonts/cmu-latin-700-italic.woff2
cmu-latin-700-roman.woff2 theme/vendor/fonts/cmu-latin-700-roman.woff2
favicon.svg theme/favicon.svg
flower_summit_talk_youtube.png src/diary/spring_2024_activities/flower_summit_talk_youtube.png
hue_grayscale_whiteboard.jpg src/blogs/hue_grayscale_whiteboard.jpg
image1.png src/notes/class_notes/media/image1.png
image1.tiff src/notes/class_notes/media/image1.tiff
image2.tiff src/notes/class_notes/media/image2.tiff
math202image1.png src/notes/class_notes/media/math202image1.png
LIST
