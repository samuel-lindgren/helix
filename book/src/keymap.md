## Keymap

- [Normal mode](#normal-mode)
  - [Movement](#movement)
  - [Changes](#changes)
    - [Shell](#shell)
  - [Selection manipulation](#selection-manipulation)
  - [Search](#search)
  - [Minor modes](#minor-modes)
    - [View mode](#view-mode)
    - [Goto mode](#goto-mode)
    - [Match mode](#match-mode)
    - [Window mode](#window-mode)
    - [Space mode](#space-mode)
      - [Popup](#popup)
      - [Completion Menu](#completion-menu)
      - [Signature-help Popup](#signature-help-popup)
    - [Unimpaired](#unimpaired)
- [Insert mode](#insert-mode)
- [Select / extend mode](#select--extend-mode)
- [Menu](#menu)
- [Picker](#picker)
- [Debug variables](#debug-variables)
- [Prompt](#prompt)

> 💡 Mappings marked (**LSP**) require an active language server for the file.

> 💡 Mappings marked (**TS**) require a tree-sitter grammar for the file type.

> ⚠️ Some terminals' default key mappings conflict with Helix's. If any of the mappings described on this page do not work as expected, check your terminal's mappings to ensure they do not conflict. See the [wiki](https://github.com/helix-editor/helix/wiki/Terminal-Support) for known conflicts.

## Normal mode

Normal mode is the default mode when you launch helix. You can return to it from other modes by pressing the `Escape` key.

### Movement

> NOTE: Unlike Vim, `f`, `F`, `t` and `T` are not confined to the current line.

> Hereafter, `<n>` represents an integer by typing a sequence of digits.

| Key                   | Description                                        | Command                     |
| -----                 | -----------                                        | -------                     |
| `h`, `Left`           | Move left                                          | `move_char_left`            |
| `j`, `Down`           | Move down                                          | `move_visual_line_down`     |
| `k`, `Up`             | Move up                                            | `move_visual_line_up`       |
| `l`, `Right`          | Move right                                         | `move_char_right`           |
| `w`                   | Move next word start                               | `move_next_word_start`      |
| `b`                   | Move previous word start                           | `move_prev_word_start`      |
| `e`                   | Move next word end                                 | `move_next_word_end`        |
| `W`                   | Move next WORD start                               | `move_next_long_word_start` |
| `B`                   | Move previous WORD start                           | `move_prev_long_word_start` |
| `E`                   | Move next WORD end                                 | `move_next_long_word_end`   |
| `t`                   | Find till next char                                | `find_till_char`            |
| `f`                   | Find next char                                     | `find_next_char`            |
| `T`                   | Find till previous char                            | `till_prev_char`            |
| `F`                   | Find previous char                                 | `find_prev_char`            |
| `<n>G`, `<n>gg`       | Go to line number `<n>`                            | `goto_line`                 |
| `Alt-.`               | Repeat last motion (`f`, `t`, `m`, `[` or `]`)     | `repeat_last_motion`        |
| `Home`                | Move to the start of the line                      | `goto_line_start`           |
| `End`                 | Move to the end of the line                        | `goto_line_end`             |
| `Ctrl-b`, `PageUp`    | Move page up                                       | `page_up`                   |
| `Ctrl-f`, `PageDown`  | Move page down                                     | `page_down`                 |
| `Ctrl-u`              | Move cursor and page half page up                  | `page_cursor_half_up`       |
| `Ctrl-d`              | Move cursor and page half page down                | `page_cursor_half_down`     |
| `Ctrl-i`              | Jump forward on the jumplist                       | `jump_forward`              |
| `Ctrl-o`              | Jump backward on the jumplist                      | `jump_backward`             |
| `Ctrl-s`              | Save the current selection to the jumplist         | `save_selection`            |

### Changes

| Key         | Description                                                          | Command                   |
| -----       | -----------                                                          | -------                   |
| `r`         | Replace with a character                                             | `replace`                 |
| `R`         | Replace with yanked text                                             | `replace_with_yanked`     |
| `~`         | Switch case of the selected text                                     | `switch_case`             |
| `` ` ``     | Set the selected text to lower case                                  | `switch_to_lowercase`     |
| `` Alt-` `` | Set the selected text to upper case                                  | `switch_to_uppercase`     |
| `i`         | Insert before selection                                              | `insert_mode`             |
| `a`         | Insert after selection (append)                                      | `append_mode`             |
| `I`         | Insert at the start of the line                                      | `insert_at_line_start`    |
| `A`         | Insert at the end of the line                                        | `insert_at_line_end`      |
| `o`         | Open new line below selection                                        | `open_below`              |
| `O`         | Open new line above selection                                        | `open_above`              |
| `.`         | Repeat last insert                                                   | N/A                       |
| `u`         | Undo change                                                          | `undo`                    |
| `U`         | Redo change                                                          | `redo`                    |
| `Alt-u`     | Move backward in history                                             | `earlier`                 |
| `Alt-U`     | Move forward in history                                              | `later`                   |
| `y`         | Yank selection                                                       | `yank`                    |
| `p`         | Paste after selection                                                | `paste_after`             |
| `P`         | Paste before selection                                               | `paste_before`            |
| `"` `<reg>` | Select a register to yank to or paste from                           | `select_register`         |
| `>`         | Indent selection                                                     | `indent`                  |
| `<`         | Unindent selection                                                   | `unindent`                |
| `=`         | Format selection (**LSP**)                                           | `format_selections`       |
| `d`         | Delete selection                                                     | `delete_selection`        |
| `Alt-d`     | Delete selection, without yanking                                    | `delete_selection_noyank` |
| `c`         | Change selection (delete and enter insert mode)                      | `change_selection`        |
| `Alt-c`     | Change selection (delete and enter insert mode, without yanking)     | `change_selection_noyank` |
| `Ctrl-a`    | Increment object (number) under cursor                               | `increment`               |
| `Ctrl-x`    | Decrement object (number) under cursor                               | `decrement`               |
| `Q`         | Start/stop macro recording to the selected register (experimental)   | `record_macro`            |
| `q`         | Play back a recorded macro from the selected register (experimental) | `replay_macro`            |

#### Shell

| Key     | Description                                                                      | Command               |
| ------  | -----------                                                                      | -------               |
| <code>&#124;</code>     | Pipe each selection through shell command, replacing with output                 | `shell_pipe`          |
| <code>Alt-&#124;</code> | Pipe each selection into shell command, ignoring output                          | `shell_pipe_to`       |
| `!`     | Run shell command, inserting output before each selection                        | `shell_insert_output` |
| `Alt-!` | Run shell command, appending output after each selection                         | `shell_append_output` |
| `$`     | Pipe each selection into shell command, keep selections where command returned 0 | `shell_keep_pipe`     |


### Selection manipulation

| Key                      | Description                                                       | Command                              |
| -----                    | -----------                                                       | -------                              |
| `s`                      | Select all regex matches inside selections                        | `select_regex`                       |
| `S`                      | Split selection into sub selections on regex matches              | `split_selection`                    |
| `Alt-s`                  | Split selection on newlines                                       | `split_selection_on_newline`         |
| `Alt-minus`              | Merge selections                                                  | `merge_selections`                   |
| `Alt-_`                  | Merge consecutive selections                                      | `merge_consecutive_selections`       |
| `&`                      | Align selection in columns                                        | `align_selections`                   |
| `_`                      | Trim whitespace from the selection                                | `trim_selections`                    |
| `;`                      | Collapse selection onto a single cursor                           | `collapse_selection`                 |
| `Alt-;`                  | Flip selection cursor and anchor                                  | `flip_selections`                    |
| `Alt-:`                  | Ensures the selection is in forward direction                     | `ensure_selections_forward`          |
| `,`                      | Keep only the primary selection                                   | `keep_primary_selection`             |
| `Alt-,`                  | Remove the primary selection                                      | `remove_primary_selection`           |
| `C`                      | Copy selection onto the next line (Add cursor below)              | `copy_selection_on_next_line`        |
| `Alt-C`                  | Copy selection onto the previous line (Add cursor above)          | `copy_selection_on_prev_line`        |
| `(`                      | Rotate main selection backward                                    | `rotate_selections_backward`         |
| `)`                      | Rotate main selection forward                                     | `rotate_selections_forward`          |
| `Alt-(`                  | Rotate selection contents backward                                | `rotate_selection_contents_backward` |
| `Alt-)`                  | Rotate selection contents forward                                 | `rotate_selection_contents_forward`  |
| `%`                      | Select entire file                                                | `select_all`                         |
| `x`                      | Select current line, if already selected, extend to next line     | `extend_line_below`                  |
| `X`                      | Extend selection to line bounds (line-wise selection)             | `extend_to_line_bounds`              |
| `Alt-x`                  | Shrink selection to line bounds (line-wise selection)             | `shrink_to_line_bounds`              |
| `J`                      | Join lines inside selection                                       | `join_selections`                    |
| `Alt-J`                  | Join lines inside selection and select the inserted space         | `join_selections_space`              |
| `K`                      | Keep selections matching the regex                                | `keep_selections`                    |
| `Alt-K`                  | Remove selections matching the regex                              | `remove_selections`                  |
| `Ctrl-c`                 | Comment/uncomment the selections                                  | `toggle_comments`                    |
| `Alt-o`, `Alt-up`        | Expand selection to parent syntax node (**TS**)                   | `expand_selection`                   |
| `Alt-i`, `Alt-down`      | Shrink syntax tree object selection (**TS**)                      | `shrink_selection`                   |
| `Alt-p`, `Alt-left`      | Select previous sibling node in syntax tree (**TS**)              | `select_prev_sibling`                |
| `Alt-n`, `Alt-right`     | Select next sibling node in syntax tree (**TS**)                  | `select_next_sibling`                |
| `Alt-a`                  | Select all sibling nodes in syntax tree (**TS**)                  | `select_all_siblings`                |
| `Alt-I`, `Alt-Shift-down`| Select all children nodes in syntax tree (**TS**)                 | `select_all_children`                |
| `Alt-e`                  | Move to end of parent node in syntax tree (**TS**)                | `move_parent_node_end`               |
| `Alt-b`                  | Move to start of parent node in syntax tree (**TS**)              | `move_parent_node_start`             |

### Search

Search commands all operate on the `/` register by default. To use a different register, use `"<char>`.

| Key   | Description                                 | Command              |
| ----- | -----------                                 | -------              |
| `/`   | Search for regex pattern                    | `search`             |
| `?`   | Search for previous pattern                 | `rsearch`            |
| `n`   | Select next search match                    | `search_next`        |
| `N`   | Select previous search match                | `search_prev`        |
| `*`   | Use current selection as the search pattern, automatically wrapping with `\b` on word boundaries | `search_selection_detect_word_boundaries` |
| `Alt-*` | Use current selection as the search pattern | `search_selection` |

### Minor modes

These sub-modes are accessible from normal mode and typically switch back to normal mode after a command.

| Key      | Description                                        | Command        |
| -----    | -----------                                        | -------        |
| `v`      | Enter [select (extend) mode](#select--extend-mode) | `select_mode`  |
| `g`      | Enter [goto mode](#goto-mode)                      | N/A            |
| `m`      | Enter [match mode](#match-mode)                    | N/A            |
| `:`      | Enter command mode                                 | `command_mode` |
| `z`      | Enter [view mode](#view-mode)                      | N/A            |
| `Z`      | Enter sticky [view mode](#view-mode)               | N/A            |
| `Ctrl-w` | Enter [window mode](#window-mode)                  | N/A            |
| `Space`  | Enter [space mode](#space-mode)                    | N/A            |

These modes (except command mode) can be configured by
[remapping keys](https://docs.helix-editor.com/remapping.html#minor-modes).

#### View mode

Accessed by typing `z` in [normal mode](#normal-mode).

View mode is intended for scrolling and manipulating the view without changing
the selection. The "sticky" variant of this mode (accessed by typing `Z` in
normal mode) is persistent and can be exited using the escape key. This is
useful when you're simply looking over text and not actively editing it.


| Key                  | Description                                               | Command                 |
| -----                | -----------                                               | -------                 |
| `z`, `c`             | Vertically center the line                                | `align_view_center`     |
| `t`                  | Align the line to the top of the screen                   | `align_view_top`        |
| `b`                  | Align the line to the bottom of the screen                | `align_view_bottom`     |
| `m`                  | Align the line to the middle of the screen (horizontally) | `align_view_middle`     |
| `j`, `down`          | Scroll the view downwards                                 | `scroll_down`           |
| `k`, `up`            | Scroll the view upwards                                   | `scroll_up`             |
| `Ctrl-f`, `PageDown` | Move page down                                            | `page_down`             |
| `Ctrl-b`, `PageUp`   | Move page up                                              | `page_up`               |
| `Ctrl-u`             | Move cursor and page half page up                         | `page_cursor_half_up`   |
| `Ctrl-d`             | Move cursor and page half page down                       | `page_cursor_half_down` |

#### Goto mode

Accessed by typing `g` in [normal mode](#normal-mode).

Jumps to various locations.

| Key   | Description                                      | Command                    |
| ----- | -----------                                      | -------                    |
| `<n>g`| Go to line number `<n>`                          | `goto_file_start`          |
| `g`   | Go to the start of the file                      | `goto_file_start`          |
| <code>&lt;n&gt;&#124;</code>  | Go to column number `<n>`      | `goto_column`              |
| <code>&#124;</code>     | Go to the start of line        | `goto_column`              |
| `e`   | Go to the end of the file                        | `goto_last_line`           |
| `f`   | Go to files in the selections                    | `goto_file`                |
| `h`   | Go to the start of the line                      | `goto_line_start`          |
| `l`   | Go to the end of the line                        | `goto_line_end`            |
| `s`   | Go to first non-whitespace character of the line | `goto_first_nonwhitespace` |
| `t`   | Go to the top of the screen                      | `goto_window_top`          |
| `c`   | Go to the middle of the screen                   | `goto_window_center`       |
| `b`   | Go to the bottom of the screen                   | `goto_window_bottom`       |
| `d`   | Go to definition (**LSP**)                       | `goto_definition`          |
| `T`   | Go to corresponding test (Go, C#, Python)        | `goto_corresponding_test`  |
| `y`   | Go to type definition (**LSP**)                  | `goto_type_definition`     |
| `r`   | Go to references (**LSP**)                       | `goto_reference`           |
| `i`   | Go to implementation (**LSP**)                   | `goto_implementation`      |
| `a`   | Go to the last accessed/alternate file           | `goto_last_accessed_file`  |
| `m`   | Go to the last modified/alternate file           | `goto_last_modified_file`  |
| `n`   | Go to next buffer                                | `goto_next_buffer`         |
| `p`   | Go to previous buffer                            | `goto_previous_buffer`     |
| `.`   | Go to last modification in current file          | `goto_last_modification`   |
| `j`   | Move down textual (instead of visual) line       | `move_line_down`           |
| `k`   | Move up textual (instead of visual) line         | `move_line_up`             |
| `w`   | Show labels at each word and select the word that belongs to the entered labels | `goto_word` |

#### Match mode

Accessed by typing `m` in [normal mode](#normal-mode).

Please refer to the relevant sections for detailed explanations about [surround](./surround.md) and [textobjects](./textobjects.md).

| Key              | Description                                     | Command                    |
| -----            | -----------                                     | -------                    |
| `m`              | Goto matching bracket (**TS**)                  | `match_brackets`           |
| `s` `<char>`     | Surround current selection with `<char>`        | `surround_add`             |
| `r` `<from><to>` | Replace surround character `<from>` with `<to>` | `surround_replace`         |
| `d` `<char>`     | Delete surround character `<char>`              | `surround_delete`          |
| `a` `<object>`   | Select around textobject                        | `select_textobject_around` |
| `i` `<object>`   | Select inside textobject                        | `select_textobject_inner`  |

TODO: Mappings for selecting syntax nodes (a superset of `[`).

#### Window mode

Accessed by typing `Ctrl-w` in [normal mode](#normal-mode).

This layer is similar to Vim keybindings as Kakoune does not support windows.

| Key                    | Description                                          | Command           |
| -----                  | -------------                                        | -------           |
| `w`, `Ctrl-w`          | Switch to next window                                | `rotate_view`     |
| `v`, `Ctrl-v`          | Vertical right split                                 | `vsplit`          |
| `s`, `Ctrl-s`          | Horizontal bottom split                              | `hsplit`          |
| `f`                    | Go to files in the selections in horizontal splits   | `goto_file`       |
| `F`                    | Go to files in the selections in vertical splits     | `goto_file`       |
| `h`, `Ctrl-h`, `Left`  | Move to left split                                   | `jump_view_left`  |
| `j`, `Ctrl-j`, `Down`  | Move to split below                                  | `jump_view_down`  |
| `k`, `Ctrl-k`, `Up`    | Move to split above                                  | `jump_view_up`    |
| `l`, `Ctrl-l`, `Right` | Move to right split                                  | `jump_view_right` |
| `q`, `Ctrl-q`          | Close current window                                 | `wclose`          |
| `o`, `Ctrl-o`          | Only keep the current window, closing all the others | `wonly`           |
| `H`                    | Swap window to the left                              | `swap_view_left`  |
| `J`                    | Swap window downwards                                | `swap_view_down`  |
| `K`                    | Swap window upwards                                  | `swap_view_up`    |
| `L`                    | Swap window to the right                             | `swap_view_right` |
| `r`                    | Enter [window resize mode](#window-resize-mode)      |                   |

#### Window resize mode

Accessed by typing `r` in [window mode](#window-mode). This mode is sticky: it
stays active until `Esc`. Each key moves the borders of the current window by
two cells, and a count repeats it.

| Key           | Description                  | Command              |
| -----         | -------------                | -------              |
| `h`, `Left`   | Shrink the window's width    | `shrink_view_width`  |
| `l`, `Right`  | Grow the window's width      | `grow_view_width`    |
| `j`, `Down`   | Shrink the window's height   | `shrink_view_height` |
| `k`, `Up`     | Grow the window's height     | `grow_view_height`   |

#### Space mode

Accessed by typing `Space` in [normal mode](#normal-mode).

This layer is a kludge of mappings, mostly pickers.

| Key     | Description                                                             | Command                                    |
| -----   | -----------                                                             | -------                                    |
| `f`     | Open file picker at LSP workspace root                                  | `file_picker`                              |
| `F`     | Open file picker at current working directory                           | `file_picker_in_current_directory`         |
| `b`     | Open buffer picker                                                      | `buffer_picker`                            |
| `j`     | Open jumplist picker                                                    | `jumplist_picker`                          |
| `g`     | Open changed file picker                                                | `changed_file_picker`                      |
| `t`     | Enter [test mode](#test-mode)                                           | N/A                                        |
| `G`     | Debug (experimental)                                                    | N/A                                        |
| `k`     | Show documentation for item under cursor in a [popup](#popup) (**LSP**) | `hover`                                    |
| `K`     | Show the diff of the change under cursor in a [popup](#popup)          | `diff_peek`                                |
| `s`     | Open document symbol picker (**LSP** or **TS**)                         | `lsp_or_syntax_symbol_picker`              |
| `S`     | Open workspace symbol picker (**LSP** or **TS**)                        | `lsp_or_syntax_workspace_symbol_picker`    |
| `d`     | Open document diagnostics picker (**LSP**)                              | `diagnostics_picker`                       |
| `D`     | Open workspace diagnostics picker (**LSP**)                             | `workspace_diagnostics_picker`             |
| `r`     | Rename symbol (**LSP**)                                                 | `rename_symbol`                            |
| `a`     | Apply code action (**LSP**)                                             | `code_action`                              |
| `h`     | Select symbol references (**LSP**)                                      | `select_references_to_symbol_under_cursor` |
| `'`     | Open last fuzzy picker                                                  | `last_picker`                              |
| `w`     | Enter [window mode](#window-mode)                                       | N/A                                        |
| `c`     | Comment/uncomment selections                                            | `toggle_comments`                          |
| `C`     | Block comment/uncomment selections                                      | `toggle_block_comments`                    |
| `Alt-c` | Line comment/uncomment selections                                       | `toggle_line_comments`                     |
| `p`     | Paste system clipboard after selections                                 | `paste_clipboard_after`                    |
| `P`     | Paste system clipboard before selections                                | `paste_clipboard_before`                   |
| `y`     | Yank selections to clipboard                                            | `yank_to_clipboard`                        |
| `Y`     | Yank main selection to clipboard                                        | `yank_main_selection_to_clipboard`         |
| `R`     | Replace selections by clipboard contents                                | `replace_selections_with_clipboard`        |
| `/`     | Global search in workspace folder                                       | `global_search`                            |
| `?`     | Open command palette                                                    | `command_palette`                          |

> 💡 Global search displays results in a fuzzy picker, use `Space + '` to bring it back up after opening a file.

##### Notes mode

Captures tasks and notes about code into the project's Markdown notes file and
goes back to the code. See [Project notes](./notes.md).

| Key | Description | Command |
| --- | --- | --- |
| `c` | Capture a task or note about the selected lines | `note_capture` |
| `n` | Open the project notes file | `note_open` |
| `t` | Pick an open task of the project | `note_tasks` |
| `T` | Pick an open task of any project | `note_tasks_all` |
| `g` | Go between a notes entry and its code | `note_goto_code` |
| `x` | Toggle the task at the cursor, or the task linked to the code line | `note_toggle_task` |

##### Test mode

Runs tests without a debugger: Go tests with `go test`, .NET tests with
`dotnet test`, Python tests with unittest or pytest. The file in the focused
view decides which. The tool must be on `PATH`.

| Key | Description | Command |
| --- | --- | --- |
| `t` | Select and run a test | `test_picker` |
| `n` | Run the test at the cursor | `test_nearest` |
| `p` | Run all tests in the current Go package, .NET project or Python directory | `test_package` |
| `l` | Rerun the last started test selection | `test_last` |
| `r` | Show retained test output | `test_results` |
| `f` | Go to the source or test on an output line, or pick one | `test_locations` |
| `c` | Cancel the current run | `test_cancel` |
| `o` | Toggle collecting coverage; off clears its gutter marks | `test_coverage` |

The corresponding typed commands are `:test`, `:test-nearest`, `:test-package`, `:test-last`,
`:test-results`, `:test-locations`, `:test-cancel` and `:test-coverage`. The commands were named `go_test_…` and
`:go-test…` before; those names still work.

The output buffer (`[go-test]`, `[dotnet-test]` or `[python-test]`) opens in a split while the
source keeps focus. It shows the selected test, package or project, command,
result and test/build output after completion. Its contents remain available
until the next run or until you close the buffer. Reported line numbers
refer to the tested files on disk; save and rerun after further edits. Tests
read saved files, so modified buffers in the workspace have to be saved first.

While coverage is collected (`Space t o`), Go runs write a cover profile and
Python runs go through coverage.py: the project's own when its interpreter
has it, which needs no network; else, with `uv` on `PATH`, uv adds
coverage.py to the project's environment for the run.
Without a coverage configuration of the project's own, Python test files are
left out. The output ends in the total and each file's share of statements
that ran, with the lines that did not, and the `coverage` gutter marks the
lines of the files that ran: covered, partly covered (a branch not taken),
missed. Editing a file clears its marks; the next run brings them back.
Debugged runs and .NET runs do not collect coverage.

In the output buffer, `Space t f` follows the cursor line into the source, in
the split beside the output so the output stays visible: a source location
opens that line, a test name opens the test, and any other output line opens
the test whose output it is. On a line without either, or when invoked outside
the output, `Space t f` opens a picker of every reported location and failed
test, with preview, normal picker split actions and `Space '` to reopen it.

`Space t l` (or `:test-last`) reruns the last started selection from the
picker, cursor or package command, with its original package or project and
test scope. It works after moving the cursor, switching files/workspaces, or
opening the result buffer. A parent selection still runs that parent and its
children; a failed test can be rerun too. Save modified buffers in the original
workspace first. Picker cancellation, blocked starts and process startup
failures keep the previous selection. Closing the result buffer does not clear
it. This history lasts only for the current editor session; without a previous
run, the command reports that there is no selection to rerun.

Only one run is allowed at a time. Of a stream of more than 2 MiB, the first
and the last MiB are kept, with a mark between them and a note at the end. Cancellation and editor exit stop the process group on
Unix; other platforms stop the tool's own process but may leave its children
running.

###### Go

From any saved Go file, `Space t t` lists the tests and the statically
discovered subtests of the current package. Selecting a parent runs all of its
subtests. This uses the same discovery as the Go debug picker. Dynamic/nested
names may require selecting the parent. The workspace whose buffers have to be
saved is the Go module or workspace.

In the `[go-test]` buffer, `Space t f` understands:

- A `file.go:line` location (an assertion, compiler error, stack frame, or
  testify `Error Trace:`) opens that line.
- A test name (`=== RUN`, `--- FAIL:`, or testify's `Test:` field) opens the
  test. For a subtest, it opens the line naming the case: a `t.Run("…")` call,
  a table row's name field, a map key or the first value of a row. testify
  suite methods (`TestSuite/TestMethod`) open the method.

Names built at runtime (for example with `fmt.Sprintf`) have no source line, so
the closest enclosing test opens instead and the status line says so. When
several lines name the same case, a picker lists them; for Go's repeated-name
suffixes (`#01`) the matching occurrence comes first.

Runs bypass Go's test cache. Tests time out after two minutes; the whole command,
including compilation, is limited to three minutes.

From any saved Go source or test file, `Space t p` (or `:test-package`)
runs all tests in that file's directory, including tests declared in the external
`<package>_test` package and dynamically generated subtests. It runs
`go test -json -count=1 -timeout=2m .` in that directory without a test-name
filter or static discovery. Sibling packages and subdirectories are excluded.
Normal Go build constraints apply. A package with no runnable tests is reported
as not run; if all observed tests skip, the result is reported as skipped.

From a saved `*_test.go` file, `Space t n` (or `:test-nearest`) runs the
`Test` function containing the primary cursor. It requires the Go syntax grammar
and does not search for a nearby test when the cursor is outside a test function.
On a direct `t.Run("name", ...)` call or in its callback, it selects that subtest
when sibling names are unique, simple literals. Raw string names and testing
import/parameter aliases are supported. The function declaration runs the whole test.

Table rows and shared loop bodies, dynamic/escaped names, duplicate names and
receiver rebinding fall back to the whole test; the result buffer explains that
all its subtests will run. Inside nested subtests, the outer statically identified
subtest runs with all its children, with an explicit notice. Indirect calls and
runtime-generated names are not resolved. Use the picker when you want to choose
a different case explicitly.

A test excluded by build tags or an unmatched subtest is reported as not run,
and skipped tests are reported separately from passing tests.

###### .NET

A C# file belongs to the project file (`*.csproj`) in the nearest directory
above it, and that project is what runs: `dotnet test <project> --nologo
--logger "console;verbosity=normal"`, with a `--filter` for a selection. xUnit,
NUnit and MSTest projects that run through VSTest, which is what `dotnet test`
uses unless a project opts out, are supported. The workspace whose buffers have
to be saved is the Git repository, else the directory of the solution file
above the project, else the project's own directory.

Tests are found by parsing the project's C# sources, which requires the C#
grammar: a test is a method with a test attribute (`[Fact]`, `[Theory]`,
`[Test]`, `[TestCase]`, `[TestCaseSource]`, `[TestMethod]`, `[DataTestMethod]`,
or an attribute whose name ends in `Fact`, `Theory` or `TestMethod`). The unit
of selection is the method, with all of its data rows, or a class with all of
its methods:

- `Space t t` lists every class and method of the project, with a preview.
- `Space t n` runs the method around the cursor. Elsewhere in a class with
  tests it runs the class, and the output says so.
- `Space t p` runs the project of the focused C# or project file, without
  discovery. A project without tests is reported as not run.

A method is selected as `FullyQualifiedName=Namespace.Class.Method`, a class as
`FullyQualifiedName~Namespace.Class.`; a nested class is `Outer+Inner`. The
filter can only ask whether a name contains that text, so classes of the
project whose longer names contain it too (`Other.Namespace.Class`) are
excluded by name. What only exists at run time is not known: a single data row
cannot be selected, and a test declared in a base class runs under the names of
the derived classes, so selecting it in the base class is reported as not run.
Select the derived class instead. The same goes for the tests of a generic
class and of an NUnit fixture with arguments, whose run-time names differ from
the ones in the source: run the project.

In the `[dotnet-test]` buffer, `Space t f` understands:

- A stack frame (`at … in /path/File.cs:line 12`) or a compiler or analyzer
  diagnostic (`/path/File.cs(12,5): error …`) opens that line. Frames of the
  frameworks, whose files are not on this machine, open the test instead.
- A result (`Passed`, `Failed` or `Skipped` with a name) and xUnit's `[FAIL]`
  announcement open the declaration of the test. NUnit and MSTest report the
  method name alone; when several classes declare it, a picker lists them. A
  test with a display name of its own is not found by it.

The result line counts what ran, for example `FAILED (1 failed, 3 passed)`. A
build that fails is `BUILD FAILED`, a selection that matched nothing is not run,
and a run in which nothing passed and nothing failed is skipped. The whole
command, including package restore and the build, is limited to ten minutes;
there is no limit per test. The compiler server that the build starts is left
running after a finished run, as `dotnet build` leaves it, so the next build is
quick. A cancelled run is stopped with everything it started.

Projects that run on Microsoft.Testing.Platform instead of VSTest take other
arguments and are not supported.

`g T` goes the other way round, from code to its tests: from a type, or from a
method or property of it, to the tests written for it. On a use of the type or
member, the language server says where it is declared; without one, the
declaration around the cursor counts. Only names tie tests to code: the tests
of `Calc` are looked for in classes named `CalcTests`, `CalcTest`,
`CalcUnitTests`, `CalcIntegrationTests`, `CalcSpecs`, `CalcFacts`,
`CalcShould`, `CalcFixture` or `TestCalc`, in every project below the
workspace, and the tests of its `Add` are the methods of those classes with
`Add` at the start of a word in their names (`Add_ReturnsSum`, `AddsNegatives`,
`ShouldAddNumbers`). When no test names the member, the test classes open
instead. Several matches are listed in a picker.

To run .NET tests under the debugger, launch a debug target (`Space G l`) in a
C# file and choose the template `test-func`, which lists the tests of the
project as `Space t t` does, or `test`, which takes the whole project. The run
is the one described above with one difference: the test host waits for a
debugger (`VSTEST_HOST_DEBUG`), and the language's debug adapter is attached to
it as soon as it has started. Breakpoints in the tests and in the code they
call are then hit. The results arrive in the `[dotnet-test]` buffer when the
run is done, and a debugged run has no time limit.

- `Space G R` (rerun last debug target) runs the same selection under the
  debugger again. `Space t l` runs it without one.
- Ending the debug session ends the test host, and the run fails with it.
  `Space t c` cancels the run and the debug session with it.
- If no debugger can be started, the run is cancelled rather than left waiting.

Such a template has `request = "attach"`, the process id as its only argument
(`args = { processId = "{0}" }`) and `completion = "dotnet-test-function"` or
`"dotnet-test-project"` as its first parameter. xUnit v3 runs its tests in a
process of their own that the test host starts; the debugger is attached to the
host, so breakpoints in such tests are not hit.

###### Python

A Python file belongs to the project in the nearest directory above it that has
a `pyproject.toml`, `setup.py`, `setup.cfg`, `tox.ini`, `pytest.ini`,
`.pytest.ini` or `pyrightconfig.json`, else to the Git repository. The tests
run in that root as `python -m unittest` or `python -m pytest`, with the
interpreter of the active virtual environment (`VIRTUAL_ENV`), else of the
nearest `.venv` above the tests, else `python3`. The workspace whose buffers
have to be saved is the root. A file outside of any project and repository has
the test modules of its own directory, and none below it.

pytest runs the tests when the project sets it up (`pytest.ini`, a
`[tool.pytest…]` table in `pyproject.toml`, `[tool:pytest]` in `setup.cfg`,
`[pytest]` in `tox.ini`, or a `conftest.py` anywhere in the project) or when a
test module of the project imports pytest or declares a test that only pytest
runs. Otherwise unittest runs them. pytest runs tests written for unittest as
well. Reading the project to decide this happens in the background.

Tests are found by parsing the project's test modules (`test*.py` and
`*_test.py`, apart from virtual environments, build output and the projects
below the root), which requires the Python grammar. A test is a method named
`test…` of a class that derives from a base class, such as `unittest.TestCase`
or a subclass of it in the project. For pytest it is also a function named
`test…` of a module, or a method of a class named `Test…` that has no
`__init__`, nested classes included. The unit of selection is a function, with
all of its parameters and subtests, or a class with all of its tests:

- `Space t t` lists the tests of the project, with a preview.
- `Space t n` runs the function or method around the cursor. Elsewhere in a
  test class it runs the class, and the output says so.
- `Space t p` runs the tests below the focused file's directory as the runner
  finds them there: `python -m unittest discover -s <directory>`, which also
  looks in the packages below it, or `python -m pytest <directory>`, which
  looks in every directory below it.

unittest selects a test by its name, `test_calc.CalcTests.test_add`. It imports
the module from the first directory above it that is not a package, which goes
on `PYTHONPATH` unless it is the root. pytest selects a test by its node id,
`tests/test_calc.py::CalcTests::test_add`.

In the `[python-test]` buffer, `Space t f` understands:

- A frame of a traceback (`File "/path/test_calc.py", line 12, in test_add`)
  and pytest's place of a failure (`tests/test_calc.py:12: AssertionError`) open
  that line.
- A result (`test_add (test_calc.CalcTests.test_add) ... FAIL`,
  `tests/test_calc.py::test_add FAILED`) and the heading of a failure open the
  declaration of the test. A module that could not be imported opens the module.
  The picker of every location leaves out the frames of the interpreter's
  standard library and of installed packages.

The result line counts what the runner counts. For unittest that is the
failures, errors and skips, and the tests that ran: `FAILED (1 failure,
1 skipped; 4 ran)`. For pytest it is its own summary: `FAILED (1 failed,
3 passed)`. A selection that matched nothing is not run, and a run in which
nothing passed is skipped. The whole command is limited to ten minutes; there
is no limit per test. Processes that the tests started and left running are
stopped with the run.

`g T` goes the other way round, from code to its tests: from a module, or from
a class, function or method in it, to the tests written for it. On a use of
it, the language server says where it is declared; without one, the
declaration around the cursor counts. Only names tie tests to code. The tests
of `calc.py` are the test modules `test_calc.py`, `tests_calc.py`,
`calc_test.py` and `calc_tests.py`, else those named after a part of it, such
as `test_calc_paths.py`. The tests of a class `Calc` are the classes
`TestCalc`, `CalcTests`, `CalcTest`, `CalcTestCase` or the like, in any test
module of the project. The tests of a function or method `add` are those whose
names contain `add` as a word: `test_add`, `test_add_twice`, `test_calc_add`,
`testAdd`, but not `test_address`. For a method or class, the tests in the
class's test classes come first, else those classes, else the tests in the
module's test modules that name the method or class, else those modules. For a
function, the module's tests that name it come first, else the tests named
exactly after it (`test_add`) anywhere in the project, else the module's test
modules. Several matches are listed in a picker.

To run Python tests under the debugger, launch a debug target (`Space G l`) in a
Python file and choose the template `test-func`, which lists the tests of the
project as `Space t t` does, or `test`, which takes the tests below the file's
directory as `Space t p` does. The run is the one described above, with one
difference: debugpy starts it, in a terminal that the editor provides (the
debug adapter's `runInTerminal` request), and the output still arrives in the
`[python-test]` buffer. Breakpoints in the tests and in the code they call are
hit. The results arrive when the run is done, and a debugged run has no time
limit.

- `Space G R` (rerun last debug target) runs the same selection under the
  debugger again. `Space t l` runs it without one.
- Ending the debug session ends the tests, and the run fails with it.
  `Space t c` cancels the run, and the debug session ends with it.
- If the debugger cannot start the tests, the run ends and says why.

Such a template has `request = "launch"` and `completion = "python-test-function"`
or `"python-test-package"` as its first parameter. The run sets `module`,
`args`, `cwd`, `env` (`PYTHONPATH`, `PYTHONUNBUFFERED`), `console =
"integratedTerminal"` and `redirectOutput = false` in its arguments; the others,
such as `justMyCode`, are the template's. The interpreter is the template's
`python`, else the one the run uses without the debugger. The default
configuration starts debugpy as `python3 -m debugpy.adapter`.

##### Popup

Displays documentation for item under cursor. Remapping currently not supported.

| Key      | Description |
| ----     | ----------- |
| `Ctrl-u` | Scroll up   |
| `Ctrl-d` | Scroll down |

##### Completion Menu

Displays documentation for the selected completion item. Remapping currently not supported.

| Key                         | Description                      |
| ----                        | -----------                      |
| `Shift-Tab`, `Ctrl-p`, `Up` | Previous entry                   |
| `Tab`, `Ctrl-n`, `Down`     | Next entry                       |
| `Enter`                     | Close menu and accept completion |
| `Ctrl-c`                    | Close menu and reject completion |

Any other keypresses result in the completion being accepted.

##### Signature-help Popup

Displays the signature of the selected completion item. Remapping currently not supported.

| Key     | Description        |
| ----    | -----------        |
| `Alt-p` | Previous signature |
| `Alt-n` | Next signature     |

#### Unimpaired

These mappings are in the style of [vim-unimpaired](https://github.com/tpope/vim-unimpaired).

| Key      | Description                                  | Command                 |
| -----    | -----------                                  | -------                 |
| `]d`     | Go to next diagnostic (**LSP**)              | `goto_next_diag`        |
| `[d`     | Go to previous diagnostic (**LSP**)          | `goto_prev_diag`        |
| `]D`     | Go to last diagnostic in document (**LSP**)  | `goto_last_diag`        |
| `[D`     | Go to first diagnostic in document (**LSP**) | `goto_first_diag`       |
| `]f`     | Go to next function (**TS**)                 | `goto_next_function`    |
| `[f`     | Go to previous function (**TS**)             | `goto_prev_function`    |
| `]t`     | Go to next type definition (**TS**)          | `goto_next_class`       |
| `[t`     | Go to previous type definition (**TS**)      | `goto_prev_class`       |
| `]a`     | Go to next argument/parameter (**TS**)       | `goto_next_parameter`   |
| `[a`     | Go to previous argument/parameter (**TS**)   | `goto_prev_parameter`   |
| `]c`     | Go to next comment (**TS**)                  | `goto_next_comment`     |
| `[c`     | Go to previous comment (**TS**)              | `goto_prev_comment`     |
| `]T`     | Go to next test (**TS**)                     | `goto_next_test`        |
| `[T`     | Go to previous test (**TS**)                 | `goto_prev_test`        |
| `]p`     | Go to next paragraph                         | `goto_next_paragraph`   |
| `[p`     | Go to previous paragraph                     | `goto_prev_paragraph`   |
| `]g`     | Go to next change                            | `goto_next_change`      |
| `[g`     | Go to previous change                        | `goto_prev_change`      |
| `]G`     | Go to last change                            | `goto_last_change`      |
| `[G`     | Go to first change                           | `goto_first_change`     |
| `[x`     | Go to next (X)HTML element                   | `goto_next_xml_element` |
| `]x`     | Go to previous (X)HTML element               | `goto_prev_xml_element` |
| `]Space` | Add newline below                            | `add_newline_below`     |
| `[Space` | Add newline above                            | `add_newline_above`     |

## Insert mode

Accessed by typing `i` in [normal mode](#normal-mode).

Insert mode bindings are minimal by default. Helix is designed to
be a modal editor, and this is reflected in the user experience and internal
mechanics. Changes to the text are only saved for undos when
escaping from insert mode to normal mode.

> 💡 New users are strongly encouraged to learn the modal editing paradigm
> to get the smoothest experience.

| Key                                         | Description                 | Command                  |
| -----                                       | -----------                 | -------                  |
| `Escape`                                    | Switch to normal mode       | `normal_mode`            |
| `Ctrl-s`                                    | Commit undo checkpoint      | `commit_undo_checkpoint` |
| `Ctrl-x`                                    | Autocomplete                | `completion`             |
| `Ctrl-r`                                    | Insert a register content   | `insert_register`        |
| `Ctrl-w`, `Alt-Backspace`                   | Delete previous word        | `delete_word_backward`   |
| `Alt-d`, `Alt-Delete`                       | Delete next word            | `delete_word_forward`    |
| `Ctrl-u`                                    | Delete to start of line     | `kill_to_line_start`     |
| `Ctrl-k`                                    | Delete to end of line       | `kill_to_line_end`       |
| `Ctrl-h`, `Backspace`, `Shift-Backspace`    | Delete previous char        | `delete_char_backward`   |
| `Ctrl-d`, `Delete`                          | Delete next char            | `delete_char_forward`    |
| `Ctrl-j`, `Enter`                           | Insert new line             | `insert_newline`         |

These keys are not recommended, but are included for new users less familiar
with modal editors.

| Key                                         | Description                 | Command                  |
| -----                                       | -----------                 | -------                  |
| `Up`                                        | Move to previous line       | `move_line_up`           |
| `Down`                                      | Move to next line           | `move_line_down`         |
| `Left`                                      | Backward a char             | `move_char_left`         |
| `Right`                                     | Forward a char              | `move_char_right`        |
| `PageUp`                                    | Move one page up            | `page_up`                |
| `PageDown`                                  | Move one page down          | `page_down`              |
| `Home`                                      | Move to line start          | `goto_line_start`        |
| `End`                                       | Move to line end            | `goto_line_end_newline`  |

As you become more comfortable with modal editing, you may want to disable some
insert mode bindings. You can do this by editing your `config.toml` file.

```toml
[keys.insert]
up = "no_op"
down = "no_op"
left = "no_op"
right = "no_op"
pageup = "no_op"
pagedown = "no_op"
home = "no_op"
end = "no_op"
```

## Select / extend mode

Accessed by typing `v` in [normal mode](#normal-mode).

Select mode echoes Normal mode, but changes any movements to extend
selections rather than replace them. Goto motions are also changed to
extend, so that `vgl`, for example, extends the selection to the end of
the line.

Search is also affected. By default, `n` and `N` will remove the current
selection and select the next instance of the search term. Toggling this
mode before pressing `n` or `N` makes it possible to keep the current
selection. Toggling it on and off during your iterative searching allows
you to selectively add search terms to your selections.

## Menu

Keys to use within the code action menu (`Space a`) and within the choices
that a language server asks you to make. Remapping currently not supported.

| Key                                         | Description                          |
| -----                                       | -------------                        |
| `Shift-Tab`, `Up`, `Ctrl-p`                 | Previous entry                       |
| `Tab`, `Down`, `Ctrl-n`                     | Next entry                           |
| `PageUp`, `Ctrl-u`                          | Half a page up                       |
| `PageDown`, `Ctrl-d`                        | Half a page down                     |
| `Enter`                                     | Accept the selected entry            |
| `Escape`, `Ctrl-c`                          | Close the menu                       |
| `Backspace`, `Shift-Backspace`, `Ctrl-h`    | Delete the last character of the filter |
| `Ctrl-w`, `Alt-Backspace`, `Ctrl-Backspace` | Delete the last word of the filter   |

Typing filters the entries by fuzzy matching. The terms of the [picker
syntax](./pickers.md#filtering-picker-results) work, such as `'exact`,
`^start`, `end$` and `!not`, but a menu has no columns to name with `%`, and
`Ctrl-r` does not insert registers. The typed text shows above the entries with
the number of matches, the best matches come first, and the first one is
selected. While nothing matches, `Enter` does nothing, so that the filter can be
fixed. The completion menu is filtered by what you type in the document
instead.

## Picker

Keys to use within picker. Remapping currently not supported.
See the documentation page on [pickers](./pickers.md) for more info.
[Prompt](#prompt) keybinds also work in pickers, except where they conflict with picker keybinds.

| Key                          | Description                                                |
| -----                        | -------------                                              |
| `Shift-Tab`, `Up`, `Ctrl-p`  | Previous entry                                             |
| `Tab`, `Down`, `Ctrl-n`      | Next entry                                                 |
| `PageUp`, `Ctrl-u`           | Page up                                                    |
| `PageDown`, `Ctrl-d`         | Page down                                                  |
| `Home`                       | Go to first entry                                          |
| `End`                        | Go to last entry                                           |
| `Enter`                      | Open selected                                              |
| `Alt-Enter`                  | Open selected in the background without closing the picker |
| `Ctrl-s`                     | Open horizontally                                          |
| `Ctrl-v`                     | Open vertically                                            |
| `Ctrl-t`                     | Toggle preview                                             |
| `Escape`, `Ctrl-c`           | Close picker                                               |

## Debug variables

Keys to use within the debug variables browser (`Space G v`). Keys that the
browser does not use go to the editor.

| Key                     | Description                              |
| -----                   | -------------                            |
| `Up`, `k`, `Ctrl-p`     | Previous row                             |
| `Down`, `j`, `Ctrl-n`   | Next row                                 |
| `PageUp`, `Ctrl-u`      | Page up                                  |
| `PageDown`, `Ctrl-d`    | Page down                                |
| `Home`                  | Go to first row                          |
| `End`                   | Go to last row                           |
| `Right`, `l`, `Enter`   | Expand the row                           |
| `Left`, `h`             | Collapse the row, or go to its parent    |
| `/`                     | Filter the rows                          |
| `Escape`, `Ctrl-c`      | Clear the filter, or close the browser   |

`/` opens a filter line at the bottom, and the rows narrow as you type. Pasting
opens it too, with the pasted text. The query has the [syntax of
pickers](./pickers.md#filtering-picker-results): text matches the name of a
variable, and `%type` and `%value` (or `%t` and `%v`) match its type and value,
so `err %v nil` finds the variables named like `err` whose value is `nil`, and
`%v !nil` the ones whose value is not.

A variable's row stays when it matches, when it holds a match further down, or
when a row above it matches, so the fields of a matching struct show when you
expand it. A `!` term hides rows there too. Scopes such as `Locals` do not
match; their rows stay above the variables that do. The cursor goes to the best
match. The filter only searches what the browser has loaded, which is the
variables of the scopes and rows that have been expanded, and a collapsed row
that holds a match stays collapsed.

On the filter line the picker keys move the cursor (`Up`, `Down`, `Tab`,
`Shift-Tab`, `Ctrl-p`, `Ctrl-n`, `PageUp`, `PageDown`, `Ctrl-u`, `Ctrl-d`,
`Home` and `End`), and the other [prompt](#prompt) keys edit the query.
`Enter` goes back to the rows and keeps the filter: the keys above then work on
the filtered rows, and `/` edits the query again. `Escape` clears the filter,
and the cursor stays on its row.

## Prompt

Keys to use within prompt, Remapping currently not supported.

| Key                                         | Description                                                             |
| -----                                       | -------------                                                           |
| `Escape`, `Ctrl-c`                          | Close prompt                                                            |
| `Alt-b`, `Ctrl-Left`                        | Backward a word                                                         |
| `Ctrl-b`, `Left`                            | Backward a char                                                         |
| `Alt-f`, `Ctrl-Right`                       | Forward a word                                                          |
| `Ctrl-f`, `Right`                           | Forward a char                                                          |
| `Ctrl-e`, `End`                             | Move prompt end                                                         |
| `Ctrl-a`, `Home`                            | Move prompt start                                                       |
| `Ctrl-w`, `Alt-Backspace`, `Ctrl-Backspace` | Delete previous word                                                    |
| `Alt-d`, `Alt-Delete`, `Ctrl-Delete`        | Delete next word                                                        |
| `Ctrl-u`                                    | Delete to start of line                                                 |
| `Ctrl-k`                                    | Delete to end of line                                                   |
| `Backspace`, `Ctrl-h`, `Shift-Backspace`    | Delete previous char                                                    |
| `Delete`, `Ctrl-d`                          | Delete next char                                                        |
| `Ctrl-s`                                    | Insert a word under doc cursor, may be changed to Ctrl-r Ctrl-w later   |
| `Ctrl-p`, `Up`                              | Select previous history                                                 |
| `Ctrl-n`, `Down`                            | Select next history                                                     |
| `Ctrl-r`                                    | Insert the content of the register selected by following input char     |
| `Tab`                                       | Select next completion item                                             |
| `BackTab`                                   | Select previous completion item                                         |
| `Enter`                                     | Open selected                                                           |
