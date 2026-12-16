#!/usr/bin/env sh
# Recaptures the website screenshots that aren't already in docs/.
# Run from the repository root after `cargo build --release --locked`.
# Uses bloop's own --capture flag; the app is not modified.
set -e
E=target/release/bloop
C=website/capture

$E --play levels/cedar-camp.mini.json            --capture $C/cedar-day-play.png
$E --play $C/levels/firefly-open.mini.json        --capture $C/firefly-open-play.png
$E --open levels/amber-pines.mini.json           --capture $C/amber-editor.png
$E                                               --capture $C/willow-editor.png
# Crop to 1440 x 868 to leave out the status bar.
$E --open levels/cedar-trail.mini.json           --capture $C/trail-editor.png

# Light and weather showcase: Cedar Camp with each sky, and no character in shot.
python $C/make-levels.py
for sky in day sunset night rain snow fog; do
  $E --play $C/levels/cedar-$sky.mini.json --capture $C/env-$sky.png
done

# firefly-script.png can't come from --capture: open Firefly Crossing with
#   $E --open levels/firefly-crossing.mini.json
# select Crossing, open Script, drag the script window down to show all 17
# lines, then save the 1440 x 900 client area.

# Then convert to WebP for the site, e.g. with Pillow:
# python -c "from PIL import Image; Image.open('in.png').convert('RGB').save('website/img/out.webp', quality=86, method=6)"

# The start screen and terrain pictures in assets/pictures come from --play captures too:
#   Empty meadow, Cozy camp and Collect the sparks are the three starting levels, saved
#   with File > Save as. Crop each 1440 x 900 frame to 1200 x 680 and shrink it to 300 x 170.
#   Flat, Creek, Meadow and Studio use an empty level of that terrain whose player is a small
#   lavender, as in make-levels.py. Crop a 720 x 224 strip above it and shrink to 180 x 56.
# Shrink by whole steps with a box filter, then reduce to 256 colors without dithering.
