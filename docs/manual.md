# Rustpad++ user guide

## Recover work

The primary editor instance keeps its session in `backup/session.json` under the profile directory. Open **? → Debug Info** to locate the profile. The default profile uses the platform configuration directory. A custom `RUSTPAD_CONFIG_DIR` overrides it.

Both **Remember current session for next launch** and **Enable session snapshot and periodic backup** are enabled initially. While documents change, the editor writes a snapshot every seven seconds. Exiting writes a final snapshot, including any changes since the last timer tick. Opening the editor again restores the tabs and active selection.

The snapshot contains unsaved text in plain text. Use a private profile location. A snapshot is a recovery copy. Use **File → Save** to update a document on disk. Closing a single modified tab still asks whether to save it. Discarding a tab removes it from the next snapshot.

Only one running instance owns the session lock for a profile. By default, subsequent launches forward their file paths and cursor options to the primary window. If that window cannot accept the request, a separate window opens. Other instances prompt for unsaved documents on exit. If a session write fails, the primary window stays open. If another process has edited the file, use Save As to preserve both versions.

## Recent files

Closing the last view of a saved file adds it to the File menu. **Ctrl+Shift+T** reopens the most recently closed file. **Open All Recent Files** reopens the list in reverse order, leaving the most recent file active. **Empty Recent Files List** clears the history without deleting files.

In **Settings → Preferences → Recent Files History**, choose how many entries to retain, where to display them and how much of each path to show. Set the limit to zero to disable history. Clear **Don't check at launch time** to remove missing files on startup.

## Save all

Press Ctrl+Shift+S to save modified documents in both views. When the current document is the only modified tab, it saves directly. Otherwise, **Yes** saves once, **Always yes** skips future confirmations and **No** leaves every document unchanged. Enable the prompt again in **Settings → Preferences → MISC. → Enable Save All confirm dialog**.

## Back up a saved file

Under **Settings → Preferences → Backup**, select a backup mode. Simple backup stores the previous file with a `.bak` suffix. Verbose backup includes a timestamp. A custom backup directory can keep those files together. The default mode is None.

## Edit and search

Use Ctrl+F to find, Ctrl+H to replace and Ctrl+Shift+F to search files. Press Ctrl+Alt+I to search as you type. The bar starts with the selected text. Enter and Shift+Enter step through matches. Escape returns focus to the editor. The bar has its own case, highlighting and count options.

Press F7 to switch focus between the editor and search results. Use F4 and Shift+F4 to visit matches in the current search. Older searches stay folded until you expand them or clear the results. Right-click a group to copy paths, open files or change how results wrap. Delete removes entries from the results without editing files. With the results focused, Ctrl+F searches within them. Choose whether to search only matching lines or the entire files.

Right-click or double-click the language, line ending or encoding in the status bar to open its menu. Double-click the length to open Summary or the cursor position to go to a line. Summary shows file dates for saved files, character and word counts, line count, document length and selection statistics. Document length includes line endings and excludes the byte order mark. Click INS or OVR to toggle overtype mode.

Press Ctrl+G to jump to a line or byte offset. Lines start at 1 and offsets start at 0. Use Alt+L for a line or Alt+O for an offset. A position inside a UTF-8 character or a CRLF line ending advances to the next valid position. A cloned view shares the text while keeping a separate cursor. Hold Ctrl and tap Tab to preview open documents in order of recent use. Shift reverses the direction. Release Ctrl to switch or press Escape to cancel. Disable MRU behaviour in Preferences to follow tab order. Press F10 to open the menu if it is hidden.

## File associations

In **Preferences → File Association**, choose a group and extension, then click **→**. Choose **customize** to type an extension such as .toml. Select a registered extension and click **←** to remove it. These changes apply immediately to your user account. Removing the last registration for a file type restores the previous handler if Rustpad++ still owns that association.

Windows may retain a default chosen under Default apps. Linux uses the installed desktop entry and the desktop MIME database. macOS uses the installed app bundle and Launch Services. On desktops that group extensions by file type, the change can affect other extensions of the same type.

## New documents and plain text files

Under **Settings → Preferences → New Document**, choose a line ending and a default encoding. The last radio button enables a list of 46 code pages. For Turkish text, for example, choose **Windows-1254**. Existing tabs keep their current encoding.

With **UTF-8** selected, **Apply to opened ANSI files** treats files containing only ASCII bytes without a byte order mark as UTF-8. Clear it to open those files as ANSI. Files with no line breaks use the default line ending when you insert their first break.

## Show Symbol

Use **View → Show Symbol** to display spaces and tabs, line endings, non-printing characters or control characters and Unicode line separators. **Show All Characters** switches these four groups together. **Show Wrap Symbol** is independent. Display settings leave the document text unchanged.

**Preferences → Editing 2** lets you choose plain or boxed line endings, and abbreviations or Unicode code points for invisible characters. The buttons beside the color options open the corresponding global style. The C0 input setting affects typed characters and preserves control characters already present in files.

## Matching braces and tags

Use **Settings → Preferences → Margins/Border/Edge** to enter column numbers separated by spaces. A single column also supports background mode. **Ctrl+I** splits selected lines at the last configured guide, or at the editor width if there are no guides. Without a selection, it only splits the current line.

Use **Search → Change History** to jump between blocks of changed lines. Moving forward goes to the start of the next block. Moving backward goes to the end of the previous block. Both directions wrap. **Clear Change History** also clears undo and redo for the document, including its cloned view. It keeps the current text, bookmarks and explicit marks.

Enable **Show in the margin** or **Show in the text** under **Preferences → Margins/Border/Edge**. The active style controls the colors of saved, modified and reverted edits.

Press **Alt+H** to hide the selected lines. The first and last lines stay visible. Adjacent hidden sections merge. Use the gutter arrow to reveal them. **View → Unfold All** expands code folds and leaves manually hidden lines in place. Enable the current level toggle in Preferences to collapse and expand with the same shortcut.

Use **Ctrl+B** to jump to the matching parenthesis, bracket or brace. **Ctrl+Alt+B** selects the pair and everything between them. When two delimiters meet, the character before the caret takes precedence. The Performance page controls automatic brace matching for large files.

Rustpad++ asks before reading a file when its size plus the editing reserve exceeds the signed 32-bit limit. The reserve is one sixth of the file size, capped at 1 MiB. Use **Settings → Preferences → Performance** to suppress this prompt. Declining the disk read during recovery keeps unsaved draft content.

Under **Preferences → Highlighting**, choose whether to highlight matching tags and their attributes in HTML, XML, PHP, ASP and JSP. XML and XHTML names are case sensitive. The Style Configurator controls the colors for matched braces, unmatched braces, tags and attributes.

## Indentation

Set the shared tab width and indentation character under **Settings → Preferences → Indentation → [Default]**. Select a language and clear **Use default value** to override these choices. Python and YAML initially use four spaces. Turn on **Backspace key unindents** to remove leading spaces back to the preceding tab stop.

## Auto-completion

Use **Ctrl+Space** for function completion or **Ctrl+Enter** for words in the current document. Navigate with the arrow keys, Page Up, Page Down, Home and End. Double-click an entry to insert it or use the acceptance keys enabled in **Settings → Preferences → Auto-Completion**. Escape dismisses the list.

**Ctrl+Shift+Space** shows the function signature at the caret. Use **Alt+Up** and **Alt+Down** to cycle through overloads. The active parameter is highlighted while you type. Signature hints depend on the selected language and its available definitions.

## Keyboard and mouse

Hold Ctrl while scrolling over the editor to zoom with a mouse wheel or two fingers on a touchpad. Pinching also zooms on devices that report pinch gestures. Ctrl and the keypad plus or minus keys do the same. Ctrl and keypad divide restores the default size. The View menu can synchronize zoom between panes. Shift and the wheel scroll horizontally.

Hold the right mouse button and scroll over the editor to cycle through documents. Release the button to select the highlighted document.

Over the tab strip, Ctrl and the wheel cycle through tabs. Add Shift to jump to the first or last tab. Shift and the wheel move the current tab. When tabs are locked, this selects an adjacent tab and stops at the ends.

Use Alt+Shift and the arrow keys to select a rectangle. Typing replaces the selected columns across lines. Use Alt+C to insert text or numbers. Without a rectangle or multiple selections, insertion starts at the caret and continues down to the last line, padding short lines with spaces. With multiple selections, replacements follow document order. Ctrl+Z undoes the operation in one step.

In the column editor, Alt+N selects numbers. Choose decimal, hexadecimal, octal or binary before entering values. Switching formats converts valid entries. Set the initial value, increment and repeat count. Use Alt+L to choose leading zeros or spaces. A repeat count of zero works like one.

Press Insert or click INS on the status bar to toggle overtype mode. Ctrl+Up and Ctrl+Down scroll one line. Ctrl+[ and Ctrl+] move between paragraphs. Add Shift to select the intervening text.

Ctrl+D duplicates a selection or the current line. Ctrl+L cuts the line, Ctrl+Shift+X copies it and Ctrl+Shift+L deletes it. Ctrl+T swaps the current line with the one above. Ctrl+Shift+Backspace and Ctrl+Shift+Delete delete to the start or end of the line.

## Sort lines

Choose a sort command under **Edit → Line Operations**. With no selection, the command sorts the document. A selection spanning several lines sorts those entire lines. Ending the selection at the start of the next line leaves that line in place.

Use Alt+Shift and the arrow keys to select a column. Sorting compares the selected part of each line and moves the entire line with it. For example, selecting the numbers in `A20` and `B3` and sorting as integers puts `B3` first. A vertical selection with no width compares from the caret column to the end of each line.

Integer sorting compares signed numbers even inside names such as `file2` and `file10`. For decimal values, select the command that matches the decimal separator. Locale order follows the operating system language, ignores case and compares digit sequences as numbers. The caret follows its original line when sorting the whole document in locale order.

## Work in two views

Drag a tab onto the editor and choose **Move to Other View** or **Clone to Other View**. Moving requires another tab to remain open or a second view to already exist. Once both views are visible, drag a tab across the divider to move it. Hold Ctrl as you drop it to create a second view of the same document.

A clone shares edits, marks and bookmarks. Each view keeps its own selection and scroll position. Close one copy to continue editing in the other. Closing the last copy of an unsaved document prompts you to save it.

Drag the divider to resize the views. Double-click it to restore equal sizes, or right-click it to rotate the views. To compare two sections, scroll each view to the desired starting position and enable synchronized scrolling in the View menu. Horizontal and vertical synchronization can be toggled independently.

## Share settings through a folder

Open **Settings → Preferences → Cloud & Link**, select **Set your cloud location path here** and choose an existing folder managed by your sync provider. Restart Rustpad++ to load the shared settings. Selecting a folder that contains an existing Rustpad++ configuration leaves that file intact. Select **No Cloud** to stop using it.

Rustpad++ stores display preferences, editor options, interface language, shortcuts and context menu entries in `rustpad-settings.json`. New folders also receive the main user language files when available. The session, drafts, recent files, proxy, recorded macros and Run commands stay in the local profile. The application does not connect to a cloud service.

## Clickable links

Double-click a highlighted link to open it. HTTP, HTTPS and mail links go directly to the default application. File links and other protocols display a confirmation first. Press Escape to cancel.

Use **Settings → Preferences → Cloud & Link** to change underlining, add a frame or disable links. Enter additional URI schemes separated by spaces. Large files use the separate **Allow URL Clickable Link** option under Performance.

## Customize appearance

Under **Settings → Preferences → Toolbar**, choose Standard, Fluent UI or Filled Fluent UI icons. Fluent icons support two sizes. **Partial** changes their accent color and **Complete** recolors the whole symbol. Select **Custom** and click the color swatch to choose a color. The system accent uses the desktop color when available and falls back to the light or dark theme accent.

Under **Settings → Preferences → Editing 1**, select **Frame** and choose a width from 1 to 6 to outline the current line. The caret blinks at 600 ms intervals by default. Move the blink rate slider all the way to the right for a steady caret.

Choose the interface language under **Settings → Preferences → General → Localization**. The menu and dialog labels update immediately. Close Preferences to keep the selection or press Escape to cancel. Untranslated labels use English.

Choose a preset in **Settings → Style Configurator**. The first two entries are Default (stylers.xml) and VS2019-Dark. Existing profiles retain their selected preset. Select Default Style to change general foreground, background, typeface and size. Select a language to adjust token colors. Save & Close keeps the preview. Cancel restores the previous configuration. Use the Dark Mode page for the application frame.

### Language styles

Open **Settings → Style Configurator** and select a language. Enter additional filename extensions separated by spaces in **User ext.**. The associations apply when opening a file or saving it with a new extension. A matching user-defined language takes priority.

Select a style with a keyword list to review its built-in words. Add words in the adjacent field, then choose **Save & Close**. Rustpad++ keeps user extensions and keyword lists for each theme separately. Cancel discards edits made since opening the dialog.

## Configuration

The editor writes `preferences.json` in the profile directory. Close all editor windows before changing it externally. The [schema](schemas/settings.schema.json) describes the stored values.

## Telemetry

At application startup, Rustpad++ sends an anonymous installation ID, application version, platform and interface locale to Microsoft Application Insights to count active users. No file content, paths or settings are sent. Turn off **Share anonymous usage telemetry** under **Settings → Preferences → Telemetry** to opt out.

## Launch options

Open a file at a specific location with `rustpad-plus-plus -n10 -c4 example.rs`. Lines and character columns start at one. The `-p` option uses a zero-based byte position. Use `--` before file names that begin with a dash.

| Option | Effect |
| --- | --- |
| `-ro` | Open supplied files read-only |
| `-monitor` | Follow changes to clean files |
| `-lrust` | Set the language for the supplied files to Rust |
| `-udl="My Language"` | Use a named user-defined language for the supplied files |
| `-r` | Search subfolders for matching file names when a path contains wildcards |
| `-openFoldersAsWorkspace` | Open folder arguments as workspace roots |
| `-settingsDir="profile path"` | Read and write settings and sessions in a separate profile |
| `-titleAdd="Review"` | Append text to the window title |
| `-fullReadOnly` | Start every document in read-only mode and allow manual unlocking |
| `-fullReadOnlySavingForbidden` | Keep documents read-only and disable document saves |
| `-noPlugin` | Skip installed command sets for this window |
| `-export=functionList` | Write the last file’s function list to `<path>.result.json` and quit |
| `-quickPrint` | Send the last file to the default printer and quit |
| `--help` | Show command-line options |
| `-openSession path` | Load paths from a session file |
| `-notabbar` | Hide the tab bar in this window |
| `-nosession` or `-multiInst` | Run independently of the saved session |

## Regular expressions

Choose **Regular expression** in Find, Replace or Find in Files. This turns off **Match whole word only**. Use `\b` to specify a word boundary. Enable **. matches newline** to let a dot span lines.

Backward regular expression searches are disabled by default. To enable them, set `regexBackward4PowerUser` to `true` in the `options` object of your settings file.

To uppercase the value in `name=alpha`, search for `name=\K(\w+)` and replace with `\U$1\E`. The prefix stays intact.

## Search scope

**Search → Find characters in range** searches for ASCII, non-ASCII or a custom range of byte values from 0 to 255. Choose Up or Down and press Enter for each match. Wrap around continues at the opposite end. A matching byte selects the entire UTF-8 character. On Windows line endings, either 13 or 10 selects the line break.

Use In selection to restrict a search to the original selection. Replace All in All Opened Documents edits writable buffers and skips read-only or monitored files. Review the changed documents before saving. Find in Files accepts space-separated wildcards, for example `*.rs *.toml`.

## Insert dates

Use **Settings → Preferences → Multi-Instance & Date** to choose a custom date format. The preview uses October 26, 1985 at 16:24:42. Inserting a date uses the current local time. Select the reverse-order option to put the date first in the short and long formats. That setting leaves the custom format unchanged.

| Pattern | Preview |
| --- | --- |
| `yyyy-MM-dd HH:mm:ss` | 1985-10-26 16:24:42 |
| `H:m d/M/yyyy` | 16:24 26/10/1985 |
| `ddd 'at' hh:mm t` | Sat at 04:24 P |

## Keyboard controls in Preferences

Use Up, Down, Home and End to move through the preference pages while a text field is inactive. In an open drop-down list, use the arrow keys or type the first letter of an item. Press Enter to choose the highlighted item or Escape to dismiss the list. Press Escape again to cancel the dialog.

## Project panels

Open **View → Project Panels** and choose one of the three panels. Each has an independent XML workspace. Choose **Workspace → Add New Project**, then use **Edit** or right-click a project to add files, virtual folders or a directory tree. You can drag files from your file manager onto a project or folder. Drag a file or folder between branches to move its entry.

Enter opens a file or toggles a branch. Ctrl+Up and Ctrl+Down reorder siblings. F2 changes a name and Delete removes a reference. File operations in this tree change the workspace only. The files on disk keep their original names and locations.

Under **Settings → Preferences → MISC.**, set distinct file extensions for sessions and workspaces. Opening a file with the workspace extension loads it into Project Panel 1. Opening a file with the session extension loads the documents listed in that session. Leave the extensions blank to open those files as text.

Use **Workspace → Save As** to create a workspace. **Save a Copy As** writes a separate file and keeps the current workspace attached. Rustpad++ checks for external changes before overwriting the current workspace. On exit it asks about each modified workspace, including hidden panels.

**Workspace → Find in Projects** searches the checked panels. File filters apply to the referenced files. A file listed in several panels is processed once. Replace in Projects asks for confirmation and skips open documents with unsaved changes by default.

**Preferences → Searching → Find in Files: Prefer on‑disk file content over open buffers** uses saved text in folder searches, project searches and searches within results. Confirmed replacements update the disk version while keeping unsaved drafts open. When the editor detects the change, choose **No** to keep the draft or **Yes** to reload the file.

## Windows and saved sessions

In **Settings → Preferences → Multi-Instance & Date**, select the behavior for other launches. The default reuses the primary window. **Always in multi-instance mode** opens another window while leaving the primary window in charge of draft recovery. The panel checkboxes control which previously open sidebar can appear in independent windows. The editor remembers the last open sidebar when the main window exits.

**Open session in a new instance** opens a saved file list in a separate window when the current window already contains documents. An empty window loads the list directly. On exit, this mode updates the saved files and view layout in XML sessions created by Rustpad++. JSON sessions store paths only. Relative paths are resolved from the session file's parent directory.

XML sessions keep both tab groups, the selected tab in each group, caret and selection positions, bookmarks, folds, pinned tabs, tab colors and read-only settings for saved files. Draft text stays in the primary profile. An independent window prompts for unsaved documents before exit. Sessions with missing files, additional XML metadata or unreadable documents are opened without automatic rewriting. If another program changes a linked session on disk, use **File → Save Session** to create a separate copy.

## Print

**File → Print** uses the current editor text, including unsaved changes. On Windows the native dialog offers a page range and an option to print the selection when present. **Print Now** sends the selection or document to the default printer immediately.

Under **Settings → Preferences → Print**, choose line numbers, form feed page breaks and margins in millimeters. Select a header or footer field before using **Add**. The available variables are the full path, file name, directory, page number, short or long date and time. The six fields have independent text. Header and footer fonts, sizes and bold or italic styles are configured separately.

Windows uses Windows PowerShell and the system print service. Text and options pass through an input pipe. The body uses one foreground and background pair from the selected mode. Syntax token colors are not reproduced. macOS and Linux use the CUPS `lp` command and a default printer with plain text support. The CUPS path uses A4 text layout with line numbers and headers or footers. It does not apply color or font styles.

## Folder as Workspace

Use **File → Open Folder as Workspace** to add a root. You can also drop folders onto the panel. The panel remembers its roots and expanded folders. Adding a subfolder of an existing root selects it in the tree.

Use the arrow keys to navigate, Enter to open a file or toggle a folder, and Escape to return to the editor. Right-click a folder to search it or open a terminal there. **Locate current file** reveals the active document under an existing root. F5 refreshes the tree. Delete removes a selected root from the panel and leaves its files on disk.

## Function List

Choose **View → Function List** to browse the active document. Type in the filter to narrow the list. Tab moves between the filter and the tree. Double-click a function or press Enter to select its name in the editor. Escape clears the filter. Pressing Escape in the tree also returns focus to the editor.

The panel remembers the filter and sort order separately for each open tab. Use the gear menu to change the default order for new tabs. The same parsers drive the panel and command-line export. To customize a language, put the parser XML in the profile’s functionList folder. For a user-defined language, add an association in functionList/overrideMap.xml using the language name and parser file name. Reload the panel to read the updated file.

## Document Map and previews

Choose **View → Document Map** to follow the active editor on the right. The colored band marks the visible rows. Click or drag in the map to scroll without moving the caret. With the map focused, use the arrow keys or Page Up and Page Down. Escape returns focus to the editor. Document Map and Function List share the right dock, independently of panels on the left.

Enable **Peek on tab** or **Peek on document map** in Preferences to preview inactive tabs on hover. Both can be active at once.

## Document List and Windows

Choose **View → Document List** to browse open files. Right-click a column header to show the extension or path and to group files by view. A third click on a sorted header restores tab order. Ctrl-click or Shift-click selects multiple files.

Choose **Window → Windows...** to manage multiple documents. Sort the list by name, path, language, size or modification time. **Sort tabs** applies the order to the tab bar. Ctrl+A selects all documents and Ctrl+C copies their full paths. Activate a single file with Enter or a double-click. Save and close apply to the selection. Closing a modified document prompts for confirmation.

## Shortcut Mapper

Open **Settings → Shortcut Mapper**. Filter by name, key, or category. Type several words to require every word. Use Tab and Shift+Tab to change command groups. Use the arrow keys to select a row, then press Enter or double-click to modify it. Press the new combination or choose its modifiers and key. Press Enter to accept or Esc to cancel.

Conflicts appear below the table. **Clear** removes the binding. In **Scintilla commands**, use **Add** to keep a second binding or **Apply** to replace the selected one.

Use **Run → Run... → Save...** to name a command without launching it. Saved commands appear in the Run menu. Deleting a saved command or macro in Shortcut Mapper removes the command and its shortcut after confirmation.

## Repeating a macro

Choose **Macro → Run a Macro Multiple Times**. Use the arrow keys to choose the current recording or a saved macro. Alt+U selects a repeat count from 1 to 10,000. Alt+E runs until the end of the file. Press Enter to run or Esc to cancel.

For example, record Home, a prefix, and Down to add the prefix to consecutive lines. Playback stops if the cursor stays on the same line and no lines are removed. Repeating a saved macro preserves your current recording.

## Run

Press F5 to enter a program and its arguments. Use **...** to browse, **+** to append a variable, or F4 to see this session’s commands. Use the arrow keys to choose a list item and Enter to insert it. Esc dismisses the list first. A failed launch leaves the command available for correction.

Quote program paths containing spaces. Arguments are separated before expansion, so a selected phrase remains one argument. Programs launch directly with the document directory as their working directory. Shell syntax requires an explicit shell. HTTP and HTTPS links open in your browser.

| Variable | Value |
| --- | --- |
| `$(FULL_CURRENT_PATH)` | Full path to active file |
| `$(CURRENT_DIRECTORY)` | Active file's directory |
| `$(FILE_NAME)` | Active file's name |
| `$(NAME_PART)` | File name without extension |
| `$(EXT_PART)` | File extension (with .) |
| `$(CURRENT_WORD)` | Selected word or word under caret |
| `$(RUSTPAD_DIRECTORY)` | Rustpad++ directory |
| `$(RUSTPAD_FULL_FILE_PATH)` | Full path of Rustpad++ |
| `$(CURRENT_LINE)` | Line number of caret |
| `$(CURRENT_COLUMN)` | Column number of caret |
| `$(CURRENT_LINESTR)` | Current line text |

Line and column numbers start at zero. Columns include tab expansion.

## Tabs

Drag a tab or use Ctrl+Shift+PageUp and Ctrl+Shift+PageDown to move it. Pinned tabs stay together on the left. **Move to Start** and **Move to End** move the tab within its group. **First Tab** and **Last Tab** change the active document. The tab bar lock disables dragging.

Right-click a tab to pin it, assign a color, close several documents, or copy its path. **Rename** gives an unsaved draft a temporary name without creating a file. Manually named drafts keep their names even when the preference to use the first line is on.
