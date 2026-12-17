# How the disk image's window looks, for dmgbuild (bundle.sh runs it):
#
#   dmgbuild -s dmg-settings.py -D app=Hanami.app -D here=packaging/macos "Hanami 0.3.0" out.dmg
#
# A window showing 660 x 400 points of background.png (background@2x.png on
# Retina screens) behind the app and a link to Applications, at the places
# background.py draws the arrow and the name pills for. No toolbar, sidebar
# or status bar. The mounted disk shows Hanami's icon.
import os.path

app = defines["app"]  # noqa: F821, dmgbuild passes it in
here = defines["here"]  # noqa: F821

format = "UDZO"
filesystem = "HFS+"
files = [app]
symlinks = {"Applications": "/Applications"}
icon = os.path.join(here, "hanami.icns")
background = os.path.join(here, "background.png")

# Finder counts the title bar in this: 400 points of picture and about 32 of
# title bar. The picture is 440 tall, so a smaller title bar shows more plum.
window_rect = ((200, 140), (660, 432))
default_view = "icon-view"
show_toolbar = False
show_tab_view = False
show_status_bar = False
show_pathbar = False
show_sidebar = False
sidebar_width = 0

icon_size = 112
text_size = 13
arrange_by = None
icon_locations = {os.path.basename(app): (170, 196), "Applications": (490, 196)}
