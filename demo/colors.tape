# VHS Demo: Configurable Text & Accent Colors
#
# What this shows (~45s, Settings-page beats):
#   B1: Launch kanban with an isolated config file (KANBAN_CONFIG) and open the
#       Settings page (S) from the boards panel — the same entry point the
#       background-highlight demo uses. Settings stays open for every beat.
#   B2-B5: Each beat presses e on Settings, which opens the config file in the
#       external editor ($EDITOR) as JSON. The beat searches the key
#       (/primary_text_color etc.), substitutes its hex value
#       (:s/"#.*"/"#rrggbb"/), and saves (:wq). The TUI reloads the config
#       immediately, so each edited color shows up live:
#         primary_text_color   -> #ff0000  (card/metadata text turns red)
#         secondary_text_color -> #00ff00  (de-emphasized text turns green)
#         focused_accent_color -> #ffff00  (focused section border/title turns yellow)
#         unfocused_accent_color -> #ff00ff (unfocused borders/title turn magenta)
#   B6: Press r to reset every color back to the built-in defaults (the
#       reset-all-colors settings action), quit, and remove the isolated
#       config file so the recording is reproducible.
#
# How to run (from the fixtures directory):
#   cd demo/fixtures && vhs ../colors.tape
#   mv colors.gif ../colors.gif

Output colors.gif
Set FontSize 16
Set Width 1400
Set Height 800
Set Theme "Catppuccin Mocha"
Set Shell "bash"
Set Padding 10
Set Framerate 16
Set TypingSpeed 75ms

# Beat 1: isolated config, launch, open Settings from the boards panel
Type 'export KANBAN_CONFIG=demo-colors.toml'
Enter
Type 'kanban demo.json'
Enter
Sleep 1500ms
Type "S"
Sleep 800ms

# Beat 2: primary_text_color -> #ff0000 (red text)
Type "e"
Sleep 900ms
Type "/primary_text_color"
Enter
Sleep 300ms
Type ':s/"#.*"/"#ff0000"/'
Enter
Sleep 300ms
Type ":wq"
Enter
Sleep 2200ms

# Beat 3: secondary_text_color -> #00ff00 (green text)
Type "e"
Sleep 900ms
Type "/secondary_text_color"
Enter
Sleep 300ms
Type ':s/"#.*"/"#00ff00"/'
Enter
Sleep 300ms
Type ":wq"
Enter
Sleep 2200ms

# Beat 4: focused_accent_color -> #ffff00 (yellow borders/titles)
Type "e"
Sleep 900ms
Type "/focused_accent_color"
Enter
Sleep 300ms
Type ':s/"#.*"/"#ffff00"/'
Enter
Sleep 300ms
Type ":wq"
Enter
Sleep 2200ms

# Beat 5: unfocused_accent_color -> #ff00ff (magenta borders/titles)
Type "e"
Sleep 900ms
Type "/unfocused_accent_color"
Enter
Sleep 300ms
Type ':s/"#.*"/"#ff00ff"/'
Enter
Sleep 300ms
Type ":wq"
Enter
Sleep 2200ms

# Beat 6: reset all colors to defaults, quit, clean up the isolated config
Type "r"
Sleep 1800ms
Type "q"
Sleep 600ms
Type "q"
Sleep 900ms
Type 'rm demo-colors.toml'
Enter
Sleep 300ms