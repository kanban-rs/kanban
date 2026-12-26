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
#         primary_text_color   -> #ff5555  (card/metadata text turns red)
#         secondary_text_color -> #8be9fd  (de-emphasized text turns cyan)
#         focused_accent_color -> #ffb86c  (focused section border/title turns orange)
#         unfocused_accent_color -> #bd93f9 (unfocused borders/title turn purple)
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

# Beat 2: primary_text_color -> #ff5555 (red text)
Type "e"
Sleep 900ms
Type "/primary_text_color"
Enter
Sleep 300ms
Type ':s/"#.*"/"#ff5555"/'
Enter
Sleep 300ms
Type ":wq"
Enter
Sleep 2200ms

# Beat 3: secondary_text_color -> #8be9fd (cyan text)
Type "e"
Sleep 900ms
Type "/secondary_text_color"
Enter
Sleep 300ms
Type ':s/"#.*"/"#8be9fd"/'
Enter
Sleep 300ms
Type ":wq"
Enter
Sleep 2200ms

# Beat 4: focused_accent_color -> #ffb86c (orange borders/titles)
Type "e"
Sleep 900ms
Type "/focused_accent_color"
Enter
Sleep 300ms
Type ':s/"#.*"/"#ffb86c"/'
Enter
Sleep 300ms
Type ":wq"
Enter
Sleep 2200ms

# Beat 5: unfocused_accent_color -> #bd93f9 (purple borders/titles)
Type "e"
Sleep 900ms
Type "/unfocused_accent_color"
Enter
Sleep 300ms
Type ':s/"#.*"/"#bd93f9"/'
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