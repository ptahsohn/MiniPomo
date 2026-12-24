# Layout of the installer window, read by dmgbuild (see build.sh).
# Positions are in points from the top left, matching background.html.

app = defines["app"]  # noqa: F821 (dmgbuild provides `defines`)

files = [(app, "MiniPomo.app")]
icon = defines["volume_icon"]  # noqa: F821
background = defines["background"]  # noqa: F821

format = "UDZO"
default_view = "icon-view"
# The height includes the title bar. The background is taller than the window so
# that no edge shows on macOS versions with a shorter title bar.
window_rect = ((200, 160), (640, 460))
icon_size = 128
text_size = 13
icon_locations = {"MiniPomo.app": (320, 150)}
