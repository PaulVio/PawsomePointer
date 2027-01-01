# What earlier versions wrote

One folder for each version that was given to others, with the settings and characters that it wrote. A test reads all of them with the present code (`app/src/settings.rs`), so that nobody loses anything by updating.

`tools/release.ps1` does not pack a version without its folder. To make it: `cargo test -p pawsomepointer keep_what -- --ignored`

Never change a file in here, only add to them.
