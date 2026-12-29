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
github_mark.svg src/github_mark.svg
youtube_logo.svg src/youtube_logo.svg
text_regular.woff2 theme/vendor/fonts/text_regular.woff2
text_bold.woff2 theme/vendor/fonts/text_bold.woff2
text_italic.woff2 theme/vendor/fonts/text_italic.woff2
text_bold_italic.woff2 theme/vendor/fonts/text_bold_italic.woff2
text_symbols_regular.woff2 theme/vendor/fonts/text_symbols_regular.woff2
text_symbols_bold.woff2 theme/vendor/fonts/text_symbols_bold.woff2
text_symbols_italic.woff2 theme/vendor/fonts/text_symbols_italic.woff2
text_symbols_bold_italic.woff2 theme/vendor/fonts/text_symbols_bold_italic.woff2
text_accents_regular.woff2 theme/vendor/fonts/text_accents_regular.woff2
text_accents_bold.woff2 theme/vendor/fonts/text_accents_bold.woff2
text_accents_italic.woff2 theme/vendor/fonts/text_accents_italic.woff2
text_accents_bold_italic.woff2 theme/vendor/fonts/text_accents_bold_italic.woff2
code_regular.woff2 theme/vendor/fonts/code_regular.woff2
code_bold.woff2 theme/vendor/fonts/code_bold.woff2
code_italic.woff2 theme/vendor/fonts/code_italic.woff2
code_bold_italic.woff2 theme/vendor/fonts/code_bold_italic.woff2
stacked_areas.webp src/blogs/stacked_areas.webp
matplotlib_colormaps.webp src/blogs/matplotlib_colormaps.webp
grayscale_gradient.webp src/blogs/grayscale_gradient.webp
grayscale_gradient_printed.webp src/blogs/grayscale_gradient_printed.webp
favicon.svg theme/favicon.svg
flower_summit_talk_youtube.png src/diary/spring_2024_activities/flower_summit_talk_youtube.png
hue_grayscale_whiteboard.jpg src/blogs/hue_grayscale_whiteboard.jpg
image1.png src/notes/class_notes/media/image1.png
image1.tiff src/notes/class_notes/media/image1.tiff
image2.tiff src/notes/class_notes/media/image2.tiff
math202image1.png src/notes/class_notes/media/math202image1.png
LIST
