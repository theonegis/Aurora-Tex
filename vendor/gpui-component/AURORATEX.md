Derived from the published Apache-2.0 crate gpui-component 0.5.1, SHA-256
d021d46b4088d3d93a57ccdf443da85695a77272108caca2f6fe5369f584966a.
The source, locales, normalized manifest, README and license are included for offline builds.
AuroraTex adds public InputState methods at the end of src/input/state.rs to read
the actual viewport and wrapped line heights, scroll without moving the caret, and
update tab width in place. Recheck these methods when upgrading the dependency.
The two highlighter modules omit deprecated std::usize imports.
AuroraTex also sizes the line number gutter by digit count and increases the text gap in src/input/element.rs.
InputState::source_colors caches syntax ranges until the next edit. The input element
applies light or dark colors to visible text and keeps the IME underline separate.

AuroraTex also exposes IME composition state, byte-range selection, and undoable
whole-buffer replacement in input/state.rs. History::break_group isolates project
replacements from adjacent typing. The completion menu consumes its handled keys
so Enter accepts a suggestion exactly once. Backspacing beyond the trigger hides
the old menu in input/lsp/completions.rs.

InputState dismisses completions during preedit, converts the IME selection
within the marked string, and gives a collapsed candidate anchor a nonzero width.
window_border.rs exports window_content_insets via lib.rs so panels and menus
use the same per-edge decoration geometry as the root. Tiled edges have no
resize target. Check these changes when updating GPUI or gpui-component.

Popup menus use a border without a shadow and block clicks on the editor underneath,
including disabled items and separators. Menu rows expose GPUI test selectors.

On macOS, root.rs leaves the backdrop clear so the header can show the blurred window surface. The workspace paints the opaque document area.
